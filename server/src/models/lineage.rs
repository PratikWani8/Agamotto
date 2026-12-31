use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::TaintState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum LineageNodeType {
    Source,
    Agent,
    Session,
    File,
    Decision,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LineageRelationship {
    Ingested,
    Read,
    Wrote,
    Modified,
    RenamedTo,
    Deleted,
    PropagatedTo,
    Decided,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LineageRecord {
    pub lineage_id: String,
    pub workspace_id: String,
    pub parent_id: String,
    pub parent_type: LineageNodeType,
    pub parent_label: String,
    pub child_id: String,
    pub child_type: LineageNodeType,
    pub child_label: String,
    pub relationship: LineageRelationship,
    pub taint_state: TaintState,
    pub agent_id: Option<String>,
    pub session_id: Option<String>,
    pub source_ids: Vec<String>,
    pub file_id: Option<String>,
    pub timestamp: DateTime<Utc>,
    #[serde(default)]
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LineageNode {
    pub id: String,
    #[serde(rename = "type")]
    pub node_type: LineageNodeType,
    pub label: String,
    pub taint_state: TaintState,
    pub timestamp: DateTime<Utc>,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LineageEdge {
    pub id: String,
    pub source: String,
    pub target: String,
    pub relationship: LineageRelationship,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LineageGraph {
    pub nodes: Vec<LineageNode>,
    pub edges: Vec<LineageEdge>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct LineageFilter {
    pub workspace_id: Option<String>,
    pub agent_id: Option<String>,
    pub session_id: Option<String>,
    pub file_id: Option<String>,
    pub source_id: Option<String>,
    pub taint_state: Option<TaintState>,
}
