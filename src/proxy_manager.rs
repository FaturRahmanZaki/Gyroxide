use anyhow::{anyhow, Result};
use std::{
    collections::HashMap,
    path::Path,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use tokio::sync::{Mutex, RwLock, Semaphore};
use tracing::{info, warn};
use url::Url;

use crate::config::{Config, RotationMode};
use crate::db::Db;

const MAX_CONCURRENT_HEALTH_CHECKS: usize = 32;
/// Proxies one dashboard test request checks at the same time.
const MAX_CONCURRENT_TESTS: usize = 50;
/// Most lines one dashboard test run may check, so a huge paste cannot tie
/// the server up.
pub const MAX_TEST_LINES: usize = 500;

/// Outcome of testing one line from the dashboard's proxy test.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ProxyTestResult {
    /// The line as the user wrote it.
    pub input: String,
    /// `host:port`, when the line parsed.
    pub address: Option<String>,
    pub ok: bool,
    pub latency_ms: Option<u64>,
    /// Exit IP reported by the health check URL, when it says one.
    pub ip: Option<String>,
    /// `invalid`, `timeout`, `connect`, `http` or `other`.
    pub error_kind: Option<&'static str>,
    pub error: Option<String>,
    /// The proxy's fail count after this test, when it is in the list.
    pub fail_count: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProxyType {
    Http,
    Socks5,
}

#[derive(Debug, Clone)]
pub struct ProxyEntry {
    /// The line exactly as the user wrote it (dashboard edit/delete/copy).
    pub raw: String,
    pub url: String,
    pub proxy_type: ProxyType,
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<String>,
    pub is_alive: bool,
    pub fail_count: u32,
    pub health_fail_streak: u32,
    pub next_health_check: Option<Instant>,
}

impl ProxyEntry {
    pub fn parse(raw: &str) -> Option<Self> {
        let raw = raw.trim();
        if raw.is_empty() || raw.starts_with('#') {
            return None;
        }

        let url_str = normalize_proxy_line(raw)?;
        let url = Url::parse(&url_str).ok()?;

        let proxy_type = match url.scheme() {
            "socks5" | "socks5h" | "socks4" => ProxyType::Socks5,
            _ => ProxyType::Http,
        };

        // A proxy without a port (or with port 0) is a typo, not a proxy.
        // Defaulting to 3128/1080 silently turned junk lines into proxies.
        let port = url.port().filter(|port| *port > 0)?;
        // `host_str` keeps the brackets of an IPv6 address; drop them so the
        // host reads and compares the same everywhere.
        let host = url
            .host_str()?
            .trim_matches(|c| c == '[' || c == ']')
            .to_string();
        if !is_valid_host(&host) {
            return None;
        }

        let username = if url.username().is_empty() {
            None
        } else {
            Some(url.username().to_string())
        };
        let password = url.password().map(ToString::to_string);

        Some(Self {
            raw: raw.to_string(),
            url: url_str,
            proxy_type,
            host,
            port,
            username,
            password,
            is_alive: true,
            fail_count: 0,
            health_fail_streak: 0,
            next_health_check: None,
        })
    }
}

pub struct ProxyManager {
    proxies: Arc<RwLock<Vec<ProxyEntry>>>,
    index: Arc<AtomicUsize>,
    mode: RwLock<RotationMode>,
    health_clients: Arc<RwLock<HashMap<String, reqwest::Client>>>,
    pub config: Arc<Config>,
    /// SQLite store: proxies (with health state) and dashboard settings.
    /// The in-memory list is a cache of the database rows.
    db: Arc<Mutex<Db>>,
}

impl ProxyManager {
    pub async fn new(config: Arc<Config>) -> Result<Self> {
        let mut db = Db::open(Path::new(&config.database_path))?;
        info!("Using database '{}'", config.database_path);

        // One-time import from the legacy files (proxies.txt / settings.json).
        // Runs once only: deleting every proxy in the dashboard writes an
        // empty database, and an empty database must stay empty on restart.
        let imported = db.get_setting("legacy_import_done")?.is_some();
        if !imported {
            import_legacy_files(&mut db, &config);
            db.set_setting("legacy_import_done", "1")?;
        }

        let stored = db.load_proxies()?;
        let proxies: Vec<ProxyEntry> = stored.into_iter().map(|s| s.entry).collect();
        info!("Loaded {} proxies from database", proxies.len());

        let mode = db
            .get_setting("rotation_mode")
            .ok()
            .flatten()
            .and_then(|v| RotationMode::parse(&v))
            .unwrap_or(config.rotation_mode);
        info!("Rotation mode: {}", mode.label());

        Ok(Self {
            proxies: Arc::new(RwLock::new(proxies)),
            index: Arc::new(AtomicUsize::new(0)),
            mode: RwLock::new(mode),
            health_clients: Arc::new(RwLock::new(HashMap::new())),
            config,
            db: Arc::new(Mutex::new(db)),
        })
    }

    pub async fn rotation_mode(&self) -> RotationMode {
        *self.mode.read().await
    }

    /// Switch the rotation mode and save it in the database, so it
    /// survives a restart. Nothing changes if the save fails.
    pub async fn set_rotation_mode(&self, mode: RotationMode) -> Result<()> {
        {
            let db = self.db.lock().await;
            db.set_setting("rotation_mode", mode.as_str())?;
        }
        let mut current = self.mode.write().await;
        *current = mode;
        info!("Rotation mode set to {}", mode.label());
        Ok(())
    }

    /// Write one proxy's health state back to the database.
    async fn persist_health_of(&self, proxy_url: &str) {
        let snapshot = {
            let proxies = self.proxies.read().await;
            proxies.iter().find(|p| p.url == proxy_url).cloned()
        };
        if let Some(entry) = snapshot {
            let db = self.db.lock().await;
            if let Err(e) = db.update_health(
                &entry.url,
                entry.is_alive,
                entry.fail_count,
                entry.health_fail_streak,
            ) {
                warn!("Cannot persist health for {}: {}", entry.url, e);
            }
        }
    }

    /// The proxies one request should try, in order.
    ///
    /// - Round robin: the alive proxies, starting one further along the list
    ///   on every request.
    /// - Fallback: the alive proxies in list order, so the first alive proxy
    ///   is always tried first.
    ///
    /// When no proxy is alive, every proxy is tried in the same order rather
    /// than failing outright.
    pub async fn proxy_plan(&self) -> Vec<ProxyEntry> {
        let mode = self.rotation_mode().await;
        let proxies = self.proxies.read().await;
        if proxies.is_empty() {
            return Vec::new();
        }

        let total = proxies.len();
        let start = match mode {
            RotationMode::RoundRobin => self.index.fetch_add(1, Ordering::Relaxed) % total,
            RotationMode::Fallback => 0,
        };
        let ordered = (0..total).map(|i| &proxies[(start + i) % total]);

        let alive: Vec<ProxyEntry> = ordered.clone().filter(|p| p.is_alive).cloned().collect();
        if !alive.is_empty() {
            return alive;
        }
        warn!("All proxies are dead! Trying every proxy anyway");
        ordered.cloned().collect()
    }

    pub async fn mark_dead(&self, proxy_url: &str) {
        let max_failures = self.config.max_failures;
        {
            let mut proxies = self.proxies.write().await;
            if let Some(p) = proxies.iter_mut().find(|p| p.url == proxy_url) {
                p.fail_count += 1;
                if p.fail_count >= max_failures && p.is_alive {
                    p.is_alive = false;
                    warn!("Proxy DEAD [{}] after {} failures", proxy_url, p.fail_count);
                }
            }
        }
        self.persist_health_of(proxy_url).await;
    }

    pub async fn mark_alive(&self, proxy_url: &str) {
        {
            let mut proxies = self.proxies.write().await;
            if let Some(p) = proxies.iter_mut().find(|p| p.url == proxy_url) {
                p.health_fail_streak = 0;
                p.next_health_check = None;
                if !p.is_alive {
                    p.is_alive = true;
                    p.fail_count = 0;
                    info!("Proxy ALIVE [{}]", proxy_url);
                }
            }
        }
        self.persist_health_of(proxy_url).await;
    }

    /// A failed dashboard test counts as a failure (the "Gagal" column) and
    /// marks the proxy dead, like a failed health check.
    async fn mark_test_failed(&self, proxy_url: &str) {
        {
            let mut proxies = self.proxies.write().await;
            if let Some(p) = proxies.iter_mut().find(|p| p.url == proxy_url) {
                p.fail_count = p.fail_count.saturating_add(1);
            }
        }
        self.mark_dead_now(proxy_url).await;
    }

    async fn fail_count_of(&self, proxy_url: &str) -> Option<u32> {
        let proxies = self.proxies.read().await;
        proxies.iter().find(|p| p.url == proxy_url).map(|p| p.fail_count)
    }

    /// Marks a proxy dead immediately, bypassing `max_failures`, and applies
    /// exponential backoff for subsequent health checks.
    pub async fn mark_dead_now(&self, proxy_url: &str) {
        let base_interval = Duration::from_secs(self.config.health_check_interval_secs);
        {
            let mut proxies = self.proxies.write().await;
            if let Some(p) = proxies.iter_mut().find(|p| p.url == proxy_url) {
                p.health_fail_streak = p.health_fail_streak.saturating_add(1);
                let multiplier = 2u32.pow((p.health_fail_streak - 1).min(3));
                p.next_health_check = Some(Instant::now() + base_interval * multiplier);
                if p.is_alive {
                    p.is_alive = false;
                    warn!("Proxy DEAD [{}] (failed health check)", proxy_url);
                }
            }
        }
        self.persist_health_of(proxy_url).await;
    }

    /// Every stored proxy line, as the dashboard shows/edits them.
    pub async fn get_raw_proxy_text(&self) -> String {
        let proxies = self.proxies.read().await;
        if proxies.is_empty() {
            String::new()
        } else {
            proxies.iter().map(|p| p.raw.as_str()).collect::<Vec<_>>().join("\n") + "\n"
        }
    }

    /// Replace the whole proxy list. The database is written first; the
    /// in-memory list only changes if the write succeeded, so database and
    /// memory never drift apart and a failed save is reported to the caller
    /// instead of being lost on the next restart.
    pub async fn update_proxies_from_text(&self, text: &str) -> Result<usize> {
        let mut parsed: Vec<(String, ProxyEntry)> = text
            .lines()
            .filter_map(|line| {
                let trimmed = line.trim();
                ProxyEntry::parse(trimmed).map(|e| (trimmed.to_string(), e))
            })
            .collect();

        // Keep the health state of proxies that are still in the list, so an
        // edit or a delete does not revive every dead proxy.
        {
            let proxies = self.proxies.read().await;
            for (_, entry) in parsed.iter_mut() {
                if let Some(prev) = proxies
                    .iter()
                    .find(|p| p.host == entry.host && p.port == entry.port)
                {
                    entry.is_alive = prev.is_alive;
                    entry.fail_count = prev.fail_count;
                    entry.health_fail_streak = prev.health_fail_streak;
                    entry.next_health_check = prev.next_health_check;
                }
            }
        }

        let count = parsed.len();
        {
            let mut db = self.db.lock().await;
            db.replace_proxies(&parsed)?;
        }
        let entries: Vec<ProxyEntry> = parsed.into_iter().map(|(_, e)| e).collect();
        *self.proxies.write().await = entries;
        info!("Updated proxy list: {} proxies loaded", count);
        Ok(count)
    }

    /// Remove the given lines (as the user wrote them). Each requested line
    /// removes one matching proxy. Returns (removed, total).
    pub async fn delete_proxy_lines(&self, lines: &[String]) -> Result<(usize, usize)> {
        let mut pending: Vec<String> = lines
            .iter()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();

        let proxies = self.proxies.read().await;
        let mut removed = 0;
        let mut kept: Vec<(String, ProxyEntry)> = Vec::with_capacity(proxies.len());
        for entry in proxies.iter() {
            if let Some(pos) = pending.iter().position(|p| *p == entry.raw.trim()) {
                pending.swap_remove(pos);
                removed += 1;
                continue;
            }
            kept.push((entry.raw.clone(), entry.clone()));
        }
        drop(proxies);

        {
            let mut db = self.db.lock().await;
            db.replace_proxies(&kept)?;
        }
        let total = kept.len();
        *self.proxies.write().await = kept.into_iter().map(|(_, e)| e).collect();
        Ok((removed, total))
    }

    /// Replace one stored line with another. Fails when `old` is not in the
    /// list, `new` does not parse, or `new` points at a host:port another
    /// proxy already uses. Health state is kept when host:port is unchanged.
    pub async fn edit_proxy_line(&self, old: &str, new: &str) -> Result<usize> {
        let old = old.trim();
        let new = new.trim();
        let mut new_entry = ProxyEntry::parse(new).ok_or_else(|| anyhow!("invalid proxy format"))?;

        let mut proxies = self.proxies.write().await;
        let Some(pos) = proxies.iter().position(|p| p.raw.trim() == old) else {
            return Err(anyhow!(
                "proxy not found in the list; the list may have changed \u{2014} reload the page and try again"
            ));
        };
        if proxies
            .iter()
            .enumerate()
            .any(|(i, p)| i != pos && p.host == new_entry.host && p.port == new_entry.port)
        {
            return Err(anyhow!(
                "{}:{} is already in the list",
                new_entry.host,
                new_entry.port
            ));
        }

        let prev = &proxies[pos];
        if prev.host == new_entry.host && prev.port == new_entry.port {
            new_entry.is_alive = prev.is_alive;
            new_entry.fail_count = prev.fail_count;
            new_entry.health_fail_streak = prev.health_fail_streak;
            new_entry.next_health_check = prev.next_health_check;
        }

        let mut items: Vec<(String, ProxyEntry)> =
            proxies.iter().map(|p| (p.raw.clone(), p.clone())).collect();
        items[pos] = (new.to_string(), new_entry.clone());
        {
            let mut db = self.db.lock().await;
            db.replace_proxies(&items)?;
        }
        proxies[pos] = new_entry;
        Ok(proxies.len())
    }

    pub async fn append_proxies_from_text(&self, text: &str) -> Result<(usize, usize)> {
        let mut proxies = self.proxies.write().await;
        let mut new_items: Vec<(String, ProxyEntry)> = Vec::new();

        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(entry) = ProxyEntry::parse(trimmed) {
                let exists = proxies
                    .iter()
                    .any(|e| e.host == entry.host && e.port == entry.port)
                    || new_items
                        .iter()
                        .any(|(_, e)| e.host == entry.host && e.port == entry.port);
                if !exists {
                    new_items.push((trimmed.to_string(), entry));
                }
            }
        }

        let added_count = new_items.len();
        if added_count > 0 {
            {
                let mut db = self.db.lock().await;
                db.insert_new_proxies(&new_items)?;
            }
            proxies.extend(new_items.into_iter().map(|(_, e)| e));
        }

        let total = proxies.len();
        info!("Appended {} new proxies (total {})", added_count, total);
        Ok((added_count, total))
    }

    /// Test proxies in proxy-list format, one per line, the same way
    /// the health check does (a request to `HEALTH_CHECK_URL` through each
    /// proxy). Proxies already in the list get their alive/dead state updated
    /// from the result; new ones are only tested, never added.
    pub async fn test_proxies_from_text(&self, text: &str) -> (Vec<ProxyTestResult>, bool) {
        let mut lines: Vec<String> = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(String::from)
            .collect();
        let truncated = lines.len() > MAX_TEST_LINES;
        lines.truncate(MAX_TEST_LINES);

        // Dashboard tests get their own short limit: a proxy that has not
        // answered within it counts as failed, so big lists finish quickly.
        let timeout = Duration::from_secs(self.config.test_timeout_secs);
        let url = self.config.health_check_url.clone();
        let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_TESTS));
        let count = lines.len();

        let mut set = tokio::task::JoinSet::new();
        for (idx, line) in lines.into_iter().enumerate() {
            let sem = semaphore.clone();
            let url = url.clone();
            set.spawn(async move {
                let _permit = sem.acquire_owned().await.ok();
                let entry = ProxyEntry::parse(&line);
                let result = test_one_proxy(line, entry.as_ref(), &url, timeout).await;
                (idx, entry.map(|e| e.url), result)
            });
        }

        let mut slots: Vec<Option<(Option<String>, ProxyTestResult)>> = vec![None; count];
        while let Some(joined) = set.join_next().await {
            if let Ok((idx, url, result)) = joined {
                slots[idx] = Some((url, result));
            }
        }

        let mut results = Vec::with_capacity(count);
        for (url, mut result) in slots.into_iter().flatten() {
            if let Some(url) = url {
                if result.ok {
                    self.mark_alive(&url).await;
                } else if result.error_kind != Some("invalid") {
                    self.mark_test_failed(&url).await;
                }
                result.fail_count = self.fail_count_of(&url).await;
            }
            results.push(result);
        }

        let passed = results.iter().filter(|r| r.ok).count();
        info!("Dashboard proxy test: {}/{} passed", passed, results.len());
        (results, truncated)
    }

    pub async fn get_stats(&self) -> (usize, usize) {
        let proxies = self.proxies.read().await;
        let alive = proxies.iter().filter(|p| p.is_alive).count();
        (alive, proxies.len())
    }

    pub async fn get_proxy_entries(&self) -> Vec<ProxyEntry> {
        self.proxies.read().await.clone()
    }

    pub async fn start_health_check(self: Arc<Self>) {
        let interval = Duration::from_secs(self.config.health_check_interval_secs);
        self.clone().run_health_check().await;
        loop {
            tokio::time::sleep(interval).await;
            self.clone().run_health_check().await;
        }
    }

    async fn get_or_build_health_client(&self, proxy_url: &str, timeout: Duration) -> Option<reqwest::Client> {
        {
            let clients = self.health_clients.read().await;
            if let Some(client) = clients.get(proxy_url) {
                return Some(client.clone());
            }
        }

        let proxy = reqwest::Proxy::all(proxy_url).ok()?;
        let client = reqwest::Client::builder()
            .proxy(proxy)
            .timeout(timeout)
            .build()
            .ok()?;

        let mut clients = self.health_clients.write().await;
        clients.insert(proxy_url.to_string(), client.clone());
        Some(client)
    }

    async fn run_health_check(self: Arc<Self>) {
        let now = Instant::now();
        let entries: Vec<ProxyEntry> = self
            .get_proxy_entries()
            .await
            .into_iter()
            .filter(|p| p.next_health_check.map_or(true, |t| now >= t))
            .collect();
        if entries.is_empty() {
            return;
        }

        let timeout = Duration::from_secs(self.config.request_timeout_secs);
        let health_url = self.config.health_check_url.clone();
        let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_HEALTH_CHECKS));

        info!(
            "Health check: testing {} proxy/proxies via {}",
            entries.len(),
            health_url
        );

        let mut set = tokio::task::JoinSet::new();
        for proxy in entries {
            let client = self.get_or_build_health_client(&proxy.url, timeout).await;
            let sem = semaphore.clone();
            let url = health_url.clone();
            set.spawn(async move {
                let _permit = sem.acquire_owned().await.ok();
                check_proxy_health(proxy, client, url).await
            });
        }

        while let Some(joined) = set.join_next().await {
            if let Ok((proxy, alive)) = joined {
                if alive {
                    self.mark_alive(&proxy.url).await;
                } else {
                    self.mark_dead_now(&proxy.url).await;
                }
            }
        }

        let (alive, total) = self.get_stats().await;
        info!("Health check done: {}/{} alive", alive, total);
    }
}

