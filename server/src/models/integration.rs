use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::AgentType;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IntegrationStatus {
    Active,
    Disabled,
    Degraded,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct IntegrationRecord {
    pub integration_id: String,
    pub name: String,
    pub agent_type: AgentType,
    pub workspace_id: String,
    pub status: IntegrationStatus,
    pub hook_mechanism: String,
    pub supported_events: Vec<String>,
    pub supported_operations: Vec<String>,
    pub known_limitations: Vec<String>,
    pub fail_closed_guarantees: String,
    pub registered_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct RegisterIntegrationRequest {
    pub integration_id: Option<String>,
    pub name: String,
    pub agent_type: AgentType,
    pub workspace_id: String,
    #[serde(default)]
    pub supported_events: Vec<String>,
    #[serde(default)]
    pub supported_operations: Vec<String>,
    #[serde(default)]
    pub known_limitations: Vec<String>,
}
