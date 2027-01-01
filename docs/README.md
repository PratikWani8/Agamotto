# Agamotto Documentation

Welcome to the technical documentation for **Agamotto** — a local-first, deterministic security verification layer for AI coding agents (`RISK = TAINT × BLAST RADIUS` → `ACT` / `ASK` / `REFUSE`).

All pages in this directory are verified against the actual `server/` (Rust/Axum/`redb`) and `client/` (React 18/TypeScript/Vite) implementation.

## Quick Start Path

1. [Project Overview](./01-introduction/project-overview.md)
2. [Prerequisites](./03-setup/prerequisites.md) → [Installation](./03-setup/installation.md) → [Local Development](./03-setup/local-development.md)
3. [Environment Configuration](./03-setup/environment-configuration.md)
4. [Claude Code Integration](./05-integrations/claude-code.md) / [Antigravity Integration](./05-integrations/antigravity.md)

## Complete Navigation

### 01 — Introduction
- [Project Overview](./01-introduction/project-overview.md)
- [Key Features](./01-introduction/key-features.md)
- [Terminology](./01-introduction/terminology.md)

### 02 — Architecture
- [System Architecture](./02-architecture/system-architecture.md)
- [Frontend Architecture](./02-architecture/frontend-architecture.md)
- [Backend Architecture](./02-architecture/backend-architecture.md)
- [Data Flow](./02-architecture/data-flow.md)
- [Security Architecture](./02-architecture/security-architecture.md)
- [Database Architecture](./02-architecture/database-architecture.md)

### 03 — Setup & Configuration
- [Prerequisites](./03-setup/prerequisites.md)
- [Installation](./03-setup/installation.md)
- [Local Development](./03-setup/local-development.md)
- [Environment Configuration](./03-setup/environment-configuration.md)
- [Production Setup](./03-setup/production-setup.md)

### 04 — Security Engine
- [Policy Engine](./04-security-engine/policy-engine.md)
- [Risk Evaluation](./04-security-engine/risk-evaluation.md)
- [Taint Tracking](./04-security-engine/taint-tracking.md)
- [File Lineage](./04-security-engine/file-lineage.md)
- [Approval Workflow](./04-security-engine/approval-workflow.md)
- [Audit Integrity](./04-security-engine/audit-integrity.md)
- [Fail-Closed Enforcement](./04-security-engine/fail-closed-enforcement.md)

### 05 — Agent Integrations
- [Claude Code](./05-integrations/claude-code.md)
- [Antigravity](./05-integrations/antigravity.md)
- [Hook Bridge CLI (`agamotto-hook`)](./05-integrations/hook-bridge.md)
- [Custom Agent Integration](./05-integrations/custom-agent-integration.md)

### 06 — API Reference
- [API Overview & Envelopes](./06-api-reference/README.md)
- [Authentication API](./06-api-reference/authentication-api.md)
- [Agents & Integrations API](./06-api-reference/agents-api.md)
- [Sessions & Sources API](./06-api-reference/sessions-api.md)
- [Security Decisions & Hooks API](./06-api-reference/security-decisions-api.md)
- [Approvals API](./06-api-reference/approvals-api.md)
- [Files & Lineage API](./06-api-reference/files-and-lineage-api.md)
- [Audit API](./06-api-reference/audit-api.md)
- [Policies API](./06-api-reference/policies-api.md)
- [Dashboard & Health API](./06-api-reference/dashboard-api.md)
- [WebSocket API](./06-api-reference/websocket-api.md)

### 07 — Authentication & Authorization
- [Authentication Overview](./07-authentication/authentication-overview.md)
- [MFA & Recovery Codes](./07-authentication/mfa-and-recovery.md)
- [Passkeys (WebAuthn)](./07-authentication/passkeys.md)
- [Sessions & CSRF](./07-authentication/sessions-and-csrf.md)
- [Roles & Permissions (RBAC)](./07-authentication/roles-and-permissions.md)

### 08 — Frontend
- [Dashboard Modules](./08-frontend/dashboard.md)
- [Components](./08-frontend/components.md)
- [Frontend Services](./08-frontend/frontend-services.md)
- [Configuration](./08-frontend/configuration.md)

### 09 — Database
- [Local Storage (`redb`)](./09-database/local-storage.md)
- [MongoDB Atlas (Optional Mirror)](./09-database/mongodb-atlas.md)
- [Synchronization](./09-database/synchronization.md)
- [Recovery & Backup](./09-database/recovery-and-backup.md)

### 10 — Development
- [Development Workflow](./10-development/development-workflow.md)
- [Testing](./10-development/testing.md)
- [Code Structure](./10-development/code-structure.md)
- [Contributing](./10-development/contributing.md)

### 11 — Operations
- [Deployment](./11-operations/deployment.md)
- [Monitoring](./11-operations/monitoring.md)
- [Troubleshooting](./11-operations/troubleshooting.md)
- [Maintenance](./11-operations/maintenance.md)

### 12 — Security
- [Threat Model](./12-security/threat-model.md)
- [Security Best Practices](./12-security/security-best-practices.md)
- [Known Limitations](./12-security/known-limitations.md)
- [Vulnerability Reporting](./12-security/vulnerability-reporting.md)
