use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{BlastRadius, DecisionAction, RiskLevel, TaintState};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PolicyRule {
    pub policy_id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub taint_state: TaintState,
    pub blast_radius: BlastRadius,
    pub action: DecisionAction,
    pub risk_level: RiskLevel,
    pub propagate_taint: bool,
    pub requires_human_approval: bool,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
}
