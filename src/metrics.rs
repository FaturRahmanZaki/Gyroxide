use anyhow::Result;
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::{body::Incoming, service::service_fn, Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use prometheus::{
    register_counter_vec, register_gauge, register_gauge_vec, register_histogram, CounterVec, Encoder,
    Gauge, GaugeVec, Histogram, TextEncoder,
};
use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::net::TcpListener;
use tracing::{error, info, warn};

use crate::config::RotationMode;
use crate::proxy_manager::{ProxyEntry, ProxyManager, ProxyType};
use crate::web;

const SESSION_COOKIE: &str = "gyroxide_session";
const SESSION_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// In-memory dashboard sessions. Logout works because the dashboard honors a
/// session cookie instead of raw Basic Auth — the browser would otherwise
/// silently resend its cached credentials forever.
struct SessionStore {
    sessions: Mutex<HashMap<String, Instant>>,
}

impl SessionStore {
    fn new() -> Self {
        Self {
            sessions: Mutex::new(HashMap::new()),
        }
    }

    fn issue(&self) -> String {
        use rand::RngCore;
        let mut bytes = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut bytes);
        let token: String = bytes.iter().map(|b| format!("{:02x}", b)).collect();

        let mut sessions = self.sessions.lock().unwrap();
        let now = Instant::now();
        sessions.retain(|_, issued| now.duration_since(*issued) < SESSION_TTL);
        sessions.insert(token.clone(), now);
        token
    }

    fn validate(&self, token: &str) -> bool {
        let sessions = self.sessions.lock().unwrap();
        sessions
            .get(token)
            .map(|issued| Instant::now().duration_since(*issued) < SESSION_TTL)
            .unwrap_or(false)
    }

    fn revoke(&self, token: &str) {
        self.sessions.lock().unwrap().remove(token);
    }
}

pub struct Metrics {
    pub requests_total: CounterVec,
    pub request_duration_seconds: Histogram,
    pub proxies_total: Gauge,
    pub proxies_alive: Gauge,
    pub proxies_dead: Gauge,
    pub proxy_failures_total: CounterVec,
    pub proxy_up: GaugeVec,
    pub rotation_mode: GaugeVec,
    pub fallback_total: CounterVec,
    pub proxy_requests_total: CounterVec,
}

impl Metrics {
    pub fn new() -> Result<Self> {
        let requests_total = register_counter_vec!(
            "gyroxide_requests_total",
            "Total HTTP/CONNECT requests handled by Gyroxide",
            &["method", "status"]
        )?;

        let request_duration_seconds = register_histogram!(
            "gyroxide_request_duration_seconds",
            "Histogram of request latencies in seconds"
        )?;

        let proxies_total = register_gauge!(
            "gyroxide_proxies_total",
            "Total configured upstream proxies"
        )?;

        let proxies_alive = register_gauge!(
            "gyroxide_proxies_alive",
            "Number of currently alive upstream proxies"
        )?;

        let proxies_dead = register_gauge!(
            "gyroxide_proxies_dead",
            "Number of currently dead upstream proxies"
        )?;

        let proxy_failures_total = register_counter_vec!(
            "gyroxide_proxy_failures_total",
            "Total failures per upstream proxy",
            &["proxy"]
        )?;

        let proxy_up = register_gauge_vec!(
            "gyroxide_proxy_up",
            "Status of upstream proxy (1 = alive, 0 = dead)",
            &["address", "protocol"]
        )?;

        let rotation_mode = register_gauge_vec!(
            "gyroxide_rotation_mode",
            "Active rotation mode (1 = active, 0 = inactive)",
            &["mode"]
        )?;

        let fallback_total = register_counter_vec!(
            "gyroxide_fallback_total",
            "Requests that moved on from a failed proxy to the next one",
            &["mode", "reason"]
        )?;

        let proxy_requests_total = register_counter_vec!(
            "gyroxide_proxy_requests_total",
            "Successful requests served per upstream proxy",
            &["address"]
        )?;

        Ok(Self {
            requests_total,
            request_duration_seconds,
            proxies_total,
            proxies_alive,
            proxies_dead,
            proxy_failures_total,
            proxy_up,
            rotation_mode,
            fallback_total,
            proxy_requests_total,
        })
    }

