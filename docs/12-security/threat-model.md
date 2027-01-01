# Threat Model

Agamotto's threat model evaluates concrete threats against the actual implementation.

| Threat | Potential Impact | Existing Mitigation | Remaining Limitation / Gap |
|---|---|---|---|
| **Indirect prompt injection** (GitHub issues, PRs, web pages) | Agent attempts credential theft or exfiltration | `SourceClassifier` marks external inputs `TAINTED`; `TAINTED + HIGH` → `REFUSE` | Depends on agent/hook accurately tagging external source ingestion |
| **Cross-agent taint laundering** | Agent A writes tainted plan; Agent B treats local file as safe | Monotonic sticky taint & lineage propagation across sessions, edits, renames, and deletes | Does not track copy/paste outside hooked workspace files |
| **Unauthorized / high-impact tool execution** | Secret reads, `curl` exfiltration, destructive `rm -rf`, hook tampering | Centralized `BlastRadiusClassifier` fails closed to `HIGH` on unknown ops/commands | Hook-based only; no kernel/OS syscall interception of child processes |
| **Path traversal & symlink escape** | Agent reads/writes outside workspace (e.g., `../../.env`) | `WorkspacePathGuard` rejects `..`, double URL-encoding, null bytes, UNC paths, escaping symlinks | Only validates paths passed to Agamotto APIs/hooks |
| **Approval abuse & replay** | Reusing an old approval for a different command/target | SHA-256 operation fingerprint, atomic `redb` transitions, `consumed` single-use flag, TTL → `REFUSE` | Dedicated `APPROVAL_AUTH_TOKEN` currently grants broad `Machine { can_approve: true }` access |
| **Authentication attacks** (brute force, enumeration, weak passwords) | Console takeover | Argon2id, 12+ char policy, dummy verify, generic `401`, rate limit, temporary lockout, TOTP MFA, passkeys | No progressive sleep delay; no SMTP reset email delivery yet |
| **Session hijacking & CSRF** | Unauthorized console actions | Opaque 256-bit `HttpOnly`/`SameSite`/`Secure` cookies, SHA-256 storage, in-memory `X-CSRF-Token`, 15s WS revalidation | Requires HTTPS in production; XSS on same origin could read in-memory CSRF token |
| **RBAC privilege escalation** | Auditor approving operations or becoming admin | Deny-by-default server RBAC, self-role change blocked, step-up required | Self-registration is currently open unconditionally (assigns `ReadOnlyAuditor` after first user) |
| **Audit ledger tampering** | Hiding malicious decisions | Append-only SHA-256 hash chain, read-only API, `verify` endpoint | Tamper-**evident**, not tamper-proof against OS-level edits to `agamotto_ledger.redb` |
| **MongoDB outage / secret leakage** | Loss of enforcement or leaked `.env` in cloud | `redb` stays authoritative offline; recursive secret redaction; `auth_*` tables never enter `sync_outbox` | Direct cloud backup policies remain operator responsibility |
| **Local `redb` failure / hook timeout** | Fail-open execution bypass | `redb` failure returns HTTP `503` & fails closed; `agamotto-hook` emits `deny` on error/timeout | Antigravity user/workspace `hooks.json` runtime fails open if hook exits non-zero or times out |

## Related Documentation

- [Security Best Practices](./security-best-practices.md)
- [Known Limitations](./known-limitations.md)
- [Fail-Closed Enforcement](../04-security-engine/fail-closed-enforcement.md)
