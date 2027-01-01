# Approval Workflow

When the policy engine evaluates `CLEAN + HIGH`, it returns **`ASK`** and creates a human approval request via `ApprovalService` (`server/src/approvals/mod.rs`).

## Security Invariants

1. **Cryptographic Operation Binding**: Each request stores `operation_fingerprint = SHA-256(canonical_json({ agent_id, session_id, workspace_id, operation, target_resource, source_resource }))`.
2. **Atomic State Transitions**: `PENDING` → `APPROVED` / `REJECTED` / `EXPIRED` executes inside `redb` write transactions, preventing concurrent double-approval races.
3. **Single-Use Consumption**: `consume_if_valid` checks `status == APPROVED`, `!consumed`, matching `operation_fingerprint`, and `now < expires_at`, then sets `consumed = true` to block replay attacks.
4. **Timeout Defaults to `REFUSE`**: Overdue pending approvals transition to `EXPIRED` (`APPROVAL_TTL_SECONDS`, default `300`s).
5. **No Automatic Execution**: Recording an approval **never** executes an operation. The agent/hook integration must explicitly resubmit with `approval_id` to consume it.
6. **Step-Up Authentication Required**: Interactive console users must hold a valid step-up timestamp (`STEP_UP_TTL_SECONDS`) to approve or reject requests.

## Related Documentation

- [Approvals API](../06-api-reference/approvals-api.md)
- [Data Flow](../02-architecture/data-flow.md)
- [Roles & Permissions](../07-authentication/roles-and-permissions.md)
