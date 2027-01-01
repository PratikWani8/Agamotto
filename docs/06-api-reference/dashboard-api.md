# Dashboard API

## Health Endpoint

`GET /health` (unauthenticated, excluded from rate limiting)

Reports real subsystem health:
- `status`: `"ok"` (or `"degraded"` when MongoDB disconnected; HTTP `503` when local `redb` ledger unavailable)
- `service`: `"agamotto"`
- `database`: `"connected"` | `"disconnected"` | `"offline_local_only"`
- `security_engine`: `"running"` | `"unavailable"`

## Dashboard Overview

`GET /api/v1/dashboard/overview` (requires `DashboardRead`)

Returns real aggregated counts from stored records:
- `agents` (`total`, `active`)
- `sessions` (`total`, `clean`, `tainted`)
- `decisions` (`act`, `ask`, `refuse`)
- `approvals` (`pending`)
- `security_events` (`total`, `blocked`)
- `recent_events`, `decision_timeline`, `agent_status`

## Related Documentation

- [Dashboard](../08-frontend/dashboard.md)
- [Monitoring](../11-operations/monitoring.md)
