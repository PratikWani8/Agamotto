# Security Architecture

Agamotto enforces defense in depth across four layers:

## 1. Interception & Transport Boundary
- Server binds to loopback (`HOST=127.0.0.1`) by default.
- Non-loopback bindings refuse to start unless `API_AUTH_TOKEN` and (when `AUTH_ENABLED=true`) `AUTH_ENCRYPTION_KEY` are set.
- Security response headers enforced on every response: `nosniff`, `DENY` framing, `no-referrer`, `no-store`.
- Request bodies capped at `MAX_REQUEST_BODY_BYTES` (default 1 MiB) and requests timed out at `max(HOOK_TIMEOUT_SECONDS, 15)` seconds.
- Fixed-window IP rate limiting (`RATE_LIMIT_PER_MINUTE`) protects all routes except `/health`.

## 2. Separated Authentication Planes
- **Interactive Console Auth**: Opaque 256-bit `HttpOnly` cookie sessions (`agamotto_session`), in-memory `X-CSRF-Token`, Argon2id password hashes, AES-256-GCM-encrypted TOTP secrets, single-use recovery codes, `webauthn-rs` passkeys, RBAC, and step-up verification.
- **Machine-to-Machine Hook Auth**: Bearer / `x-api-key` tokens (`API_AUTH_TOKEN` and dedicated `APPROVAL_AUTH_TOKEN`) verified in constant time via `subtle::ConstantTimeEq`.

## 3. Deterministic Enforcement Core
- `WorkspacePathGuard` prevents escaping `ALLOWED_WORKSPACES` via `..`, URL-encoding, null bytes, UNC paths, or symlinks.
- `SourceClassifier` refuses to trust caller-supplied `CLEAN` labels for external/unverified sources.
- `BlastRadiusClassifier` fails closed (`HIGH`) on unknown operations, missing/unclassified shell commands, sensitive paths, and security configs.
- `PolicyEngine` fails closed (`PolicyUnavailable`) if a matching rule is missing or disabled.
- `ApprovalService` binds approvals with a SHA-256 operation fingerprint and atomic single-use consumption.
- `LocalLedger` unavailability causes protected operations to fail closed and `/health` to return HTTP `503`.

## 4. Redaction & Audit Integrity
- Recursive secret redaction runs before audit persistence, WebSocket broadcasts, and MongoDB Atlas sync.
- Append-only SHA-256 hash chain records security and auth events (no `PUT`/`PATCH`/`DELETE` routes exist on `/api/v1/audit-events`).

## Related Documentation

- [Threat Model](../12-security/threat-model.md)
- [Fail-Closed Enforcement](../04-security-engine/fail-closed-enforcement.md)
- [Authentication Overview](../07-authentication/authentication-overview.md)