    pub fn set_rotation_mode(&self, mode: RotationMode) {
        for m in RotationMode::ALL {
            self.rotation_mode
                .with_label_values(&[m.as_str()])
                .set(if m == mode { 1.0 } else { 0.0 });
        }
    }

    pub fn update_proxy_stats(&self, proxies: &[ProxyEntry]) {
        let total = proxies.len();
        let alive = proxies.iter().filter(|p| p.is_alive).count();
        self.proxies_total.set(total as f64);
        self.proxies_alive.set(alive as f64);
        self.proxies_dead.set((total.saturating_sub(alive)) as f64);

        self.proxy_up.reset();
        for p in proxies {
            let proto = match p.proxy_type {
                ProxyType::Http => "http",
                ProxyType::Socks5 => "socks5",
            };
            let addr = format!("{}:{}", p.host, p.port);
            let val = if p.is_alive { 1.0 } else { 0.0 };
            self.proxy_up.with_label_values(&[&addr, proto]).set(val);
        }
    }
}

pub async fn start_metrics_server(
    port: u16,
    proxy_manager: Arc<ProxyManager>,
    metrics: Arc<Metrics>,
) -> Result<()> {
    let addr: SocketAddr = format!("0.0.0.0:{}", port).parse()?;
    let listener = TcpListener::bind(addr).await?;
    let sessions = Arc::new(SessionStore::new());
    info!("Gyroxide Web Dashboard & Metrics running on http://{}/admin", addr);

    loop {
        let (stream, _) = listener.accept().await?;
        let io = TokioIo::new(stream);
        let pm = proxy_manager.clone();
        let m = metrics.clone();
        let sessions = sessions.clone();

        tokio::spawn(async move {
            let service = service_fn(move |req: Request<Incoming>| {
                let pm = pm.clone();
                let m = m.clone();
                let sessions = sessions.clone();
                async move {
                    handle_web_request(req, pm, m, sessions).await
                }
            });

            if let Err(err) = hyper::server::conn::http1::Builder::new()
                .serve_connection(io, service)
                .await
            {
                tracing::debug!("Dashboard connection error: {}", err);
            }
        });
    }
}

