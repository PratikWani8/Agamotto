# Fail-Closed Enforcement

Every layer of Agamotto is designed to deny or halt safely when state or intent cannot be verified.

| Failure Scenario | Observed Behavior |
|---|---|
| Missing or disabled policy rule | `PolicyEngine::evaluate` returns `PolicyUnavailable`; decision is not allowed. |
| Unknown operation type | `BlastRadiusClassifier` classifies as `HIGH` blast radius. |
| Empty or unclassified shell command | `BlastRadiusClassifier` classifies as `HIGH` blast radius. |
| External URL spoofed as `LOCAL_REPOSITORY` | `SourceClassifier` downgrades to `UNKNOWN_EXTERNAL` (`TAINTED`). |
| Unverified `LOCAL_REPOSITORY` claim | Defaults conservatively to `TAINTED`. |
| Path traversal / UNC / escaping symlink | `WorkspacePathGuard` rejects with `PATH_VIOLATION`. |
| `redb` local ledger unavailable/corrupted | Protected operations fail closed; `GET /health` returns HTTP `503`. |
| Approval expired or unanswered | Transitions to `EXPIRED` → defaults to `REFUSE`. |
| Missing `AUTH_ENCRYPTION_KEY` in production | Server refuses to start (`AuthConfig::validate`). |
| Unauthenticated API or `/ws` request (`AUTH_ENABLED=true`) | Rejected with `401 Unauthorized`. |
| Missing/invalid `X-CSRF-Token` on cookie mutation | Rejected with `403 Forbidden`. |
| `agamotto-hook` timeout / unreachable / invalid JSON | Emits `deny` payload (`claude-code`: exit `2` + `deny`; `antigravity`: exit `0` + `decision: "deny"`). |

> [!WARNING]
> **Host runtime caveat (Antigravity):** User/workspace `hooks.json` hooks fail **open** in the Antigravity host runtime if the hook exits non-zero, times out, or emits invalid JSON. `agamotto-hook antigravity` therefore always emits valid camelCase JSON with `decision: "deny"` and exit code `0`.

## Related Documentation

- [Policy Engine](./policy-engine.md)
- [Hook Bridge](../05-integrations/hook-bridge.md)
- [Antigravity Integration](../05-integrations/antigravity.md)
