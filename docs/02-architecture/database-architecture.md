# Database Architecture

Agamotto uses a **local-first hybrid storage model**:

| Store | Role | Authoritative? | Offline Behavior |
|---|---|---|---|
| **Embedded `redb`** (`LOCAL_DATA_DIR/agamotto_ledger.redb`) | Enforcement state, lineage, approvals, audit chain, sync outbox, and all authentication records | **Yes** | Full enforcement & auth continue; fails closed if `redb` itself is corrupted/unavailable |
| **MongoDB Atlas** (`MONGODB_URI`, optional) | Asynchronous metadata mirror across 10 collections for hosted dashboards/analytics | **No** | Queues entries in `sync_outbox`; `/health` reports `"database": "disconnected"` and `"status": "degraded"` |

## `redb` Tables (`server/src/storage/ledger.rs`)

### Security & Metadata Tables (mirrored via `sync_outbox`)
- `agents`, `sessions`, `sources`, `files`, `file_path_index`, `lineage`, `decisions`, `approvals`, `audit_events_by_seq`, `audit_event_id_index`, `policies`, `integrations`
- Internal: `sync_outbox`, `meta` (`policy_version`, `audit_last_sequence`, `audit_head_hash`, `schema_version`)

### Local-Only Auth Tables (**never** synced to MongoDB)
- `auth_users`, `auth_user_email_index`
- `auth_sessions`, `auth_session_token_index`
- `auth_mfa_challenges`, `auth_password_resets`
- `auth_passkeys`, `auth_passkey_challenges`

## MongoDB Collections (`server/src/database/mongo.rs`)

`agents`, `sessions`, `sources`, `files`, `lineage`, `decisions`, `approvals`, `audit_events`, `policies`, `integrations` — created with Atlas M0-compatible `$jsonSchema` validation (`validationLevel: "moderate"`) and indexes without requiring multi-document transaction topologies.

## Related Documentation

- [Local Storage (`redb`)](../09-database/local-storage.md)
- [MongoDB Atlas](../09-database/mongodb-atlas.md)
- [Synchronization](../09-database/synchronization.md)
- [Recovery & Backup](../09-database/recovery-and-backup.md)
