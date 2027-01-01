# Project Overview

**Agamotto** is a local-first, deterministic security verification layer for AI coding agents. It sits between an agent's tool-call intent and execution to evaluate risk using:

```text
RISK = TAINT × BLAST RADIUS
```

Every intercepted operation resolves to one of three public outcomes: **`ACT`**, **`ASK`**, or **`REFUSE`**.

## Why Agamotto Exists

AI coding agents read local files, inspect repositories, fetch external web content, edit code, and execute shell commands. That introduces risks that traditional permission prompts miss:

- **Indirect prompt injection**: Malicious instructions embedded in GitHub issues, PR comments, external web pages, or API responses.
- **Cross-agent taint propagation**: Agent A reads untrusted content and writes `fix_plan.md`; Agent B later reads `fix_plan.md` and inherits the risk even though the file is local.
- **High-impact actions**: Reading `.env` or SSH keys, running outbound network commands, installing dependencies, deleting critical files, or modifying agent hook configuration.

## Core Design Principles

1. **Deterministic Policy Evaluation**: No LLM participates in security decisions. Identical `(taint_state, blast_radius, policy_version)` inputs always produce identical outcomes.
2. **Local-First Authoritative State**: Enforcement, taint lineage, approvals, audit logs, and console authentication live in embedded `redb` (`agamotto_ledger.redb`). Cloud MongoDB Atlas is an optional metadata mirror.
3. **Fail-Closed Defaults**: Missing policy rules, unavailable `redb` storage, unknown operations, unclassified shell commands, and hook timeouts fail closed.
4. **Tamper-Evident History**: Security and authentication events append to a SHA-256 hash chain (`GET /api/v1/audit-events/verify`).
5. **Separated Auth Planes**: Interactive console auth (cookies, CSRF, MFA, passkeys, RBAC) is separated from machine-to-machine hook tokens (`API_AUTH_TOKEN`, `APPROVAL_AUTH_TOKEN`).

## Supported Coding Agents

| Agent | Status | Mechanism |
|---|---|---|
| **Claude Code** | Implemented | `PreToolUse` hook via `agamotto-hook claude-code` |
| **Antigravity** | Implemented | `PreToolUse` hook via `agamotto-hook antigravity` |
| **Custom Agents** | Implemented | `POST /api/v1/hooks/event` or `POST /api/v1/decisions/evaluate` |
| **OpenAI Codex** | Planned | Documented on landing page as upcoming; no adapter in `server/src/integrations/` yet |

> [!NOTE]
> Hook-based interception only sees tool calls routed through the agent's hook lifecycle. It does **not** provide OS/kernel-level syscall interception of arbitrary child processes.

## Related Documentation

- [Key Features](./key-features.md)
- [Terminology](./terminology.md)
- [System Architecture](../02-architecture/system-architecture.md)
- [Known Limitations](../12-security/known-limitations.md)
