use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tempfile::TempDir;
use totp_rs::{Algorithm, Secret, TOTP};
use tower::ServiceExt;

use agamotto_server::api::{build_router, AppState};
use agamotto_server::auth::models::Role;
use agamotto_server::auth::password;
use agamotto_server::config::AppConfig;
use agamotto_server::security::{AuditService, SecurityEngine};
use agamotto_server::storage::LocalLedger;
use agamotto_server::websocket::EventBroadcaster;

fn setup_auth_app() -> (TempDir, AppState, axum::Router) {
    let tmp = TempDir::new().unwrap();
    let ws = tmp.path().join("ws");
    std::fs::create_dir_all(&ws).unwrap();
    let cfg = AppConfig::for_auth_testing(tmp.path().join("data"), vec![ws]);
    let ledger = Arc::new(LocalLedger::open(&cfg.local_data_dir, &cfg.policy_version).unwrap());
    let engine = Arc::new(SecurityEngine::new(cfg, ledger, None, EventBroadcaster::new()).unwrap());
    let state = AppState::new(engine);
    let app = build_router(state.clone());
    (tmp, state, app)
}

async fn send_req(
    app: &axum::Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
    cookie: Option<&str>,
    csrf: Option<&str>,
) -> (StatusCode, Option<String>, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        builder = builder.header(header::COOKIE, c);
    }
    if let Some(t) = csrf {
        builder = builder.header("x-csrf-token", t);
    }
    let req_body = match body {
        Some(v) => {
            builder = builder.header("content-type", "application/json");
            Body::from(serde_json::to_vec(&v).unwrap())
        }
        None => Body::empty(),
    };
    let resp = app
        .clone()
        .oneshot(builder.body(req_body).unwrap())
        .await
        .unwrap();
    let status = resp.status();
    let set_cookie = resp
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(';').next().unwrap_or(s).to_string());
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, set_cookie, json)
}

#[test]
fn password_validation_and_argon2id_hashing() {
    assert!(password::validate_password("short1!", Some("a@b.com")).is_err());
    assert!(password::validate_password("Password123456!", Some("a@b.com")).is_err());
    assert!(password::validate_password("MyNameIsAlice123!", Some("alice@example.com")).is_err());
    assert!(password::validate_password("Valid$Strong#99", Some("alice@example.com")).is_ok());

    let hash = password::hash_password("Valid$Strong#99").unwrap();
    assert!(hash.starts_with("$argon2id$"));
    assert!(password::verify_password("Valid$Strong#99", &hash));
    assert!(!password::verify_password("Wrong$Strong#99", &hash));
}

#[tokio::test]
async fn unauthorized_api_and_ws_rejected_when_auth_enabled() {
    let (_tmp, _state, app) = setup_auth_app();

    let (st, _, _) = send_req(&app, "GET", "/api/v1/dashboard/overview", None, None, None).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    let (ws_st, _, _) = send_req(&app, "GET", "/ws", None, None, None).await;
    assert_eq!(ws_st, StatusCode::UNAUTHORIZED);

    let (health_st, _, health) = send_req(&app, "GET", "/health", None, None, None).await;
    assert_eq!(health_st, StatusCode::OK);
    assert_eq!(health["database"], "offline_local_only");
}

