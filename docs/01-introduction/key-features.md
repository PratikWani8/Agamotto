# Key Features

This page summarizes implemented Agamotto capabilities verified against `server/` and `client/`.

## Security Engine (`server/src/security/`)

- **Deterministic Policy Engine** (`policy_engine.rs`): Evaluates the 2×2 matrix (`CLEAN`/`TAINTED` × `LOW`/`HIGH`) into `ACT`, `ASK`, or `REFUSE`.
- **Blast Radius Classifier** (`blast_radius.rs`): Centralized regex and path classification for sensitive files (`.env`, `.ssh/`, `.aws/`, keys), security configs (`.claude/settings*`, `.agents/hooks.json`, `.github/workflows/`), outbound network commands, dependency installs, destructive commands, and dynamic script execution.
- **Source Classification Engine** (`source_classifier.rs`): Classifies incoming data sources (`LOCAL_REPOSITORY`, `WORKSPACE_METADATA`, `GITHUB_ISSUE`, `PULL_REQUEST_COMMENT`, `EXTERNAL_WEB`, `EXTERNAL_API`, `UNKNOWN_EXTERNAL`). External URLs cannot be spoofed as `LOCAL_REPOSITORY`.
- **Sticky Taint Tracking & Lineage** (`taint_tracker.rs`, `lineage.rs`): Monotonic taint propagation across sessions, files, repeated edits, renames (`RENAMED` → destination inherits provenance), and deletions (tombstoned as `DELETED`).
- **Workspace Path Guard** (`path_guard.rs`): Normalizes paths relative to `ALLOWED_WORKSPACES`, rejecting `..`, double URL-encoded traversal (`%2e%2e%2f`), null bytes, UNC paths, and escaping symlinks.
- **Recursive Secret Redaction** (`redaction.rs`): Strips sensitive keys and token/credential regex patterns (AWS keys, GitHub tokens, `sk-*`, MongoDB URIs, Bearer tokens, PEM blocks) before audit writes, WebSocket broadcasts, and MongoDB sync.
- **Human Approval Engine** (`approvals/mod.rs`): Single-use, SHA-256 operation-fingerprinted approval records with atomic `redb` transitions, expiration (`APPROVAL_TTL_SECONDS`), and timeout-to-`REFUSE` behavior.
- **Tamper-Evident Audit Logger** (`audit.rs`): Append-only SHA-256 hash chain with monotonic sequence numbers and integrity verification endpoint (`GET /api/v1/audit-events/verify`).

## Integrations & APIs

- **Hook Bridge CLI** (`server/src/bin/agamotto-hook.rs`): Loopback stdin/stdout adapter for Claude Code and Antigravity with fail-closed timeout handling.
- **REST API & OpenAPI 3.1**: Typed Axum handlers at `/api/v1/*` with OpenAPI JSON at `/api/v1/openapi.json` (and `/openapi.json`). Note: `/api/v1/auth/*` handlers are not yet registered in `ApiDoc` (`server/src/api/openapi.rs`).
- **WebSocket Streaming** (`/ws`): Live redacted event broadcasting with 25s heartbeat pings and 15s session revalidation for cookie-authenticated users.
- **Optional MongoDB Atlas Mirror** (`server/src/database/`): Background outbox worker asynchronously mirrors redacted metadata to 10 Atlas M0-compatible collections.

## Console Authentication & Frontend (`server/src/auth/`, `client/`)

- **Argon2id + Password Policy**: 12–128 char requirement, diversity, common-word/repetition checks, and email username check.
- **TOTP MFA + Recovery Codes**: RFC 6238 TOTP (QR + base32) encrypted at rest with AES-256-GCM, plus 10 single-use SHA-256-hashed recovery codes.
- **WebAuthn Passkeys**: Pure-Rust `webauthn-rs` v0.6 registration, login, and revocation.
- **Sessions & CSRF**: Opaque 256-bit tokens stored as SHA-256 hashes in local-only `redb` tables, `HttpOnly`/`SameSite`/`Secure` cookies, idle and absolute expiration, and in-memory `X-CSRF-Token` validation.
- **RBAC & Step-Up Verification**: `Administrator`, `SecurityOperator`, and `ReadOnlyAuditor` roles enforced server-side, with step-up re-authentication required for approvals, `logout-all`, and user management.
- **React 18 Security Console & Landing Page**: Dashboard visualizations, live WebSocket monitor, interactive React Flow lineage DAG, approval queue, audit verifier, account security settings, and public landing page at `/`.

## Related Documentation

- [Project Overview](./project-overview.md)
- [Policy Engine](../04-security-engine/policy-engine.md)
- [Authentication Overview](../07-authentication/authentication-overview.md)
- [Dashboard](../08-frontend/dashboard.md)
