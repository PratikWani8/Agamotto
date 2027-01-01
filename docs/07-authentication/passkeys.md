# Passkeys (WebAuthn)

Agamotto implements passwordless WebAuthn passkeys using pure-Rust **`webauthn-rs` v0.6** (`server/src/auth/passkeys.rs`), requiring no OpenSSL SDK.

## Configuration

| Variable | Default | Notes |
|---|---|---|
| `WEBAUTHN_RP_ID` | `localhost` | Domain bound to credentials |
| `WEBAUTHN_RP_ORIGIN` | `http://localhost:5173` | Exact allowed origin (must be `https://` in production) |
| `WEBAUTHN_RP_NAME` | `Agamotto Security Console` | Shown in browser/authenticator prompts |

## Flows

- **Registration** (authenticated):
  1. `POST /api/v1/auth/passkeys/register/start` creates a time-limited challenge stored in `auth_passkey_challenges`.
  2. Browser calls `navigator.credentials.create(...)`.
  3. `POST /api/v1/auth/passkeys/register/finish` verifies attestation, origin, RP ID, and stores the credential in `auth_passkeys`.
- **Login**:
  1. `POST /api/v1/auth/passkeys/login/start` returns assertion options for the user's email.
  2. Browser calls `navigator.credentials.get(...)`.
  3. `POST /api/v1/auth/passkeys/login/finish` verifies the signature, updates counter, and creates an `HttpOnly` session cookie + `csrf_token`.
- **Management**: `GET /api/v1/auth/passkeys` lists credentials; `DELETE /api/v1/auth/passkeys/{id}` revokes one.

## Limitations

- End-to-end WebAuthn authenticator signature ceremonies are not yet simulated inside automated Rust integration tests (`server/tests/auth_tests.rs`).

## Related Documentation

- [Authentication Overview](./authentication-overview.md)
- [Authentication API](../06-api-reference/authentication-api.md)
