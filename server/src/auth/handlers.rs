use axum::extract::{ConnectInfo, Extension, Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::Json;
use axum_extra::extract::CookieJar;
use chrono::{Duration, Utc};

use crate::api::AppState;
use crate::auth::authorization::{has_permission, is_step_up_valid, require_step_up, require_user};
use crate::auth::models::{
    AuthMeResponse, AuthPrincipal, ForgotPasswordRequest, ForgotPasswordResponse,
    GenericMessageResponse, LoginRequest, LoginResponse, MfaDisableRequest, MfaEnrollResponse,
    MfaVerifyRequest, PasskeyChallengeResponse, PasskeyLoginFinishRequest,
    PasskeyLoginStartRequest, PasskeyRegisterFinishRequest, PasskeyRegisterStartRequest,
    PasswordChangeRequest, Permission, PublicPasskey, PublicUser, RecoveryCodesRequest,
    RecoveryCodesResponse, RegisterUserRequest, ResetPasswordRequest, SessionInfo, StepUpRequest,
    StepUpResponse, UpdateAccountStatusRequest, UpdateRoleRequest,
};
use crate::auth::sessions::{build_clear_cookie, build_session_cookie};
use crate::auth::AuthService;
use crate::errors::{AgamottoError, AppResult};
use crate::models::ApiResponse;

fn request_meta(
    headers: &HeaderMap,
    connect_info: Option<ConnectInfo<std::net::SocketAddr>>,
) -> (Option<String>, Option<String>) {
    let ip = connect_info.map(|c| c.0.ip().to_string()).or_else(|| {
        headers
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split(',').next())
            .map(|s| s.trim().to_string())
    });
    let ua = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(ToString::to_string);
    (ip, ua)
}

pub async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    connect_info: Option<Extension<ConnectInfo<std::net::SocketAddr>>>,
    principal: Option<Extension<AuthPrincipal>>,
    Json(payload): Json<RegisterUserRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<PublicUser>>)> {
    let (ip, _) = request_meta(&headers, connect_info.map(|e| e.0));
    let is_admin = principal
        .as_ref()
        .is_some_and(|p| has_permission(&p.0, Permission::UsersManage));

    let user = state.auth.register_user(
        &payload.email,
        &payload.password,
        &payload.display_name,
        payload.role,
        is_admin,
        ip.as_deref(),
    )?;
    Ok((StatusCode::CREATED, Json(ApiResponse::ok(user))))
}

pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    connect_info: Option<Extension<ConnectInfo<std::net::SocketAddr>>>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<(CookieJar, Json<ApiResponse<LoginResponse>>)> {
    let (ip, ua) = request_meta(&headers, connect_info.map(|e| e.0));
    let res = state
        .auth
        .login(&payload.email, &payload.password, ip, ua)?;

    if res.mfa_required {
        return Ok((
            jar,
            Json(ApiResponse::ok(LoginResponse {
                mfa_required: true,
                mfa_challenge_token: res.mfa_challenge_token,
                csrf_token: None,
                user: None,
            })),
        ));
    }

    let raw_token = res
        .raw_session_token
        .ok_or_else(|| AgamottoError::Internal("Missing session token".into()))?;
    let session = res
        .session
        .ok_or_else(|| AgamottoError::Internal("Missing session record".into()))?;
    let cookie = build_session_cookie(raw_token, &state.auth.config);

    Ok((
        jar.add(cookie),
        Json(ApiResponse::ok(LoginResponse {
            mfa_required: false,
            mfa_challenge_token: None,
            csrf_token: Some(session.csrf_token),
            user: res.user,
        })),
    ))
}

pub async fn logout(
    State(state): State<AppState>,
    jar: CookieJar,
    Extension(principal): Extension<AuthPrincipal>,
) -> AppResult<(CookieJar, Json<ApiResponse<GenericMessageResponse>>)> {
    if let AuthPrincipal::User {
        user_id,
        session_id,
        ..
    } = principal
    {
        state.auth.logout(&session_id, &user_id)?;
    }
    let clear = build_clear_cookie(&state.auth.config);
    Ok((
        jar.add(clear),
        Json(ApiResponse::ok(GenericMessageResponse {
            message: "Logged out successfully".into(),
        })),
    ))
}

