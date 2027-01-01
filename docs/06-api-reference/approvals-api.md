# Approvals API

| Method | Path | Permission | Extra Requirement | Purpose |
|---|---|---|---|---|
| `GET` | `/api/v1/approvals` | `ApprovalsRead` | Expires overdue requests first | Paginated list of approvals |
| `GET` | `/api/v1/approvals/{id}` | `ApprovalsRead` | Expires overdue requests first | Single approval record |
| `POST` | `/api/v1/approvals/{id}/approve` | `ApprovalsResolve` | CSRF + Step-Up (or `APPROVAL_AUTH_TOKEN`) | Atomically approve once (never auto-executes) |
| `POST` | `/api/v1/approvals/{id}/reject` | `ApprovalsResolve` | CSRF + Step-Up (or `APPROVAL_AUTH_TOKEN`) | Atomically reject (`REFUSE`) |

## Example: Approve Request

```bash
curl -X POST http://127.0.0.1:8000/api/v1/approvals/apr_123/approve \
  -b cookies.txt \
  -H "Content-Type: application/json" \
  -H "X-CSRF-Token: <csrf_token>" \
  -d '{"reviewer":"operator@example.com","note":"Verified read needed for migration"}'
```

> [!NOTE]
> When `AUTH_ENABLED=false` and `APPROVAL_AUTH_TOKEN` is configured, presenting `API_AUTH_TOKEN` on `/approve` or `/reject` returns `401 Unauthorized` (legacy contract). When `AUTH_ENABLED=true`, valid `API_AUTH_TOKEN` without approval permission returns `403 Forbidden`.

## Related Documentation

- [Approval Workflow](../04-security-engine/approval-workflow.md)
- [Roles & Permissions](../07-authentication/roles-and-permissions.md)
