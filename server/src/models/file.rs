use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::TaintState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FileLifecycleState {
    Active,
    Renamed,
    Deleted,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FileRecord {
    pub file_id: String,
    pub workspace_id: String,
    /// Normalized relative POSIX-style path strictly inside the validated workspace root.
    pub relative_path: String,
    pub taint_state: TaintState,
    pub source_ids: Vec<String>,
    pub parent_file_ids: Vec<String>,
    pub contributing_agent_ids: Vec<String>,
    pub contributing_session_ids: Vec<String>,
    pub sensitive: bool,
    pub lifecycle_state: FileLifecycleState,
    pub renamed_to_file_id: Option<String>,
    pub revision: u64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct FileRenameRequest {
    pub workspace_id: String,
    pub agent_id: String,
    pub session_id: String,
    pub from_path: String,
    pub to_path: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct FileDeleteRequest {
    pub workspace_id: String,
    pub agent_id: String,
    pub session_id: String,
    pub path: String,
}
