use axum::extract::{Path, Query, State};
use axum::Json;

use crate::api::AppState;
use crate::errors::{AgamottoError, AppResult};
use crate::models::{ApiResponse, LineageFilter, LineageGraph, LineageRecord};

#[utoipa::path(
    get,
    path = "/api/v1/lineage",
    params(
        ("workspace_id" = Option<String>, Query),
        ("agent_id" = Option<String>, Query),
        ("session_id" = Option<String>, Query),
        ("file_id" = Option<String>, Query),
        ("source_id" = Option<String>, Query),
        ("taint_state" = Option<String>, Query)
    ),
    responses((status = 200, description = "Filtered graph-ready lineage nodes and edges", body = ApiResponse<LineageGraph>)),
    tag = "Lineage"
)]
pub async fn get_lineage(
    State(state): State<AppState>,
    Query(filter): Query<LineageFilter>,
) -> AppResult<Json<ApiResponse<LineageGraph>>> {
    let graph = state.engine.get_lineage_graph(&filter)?;
    Ok(Json(ApiResponse::ok(graph)))
}

#[utoipa::path(
    get,
    path = "/api/v1/lineage/{id}",
    params(("id" = String, Path, description = "Lineage record ID")),
    responses((status = 200, description = "Specific lineage record", body = ApiResponse<LineageRecord>)),
    tag = "Lineage"
)]
pub async fn get_lineage_by_id(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<ApiResponse<LineageRecord>>> {
    let rec = state
        .engine
        .ledger
        .get_lineage(&id)?
        .ok_or_else(|| AgamottoError::NotFound(format!("Lineage record '{id}' not found")))?;
    Ok(Json(ApiResponse::ok(rec)))
}
