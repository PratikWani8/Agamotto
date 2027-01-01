# API Reference

Base URL: `http://127.0.0.1:8000/api/v1`  
Health Check: `GET http://127.0.0.1:8000/health`  
OpenAPI 3.1 JSON: `GET /api/v1/openapi.json` (also `/openapi.json`)  
WebSocket: `ws://127.0.0.1:8000/ws`

> [!NOTE]
> OpenAPI 3.1 (`server/src/api/openapi.rs`) documents all security engine, lineage, decision, approval, audit, policy, integration, and hook endpoints. `/api/v1/auth/*` endpoints are implemented in `server/src/auth/handlers.rs` and documented below, but are not yet registered in `ApiDoc`.

## Response Envelopes

### Success
```json
{
  "success": true,
  "data": {},
  "meta": { "timestamp": "2027-01-01T12:00:00Z" }
}
```

### Paginated Success
```json
{
  "success": true,
  "data": [],
  "meta": { "page": 1, "limit": 20, "total": 0, "timestamp": "2027-01-01T12:00:00Z" }
}
```

### Error
```json
{
  "success": false,
  "error": { "code": "VALIDATION_ERROR", "message": "Human-readable explanation" }
}
```

## Authentication Methods

1. **Interactive Console**: `HttpOnly` cookie (`agamotto_session`) + `X-CSRF-Token` header on `POST`/`PUT`/`PATCH`/`DELETE`.
2. **Machine-to-Machine**: `Authorization: Bearer <API_AUTH_TOKEN>` (or `x-api-key`). Dedicated `APPROVAL_AUTH_TOKEN` is required for machine approvals when configured.

## Endpoint Guides

- [Authentication API](./authentication-api.md)
- [Agents API](./agents-api.md)
- [Sessions API](./sessions-api.md)
- [Security Decisions API](./security-decisions-api.md)
- [Approvals API](./approvals-api.md)
- [Files & Lineage API](./files-and-lineage-api.md)
- [Audit API](./audit-api.md)
- [Policies API](./policies-api.md)
- [Dashboard API](./dashboard-api.md)
- [WebSocket API](./websocket-api.md)
