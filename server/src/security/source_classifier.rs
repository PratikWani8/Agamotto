use chrono::Utc;
use uuid::Uuid;

use crate::errors::{AgamottoError, AppResult};
use crate::models::{CreateSourceRequest, SourceRecord, SourceType, TaintState};
use crate::security::path_guard::WorkspacePathGuard;
use crate::security::redaction::redact_json_value;

/// Deterministic source classification engine.
/// Never trusts caller-supplied CLEAN labels for untrusted or external source types.
pub struct SourceClassifier;

impl SourceClassifier {
    pub fn classify_and_build(
        req: &CreateSourceRequest,
        path_guard: &WorkspacePathGuard,
    ) -> AppResult<SourceRecord> {
        let workspace_id = WorkspacePathGuard::validate_workspace_id(&req.workspace_id)?;
        let identifier = req.source_identifier.trim();
        if identifier.is_empty() {
            return Err(AgamottoError::Validation(
                "source_identifier cannot be empty".into(),
            ));
        }
        if req.agent_id.trim().is_empty() {
            return Err(AgamottoError::Validation("agent_id cannot be empty".into()));
        }
        if req.session_id.trim().is_empty() {
            return Err(AgamottoError::Validation(
                "session_id cannot be empty".into(),
            ));
        }

        // Check identifier URL/external heuristics to stop spoofing an external URL as LOCAL_REPOSITORY.
        let looks_external = Self::looks_external_identifier(identifier);

        let effective_type = match req.source_type {
            SourceType::LocalRepository | SourceType::WorkspaceMetadata if looks_external => {
                SourceType::UnknownExternal
            }
            other => other,
        };

        let normalized_identifier = match effective_type {
            SourceType::LocalRepository | SourceType::WorkspaceMetadata => {
                path_guard.normalize_relative_path(identifier)?
            }
            _ => identifier.to_string(),
        };

        let intrinsic = effective_type.intrinsic_trust();

        // Fail-closed rule:
        // 1. Untrusted source types are ALWAYS TAINTED, even if caller passes trust_classification = CLEAN.
        // 2. Local/workspace sources are CLEAN only when verified_local == true; otherwise default to TAINTED
        //    unless caller did not misclassify.
        let (trust_classification, verified) = match intrinsic {
            TaintState::Tainted => (TaintState::Tainted, false),
            TaintState::Clean => {
                if req.trust_classification == Some(TaintState::Tainted) {
                    // Caller may escalate trust restriction to TAINTED conservatively.
                    (TaintState::Tainted, false)
                } else if req.verified_local {
                    (TaintState::Clean, true)
                } else {
                    // Unverified claims of local trust fail conservatively to TAINTED.
                    (TaintState::Tainted, false)
                }
            }
        };

        // Never store raw source contents or secret values.
        let sanitized_meta = redact_json_value(&req.metadata);

        Ok(SourceRecord {
            source_id: format!("src_{}", Uuid::new_v4().simple()),
            source_type: effective_type,
            source_identifier: normalized_identifier,
            trust_classification,
            agent_id: req.agent_id.trim().to_string(),
            session_id: req.session_id.trim().to_string(),
            workspace_id,
            verified,
            timestamp: Utc::now(),
            metadata: sanitized_meta,
        })
    }

    pub fn classify_external_hint(identifier: &str) -> SourceType {
        let lower = identifier.to_ascii_lowercase();
        if lower.contains("github.com") && lower.contains("/issues/") {
            SourceType::GithubIssue
        } else if lower.contains("github.com") && lower.contains("/pull/") {
            SourceType::PullRequestComment
        } else if lower.starts_with("http://") || lower.starts_with("https://") {
            SourceType::ExternalWeb
        } else {
            SourceType::UnknownExternal
        }
    }

    fn looks_external_identifier(identifier: &str) -> bool {
        let lower = identifier.to_ascii_lowercase();
        lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("ftp://")
            || lower.starts_with("ssh://")
            || lower.starts_with("git@")
            || lower.contains("github.com/")
            || lower.contains("gitlab.com/")
    }
}
