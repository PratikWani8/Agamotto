use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;

use crate::api::AppState;
use crate::models::HealthResponse;

/// Reports actual subsystem health (never hardcoded).
#[utoipa::path(
    get,
    path = "/health",
    responses(
        (status = 200, description = "Subsystem health status", body = HealthResponse),
        (status = 503, description = "Security engine unhealthy", body = HealthResponse)
    ),
    tag = "Health"
)]
pub async fn get_health(State(state): State<AppState>) -> (StatusCode, Json<HealthResponse>) {
    let engine_healthy = state.engine.is_healthy();
    let database_status = match &state.engine.mongo {
        Some(mongo) => {
            if mongo.is_connected() {
                "connected"
            } else {
                "disconnected"
            }
        }
        None => "offline_local_only",
    };

    let (status_code, status_label, engine_label) = if engine_healthy {
        let label = if matches!(database_status, "disconnected") {
            "degraded"
        } else {
            "ok"
        };
        (StatusCode::OK, label, "running")
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, "unhealthy", "unavailable")
    };

    (
        status_code,
        Json(HealthResponse {
            status: status_label.to_string(),
            service: "agamotto".to_string(),
            database: database_status.to_string(),
            security_engine: engine_label.to_string(),
        }),
    )
}
