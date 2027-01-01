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
[![Policy](https://img.shields.io/badge/Decisions-ACT%20%7C%20ASK%20%7C%20REFUSE-8B78FF?style=for-the-badge)](#key-capabilities)

</div>

Monitors agent operations across Claude Code and Antigravity, tracks untrusted information provenance across files and sessions, evaluates deterministic policy risk (`ACT` / `ASK` / `REFUSE`), routes high-impact actions for human approval, records a tamper-evident SHA-256 hash-chained audit ledger, and protects the console with local-first authentication and RBAC.

## Repository Structure

- `server/` — Rust / Axum security engine, `redb` authoritative local ledger, optional MongoDB Atlas metadata mirror, WebSocket streaming, `agamotto-hook` bridge CLI, and authentication/RBAC subsystem. See [`server/README.md`](./server/README.md).
- `client/` — React 18 + TypeScript + Vite Security Console & Landing Page. See [`client/README.md`](./client/README.md).

## Key Capabilities

- **Deterministic Policy Engine**: Evaluates `RISK = TAINT × BLAST RADIUS` to return `ACT`, `ASK`, or `REFUSE` with fail-closed defaults.
- **Cross-Agent File Lineage**: Tracks provenance and taint propagation across files, sessions, and multiple coding agents.
- **Local-First Authoritative State**: Security state, audit chain, and auth records live locally in `redb`; MongoDB Atlas receives only optional, secret-redacted metadata.
- **Enterprise-Grade Console Auth**: Argon2id password hashing, TOTP MFA + single-use recovery codes, WebAuthn passkeys, opaque `HttpOnly` cookie sessions with CSRF protection, RBAC (`Administrator`, `SecurityOperator`, `ReadOnlyAuditor`), and step-up verification for critical actions.
- **Separate Hook Auth**: Claude Code and Antigravity hooks authenticate independently with `API_AUTH_TOKEN` / `APPROVAL_AUTH_TOKEN`.

## Quick Start

### 1. Backend Server (`server/`)

```bash
cd server
cp .env.example .env
# Optional: set AUTH_ENCRYPTION_KEY (required when APP_ENV=production)
cargo run --bin agamotto-server
```

Runs at `http://127.0.0.1:8000` (API base `/api/v1`, WebSocket `/ws`, OpenAPI `/api/v1/openapi.json`).

### 2. Frontend Dashboard (`client/`)

```bash
cd client
cp .env.example .env
npm install
npm run dev
```

Runs at `http://localhost:5173` and connects to `http://localhost:8000/api/v1` and `ws://localhost:8000/ws`.

Open self-registration is enabled by default for local setup (`/auth/register`): the first account becomes `Administrator`, and subsequent self-registered accounts receive `ReadOnlyAuditor`.

## Documentation

Full technical documentation lives in [`docs/README.md`](./docs/README.md), covering introduction, architecture, setup, security engine, integrations, API reference, authentication, frontend, database, development, operations, and threat modeling.

- [System Architecture](./docs/02-architecture/system-architecture.md)
- [Setup & Environment](./docs/03-setup/local-development.md)
- [Security Engine](./docs/04-security-engine/policy-engine.md)
- [Agent Integrations](./docs/05-integrations/claude-code.md)
- [API Reference](./docs/06-api-reference/README.md)
- [Threat Model & Limitations](./docs/12-security/threat-model.md)
