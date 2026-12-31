use axum::extract::State;
use axum::Json;

use crate::api::AppState;
use crate::errors::AppResult;
use crate::integrations::antigravity::{self, AntigravityHookInput};
use crate::integrations::claude_code::{self, ClaudeCodeHookInput};
use crate::integrations::{evaluate_pre_operation, HookEnforcementResult, PreOperationEvent};
use crate::models::{ApiResponse, DecisionRecord};

#[utoipa::path(
    post,
    path = "/api/v1/hooks/claude-code",
    request_body = ClaudeCodeHookInput,
    responses((status = 200, description = "Claude Code PreToolUse decision & exit code contract", body = ApiResponse<HookEnforcementResult>)),
    tag = "Hooks"
)]
pub async fn claude_code_hook(
    State(state): State<AppState>,
    Json(payload): Json<ClaudeCodeHookInput>,
) -> AppResult<Json<ApiResponse<HookEnforcementResult>>> {
    let result = claude_code::handle_hook(&state.engine, &payload)?;
    Ok(Json(ApiResponse::ok(result)))
}

#[utoipa::path(
    post,
    path = "/api/v1/hooks/antigravity",
    request_body = AntigravityHookInput,
    responses((status = 200, description = "Antigravity hooks.json camelCase PreToolUse decision contract", body = ApiResponse<HookEnforcementResult>)),
    tag = "Hooks"
)]
pub async fn antigravity_hook(
    State(state): State<AppState>,
    Json(payload): Json<AntigravityHookInput>,
) -> AppResult<Json<ApiResponse<HookEnforcementResult>>> {
    let result = antigravity::handle_hook(&state.engine, &payload)?;
    Ok(Json(ApiResponse::ok(result)))
}

#[utoipa::path(
    post,
    path = "/api/v1/hooks/event",
    request_body = PreOperationEvent,
    responses((status = 200, description = "Unified internal pre-operation event evaluation", body = ApiResponse<DecisionRecord>)),
    tag = "Hooks"
)]
pub async fn unified_hook_event(
    State(state): State<AppState>,
    Json(payload): Json<PreOperationEvent>,
) -> AppResult<Json<ApiResponse<DecisionRecord>>> {
    let decision = evaluate_pre_operation(&state.engine, payload)?;
    Ok(Json(ApiResponse::ok(decision)))
}
