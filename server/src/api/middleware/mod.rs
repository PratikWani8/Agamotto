use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use subtle::ConstantTimeEq;

use crate::api::AppState;
use crate::errors::AgamottoError;

/// In-memory fixed-window rate limiter keyed by client IP (or "local" for unit tests).
#[derive(Clone)]
pub struct RateLimiter {
    max_per_minute: u64,
    buckets: Arc<Mutex<HashMap<String, (Instant, u64)>>>,
}

impl RateLimiter {
    pub fn new(max_per_minute: u64) -> Self {
        Self {
            max_per_minute: max_per_minute.max(1),
            buckets: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn check(&self, key: &str) -> bool {
        let now = Instant::now();
        let window = Duration::from_secs(60);
        let Ok(mut map) = self.buckets.lock() else {
            // Fail closed on poisoned lock.
            return false;
        };

        // Periodically prune expired buckets to avoid unbounded memory growth.
        if map.len() > 2048 {
            map.retain(|_, (started, _)| now.duration_since(*started) < window);
        }

        let entry = map.entry(key.to_string()).or_insert((now, 0));
        if now.duration_since(entry.0) >= window {
            *entry = (now, 1);
            return true;
        }
        if entry.1 >= self.max_per_minute {
            return false;
        }
        entry.1 += 1;
        true
    }
}

pub async fn rate_limit_middleware(
    State(state): State<AppState>,
    req: Request<Body>,
    next: Next,
) -> Response {
    if req.uri().path() == "/health" {
        return next.run(req).await;
    }

    let client_key = req
        .extensions()
        .get::<ConnectInfo<std::net::SocketAddr>>()
        .map(|ci| ci.0.ip().to_string())
        .unwrap_or_else(|| "loopback".to_string());

    if !state.rate_limiter.check(&client_key) {
        return AgamottoError::RateLimited(format!(
            "Rate limit exceeded ({} requests/min)",
            state.engine.config.rate_limit_per_minute
        ))
        .into_response();
    }

    next.run(req).await
}

pub async fn auth_middleware(
    State(state): State<AppState>,
    req: Request<Body>,
    next: Next,
) -> Response {
    let path = req.uri().path();
    // Health endpoint and OpenAPI specification remain reachable for diagnostics and client generation.
    if path == "/health" || path == "/openapi.json" || path == "/api/v1/openapi.json" {
        return next.run(req).await;
    }

    let cfg = &state.engine.config;
    let is_approval_action =
        path.contains("/approvals/") && (path.ends_with("/approve") || path.ends_with("/reject"));

    let required_token = if is_approval_action {
        cfg.approval_auth_token
            .as_deref()
            .or(cfg.api_auth_token.as_deref())
    } else {
        cfg.api_auth_token.as_deref()
    };

    match required_token {
        Some(expected) => {
            let provided = extract_token(&req);
            match provided {
                Some(tok) if constant_time_equals(tok, expected) => next.run(req).await,
                _ => {
                    if is_approval_action {
                        AgamottoError::Unauthorized(
                            "Valid authorization token required for approval actions".into(),
                        )
                        .into_response()
                    } else {
                        AgamottoError::Unauthorized("Valid API authorization token required".into())
                            .into_response()
                    }
                }
            }
        }
        None => {
            if cfg.is_loopback() && cfg.allow_unauthenticated_loopback {
                next.run(req).await
            } else {
                AgamottoError::Unauthorized(
                    "Authentication token not configured for protected access".into(),
                )
                .into_response()
            }
        }
    }
}

pub async fn security_headers_middleware(req: Request<Body>, next: Next) -> Response {
    let mut res = next.run(req).await;
    let headers = res.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    if res.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return AgamottoError::Validation("Request body exceeds maximum allowed size".into())
            .into_response();
    }
    res
}

fn extract_token(req: &Request<Body>) -> Option<&str> {
    if let Some(auth) = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    {
        if let Some(tok) = auth
            .strip_prefix("Bearer ")
            .or_else(|| auth.strip_prefix("bearer "))
        {
            return Some(tok.trim());
        }
    }
    if let Some(api_key) = req.headers().get("x-api-key").and_then(|v| v.to_str().ok()) {
        return Some(api_key.trim());
    }
    None
}

fn constant_time_equals(a: &str, b: &str) -> bool {
    a.as_bytes().ct_eq(b.as_bytes()).into()
}
