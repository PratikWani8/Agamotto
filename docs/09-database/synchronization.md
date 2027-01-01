# Synchronization

Background synchronization is implemented in `server/src/database/sync.rs`.

## Outbox Lifecycle

1. Every local security/metadata mutation writes atomically to its authoritative `redb` table **and** enqueues a `SyncOutboxEntry` in `sync_outbox`.
2. When `MONGODB_URI` is connected, `spawn_mongo_sync_worker` polls every `MONGO_SYNC_INTERVAL_SECONDS` (default `5`s) in batches of `50` (`SYNC_BATCH_SIZE`).
3. Before sending any document outside loopback, `redact_json_value()` recursively strips sensitive keys and secret patterns (defense in depth).
4. Successfully mirrored documents are acknowledged and removed from `sync_outbox`.
5. On error (e.g., transient Atlas outage), the batch stops and entries remain queued until connectivity recovers.

## Invariants

- Security enforcement **never** awaits MongoDB writes.
- `auth_*` tables **never** enter `sync_outbox` (no password hashes, MFA secrets, recovery codes, reset tokens, or session hashes leave the host).
- `audit_events` are mirrored insert-only to preserve append-only semantics.

## Related Documentation

- [Local Storage](./local-storage.md)
- [MongoDB Atlas](./mongodb-atlas.md)
