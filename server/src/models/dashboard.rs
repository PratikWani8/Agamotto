use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{AgentStatus, AgentType, AuditEvent};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentCounts {
    pub total: u64,
    pub active: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SessionCounts {
    pub total: u64,
    pub clean: u64,
    pub tainted: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DecisionCounts {
    pub act: u64,
    pub ask: u64,
    pub refuse: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApprovalCounts {
    pub pending: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SecurityEventCounts {
    pub total: u64,
    pub blocked: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DecisionTimelinePoint {
    pub bucket: String,
    pub act: u64,
    pub ask: u64,
    pub refuse: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentStatusSummary {
    pub agent_id: String,
    pub name: String,
    pub agent_type: AgentType,
    pub status: AgentStatus,
    pub workspace_id: String,
    pub last_seen_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DashboardOverview {
    pub agents: AgentCounts,
    pub sessions: SessionCounts,
    pub decisions: DecisionCounts,
    pub approvals: ApprovalCounts,
    pub security_events: SecurityEventCounts,
    pub recent_events: Vec<AuditEvent>,
    pub decision_timeline: Vec<DecisionTimelinePoint>,
    pub agent_status: Vec<AgentStatusSummary>,
}
