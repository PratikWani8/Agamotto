# Backend Architecture

The backend (`server/`) is a Rust 2021 workspace crate (`agamotto-server`) producing two binaries:

- `agamotto-server` (`src/main.rs`): HTTP/WebSocket server and background MongoDB sync worker.
- `agamotto-hook` (`src/bin/agamotto-hook.rs`): Lightweight loopback bridge CLI for AI coding agent hooks.

## Middleware Pipeline

Configured in `server/src/api/mod.rs` (outermost → innermost):

1. `TraceLayer` — HTTP tracing
2. `SetRequestIdLayer` / `PropagateRequestIdLayer` — `x-request-id`
3. `CorsLayer` — explicit origin allowlist with `allow_credentials(true)` when auth is enabled (wildcard `*` rejected when `AUTH_ENABLED=true`)
4. `TimeoutLayer` — `max(HOOK_TIMEOUT_SECONDS, 15)` seconds → `408 Request Timeout`
5. `RequestBodyLimitLayer` — `MAX_REQUEST_BODY_BYTES` (default 1 MiB) → `413` normalized to `400 VALIDATION_ERROR`
6. `security_headers_middleware` — `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`, `Cache-Control: no-store`
7. `rate_limit_middleware` — fixed-window per-IP limiter (`RATE_LIMIT_PER_MINUTE`, default 300/min; skips `/health`)
8. `auth_and_rbac_middleware` — resolves session cookie or machine token, enforces `X-CSRF-Token` on cookie state-changing requests, and checks route-level RBAC permissions

## Module Map

| Module | Responsibility |
|---|---|
| `src/config/` | Loads `.env`, validates `AppConfig` & `AuthConfig`, enforces production fail-closed checks |
| `src/api/routes/` | Mounts `/health`, `/openapi.json`, `/ws`, `/api/v1/auth/*`, and domain REST routes |
| `src/api/handlers/` | Thin HTTP handlers delegating to `SecurityEngine`, `ApprovalService`, `AuditService`, `AuthService` |
| `src/auth/` | Passwords, encryption, recovery codes, TOTP MFA, WebAuthn passkeys, sessions, RBAC, middleware, service, handlers |
| `src/security/` | `SecurityEngine`, `PolicyEngine`, `BlastRadiusClassifier`, `SourceClassifier`, `TaintTracker`, `LineageBuilder`, `WorkspacePathGuard`, `AuditService`, `redaction` |
| `src/approvals/` | Fingerprinted, single-use human approval lifecycle |
| `src/integrations/` | `PreOperationEvent` normalization + Claude Code & Antigravity adapters |
| `src/storage/` | Embedded `redb` ACID ledger & `sync_outbox` |
| `src/database/` | Optional MongoDB Atlas driver, `$jsonSchema` validators, indexes, async sync worker |
| `src/websocket/` | `EventBroadcaster` + `/ws` handler with heartbeat & session revalidation |
| `src/errors/` | `AgamottoError` → consistent `ApiErrorResponse` JSON envelope |

## Related Documentation

- [System Architecture](./system-architecture.md)
- [Data Flow](./data-flow.md)
- [Security Engine](../04-security-engine/policy-engine.md)
- [API Reference](../06-api-reference/README.md)
