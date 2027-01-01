# Policy Engine

Agamotto's policy engine (`server/src/security/policy_engine.rs`) evaluates every intercepted operation deterministically with **zero LLM involvement**.

```text
RISK = TAINT × BLAST RADIUS
```

## Policy Matrix

| Policy ID | Taint State | Blast Radius | Action | Risk Level | Propagate Taint | Human Approval |
|---|---|---|---|---|---|---|
| `pol_clean_low` | `CLEAN` | `LOW` | `ACT` | `LOW` | `false` | `false` |
| `pol_clean_high` | `CLEAN` | `HIGH` | `ASK` | `HIGH` | `false` | `true` |
| `pol_tainted_low` | `TAINTED` | `LOW` | `ACT` | `MEDIUM` | `true` | `false` |
| `pol_tainted_high` | `TAINTED` | `HIGH` | `REFUSE` | `CRITICAL` | `true` | `false` |

## Public Outcomes

Only three public decision actions exist:
- **`ACT`**: Operation may proceed. When `taint_state == TAINTED`, Agamotto records and propagates taint monotonically.
- **`ASK`**: Operation is held pending explicit human approval bound to the operation fingerprint. Timeout or rejection defaults to `REFUSE`.
- **`REFUSE`**: Operation is blocked before execution.

## Determinism & Fail-Closed Guarantee

- Identical `(taint_state, blast_radius, policy_version)` inputs always yield identical decisions.
- If no enabled policy rule matches the `(taint_state, blast_radius)` pair, `PolicyEngine::evaluate` returns `AgamottoError::PolicyUnavailable` and refuses execution.

## Related Documentation

- [Risk Evaluation](./risk-evaluation.md)
- [Taint Tracking](./taint-tracking.md)
- [Fail-Closed Enforcement](./fail-closed-enforcement.md)
- [Policies API](../06-api-reference/policies-api.md)