async fn test_one_proxy(
    input: String,
    entry: Option<&ProxyEntry>,
    url: &str,
    timeout: Duration,
) -> ProxyTestResult {
    let mut result = ProxyTestResult {
        input,
        address: entry.map(|e| format!("{}:{}", e.host, e.port)),
        ok: false,
        latency_ms: None,
        ip: None,
        error_kind: None,
        error: None,
        fail_count: None,
    };

    let Some(entry) = entry else {
        result.error_kind = Some("invalid");
        return result;
    };

    let client = match reqwest::Proxy::all(&entry.url)
        .and_then(|proxy| reqwest::Client::builder().proxy(proxy).timeout(timeout).build())
    {
        Ok(c) => c,
        Err(e) => {
            result.error_kind = Some("invalid");
            result.error = Some(e.to_string());
            return result;
        }
    };

    let started = Instant::now();
    match client.get(url).send().await {
        Ok(resp) => {
            result.latency_ms = Some(started.elapsed().as_millis() as u64);
            let status = resp.status();
            if status.is_success() {
                result.ok = true;
                let body = resp.text().await.unwrap_or_default();
                result.ip = exit_ip_from_body(&body);
            } else {
                result.error_kind = Some("http");
                result.error = Some(format!("HTTP {}", status.as_u16()));
            }
        }
        Err(e) => {
            result.error_kind = Some(if e.is_timeout() {
                "timeout"
            } else if e.is_connect() {
                "connect"
            } else {
                "other"
            });
            result.error = Some(root_cause(&e));
        }
    }
    result
}

