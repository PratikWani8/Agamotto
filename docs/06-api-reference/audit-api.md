# Audit API

Audit endpoints are strictly **read-only** — no `PUT`, `PATCH`, or `DELETE` routes exist.

| Method | Path | Permission | Purpose |
|---|---|---|---|
| `GET` | `/api/v1/audit-events` | `AuditRead` | Paginated newest-first audit events |
| `GET` | `/api/v1/audit-events/{id}` | `AuditRead` | Single audit event |
| `GET` | `/api/v1/audit-events/verify` | `AuditRead` | Verify full SHA-256 hash chain integrity |

Supported query parameters on `GET /api/v1/audit-events`: `page`, `limit`, `agent_id`, `session_id`, `decision`, `category`, `from`, `to`.

## Example: Verify Audit Chain

```bash
curl -b cookies.txt http://127.0.0.1:8000/api/v1/audit-events/verify
```

Response `data`: `valid`, `total_events`, `last_sequence`, `head_hash`, `broken_at_sequence`, `error`, `tamper_evident_note`, `verified_at`.

## Related Documentation

- [Audit Integrity](../04-security-engine/audit-integrity.md)
- [Threat Model](../12-security/threat-model.md)
