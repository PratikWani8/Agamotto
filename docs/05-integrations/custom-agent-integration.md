# Custom Agent Integration

Any custom coding agent or automation runner can integrate directly with Agamotto's unified hook endpoint:

```http
POST http://127.0.0.1:8000/api/v1/hooks/event
Authorization: Bearer <API_AUTH_TOKEN>
Content-Type: application/json
```

## `PreOperationEvent` Payload

```json
{
  "agent_id": "my-agent",
  "agent_type": "CUSTOM",
  "session_id": "ses_demo_01",
  "workspace_id": "my-repo",
  "hook_event_name": "PreToolUse",
  "tool_name": "write_file",
  "operation": "WRITE_FILE",
  "target_resource": "src/app.py",
  "source_resource": null,
  "command": null,
  "destination": null,
  "source_type": null,
  "source_ids": [],
  "approval_id": null,
  "metadata": {}
}
```

## Handling the Response

1. Inspect `data.decision.action` (`ACT`, `ASK`, or `REFUSE`).
2. **`ACT`**: Execute the operation locally.
3. **`ASK`**: Halt execution. Present `data.decision.approval_id` for human review via the console or approval API. Once approved, resubmit the **exact same operation** with `approval_id` set so Agamotto can atomically consume the single-use approval.
4. **`REFUSE`**: Block execution immediately and surface `data.decision.explanation`.

## Registration (Optional)

You can also register integration metadata via `POST /api/v1/integrations/register` so it appears in the console's Integrations view.

## Related Documentation

- [Security Decisions API](../06-api-reference/security-decisions-api.md)
- [Approvals API](../06-api-reference/approvals-api.md)
- [Hook Bridge](./hook-bridge.md)
