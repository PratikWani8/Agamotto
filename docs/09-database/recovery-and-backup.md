# Recovery & Backup

## Backing Up the Local Ledger

1. Stop `agamotto-server` cleanly so `redb` flushes all pending write transactions.
2. Copy `<LOCAL_DATA_DIR>/agamotto_ledger.redb` to encrypted backup storage.
3. Back up `AUTH_ENCRYPTION_KEY` **separately** in a secret manager. Without it, stored TOTP MFA secrets cannot be decrypted.

## Restoring the Local Ledger

1. Stop `agamotto-server`.
2. Restore `agamotto_ledger.redb` into `<LOCAL_DATA_DIR>/`.
3. Ensure the matching `AUTH_ENCRYPTION_KEY` is configured.
4. Start `agamotto-server`.
5. Verify health (`GET /health`) and audit chain integrity (`GET /api/v1/audit-events/verify`).

## Recovering From MongoDB Outages

No manual action is required:
- While Atlas is unreachable, `GET /health` reports `"database": "disconnected"` and `"status": "degraded"`, while local enforcement continues uninterrupted.
- When Atlas returns, `sync_once()` drains queued `sync_outbox` records automatically.

## Related Documentation

- [Local Storage](./local-storage.md)
- [Audit Integrity](../04-security-engine/audit-integrity.md)
- [Maintenance](../11-operations/maintenance.md)
