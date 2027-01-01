# Authentication API

All endpoints are mounted under `/api/v1/auth` (`server/src/api/routes/mod.rs`, `server/src/auth/handlers.rs`).

| Method | Path | Auth | Permission / Requirement | Purpose |
|---|---|---|---|---|
| `POST` | `/api/v1/auth/register` | Public | None (first user = `Administrator`, else `ReadOnlyAuditor`) | Create a local account |
| `POST` | `/api/v1/auth/login` | Public | None (rate-limited, lockout-protected) | Authenticate with email/password |
| `POST` | `/api/v1/auth/mfa/verify` | Public or Cookie | Valid `challenge_token` or active session + CSRF | Confirm MFA enrollment or finish MFA login |
| `POST` | `/api/v1/auth/password/forgot` | Public | None | Request single-use reset token (`dev_reset_token` in non-prod only) |
| `POST` | `/api/v1/auth/password/reset` | Public | Valid single-use reset token | Reset password & revoke all existing sessions |
| `POST` | `/api/v1/auth/passkeys/login/start` | Public | None | Begin WebAuthn assertion ceremony |
| `POST` | `/api/v1/auth/passkeys/login/finish` | Public | Valid challenge + signature | Complete WebAuthn login & set session cookie |
| `GET` | `/api/v1/auth/me` | Public | Returns `{ authenticated: false }` if unauthenticated | Restore session state + in-memory `csrf_token` |
| `POST` | `/api/v1/auth/logout` | Cookie | `SessionsManageOwn` + CSRF | Revoke current session & clear cookie |
| `POST` | `/api/v1/auth/logout-all` | Cookie | `SessionsManageOwn` + CSRF + Step-Up | Revoke all user sessions |
| `GET` | `/api/v1/auth/sessions` | Cookie | `SessionsManageOwn` | List active sessions with device/IP/activity metadata |
| `DELETE` | `/api/v1/auth/sessions/{id}` | Cookie | `SessionsManageOwn` + CSRF | Revoke a specific session |
| `POST` | `/api/v1/auth/password/change` | Cookie | `SessionsManageOwn` + CSRF | Change password (verifies current password) |
| `POST` | `/api/v1/auth/step-up` | Cookie | `SessionsManageOwn` + CSRF | Refresh step-up verification (password + MFA if enabled) |
| `POST` | `/api/v1/auth/mfa/enroll` | Cookie | `SessionsManageOwn` + CSRF | Generate encrypted pending TOTP secret + QR data URL |
| `POST` | `/api/v1/auth/mfa/disable` | Cookie | `SessionsManageOwn` + CSRF | Disable MFA (requires password + MFA code) |
| `POST` | `/api/v1/auth/mfa/recovery-codes` | Cookie | `SessionsManageOwn` + CSRF | Regenerate 10 single-use recovery codes |
| `GET` | `/api/v1/auth/passkeys` | Cookie | `SessionsManageOwn` | List registered passkeys |
| `DELETE` | `/api/v1/auth/passkeys/{id}` | Cookie | `SessionsManageOwn` + CSRF | Revoke a passkey |
| `POST` | `/api/v1/auth/passkeys/register/start` | Cookie | `SessionsManageOwn` + CSRF | Begin WebAuthn registration ceremony |
| `POST` | `/api/v1/auth/passkeys/register/finish` | Cookie | `SessionsManageOwn` + CSRF | Save verified passkey credential |
| `GET` | `/api/v1/auth/users` | Cookie | `UsersRead` (`Administrator`) | List console users |
| `POST` | `/api/v1/auth/users/{id}/role` | Cookie | `UsersManage` + CSRF + Step-Up | Update another user's role (self-change blocked) |
| `POST` | `/api/v1/auth/users/{id}/status` | Cookie | `UsersManage` + CSRF + Step-Up | Update another user's account status |

## Example: Login

```bash
curl -i -c cookies.txt -X POST http://127.0.0.1:8000/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"admin@example.com","password":"YourStrong!Password#99"}'
```

Returns `Set-Cookie: agamotto_session=...; HttpOnly; SameSite=Lax` and `{ "success": true, "data": { "mfa_required": false, "user": { ... }, "csrf_token": "..." } }` (or `mfa_required: true` with `mfa_challenge_token`).

## Common Errors
- `400 VALIDATION_ERROR`: Weak password, invalid email, mismatched confirmation
- `401 UNAUTHORIZED`: Generic invalid-credentials message (no user enumeration) or expired/revoked session
- `403 FORBIDDEN`: Missing/invalid `X-CSRF-Token`, insufficient RBAC permission, or `STEP_UP_REQUIRED`
- `429 RATE_LIMITED`: Exceeded `AUTH_RATE_LIMIT_PER_MINUTE`

## Related Documentation

- [Authentication Overview](../07-authentication/authentication-overview.md)
- [MFA & Recovery](../07-authentication/mfa-and-recovery.md)
- [Passkeys](../07-authentication/passkeys.md)
