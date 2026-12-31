use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::errors::{AgamottoError, AppResult};
use crate::integrations::{
    action_label, derive_workspace_id, evaluate_pre_operation, HookEnforcementResult,
    PreOperationEvent,
};
use crate::models::{AgentType, DecisionAction, DecisionRecord, OperationType, SourceType};
use crate::security::SecurityEngine;

/// Documented Claude Code `PreToolUse` stdin hook payload.
/// Accepts standard snake_case fields sent by the Claude Code CLI.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ClaudeCodeHookInput {
    pub session_id: String,
    pub hook_event_name: String,
    #[serde(default)]
    pub tool_name: String,
    #[serde(default)]
    pub tool_input: serde_json::Value,
    pub cwd: Option<String>,
    pub transcript_path: Option<String>,
    pub permission_mode: Option<String>,
    pub tool_use_id: Option<String>,
    /// Optional Agamotto extensions for multi-agent identity / approval pass-through.
    pub agent_id: Option<String>,
    pub workspace_id: Option<String>,
    pub approval_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ClaudeCodeHookSpecificOutput {
    #[serde(rename = "hookEventName")]
    pub hook_event_name: String,
    #[serde(rename = "permissionDecision")]
    pub permission_decision: String,
    #[serde(rename = "permissionDecisionReason")]
    pub permission_decision_reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ClaudeCodeHookOutput {
    #[serde(rename = "hookSpecificOutput")]
    pub hook_specific_output: ClaudeCodeHookSpecificOutput,
}

/// Converts a Claude Code hook payload into Agamotto's normalized `PreOperationEvent`.
pub fn parse_event(input: &ClaudeCodeHookInput) -> AppResult<PreOperationEvent> {
    if input.session_id.trim().is_empty() {
        return Err(AgamottoError::Validation(
            "Claude Code hook missing session_id".into(),
        ));
    }

    let workspace_id = input
        .workspace_id
        .clone()
        .unwrap_or_else(|| derive_workspace_id(input.cwd.as_deref()));

    let tool = input.tool_name.trim();
    let file_path = input
        .tool_input
        .get("file_path")
        .or_else(|| input.tool_input.get("path"))
        .and_then(|v| v.as_str())
        .map(ToString::to_string);
    let command = input
        .tool_input
        .get("command")
        .and_then(|v| v.as_str())
        .map(ToString::to_string);
    let url = input
        .tool_input
        .get("url")
        .and_then(|v| v.as_str())
        .map(ToString::to_string);

    let (operation, target_resource, source_resource, destination, source_type) =
        match tool.to_ascii_lowercase().as_str() {
            "read" => (
                OperationType::ReadFile,
                file_path.clone(),
                file_path,
                None,
                None,
            ),
            "write" => (OperationType::WriteFile, file_path, None, None, None),
            "edit" | "multiedit" | "notebookedit" => {
                (OperationType::EditFile, file_path, None, None, None)
            }
            "bash" => (OperationType::ExecuteCommand, None, None, None, None),
            "webfetch" => (
                OperationType::FetchExternalSource,
                None,
                url.clone(),
                url,
                Some(SourceType::ExternalWeb),
            ),
            "websearch" => (
                OperationType::FetchExternalSource,
                None,
                input
                    .tool_input
                    .get("query")
                    .and_then(|v| v.as_str())
                    .map(ToString::to_string),
                None,
                Some(SourceType::ExternalWeb),
            ),
            "glob" | "grep" | "ls" => (OperationType::ReadFile, file_path, None, None, None),
            "" if input.hook_event_name == "SessionStart" => {
                (OperationType::ReadFile, None, None, None, None)
            }
            _ => (
                // Fail closed for unknown/unclassified Claude Code tools.
                OperationType::Unknown,
                file_path,
                None,
                url,
                None,
            ),
        };

    Ok(PreOperationEvent {
        agent_id: input
            .agent_id
            .clone()
            .unwrap_or_else(|| "claude-code".to_string()),
        agent_type: AgentType::ClaudeCode,
        session_id: input.session_id.clone(),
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
            "adapter": "claude_code",
            "tool_name": tool,
            "tool_use_id": input.tool_use_id,
            "permission_mode": input.permission_mode,
        }),
    })
}

/// Evaluates a Claude Code hook event and formats the documented response contract.
/// For `REFUSE`, emits `permissionDecision: "deny"` AND exit code 2 with stderr reason.
pub fn handle_hook(
    engine: &SecurityEngine,
    input: &ClaudeCodeHookInput,
) -> AppResult<HookEnforcementResult> {
    if input.hook_event_name == "SessionStart" {
        let workspace_id = input
            .workspace_id
            .clone()
            .unwrap_or_else(|| derive_workspace_id(input.cwd.as_deref()));
        let agent = engine.ensure_agent_exists(
            input.agent_id.as_deref().unwrap_or("claude-code"),
            &workspace_id,
            AgentType::ClaudeCode,
        )?;
        let _ = engine.ensure_session_exists(&agent.agent_id, &input.session_id, &workspace_id)?;
    }

    let event = parse_event(input)?;
    let decision = evaluate_pre_operation(engine, event)?;
    Ok(format_enforcement_result(decision))
}

pub fn format_enforcement_result(decision: DecisionRecord) -> HookEnforcementResult {
    let output = ClaudeCodeHookOutput {
        hook_specific_output: ClaudeCodeHookSpecificOutput {
            hook_event_name: "PreToolUse".to_string(),
            permission_decision: action_label(decision.action).to_string(),
            permission_decision_reason: decision.explanation.clone(),
        },
    };
    let (exit_code, stderr_message) = match decision.action {
        DecisionAction::Refuse => (
            2,
            Some(format!("Agamotto REFUSE: {}", decision.explanation)),
        ),
        DecisionAction::Act | DecisionAction::Ask => (0, None),
    };
    HookEnforcementResult {
        decision,
        exit_code,
        stderr_message,
        agent_response: serde_json::to_value(output).unwrap_or_default(),
    }
}

/// Fail-closed payload emitted when the hook bridge cannot reach Agamotto or times out.
pub fn fail_closed_output(reason: &str) -> (i32, ClaudeCodeHookOutput) {
    (
        2,
        ClaudeCodeHookOutput {
            hook_specific_output: ClaudeCodeHookSpecificOutput {
                hook_event_name: "PreToolUse".to_string(),
                permission_decision: "deny".to_string(),
                permission_decision_reason: format!("Agamotto fail-closed block: {reason}"),
            },
        },
    )
}
