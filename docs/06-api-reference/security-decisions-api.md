# Security Decisions API

| Method | Path | Permission | Purpose |
|---|---|---|---|
| `GET` | `/api/v1/decisions` | `DecisionsRead` | Paginated decision history |
| `GET` | `/api/v1/decisions/{id}` | `DecisionsRead` | Single decision record |
| `POST` | `/api/v1/decisions/evaluate` | `DecisionsEvaluate` | Invoke the deterministic policy engine |
| `POST` | `/api/v1/hooks/claude-code` | `DecisionsEvaluate` | Claude Code `PreToolUse` adapter |
| `POST` | `/api/v1/hooks/antigravity` | `DecisionsEvaluate` | Antigravity `PreToolUse` adapter |
| `POST` | `/api/v1/hooks/event` | `DecisionsEvaluate` | Unified `PreOperationEvent` hook endpoint |

## Example: Evaluate Decision

```bash
curl -X POST http://127.0.0.1:8000/api/v1/decisions/evaluate \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer <API_AUTH_TOKEN>" \
  -d '{"agent_id":"agt_claude","session_id":"ses_1","workspace_id":"my-repo","operation":"READ_FILE","target_resource":".env"}'
```

Returns a `DecisionRecord` containing `decision_id`, `action` (`ACT` | `ASK` | `REFUSE`), `risk_level`, `taint_state`, `blast_radius`, `policy_id`, `policy_version`, `explanation`, `source_lineage`, optional `approval_id`, and `timestamp`.

## Related Documentation

- [Policy Engine](../04-security-engine/policy-engine.md)
- [Risk Evaluation](../04-security-engine/risk-evaluation.md)
- [Custom Agent Integration](../05-integrations/custom-agent-integration.md)
