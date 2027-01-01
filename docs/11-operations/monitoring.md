# Monitoring

## Health Endpoint (`GET /health`)

Poll `GET /health` for liveness and subsystem readiness:

- HTTP `200`, `status: "ok"`: `redb` healthy, MongoDB connected or `offline_local_only`.
- HTTP `200`, `status: "degraded"`: `redb` healthy, MongoDB `disconnected` (outbox queueing active).
- HTTP `503`, `security_engine: "unavailable"`: local `redb` ledger unhealthy — protected operations fail closed.

## Structured Logging

Controlled via `RUST_LOG` (default `info,agamotto_server=info`). Uses `tracing` and `tracing-subscriber` (JSON/fmt support). Secrets are redacted and auth handlers never log passwords, MFA codes, reset tokens, or session tokens.

## Console Telemetry

- **Dashboard** (`/dashboard`): Decision counts (`ACT` / `ASK` / `REFUSE`), clean vs tainted sessions, pending approvals, recent events.
- **Live Monitoring** (`/monitoring`): Real-time WebSocket stream (`/ws`).
- **Audit Verification**: Periodically invoke `GET /api/v1/audit-events/verify` to confirm SHA-256 hash chain continuity.

## Related Documentation

- [Dashboard API](../06-api-reference/dashboard-api.md)
- [Troubleshooting](./troubleshooting.md)
