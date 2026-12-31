# Agamotto Backend & Security Engine

Agamotto is a deterministic, local-first security verification layer for AI coding agents. It evaluates intercepted operations using:

```
RISK = TAINT × BLAST RADIUS
```

and returns strictly three public outcomes: `ACT`, `ASK`, or `REFUSE`.

## Architecture

- **Authoritative Local State (`redb`)**: Active session taint, file taint metadata, source lineage, approvals, policies, and append-only SHA-256 hash-chained audit events live locally in `.agamotto/agamotto_ledger.redb`. Enforcement works fully offline and **fails closed** if the ledger or policy engine becomes unavailable.
- **MongoDB Atlas Metadata Mirror (optional)**: Asynchronous background outbox sync mirrors permitted, secret-redacted metadata records to Atlas (M0-compatible indexes and `$jsonSchema` validation). Source code, `.env` contents, and secrets are never uploaded.
- **REST API & OpenAPI**: Served at `http://127.0.0.1:8000/api/v1` with OpenAPI 3.1 schema at `/api/v1/openapi.json` (and `/openapi.json`).
- **WebSocket Streaming**: `ws://127.0.0.1:8000/ws` emits live redacted events (`agent.connected`, `session.started`, `session.tainted`, `file.tainted`, `security.decision.created`, `security.operation.refused`, `approval.requested`, `approval.resolved`) with heartbeat pings.
- **Hook Bridge CLI (`agamotto-hook`)**: Bridges stdin/stdout hook contracts for Claude Code and Antigravity to the local loopback server with fail-closed timeout handling.

## Quick Start

```powershell
cd server
cp .env.example .env
cargo run --bin agamotto-server
```

Default endpoints:
- Health: `http://127.0.0.1:8000/health`
- API base: `http://127.0.0.1:8000/api/v1`
- OpenAPI JSON: `http://127.0.0.1:8000/api/v1/openapi.json`
- WebSocket: `ws://127.0.0.1:8000/ws`

## Policy Matrix

| Taint State | Blast Radius | Action | Risk Level | Behavior |
|---|---|---|---|---|
| `CLEAN` | `LOW` | `ACT` | `LOW` | Allowed immediately |
| `CLEAN` | `HIGH` | `ASK` | `HIGH` | Creates single-use, bound human approval request (timeout → `REFUSE`) |
| `TAINTED` | `LOW` | `ACT` | `MEDIUM` | Allowed locally; propagates taint monotonically |
| `TAINTED` | `HIGH` | `REFUSE` | `CRITICAL` | Hard-blocked before execution |

Unknown/unclassified operations and shell commands fail closed to `HIGH` blast radius.

## File Lineage Policy

- Paths are validated and normalized relative to `ALLOWED_WORKSPACES`. Traversal (`..`, URL-encoded `%2e%2e%2f`, UNC paths, null bytes, and symlinks escaping the root) is rejected.
- **Modifications**: Increment `revision` while preserving full prior `source_ids` and `parent_file_ids`. Taint is sticky and never silently laundered back to `CLEAN`.
- **Renames**: Old `FileRecord` is kept with `lifecycle_state = RENAMED` and `renamed_to_file_id`; destination inherits taint, `source_ids`, and `parent_file_ids` (including the old `file_id`).
- **Deletions**: Records are tombstoned (`lifecycle_state = DELETED`) so audit and lineage graphs retain full history.

## Agent Hook Integrations

Build the hook bridge binary:

```powershell
cargo build --release --bin agamotto-hook
```

### Claude Code (`.claude/settings.json`)

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Read|Write|Edit|MultiEdit|Bash|WebFetch|WebSearch",
        "hooks": [
          {
            "type": "command",
            "command": "/path/to/agamotto-hook claude-code",
            "timeout": 10
          }
        ]
      }
    ]
  }
}
```

- **Input**: Documented snake_case stdin JSON (`session_id`, `hook_event_name`, `tool_name`, `tool_input`, `cwd`).
- **Enforcement**: For `REFUSE`, emits `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"..."}}` AND exits with code `2` + stderr message.
- **Failure behavior**: Server unreachable/timeout fails closed (exit `2` + `deny`).

### Antigravity (`.agents/hooks.json`)

```json
{
  "agamotto-guard": {
    "PreToolUse": [
      {
        "matcher": "read_file|write_file|edit_file|run_command|search_web",
        "hooks": [
          {
            "type": "command",
            "command": "/path/to/agamotto-hook antigravity",
            "timeout": 10
          }
        ]
      }
    ]
  }
}
```

- **Input**: Documented camelCase protojson (`conversationId`, `workspacePaths`, `hookEventName`, `toolCall`).
- **Enforcement**: Emits strict camelCase `{"decision":"allow"|"ask"|"deny","reason":"..."}` with exit code `0`.
- **Known limitations**:
  - In Antigravity, user/workspace `hooks.json` failures (non-zero exit, timeout, invalid JSON) **fail open** in the host runtime. Always return exit `0` with explicit JSON `decision: "deny"`. Organization-required `PreToolUse` hooks remain fail-closed.
  - Hook-based integrations only intercept tool calls invoked through the agent's hook lifecycle; they do not provide kernel/OS-level syscall interception of arbitrary child processes spawned outside the agent.

## Synchronization & Recovery

1. Every local write updates `redb` and atomically enqueues a record in `sync_outbox`.
2. When `MONGODB_URI` is connected, the background sync worker drains `sync_outbox`, applies recursive secret redaction, and upserts metadata (insert-only for `audit_events`).
3. If MongoDB Atlas is unreachable, local enforcement continues uninterrupted (`GET /health` returns `"database": "disconnected"` with `"status": "degraded"`).
4. Once Atlas recovers, pending outbox entries drain automatically in order.
5. If local `redb` ledger becomes unavailable/corrupted, `GET /health` returns HTTP `503` and protected operations fail closed.

## Audit Integrity

Audit events form a SHA-256 hash chain (`previous_hash` → `current_hash`, monotonic `sequence`). Call `GET /api/v1/audit-events/verify` to validate integrity. This provides **tamper-evident** history (detecting post-hoc modification, insertion, or deletion), not hardware-enforced tamper-proof storage.

## Verification

```powershell
cargo fmt --check
cargo check --all-targets
cargo test
```
