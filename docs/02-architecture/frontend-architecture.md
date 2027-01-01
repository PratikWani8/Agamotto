# Frontend Architecture

The frontend (`client/`) is a React 18 + TypeScript + Vite single-page application styled with Tailwind CSS and Radix UI primitives. It contains **no security engine logic** and never fabricates fallback security records.

## Provider & Routing Hierarchy

Defined in `client/src/App.tsx`:

```mermaid
flowchart TD
    EB["ErrorBoundary"] --> QC["QueryClientProvider (TanStack Query)"]
    QC --> SP["SettingsProvider (Theme, API URLs, local prefs)"]
    SP --> AP["AuthProvider (Session restore, in-memory CSRF, RBAC)"]
    AP --> RP["RealtimeProvider (WebSocket + /health polling)"]
    RP --> TP["TooltipProvider"]
    TP --> BR["BrowserRouter"]
    BR --> PUB["Public Routes (/, /auth/*)"]
    BR --> PROT["ProtectedRoute -> AppLayout -> Console Routes"]
```

## Key Layers

- **Pages (`client/src/pages/`)**: 12 console routes covering Dashboard, Live Monitoring, AI Agents, Sessions, File Lineage, Security Decisions, Approval Queue, Threat Sources, Policy Engine, Audit Logs, Integrations, and Settings.
- **Authentication (`client/src/auth/`)**: Dedicated login, registration (auto sign-in to `/dashboard`), MFA verification, forgot/reset password, `StepUpModal`, and `/security-settings`.
- **Landing Page (`client/src/landing/`)**: Public marketing/architecture experience at `/` with `AeroShards` (WebGPU via `vgpu` with Canvas 2D fallback).
- **Services (`client/src/services/`)**: Typed Axios client (`api.ts`) using `withCredentials: true`, in-memory `X-CSRF-Token` injection on mutating requests, and per-domain service modules (`dashboard`, `agents`, `sessions`, `lineage`, `decisions`, `approvals`, `audit`).
- **State Management**:
  - **Server state**: TanStack Query (`queryKeys.ts`, 10s staleTime, `refetchOnWindowFocus: false`, 1 retry).
  - **Auth state**: `AuthContext` populated from `GET /api/v1/auth/me`.
  - **Realtime state**: `RealtimeContext` maintains `/ws` lifecycle with exponential backoff and `/health` status.
  - **UI preferences**: `SettingsContext` (theme, sidebar state, operator defaults). Auth tokens are never persisted in `localStorage` or `sessionStorage`.

## Related Documentation

- [Dashboard](../08-frontend/dashboard.md)
- [Components](../08-frontend/components.md)
- [Frontend Services](../08-frontend/frontend-services.md)
- [Configuration](../08-frontend/configuration.md)
