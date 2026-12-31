use axum_extra::extract::cookie::{Cookie, SameSite};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::{DateTime, Duration, Utc};
use rand::rngs::OsRng;
use rand::RngCore;
use sha2::{Digest, Sha256};
use time::Duration as TimeDuration;
use uuid::Uuid;

use crate::auth::models::{AuthSession, Role, SessionInfo};
use crate::config::{AuthConfig, CookieSameSiteMode};

/// Generates a 256-bit cryptographically random URL-safe opaque token.
pub fn generate_opaque_token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Hashes an opaque token with SHA-256 so raw session/reset/challenge tokens are never stored at rest.
pub fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"agamotto-token-v1:");
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn create_session_record(
    user_id: &str,
    role: Role,
    ip_address: Option<String>,
    user_agent: Option<String>,
    mfa_verified: bool,
    step_up_verified_at: Option<DateTime<Utc>>,
    cfg: &AuthConfig,
) -> (String, AuthSession) {
    let raw_token = generate_opaque_token();
    let token_hash = hash_token(&raw_token);
    let csrf_token = generate_opaque_token();
    let now = Utc::now();
    let expires_at = now + Duration::seconds(cfg.session_ttl_seconds);
    let (device_label, browser_label) = parse_user_agent(user_agent.as_deref());

    let session = AuthSession {
        session_id: format!("authses_{}", Uuid::new_v4().simple()),
        token_hash,
        user_id: user_id.to_string(),
        role,
        csrf_token,
        ip_address,
        user_agent,
        device_label,
        browser_label,
        mfa_verified,
        step_up_verified_at,
        created_at: now,
        last_activity_at: now,
        expires_at,
        revoked: false,
        revoked_at: None,
    };
    (raw_token, session)
}

pub fn is_session_valid(session: &AuthSession, now: DateTime<Utc>, idle_timeout_secs: i64) -> bool {
    if session.revoked {
        return false;
    }
    if now >= session.expires_at {
        return false;
    }
    let idle_cutoff = session.last_activity_at + Duration::seconds(idle_timeout_secs);
    if now >= idle_cutoff {
        return false;
    }
    true
}

pub fn to_session_info(session: &AuthSession, current_session_id: &str) -> SessionInfo {
    SessionInfo {
        session_id: session.session_id.clone(),
        device_label: session.device_label.clone(),
        browser_label: session.browser_label.clone(),
        ip_address: session.ip_address.clone(),
        mfa_verified: session.mfa_verified,
        is_current: session.session_id == current_session_id,
        created_at: session.created_at,
        last_activity_at: session.last_activity_at,
        expires_at: session.expires_at,
    }
}

pub fn build_session_cookie(raw_token: String, cfg: &AuthConfig) -> Cookie<'static> {
    let same_site = match cfg.cookie_samesite {
        CookieSameSiteMode::Lax => SameSite::Lax,
        CookieSameSiteMode::Strict => SameSite::Strict,
        CookieSameSiteMode::None => SameSite::None,
    };
    Cookie::build((cfg.cookie_name.clone(), raw_token))
        .path("/")
        .http_only(true)
        .secure(cfg.cookie_secure)
        .same_site(same_site)
        .max_age(TimeDuration::seconds(cfg.session_ttl_seconds))
        .build()
}

pub fn build_clear_cookie(cfg: &AuthConfig) -> Cookie<'static> {
    let same_site = match cfg.cookie_samesite {
        CookieSameSiteMode::Lax => SameSite::Lax,
        CookieSameSiteMode::Strict => SameSite::Strict,
        CookieSameSiteMode::None => SameSite::None,
    };
    Cookie::build((cfg.cookie_name.clone(), String::new()))
        .path("/")
        .http_only(true)
        .secure(cfg.cookie_secure)
        .same_site(same_site)
        .max_age(TimeDuration::ZERO)
        .build()
}

fn parse_user_agent(ua: Option<&str>) -> (String, String) {
    let Some(raw) = ua.map(str::trim).filter(|s| !s.is_empty()) else {
        return ("Unknown Device".into(), "Unknown Browser".into());
    };
    let lower = raw.to_ascii_lowercase();

    let device = if lower.contains("windows") {
        "Windows"
    } else if lower.contains("macintosh") || lower.contains("mac os") {
        "macOS"
    } else if lower.contains("android") {
        "Android"
    } else if lower.contains("iphone") || lower.contains("ipad") {
        "iOS"
    } else if lower.contains("linux") {
        "Linux"
    } else {
        "Desktop / Client"
    };

    let browser = if lower.contains("edg/") {
        "Edge"
    } else if lower.contains("chrome/") {
        "Chrome"
    } else if lower.contains("firefox/") {
        "Firefox"
    } else if lower.contains("safari/") && !lower.contains("chrome/") {
        "Safari"
    } else if lower.contains("curl/") {
        "curl"
    } else {
        "Browser"
    };

    (device.to_string(), browser.to_string())
}
