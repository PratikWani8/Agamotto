# Frontend Services

All backend HTTP calls go through typed Axios modules in `client/src/services/` and `client/src/auth/auth.service.ts`.

## Core Client (`client/src/services/api.ts`)

- Sends `withCredentials: true` so the browser attaches the `HttpOnly` session cookie.
- Keeps `csrf_token` strictly **in memory** (`setInMemoryCsrfToken`) and injects `X-CSRF-Token` on `POST`, `PUT`, `PATCH`, and `DELETE`.
- **Does not** read or store authentication tokens in `localStorage` or `sessionStorage`.
- Invokes the registered unauthorized handler on `401` responses so `AuthContext` clears local session state.

## Service Modules

| File | Endpoints Covered |
|---|---|
| `auth/auth.service.ts` | `/api/v1/auth/*` + WebAuthn Base64URL conversion helpers |
| `services/dashboard.service.ts` | `/health`, `/api/v1/dashboard/overview` |
| `services/agents.service.ts` | `/api/v1/agents*`, `/api/v1/integrations*` |
| `services/sessions.service.ts` | `/api/v1/sessions*`, `/api/v1/sources*` |
| `services/lineage.service.ts` | `/api/v1/files*`, `/api/v1/lineage*` |
| `services/decisions.service.ts` | `/api/v1/decisions*`, `/api/v1/policies*` |
| `services/approvals.service.ts` | `/api/v1/approvals*` |
| `services/audit.service.ts` | `/api/v1/audit-events*` |

## Related Documentation

- [API Reference](../06-api-reference/README.md)
- [Configuration](./configuration.md)
