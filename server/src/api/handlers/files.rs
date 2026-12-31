use axum::extract::{Path, Query, State};
use axum::Json;

use crate::api::AppState;
use crate::errors::{AgamottoError, AppResult};
use crate::models::{
    ApiResponse, FileDeleteRequest, FileRecord, FileRenameRequest, LineageGraph, PaginatedResponse,
    PaginationQuery,
};

#[utoipa::path(
    get,
    path = "/api/v1/files",
    params(("page" = Option<u64>, Query), ("limit" = Option<u64>, Query)),
    responses((status = 200, description = "List tracked files", body = PaginatedResponse<FileRecord>)),
    tag = "Files"
)]
pub async fn list_files(
    State(state): State<AppState>,
    Query(page): Query<PaginationQuery>,
) -> AppResult<Json<PaginatedResponse<FileRecord>>> {
    let (p, l) = page.normalized();
    let files = state.engine.ledger.list_files()?;
    Ok(Json(PaginatedResponse::from_items(files, p, l)))
}

#[utoipa::path(
    get,
    path = "/api/v1/files/{id}",
    params(("id" = String, Path, description = "File ID")),
    responses((status = 200, description = "File metadata and taint state", body = ApiResponse<FileRecord>)),
    tag = "Files"
)]
pub async fn get_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<ApiResponse<FileRecord>>> {
    let file = state
        .engine
        .ledger
        .get_file(&id)?
        .ok_or_else(|| AgamottoError::NotFound(format!("File '{id}' not found")))?;
    Ok(Json(ApiResponse::ok(file)))
}

#[utoipa::path(
    get,
    path = "/api/v1/files/{id}/lineage",
    params(("id" = String, Path, description = "File ID")),
    responses((status = 200, description = "Graph-ready lineage for file", body = ApiResponse<LineageGraph>)),
    tag = "Files"
)]
pub async fn get_file_lineage(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<ApiResponse<LineageGraph>>> {
    let graph = state.engine.get_file_lineage_graph(&id)?;
    Ok(Json(ApiResponse::ok(graph)))
}

#[utoipa::path(
    post,
    path = "/api/v1/files/events/rename",
    request_body = FileRenameRequest,
    responses((status = 200, description = "Lineage preserved across file rename", body = ApiResponse<FileRecord>)),
    tag = "Files"
)]
pub async fn rename_file_event(
    State(state): State<AppState>,
    Json(payload): Json<FileRenameRequest>,
) -> AppResult<Json<ApiResponse<FileRecord>>> {
    let file = state.engine.rename_file(payload)?;
    Ok(Json(ApiResponse::ok(file)))
}

#[utoipa::path(
    post,
    path = "/api/v1/files/events/delete",
    request_body = FileDeleteRequest,
    responses((status = 200, description = "File tombstoned while preserving lineage", body = ApiResponse<FileRecord>)),
    tag = "Files"
)]
pub async fn delete_file_event(
    State(state): State<AppState>,
    Json(payload): Json<FileDeleteRequest>,
) -> AppResult<Json<ApiResponse<FileRecord>>> {
    let file = state.engine.delete_file(payload)?;
    Ok(Json(ApiResponse::ok(file)))
}
