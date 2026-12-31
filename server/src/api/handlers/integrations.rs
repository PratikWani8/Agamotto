use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;

use crate::api::AppState;
use crate::errors::{AgamottoError, AppResult};
use crate::models::{
    ApiResponse, IntegrationRecord, PaginatedResponse, PaginationQuery, RegisterIntegrationRequest,
};

#[utoipa::path(
    get,
    path = "/api/v1/integrations",
    params(("page" = Option<u64>, Query), ("limit" = Option<u64>, Query)),
    responses((status = 200, description = "List registered agent integrations", body = PaginatedResponse<IntegrationRecord>)),
    tag = "Integrations"
)]
pub async fn list_integrations(
    State(state): State<AppState>,
    Query(page): Query<PaginationQuery>,
) -> AppResult<Json<PaginatedResponse<IntegrationRecord>>> {
    let (p, l) = page.normalized();
    let items = state.engine.ledger.list_integrations()?;
    Ok(Json(PaginatedResponse::from_items(items, p, l)))
}

#[utoipa::path(
    get,
    path = "/api/v1/integrations/{id}",
    params(("id" = String, Path, description = "Integration ID")),
    responses((status = 200, description = "Integration details and limitations", body = ApiResponse<IntegrationRecord>)),
    tag = "Integrations"
)]
pub async fn get_integration(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<ApiResponse<IntegrationRecord>>> {
    let item = state
        .engine
        .ledger
        .get_integration(&id)?
        .ok_or_else(|| AgamottoError::NotFound(format!("Integration '{id}' not found")))?;
    Ok(Json(ApiResponse::ok(item)))
}

#[utoipa::path(
    post,
    path = "/api/v1/integrations/register",
    request_body = RegisterIntegrationRequest,
    responses((status = 201, description = "Integration registered", body = ApiResponse<IntegrationRecord>)),
    tag = "Integrations"
)]
pub async fn register_integration(
    State(state): State<AppState>,
    Json(payload): Json<RegisterIntegrationRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<IntegrationRecord>>)> {
    let item = state.engine.register_integration(payload)?;
    Ok((StatusCode::CREATED, Json(ApiResponse::ok(item))))
}
