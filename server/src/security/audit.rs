use chrono::Utc;
use uuid::Uuid;

use crate::errors::AppResult;
use crate::models::{
    AuditCategory, AuditEvent, AuditIntegrityReport, AuditQuery, DecisionAction, OperationType,
};
use crate::security::redaction::redact_json_value;
use crate::storage::ledger::{compute_audit_event_hash, GENESIS_HASH};
use crate::storage::LocalLedger;

pub const TAMPER_EVIDENT_NOTE: &str =
    "SHA-256 hash chain provides tamper-evident history (detects post-hoc modification, insertion, or deletion). It is not hardware-enforced tamper-proof storage.";

/// Append-only tamper-evident audit logger backed by the local redb ledger.
/// Application handlers expose read-only access — no update or delete endpoints exist.
pub struct AuditService;

impl AuditService {
    #[allow(clippy::too_many_arguments)]
    pub fn record(
        ledger: &LocalLedger,
        category: AuditCategory,
        event_type: impl Into<String>,
        agent_id: Option<String>,
        session_id: Option<String>,
        workspace_id: Option<String>,
        operation: Option<OperationType>,
        decision_action: Option<DecisionAction>,
        decision_id: Option<String>,
        policy_version: &str,
        source_lineage: Vec<String>,
        summary: impl Into<String>,
        metadata: serde_json::Value,
    ) -> AppResult<AuditEvent> {
        let sanitized_meta = redact_json_value(&metadata);
        let event_id = format!("evt_{}", Uuid::new_v4().simple());
        ledger.append_audit_event(
            event_id,
            category,
            event_type.into(),
            agent_id,
            session_id,
            workspace_id,
            operation,
            decision_action,
            decision_id,
            policy_version.to_string(),
            source_lineage,
            summary.into(),
            sanitized_meta,
            Utc::now(),
        )
    }

    pub fn verify_chain(ledger: &LocalLedger) -> AppResult<AuditIntegrityReport> {
        let events = ledger.list_audit_events_ascending()?;
        let mut expected_prev = GENESIS_HASH.to_string();
        let mut expected_seq = 1u64;
        let mut head_hash = GENESIS_HASH.to_string();

        for event in &events {
            if event.sequence != expected_seq {
                return Ok(AuditIntegrityReport {
                    valid: false,
                    tamper_evident_note: TAMPER_EVIDENT_NOTE.to_string(),
                    total_events: events.len() as u64,
                    last_sequence: events.last().map(|e| e.sequence).unwrap_or(0),
                    head_hash,
                    broken_at_sequence: Some(event.sequence),
                    error: Some(format!(
                        "Sequence gap detected: expected {expected_seq}, found {}",
                        event.sequence
                    )),
                    verified_at: Utc::now(),
                });
            }

            if event.previous_hash != expected_prev {
                return Ok(AuditIntegrityReport {
                    valid: false,
                    tamper_evident_note: TAMPER_EVIDENT_NOTE.to_string(),
                    total_events: events.len() as u64,
                    last_sequence: events.last().map(|e| e.sequence).unwrap_or(0),
                    head_hash,
                    broken_at_sequence: Some(event.sequence),
                    error: Some(format!(
                        "Hash chain mismatch at sequence {}: previous_hash does not match prior event hash",
                        event.sequence
                    )),
                    verified_at: Utc::now(),
                });
            }

            let recomputed = compute_audit_event_hash(event)?;
            if recomputed != event.current_hash {
                return Ok(AuditIntegrityReport {
                    valid: false,
                    tamper_evident_note: TAMPER_EVIDENT_NOTE.to_string(),
                    total_events: events.len() as u64,
                    last_sequence: events.last().map(|e| e.sequence).unwrap_or(0),
                    head_hash,
                    broken_at_sequence: Some(event.sequence),
                    error: Some(format!(
                        "Payload tamper detected at sequence {}: recomputed hash does not match current_hash",
                        event.sequence
                    )),
                    verified_at: Utc::now(),
                });
            }

            expected_prev = event.current_hash.clone();
            head_hash = event.current_hash.clone();
            expected_seq += 1;
        }

        Ok(AuditIntegrityReport {
            valid: true,
            tamper_evident_note: TAMPER_EVIDENT_NOTE.to_string(),
            total_events: events.len() as u64,
            last_sequence: events.last().map(|e| e.sequence).unwrap_or(0),
            head_hash,
            broken_at_sequence: None,
            error: None,
            verified_at: Utc::now(),
        })
    }

    pub fn query(ledger: &LocalLedger, filter: &AuditQuery) -> AppResult<Vec<AuditEvent>> {
        let mut events = ledger.list_audit_events_ascending()?;
        // Return newest first for API consumers.
        events.reverse();

        Ok(events
            .into_iter()
            .filter(|ev| {
                if let Some(ref aid) = filter.agent_id {
                    if ev.agent_id.as_deref() != Some(aid.as_str()) {
                        return false;
                    }
                }
                if let Some(ref sid) = filter.session_id {
                    if ev.session_id.as_deref() != Some(sid.as_str()) {
                        return false;
                    }
                }
                if let Some(decision) = filter.decision {
                    if ev.decision_action != Some(decision) {
                        return false;
                    }
                }
                if let Some(cat) = filter.category {
                    if ev.category != cat {
                        return false;
                    }
                }
                if let Some(from) = filter.from {
                    if ev.timestamp < from {
                        return false;
                    }
                }
                if let Some(to) = filter.to {
                    if ev.timestamp > to {
                        return false;
                    }
                }
                true
            })
            .collect())
    }
}
