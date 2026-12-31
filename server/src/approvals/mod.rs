use chrono::{DateTime, Duration, Utc};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::errors::{AgamottoError, AppResult};
use crate::models::{ApprovalRecord, ApprovalStatus, BlastRadius, OperationType, TaintState};
use crate::storage::LocalLedger;

/// Human Approval Engine.
///
/// Security invariants:
/// - Approvals are cryptographically fingerprinted to the exact operation, agent, session, workspace, and resources.
/// - State transitions (`PENDING` -> `APPROVED`/`REJECTED`/`EXPIRED`) are atomic inside redb write transactions.
/// - Approved tokens are single-use (`consumed` flag) to prevent replay attacks.
/// - No response / timeout defaults to `REFUSE`.
/// - Recording an approval NEVER automatically executes an operation.
pub struct ApprovalService;

impl ApprovalService {
    pub fn compute_fingerprint(
        agent_id: &str,
        session_id: &str,
        workspace_id: &str,
        operation: OperationType,
        target_resource: Option<&str>,
        source_resource: Option<&str>,
    ) -> String {
        let canonical = serde_json::json!({
            "agent_id": agent_id.trim(),
            "session_id": session_id.trim(),
            "workspace_id": workspace_id.trim(),
            "operation": operation,
            "target_resource": target_resource.map(str::trim),
            "source_resource": source_resource.map(str::trim),
        });
        let bytes = serde_json::to_vec(&canonical).unwrap_or_default();
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        hex::encode(hasher.finalize())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_request(
        ledger: &LocalLedger,
        decision_id: String,
        agent_id: String,
        session_id: String,
        workspace_id: String,
        operation: OperationType,
        target_resource: Option<String>,
        source_resource: Option<String>,
        taint_state: TaintState,
        blast_radius: BlastRadius,
        ttl_seconds: i64,
    ) -> AppResult<ApprovalRecord> {
        let now = Utc::now();
        let expires_at = now + Duration::seconds(ttl_seconds.max(1));
        let fingerprint = Self::compute_fingerprint(
            &agent_id,
            &session_id,
            &workspace_id,
            operation,
            target_resource.as_deref(),
            source_resource.as_deref(),
        );

        let record = ApprovalRecord {
            approval_id: format!("apr_{}", Uuid::new_v4().simple()),
            decision_id,
            agent_id,
            session_id,
            workspace_id,
            operation,
            target_resource,
            source_resource,
            operation_fingerprint: fingerprint,
            taint_state,
            blast_radius,
            status: ApprovalStatus::Pending,
            consumed: false,
            consumed_at: None,
            reviewer: None,
            review_note: None,
            final_decision: None,
            requested_at: now,
            expires_at,
            resolved_at: None,
        };
        ledger.insert_approval(&record)?;
        Ok(record)
    }

    pub fn approve_once(
        ledger: &LocalLedger,
        approval_id: &str,
        reviewer: &str,
        note: Option<String>,
    ) -> AppResult<ApprovalRecord> {
        let clean_reviewer = validate_reviewer(reviewer)?;
        ledger.transition_approval(
            approval_id,
            ApprovalStatus::Approved,
            &clean_reviewer,
            note,
            Utc::now(),
        )
    }

    pub fn reject(
        ledger: &LocalLedger,
        approval_id: &str,
        reviewer: &str,
        note: Option<String>,
    ) -> AppResult<ApprovalRecord> {
        let clean_reviewer = validate_reviewer(reviewer)?;
        ledger.transition_approval(
            approval_id,
            ApprovalStatus::Rejected,
            &clean_reviewer,
            note,
            Utc::now(),
        )
    }

    pub fn consume_if_valid(
        ledger: &LocalLedger,
        approval_id: &str,
        expected_fingerprint: &str,
        now: DateTime<Utc>,
    ) -> AppResult<ApprovalRecord> {
        ledger.consume_approval(approval_id, expected_fingerprint, now)
    }

    pub fn expire_overdue(
        ledger: &LocalLedger,
        now: DateTime<Utc>,
    ) -> AppResult<Vec<ApprovalRecord>> {
        ledger.expire_overdue_approvals(now)
    }
}

fn validate_reviewer(reviewer: &str) -> AppResult<String> {
    let trimmed = reviewer.trim();
    if trimmed.is_empty() {
        return Err(AgamottoError::Validation(
            "reviewer identifier cannot be empty".into(),
        ));
    }
    if trimmed.len() > 128 {
        return Err(AgamottoError::Validation(
            "reviewer identifier exceeds maximum length".into(),
        ));
    }
    Ok(trimmed.to_string())
}