pub async fn logout_all(
    State(state): State<AppState>,
    jar: CookieJar,
    Extension(principal): Extension<AuthPrincipal>,
) -> AppResult<(CookieJar, Json<ApiResponse<GenericMessageResponse>>)> {
    let (user_id, _, _, session_id) = require_user(&principal)?;
    require_step_up(&principal, state.auth.config.step_up_ttl_seconds)?;
    let count = state.auth.logout_all(user_id, session_id)?;
    let clear = build_clear_cookie(&state.auth.config);
    Ok((
        jar.add(clear),
        Json(ApiResponse::ok(GenericMessageResponse {
            message: format!("Signed out from {count} active session(s)"),
        })),
    ))
}

pub async fn me(
    State(state): State<AppState>,
    principal: Option<Extension<AuthPrincipal>>,
) -> AppResult<Json<ApiResponse<AuthMeResponse>>> {
    let cfg = &state.auth.config;
    match principal.map(|p| p.0) {
        Some(AuthPrincipal::User {
            user_id,
            csrf_token,
            step_up_verified_at,
            ..
        }) => {
            let user = state
                .auth
                .ledger
                .get_user(&user_id)?
                .ok_or_else(|| AgamottoError::Unauthorized("Account not found".into()))?;
            let now = Utc::now();
            let valid = is_step_up_valid(step_up_verified_at, cfg.step_up_ttl_seconds, now);
            let expires_at = if valid {
                step_up_verified_at.map(|ts| ts + Duration::seconds(cfg.step_up_ttl_seconds))
            } else {
                None
            };
            Ok(Json(ApiResponse::ok(AuthMeResponse {
                auth_enabled: cfg.enabled,
                authenticated: true,
                user: Some(AuthService::to_public_user(&user)),
                csrf_token: Some(csrf_token),
                step_up_valid: valid,
                step_up_expires_at: expires_at,
                passkeys_enabled: state.auth.passkeys_enabled(),
                allow_open_registration: true,
            })))
        }
        _ => Ok(Json(ApiResponse::ok(AuthMeResponse {
            auth_enabled: cfg.enabled,
            authenticated: false,
            user: None,
            csrf_token: None,
            step_up_valid: false,
            step_up_expires_at: None,
            passkeys_enabled: state.auth.passkeys_enabled(),
            allow_open_registration: true,
        }))),
    }
}

pub async fn mfa_enroll(
    State(state): State<AppState>,
    Extension(principal): Extension<AuthPrincipal>,
) -> AppResult<Json<ApiResponse<MfaEnrollResponse>>> {
    let (user_id, _, _, _) = require_user(&principal)?;
    let data = state.auth.enroll_mfa(user_id)?;
    Ok(Json(ApiResponse::ok(data)))
}

/// Dual-purpose MFA verification:
/// - If `challenge_token` is present: completes login MFA challenge and sets session cookie.
/// - If omitted: confirms pending MFA enrollment for the authenticated user and returns 10 single-use recovery codes.
pub async fn mfa_verify(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    connect_info: Option<Extension<ConnectInfo<std::net::SocketAddr>>>,
    principal: Option<Extension<AuthPrincipal>>,
    Json(payload): Json<MfaVerifyRequest>,
) -> AppResult<(CookieJar, Json<ApiResponse<serde_json::Value>>)> {
    if let Some(ref challenge_token) = payload.challenge_token {
        let (ip, ua) = request_meta(&headers, connect_info.map(|e| e.0));
        let (raw_token, session, user) = state.auth.verify_login_mfa(
            challenge_token,
            &payload.code,
            payload.is_recovery_code,
            ip,
            ua,
        )?;
        let cookie = build_session_cookie(raw_token, &state.auth.config);
        return Ok((
            jar.add(cookie),
            Json(ApiResponse::ok(serde_json::json!({
                "verified": true,
                "csrf_token": session.csrf_token,
                "user": user
            }))),
        ));
    }

    let Some(Extension(p)) = principal else {
        return Err(AgamottoError::Unauthorized(
            "Authentication required".into(),
        ));
    };
    let (user_id, _, _, _) = require_user(&p)?;
    let recovery_codes = state.auth.confirm_mfa_enrollment(user_id, &payload.code)?;
    Ok((
        jar,
        Json(ApiResponse::ok(serde_json::json!({
            "verified": true,
            "mfa_enabled": true,
            "recovery_codes": recovery_codes
        }))),
    ))
}

