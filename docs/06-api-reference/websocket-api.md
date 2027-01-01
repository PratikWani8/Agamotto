# WebSocket API

Endpoint: `ws://127.0.0.1:8000/ws` (`server/src/websocket/mod.rs`)

## Authentication & Lifecycle

- Requires `Permission::WsSubscribe` (authenticated session cookie or valid machine token when `AUTH_ENABLED=true`). Unauthorized upgrades return `401 Unauthorized`.
- Server sends `system.connected` immediately after upgrade.
- Server sends WebSocket `Ping` frames every **25 seconds**; sending text `"ping"` returns `system.pong`.
- For cookie-authenticated users, the server revalidates the `redb` session every **15 seconds**. If revoked or expired, it emits `auth.session.expired` and closes the socket.
- Slow clients receive `system.lagged` with `skipped_events` (broadcast buffer capacity: `512`).
- All payloads pass through `redact_json_value()` before transmission.

## Event Envelope

```json
{
  "event": "security.decision.created",
  "timestamp": "2027-01-01T12:00:00Z",
  "data": {}
}
```

## Emitted Events

- `system.connected`, `system.pong`, `system.lagged`
- `auth.session.expired`
- `agent.connected`
- `session.started`, `session.tainted`
- `file.tainted`
- `security.decision.created`, `security.operation.refused`
- `approval.requested`, `approval.resolved`

## Frontend Reconnection

`client/src/hooks/RealtimeContext.tsx` connects only when authenticated (or when `auth_enabled` is `false`), reconnects with exponential backoff on disconnect, and calls `refreshAuth()` + closes on `auth.session.expired`.

## Related Documentation

- [Sessions & CSRF](../07-authentication/sessions-and-csrf.md)
- [Dashboard](../08-frontend/dashboard.md)
