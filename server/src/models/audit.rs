use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{DecisionAction, OperationType};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AuditCategory {
    Agent,
    Session,
    Source,
    Taint,
    Lineage,
    Decision,
    Approval,
    Security,
    Integration,
    Auth,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AuditEvent {
    pub event_id: String,
    pub sequence: u64,
    pub previous_hash: String,
    pub current_hash: String,
    pub category: AuditCategory,
    pub event_type: String,
    pub agent_id: Option<String>,
    pub session_id: Option<String>,
    pub workspace_id: Option<String>,
    pub operation: Option<OperationType>,
    pub decision_action: Option<DecisionAction>,
    pub decision_id: Option<String>,
    pub policy_version: String,
    pub source_lineage: Vec<String>,
    pub summary: String,
    #[serde(default)]
    pub metadata: serde_json::Value,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AuditIntegrityReport {
    pub valid: bool,
    pub tamper_evident_note: String,
    pub total_events: u64,
    pub last_sequence: u64,
    pub head_hash: String,
    pub broken_at_sequence: Option<u64>,
    pub error: Option<String>,
    pub verified_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct AuditQuery {
    #[serde(default = "default_page")]
    pub page: u64,
    #[serde(default = "default_limit")]
    pub limit: u64,
    pub agent_id: Option<String>,
    pub session_id: Option<String>,
    pub decision: Option<DecisionAction>,
    pub category: Option<AuditCategory>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
}

fn default_page() -> u64 {
    1
}
fn default_limit() -> u64 {
    20
}
