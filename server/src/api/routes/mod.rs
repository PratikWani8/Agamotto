use axum::extract::{State, WebSocketUpgrade};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};

use crate::api::handlers::{
    agents, approvals, audit, dashboard, decisions, files, health, hooks, integrations, lineage,
    policies, sessions, sources,
};
use crate::api::openapi::ApiDoc;
use crate::api::AppState;
use crate::websocket::ws_handler;
use utoipa::OpenApi;

async fn ws_route(ws: WebSocketUpgrade, State(state): State<AppState>) -> Response {
    ws_handler(ws, state.engine.broadcaster.clone()).await
}

async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

pub fn build_api_routes() -> Router<AppState> {
    let v1 = Router::new()
        // OpenAPI
        .route("/openapi.json", get(openapi_json))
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