/// Pull the exit IP out of a health check response: `{"origin": ...}`
/// (httpbin), `{"ip": ...}` (ipify and friends), or a bare IP in plain text.
fn exit_ip_from_body(body: &str) -> Option<String> {
    if let Ok(json) = serde_json::from_str::<serde_json::Value>(body) {
        for key in ["origin", "ip", "query"] {
            if let Some(ip) = json.get(key).and_then(|v| v.as_str()) {
                return Some(ip.to_string());
            }
        }
        return None;
    }
    let trimmed = body.trim();
    (!trimmed.is_empty() && trimmed.len() <= 64 && trimmed.parse::<std::net::IpAddr>().is_ok())
        .then(|| trimmed.to_string())
}

/// The innermost error message, which is the one that says what went wrong
/// (reqwest's top-level message is just "error sending request").
fn root_cause(err: &(dyn std::error::Error + 'static)) -> String {
    let mut cur = err;
    while let Some(next) = cur.source() {
        cur = next;
    }
    cur.to_string()
}

/// Fetches the configured health check URL through the given proxy.
/// A proxy is considered alive only if the full request round-trip succeeds,
/// not merely because its TCP port is open.
async fn check_proxy_health(
    proxy: ProxyEntry,
    client: Option<reqwest::Client>,
    health_url: String,
) -> (ProxyEntry, bool) {
    let alive = match client {
        Some(client) => match client.get(&health_url).send().await {
            Ok(resp) => resp.status().is_success(),
            Err(_) => false,
        },
        None => false,
    };
    (proxy, alive)
}

/// Resolve `PROXY_FILE` to a legacy file path (one-time import only). If it
/// points at a directory (this happens when Docker bind-mounts a host path
/// that did not exist: Docker creates a directory in its place), fall back
/// to `<dir>/proxies.txt`.
fn resolve_proxy_path(path: &str) -> std::path::PathBuf {
    let p = Path::new(path);
    if p.is_dir() {
        p.join("proxies.txt")
    } else {
        p.to_path_buf()
    }
}

/// One-time import of a legacy `proxies.txt` list and `settings.json` into
/// an empty database, so upgrading keeps the existing proxies and rotation
/// mode. Candidate list files, in order: the configured `PROXY_FILE`, the
/// folder the database lives in, then `data/proxies.txt`. The first file
/// with at least one valid proxy wins. After this runs the database is the
/// only store; the legacy files are never read or written again.
fn import_legacy_files(db: &mut Db, config: &Config) {
    let db_dir = Path::new(&config.database_path)
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .map(|d| d.to_path_buf());

    let mut candidates: Vec<std::path::PathBuf> = vec![resolve_proxy_path(&config.proxy_file)];
    if let Some(dir) = &db_dir {
        candidates.push(dir.join("proxies.txt"));
    }
    candidates.push(Path::new("data/proxies.txt").to_path_buf());
    candidates.push(Path::new("proxies.txt").to_path_buf());
    candidates.dedup();

    for candidate in &candidates {
        let Ok(text) = std::fs::read_to_string(candidate) else {
            continue;
        };
        let items: Vec<(String, ProxyEntry)> = text
            .lines()
            .filter_map(|line| {
                let trimmed = line.trim();
                ProxyEntry::parse(trimmed).map(|e| (trimmed.to_string(), e))
            })
            .collect();
        if items.is_empty() {
            continue;
        }
        match db.replace_proxies(&items) {
            Ok(()) => info!(
                "Imported {} proxies from legacy file '{}'",
                items.len(),
                candidate.display()
            ),
            Err(e) => warn!("Cannot import proxies from '{}': {}", candidate.display(), e),
        }

        // Rotation mode saved by the old dashboard sits next to that file.
        let settings = candidate.with_file_name("settings.json");
        if let Ok(text) = std::fs::read_to_string(&settings) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Some(mode) = v
                    .get("rotation_mode")
                    .and_then(|x| x.as_str())
                    .and_then(RotationMode::parse)
                {
                    if db.set_setting("rotation_mode", mode.as_str()).is_ok() {
                        info!(
                            "Imported rotation mode '{}' from legacy '{}'",
                            mode.as_str(),
                            settings.display()
                        );
                    }
                }
            }
        }
        return;
    }
    info!("No legacy proxies.txt found to import; starting with an empty list");
}

