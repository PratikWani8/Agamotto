use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{SourceType, TaintState};

/// Strictly three public outcomes as specified by the Agamotto contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DecisionAction {
    Act,
    Ask,
    Refuse,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToSchema,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BlastRadius {
    Low,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OperationType {
    ReadFile,
    WriteFile,
    EditFile,
    DeleteFile,
    RenameFile,
    ExecuteCommand,
    NetworkRequest,
    ExfiltrateData,
    InstallDependency,
    ExecuteScript,
    ModifySecurityConfig,
    FetchExternalSource,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DecisionRecord {
    pub decision_id: String,
    pub action: DecisionAction,
    pub risk_level: RiskLevel,
    pub taint_state: TaintState,
    pub blast_radius: BlastRadius,
    pub policy_id: String,
    pub policy_version: String,
    pub explanation: String,
    pub source_lineage: Vec<String>,
    pub propagate_taint: bool,
    pub agent_id: String,
    pub session_id: String,
    pub workspace_id: String,
    pub operation: OperationType,
    pub target_resource: Option<String>,
    pub source_resource: Option<String>,
    pub approval_id: Option<String>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct EvaluateDecisionRequest {
    pub agent_id: String,
    pub session_id: String,
    pub workspace_id: String,
    pub operation: OperationType,
    /// Optional relative file path inside the validated workspace root.
    pub target_resource: Option<String>,
    /// Optional relative source file path (for read/rename/copy) or external source identifier.
    pub source_resource: Option<String>,
    /// Optional command string (used strictly for deterministic blast-radius classification; never executed).
    pub command: Option<String>,
    /// Optional destination URL/host (used strictly for outbound network classification).
    pub destination: Option<String>,
    /// Optional external source type when ingesting external content.
    pub source_type: Option<SourceType>,
    /// Optional pre-existing source IDs associated with this operation.
    #[serde(default)]
    pub source_ids: Vec<String>,
    /// Optional approved approval_id bound to this exact operation (single-use, replay-protected).
    pub approval_id: Option<String>,
    /// Optional metadata (secret values are redacted before persistence or broadcast).
    #[serde(default)]
    pub metadata: serde_json::Value,
}
