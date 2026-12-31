use std::net::IpAddr;
use std::path::PathBuf;
use std::str::FromStr;

use crate::errors::{AgamottoError, AppResult};

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub host: IpAddr,
    pub port: u16,
    pub mongodb_uri: Option<String>,
    pub mongodb_database: String,
    pub local_data_dir: PathBuf,
    pub cors_origins: Vec<String>,
    pub allowed_workspaces: Vec<PathBuf>,
    pub api_auth_token: Option<String>,
    pub approval_auth_token: Option<String>,
    pub allow_unauthenticated_loopback: bool,
    pub max_request_body_bytes: usize,
    pub rate_limit_per_minute: u64,
    pub approval_ttl_seconds: i64,
    pub hook_timeout_seconds: u64,
    pub mongo_sync_interval_seconds: u64,
    pub policy_version: String,
}

impl AppConfig {
    pub fn from_env() -> AppResult<Self> {
        let _ = dotenvy::dotenv();

        let host_raw = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let host = IpAddr::from_str(host_raw.trim())
            .map_err(|_| AgamottoError::Config(format!("Invalid HOST IP address: '{host_raw}'")))?;

        let port_raw = std::env::var("PORT").unwrap_or_else(|_| "8000".to_string());
        let port = port_raw
            .trim()
            .parse::<u16>()
            .map_err(|_| AgamottoError::Config(format!("Invalid PORT value: '{port_raw}'")))?;
        if port == 0 {
            return Err(AgamottoError::Config("PORT must be greater than 0".into()));
        }

        let mongodb_uri = std::env::var("MONGODB_URI")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        let mongodb_database = std::env::var("MONGODB_DATABASE")
            .unwrap_or_else(|_| "agamotto".to_string())
            .trim()
            .to_string();
        if mongodb_database.is_empty() {
            return Err(AgamottoError::Config(
                "MONGODB_DATABASE cannot be empty".into(),
            ));
        }

        let local_data_dir = PathBuf::from(
            std::env::var("LOCAL_DATA_DIR")
                .unwrap_or_else(|_| ".agamotto".to_string())
                .trim(),
        );

        let cors_raw =
            std::env::var("CORS_ORIGINS").unwrap_or_else(|_| "http://localhost:5173".to_string());
        let cors_origins: Vec<String> = cors_raw
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if cors_origins.is_empty() {
            return Err(AgamottoError::Config(
                "CORS_ORIGINS must contain at least one origin".into(),
            ));
        }

        let allowed_workspaces = parse_workspaces_env();

        let api_auth_token = std::env::var("API_AUTH_TOKEN")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        let approval_auth_token = std::env::var("APPROVAL_AUTH_TOKEN")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        let allow_unauthenticated_loopback = std::env::var("ALLOW_UNAUTHENTICATED_LOOPBACK")
            .ok()
            .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "true" | "1" | "yes"))
            .unwrap_or(true);

        let max_request_body_bytes = parse_env_usize("MAX_REQUEST_BODY_BYTES", 1_048_576)?;
        if !(1024..=10 * 1024 * 1024).contains(&max_request_body_bytes) {
            return Err(AgamottoError::Config(
                "MAX_REQUEST_BODY_BYTES must be between 1024 and 10485760".into(),
            ));
        }

        let rate_limit_per_minute = parse_env_u64("RATE_LIMIT_PER_MINUTE", 300)?;
        if rate_limit_per_minute == 0 {
            return Err(AgamottoError::Config(
                "RATE_LIMIT_PER_MINUTE must be greater than 0".into(),
            ));
        }

        let approval_ttl_seconds = parse_env_i64("APPROVAL_TTL_SECONDS", 300)?;
        if !(10..=86_400).contains(&approval_ttl_seconds) {
            return Err(AgamottoError::Config(
                "APPROVAL_TTL_SECONDS must be between 10 and 86400".into(),
            ));
        }

        let hook_timeout_seconds = parse_env_u64("HOOK_TIMEOUT_SECONDS", 10)?;
        if !(1..=120).contains(&hook_timeout_seconds) {
            return Err(AgamottoError::Config(
                "HOOK_TIMEOUT_SECONDS must be between 1 and 120".into(),
            ));
        }

        let mongo_sync_interval_seconds = parse_env_u64("MONGO_SYNC_INTERVAL_SECONDS", 5)?;
        if mongo_sync_interval_seconds == 0 {
            return Err(AgamottoError::Config(
                "MONGO_SYNC_INTERVAL_SECONDS must be greater than 0".into(),
            ));
        }

        let policy_version = std::env::var("POLICY_VERSION")
            .unwrap_or_else(|_| "1.0.0".to_string())
            .trim()
            .to_string();
        if policy_version.is_empty() {
            return Err(AgamottoError::Config(
                "POLICY_VERSION cannot be empty".into(),
            ));
        }

        let config = Self {
            host,
            port,
            mongodb_uri,
            mongodb_database,
            local_data_dir,
            cors_origins,
            allowed_workspaces,
            api_auth_token,
            approval_auth_token,
            allow_unauthenticated_loopback,
            max_request_body_bytes,
            rate_limit_per_minute,
            approval_ttl_seconds,
            hook_timeout_seconds,
            mongo_sync_interval_seconds,
            policy_version,
        };
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> AppResult<()> {
        // Security invariant: never expose unauthenticated server on a non-loopback interface.
        if !self.host.is_loopback() && self.api_auth_token.is_none() {
            return Err(AgamottoError::Config(
                "Refusing to bind to non-loopback HOST without API_AUTH_TOKEN configured".into(),
            ));
        }
        if let Some(ref token) = self.api_auth_token {
            if token.len() < 16 {
                return Err(AgamottoError::Config(
                    "API_AUTH_TOKEN must be at least 16 characters".into(),
                ));
            }
        }
        if let Some(ref token) = self.approval_auth_token {
            if token.len() < 16 {
                return Err(AgamottoError::Config(
                    "APPROVAL_AUTH_TOKEN must be at least 16 characters".into(),
                ));
            }
        }
        if self.cors_origins.iter().any(|o| o == "*") && !self.host.is_loopback() {
            return Err(AgamottoError::Config(
                "Wildcard CORS_ORIGINS is disallowed on non-loopback bindings".into(),
            ));
        }
        Ok(())
    }

    pub fn is_loopback(&self) -> bool {
        self.host.is_loopback()
    }

    pub fn ledger_path(&self) -> PathBuf {
        self.local_data_dir.join("agamotto_ledger.redb")
    }

    pub fn audit_log_path(&self) -> PathBuf {
        self.local_data_dir.join("audit_chain.jsonl")
    }

    /// Returns a safe representation without leaking credentials or auth tokens.
    pub fn redacted_summary(&self) -> String {
        format!(
            "host={} port={} mongodb_configured={} mongodb_db={} data_dir={} cors={:?} policy_version={} api_auth={} approval_auth={} allow_unauth_loopback={}",
            self.host,
            self.port,
            self.mongodb_uri.is_some(),
            self.mongodb_database,
            self.local_data_dir.display(),
            self.cors_origins,
            self.policy_version,
            self.api_auth_token.is_some(),
            self.approval_auth_token.is_some(),
            self.allow_unauthenticated_loopback
        )
    }

    /// Minimal config for unit/integration tests backed by a temp directory.
    pub fn for_testing(data_dir: PathBuf, allowed_workspaces: Vec<PathBuf>) -> Self {
        Self {
            host: IpAddr::from_str("127.0.0.1").unwrap(),
            port: 0,
            mongodb_uri: None,
            mongodb_database: "agamotto_test".to_string(),
            local_data_dir: data_dir,
            cors_origins: vec!["http://localhost:5173".to_string()],
            allowed_workspaces,
            api_auth_token: None,
            approval_auth_token: None,
            allow_unauthenticated_loopback: true,
            max_request_body_bytes: 1_048_576,
            rate_limit_per_minute: 10_000,
            approval_ttl_seconds: 300,
            hook_timeout_seconds: 10,
            mongo_sync_interval_seconds: 60,
            policy_version: "1.0.0".to_string(),
        }
    }
}

