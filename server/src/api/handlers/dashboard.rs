use axum::extract::State;
use axum::Json;

use crate::api::AppState;
use crate::errors::AppResult;
use crate::models::{ApiResponse, DashboardOverview};

#[utoipa::path(
    get,
    path = "/api/v1/dashboard/overview",
    responses((status = 200, description = "Aggregated dashboard overview from real stored records", body = ApiResponse<DashboardOverview>)),
    tag = "Dashboard"
)]
pub async fn get_dashboard_overview(
    State(state): State<AppState>,
) -> AppResult<Json<ApiResponse<DashboardOverview>>> {
    let overview = state.engine.get_dashboard_overview()?;
    Ok(Json(ApiResponse::ok(overview)))
}
