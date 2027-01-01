# Roles & Permissions (RBAC)

Authorization is enforced server-side in `server/src/auth/authorization.rs` and `server/src/auth/middleware.rs` (deny by default). Hiding UI elements never substitutes for server checks.

## Role Matrix

| Capability | `Administrator` | `SecurityOperator` | `ReadOnlyAuditor` |
|---|---|---|---|
| Read dashboard, agents, sessions, sources, files, lineage, decisions, approvals, audit, policies, integrations | Yes | Yes | Yes |
| Subscribe to WebSocket (`/ws`) | Yes | Yes | Yes |
| Manage own sessions, MFA, passkeys, password | Yes | Yes | Yes |
| Evaluate decisions (`POST /decisions/evaluate`, `/hooks/*`) | Yes | Yes | No |
| Resolve approvals (`approve`/`reject`, requires step-up) | Yes | Yes | No |
| Write agents, sessions, sources, files, policies, integrations | Yes | No | No |
| List/manage users & roles (`GET /auth/users`, `POST /auth/users/{id}/*`) | Yes | No | No |
| Manage all sessions & auth settings | Yes | No | No |

## Privilege Escalation Protections

- Non-admin self-registration assigns `ReadOnlyAuditor` after the initial bootstrap `Administrator`. Any caller-supplied `role` field is ignored.
- Users cannot modify their own role (`POST /api/v1/auth/users/{id}/role` returns `403`).
- Last active administrator cannot be demoted/disabled.

## Step-Up Authentication

Fresh password (+ MFA if enabled) verification within `STEP_UP_TTL_SECONDS` (default `300`s) via `POST /api/v1/auth/step-up` is required for:
- `POST /api/v1/approvals/{id}/approve`
- `POST /api/v1/approvals/{id}/reject`
- `POST /api/v1/auth/logout-all`
- `POST /api/v1/auth/users/{id}/role` and `/status`

## Machine-to-Machine Tokens

Machine hook traffic is evaluated separately from user roles:
- `API_AUTH_TOKEN`: Allows hook/data endpoints; grants approval resolution only if `APPROVAL_AUTH_TOKEN` is **unset**.
- `APPROVAL_AUTH_TOKEN`: Grants `Machine { can_approve: true }`. (See [Known Limitations](../12-security/known-limitations.md) regarding scoping.)

## Related Documentation

- [Authentication API](../06-api-reference/authentication-api.md)
- [Approvals API](../06-api-reference/approvals-api.md)