fn parse_workspaces_env() -> Vec<PathBuf> {
    if let Ok(raw) = std::env::var("ALLOWED_WORKSPACES") {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            let sep = if cfg!(windows) { ';' } else { ':' };
            let paths: Vec<PathBuf> = trimmed
                .split(sep)
                .flat_map(|part| part.split(','))
                .map(|p| p.trim())
                .filter(|p| !p.is_empty())
                .map(PathBuf::from)
                .collect();
            if !paths.is_empty() {
                return paths;
            }
        }
    }
    std::env::current_dir().into_iter().collect()
}

fn parse_env_usize(name: &str, default: usize) -> AppResult<usize> {
    match std::env::var(name) {
        Ok(v) if !v.trim().is_empty() => v
            .trim()
            .parse::<usize>()
            .map_err(|_| AgamottoError::Config(format!("Invalid integer for {name}: '{v}'"))),
        _ => Ok(default),
    }
}

fn parse_env_u64(name: &str, default: u64) -> AppResult<u64> {
    match std::env::var(name) {
        Ok(v) if !v.trim().is_empty() => v
            .trim()
            .parse::<u64>()
            .map_err(|_| AgamottoError::Config(format!("Invalid integer for {name}: '{v}'"))),
        _ => Ok(default),
    }
}

fn parse_env_i64(name: &str, default: i64) -> AppResult<i64> {
    match std::env::var(name) {
        Ok(v) if !v.trim().is_empty() => v
            .trim()
            .parse::<i64>()
            .map_err(|_| AgamottoError::Config(format!("Invalid integer for {name}: '{v}'"))),
        _ => Ok(default),
    }
}
