use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{header, Method};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use subtle::ConstantTimeEq;

use crate::api::AppState;
use crate::auth::authorization::{permissions_for_role, require_permission};
use crate::auth::models::{AuthPrincipal, Permission};
use crate::auth::service::AuthService;
use crate::errors::AgamottoError;

/// Unified authentication, CSRF, and RBAC middleware.
/// Keeps machine-to-machine hook auth (`API_AUTH_TOKEN` / `APPROVAL_AUTH_TOKEN`) cleanly
/// separated from interactive dashboard user session cookies.
pub async fn auth_and_rbac_middleware(
    State(state): State<AppState>,
    mut req: Request<Body>,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();
    let method = req.method().clone();

    // Always allow CORS preflight, health, and OpenAPI schema.
    if method == Method::OPTIONS
        || path == "/health"
        || path == "/openapi.json"
        || path == "/api/v1/openapi.json"
    {
        return next.run(req).await;
    }

    // Try resolving an authenticated principal from (1) session cookie or (2) machine token.
    let cookie_name = &state.engine.config.auth.cookie_name;
    let cookie_token = extract_cookie(&req, cookie_name);
    let bearer_or_key = extract_machine_token(&req);

    let mut principal: Option<AuthPrincipal> = None;
    let mut from_cookie = false;

    if let Some(ref raw_cookie) = cookie_token {
        match state.auth.resolve_session(raw_cookie) {
            Ok(Some((session, user))) => {
                principal = Some(AuthPrincipal::User {
                    user_id: user.user_id,
                    email: user.email,
                    role: user.role,
                    permissions: permissions_for_role(user.role),
                    session_id: session.session_id,
                    csrf_token: session.csrf_token,
                    mfa_enabled: user.mfa_enabled,
                    step_up_verified_at: session.step_up_verified_at,
                });
                from_cookie = true;
            }
            Ok(None) => {}
            Err(_) => {
                return AgamottoError::Storage("Session store unavailable".into()).into_response();
            }
        }
    }

    if principal.is_none() {
        if let Some(tok) = bearer_or_key {
            let cfg = &state.engine.config;
            let is_approval_action = path.contains("/approvals/")
                && (path.ends_with("/approve") || path.ends_with("/reject"));
            let matches_approval = cfg
                .approval_auth_token
                .as_deref()
                .is_some_and(|exp| constant_time_eq(tok, exp));
            let matches_api = cfg
                .api_auth_token
                .as_deref()
                .is_some_and(|exp| constant_time_eq(tok, exp));

            if matches_approval {
                principal = Some(AuthPrincipal::Machine { can_approve: true });
            } else if matches_api {
                // Preserve legacy 401 contract when interactive auth is disabled and a dedicated approval token is configured.
                if !cfg.auth.enabled && is_approval_action && cfg.approval_auth_token.is_some() {
                    return AgamottoError::Unauthorized(
                        "Valid authorization token required for approval actions".into(),
                    )
                    .into_response();
                }
                principal = Some(AuthPrincipal::Machine {
                    can_approve: cfg.approval_auth_token.is_none(),
                });
            } else if cfg.api_auth_token.is_some() || cfg.approval_auth_token.is_some() {
                return AgamottoError::Unauthorized("Invalid API authorization token".into())
                    .into_response();
            }
        }
    }

    // Public auth entry endpoints do not require an existing session (but attach principal if present).
    let is_public_auth = matches!(
        path.as_str(),
        "/api/v1/auth/login"
            | "/api/v1/auth/register"
            | "/api/v1/auth/mfa/verify"
            | "/api/v1/auth/password/forgot"
            | "/api/v1/auth/password/reset"
            | "/api/v1/auth/passkeys/login/start"
            | "/api/v1/auth/passkeys/login/finish"
            | "/api/v1/auth/me"
    );

    if is_public_auth {
        // Attach principal when available (e.g. /auth/me or admin-invoked /auth/register).
        if let Some(p) = principal {
            req.extensions_mut().insert(p);
        } else if !state.engine.config.auth.enabled
            && state.engine.config.is_loopback()
            && state.engine.config.allow_unauthenticated_loopback
        {
            req.extensions_mut().insert(AuthPrincipal::LoopbackDev);
        }
        return next.run(req).await;
    }

    // If no principal resolved, check whether loopback dev bypass applies.
    let resolved = match principal {
        Some(p) => p,
        None => {
            let cfg = &state.engine.config;
            let is_approval_action = path.contains("/approvals/")
                && (path.ends_with("/approve") || path.ends_with("/reject"));
            let has_machine_tokens =
                cfg.api_auth_token.is_some() || cfg.approval_auth_token.is_some();

            if !cfg.auth.enabled
                && !has_machine_tokens
                && cfg.is_loopback()
                && cfg.allow_unauthenticated_loopback
            {
                AuthPrincipal::LoopbackDev
            } else if is_approval_action && has_machine_tokens && !cfg.auth.enabled {
                return AgamottoError::Unauthorized(
                    "Valid authorization token required for approval actions".into(),
                )
                .into_response();
            } else {
                return AgamottoError::Unauthorized("Authentication required".into())
                    .into_response();
            }
        }
    };

    // Enforce CSRF token validation for state-changing requests authenticated via cookies.
    if from_cookie && is_state_changing_method(&method) {
        if let AuthPrincipal::User { ref csrf_token, .. } = resolved {
            let header_csrf = req
                .headers()
                .get("x-csrf-token")
                .and_then(|v| v.to_str().ok());
            if !AuthService::verify_csrf(csrf_token, header_csrf) {
                return AgamottoError::Forbidden("Invalid or missing CSRF token".into())
                    .into_response();
            }
        }
    }

    // Enforce route-level RBAC (deny by default for unknown management routes).
    if let Some(required_perm) = required_permission_for(&method, &path) {
        if let Err(err) = require_permission(&resolved, required_perm) {
            return err.into_response();
        }
    }

    req.extensions_mut().insert(resolved);
    next.run(req).await
}

