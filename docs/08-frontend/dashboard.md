# Dashboard Modules

Console routes are defined in `client/src/App.tsx` and `client/src/config/navigation.ts`, wrapped inside `<ProtectedRoute><AppLayout /></ProtectedRoute>`.

| Route | Page | Purpose |
|---|---|---|
| `/` | `LandingPage` | Public product landing page with `AeroShards` background (WebGPU + Canvas 2D fallback) |
| `/dashboard` | `DashboardPage` | Security posture cards, Recharts visualizations, recent events, agent status, pending approvals |
| `/monitoring` | `LiveMonitoringPage` | Live WebSocket stream paired with audit records |
| `/agents` | `AgentsPage` | Registered agents, connection status, and session history |
| `/sessions` | `SessionsPage` | Execution sessions (`CLEAN`/`TAINTED`), sources, and detail drawer |
| `/lineage` | `LineagePage` | Interactive `@xyflow/react` provenance DAG with auto-layout and taint-path highlighting |
| `/decisions` | `DecisionsPage` | Deterministic `ACT` / `ASK` / `REFUSE` history and explanation drawer |
| `/approvals` | `ApprovalsPage` | Human approval queue (`approve` / `reject` with step-up verification) |
| `/sources` | `SourcesPage` | Classified sources and associated tainted files |
| `/policies` | `PoliciesPage` | Read-only 2×2 policy matrix and rule viewer |
| `/audit` | `AuditLogsPage` | Append-only audit events with on-demand SHA-256 chain verification |
| `/integrations` | `IntegrationsPage` | Claude Code & Antigravity setup instructions and registered integrations |
| `/security-settings` | `SecuritySettingsPage` | MFA setup/disable, recovery codes, passkeys, password change, active sessions |
| `/settings` | `SettingsPage` | Local UI preferences (theme, workspace defaults, endpoint display) |

## Auth Routes (Public)
- `/auth/login`, `/auth/register`, `/auth/mfa`, `/auth/forgot-password`, `/auth/reset-password`

## Related Documentation

- [Frontend Architecture](../02-architecture/frontend-architecture.md)
- [Components](./components.md)
- [Frontend Services](./frontend-services.md)
