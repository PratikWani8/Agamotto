# Agamotto — Security Console Frontend

React 18 + TypeScript + Vite dashboard for **Agamotto**, a Universal Security Verification Layer for AI Coding Agents (Claude Code, Antigravity, and custom hooked agents).

## Features

- **Dashboard**: Real-time posture summary cards, 4 interactive Recharts visualizations (decisions timeline, ACT/ASK/REFUSE split, tainted vs clean sessions, event categories), recent events, agent status, pending approvals, and taint propagation activity.
- **Live Monitoring**: Real-time WebSocket event stream (`/ws`) with exponential backoff reconnection paired with paginated audit ledger records.
- **AI Agents**: Registered coding agents with verified backend connection status and session history drawer.
- **Sessions**: Execution session tracking with `CLEAN` / `TAINTED` state, source linkage, and tabbed detail drawer (Events, Files, Decisions).
- **File Lineage Explorer**: Interactive `@xyflow/react` provenance DAG with zoom, pan, minimap, topological auto-layout, taint-path highlighting, multi-facet filtering, and node inspector panel. Strictly renders backend-provided provenance records.
- **Security Decisions**: Deterministic `ACT` / `ASK` / `REFUSE` decision history with blast radius, policy rule, and explanation drawer.
- **Approval Queue**: Human-in-the-loop approval center with Zod-validated reviewer dialog calling `POST /api/v1/approvals/:id/approve` and `POST /api/v1/approvals/:id/reject`. Updates UI strictly after server confirmation.
- **Threat Sources**: Source trust classifications cross-referenced with associated tainted files.
- **Policy Engine**: Read-only deterministic 2×2 security matrix and active backend policy rules.
- **Audit Logs**: Append-only security event history with on-demand SHA-256 hash-chain tamper-evidence verification (`GET /api/v1/audit-events/verify`).
- **Integrations**: Setup instructions, copyable snippets, and registration status for Claude Code and Antigravity.
- **Settings**: Local operator identity, workspace defaults, light/dark/system theme, live polling, notifications, and backend endpoint/token overrides with live `/health` check.

## Environment Variables

Copy `.env.example` to `.env`:

```env
VITE_API_BASE_URL=http://localhost:8000/api/v1
VITE_WS_URL=ws://localhost:8000/ws
```

## Development

```bash
cd client
npm install
npm run dev
```

The console opens directly into the dashboard at `http://localhost:5173`.

## Testing & Production Build

```bash
npm run typecheck
npm test
npm run build
```

## Backend Contract

The frontend communicates directly with the Agamotto Rust/Axum server (`origin/server`) using typed service modules in `src/services/`:

- `GET /health`
- `GET /api/v1/dashboard/overview`
- `GET /api/v1/agents`, `GET /api/v1/agents/:id`, `GET /api/v1/agents/:id/sessions`
- `GET /api/v1/sessions`, `GET /api/v1/sessions/:id`, `GET /api/v1/sessions/:id/events`
- `GET /api/v1/sources`, `GET /api/v1/files`, `GET /api/v1/files/:id/lineage`
- `GET /api/v1/lineage`
- `GET /api/v1/decisions`
- `GET /api/v1/approvals`, `POST /api/v1/approvals/:id/approve`, `POST /api/v1/approvals/:id/reject`
- `GET /api/v1/audit-events`, `GET /api/v1/audit-events/verify`
- `GET /api/v1/policies`
- `GET /api/v1/integrations`
- `WS /ws`

When the backend is unreachable or returns an error, explicit error and retry states are displayed — the frontend never fabricates or falls back to mock security records.
