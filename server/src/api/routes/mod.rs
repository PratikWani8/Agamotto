use axum::extract::{Extension, State, WebSocketUpgrade};
use axum::response::Response;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use utoipa::OpenApi;

use crate::api::handlers::{
    agents, approvals, audit, dashboard, decisions, files, health, hooks, integrations, lineage,
    policies, sessions, sources,
};
use crate::api::openapi::ApiDoc;
use crate::api::AppState;
use crate::auth::handlers as auth_handlers;
use crate::auth::models::AuthPrincipal;
use crate::websocket::ws_handler;

async fn ws_route(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Extension(principal): Extension<AuthPrincipal>,
) -> Response {
    let session_id = match principal {
        AuthPrincipal::User { session_id, .. } => Some(session_id),
        _ => None,
    };
    ws_handler(
        ws,
        state.engine.broadcaster.clone(),
        state.engine.ledger.clone(),
        session_id,
        state.auth.config.session_idle_timeout_seconds,
    )
    .await
}

async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

pub fn build_api_routes() -> Router<AppState> {
    let auth_routes = Router::new()
        .route("/register", post(auth_handlers::register))
        .route("/login", post(auth_handlers::login))
        .route("/logout", post(auth_handlers::logout))
        .route("/logout-all", post(auth_handlers::logout_all))
        .route("/me", get(auth_handlers::me))
        .route("/mfa/enroll", post(auth_handlers::mfa_enroll))
        .route("/mfa/verify", post(auth_handlers::mfa_verify))
        .route("/mfa/disable", post(auth_handlers::mfa_disable))
        .route(
            "/mfa/recovery-codes",
            post(auth_handlers::mfa_recovery_codes),
        )
        .route("/sessions", get(auth_handlers::list_sessions))
        .route("/sessions/{id}", delete(auth_handlers::delete_session))
        .route("/password/change", post(auth_handlers::change_password))
        .route("/password/forgot", post(auth_handlers::forgot_password))
        .route("/password/reset", post(auth_handlers::reset_password))
        .route("/step-up", post(auth_handlers::step_up))
        .route("/passkeys", get(auth_handlers::list_passkeys))
        .route("/passkeys/{id}", delete(auth_handlers::delete_passkey))
        .route(
            "/passkeys/register/start",
            post(auth_handlers::passkey_register_start),
        )
        .route(
            "/passkeys/register/finish",
            post(auth_handlers::passkey_register_finish),
        )
        .route(
            "/passkeys/login/start",
            post(auth_handlers::passkey_login_start),
        )
        .route(
            "/passkeys/login/finish",
            post(auth_handlers::passkey_login_finish),
        )
        .route("/users", get(auth_handlers::list_users))
        .route("/users/{id}/role", post(auth_handlers::update_user_role))
        .route(
            "/users/{id}/status",
            post(auth_handlers::update_user_status),
        );

    let v1 = Router::new()
        // OpenAPI
        .route("/openapi.json", get(openapi_json))
        // Authentication & Authorization
        .nest("/auth", auth_routes)
        // Dashboard
        .route(
            "/dashboard/overview",
            get(dashboard::get_dashboard_overview),
        )
        // Agents
        .route("/agents", get(agents::list_agents))
        .route("/agents/register", post(agents::register_agent))
        .route("/agents/{id}", get(agents::get_agent))
        .route("/agents/{id}/sessions", get(agents::get_agent_sessions))
        // Sessions
        .route(
            "/sessions",
            get(sessions::list_sessions).post(sessions::create_session),
        )
        .route("/sessions/{id}", get(sessions::get_session))
        .route("/sessions/{id}/events", get(sessions::get_session_events))
        // Sources
        .route(
            "/sources",
            get(sources::list_sources).post(sources::create_source),
        )
        .route("/sources/{id}", get(sources::get_source))
        // Files
        .route("/files", get(files::list_files))
        .route("/files/events/rename", post(files::rename_file_event))
        .route("/files/events/delete", post(files::delete_file_event))
        .route("/files/{id}", get(files::get_file))
        .route("/files/{id}/lineage", get(files::get_file_lineage))
        // Lineage
        .route("/lineage", get(lineage::get_lineage))
        .route("/lineage/{id}", get(lineage::get_lineage_by_id))
        // Decisions
        .route("/decisions", get(decisions::list_decisions))
        .route("/decisions/evaluate", post(decisions::evaluate_decision))
        .route("/decisions/{id}", get(decisions::get_decision))
        // Approvals
        .route("/approvals", get(approvals::list_approvals))
        .route("/approvals/{id}", get(approvals::get_approval))
        .route("/approvals/{id}/approve", post(approvals::approve_approval))
        .route("/approvals/{id}/reject", post(approvals::reject_approval))
        // Audit events (append-only; no PUT/PATCH/DELETE routes exposed)
        .route("/audit-events", get(audit::list_audit_events))
        .route("/audit-events/verify", get(audit::verify_audit_chain))
        .route("/audit-events/{id}", get(audit::get_audit_event))
        // Policies
        .route("/policies", get(policies::list_policies))
        .route("/policies/{id}", get(policies::get_policy))
        // Integrations
        .route("/integrations", get(integrations::list_integrations))
        .route(
            "/integrations/register",
            post(integrations::register_integration),
        )
        .route("/integrations/{id}", get(integrations::get_integration))
        // Hooks interception endpoints
        .route("/hooks/claude-code", post(hooks::claude_code_hook))
        .route("/hooks/antigravity", post(hooks::antigravity_hook))
        .route("/hooks/event", post(hooks::unified_hook_event));

    Router::new()
        .route("/health", get(health::get_health))
        .route("/openapi.json", get(openapi_json))
        .route("/ws", get(ws_route))
        .nest("/api/v1", v1)
}
