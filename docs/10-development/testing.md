# Testing

## Backend Tests (`server/tests/`)

| Test File | Coverage |
|---|---|
| `policy_tests.rs` | 2×2 matrix (`CLEAN`/`TAINTED` × `LOW`/`HIGH`), determinism, unknown op fail-closed, approved local cmds (7 tests) |
| `lineage_tests.rs` | Single/multiple sources, cross-agent propagation, multiple parents, modify, rename, delete (2 tests) |
| `approval_tests.rs` | Approve once, replay prevention, reject/expire → `REFUSE`, operation binding, concurrency (4 tests) |
| `security_tests.rs` | Path traversal, sensitive paths, `401` legacy approval contract, missing policy, `redb` unavailable, secret redaction, audit tampering, hook fail-closed outputs (8 tests) |
| `cross_agent_integration_test.rs` | Full GitHub issue → Agent A → `fix_plan.md` → Agent B → `app.py` → blocked exfiltration scenario (1 test) |
| `auth_tests.rs` | Password policy/Argon2id, unauthorized API/WS, login/CSRF/lockout/revocation, MFA + single-use recovery code + audit integrity, RBAC/self-role protection, password reset revocation (6 tests) |

Run backend tests:

```bash
cd server
cargo test
# Windows MSVC shell if parallel link.exe hits LNK1104:
cargo test -j 1
```

## Frontend Tests (`client/src/test/`)

| Test File | Coverage |
|---|---|
| `lineageLayout.test.ts` | Deterministic DAG layout positioning (3 tests) |
| `formatAndBadges.test.tsx` | Formatting utilities and decision/taint badge rendering (3 tests) |

Run frontend checks:

```bash
cd client
npm run typecheck
npm test
npm run build
```

## Related Documentation

- [Development Workflow](./development-workflow.md)
- [Known Limitations](../12-security/known-limitations.md)
