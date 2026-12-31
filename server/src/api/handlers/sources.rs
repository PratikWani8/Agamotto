use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;

use crate::api::AppState;
use crate::errors::{AgamottoError, AppResult};
use crate::models::{
    ApiResponse, CreateSourceRequest, PaginatedResponse, PaginationQuery, SourceRecord,
};

#[utoipa::path(
    get,
    path = "/api/v1/sources",
    params(("page" = Option<u64>, Query), ("limit" = Option<u64>, Query)),
    responses((status = 200, description = "List classified sources", body = PaginatedResponse<SourceRecord>)),
    tag = "Sources"
)]
pub async fn list_sources(
    State(state): State<AppState>,
    Query(page): Query<PaginationQuery>,
) -> AppResult<Json<PaginatedResponse<SourceRecord>>> {
    let (p, l) = page.normalized();
    let sources = state.engine.ledger.list_sources()?;
    Ok(Json(PaginatedResponse::from_items(sources, p, l)))
}

#[utoipa::path(
    get,
    path = "/api/v1/sources/{id}",
    params(("id" = String, Path, description = "Source ID")),
    responses((status = 200, description = "Source details", body = ApiResponse<SourceRecord>)),
    tag = "Sources"
)]
pub async fn get_source(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<ApiResponse<SourceRecord>>> {
    let source = state
        .engine
        .ledger
        .get_source(&id)?
        .ok_or_else(|| AgamottoError::NotFound(format!("Source '{id}' not found")))?;
    Ok(Json(ApiResponse::ok(source)))
}

#[utoipa::path(
    post,
    path = "/api/v1/sources",
    request_body = CreateSourceRequest,
    responses((status = 201, description = "Source classified and registered", body = ApiResponse<SourceRecord>)),
    tag = "Sources"
)]
pub async fn create_source(
    State(state): State<AppState>,
    Json(payload): Json<CreateSourceRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<SourceRecord>>)> {
    let source = state.engine.register_source(payload)?;
    Ok((StatusCode::CREATED, Json(ApiResponse::ok(source))))
}
