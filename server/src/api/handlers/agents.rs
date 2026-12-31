use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;

use crate::api::AppState;
use crate::errors::{AgamottoError, AppResult};
use crate::models::{
    Agent, ApiResponse, PaginatedResponse, PaginationQuery, RegisterAgentRequest, Session,
};

#[utoipa::path(
    get,
    path = "/api/v1/agents",
    params(("page" = Option<u64>, Query), ("limit" = Option<u64>, Query)),
    responses((status = 200, description = "List registered agents", body = PaginatedResponse<Agent>)),
    tag = "Agents"
)]
pub async fn list_agents(
    State(state): State<AppState>,
    Query(page): Query<PaginationQuery>,
) -> AppResult<Json<PaginatedResponse<Agent>>> {
    let (p, l) = page.normalized();
    let agents = state.engine.ledger.list_agents()?;
    Ok(Json(PaginatedResponse::from_items(agents, p, l)))
}

#[utoipa::path(
    get,
    path = "/api/v1/agents/{id}",
    params(("id" = String, Path, description = "Agent ID")),
    responses((status = 200, description = "Agent details", body = ApiResponse<Agent>)),
    tag = "Agents"
)]
pub async fn get_agent(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<ApiResponse<Agent>>> {
    let agent = state
        .engine
        .ledger
        .get_agent(&id)?
        .ok_or_else(|| AgamottoError::NotFound(format!("Agent '{id}' not found")))?;
    Ok(Json(ApiResponse::ok(agent)))
}

#[utoipa::path(
    get,
    path = "/api/v1/agents/{id}/sessions",
    params(("id" = String, Path, description = "Agent ID"), ("page" = Option<u64>, Query), ("limit" = Option<u64>, Query)),
    responses((status = 200, description = "Sessions belonging to agent", body = PaginatedResponse<Session>)),
    tag = "Agents"
)]
pub async fn get_agent_sessions(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(page): Query<PaginationQuery>,
) -> AppResult<Json<PaginatedResponse<Session>>> {
    if state.engine.ledger.get_agent(&id)?.is_none() {
        return Err(AgamottoError::NotFound(format!("Agent '{id}' not found")));
    }
    let (p, l) = page.normalized();
    let sessions: Vec<Session> = state
        .engine
        .ledger
        .list_sessions()?
        .into_iter()
        .filter(|s| s.agent_id == id)
        .collect();
    Ok(Json(PaginatedResponse::from_items(sessions, p, l)))
}

#[utoipa::path(
    post,
    path = "/api/v1/agents/register",
    request_body = RegisterAgentRequest,
    responses((status = 201, description = "Agent registered", body = ApiResponse<Agent>)),
    tag = "Agents"
)]
pub async fn register_agent(
    State(state): State<AppState>,
    Json(payload): Json<RegisterAgentRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<Agent>>)> {
    let agent = state.engine.register_agent(payload)?;
    Ok((StatusCode::CREATED, Json(ApiResponse::ok(agent))))
}
