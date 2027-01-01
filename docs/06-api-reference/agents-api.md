# Agents API

| Method | Path | Permission | Purpose |
|---|---|---|---|
| `GET` | `/api/v1/agents` | `AgentsRead` | Paginated list of registered agents (`?page=&limit=`) |
| `GET` | `/api/v1/agents/{id}` | `AgentsRead` | Single agent record |
| `GET` | `/api/v1/agents/{id}/sessions` | `AgentsRead` | Sessions belonging to an agent |
| `POST` | `/api/v1/agents/register` | `AgentsWrite` | Register an AI coding agent |

## Also: Integrations Endpoints

| Method | Path | Permission | Purpose |
|---|---|---|---|
| `GET` | `/api/v1/integrations` | `IntegrationsRead` | List registered integrations |
| `GET` | `/api/v1/integrations/{id}` | `IntegrationsRead` | Single integration details |
| `POST` | `/api/v1/integrations/register` | `IntegrationsWrite` | Register integration metadata |

## Example: Register Agent

```bash
curl -X POST http://127.0.0.1:8000/api/v1/agents/register \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer <API_AUTH_TOKEN>" \
  -d '{"agent_id":"agt_claude","name":"Claude Code","agent_type":"CLAUDE_CODE","workspace_id":"my-repo","capabilities":["read","write","bash"]}'
```

## Related Documentation

- [Sessions API](./sessions-api.md)
- [Claude Code Integration](../05-integrations/claude-code.md)
