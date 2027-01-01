# Claude Code Integration

Agamotto integrates with **Claude Code** using its documented `PreToolUse` hook via `agamotto-hook claude-code` and endpoint `POST /api/v1/hooks/claude-code` (`server/src/integrations/claude_code/mod.rs`).

## Configuration (`.claude/settings.json`)

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Read|Write|Edit|MultiEdit|Bash|WebFetch|WebSearch",
        "hooks": [
          {
            "type": "command",
            "command": "/path/to/agamotto-hook claude-code",
            "timeout": 10
          }
        ]
      }
    ]
  }
}
```

## Input Format (snake_case stdin JSON)

| Field | Required | Notes |
|---|---|---|
| `session_id` | Yes | Mapped to Agamotto session ID |
| `hook_event_name` | Yes | e.g., `PreToolUse` |
| `tool_name` | No | `Read`, `Write`, `Edit`, `MultiEdit`, `NotebookEdit`, `Bash`, `WebFetch`, `WebSearch`, etc. |
| `tool_input` | No | Extracts `file_path`/`path`, `command`, or `url` |
| `cwd` | No | Used to derive `workspace_id` if omitted |
| `agent_id`, `workspace_id`, `approval_id` | No | Optional Agamotto extension fields |

## Decision Output & Enforcement

- Response JSON:
  ```json
  {
    "hookSpecificOutput": {
      "hookEventName": "PreToolUse",
      "permissionDecision": "allow",
      "permissionDecisionReason": "CLEAN + LOW -> ACT: ..."
    }
  }
  ```
- For `REFUSE`: `permissionDecision: "deny"`, **exit code `2`**, plus stderr reason message.
- On timeout / server unreachable / invalid JSON: fails closed with exit code `2` and `permissionDecision: "deny"`.

## Authentication

Set `API_AUTH_TOKEN` in the hook environment to send `Authorization: Bearer <token>` to `POST /api/v1/hooks/claude-code`.

## Coverage Gaps

- Only tool calls routed through Claude Code's `PreToolUse` hook lifecycle are intercepted.
- Commands run directly inside a terminal or child processes spawned inside an allowed shell command are not individually intercepted at the OS syscall level.

## Related Documentation

- [Hook Bridge](./hook-bridge.md)
- [Antigravity Integration](./antigravity.md)
- [Fail-Closed Enforcement](../04-security-engine/fail-closed-enforcement.md)
