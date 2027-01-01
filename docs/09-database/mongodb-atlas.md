# MongoDB Atlas (Optional Mirror)

MongoDB Atlas is an **optional** hosted metadata mirror configured via `MONGODB_URI` and `MONGODB_DATABASE` (default `agamotto`).

> [!IMPORTANT]
> Agamotto **never** depends on MongoDB Atlas for security enforcement, policy evaluation, approvals, or authentication. Do not move authoritative enforcement to MongoDB.

## Collections (`server/src/database/mongo.rs`)

- `agents`, `sessions`, `sources`, `files`, `lineage`, `decisions`, `approvals`, `audit_events`, `policies`, `integrations`

Auth records (`auth_*` tables) are **never** mirrored to MongoDB.

## Schema & Indexes

- Created with lightweight Atlas M0-compatible `$jsonSchema` validators (`validationLevel: "moderate"`, `validationAction: "error"`).
- Does not require multi-document transaction topologies (Atlas M0 compatible).
- Plain collection creation fallback is used if validator creation fails on a restricted deployment.

## Offline Mode

When `MONGODB_URI` is empty or unset, the server runs in offline local-only mode and `/health` reports `"database": "offline_local_only"`.

## Related Documentation

- [Synchronization](./synchronization.md)
- [Recovery & Backup](./recovery-and-backup.md)
