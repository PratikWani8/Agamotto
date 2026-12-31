use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToSchema,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TaintState {
    Clean,
    Tainted,
}

impl TaintState {
    /// Combines two taint states monotonically: taint is sticky once introduced.
    pub fn combine(self, other: Self) -> Self {
        match (self, other) {
            (Self::Tainted, _) | (_, Self::Tainted) => Self::Tainted,
            _ => Self::Clean,
        }
    }

    pub fn is_tainted(self) -> bool {
        self == Self::Tainted
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SessionStatus {
    Active,
    Completed,
    Terminated,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Session {
    pub session_id: String,
    pub agent_id: String,
    pub workspace_id: String,
    pub taint_state: TaintState,
    pub source_ids: Vec<String>,
    pub parent_file_ids: Vec<String>,
    pub status: SessionStatus,
    pub started_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreateSessionRequest {
    pub session_id: Option<String>,
    pub agent_id: String,
    pub workspace_id: String,
}
