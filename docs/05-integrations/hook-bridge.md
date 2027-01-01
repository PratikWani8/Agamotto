# Hook Bridge CLI (`agamotto-hook`)

`agamotto-hook` (`server/src/bin/agamotto-hook.rs`) is a minimal loopback HTTP bridge invoked by coding agent hook configurations.

## Usage

```bash
agamotto-hook claude-code
agamotto-hook antigravity
```

## Hook Execution Lifecycle

```mermaid
sequenceDiagram
    participant Agent as Claude Code / Antigravity
    participant Hook as agamotto-hook CLI
    participant Server as agamotto-server (:8000)

    Agent->>Hook: PreToolUse JSON on stdin
    Hook->>Server: POST /api/v1/hooks/<mode> (Bearer API_AUTH_TOKEN, timeout)
    alt Server responds 2xx with valid JSON
        Server-->>Hook: { data: { agent_response, exit_code, stderr_message } }
        Hook-->>Agent: stdout JSON + exit_code
    else Unreachable / timeout / HTTP >= 400 / invalid JSON
        Hook-->>Agent: fail_closed_output(reason)
    end
```

## Environment Variables

| Variable | Default | Purpose |
|---|---|---|
| `AGAMOTTO_HOST` | `127.0.0.1` | Target server host |
| `AGAMOTTO_PORT` | `8000` | Target server port |
| `HOOK_TIMEOUT_SECONDS` | `10` | Total request timeout before failing closed |
| `API_AUTH_TOKEN` | *(unset)* | Optional Bearer token sent in `Authorization` header |

## Building the Release Binary

```bash
cd server
cargo build --release --bin agamotto-hook
```

## Related Documentation

- [Claude Code Integration](./claude-code.md)
- [Antigravity Integration](./antigravity.md)
- [Custom Agent Integration](./custom-agent-integration.md)
