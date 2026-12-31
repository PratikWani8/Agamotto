use axum::extract::{Path, Query, State};
use axum::Json;

use crate::api::AppState;
use crate::errors::{AgamottoError, AppResult};
use crate::models::{ApiResponse, PaginatedResponse, PaginationQuery, PolicyRule};

#[utoipa::path(
    get,
    path = "/api/v1/policies",
    params(("page" = Option<u64>, Query), ("limit" = Option<u64>, Query)),
    responses((status = 200, description = "List deterministic security policies", body = PaginatedResponse<PolicyRule>)),
    tag = "Policies"
)]
pub async fn list_policies(
    State(state): State<AppState>,
    Query(page): Query<PaginationQuery>,
) -> AppResult<Json<PaginatedResponse<PolicyRule>>> {
    let (p, l) = page.normalized();
    let policies = state.engine.list_policies()?;
    Ok(Json(PaginatedResponse::from_items(policies, p, l)))
}

#[utoipa::path(
    get,
    path = "/api/v1/policies/{id}",
    params(("id" = String, Path, description = "Policy ID")),
    responses((status = 200, description = "Policy rule details", body = ApiResponse<PolicyRule>)),
    tag = "Policies"
)]
pub async fn get_policy(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<ApiResponse<PolicyRule>>> {
    let policy = state
        .engine
        .get_policy(&id)?
        .ok_or_else(|| AgamottoError::NotFound(format!("Policy '{id}' not found")))?;
    Ok(Json(ApiResponse::ok(policy)))
}
