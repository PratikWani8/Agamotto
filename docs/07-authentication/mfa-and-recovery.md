# MFA & Recovery Codes

Agamotto supports RFC 6238 TOTP multi-factor authentication compatible with Google Authenticator, Microsoft Authenticator, and Authy (`server/src/auth/mfa.rs`, `server/src/auth/recovery.rs`).

## TOTP Enrollment Flow

1. Authenticated user calls `POST /api/v1/auth/mfa/enroll` (with `X-CSRF-Token`).
2. Server generates a random TOTP secret, encrypts it at rest with **AES-256-GCM** (`AUTH_ENCRYPTION_KEY`, 12-byte nonce, base64 stored in `redb`), and returns a QR code PNG data URL + manual base32 secret.
3. User confirms with a valid 6-digit code via `POST /api/v1/auth/mfa/verify` (±1 time-step skew).
4. Server activates MFA and returns **10 single-use recovery codes** (`XXXX-XXXX-XXXX`) **once**.

## Recovery Codes

- Only user-salted SHA-256 hashes are stored in `redb`.
- Verification uses constant-time comparison.
- A redeemed code is removed immediately and cannot be replayed.
- Audit logs record recovery-code usage without ever storing the code value.
- Regenerating codes (`POST /api/v1/auth/mfa/recovery-codes`) or disabling MFA (`POST /api/v1/auth/mfa/disable`) requires password + MFA verification.

## Related Documentation

- [Authentication Overview](./authentication-overview.md)
- [Authentication API](../06-api-reference/authentication-api.md)
