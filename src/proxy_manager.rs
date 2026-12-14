use anyhow::{anyhow, Context, Result};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use tokio::{
    fs,
    sync::{RwLock, Semaphore},
};
use tracing::{error, info, warn};
use url::Url;

use crate::config::{Config, RotationMode};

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
}

impl ProxyManager {
    pub async fn new(proxy_file: &str, config: Arc<Config>) -> Result<Self> {
        let proxies = load_proxies(proxy_file).await?;
        info!("Loaded {} proxies from '{}'", proxies.len(), proxy_file);

        let mode = load_saved_mode(&settings_path(proxy_file))
            .await
            .unwrap_or(config.rotation_mode);
        info!("Rotation mode: {}", mode.label());

        Ok(Self {
            proxies: Arc::new(RwLock::new(proxies)),
            index: Arc::new(AtomicUsize::new(0)),
            mode: RwLock::new(mode),
            health_clients: Arc::new(RwLock::new(HashMap::new())),
            config,
        })
    }

    pub async fn rotation_mode(&self) -> RotationMode {
        *self.mode.read().await
    }

    /// Switch the rotation mode and save it next to the proxy file, so it
    /// survives a restart. Nothing changes if the save fails.
    pub async fn set_rotation_mode(&self, mode: RotationMode) -> Result<()> {
        let mut current = self.mode.write().await;
        let json = serde_json::json!({ "rotation_mode": mode.as_str() });
        let text = serde_json::to_string_pretty(&json)? + "\n";
        write_text_file(&settings_path(&self.config.proxy_file), &text).await?;
        *current = mode;
        info!("Rotation mode set to {}", mode.label());
        Ok(())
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
        let mut proxies = self.proxies.write().await;
        if let Some(p) = proxies.iter_mut().find(|p| p.url == proxy_url) {
            p.fail_count += 1;
            if p.fail_count >= max_failures && p.is_alive {
                p.is_alive = false;
                warn!("Proxy DEAD [{}] after {} failures", proxy_url, p.fail_count);
            }
        }
    }

    pub async fn mark_alive(&self, proxy_url: &str) {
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

    pub async fn get_raw_proxy_text(&self) -> String {
        let path = resolve_proxy_path(&self.config.proxy_file);
        fs::read_to_string(&path).await.unwrap_or_default()
    }

    /// Replace the whole proxy list. The file is written first; the in-memory
    /// list only changes if the write succeeded, so disk and memory never drift
    /// apart and a failed save is reported to the caller instead of being lost
    /// on the next restart.
    pub async fn update_proxies_from_text(&self, text: &str) -> Result<usize> {
        let parsed: Vec<ProxyEntry> = text
            .lines()
            .filter_map(ProxyEntry::parse)
            .collect();

        let path = resolve_proxy_path(&self.config.proxy_file);
        let mut proxies = self.proxies.write().await;
        write_proxy_file(&path, text).await?;

        // Keep the health state of proxies that are still in the list, so an
        // edit or a delete does not revive every dead proxy.
        let mut parsed = parsed;
        for entry in parsed.iter_mut() {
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

        let count = parsed.len();
        *proxies = parsed;
        info!("Updated proxy list: {} proxies loaded", count);
        Ok(count)
    }

    /// Remove the given lines (as the user wrote them) from the proxy file.
    /// Each requested line removes one matching line. Returns (removed, total).
    pub async fn delete_proxy_lines(&self, lines: &[String]) -> Result<(usize, usize)> {
        let text = self.get_raw_proxy_text().await;
        let mut pending: Vec<&str> = lines.iter().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
        let mut kept = String::with_capacity(text.len());
        let mut removed = 0;
        for line in text.lines() {
            if let Some(pos) = pending.iter().position(|p| *p == line.trim()) {
                pending.swap_remove(pos);
                removed += 1;
                continue;
            }
            kept.push_str(line);
            kept.push('\n');
        }
        let total = self.update_proxies_from_text(&kept).await?;
        Ok((removed, total))
    }

    /// Replace one line of the proxy file with another. Fails when `old` is
    /// not in the file, `new` does not parse, or `new` points at a host:port
    /// another line already uses.
    pub async fn edit_proxy_line(&self, old: &str, new: &str) -> Result<usize> {
        let old = old.trim();
        let new = new.trim();
        let new_entry = ProxyEntry::parse(new).ok_or_else(|| anyhow!("invalid proxy format"))?;

        let text = self.get_raw_proxy_text().await;
        let mut found = false;
        let mut out = String::with_capacity(text.len() + new.len());
        for line in text.lines() {
            if !found && line.trim() == old {
                found = true;
                out.push_str(new);
            } else {
                if let Some(other) = ProxyEntry::parse(line) {
                    if other.host == new_entry.host && other.port == new_entry.port {
                        return Err(anyhow!("{}:{} is already in the list", other.host, other.port));
                    }
                }
                out.push_str(line);
            }
            out.push('\n');
        }
        if !found {
            return Err(anyhow!(
                "proxy not found in the list; proxies.txt may have changed — reload the page and try again"
            ));
        }
        self.update_proxies_from_text(&out).await
    }

    pub async fn append_proxies_from_text(&self, text: &str) -> Result<(usize, usize)> {
        let path = resolve_proxy_path(&self.config.proxy_file);
        let mut proxies = self.proxies.write().await;
        let mut existing_text = fs::read_to_string(&path).await.unwrap_or_default();

        let mut new_entries: Vec<ProxyEntry> = Vec::new();
        let mut to_append = String::new();

        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(entry) = ProxyEntry::parse(trimmed) {
                let exists = proxies
                    .iter()
                    .chain(new_entries.iter())
                    .any(|existing| existing.host == entry.host && existing.port == entry.port);
                if !exists {
                    to_append.push_str(trimmed);
                    to_append.push('\n');
                    new_entries.push(entry);
                }
            }
        }

        let added_count = new_entries.len();
        if added_count > 0 {
            if !existing_text.is_empty() && !existing_text.ends_with('\n') {
                existing_text.push('\n');
            }
            existing_text.push_str(&to_append);
            write_proxy_file(&path, &existing_text).await?;
            proxies.extend(new_entries);
        }

        let total = proxies.len();
        info!("Appended {} new proxies (total {})", added_count, total);
        Ok((added_count, total))
    }

    /// Test proxies given in `proxies.txt` format, one per line, the same way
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

/// Resolve `PROXY_FILE` to the actual file to read and write.
///
/// `PROXY_FILE` is meant to point at a file. If it points at a directory (this
/// happens when Docker bind-mounts a host path that did not exist: Docker
/// creates a directory in its place), fall back to `<dir>/proxies.txt` so
/// reads and writes still go to one well-defined file, and say so loudly.
fn resolve_proxy_path(path: &str) -> PathBuf {
    let p = Path::new(path);
    if p.is_dir() {
        p.join("proxies.txt")
    } else {
        p.to_path_buf()
    }
}

/// Write the proxy file atomically (temp file + rename) so a crash mid-write
/// never leaves a truncated list. If rename is not possible (e.g. the file
/// itself is a single-file bind mount), fall back to an in-place write.
async fn write_proxy_file(path: &Path, content: &str) -> Result<()> {
    write_text_file(path, content).await
}

/// `settings.json`, kept in the same folder as the proxy file (with Docker,
/// the mounted `data/` folder), for choices made in the dashboard.
fn settings_path(proxy_file: &str) -> PathBuf {
    resolve_proxy_path(proxy_file).with_file_name("settings.json")
}

async fn load_saved_mode(path: &Path) -> Option<RotationMode> {
    let text = fs::read_to_string(path).await.ok()?;
    let json: serde_json::Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            warn!("Ignoring unreadable settings file '{}': {}", path.display(), e);
            return None;
        }
    };
    json.get("rotation_mode")
        .and_then(|v| v.as_str())
        .and_then(RotationMode::parse)
}

