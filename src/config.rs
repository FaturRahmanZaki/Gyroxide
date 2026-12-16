use anyhow::Result;
use std::env;

/// How a request picks its upstream proxy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RotationMode {
    /// Each request takes the next alive proxy in turn.
    RoundRobin,
    /// Each request starts at the first alive proxy in list order and moves on
    /// to the next one when a proxy does not respond within the fallback timeout.
    Fallback,
}

impl RotationMode {
    pub const ALL: [RotationMode; 2] = [RotationMode::RoundRobin, RotationMode::Fallback];

    pub fn as_str(self) -> &'static str {
        match self {
            RotationMode::RoundRobin => "round_robin",
            RotationMode::Fallback => "fallback",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            RotationMode::RoundRobin => "Round robin",
            RotationMode::Fallback => "Fallback",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
            "round_robin" | "roundrobin" | "rr" => Some(RotationMode::RoundRobin),
            "fallback" | "failover" => Some(RotationMode::Fallback),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    pub port: u16,
    pub metrics_port: u16,
    pub proxy_file: String,
    /// SQLite database file: the single store for proxies and dashboard settings.
    pub database_path: String,
    pub log_file: String,
    pub health_check_interval_secs: u64,
    pub health_check_url: String,
    pub request_timeout_secs: u64,
    pub max_failures: u32,
    pub auth_username: Option<String>,
    pub auth_password: Option<String>,
    pub block_private_ips: bool,
    pub grafana_url: Option<String>,
    /// Starting rotation mode; a choice saved from the dashboard wins over it.
    pub rotation_mode: RotationMode,
    /// In fallback mode, how long a proxy gets to connect/handshake before the
    /// request moves on to the next proxy.
    pub fallback_timeout_ms: u64,
    /// Dashboard proxy test: a proxy slower than this counts as failed.
    pub test_timeout_secs: u64,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let _ = dotenvy::dotenv();

        let port = env::var("PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse::<u16>()
            .unwrap_or(8080);

        let metrics_port = env::var("METRICS_PORT")
            .unwrap_or_else(|_| "9090".to_string())
            .parse::<u16>()
            .unwrap_or(9090);

        let proxy_file = env::var("PROXY_FILE")
            .unwrap_or_else(|_| "proxies.txt".to_string());

        // `DATABASE_PATH` wins; `PROXY_FILE` is still read as a fallback so
        // an old .env keeps pointing at the legacy import file. The actual
        // database path defaults to `data/gyroxide.db`.
        let database_path = env::var("DATABASE_PATH")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| "data/gyroxide.db".to_string());

        let log_file = env::var("LOG_FILE")
            .unwrap_or_else(|_| "logs/proxy.log".to_string());

        let health_check_interval_secs = env::var("HEALTH_CHECK_INTERVAL_SECS")
            .unwrap_or_else(|_| "60".to_string())
            .parse::<u64>()
            .unwrap_or(60);

        let health_check_url = env::var("HEALTH_CHECK_URL")
            .unwrap_or_else(|_| "http://httpbin.org/ip".to_string());

        let request_timeout_secs = env::var("REQUEST_TIMEOUT_SECS")
            .unwrap_or_else(|_| "15".to_string())
            .parse::<u64>()
            .unwrap_or(15);

        let max_failures = env::var("MAX_FAILURES")
            .unwrap_or_else(|_| "3".to_string())
            .parse::<u32>()
            .unwrap_or(3);

        let auth_username = env::var("AUTH_USERNAME")
            .ok()
            .and_then(|v| {
                let trimmed = v.trim().to_string();
                if trimmed.is_empty() { None } else { Some(trimmed) }
            });

        let auth_password = env::var("AUTH_PASSWORD")
            .ok()
            .and_then(|v| {
                let trimmed = v.trim().to_string();
                if trimmed.is_empty() { None } else { Some(trimmed) }
            });

        let block_private_ips = env::var("BLOCK_PRIVATE_IPS")
            .unwrap_or_else(|_| "true".to_string())
            .parse::<bool>()
            .unwrap_or(true);

        let grafana_url = env::var("GRAFANA_URL")
            .ok()
            .and_then(|v| {
                let trimmed = v.trim().to_string();
                if trimmed.is_empty() { None } else { Some(trimmed) }
            });

        let rotation_mode = env::var("ROTATION_MODE")
            .ok()
            .and_then(|v| RotationMode::parse(&v))
            .unwrap_or(RotationMode::RoundRobin);

        let fallback_timeout_ms = env::var("FALLBACK_TIMEOUT_MS")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .filter(|ms| *ms > 0)
            .unwrap_or(1000);

        let test_timeout_secs = env::var("TEST_TIMEOUT_SECS")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .filter(|secs| *secs > 0)
            .unwrap_or(5);

        Ok(Self {
            port,
            metrics_port,
            proxy_file,
            database_path,
            log_file,
            health_check_interval_secs,
            health_check_url,
            request_timeout_secs,
            max_failures,
            auth_username,
            auth_password,
            block_private_ips,
            grafana_url,
            rotation_mode,
            fallback_timeout_ms,
            test_timeout_secs,
        })
    }
}
