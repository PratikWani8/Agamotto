use axum::extract::{Path, Query, State};
use axum::Json;

use crate::api::AppState;
use crate::errors::{AgamottoError, AppResult};
use crate::models::{ApiResponse, AuditEvent, AuditIntegrityReport, AuditQuery, PaginatedResponse};
use crate::security::audit::AuditService;

#[utoipa::path(
    get,
    path = "/api/v1/audit-events",
    params(
        ("page" = Option<u64>, Query),
        ("limit" = Option<u64>, Query),
        ("agent_id" = Option<String>, Query),
        ("session_id" = Option<String>, Query),
        ("decision" = Option<String>, Query),
        ("category" = Option<String>, Query),
        ("from" = Option<String>, Query),
        ("to" = Option<String>, Query)
    ),
    responses((status = 200, description = "Paginated tamper-evident audit events", body = PaginatedResponse<AuditEvent>)),
    tag = "Audit"
)]
pub async fn list_audit_events(
    State(state): State<AppState>,
    Query(query): Query<AuditQuery>,
) -> AppResult<Json<PaginatedResponse<AuditEvent>>> {
    let items = AuditService::query(&state.engine.ledger, &query)?;
    Ok(Json(PaginatedResponse::from_items(
        items,
        query.page,
        query.limit,
    )))
}

#[utoipa::path(
    get,
    path = "/api/v1/audit-events/verify",
    responses((status = 200, description = "Verify SHA-256 hash chain integrity of append-only audit log", body = ApiResponse<AuditIntegrityReport>)),
    tag = "Audit"
)]
pub async fn verify_audit_chain(
    State(state): State<AppState>,
) -> AppResult<Json<ApiResponse<AuditIntegrityReport>>> {
    let report = AuditService::verify_chain(&state.engine.ledger)?;
    Ok(Json(ApiResponse::ok(report)))
}

#[utoipa::path(
    get,
    path = "/api/v1/audit-events/{id}",
    params(("id" = String, Path, description = "Audit event ID")),
    responses((status = 200, description = "Audit event details", body = ApiResponse<AuditEvent>)),
    tag = "Audit"
)]
pub async fn get_audit_event(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<ApiResponse<AuditEvent>>> {
    let event = state
        .engine
        .ledger
        .get_audit_event(&id)?
        .ok_or_else(|| AgamottoError::NotFound(format!("Audit event '{id}' not found")))?;
    Ok(Json(ApiResponse::ok(event)))
}
