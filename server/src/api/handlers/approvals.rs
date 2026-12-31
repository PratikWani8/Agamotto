use axum::extract::{Extension, Path, Query, State};
use axum::Json;
use chrono::Utc;

use crate::api::AppState;
use crate::approvals::ApprovalService;
use crate::auth::authorization::require_step_up;
use crate::auth::models::AuthPrincipal;
use crate::errors::{AgamottoError, AppResult};
use crate::models::{
    ApiResponse, ApprovalActionRequest, ApprovalRecord, PaginatedResponse, PaginationQuery,
};

#[utoipa::path(
    get,
    path = "/api/v1/approvals",
    params(("page" = Option<u64>, Query), ("limit" = Option<u64>, Query)),
    responses((status = 200, description = "List human approval requests", body = PaginatedResponse<ApprovalRecord>)),
    tag = "Approvals"
)]
pub async fn list_approvals(
    State(state): State<AppState>,
    Query(page): Query<PaginationQuery>,
) -> AppResult<Json<PaginatedResponse<ApprovalRecord>>> {
    let _ = ApprovalService::expire_overdue(&state.engine.ledger, Utc::now());
    let (p, l) = page.normalized();
    let approvals = state.engine.ledger.list_approvals()?;
    Ok(Json(PaginatedResponse::from_items(approvals, p, l)))
}

#[utoipa::path(
    get,
    path = "/api/v1/approvals/{id}",
    params(("id" = String, Path, description = "Approval ID")),
    responses((status = 200, description = "Approval details", body = ApiResponse<ApprovalRecord>)),
    tag = "Approvals"
)]
pub async fn get_approval(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<ApiResponse<ApprovalRecord>>> {
    let _ = ApprovalService::expire_overdue(&state.engine.ledger, Utc::now());
    let approval = state
        .engine
        .ledger
        .get_approval(&id)?
        .ok_or_else(|| AgamottoError::NotFound(format!("Approval '{id}' not found")))?;
    Ok(Json(ApiResponse::ok(approval)))
}

#[utoipa::path(
    post,
    path = "/api/v1/approvals/{id}/approve",
    params(("id" = String, Path, description = "Approval ID")),
    request_body = ApprovalActionRequest,
    responses((status = 200, description = "Approval granted once (does not auto-execute operation)", body = ApiResponse<ApprovalRecord>)),
    tag = "Approvals"
)]
pub async fn approve_approval(
    State(state): State<AppState>,
    Extension(principal): Extension<AuthPrincipal>,
    Path(id): Path<String>,
    Json(payload): Json<ApprovalActionRequest>,
) -> AppResult<Json<ApiResponse<ApprovalRecord>>> {
    require_step_up(&principal, state.auth.config.step_up_ttl_seconds)?;
    let record = state
        .engine
        .approve_request(&id, &payload.reviewer, payload.note)?;
    Ok(Json(ApiResponse::ok(record)))
}

#[utoipa::path(
    post,
    path = "/api/v1/approvals/{id}/reject",
    params(("id" = String, Path, description = "Approval ID")),
    request_body = ApprovalActionRequest,
    responses((status = 200, description = "Approval rejected", body = ApiResponse<ApprovalRecord>)),
    tag = "Approvals"
)]
pub async fn reject_approval(
    State(state): State<AppState>,
    Extension(principal): Extension<AuthPrincipal>,
    Path(id): Path<String>,
    Json(payload): Json<ApprovalActionRequest>,
) -> AppResult<Json<ApiResponse<ApprovalRecord>>> {
    require_step_up(&principal, state.auth.config.step_up_ttl_seconds)?;
    let record = state
        .engine
        .reject_request(&id, &payload.reviewer, payload.note)?;
    Ok(Json(ApiResponse::ok(record)))
}
