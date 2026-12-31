use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;

use crate::api::AppState;
use crate::errors::{AgamottoError, AppResult};
use crate::models::{
    ApiResponse, AuditEvent, CreateSessionRequest, PaginatedResponse, PaginationQuery, Session,
};

#[utoipa::path(
    get,
    path = "/api/v1/sessions",
    params(("page" = Option<u64>, Query), ("limit" = Option<u64>, Query)),
    responses((status = 200, description = "List sessions", body = PaginatedResponse<Session>)),
    tag = "Sessions"
)]
pub async fn list_sessions(
    State(state): State<AppState>,
    Query(page): Query<PaginationQuery>,
) -> AppResult<Json<PaginatedResponse<Session>>> {
    let (p, l) = page.normalized();
    let sessions = state.engine.ledger.list_sessions()?;
    Ok(Json(PaginatedResponse::from_items(sessions, p, l)))
}

#[utoipa::path(
    get,
    path = "/api/v1/sessions/{id}",
    params(("id" = String, Path, description = "Session ID")),
    responses((status = 200, description = "Session details", body = ApiResponse<Session>)),
    tag = "Sessions"
)]
pub async fn get_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<ApiResponse<Session>>> {
    let session = state
        .engine
        .ledger
        .get_session(&id)?
        .ok_or_else(|| AgamottoError::NotFound(format!("Session '{id}' not found")))?;
    Ok(Json(ApiResponse::ok(session)))
}

#[utoipa::path(
    get,
    path = "/api/v1/sessions/{id}/events",
    params(("id" = String, Path, description = "Session ID"), ("page" = Option<u64>, Query), ("limit" = Option<u64>, Query)),
    responses((status = 200, description = "Audit events for session", body = PaginatedResponse<AuditEvent>)),
    tag = "Sessions"
)]
pub async fn get_session_events(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(page): Query<PaginationQuery>,
) -> AppResult<Json<PaginatedResponse<AuditEvent>>> {
    if state.engine.ledger.get_session(&id)?.is_none() {
        return Err(AgamottoError::NotFound(format!("Session '{id}' not found")));
    }
    let (p, l) = page.normalized();
    let mut events: Vec<AuditEvent> = state
        .engine
        .ledger
        .list_audit_events_ascending()?
        .into_iter()
        .filter(|e| e.session_id.as_deref() == Some(id.as_str()))
        .collect();
    events.reverse();
    Ok(Json(PaginatedResponse::from_items(events, p, l)))
}

#[utoipa::path(
    post,
    path = "/api/v1/sessions",
    request_body = CreateSessionRequest,
    responses((status = 201, description = "Session created", body = ApiResponse<Session>)),
    tag = "Sessions"
)]
pub async fn create_session(
    State(state): State<AppState>,
    Json(payload): Json<CreateSessionRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<Session>>)> {
    let session = state.engine.create_session(payload)?;
    Ok((StatusCode::CREATED, Json(ApiResponse::ok(session))))
}