pub async fn mfa_disable(
    State(state): State<AppState>,
    Extension(principal): Extension<AuthPrincipal>,
    Json(payload): Json<MfaDisableRequest>,
) -> AppResult<Json<ApiResponse<GenericMessageResponse>>> {
    let (user_id, _, _, _) = require_user(&principal)?;
    state
        .auth
        .disable_mfa(user_id, &payload.password, &payload.code)?;
    Ok(Json(ApiResponse::ok(GenericMessageResponse {
        message: "MFA disabled successfully".into(),
    })))
}

pub async fn mfa_recovery_codes(
    State(state): State<AppState>,
    Extension(principal): Extension<AuthPrincipal>,
    Json(payload): Json<RecoveryCodesRequest>,
) -> AppResult<Json<ApiResponse<RecoveryCodesResponse>>> {
    let (user_id, _, _, _) = require_user(&principal)?;
    let codes = state.auth.regenerate_recovery_codes(
        user_id,
        &payload.password,
        payload.code.as_deref(),
    )?;
    Ok(Json(ApiResponse::ok(RecoveryCodesResponse {
        recovery_codes: codes,
    })))
}

pub async fn list_sessions(
    State(state): State<AppState>,
    Extension(principal): Extension<AuthPrincipal>,
) -> AppResult<Json<ApiResponse<Vec<SessionInfo>>>> {
    let (user_id, _, _, current_session_id) = require_user(&principal)?;
    let sessions = state.auth.list_user_sessions(user_id, current_session_id)?;
    Ok(Json(ApiResponse::ok(sessions)))
}

pub async fn delete_session(
    State(state): State<AppState>,
    Extension(principal): Extension<AuthPrincipal>,
    Path(id): Path<String>,
) -> AppResult<Json<ApiResponse<GenericMessageResponse>>> {
    let (user_id, _, _, _) = require_user(&principal)?;
    let is_admin = has_permission(&principal, Permission::SessionsManageAll);
    state.auth.revoke_user_session(user_id, &id, is_admin)?;
    Ok(Json(ApiResponse::ok(GenericMessageResponse {
        message: "Session revoked".into(),
    })))
}

pub async fn change_password(
    State(state): State<AppState>,
    jar: CookieJar,
    Extension(principal): Extension<AuthPrincipal>,
    Json(payload): Json<PasswordChangeRequest>,
) -> AppResult<(CookieJar, Json<ApiResponse<serde_json::Value>>)> {
    let (user_id, _, _, session_id) = require_user(&principal)?;
    let (new_raw, new_session) = state.auth.change_password(
        user_id,
        session_id,
        &payload.current_password,
        &payload.new_password,
        payload.mfa_code.as_deref(),
    )?;
    let cookie = build_session_cookie(new_raw, &state.auth.config);
    Ok((
        jar.add(cookie),
        Json(ApiResponse::ok(serde_json::json!({
            "message": "Password changed successfully",
            "csrf_token": new_session.csrf_token
        }))),
    ))
}

pub async fn forgot_password(
    State(state): State<AppState>,
    Json(payload): Json<ForgotPasswordRequest>,
) -> AppResult<Json<ApiResponse<ForgotPasswordResponse>>> {
    let res = state.auth.forgot_password(&payload.email)?;
    Ok(Json(ApiResponse::ok(res)))
}

pub async fn reset_password(
    State(state): State<AppState>,
    Json(payload): Json<ResetPasswordRequest>,
) -> AppResult<Json<ApiResponse<GenericMessageResponse>>> {
    state
        .auth
        .reset_password(&payload.token, &payload.new_password)?;
    Ok(Json(ApiResponse::ok(GenericMessageResponse {
        message: "Password reset successful. Please sign in with your new password.".into(),
    })))
}

pub async fn step_up(
    State(state): State<AppState>,
    Extension(principal): Extension<AuthPrincipal>,
    Json(payload): Json<StepUpRequest>,
) -> AppResult<Json<ApiResponse<StepUpResponse>>> {
    let (user_id, _, _, session_id) = require_user(&principal)?;
    let expires_at = state.auth.step_up(
        user_id,
        session_id,
        &payload.password,
        payload.mfa_code.as_deref(),
    )?;
    Ok(Json(ApiResponse::ok(StepUpResponse {
        verified: true,
        expires_at,
    })))
}

// ---- Passkey Endpoints ----
pub async fn passkey_register_start(
    State(state): State<AppState>,
    Extension(principal): Extension<AuthPrincipal>,
    Json(_payload): Json<PasskeyRegisterStartRequest>,
) -> AppResult<Json<ApiResponse<PasskeyChallengeResponse>>> {
    let (user_id, _, _, _) = require_user(&principal)?;
    let (challenge_id, options) = state.auth.start_passkey_register(user_id)?;
    Ok(Json(ApiResponse::ok(PasskeyChallengeResponse {
        challenge_id,
        options,
    })))
}

