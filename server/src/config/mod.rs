use std::net::IpAddr;
use std::path::PathBuf;
use std::str::FromStr;

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;

use crate::errors::{AgamottoError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CookieSameSiteMode {
    Lax,
    Strict,
    None,
}

#[derive(Debug, Clone)]
pub struct AuthConfig {
    pub enabled: bool,
    pub is_production: bool,
    /// 32-byte AES-256-GCM key used to encrypt TOTP MFA secrets at rest.
    /// Kept strictly outside redb and MongoDB.
    pub encryption_key: Option<[u8; 32]>,
    pub initial_admin_email: Option<String>,
    pub initial_admin_password: Option<String>,
    pub initial_admin_name: String,
    pub allow_open_registration: bool,
    pub session_ttl_seconds: i64,
    pub session_idle_timeout_seconds: i64,
    pub step_up_ttl_seconds: i64,
    pub cookie_secure: bool,
    pub cookie_name: String,
    pub cookie_samesite: CookieSameSiteMode,
    pub mfa_issuer: String,
    pub mfa_challenge_ttl_seconds: i64,
    pub password_reset_ttl_seconds: i64,
    pub auth_rate_limit_per_minute: u64,
    pub login_max_attempts: u32,
    pub login_lockout_seconds: i64,
    pub webauthn_rp_id: String,
    pub webauthn_rp_origin: String,
    pub webauthn_rp_name: String,
}

impl AuthConfig {
    pub fn from_env(is_loopback: bool) -> AppResult<Self> {
        let app_env = std::env::var("APP_ENV")
            .unwrap_or_else(|_| "development".to_string())
            .trim()
            .to_ascii_lowercase();
        let is_production = matches!(app_env.as_str(), "production" | "prod");

        let enabled = parse_env_bool("AUTH_ENABLED", true);
        let encryption_key = parse_encryption_key("AUTH_ENCRYPTION_KEY")?;

        let initial_admin_email = optional_trimmed_env("INITIAL_ADMIN_EMAIL");
        let initial_admin_password = optional_trimmed_env("INITIAL_ADMIN_PASSWORD");
        let initial_admin_name = std::env::var("INITIAL_ADMIN_NAME")
            .unwrap_or_else(|_| "Agamotto Administrator".to_string())
            .trim()
            .to_string();

        let allow_open_registration = parse_env_bool("ALLOW_OPEN_REGISTRATION", true);
        let session_ttl_seconds = parse_env_i64("SESSION_TTL_SECONDS", 86_400)?;
        let session_idle_timeout_seconds = parse_env_i64("SESSION_IDLE_TIMEOUT_SECONDS", 1_800)?;
        let step_up_ttl_seconds = parse_env_i64("STEP_UP_TTL_SECONDS", 300)?;

        // Always force Secure cookies in production.
        let cookie_secure = if is_production {
            true
        } else {
            parse_env_bool("COOKIE_SECURE", false)
        };

        let cookie_name = std::env::var("COOKIE_NAME")
            .unwrap_or_else(|_| "agamotto_session".to_string())
            .trim()
            .to_string();
        if cookie_name.is_empty() {
            return Err(AgamottoError::Config("COOKIE_NAME cannot be empty".into()));
        }

        let samesite_raw = std::env::var("COOKIE_SAMESITE")
            .unwrap_or_else(|_| "Lax".to_string())
            .trim()
            .to_ascii_lowercase();
        let cookie_samesite = match samesite_raw.as_str() {
            "lax" => CookieSameSiteMode::Lax,
            "strict" => CookieSameSiteMode::Strict,
            "none" => CookieSameSiteMode::None,
            _ => {
                return Err(AgamottoError::Config(format!(
                    "Invalid COOKIE_SAMESITE value: '{samesite_raw}' (expected Lax, Strict, or None)"
                )));
            }
        };

        if cookie_samesite == CookieSameSiteMode::None && !cookie_secure {
            return Err(AgamottoError::Config(
                "COOKIE_SAMESITE=None requires COOKIE_SECURE=true".into(),
            ));
        }

        let mfa_issuer = std::env::var("MFA_ISSUER")
            .unwrap_or_else(|_| "Agamotto".to_string())
            .trim()
            .to_string();
        let mfa_challenge_ttl_seconds = parse_env_i64("MFA_CHALLENGE_TTL_SECONDS", 300)?;
        let password_reset_ttl_seconds = parse_env_i64("PASSWORD_RESET_TTL_SECONDS", 900)?;
        let auth_rate_limit_per_minute = parse_env_u64("AUTH_RATE_LIMIT_PER_MINUTE", 20)?;
        let login_max_attempts = parse_env_u64("LOGIN_MAX_ATTEMPTS", 5)? as u32;
        let login_lockout_seconds = parse_env_i64("LOGIN_LOCKOUT_SECONDS", 900)?;

        let webauthn_rp_id = std::env::var("WEBAUTHN_RP_ID")
            .unwrap_or_else(|_| "localhost".to_string())
            .trim()
            .to_string();
        let webauthn_rp_origin = std::env::var("WEBAUTHN_RP_ORIGIN")
            .unwrap_or_else(|_| "http://localhost:5173".to_string())
            .trim()
            .to_string();
        let webauthn_rp_name = std::env::var("WEBAUTHN_RP_NAME")
            .unwrap_or_else(|_| "Agamotto Security Console".to_string())
            .trim()
            .to_string();

        let cfg = Self {
            enabled,
            is_production,
            encryption_key,
            initial_admin_email,
            initial_admin_password,
            initial_admin_name,
            allow_open_registration,
            session_ttl_seconds,
            session_idle_timeout_seconds,
            step_up_ttl_seconds,
            cookie_secure,
            cookie_name,
            cookie_samesite,
            mfa_issuer,
            mfa_challenge_ttl_seconds,
            password_reset_ttl_seconds,
            auth_rate_limit_per_minute,
            login_max_attempts,
            login_lockout_seconds,
            webauthn_rp_id,
            webauthn_rp_origin,
            webauthn_rp_name,
        };
        cfg.validate(is_loopback)?;
        Ok(cfg)
    }

    pub fn validate(&self, is_loopback: bool) -> AppResult<()> {
        if !(60..=30 * 86_400).contains(&self.session_ttl_seconds) {
            return Err(AgamottoError::Config(
                "SESSION_TTL_SECONDS must be between 60 and 2592000".into(),
            ));
        }
        if !(60..=self.session_ttl_seconds).contains(&self.session_idle_timeout_seconds) {
            return Err(AgamottoError::Config(
                "SESSION_IDLE_TIMEOUT_SECONDS must be between 60 and SESSION_TTL_SECONDS".into(),
            ));
        }
        if !(30..=3_600).contains(&self.step_up_ttl_seconds) {
            return Err(AgamottoError::Config(
                "STEP_UP_TTL_SECONDS must be between 30 and 3600".into(),
            ));
        }
        if self.login_max_attempts == 0 || self.login_max_attempts > 50 {
            return Err(AgamottoError::Config(
                "LOGIN_MAX_ATTEMPTS must be between 1 and 50".into(),
            ));
        }
        if !(60..=86_400).contains(&self.login_lockout_seconds) {
            return Err(AgamottoError::Config(
                "LOGIN_LOCKOUT_SECONDS must be between 60 and 86400".into(),
            ));
        }
        if self.is_production {
            if !self.enabled {
                return Err(AgamottoError::Config(
                    "AUTH_ENABLED cannot be false when APP_ENV=production".into(),
                ));
            }
            if self.encryption_key.is_none() {
                return Err(AgamottoError::Config(
                    "AUTH_ENCRYPTION_KEY (base64 32-byte key) is required when APP_ENV=production"
                        .into(),
                ));
            }
            if !self.cookie_secure {
                return Err(AgamottoError::Config(
                    "COOKIE_SECURE must be true when APP_ENV=production".into(),
                ));
            }
        }
        if !is_loopback && self.enabled && self.encryption_key.is_none() {
            return Err(AgamottoError::Config(
                "AUTH_ENCRYPTION_KEY is required on non-loopback bindings".into(),
            ));
        }
        Ok(())
    }

    pub fn for_testing(enabled: bool) -> Self {
        Self {
            enabled,
            is_production: false,
            encryption_key: Some([0x42u8; 32]),
            initial_admin_email: None,
            initial_admin_password: None,
            initial_admin_name: "Test Admin".to_string(),
            allow_open_registration: true,
            session_ttl_seconds: 3_600,
            session_idle_timeout_seconds: 1_800,
            step_up_ttl_seconds: 300,
            cookie_secure: false,
            cookie_name: "agamotto_session".to_string(),
            cookie_samesite: CookieSameSiteMode::Lax,
            mfa_issuer: "Agamotto-Test".to_string(),
            mfa_challenge_ttl_seconds: 300,
            password_reset_ttl_seconds: 900,
            auth_rate_limit_per_minute: 500,
            login_max_attempts: 5,
            login_lockout_seconds: 900,
            webauthn_rp_id: "localhost".to_string(),
            webauthn_rp_origin: "http://localhost:5173".to_string(),
            webauthn_rp_name: "Agamotto Test".to_string(),
        }
    }
}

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
    pub auth: AuthConfig,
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

        let mongodb_uri = optional_trimmed_env("MONGODB_URI");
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
        let api_auth_token = optional_trimmed_env("API_AUTH_TOKEN");
        let approval_auth_token = optional_trimmed_env("APPROVAL_AUTH_TOKEN");
        let allow_unauthenticated_loopback = parse_env_bool("ALLOW_UNAUTHENTICATED_LOOPBACK", true);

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

        let auth = AuthConfig::from_env(host.is_loopback())?;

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
            auth,
        };
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> AppResult<()> {
        if !self.host.is_loopback() && self.api_auth_token.is_none() && !self.auth.enabled {
            return Err(AgamottoError::Config(
                "Refusing to bind to non-loopback HOST without authentication configured".into(),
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
        if self.cors_origins.iter().any(|o| o == "*") {
            if !self.host.is_loopback() || self.auth.enabled {
                return Err(AgamottoError::Config(
                    "Wildcard CORS_ORIGINS is disallowed with cookie authentication or non-loopback bindings"
                        .into(),
                ));
            }
        }
        self.auth.validate(self.host.is_loopback())?;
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

    pub fn redacted_summary(&self) -> String {
        format!(
            "host={} port={} mongodb_configured={} mongodb_db={} data_dir={} cors={:?} policy_version={} api_auth={} approval_auth={} auth_enabled={} prod={} enc_key={} allow_unauth_loopback={}",
            self.host,
            self.port,
            self.mongodb_uri.is_some(),
            self.mongodb_database,
            self.local_data_dir.display(),
            self.cors_origins,
            self.policy_version,
            self.api_auth_token.is_some(),
            self.approval_auth_token.is_some(),
            self.auth.enabled,
            self.auth.is_production,
            self.auth.encryption_key.is_some(),
            self.allow_unauthenticated_loopback
        )
    }

    /// Minimal config for legacy non-auth unit/integration tests backed by a temp directory.
    /// Interactive dashboard auth defaults to disabled in `for_testing` so existing security
    /// engine tests remain unchanged; dedicated auth tests explicitly use `for_auth_testing`.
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
            auth: AuthConfig::for_testing(false),
        }
    }

    pub fn for_auth_testing(data_dir: PathBuf, allowed_workspaces: Vec<PathBuf>) -> Self {
        let mut cfg = Self::for_testing(data_dir, allowed_workspaces);
        cfg.auth = AuthConfig::for_testing(true);
        cfg.allow_unauthenticated_loopback = false;
        cfg
    }
}

fn optional_trimmed_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn parse_env_bool(name: &str, default: bool) -> bool {
    std::env::var(name)
        .ok()
        .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "true" | "1" | "yes"))
        .unwrap_or(default)
}

fn parse_encryption_key(name: &str) -> AppResult<Option<[u8; 32]>> {
    let Some(raw) = optional_trimmed_env(name) else {
        return Ok(None);
    };
    let bytes = if raw.len() == 64 && raw.chars().all(|c| c.is_ascii_hexdigit()) {
        hex::decode(&raw)
            .map_err(|_| AgamottoError::Config(format!("Invalid hex encoding for {name}")))?
    } else {
        BASE64
            .decode(&raw)
            .map_err(|_| AgamottoError::Config(format!("Invalid base64 encoding for {name}")))?
    };
    let key: [u8; 32] = bytes.try_into().map_err(|_| {
        AgamottoError::Config(format!("{name} must decode to exactly 32 bytes (256 bits)"))
    })?;
    Ok(Some(key))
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