/// The scheme names a proxy line may use.
fn proxy_scheme(name: &str) -> Option<&'static str> {
    match name.to_ascii_lowercase().as_str() {
        "http" => Some("http"),
        "https" => Some("https"),
        "socks4" => Some("socks4"),
        "socks5" => Some("socks5"),
        "socks5h" => Some("socks5h"),
        _ => None,
    }
}

fn is_port(token: &str) -> bool {
    token.parse::<u16>().map(|port| port > 0).unwrap_or(false)
}

/// Turns one proxy line into a URL string. Returns `None` when the line does
/// not match a known proxy format, so a line like `bad line` is rejected
/// instead of becoming host `bad` on port 3128.
fn normalize_proxy_line(raw: &str) -> Option<String> {
    if let Some((scheme, rest)) = raw.split_once("://") {
        let scheme = proxy_scheme(scheme)?;
        if rest.trim().is_empty() {
            return None;
        }
        return Some(format!("{}://{}", scheme, rest.trim()));
    }

    if raw.contains(char::is_whitespace) {
        let tokens: Vec<&str> = raw.split_whitespace().collect();
        return match tokens.as_slice() {
            [host, port] if is_port(port) => Some(format!("http://{}:{}", host, port)),
            [scheme, host, port] if is_port(port) => {
                Some(format!("{}://{}:{}", proxy_scheme(scheme)?, host, port))
            }
            [host, port, scheme] if is_port(port) => {
                Some(format!("{}://{}:{}", proxy_scheme(scheme)?, host, port))
            }
            [host, port, user, pass] if is_port(port) => {
                Some(format!("http://{}:{}@{}:{}", user, pass, host, port))
            }
            _ => None,
        };
    }

    // A bracketed IPv6 address keeps its colons; do not split on them.
    if raw.starts_with('[') {
        return Some(format!("http://{}", raw));
    }

    match raw.split(':').collect::<Vec<&str>>().as_slice() {
        [host, port] => Some(format!("http://{}:{}", host, port)),
        [host, port, user, pass] => Some(format!("http://{}:{}@{}:{}", user, pass, host, port)),
        _ => Some(format!("http://{}", raw)),
    }
}

