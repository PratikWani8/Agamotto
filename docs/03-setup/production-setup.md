# Production Setup

Checklist for running Agamotto safely outside local development.

## Required Production Configuration

`AuthConfig::validate` in `server/src/config/mod.rs` enforces fail-closed startup when `APP_ENV=production`:

- `AUTH_ENABLED` **cannot** be `false`.
- `AUTH_ENCRYPTION_KEY` **must** be set to a valid base64-encoded 32-byte key (generate with `openssl rand -base64 32` and store in a secret manager).
- `COOKIE_SECURE` is forced `true` — terminate TLS in front of the server so browsers send cookies and WebAuthn ceremonies work over HTTPS.
- `ALLOW_UNAUTHENTICATED_LOOPBACK=false`.
- Set `API_AUTH_TOKEN` and `APPROVAL_AUTH_TOKEN` to distinct random secrets (≥ 24 chars) if using hook automation.
- Set `WEBAUTHN_RP_ID` to your production domain and `WEBAUTHN_RP_ORIGIN` to the exact `https://` origin.
- Set `CORS_ORIGINS` explicitly to your frontend origin (never `*`).
- Keep `HOST=127.0.0.1` behind a reverse proxy rather than exposing the interception port directly to the public internet.

## Provisioning Note

> [!WARNING]
> Because `register_user` currently permits self-registration unconditionally (assigning `READ_ONLY_AUDITOR` after the first user), create your `Administrator` account immediately on startup (or via `INITIAL_ADMIN_EMAIL` / `INITIAL_ADMIN_PASSWORD`) before exposing the console to users, and review whether self-registration should be restricted at your reverse proxy or re-gated in code for private deployments.

## Related Documentation

- [Deployment](../11-operations/deployment.md)
- [Security Best Practices](../12-security/security-best-practices.md)
- [Known Limitations](../12-security/known-limitations.md)
