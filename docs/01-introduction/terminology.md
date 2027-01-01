# Terminology

Consistent definitions used across Agamotto's codebase and documentation.

| Term | Definition |
|---|---|
| **Agent** | An AI coding tool (e.g., Claude Code, Antigravity) registered in Agamotto and submitting pre-operation events. |
| **Session** | A bounded execution context belonging to an agent in a workspace. Tracks accumulated `taint_state`, `source_ids`, and `parent_file_ids`. |
| **Source** | An origin of information entering a session (local repo file, GitHub issue, PR comment, external web/API response, or unknown external input). |
| **Taint State** | Either `CLEAN` (verified local content) or `TAINTED` (untrusted external input or derived from tainted ancestors). Taint is monotonic (`CLEAN` + `TAINTED` = `TAINTED`). |
| **Taint Propagation** | Copying `taint_state`, `source_ids`, and `parent_file_ids` from sources → sessions → files → downstream sessions/agents. |
| **Taint Laundering** | An attempt (intentional or accidental) to make tainted content appear `CLEAN` by rewriting, renaming, or passing it to another agent. |
| **Blast Radius** | Deterministic impact classification of an operation: `LOW` (normal local project work) or `HIGH` (sensitive files, outbound network, installs, destructive/unclassified commands, security config). |
| **Risk Level** | Derived outcome severity from the policy matrix: `LOW`, `MEDIUM`, `HIGH`, or `CRITICAL`. |
| **Decision Action** | Strictly one of three public outcomes: `ACT` (allow), `ASK` (hold for human approval), or `REFUSE` (block before execution). |
| **Operation Fingerprint** | SHA-256 digest binding an approval request to the exact `(agent_id, session_id, workspace_id, operation, target_resource, source_resource)`. |
| **Lineage Graph** | Directed graph (`nodes` and `edges`) tracing provenance between sources, agents, sessions, and files. |
| **Local Ledger** | Embedded `redb` database (`.agamotto/agamotto_ledger.redb`) serving as the authoritative store for security state, audit events, and authentication records. |
| **Sync Outbox** | `sync_outbox` table in `redb` queueing redacted metadata records for asynchronous mirroring to MongoDB Atlas. |
| **Tamper-Evident** | Property of the SHA-256 hash chain allowing post-hoc detection of modified, inserted, or deleted audit events (not hardware-enforced tamper-proof storage). |
| **Fail Closed** | Denying or erroring out safely when policy rules, local storage, authentication keys, or hook connections are unavailable or unrecognized. |
| **Step-Up Authentication** | Fresh password (and MFA if enabled) verification within `STEP_UP_TTL_SECONDS` required for critical actions like resolving approvals or managing users. |
| **RBAC** | Role-Based Access Control enforced server-side with `Administrator`, `SecurityOperator`, and `ReadOnlyAuditor` roles. |
| **CSRF Token** | Per-session token returned on login / `/auth/me`, held strictly in browser memory, and required in `X-CSRF-Token` for cookie-authenticated state-changing requests. |