pub async fn passkey_register_finish(
    State(state): State<AppState>,
    Extension(principal): Extension<AuthPrincipal>,
    Json(payload): Json<PasskeyRegisterFinishRequest>,
) -> AppResult<Json<ApiResponse<PublicPasskey>>> {
    let (user_id, _, _, _) = require_user(&principal)?;
    let pk = state.auth.finish_passkey_register(
        user_id,
        &payload.challenge_id,
        &payload.label,
        &payload.credential,
    )?;
    Ok(Json(ApiResponse::ok(pk)))
}

pub async fn passkey_login_start(
    State(state): State<AppState>,
    Json(payload): Json<PasskeyLoginStartRequest>,
) -> AppResult<Json<ApiResponse<PasskeyChallengeResponse>>> {
    let email = payload
        .email
        .as_deref()
        .ok_or_else(|| AgamottoError::Validation("Email is required for passkey sign-in".into()))?;
    let (challenge_id, options) = state.auth.start_passkey_login(email)?;
    Ok(Json(ApiResponse::ok(PasskeyChallengeResponse {
        challenge_id,
        options,
    })))
}

pub async fn passkey_login_finish(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    connect_info: Option<Extension<ConnectInfo<std::net::SocketAddr>>>,
    Json(payload): Json<PasskeyLoginFinishRequest>,
) -> AppResult<(CookieJar, Json<ApiResponse<LoginResponse>>)> {
    let (ip, ua) = request_meta(&headers, connect_info.map(|e| e.0));
    let (raw_token, session, user) =
        state
            .auth
            .finish_passkey_login(&payload.challenge_id, &payload.credential, ip, ua)?;
    let cookie = build_session_cookie(raw_token, &state.auth.config);
    Ok((
        jar.add(cookie),
        Json(ApiResponse::ok(LoginResponse {
            mfa_required: false,
            mfa_challenge_token: None,
            csrf_token: Some(session.csrf_token),
            user: Some(user),
        })),
    ))
}

pub async fn list_passkeys(
    State(state): State<AppState>,
    Extension(principal): Extension<AuthPrincipal>,
) -> AppResult<Json<ApiResponse<Vec<PublicPasskey>>>> {
    let (user_id, _, _, _) = require_user(&principal)?;
    let items = state.auth.list_passkeys(user_id)?;
    Ok(Json(ApiResponse::ok(items)))
}

pub async fn delete_passkey(
    State(state): State<AppState>,
    Extension(principal): Extension<AuthPrincipal>,
    Path(id): Path<String>,
) -> AppResult<Json<ApiResponse<GenericMessageResponse>>> {
    let (user_id, _, _, _) = require_user(&principal)?;
    state.auth.revoke_passkey(user_id, &id)?;
    Ok(Json(ApiResponse::ok(GenericMessageResponse {
        message: "Passkey revoked".into(),
    })))
}

// ---- Admin User Management ----
pub async fn list_users(
    State(state): State<AppState>,
) -> AppResult<Json<ApiResponse<Vec<PublicUser>>>> {
    let users = state.auth.list_users()?;
    Ok(Json(ApiResponse::ok(users)))
}

pub async fn update_user_role(
    State(state): State<AppState>,
    Extension(principal): Extension<AuthPrincipal>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateRoleRequest>,
) -> AppResult<Json<ApiResponse<PublicUser>>> {
    let (actor_id, _, _, _) = require_user(&principal)?;
    require_step_up(&principal, state.auth.config.step_up_ttl_seconds)?;
    let updated = state.auth.update_user_role(actor_id, &id, payload.role)?;
    Ok(Json(ApiResponse::ok(updated)))
}

pub async fn update_user_status(
    State(state): State<AppState>,
    Extension(principal): Extension<AuthPrincipal>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateAccountStatusRequest>,
) -> AppResult<Json<ApiResponse<PublicUser>>> {
    let (actor_id, _, _, _) = require_user(&principal)?;
    require_step_up(&principal, state.auth.config.step_up_ttl_seconds)?;
    let updated = state
        .auth
        .update_user_status(actor_id, &id, payload.status)?;
    Ok(Json(ApiResponse::ok(updated)))
}
