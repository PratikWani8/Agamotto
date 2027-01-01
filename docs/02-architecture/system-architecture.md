# System Architecture

Agamotto separates **authoritative local enforcement** from **hosted metadata visibility** and **interactive dashboard presentation**.

## High-Level System Architecture

```mermaid
flowchart LR
    subgraph Agents["AI Coding Agents"]
        CC["Claude Code"]
        AG["Antigravity"]
        CU["Custom Agent"]
    end

    subgraph Bridge["Loopback Hook Bridge"]
        HB["agamotto-hook CLI"]
    end

    subgraph Server["Agamotto Server (Rust / Axum :8000)"]
        API["REST API (/api/v1) & WS (/ws)"]
        MW["Middleware (Auth, CSRF, RBAC, Rate Limit, Headers)"]
        SEC["SecurityEngine (Policy, Blast Radius, Taint, Lineage, Audit)"]
        AUTH["AuthService (Argon2id, TOTP, Passkeys, Sessions)"]
        SYNC["Background Mongo Sync Worker"]
    end

    subgraph Storage["Storage Layer"]
        REDB[("redb Local Ledger (Authoritative)")]
        MONGO[("MongoDB Atlas (Optional Mirror)")]
    end

    subgraph Client["React 18 Frontend (:5173)"]
        UI["Console Dashboard & Lineage Explorer"]
        LP["Landing Page (/)"]
    end

    CC -->|"PreToolUse stdin"| HB
    AG -->|"PreToolUse stdin"| HB
    HB -->|"POST /api/v1/hooks/*"| MW
    CU -->|"POST /api/v1/hooks/event"| MW
    UI -->|"HTTPS/HTTP + Cookie + X-CSRF-Token"| MW
    UI <-->|"WS /ws"| MW
    MW --> API
    API --> SEC
    API --> AUTH
    SEC --> REDB
    AUTH --> REDB
    REDB -->|"sync_outbox (redacted metadata only)"| SYNC
    SYNC -.->|"async upsert"| MONGO
```

## Component Responsibilities

| Component | Path | Responsibility |
|---|---|---|
| **Hook Bridge CLI** | `server/src/bin/agamotto-hook.rs` | Reads stdin hook JSON, calls loopback server with timeout, emits agent-specific allow/ask/deny contract, fails closed on error/timeout. |
| **Axum API & Middleware** | `server/src/api/` | Hosts `/health`, `/openapi.json`, `/ws`, and `/api/v1/*` with request ID, CORS, body limit, timeout, security headers, rate limiting, and auth/RBAC middleware. |
| **Security Engine** | `server/src/security/` | Deterministic policy engine, blast-radius classifier, source classifier, path guard, sticky taint tracker, lineage graph builder, secret redactor, and SHA-256 audit logger. |
| **Auth Service** | `server/src/auth/` | Local-only user/session store, Argon2id, AES-256-GCM TOTP MFA, recovery codes, `webauthn-rs` passkeys, RBAC, and step-up checks. |
| **Local Ledger (`redb`)** | `server/src/storage/ledger.rs` | Authoritative ACID embedded database for security state, audit chain, sync outbox, and authentication tables. |
| **MongoDB Mirror** | `server/src/database/` | Optional async worker draining `sync_outbox` into Atlas M0-compatible collections with `$jsonSchema` validation. Never used on the enforcement path. |
| **WebSocket Broadcaster** | `server/src/websocket/mod.rs` | Broadcasts redacted real-time events with 25s heartbeats and 15s session revalidation. |
| **Frontend Console** | `client/src/` | React 18 + TypeScript + Vite app serving the landing page (`/`) and authenticated Security Console. |

## Related Documentation

- [Frontend Architecture](./frontend-architecture.md)
- [Backend Architecture](./backend-architecture.md)
- [Data Flow](./data-flow.md)
- [Security Architecture](./security-architecture.md)
- [Database Architecture](./database-architecture.md)