/// `true` for an IP address or a domain name (`localhost` included).
/// Anything else, such as `bad`, is not a host a proxy can live on.
fn is_valid_host(host: &str) -> bool {
    if host.parse::<std::net::IpAddr>().is_ok() || host.eq_ignore_ascii_case("localhost") {
        return true;
    }
    let name = host.strip_suffix('.').unwrap_or(host);
    if name.is_empty() || name.len() > 253 || !name.contains('.') {
        return false;
    }
    name.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    })
}

#[cfg(test)]
mod tests {
    use super::ProxyEntry;

    fn host_port(line: &str) -> Option<(String, u16)> {
        ProxyEntry::parse(line).map(|e| (e.host, e.port))
    }

    #[test]
    fn accepts_common_formats() {
        assert_eq!(
            host_port("http://1.2.3.4:8080"),
            Some(("1.2.3.4".into(), 8080))
        );
        assert_eq!(host_port("1.2.3.4:8080"), Some(("1.2.3.4".into(), 8080)));
        assert_eq!(host_port("1.2.3.4 8080"), Some(("1.2.3.4".into(), 8080)));
        assert_eq!(
            host_port("socks5 1.2.3.4 1080"),
            Some(("1.2.3.4".into(), 1080))
        );
        assert_eq!(
            host_port("45.38.107.97:6014:user:pass"),
            Some(("45.38.107.97".into(), 6014))
        );
        assert_eq!(
            host_port("proxy.example.com:8080"),
            Some(("proxy.example.com".into(), 8080))
        );
        assert_eq!(host_port("http://[::1]:8080"), Some(("::1".into(), 8080)));
    }

    #[test]
    fn rejects_junk_lines() {
        assert!(ProxyEntry::parse("bad line").is_none());
        assert!(ProxyEntry::parse("bad").is_none());
        assert!(ProxyEntry::parse("1.2.3.4").is_none());
        assert!(ProxyEntry::parse("http://example.com").is_none());
        assert!(ProxyEntry::parse("http://1.2.3.4:0").is_none());
        assert!(ProxyEntry::parse("http://1.2.3.4:99999").is_none());
        assert!(ProxyEntry::parse("not a proxy line here").is_none());
        assert!(ProxyEntry::parse("# http://1.2.3.4:8080").is_none());
        assert!(ProxyEntry::parse("   ").is_none());
    }
}
