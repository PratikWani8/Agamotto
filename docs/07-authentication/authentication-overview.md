# Authentication Overview

Agamotto implements local-first interactive console authentication in `server/src/auth/` and `client/src/auth/`. All auth records live strictly in local `redb` tables and are **never** synchronized to MongoDB Atlas.

## Authentication Workflow

```mermaid
flowchart TD
    L["POST /api/v1/auth/login"] --> RL{"Rate limit / Lockout OK?"}
    RL -->|No| E429["401 / 429 Error"]
    RL -->|Yes| PW["Argon2id Verify (dummy verify if unknown email)"]
    PW -->|Fail| FAIL["Increment failures; lock at LOGIN_MAX_ATTEMPTS"]
    PW -->|Pass| MFA{"MFA Enabled?"}
    MFA -->|Yes| CH["Issue short-lived mfa_challenge_token"]
    CH --> MV["POST /api/v1/auth/mfa/verify (TOTP or single-use recovery code)"]
    MV -->|Pass| SES["Create opaque session + HttpOnly cookie + in-memory csrf_token"]
    MFA -->|No| SES
```

## Password Policy (`server/src/auth/password.rs`)

- Algorithm: **Argon2id** (`m=19456 KiB, t=2, p=1`, random salt via `OsRng`)
- Length: **12–128 characters**
- Complexity: At least **3 of 4** character classes (lowercase, uppercase, digits, symbols)
- Rejects common weak substrings (`password`, `123456`, `qwerty`, `agamotto`, etc.), excessive character repetition, and email local-parts (≥ 4 chars)

## Brute-Force & Enumeration Protection

- Generic `401` message for both unknown emails and wrong passwords.
- Dummy Argon2id verification on unknown emails reduces timing side channels.
- Temporary account lockout (`LOGIN_MAX_ATTEMPTS` = `5`, `LOGIN_LOCKOUT_SECONDS` = `900`). Accounts are **never** permanently locked.
- Auth endpoint rate limiting (`AUTH_RATE_LIMIT_PER_MINUTE` = `20`).
- Suspicious login detection logs new IP / User-Agent events to `AuditCategory::Auth`.

## Password Reset

- `POST /api/v1/auth/password/forgot` generates a cryptographically random, single-use, short-lived (`PASSWORD_RESET_TTL_SECONDS`) token stored as SHA-256 hash.
- **Dev limitation**: No SMTP provider is integrated yet; non-production environments return `dev_reset_token` directly in the response. Production never exposes it.
- Completing `POST /api/v1/auth/password/reset` revokes **all** existing sessions for the user.

## Related Documentation

- [MFA & Recovery](./mfa-and-recovery.md)
- [Passkeys](./passkeys.md)
- [Sessions & CSRF](./sessions-and-csrf.md)
- [Roles & Permissions](./roles-and-permissions.md)
