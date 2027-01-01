# Environment Configuration

All variables below are verified against `server/.env.example`, `server/src/config/mod.rs`, and `client/.env.example`. Never commit `.env` files containing real credentials.

## Backend (`server/.env`)

### Server, Storage & CORS

| Variable | Default | Notes |
|---|---|---|
| `HOST` | `127.0.0.1` | Loopback by default. Non-loopback bindings require `API_AUTH_TOKEN` and (if `AUTH_ENABLED=true`) `AUTH_ENCRYPTION_KEY`. |
| `PORT` | `8000` | HTTP/WebSocket listen port. |
| `APP_ENV` | `development` | Set to `production` or `prod` to enforce production startup guards. |
| `MONGODB_URI` | *(empty)* | Optional Atlas connection string. Omit for offline local-only mode. |
| `MONGODB_DATABASE` | `agamotto` | Target MongoDB database name. |
| `LOCAL_DATA_DIR` | `.agamotto` | Directory containing `agamotto_ledger.redb`. |
| `CORS_ORIGINS` | `http://localhost:5173` | Comma-separated allowed origins. Wildcard `*` is disabled when `AUTH_ENABLED=true`. |
| `RUST_LOG` | `info,agamotto_server=info` | Tracing filter expression. |
| `ALLOWED_WORKSPACES` | *(cwd)* | Allowed workspace roots (semicolon-separated on Windows, colon-separated on Unix, or comma-separated). |

### Machine-to-Machine Hook Auth

| Variable | Default | Notes |
|---|---|---|
| `API_AUTH_TOKEN` | *(empty)* | Bearer / `x-api-key` token (≥ 24 chars recommended) for `agamotto-hook` and automated API calls. |
| `APPROVAL_AUTH_TOKEN` | *(empty)* | Dedicated token for machine approval resolution. |
| `ALLOW_UNAUTHENTICATED_LOOPBACK` | `true` | Allows unauthenticated loopback requests **only** when `AUTH_ENABLED=false` and no machine tokens are set. |

### Interactive Console Authentication

| Variable | Default | Notes |
|---|---|---|
| `AUTH_ENABLED` | `true` | Cannot be `false` when `APP_ENV=production`. |
| `AUTH_ENCRYPTION_KEY` | *(empty)* | Base64-encoded 32-byte AES-256-GCM key for encrypting TOTP MFA secrets at rest. **Required** in production and on non-loopback bindings. Generate with `openssl rand -base64 32`. |
| `INITIAL_ADMIN_EMAIL` | *(empty)* | Optional startup bootstrap admin email (used only if no users exist). |
| `INITIAL_ADMIN_PASSWORD` | *(empty)* | Optional startup bootstrap admin password (must satisfy 12+ char policy). |
| `INITIAL_ADMIN_NAME` | `Agamotto Administrator` | Display name for bootstrap admin. |
| `ALLOW_OPEN_REGISTRATION` | `true` | Open self-registration toggle in `AuthConfig`. Note: `register_user` currently permits self-registration unconditionally (first account = `Administrator`, subsequent = `ReadOnlyAuditor`) and `/auth/me` reports `true`. |
| `SESSION_TTL_SECONDS` | `86400` | Absolute session lifetime (`60..=2592000`). |
| `SESSION_IDLE_TIMEOUT_SECONDS` | `1800` | Idle session expiry (`60..=SESSION_TTL_SECONDS`). |
| `STEP_UP_TTL_SECONDS` | `300` | Freshness window for step-up re-authentication (`30..=3600`). |
| `COOKIE_SECURE` | `false` | Automatically forced `true` when `APP_ENV=production`. |
| `COOKIE_NAME` | `agamotto_session` | Session cookie name (non-empty). |
| `COOKIE_SAMESITE` | `Lax` | `Lax`, `Strict`, or `None` (`None` requires `COOKIE_SECURE=true`). |
| `MFA_ISSUER` | `Agamotto` | Issuer label shown in authenticator apps. |
| `MFA_CHALLENGE_TTL_SECONDS` | `300` | MFA login challenge expiration. |
| `PASSWORD_RESET_TTL_SECONDS` | `900` | Single-use password reset token TTL. |
| `AUTH_RATE_LIMIT_PER_MINUTE` | `20` | Auth endpoint rate limit per minute. |
| `LOGIN_MAX_ATTEMPTS` | `5` | Consecutive failures before temporary lockout (`1..=50`). |
| `LOGIN_LOCKOUT_SECONDS` | `900` | Temporary account lockout duration (`60..=86400`). |
| `WEBAUTHN_RP_ID` | `localhost` | Relying Party ID (domain) for passkeys. |
| `WEBAUTHN_RP_ORIGIN` | `http://localhost:5173` | Allowed origin for passkeys. |
| `WEBAUTHN_RP_NAME` | `Agamotto Security Console` | Display name shown in passkey prompts. |

### Hardening, Sync & Policy

| Variable | Default | Notes |
|---|---|---|
| `MAX_REQUEST_BODY_BYTES` | `1048576` | Max HTTP request payload size (1 MiB). |
| `RATE_LIMIT_PER_MINUTE` | `300` | General API rate limit per IP per minute (`/health` excluded). |
| `APPROVAL_TTL_SECONDS` | `300` | Human approval expiration window (timeout → `REFUSE`). |
| `HOOK_TIMEOUT_SECONDS` | `10` | Hook bridge timeout (HTTP layer uses `max(HOOK_TIMEOUT_SECONDS, 15)`). |
| `MONGO_SYNC_INTERVAL_SECONDS` | `5` | Background `sync_outbox` polling interval. |
| `POLICY_VERSION` | `1.0.0` | Version tag recorded on decisions and audit events. |

## Hook Bridge CLI (`agamotto-hook`)

Reads `AGAMOTTO_HOST` (`127.0.0.1`), `AGAMOTTO_PORT` (`8000`), `HOOK_TIMEOUT_SECONDS` (`10`), and optional `API_AUTH_TOKEN`.

## Frontend (`client/.env`)

| Variable | Default | Notes |
|---|---|---|
| `VITE_API_BASE_URL` | `http://localhost:8000/api/v1` | Backend REST API base URL. |
| `VITE_WS_URL` | `ws://localhost:8000/ws` | Backend WebSocket URL. |

## Related Documentation

- [Production Setup](./production-setup.md)
- [Authentication Overview](../07-authentication/authentication-overview.md)
