pub mod antigravity;
pub mod claude_code;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::errors::AppResult;
use crate::models::{
    AgentType, DecisionAction, DecisionRecord, EvaluateDecisionRequest, OperationType, SourceType,
};
use crate::security::SecurityEngine;

/// Common internal pre-operation event format shared across all agent hook adapters.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PreOperationEvent {
    pub agent_id: String,
    pub agent_type: AgentType,
    pub session_id: String,
    pub workspace_id: String,
    pub hook_event_name: String,
    pub tool_name: String,
    pub operation: OperationType,
    pub target_resource: Option<String>,
    pub source_resource: Option<String>,
    pub command: Option<String>,
    pub destination: Option<String>,
    pub source_type: Option<SourceType>,
    #[serde(default)]
    pub source_ids: Vec<String>,
    pub approval_id: Option<String>,
    #[serde(default)]
    pub metadata: serde_json::Value,
}

/// Shared enforcement result derived from a deterministic policy decision.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HookEnforcementResult {
    pub decision: DecisionRecord,
    pub exit_code: i32,
    pub stderr_message: Option<String>,
    pub agent_response: serde_json::Value,
}

/// Processes a normalized `PreOperationEvent` through the central deterministic SecurityEngine.
pub fn evaluate_pre_operation(
    engine: &SecurityEngine,
    event: PreOperationEvent,
) -> AppResult<DecisionRecord> {
    let agent =
        engine.ensure_agent_exists(&event.agent_id, &event.workspace_id, event.agent_type)?;
    let _session =
        engine.ensure_session_exists(&agent.agent_id, &event.session_id, &event.workspace_id)?;

    engine.evaluate_decision(EvaluateDecisionRequest {
        agent_id: agent.agent_id,
        session_id: event.session_id,
        workspace_id: event.workspace_id,
        operation: event.operation,
        target_resource: event.target_resource,
        source_resource: event.source_resource,
        command: event.command,
        destination: event.destination,
        source_type: event.source_type,
        source_ids: event.source_ids,
        approval_id: event.approval_id,
        metadata: event.metadata,
    })
}

pub fn action_label(action: DecisionAction) -> &'static str {
    match action {
        DecisionAction::Act => "allow",
        DecisionAction::Ask => "ask",
        DecisionAction::Refuse => "deny",
    }
}

/// Helper to derive a safe, valid workspace_id from a `cwd` or `workspace_paths` hint.
pub fn derive_workspace_id(workspace_path: Option<&str>) -> String {
    let Some(raw) = workspace_path.map(str::trim).filter(|s| !s.is_empty()) else {
        return "default-workspace".to_string();
    };
    let name = raw
        .replace('\\', "/")
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("default-workspace")
        .to_string();
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '-'
            }
        })
        .collect();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        "default-workspace".to_string()
    } else {
        cleaned.chars().take(120).collect()
    }
}