async fn handle_web_request(
    req: Request<Incoming>,
    pm: Arc<ProxyManager>,
    m: Arc<Metrics>,
    sessions: Arc<SessionStore>,
) -> Result<Response<Full<Bytes>>, hyper::Error> {
    let path = req.uri().path().to_string();
    let method = req.method().clone();
    let session_cookie = session_from_headers(req.headers());
    let config = pm.config.clone();

    if method == Method::GET && path == "/metrics" {
        let entries = pm.get_proxy_entries().await;
        m.update_proxy_stats(&entries);

        let metric_families = prometheus::gather();
        let encoder = TextEncoder::new();
        let mut buffer = Vec::new();
        if let Err(e) = encoder.encode(&metric_families, &mut buffer) {
            error!("Prometheus encode error: {}", e);
            return Ok(Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .body(Full::new(Bytes::from("Encode error")))
                .unwrap());
        }

        return Ok(Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", encoder.format_type())
            .body(Full::new(Bytes::from(buffer)))
            .unwrap());
    }

    let auth_enabled = config.auth_username.is_some() && config.auth_password.is_some();
    let is_get = method == Method::GET || method == Method::HEAD;

    if is_get && web::is_public(&path) {
        if !auth_enabled && path.starts_with("/login") {
            return Ok(redirect("/admin", None));
        }
        return Ok(web::serve(&path).unwrap_or_else(|| missing_page()));
    }

    if auth_enabled {
        if method == Method::POST && path == "/admin/login" {
            let body = read_body(req).await;
            let params = parse_form(&String::from_utf8_lossy(&body));
            let username = params.iter().find(|(k, _)| k == "username").map(|(_, v)| v.as_str());
            let password = params.iter().find(|(k, _)| k == "password").map(|(_, v)| v.as_str());

            let credentials_ok = matches!(
                (&config.auth_username, &config.auth_password, username, password),
                (Some(expected_u), Some(expected_p), Some(input_u), Some(input_p))
                    if input_u == expected_u && input_p == expected_p
            );

            if credentials_ok {
                let token = sessions.issue();
                info!("Dashboard login succeeded");
                return Ok(redirect(
                    "/admin",
                    Some(format!(
                        "{}={}; HttpOnly; SameSite=Lax; Path=/",
                        SESSION_COOKIE, token
                    )),
                ));
            }
            warn!("Dashboard login failed");
            return Ok(redirect("/login?error=1", None));
        }

        if method == Method::GET && path == "/admin/logout" {
            if let Some(token) = &session_cookie {
                sessions.revoke(token);
            }
            return Ok(redirect(
                "/login",
                Some(format!(
                    "{}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0",
                    SESSION_COOKIE
                )),
            ));
        }

        let authenticated = session_cookie
            .as_deref()
            .map(|t| sessions.validate(t))
            .unwrap_or(false);
        if !authenticated {
            if path.starts_with("/api/") {
                return Ok(json_response(
                    StatusCode::UNAUTHORIZED,
                    serde_json::json!({ "error": "unauthorized" }),
                ));
            }
            return Ok(redirect("/login", None));
        }
    } else if method == Method::GET && path == "/admin/logout" {
        return Ok(redirect("/admin", None));
    }

    if path.starts_with("/api/") {
        return Ok(handle_api(req, &path, &method, pm, m).await);
    }

    if is_get {
        if path == "/" {
            return Ok(redirect("/admin", None));
        }
        if path == "/admin" || path.starts_with("/admin/") {
            return Ok(web::serve(&path).unwrap_or_else(|| missing_page()));
        }
    }

    Ok(not_found())
}

