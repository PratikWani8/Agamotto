# Files & Lineage API

## Files Endpoints

| Method | Path | Permission | Purpose |
|---|---|---|---|
| `GET` | `/api/v1/files` | `FilesRead` | Paginated list of tracked workspace files |
| `GET` | `/api/v1/files/{id}` | `FilesRead` | Single `FileRecord` |
| `GET` | `/api/v1/files/{id}/lineage` | `FilesRead` | Provenance subgraph for a file |
| `POST` | `/api/v1/files/events/rename` | `FilesWrite` | Record file rename (`RENAMED` → destination inherits taint) |
| `POST` | `/api/v1/files/events/delete` | `FilesWrite` | Record file deletion (tombstoned as `DELETED`) |

## Lineage Endpoints

| Method | Path | Permission | Purpose |
|---|---|---|---|
| `GET` | `/api/v1/lineage` | `LineageRead` | Graph-ready `{ nodes, edges }` |
| `GET` | `/api/v1/lineage/{id}` | `LineageRead` | Single `LineageRecord` |

Supported query filters on `GET /api/v1/lineage`: `workspace_id`, `agent_id`, `session_id`, `file_id`, `source_id`, `taint_state`.

## Example: Query Lineage Graph

```bash
curl -b cookies.txt "http://127.0.0.1:8000/api/v1/lineage?taint_state=TAINTED"
```

## Related Documentation

- [File Lineage](../04-security-engine/file-lineage.md)
- [Taint Tracking](../04-security-engine/taint-tracking.md)