async fn write_text_file(path: &Path, content: &str) -> Result<()> {
    if let Some(parent) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(parent).await.with_context(|| {
            format!("cannot create directory '{}'", parent.display())
        })?;
    }

    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);

    let atomic = async {
        fs::write(&tmp, content).await?;
        fs::rename(&tmp, path).await
    }
    .await;

    if let Err(e) = atomic {
        let _ = fs::remove_file(&tmp).await;
        warn!(
            "Atomic write of '{}' failed ({}), writing in place",
            path.display(),
            e
        );
        fs::write(path, content).await.map_err(|e| {
            error!("Failed to write '{}': {}", path.display(), e);
            anyhow!("cannot write '{}': {}", path.display(), e)
        })?;
    }
    Ok(())
}

async fn load_proxies(path: &str) -> Result<Vec<ProxyEntry>> {
    if Path::new(path).is_dir() {
        warn!(
            "PROXY_FILE '{}' is a directory, not a file; using '{}/proxies.txt'. \
             Point PROXY_FILE at a file (with Docker, mount a directory such as ./data \
             and set PROXY_FILE=data/proxies.txt).",
            path, path
        );
    }
    let file = resolve_proxy_path(path);

    let content = match fs::read_to_string(&file).await {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let example = concat!(
                "# One proxy per line, e.g.:\n",
                "# http://1.2.3.4:8080\n",
                "# socks5://user:password@5.6.7.8:1080\n",
            );
            match write_proxy_file(&file, example).await {
                Ok(()) => info!("Created example proxies file at '{}'", file.display()),
                Err(e) => warn!("Could not create proxies file at '{}': {}", file.display(), e),
            }
            return Ok(vec![]);
        }
        Err(e) => {
            return Err(anyhow!("cannot read proxies file '{}': {}", file.display(), e));
        }
    };

    let proxies: Vec<ProxyEntry> = content
        .lines()
        .filter_map(ProxyEntry::parse)
        .collect();

    if proxies.is_empty() {
        warn!("No valid proxies found in '{}'", path);
    }

    Ok(proxies)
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