#[tokio::test]
async fn login_csrf_session_revocation_and_lockout() {
    let (_tmp, state, app) = setup_auth_app();

    // Register first user (becomes Administrator in open-reg test mode)
    let (st, _, _) = send_req(
        &app,
        "POST",
        "/api/v1/auth/register",
        Some(json!({
            "email": "admin@example.com",
            "password": "Violet!Prism#Key99",
            "display_name": "Admin User"
        })),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);

    // Wrong password & unknown email return identical generic 401 message (no enumeration)
    let (st_unknown, _, body_unknown) = send_req(
        &app,
        "POST",
        "/api/v1/auth/login",
        Some(json!({ "email": "ghost@example.com", "password": "Wrong!Password#12" })),
        None,
        None,
    )
    .await;
    let (st_wrong, _, body_wrong) = send_req(
        &app,
        "POST",
        "/api/v1/auth/login",
        Some(json!({ "email": "admin@example.com", "password": "Wrong!Password#12" })),
        None,
        None,
    )
    .await;
    assert_eq!(st_unknown, StatusCode::UNAUTHORIZED);
    assert_eq!(st_wrong, StatusCode::UNAUTHORIZED);
    assert_eq!(
        body_unknown["error"]["message"],
        body_wrong["error"]["message"]
    );

    // Exhaust lockout threshold (4 more wrong attempts -> 5 total)
    for _ in 0..4 {
        let (s, _, _) = send_req(
            &app,
            "POST",
            "/api/v1/auth/login",
            Some(json!({ "email": "admin@example.com", "password": "Wrong!Password#12" })),
            None,
            None,
        )
        .await;
        assert_eq!(s, StatusCode::UNAUTHORIZED);
    }

    // Even the correct password is temporarily locked
    let (st_locked, _, _) = send_req(
        &app,
        "POST",
        "/api/v1/auth/login",
        Some(json!({ "email": "admin@example.com", "password": "Violet!Prism#Key99" })),
        None,
        None,
    )
    .await;
    assert_eq!(st_locked, StatusCode::UNAUTHORIZED);

    // Expire the temporary lockout manually (verifying lockout is never permanent)
    let mut user = state
        .auth
        .ledger
        .get_user_by_email("admin@example.com")
        .unwrap()
        .unwrap();
    user.locked_until = Some(chrono::Utc::now() - chrono::Duration::seconds(10));
    state.auth.ledger.update_user(&user).unwrap();

    // Now login succeeds and returns HttpOnly cookie + CSRF token
    let (st_ok, cookie_opt, login_body) = send_req(
        &app,
        "POST",
        "/api/v1/auth/login",
        Some(json!({ "email": "admin@example.com", "password": "Violet!Prism#Key99" })),
        None,
        None,
    )
    .await;
    assert_eq!(st_ok, StatusCode::OK);
    let cookie = cookie_opt.expect("session cookie set");
    let csrf = login_body["data"]["csrf_token"]
        .as_str()
        .unwrap()
        .to_string();

    // State-changing request WITHOUT CSRF token MUST be rejected (403)
    let (st_no_csrf, _, _) = send_req(
        &app,
        "POST",
        "/api/v1/auth/logout",
        None,
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(st_no_csrf, StatusCode::FORBIDDEN);

    // Logout WITH valid CSRF token succeeds and immediately revokes the session
    let (st_logout, _, _) = send_req(
        &app,
        "POST",
        "/api/v1/auth/logout",
        None,
        Some(&cookie),
        Some(&csrf),
    )
    .await;
    assert_eq!(st_logout, StatusCode::OK);

    // Reusing the revoked session cookie MUST fail (401)
    let (st_after, _, _) = send_req(
        &app,
        "GET",
        "/api/v1/dashboard/overview",
        None,
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(st_after, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn mfa_enrollment_recovery_code_single_use_and_audit_integrity() {
    let (_tmp, state, app) = setup_auth_app();

    let (_, _, _) = send_req(
        &app,
        "POST",
        "/api/v1/auth/register",
        Some(json!({
            "email": "mfa@example.com",
            "password": "Strong!Mfa#User99",
            "display_name": "MFA User"
        })),
        None,
        None,
    )
    .await;

    let (_, cookie_opt, login_body) = send_req(
        &app,
        "POST",
        "/api/v1/auth/login",
        Some(json!({ "email": "mfa@example.com", "password": "Strong!Mfa#User99" })),
        None,
        None,
    )
    .await;
    let cookie = cookie_opt.unwrap();
    let csrf = login_body["data"]["csrf_token"]
        .as_str()
        .unwrap()
        .to_string();

    // Begin MFA enrollment
    let (st, _, enroll_body) = send_req(
        &app,
        "POST",
        "/api/v1/auth/mfa/enroll",
        None,
        Some(&cookie),
        Some(&csrf),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let secret_b32 = enroll_body["data"]["manual_secret"]
        .as_str()
        .unwrap()
        .to_string();

    // Stored secret inside redb must be encrypted, NOT plaintext base32!
    let stored = state
        .auth
        .ledger
        .get_user_by_email("mfa@example.com")
        .unwrap()
        .unwrap();
    assert_ne!(
        stored.mfa_pending_secret_enc.as_deref(),
        Some(secret_b32.as_str())
    );

    // Generate valid TOTP code using standard RFC 6238
    let raw = Secret::Encoded(secret_b32.clone()).to_bytes().unwrap();
    let totp = TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        raw,
        Some("Agamotto-Test".into()),
        "mfa@example.com".into(),
    )
    .unwrap();
    let valid_code = totp.generate_current().unwrap();

    // Confirm enrollment -> returns 10 single-use recovery codes
    let (st, _, confirm_body) = send_req(
        &app,
        "POST",
        "/api/v1/auth/mfa/verify",
        Some(json!({ "code": valid_code })),
        Some(&cookie),
        Some(&csrf),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let codes = confirm_body["data"]["recovery_codes"].as_array().unwrap();
    assert_eq!(codes.len(), 10);
    let one_code = codes[0].as_str().unwrap().to_string();

    // Next login requires MFA challenge
    let (st, _, ch_body) = send_req(
        &app,
        "POST",
        "/api/v1/auth/login",
        Some(json!({ "email": "mfa@example.com", "password": "Strong!Mfa#User99" })),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(ch_body["data"]["mfa_required"], true);
    let ch_tok = ch_body["data"]["mfa_challenge_token"]
        .as_str()
        .unwrap()
        .to_string();

    // Redeem single-use recovery code successfully
    let (st_rec, _, _) = send_req(
        &app,
        "POST",
        "/api/v1/auth/mfa/verify",
        Some(json!({
            "challenge_token": ch_tok,
            "code": one_code,
            "is_recovery_code": true
        })),
        None,
        None,
    )
    .await;
    assert_eq!(st_rec, StatusCode::OK);

    // Replaying the SAME recovery code on a new challenge MUST FAIL!
    let (_, _, ch_body_2) = send_req(
        &app,
        "POST",
        "/api/v1/auth/login",
        Some(json!({ "email": "mfa@example.com", "password": "Strong!Mfa#User99" })),
        None,
        None,
    )
    .await;
    let ch_tok_2 = ch_body_2["data"]["mfa_challenge_token"]
        .as_str()
        .unwrap()
        .to_string();
    let (st_replay, _, _) = send_req(
        &app,
        "POST",
        "/api/v1/auth/mfa/verify",
        Some(json!({
            "challenge_token": ch_tok_2,
            "code": one_code,
            "is_recovery_code": true
        })),
        None,
        None,
    )
    .await;
    assert_eq!(st_replay, StatusCode::UNAUTHORIZED);

    // Verify audit chain integrity & ensure NO plaintext password/secret/recovery code leaked!
    let report = AuditService::verify_chain(&state.auth.ledger).unwrap();
    assert!(report.valid);
    let all_audit =
        serde_json::to_string(&state.auth.ledger.list_audit_events_ascending().unwrap()).unwrap();
    assert!(!all_audit.contains("Strong!Mfa#User99"));
    assert!(!all_audit.contains(&secret_b32));
    assert!(!all_audit.contains(&one_code));
}

#[tokio::test]
async fn rbac_prevents_auditor_mutation_and_self_role_escalation() {
    let (_tmp, state, app) = setup_auth_app();

    // First user = Administrator
    let (_, _, admin_user) = send_req(
        &app,
        "POST",
        "/api/v1/auth/register",
        Some(json!({
            "email": "boss@example.com",
            "password": "Copper!Shield#Key88",
            "display_name": "Boss"
        })),
        None,
        None,
    )
    .await;
    let admin_id = admin_user["data"]["user_id"].as_str().unwrap().to_string();

    // Second user tries to escalate role during registration -> ignored, assigned READ_ONLY_AUDITOR
    let (_, _, aud_user) = send_req(
        &app,
        "POST",
        "/api/v1/auth/register",
        Some(json!({
            "email": "auditor@example.com",
            "password": "Amber!Watch#Key77",
            "display_name": "Auditor",
            "role": "ADMINISTRATOR"
        })),
        None,
        None,
    )
    .await;
    assert_eq!(aud_user["data"]["role"], "READ_ONLY_AUDITOR");

    // Admin logs in and cannot modify their own role
    let (_, admin_cookie, admin_login) = send_req(
        &app,
        "POST",
        "/api/v1/auth/login",
        Some(json!({ "email": "boss@example.com", "password": "Copper!Shield#Key88" })),
        None,
        None,
    )
    .await;
    let admin_csrf = admin_login["data"]["csrf_token"]
        .as_str()
        .unwrap()
        .to_string();

    let (st_self, _, _) = send_req(
        &app,
        "POST",
        &format!("/api/v1/auth/users/{admin_id}/role"),
        Some(json!({ "role": "READ_ONLY_AUDITOR" })),
        admin_cookie.as_deref(),
        Some(&admin_csrf),
    )
    .await;
    assert_eq!(st_self, StatusCode::FORBIDDEN);

    // Auditor logs in -> allowed to read dashboard, forbidden from approvals or user management
    let (_, aud_cookie, aud_login) = send_req(
        &app,
        "POST",
        "/api/v1/auth/login",
        Some(json!({ "email": "auditor@example.com", "password": "Amber!Watch#Key77" })),
        None,
        None,
    )
    .await;
    let aud_csrf = aud_login["data"]["csrf_token"]
        .as_str()
        .unwrap()
        .to_string();

    let (st_dash, _, _) = send_req(
        &app,
        "GET",
        "/api/v1/dashboard/overview",
        None,
        aud_cookie.as_deref(),
        None,
    )
    .await;
    assert_eq!(st_dash, StatusCode::OK);

    let (st_approve, _, _) = send_req(
        &app,
        "POST",
        "/api/v1/approvals/apr_any/approve",
        Some(json!({ "reviewer": "auditor" })),
        aud_cookie.as_deref(),
        Some(&aud_csrf),
    )
    .await;
    assert_eq!(st_approve, StatusCode::FORBIDDEN);

    let (st_users, _, _) = send_req(
        &app,
        "GET",
        "/api/v1/auth/users",
        None,
        aud_cookie.as_deref(),
        None,
    )
    .await;
    assert_eq!(st_users, StatusCode::FORBIDDEN);

    // Verify admin can change auditor to SecurityOperator via direct service
    let promoted = state
        .auth
        .update_user_role(
            &admin_id,
            aud_user["data"]["user_id"].as_str().unwrap(),
            Role::SecurityOperator,
        )
        .unwrap();
    assert_eq!(promoted.role, Role::SecurityOperator);
}

#[tokio::test]
async fn password_reset_single_use_and_revokes_existing_sessions() {
    let (_tmp, _state, app) = setup_auth_app();

    send_req(
        &app,
        "POST",
        "/api/v1/auth/register",
        Some(json!({
            "email": "reset@example.com",
            "password": "Strong!Old#Pass99",
            "display_name": "Reset User"
        })),
        None,
        None,
    )
    .await;

    let (_, old_cookie, _) = send_req(
        &app,
        "POST",
        "/api/v1/auth/login",
        Some(json!({ "email": "reset@example.com", "password": "Strong!Old#Pass99" })),
        None,
        None,
    )
    .await;
    let old_cookie = old_cookie.unwrap();

    // Forgot password returns dev token in non-prod
    let (st, _, forgot_body) = send_req(
        &app,
        "POST",
        "/api/v1/auth/password/forgot",
        Some(json!({ "email": "reset@example.com" })),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let reset_tok = forgot_body["data"]["dev_reset_token"]
        .as_str()
        .unwrap()
        .to_string();

    // Reset password succeeds
    let (st_rst, _, _) = send_req(
        &app,
        "POST",
        "/api/v1/auth/password/reset",
        Some(json!({ "token": reset_tok, "new_password": "BrandNew!Secure#Pass88" })),
        None,
        None,
    )
    .await;
    assert_eq!(st_rst, StatusCode::OK);

    // Old session MUST be revoked
    let (st_old, _, _) = send_req(
        &app,
        "GET",
        "/api/v1/dashboard/overview",
        None,
        Some(&old_cookie),
        None,
    )
    .await;
    assert_eq!(st_old, StatusCode::UNAUTHORIZED);

    // Reusing reset token MUST fail
    let (st_reuse, _, _) = send_req(
        &app,
        "POST",
        "/api/v1/auth/password/reset",
        Some(json!({ "token": reset_tok, "new_password": "Another!Secure#Pass77" })),
        None,
        None,
    )
    .await;
    assert_eq!(st_reuse, StatusCode::UNAUTHORIZED);
}
