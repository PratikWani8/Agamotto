# Maintenance

## Routine Tasks

- **Verify audit chain**: Periodically run `GET /api/v1/audit-events/verify` and record `head_hash` externally if stronger tamper detection is needed.
- **Back up `redb`**: Snapshot `<LOCAL_DATA_DIR>/agamotto_ledger.redb` during maintenance windows (see [Recovery & Backup](../09-database/recovery-and-backup.md)).
- **Rotate tokens**: Rotate `API_AUTH_TOKEN` and `APPROVAL_AUTH_TOKEN` periodically across both server `.env` and hook runner environments.
- **Audit dependencies**: Run `cargo audit` (if installed) and `npm audit` regularly to track upstream security advisories.
- **Review active sessions & users**: Inspect `/security-settings` and `GET /api/v1/auth/users` to remove stale accounts or sessions.
- **Key rotation caveat**: Changing `AUTH_ENCRYPTION_KEY` invalidates decryption of existing AES-256-GCM-encrypted TOTP secrets. Users would need MFA re-enrollment unless secrets are re-encrypted during migration.

## Related Documentation

- [Deployment](./deployment.md)
- [Security Best Practices](../12-security/security-best-practices.md)
