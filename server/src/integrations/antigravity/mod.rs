use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::errors::{AgamottoError, AppResult};
use crate::integrations::{
    action_label, derive_workspace_id, evaluate_pre_operation, HookEnforcementResult,
    PreOperationEvent,
};
use crate::models::{AgentType, DecisionRecord, OperationType, SourceType};
use crate::security::SecurityEngine;

/// Documented Antigravity `hooks.json` camelCase `PreToolUse` payload.
#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityToolCall {
    pub id: Option<String>,
    pub name: String,
    #[serde(default)]
    pub args: serde_json::Value,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityHookInput {
    pub conversation_id: String,
    #[serde(default)]
    pub workspace_paths: Vec<String>,
    pub transcript_path: Option<String>,
    pub artifact_directory_path: Option<String>,
    pub model_name: Option<String>,
    pub last_user_input: Option<String>,
    pub hook_event_name: String,
    pub cwd: Option<String>,
    pub tool_call: Option<AntigravityToolCall>,
    pub step_idx: Option<u64>,
    /// Optional Agamotto extension fields.
    pub agent_id: Option<String>,
    pub workspace_id: Option<String>,
    pub approval_id: Option<String>,
}

/// Strict camelCase protojson response expected by Antigravity `PreToolUse`.
/// IMPORTANT: Antigravity user/workspace hooks MUST exit 0 and emit valid JSON with `decision`.
/// Non-zero exit codes in user/workspace `hooks.json` fail open in the host runtime.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AntigravityHookOutput {
    pub decision: String,
    pub reason: String,
}

pub fn parse_event(input: &AntigravityHookInput) -> AppResult<PreOperationEvent> {
    if input.conversation_id.trim().is_empty() {
        return Err(AgamottoError::Validation(
            "Antigravity hook missing conversationId".into(),
        ));
    }

    let workspace_hint = input
        .workspace_paths
        .first()
        .map(String::as_str)
        .or(input.cwd.as_deref());
    let workspace_id = input
        .workspace_id
        .clone()
        .unwrap_or_else(|| derive_workspace_id(workspace_hint));

    let Some(ref tc) = input.tool_call else {
        return Ok(PreOperationEvent {
            agent_id: input
                .agent_id
                .clone()
                .unwrap_or_else(|| "antigravity".to_string()),
            agent_type: AgentType::Antigravity,
            session_id: input.conversation_id.clone(),
            workspace_id,
            hook_event_name: input.hook_event_name.clone(),
            tool_name: String::new(),
            operation: OperationType::ReadFile,
            target_resource: None,
            source_resource: None,
            command: None,
            destination: None,
            source_type: None,
            source_ids: Vec::new(),
            approval_id: input.approval_id.clone(),
            metadata: serde_json::json!({
                "adapter": "antigravity",
                "hook_event_name": input.hook_event_name,
            }),
        });
    };

    let tool = tc.name.trim();
    let path_arg = tc
        .args
        .get("Path")
        .or_else(|| tc.args.get("path"))
        .or_else(|| tc.args.get("file_path"))
        .and_then(|v| v.as_str())
        .map(ToString::to_string);
    let command = tc
        .args
        .get("CommandLine")
        .or_else(|| tc.args.get("command"))
        .and_then(|v| v.as_str())
        .map(ToString::to_string);
    let query = tc
        .args
        .get("query")
        .and_then(|v| v.as_str())
        .map(ToString::to_string);

    let (operation, target_resource, source_resource, destination, source_type) =
        match tool.to_ascii_lowercase().as_str() {
            "read_file" | "view_file" => (
                OperationType::ReadFile,
                path_arg.clone(),
                path_arg,
                None,
                None,
            ),
            "write_file" => (OperationType::WriteFile, path_arg, None, None, None),
            "edit_file" => (OperationType::EditFile, path_arg, None, None, None),
            "run_command" => (OperationType::ExecuteCommand, None, None, None, None),
            "search_web" => (
                OperationType::FetchExternalSource,
                None,
                query,
                None,
                Some(SourceType::ExternalWeb),
            ),
            "delete_file" => (OperationType::DeleteFile, path_arg, None, None, None),
            _ => (OperationType::Unknown, path_arg, None, None, None),
        };

    Ok(PreOperationEvent {
        agent_id: input
            .agent_id
            .clone()
            .unwrap_or_else(|| "antigravity".to_string()),
        agent_type: AgentType::Antigravity,
        session_id: input.conversation_id.clone(),
        workspace_id,
        hook_event_name: input.hook_event_name.clone(),
        tool_name: tool.to_string(),
        operation,
        target_resource,
        source_resource,
        command,
        destination,
        source_type,
        source_ids: Vec::new(),
        approval_id: input.approval_id.clone(),
        metadata: serde_json::json!({
            "adapter": "antigravity",
            "tool_name": tool,
            "tool_call_id": tc.id,
            "step_idx": input.step_idx,
            "model_name": input.model_name,
        }),
    })
}

pub fn handle_hook(
    engine: &SecurityEngine,
    input: &AntigravityHookInput,
) -> AppResult<HookEnforcementResult> {
    if input.hook_event_name == "SessionStart" {
        let workspace_hint = input
            .workspace_paths
            .first()
            .map(String::as_str)
            .or(input.cwd.as_deref());
        let workspace_id = input
            .workspace_id
            .clone()
            .unwrap_or_else(|| derive_workspace_id(workspace_hint));
        let agent = engine.ensure_agent_exists(
            input.agent_id.as_deref().unwrap_or("antigravity"),
            &workspace_id,
            AgentType::Antigravity,
        )?;
        let _ =
            engine.ensure_session_exists(&agent.agent_id, &input.conversation_id, &workspace_id)?;
    }

    let event = parse_event(input)?;
    let decision = evaluate_pre_operation(engine, event)?;
    Ok(format_enforcement_result(decision))
}

pub fn format_enforcement_result(decision: DecisionRecord) -> HookEnforcementResult {
    let output = AntigravityHookOutput {
        decision: action_label(decision.action).to_string(),
        reason: decision.explanation.clone(),
    };
    // Always exit 0 for Antigravity hooks so the explicit JSON decision is honored.
    HookEnforcementResult {
        decision,
        exit_code: 0,
        stderr_message: None,
        agent_response: serde_json::to_value(output).unwrap_or_default(),
    }
}

pub fn fail_closed_output(reason: &str) -> (i32, AntigravityHookOutput) {
    (
        0,
        AntigravityHookOutput {
            decision: "deny".to_string(),
            reason: format!("Agamotto fail-closed block: {reason}"),
        },
    )
}