fn required_permission_for(method: &Method, path: &str) -> Option<Permission> {
    if path == "/ws" {
        return Some(Permission::WsSubscribe);
    }
    if path.starts_with("/api/v1/auth/users") {
        return if *method == Method::GET {
            Some(Permission::UsersRead)
        } else {
            Some(Permission::UsersManage)
        };
    }
    if path.starts_with("/api/v1/auth/") {
        return Some(Permission::SessionsManageOwn);
    }
    if path.starts_with("/api/v1/dashboard") {
        return Some(Permission::DashboardRead);
    }
    if path.starts_with("/api/v1/agents") {
        return if *method == Method::GET {
            Some(Permission::AgentsRead)
        } else {
            Some(Permission::AgentsWrite)
        };
    }
    if path.starts_with("/api/v1/sessions") {
        return if *method == Method::GET {
            Some(Permission::SessionsRead)
        } else {
            Some(Permission::SessionsWrite)
        };
    }
    if path.starts_with("/api/v1/sources") {
        return if *method == Method::GET {
            Some(Permission::SourcesRead)
        } else {
            Some(Permission::SourcesWrite)
        };
    }
    if path.starts_with("/api/v1/files") {
        return if *method == Method::GET {
            Some(Permission::FilesRead)
        } else {
            Some(Permission::FilesWrite)
        };
    }
    if path.starts_with("/api/v1/lineage") {
        return Some(Permission::LineageRead);
    }
    if path.starts_with("/api/v1/decisions/evaluate") {
        return Some(Permission::DecisionsEvaluate);
    }
    if path.starts_with("/api/v1/decisions") {
        return Some(Permission::DecisionsRead);
    }
    if path.contains("/approvals/") && (path.ends_with("/approve") || path.ends_with("/reject")) {
        return Some(Permission::ApprovalsResolve);
    }
    if path.starts_with("/api/v1/approvals") {
        return Some(Permission::ApprovalsRead);
    }
    if path.starts_with("/api/v1/audit-events") {
        return Some(Permission::AuditRead);
    }
    if path.starts_with("/api/v1/policies") {
        return if *method == Method::GET {
            Some(Permission::PoliciesRead)
        } else {
            Some(Permission::PoliciesWrite)
        };
    }
    if path.starts_with("/api/v1/integrations") {
        return if *method == Method::GET {
            Some(Permission::IntegrationsRead)
        } else {
            Some(Permission::IntegrationsWrite)
        };
    }
    if path.starts_with("/api/v1/hooks/") {
        return Some(Permission::DecisionsEvaluate);
    }
    None
}

fn is_state_changing_method(method: &Method) -> bool {
    matches!(
        *method,
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    )
}

fn extract_cookie(req: &Request<Body>, name: &str) -> Option<String> {
    let header_val = req.headers().get(header::COOKIE)?.to_str().ok()?;
    for part in header_val.split(';') {
        let trimmed = part.trim();
        if let Some((k, v)) = trimmed.split_once('=') {
            if k.trim() == name && !v.trim().is_empty() {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

fn extract_machine_token(req: &Request<Body>) -> Option<&str> {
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

fn constant_time_eq(a: &str, b: &str) -> bool {
    a.as_bytes().ct_eq(b.as_bytes()).into()
}