/// JSON API used by the dashboard. The caller has already passed the session
/// check.
async fn handle_api(
    req: Request<Incoming>,
    path: &str,
    method: &Method,
    pm: Arc<ProxyManager>,
    m: Arc<Metrics>,
) -> Response<Full<Bytes>> {
    let config = pm.config.clone();

    match (method.clone(), path) {
        (Method::GET, "/api/state") => {
            let entries = pm.get_proxy_entries().await;
            let raw_text = pm.get_raw_proxy_text().await;
            let alive = entries.iter().filter(|p| p.is_alive).count();
            json_response(
                StatusCode::OK,
                serde_json::json!({
                    "stats": {
                        "total": entries.len(),
                        "alive": alive,
                        "dead": entries.len() - alive,
                    },
                    "mode": pm.rotation_mode().await.as_str(),
                    "port": config.port,
                    "fallbackMs": config.fallback_timeout_ms,
                    "testTimeoutSecs": config.test_timeout_secs,
                    "testLimit": crate::proxy_manager::MAX_TEST_LINES,
                    "healthCheckUrl": config.health_check_url,
                    "healthCheckIntervalSecs": config.health_check_interval_secs,
                    "grafanaUrl": config.grafana_url,
                    "authEnabled": config.auth_username.is_some() && config.auth_password.is_some(),
                    "proxies": proxy_rows(&entries, &raw_text),
                    "rawText": raw_text,
                }),
            )
        }

        // Add (append, deduplicated) or replace the whole list. Accepts JSON
        // `{"text": "...", "mode": "append"|"replace"}`, a form body with
        // `proxies` and `mode`, or plain text (appended).
        (Method::POST, "/api/proxies") => {
            let body = read_body(req).await;
            let raw = String::from_utf8_lossy(&body).to_string();
            let (text, mode) = match serde_json::from_str::<serde_json::Value>(&raw) {
                Ok(v) if v.is_object() => (
                    v["text"].as_str().unwrap_or("").to_string(),
                    v["mode"].as_str().unwrap_or("append").to_string(),
                ),
                _ => {
                    let (proxies, mode) = parse_form_params(&raw);
                    (proxies.unwrap_or(raw), mode.unwrap_or_else(|| "append".to_string()))
                }
            };

            let result = if mode == "replace" {
                pm.update_proxies_from_text(&text)
                    .await
                    .map(|count| serde_json::json!({ "ok": true, "mode": "replace", "total": count }))
            } else {
                pm.append_proxies_from_text(&text).await.map(|(added, total)| {
                    serde_json::json!({ "ok": true, "mode": "append", "added": added, "total": total })
                })
            };
            refresh_stats(&pm, &m).await;
            api_result(result)
        }

        (Method::PUT, "/api/proxies") => {
            let v = read_json(req).await;
            let old = v["old"].as_str().unwrap_or("");
            let new = v["new"].as_str().unwrap_or("");
            let result = pm
                .edit_proxy_line(old, new)
                .await
                .map(|total| serde_json::json!({ "ok": true, "total": total }));
            refresh_stats(&pm, &m).await;
            api_result(result)
        }

        (Method::DELETE, "/api/proxies") => {
            let v = read_json(req).await;
            let lines: Vec<String> = v["lines"]
                .as_array()
                .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                .unwrap_or_default();
            let result = pm.delete_proxy_lines(&lines).await.map(|(removed, total)| {
                serde_json::json!({ "ok": true, "removed": removed, "total": total })
            });
            refresh_stats(&pm, &m).await;
            api_result(result)
        }

        // Test proxies given one per line. Runs on the server because a
        // browser cannot route a request through an arbitrary proxy.
        (Method::POST, "/api/test") => {
            let body = read_body(req).await;
            let raw = String::from_utf8_lossy(&body).to_string();
            let text = match serde_json::from_str::<serde_json::Value>(&raw) {
                Ok(v) if v.is_object() => v["text"].as_str().unwrap_or("").to_string(),
                _ => raw,
            };
            let (results, truncated) = pm.test_proxies_from_text(&text).await;
            refresh_stats(&pm, &m).await;
            json_response(
                StatusCode::OK,
                serde_json::json!({
                    "results": results,
                    "truncated": truncated,
                    "limit": crate::proxy_manager::MAX_TEST_LINES,
                }),
            )
        }

        (Method::POST, "/api/settings") => {
            let v = read_json(req).await;
            match v["mode"].as_str().and_then(RotationMode::parse) {
                Some(mode) => {
                    let result = pm.set_rotation_mode(mode).await.map(|()| {
                        m.set_rotation_mode(mode);
                        serde_json::json!({ "ok": true, "mode": mode.as_str() })
                    });
                    api_result(result)
                }
                None => json_response(
                    StatusCode::BAD_REQUEST,
                    serde_json::json!({ "ok": false, "error": "unknown mode" }),
                ),
            }
        }

        _ => json_response(
            StatusCode::NOT_FOUND,
            serde_json::json!({ "ok": false, "error": "not found" }),
        ),
    }
}

/// One row per proxy, matched back to the raw line it came from so edit,
/// copy and delete work on the exact text the user wrote.
fn proxy_rows(entries: &[ProxyEntry], proxies_txt: &str) -> Vec<serde_json::Value> {
    let lines: Vec<&str> = proxies_txt
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    let mut used = vec![false; lines.len()];

    entries
        .iter()
        .map(|entry| {
            let host_port = format!("{}:{}", entry.host, entry.port);
            let mut raw = host_port.clone();
            for (idx, line) in lines.iter().enumerate() {
                if used[idx] {
                    continue;
                }
                if let Some(parsed) = ProxyEntry::parse(line) {
                    if parsed.host == entry.host && parsed.port == entry.port {
                        used[idx] = true;
                        raw = (*line).to_string();
                        break;
                    }
                }
            }
            serde_json::json!({
                "address": host_port,
                "raw": raw,
                "protocol": match entry.proxy_type {
                    ProxyType::Http => "http",
                    ProxyType::Socks5 => "socks5",
                },
                "username": entry.username,
                "alive": entry.is_alive,
                "failCount": entry.fail_count,
            })
        })
        .collect()
}

