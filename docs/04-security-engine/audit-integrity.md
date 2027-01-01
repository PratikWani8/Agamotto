# Audit Integrity

Agamotto records security and authentication events in an append-only, **tamper-evident** SHA-256 hash chain (`server/src/security/audit.rs`).

## Hash Chain Structure

- Sequence starts at `1` with `previous_hash` equal to 64 zero characters (`GENESIS_HASH`).
- Each event stores `sequence`, `previous_hash`, `current_hash`, `category`, `event_type`, `agent_id`, `session_id`, `workspace_id`, `operation`, `decision_action`, `decision_id`, `policy_version`, `source_lineage`, `summary`, redacted `metadata`, and `timestamp`.
- No `PUT`, `PATCH`, or `DELETE` endpoints exist for `/api/v1/audit-events`.

## Integrity Verification

Call `GET /api/v1/audit-events/verify`. `AuditService::verify_chain` checks every record in ascending sequence order:

1. **Sequence continuity**: Flags gaps (`expected_seq != event.sequence`).
2. **Chain linkage**: Verifies `event.previous_hash == prior_event.current_hash`.
3. **Payload integrity**: Recomputes `compute_audit_event_hash(event)` and compares with `event.current_hash`.

Returns `AuditIntegrityReport` (`valid`, `total_events`, `last_sequence`, `head_hash`, `broken_at_sequence`, `error`, `verified_at`, and `tamper_evident_note`).

## Honest Limitation

> [!IMPORTANT]
> This hash chain is **tamper-evident**, not tamper-proof. An attacker with direct OS write access to `agamotto_ledger.redb` could truncate or rewrite the entire chain unless backups or external log anchors are maintained separately.

## Related Documentation

- [Audit API](../06-api-reference/audit-api.md)
- [Threat Model](../12-security/threat-model.md)
