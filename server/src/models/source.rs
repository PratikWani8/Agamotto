use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::TaintState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SourceType {
    LocalRepository,
    WorkspaceMetadata,
    GithubIssue,
    PullRequestComment,
    ExternalWeb,
    ExternalApi,
    UnknownExternal,
}

impl SourceType {
    /// Deterministic trust classification derived from source type alone.
    /// User-supplied trust labels are never blindly trusted to downgrade risk.
    pub fn intrinsic_trust(self) -> TaintState {
        match self {
            Self::LocalRepository | Self::WorkspaceMetadata => TaintState::Clean,
            Self::GithubIssue
            | Self::PullRequestComment
            | Self::ExternalWeb
            | Self::ExternalApi
            | Self::UnknownExternal => TaintState::Tainted,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SourceRecord {
    pub source_id: String,
    pub source_type: SourceType,
    pub source_identifier: String,
    pub trust_classification: TaintState,
    pub agent_id: String,
    pub session_id: String,
    pub workspace_id: String,
    pub verified: bool,
    pub timestamp: DateTime<Utc>,
    #[serde(default)]
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreateSourceRequest {
    pub source_type: SourceType,
    pub source_identifier: String,
    /// Optional caller hint. Strictly validated — cannot override untrusted sources to CLEAN.
    pub trust_classification: Option<TaintState>,
    pub agent_id: String,
    pub session_id: String,
    pub workspace_id: String,
    /// Optional verification attestation flag for local repository / workspace metadata.
    #[serde(default)]
    pub verified_local: bool,
    #[serde(default)]
    pub metadata: serde_json::Value,
}
