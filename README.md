<div align="center">

<img src="./assets/agamotto.png" alt="Agamotto Logo" width="160" />

# Agamotto

**Universal Security Verification Layer for AI Coding Agents**

[![Rust](https://img.shields.io/badge/Rust-Stable-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Axum](https://img.shields.io/badge/Axum-Web%20Framework-5C2D91?style=for-the-badge)](https://github.com/tokio-rs/axum)
[![React](https://img.shields.io/badge/React-18-61DAFB?style=for-the-badge&logo=react&logoColor=black)](https://react.dev/)
[![TypeScript](https://img.shields.io/badge/TypeScript-5-3178C6?style=for-the-badge&logo=typescript&logoColor=white)](https://www.typescriptlang.org/)
[![Vite](https://img.shields.io/badge/Vite-6-646CFF?style=for-the-badge&logo=vite&logoColor=white)](https://vitejs.dev/)
[![Tailwind CSS](https://img.shields.io/badge/Tailwind%20CSS-3-06B6D4?style=for-the-badge&logo=tailwindcss&logoColor=white)](https://tailwindcss.com/)
[![redb](https://img.shields.io/badge/redb-Local%20Ledger-B7410E?style=for-the-badge)](https://github.com/cberner/redb)
[![MongoDB](https://img.shields.io/badge/MongoDB-Atlas%20Mirror-47A248?style=for-the-badge&logo=mongodb&logoColor=white)](https://www.mongodb.com/)
[![Policy](https://img.shields.io/badge/Decisions-ACT%20%7C%20ASK%20%7C%20REFUSE-8B78FF?style=for-the-badge)](#deterministic-policy-matrix)

</div>

---

**Agamotto** sits between AI coding agents and tool execution. It tracks untrusted information provenance across files and multiple agents, classifies operation blast radius deterministically, returns **`ACT`**, **`ASK`**, or **`REFUSE`**, enforces human approvals for high-impact actions, records a tamper-evident SHA-256 hash-chained audit ledger, and protects its console with local-first authentication and RBAC.

```text
RISK = TAINT × BLAST RADIUS
```

> [!NOTE]
> Hook-based integrations intercept tool calls routed through each agent's documented `PreToolUse` lifecycle. Agamotto does **not** perform OS/kernel-level syscall interception of arbitrary child processes.

---

## Why Agamotto?

AI coding agents can read untrusted external content (GitHub issues, PR comments, web pages), write local files, edit code, and execute shell commands. That creates three core risks:

1. **Indirect Prompt Injection**: Malicious instructions hidden inside issues, PRs, or external documentation.
2. **Cross-Agent Taint Propagation**: Agent A reads untrusted content and writes `fix_plan.md`; Agent B later reads `fix_plan.md` and inherits the risk even though the filename looks local.
3. **High-Impact Tool Execution**: Reading `.env` or SSH keys, running outbound network commands (`curl`, `wget`, `iwr`), installing dependencies, deleting critical files, or modifying hook configs.

---

## Deterministic Policy Matrix

No LLM participates in security decisions. Identical `(taint_state, blast_radius, policy_version)` inputs always produce identical outcomes.

| Policy ID | Taint State | Blast Radius | Outcome | Risk Level | Behavior |
|---|---|---|---|---|---|
| `pol_clean_low` | `CLEAN` | `LOW` | **`ACT`** | `LOW` | Allowed immediately |
| `pol_clean_high` | `CLEAN` | `HIGH` | **`ASK`** | `HIGH` | Creates single-use, SHA-256 fingerprinted approval request (timeout → `REFUSE`) |
| `pol_tainted_low` | `TAINTED` | `LOW` | **`ACT`** | `MEDIUM` | Allowed locally; propagates taint monotonically |
| `pol_tainted_high` | `TAINTED` | `HIGH` | **`REFUSE`** | `CRITICAL` | Hard-blocked before execution |

Unknown operations, empty/unclassified shell commands, sensitive files (`.env`, `.ssh/`, `.aws/`, private keys), and security configs (`.claude/settings*`, `.agents/hooks.json`, `.github/workflows/`) fail closed to **`HIGH`**.

---

## Architecture

```mermaid
flowchart LR
    CC["Claude Code"] -->|PreToolUse| HB["agamotto-hook CLI"]
    AG["Antigravity"] -->|PreToolUse| HB
    HB -->|"POST /api/v1/hooks/*"| SRV["Agamotto Server (Rust / Axum :8000)"]
    UI["React 18 Console (:5173)"] -->|"Cookie + X-CSRF-Token"| SRV
    UI <-->|"WS /ws"| SRV
    SRV --> REDB[("redb Local Ledger (Authoritative)")]
    REDB -->|"sync_outbox (redacted metadata)"| MONGO[("MongoDB Atlas (Optional Mirror)")]
```

- **Local-First Authority (`redb`)**: Active taint state, file lineage, approvals, policies, audit chain, and all authentication records live locally in `.agamotto/agamotto_ledger.redb`. Enforcement works completely offline and **fails closed** if `redb` becomes unavailable.
- **Optional MongoDB Atlas Mirror**: A background worker drains `sync_outbox` with recursive secret redaction to 10 Atlas M0-compatible collections. Source code, `.env` contents, and authentication tables (`auth_*`) are **never** uploaded.
- **Separated Auth Planes**: Interactive console auth (opaque `HttpOnly` cookies, CSRF, Argon2id, TOTP MFA, recovery codes, WebAuthn passkeys, RBAC, step-up checks) is kept strictly separate from machine-to-machine hook tokens (`API_AUTH_TOKEN`, `APPROVAL_AUTH_TOKEN`).

---

## Repository Structure

```text
Agamotto/
├── assets/               # Branding logo (agamotto.png)
├── docs/                 # 62-page technical documentation suite
├── server/               # Rust / Axum security engine, redb ledger, hook bridge CLI
│   ├── src/              # api, auth, security, approvals, integrations, storage, database, websocket
│   ├── tests/            # Policy, lineage, approval, auth, security, and cross-agent tests
│   └── .env.example
└── client/               # React 18 + TypeScript + Vite console & landing page
    ├── src/              # auth, pages, landing, features/lineage, components, services, hooks
    └── .env.example
```

---

## Key Capabilities

### Security Engine (`server/src/security/`)
- Deterministic 2×2 policy engine (`ACT` / `ASK` / `REFUSE`)
- Centralized regex & path blast-radius classifier
- Anti-spoofing source classifier (external URLs cannot claim `LOCAL_REPOSITORY`)
- Sticky, monotonic taint propagation with deterministic `file_id` generation
- Full file lifecycle tracking: modify (revision bump), rename (`RENAMED` → inherits taint), delete (tombstoned as `DELETED`)
- Workspace path guard rejecting `..`, double URL-encoded traversal (`%2e%2e%2f`), null bytes, UNC paths, and escaping symlinks
- Recursive secret redaction prior to audit logging, WebSocket broadcasts, and MongoDB sync
- Fingerprinted, atomic, single-use human approval engine (`ApprovalService`)
- Append-only SHA-256 hash-chained audit logger (`GET /api/v1/audit-events/verify`)

### Authentication & Authorization (`server/src/auth/`)
- **Argon2id** password hashing (`m=19456, t=2, p=1`) + 12–128 char policy
- **TOTP MFA** (RFC 6238, QR + manual base32) encrypted at rest with **AES-256-GCM** (`AUTH_ENCRYPTION_KEY`)
- **10 single-use recovery codes** stored as user-salted SHA-256 hashes
- **WebAuthn Passkeys** via pure-Rust `webauthn-rs` v0.6 (zero OpenSSL required)
- **Opaque `HttpOnly` cookie sessions** with idle/absolute timeouts and in-memory `X-CSRF-Token`
- **RBAC** (`Administrator`, `SecurityOperator`, `ReadOnlyAuditor`) + **step-up verification** for approvals, `logout-all`, and user management
- **WebSocket session revalidation** every 15s (emits `auth.session.expired` and closes revoked sockets)

### Frontend Console (`client/`)
- Public landing page at `/` with `AeroShards` visual (WebGPU + Canvas 2D fallback)
- Auth pages (`/auth/login`, `/auth/register`, `/auth/mfa`, `/auth/forgot-password`, `/auth/reset-password`) with back navigation and auto sign-in after registration
- `/security-settings` for MFA, recovery codes, passkeys, password change, and active session management
- 12 console views: Dashboard, Live Monitoring, AI Agents, Sessions, File Lineage (`@xyflow/react` DAG), Security Decisions, Approval Queue, Threat Sources, Policy Engine, Audit Logs, Integrations, and Settings

---

## Quick Start

### Prerequisites
- **Rust stable** (Edition 2021) — on Windows, use a Visual Studio Developer shell (`vcvars64.bat`) if Git's `link.exe` shadows MSVC's `link.exe`
- **Node.js 18+** and `npm`
- *(Optional)* MongoDB Atlas URI for cloud metadata mirroring

### 1. Start the Backend Server (`server/`)

```bash
cd server
cp .env.example .env
# Optional for local dev; REQUIRED when APP_ENV=production:
# AUTH_ENCRYPTION_KEY=<base64-encoded-32-byte-key>
cargo run --bin agamotto-server
```

Default endpoints:
- Health: `http://127.0.0.1:8000/health`
- API base: `http://127.0.0.1:8000/api/v1`
- OpenAPI JSON: `http://127.0.0.1:8000/api/v1/openapi.json`
- WebSocket: `ws://127.0.0.1:8000/ws`

### 2. Build the Hook Bridge CLI (Optional)

```bash
cd server
cargo build --release --bin agamotto-hook
```

### 3. Start the Frontend Dashboard (`client/`)

```bash
cd client
cp .env.example .env
npm install
npm run dev
```

Open `http://localhost:5173`. Register at `/auth/register` — the first account receives `Administrator`, and subsequent self-registered accounts receive `ReadOnlyAuditor`.

---

## Agent Hook Integrations

### Claude Code (`.claude/settings.json`)

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Read|Write|Edit|MultiEdit|Bash|WebFetch|WebSearch",
        "hooks": [
          {
            "type": "command",
            "command": "/path/to/agamotto-hook claude-code",
            "timeout": 10
          }
        ]
      }
    ]
  }
}
```

For `REFUSE` (or timeout/error), returns `permissionDecision: "deny"` with exit code **`2`**.

### Antigravity (`.agents/hooks.json`)

```json
{
  "agamotto-guard": {
    "PreToolUse": [
      {
        "matcher": "read_file|write_file|edit_file|run_command|search_web",
        "hooks": [
          {
            "type": "command",
            "command": "/path/to/agamotto-hook antigravity",
            "timeout": 10
          }
        ]
      }
    ]
  }
}
```

> [!WARNING]
> In Antigravity, user/workspace `hooks.json` failures (non-zero exit, timeout, invalid JSON) **fail open** in the host runtime. `agamotto-hook antigravity` therefore always returns exit code **`0`** with explicit JSON `{"decision":"deny","reason":"..."}`.

---

## Verification & Testing

```bash
# Backend
cd server
cargo fmt --check
cargo check --all-targets
cargo test              # On Windows, add -j 1 if link.exe hits transient LNK1104

# Frontend
cd client
npm run typecheck
npm test
npm run build
```

---

## API Surface Summary

| Area | Key Endpoints |
|---|---|
| **Health & OpenAPI** | `GET /health`, `GET /api/v1/openapi.json` |
| **Auth** | `POST /api/v1/auth/{register,login,logout,logout-all,step-up}`, `GET /api/v1/auth/me`, `/mfa/*`, `/passkeys/*`, `/sessions*`, `/password/*`, `/users*` |
| **Dashboard** | `GET /api/v1/dashboard/overview` |
| **Agents & Integrations** | `GET/POST /api/v1/agents*`, `GET/POST /api/v1/integrations*` |
| **Sessions & Sources** | `GET/POST /api/v1/sessions*`, `GET/POST /api/v1/sources*` |
| **Files & Lineage** | `GET /api/v1/files*`, `POST /api/v1/files/events/{rename,delete}`, `GET /api/v1/lineage*` |
| **Decisions & Hooks** | `GET /api/v1/decisions*`, `POST /api/v1/decisions/evaluate`, `POST /api/v1/hooks/{claude-code,antigravity,event}` |
| **Approvals** | `GET /api/v1/approvals*`, `POST /api/v1/approvals/{id}/{approve,reject}` |
| **Audit & Policies** | `GET /api/v1/audit-events*`, `GET /api/v1/audit-events/verify`, `GET /api/v1/policies*` |
| **Realtime** | `WS /ws` (authenticated, 25s heartbeat, 15s session revalidation) |

---

## Documentation

Full technical documentation lives in [`docs/README.md`](./docs/README.md) (62 pages, 8 Mermaid diagrams):

- [Project Overview](./docs/01-introduction/project-overview.md) & [Terminology](./docs/01-introduction/terminology.md)
- [System Architecture](./docs/02-architecture/system-architecture.md) & [Data Flow](./docs/02-architecture/data-flow.md)
- [Environment Configuration](./docs/03-setup/environment-configuration.md) & [Production Setup](./docs/03-setup/production-setup.md)
- [Policy Engine](./docs/04-security-engine/policy-engine.md) & [Taint Tracking](./docs/04-security-engine/taint-tracking.md)
- [Claude Code](./docs/05-integrations/claude-code.md), [Antigravity](./docs/05-integrations/antigravity.md) & [Hook Bridge](./docs/05-integrations/hook-bridge.md)
- [API Reference](./docs/06-api-reference/README.md) & [WebSocket API](./docs/06-api-reference/websocket-api.md)
- [Authentication & RBAC](./docs/07-authentication/authentication-overview.md)
- [Database & Synchronization](./docs/09-database/local-storage.md)
- [Threat Model](./docs/12-security/threat-model.md) & [Known Limitations](./docs/12-security/known-limitations.md)

Component READMEs: [`server/README.md`](./server/README.md) · [`client/README.md`](./client/README.md)

---

## License

Licensed under the **Apache License 2.0** (see `server/Cargo.toml`).
