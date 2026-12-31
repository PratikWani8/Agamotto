use axum::extract::{Path, Query, State};
use axum::Json;

use crate::api::AppState;
use crate::errors::{AgamottoError, AppResult};
use crate::models::{
    ApiResponse, DecisionRecord, EvaluateDecisionRequest, PaginatedResponse, PaginationQuery,
};

#[utoipa::path(
    get,
    path = "/api/v1/decisions",
    params(("page" = Option<u64>, Query), ("limit" = Option<u64>, Query)),
    responses((status = 200, description = "List policy decisions", body = PaginatedResponse<DecisionRecord>)),
    tag = "Decisions"
)]
pub async fn list_decisions(
    State(state): State<AppState>,
    Query(page): Query<PaginationQuery>,
) -> AppResult<Json<PaginatedResponse<DecisionRecord>>> {
    let (p, l) = page.normalized();
    let decisions = state.engine.ledger.list_decisions()?;
    Ok(Json(PaginatedResponse::from_items(decisions, p, l)))
}

#[utoipa::path(
    get,
    path = "/api/v1/decisions/{id}",
    params(("id" = String, Path, description = "Decision ID")),
    responses((status = 200, description = "Decision details", body = ApiResponse<DecisionRecord>)),
    tag = "Decisions"
)]
pub async fn get_decision(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<ApiResponse<DecisionRecord>>> {
    let decision = state
        .engine
        .ledger
        .get_decision(&id)?
        .ok_or_else(|| AgamottoError::NotFound(format!("Decision '{id}' not found")))?;
    Ok(Json(ApiResponse::ok(decision)))
}

#[utoipa::path(
    post,
    path = "/api/v1/decisions/evaluate",
    request_body = EvaluateDecisionRequest,
    responses((status = 200, description = "Deterministic policy evaluation outcome (ACT, ASK, or REFUSE)", body = ApiResponse<DecisionRecord>)),
    tag = "Decisions"
)]
pub async fn evaluate_decision(
    State(state): State<AppState>,
    Json(payload): Json<EvaluateDecisionRequest>,
) -> AppResult<Json<ApiResponse<DecisionRecord>>> {
    let decision = state.engine.evaluate_decision(payload)?;
    Ok(Json(ApiResponse::ok(decision)))
}
