use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{BlastRadius, DecisionAction, OperationType, TaintState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Rejected,
    Expired,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApprovalRecord {
    pub approval_id: String,
    pub decision_id: String,
    pub agent_id: String,
    pub session_id: String,
    pub workspace_id: String,
    pub operation: OperationType,
    pub target_resource: Option<String>,
    pub source_resource: Option<String>,
    /// SHA-256 fingerprint binding this approval to exact operation, agent, session, workspace, and resource.
    pub operation_fingerprint: String,
    pub taint_state: TaintState,
    pub blast_radius: BlastRadius,
    pub status: ApprovalStatus,
    pub consumed: bool,
    pub consumed_at: Option<DateTime<Utc>>,
    pub reviewer: Option<String>,
    pub review_note: Option<String>,
    pub final_decision: Option<DecisionAction>,
    pub requested_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ApprovalActionRequest {
    pub reviewer: String,
    pub note: Option<String>,
}
