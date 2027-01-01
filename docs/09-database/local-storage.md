# Local Storage (`redb`)

Agamotto stores all authoritative state in an embedded `redb` v2 database at:

```text
<LOCAL_DATA_DIR>/agamotto_ledger.redb   (default: .agamotto/agamotto_ledger.redb)
```

## Table Inventory (`server/src/storage/ledger.rs`)

### Enforcement & Metadata (queued to `sync_outbox`)
- `agents`, `sessions`, `sources`
- `files`, `file_path_index`
- `lineage`, `decisions`, `approvals`
- `audit_events_by_seq`, `audit_event_id_index`
- `policies`, `integrations`
- `sync_outbox` — pending MongoDB Atlas mirror queue
- `meta` — `policy_version`, `audit_last_sequence`, `audit_head_hash`, `schema_version` (`"1"`)

### Authentication (strictly local-only, never synced)
- `auth_users`, `auth_user_email_index`
- `auth_sessions`, `auth_session_token_index`
- `auth_mfa_challenges`, `auth_password_resets`
- `auth_passkeys`, `auth_passkey_challenges`

## Availability & Fail-Closed Behavior

- Security writes execute inside atomic `redb` write transactions.
- If `redb` becomes unavailable or corrupted, `ledger.is_healthy()` returns `false`, protected operations fail closed, and `GET /health` returns HTTP `503`.

## Related Documentation

- [Database Architecture](../02-architecture/database-architecture.md)
- [Synchronization](./synchronization.md)
- [Recovery & Backup](./recovery-and-backup.md)
