# File Lineage

File lineage models how provenance moves through a workspace across files, sessions, and agents.

## Workspace Identity & Deterministic File IDs

`WorkspacePathGuard` (`server/src/security/path_guard.rs`) computes workspace-scoped IDs:

```text
file_id = "file_" + sha256(workspace_id + "::" + lowercase(normalized_rel_path))[0..16]
```

All paths are normalized relative to `ALLOWED_WORKSPACES`. Traversal (`..`, double URL-encoded `%2e%2e%2f`), null bytes, Windows UNC paths (`\\server\share`), and symlinks escaping the root are rejected with `PATH_VIOLATION`.

## File Lifecycle Policies (`taint_tracker.rs`)

| Event | Behavior |
|---|---|
| **Create / Modify** | Merges `session.source_ids` and `parent_file_ids`, adds contributing agent/session IDs, increments `revision`, keeps `taint_state` sticky (`TAINTED` never reverts to `CLEAN`). |
| **Rename** (`POST /api/v1/files/events/rename`) | Marks original record `lifecycle_state = RENAMED` with `renamed_to_file_id`. Destination inherits `taint_state`, `source_ids`, `parent_file_ids` (including old `file_id`), `sensitive` flag, and contributing agents/sessions. |
| **Delete** (`POST /api/v1/files/events/delete`) | Tombstones record with `lifecycle_state = DELETED` rather than deleting it, preserving full provenance history in graphs and audits. |

## Graph Representation (`GET /api/v1/lineage`)

Returns graph-ready `{ nodes, edges }` strictly from stored records:
- **Node types**: `SOURCE`, `AGENT`, `SESSION`, `FILE`, `DECISION`
- **Relationships**: recorded provenance edges with `id`, `source`, `target`, `relationship`, and `timestamp`.

## Related Documentation

- [Taint Tracking](./taint-tracking.md)
- [Files & Lineage API](../06-api-reference/files-and-lineage-api.md)
- [Dashboard](../08-frontend/dashboard.md)
