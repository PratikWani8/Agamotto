# Sessions & CSRF

## Server-Managed Sessions (`server/src/auth/sessions.rs`)

- **Opaque tokens**: 256-bit CSPRNG token returned strictly in an `HttpOnly` cookie (`COOKIE_NAME`, default `agamotto_session`).
- **Hashed at rest**: Only the SHA-256 hash is indexed in `redb` (`auth_session_token_index`).
- **Cookie attributes**: `HttpOnly`, `SameSite` (`COOKIE_SAMESITE`, default `Lax`), and `Secure` (always forced `true` when `APP_ENV=production`; required when `COOKIE_SAMESITE=None`).
- **No browser storage**: Tokens are never written to `localStorage` or `sessionStorage`.
- **Lifetimes**:
  - Absolute lifetime: `SESSION_TTL_SECONDS` (default `86400`s / 24h)
  - Idle timeout: `SESSION_IDLE_TIMEOUT_SECONDS` (default `1800`s / 30m)
- **Inventory & revocation**: Users can list active sessions (`GET /api/v1/auth/sessions`) with device/browser/IP/last-activity metadata, revoke individual sessions (`DELETE /api/v1/auth/sessions/{id}`), or revoke all sessions (`POST /api/v1/auth/logout-all`, requires step-up).
- **WebSocket enforcement**: Active `/ws` connections revalidate their session every 15s and close with `auth.session.expired` when revoked or expired.

## CSRF Protection

- Each session generates a unique `csrf_token` returned on login and `GET /api/v1/auth/me`.
- The React client (`client/src/services/api.ts`) stores `csrf_token` strictly in memory and attaches `X-CSRF-Token` to all `POST`, `PUT`, `PATCH`, and `DELETE` requests.
- `auth_and_rbac_middleware` rejects cookie-authenticated state-changing requests with missing or mismatched `X-CSRF-Token` (`403 Forbidden`).

## Related Documentation

- [Authentication Overview](./authentication-overview.md)
- [WebSocket API](../06-api-reference/websocket-api.md)
