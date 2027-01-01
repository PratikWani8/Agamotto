# Policies API

| Method | Path | Permission | Purpose |
|---|---|---|---|
| `GET` | `/api/v1/policies` | `PoliciesRead` | List active deterministic policy rules |
| `GET` | `/api/v1/policies/{id}` | `PoliciesRead` | Retrieve a single policy rule (`pol_clean_low`, `pol_clean_high`, `pol_tainted_low`, `pol_tainted_high`) |

> [!NOTE]
> Policy rules are currently read-only via REST. Write/update endpoints are not implemented yet.

## Related Documentation

- [Policy Engine](../04-security-engine/policy-engine.md)
- [Risk Evaluation](../04-security-engine/risk-evaluation.md)
