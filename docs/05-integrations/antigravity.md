# Antigravity Integration

Agamotto integrates with **Antigravity** using its documented `PreToolUse` hook via `agamotto-hook antigravity` and endpoint `POST /api/v1/hooks/antigravity` (`server/src/integrations/antigravity/mod.rs`).

## Configuration (`.agents/hooks.json`)

```json
{
  "agamotto-guard": {
    "PreToolUse": [
      {
        "matcher": "read_file|write_file|edit_file|run_command|search_web",
        "hooks": [
          {
            "type": "command",
            "command": "/path/to/agamotto-hook antigravity",
            "timeout": 10
          }
        ]
      }
    ]
  }
}
```

## Input Format (camelCase protojson)

| Field | Required | Notes |
|---|---|---|
| `conversationId` | Yes | Mapped to Agamotto session ID |
| `hookEventName` | Yes | e.g., `PreToolUse` |
| `workspacePaths` | No | First path used to derive `workspace_id` |
| `cwd` | No | Fallback for workspace derivation |
| `toolCall` | No | `{ id, name, args }` (`Path`/`path`/`file_path`, command, etc.) |
| `agent_id`, `workspace_id`, `approval_id` | No | Optional Agamotto extension fields |

## Decision Output & Host Runtime Behavior

```json
{
  "decision": "deny",
  "reason": "TAINTED + HIGH -> REFUSE: ..."
}
```

> [!WARNING]
> **Critical Antigravity limitation:** In Antigravity's host runtime, user/workspace `hooks.json` hooks **fail open** if the process exits non-zero, times out, or writes invalid JSON. Therefore `agamotto-hook antigravity` always emits valid JSON with `"decision": "allow" | "ask" | "deny"` and **exit code `0`**. Organization-required `PreToolUse` hooks remain fail-closed.

## Coverage Gaps

- Only tool calls routed through `PreToolUse` hooks are intercepted.
- Arbitrary child processes launched inside an allowed command are not intercepted at the OS/kernel level.

## Related Documentation

- [Hook Bridge](./hook-bridge.md)
- [Claude Code Integration](./claude-code.md)
- [Known Limitations](../12-security/known-limitations.md)
