# Sessions API

| Method | Path | Permission | Purpose |
|---|---|---|---|
| `GET` | `/api/v1/sessions` | `SessionsRead` | Paginated list of agent sessions |
| `GET` | `/api/v1/sessions/{id}` | `SessionsRead` | Single session with `taint_state`, `source_ids`, `parent_file_ids` |
| `GET` | `/api/v1/sessions/{id}/events` | `SessionsRead` | Audit events associated with a session |
| `POST` | `/api/v1/sessions` | `SessionsWrite` | Create a new agent session |

## Also: Sources Endpoints

| Method | Path | Permission | Purpose |
|---|---|---|---|
| `GET` | `/api/v1/sources` | `SourcesRead` | Paginated list of classified sources |
| `GET` | `/api/v1/sources/{id}` | `SourcesRead` | Single source record |
| `POST` | `/api/v1/sources` | `SourcesWrite` | Register & classify an incoming source (anti-spoofing enforced) |

## Example: Register Untrusted Source

```bash
curl -X POST http://127.0.0.1:8000/api/v1/sources \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer <API_AUTH_TOKEN>" \
  -d '{"source_type":"GITHUB_ISSUE","source_identifier":"https://github.com/org/repo/issues/42","agent_id":"agt_claude","session_id":"ses_1","workspace_id":"my-repo","verified_local":false}'
```

## Related Documentation

- [Taint Tracking](../04-security-engine/taint-tracking.md)
- [Files & Lineage API](./files-and-lineage-api.md)