async fn refresh_stats(pm: &ProxyManager, m: &Metrics) {
    let entries = pm.get_proxy_entries().await;
    m.update_proxy_stats(&entries);
}

fn api_result(result: Result<serde_json::Value>) -> Response<Full<Bytes>> {
    match result {
        Ok(v) => json_response(StatusCode::OK, v),
        Err(e) => json_response(
            StatusCode::BAD_REQUEST,
            serde_json::json!({ "ok": false, "error": e.to_string() }),
        ),
    }
}

async fn read_body(req: Request<Incoming>) -> Bytes {
    req.into_body()
        .collect()
        .await
        .map(|c| c.to_bytes())
        .unwrap_or_default()
}

async fn read_json(req: Request<Incoming>) -> serde_json::Value {
    let body = read_body(req).await;
    serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null)
}

fn json_response(status: StatusCode, value: serde_json::Value) -> Response<Full<Bytes>> {
    Response::builder()
        .status(status)
        .header("Content-Type", "application/json")
        .header("Cache-Control", "no-store")
        .body(Full::new(Bytes::from(value.to_string())))
        .unwrap()
}

/// 404, or the "front end not built" notice when the build output is missing.
fn missing_page() -> Response<Full<Bytes>> {
    if web::is_built() {
        not_found()
    } else {
        web::not_built()
    }
}

fn not_found() -> Response<Full<Bytes>> {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .header("Content-Type", "text/plain")
        .body(Full::new(Bytes::from("404 Not Found")))
        .unwrap()
}

fn parse_form_params(input: &str) -> (Option<String>, Option<String>) {
    let mut proxies = None;
    let mut mode = None;

    for (key, val) in parse_form(input) {
        if key == "proxies" {
            proxies = Some(val);
        } else if key == "mode" {
            mode = Some(val);
        }
    }

    (proxies, mode)
}

/// Parses an `application/x-www-form-urlencoded` body into key/value pairs.
fn parse_form(input: &str) -> Vec<(String, String)> {
    if !input.contains('=') {
        return Vec::new();
    }

    input
        .split('&')
        .filter_map(|part| {
            let (key, val) = part.split_once('=')?;
            Some((urlencoding_decode(key), urlencoding_decode(val)))
        })
        .collect()
}

fn urlencoding_decode(input: &str) -> String {
    let replaced = input.replace('+', " ");
    let mut result = Vec::new();
    let bytes = replaced.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(val) = u8::from_str_radix(std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or(""), 16) {
                result.push(val);
                i += 3;
                continue;
            }
        }
        result.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&result).to_string()
}

fn redirect(location: &str, set_cookie: Option<String>) -> Response<Full<Bytes>> {
    let mut builder = Response::builder()
        .status(StatusCode::SEE_OTHER)
        .header("Location", location);
    if let Some(cookie) = set_cookie {
        builder = builder.header("Set-Cookie", cookie);
    }
    builder
        .body(Full::new(Bytes::from(format!("Redirecting to {}", location))))
        .unwrap()
}

/// Extracts the session token from the request's `Cookie` header, if any.
fn session_from_headers(headers: &hyper::HeaderMap) -> Option<String> {
    let cookies = headers.get("cookie")?.to_str().ok()?;
    cookies.split(';').find_map(|pair| {
        let (name, value) = pair.trim().split_once('=')?;
        if name == SESSION_COOKIE {
            Some(value.to_string())
        } else {
            None
        }
    })
}
