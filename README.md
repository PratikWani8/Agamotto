# Agamotto

**Agamotto** — Universal Security Verification Layer for AI Coding Agents.

Monitors agent operations across Claude Code and Antigravity, tracks untrusted information provenance across files and sessions, evaluates deterministic policy risk (`ACT` / `ASK` / `REFUSE`), routes high-impact actions for human approval, and records a tamper-evident SHA-256 hash-chained audit ledger.

## Repository Structure

- `client/` — React 18 + TypeScript + Vite Security Console Dashboard. See [`client/README.md`](./client/README.md) for setup, API contract, and build instructions.
- Backend server lives on the `origin/server` branch (Rust / Axum / `redb` + optional MongoDB sync).

## Quick Start (Frontend Dashboard)

```bash
cd client
cp .env.example .env
npm install
npm run dev
```

Runs at `http://localhost:5173` and connects to the backend at `http://localhost:8000/api/v1` and `ws://localhost:8000/ws`.
