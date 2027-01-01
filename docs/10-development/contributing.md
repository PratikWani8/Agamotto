# Contributing

Contributions are welcome! Please follow these guidelines:

1. Fork the repository and create a feature branch from `main`.
2. Keep changes scoped and minimal; do not modify unrelated UI or backend modules.
3. Update documentation in `docs/` when adding endpoints, environment variables, or security rules.
4. Add targeted tests for policy, taint, auth, approval, or API changes.
5. Verify before opening a pull request:
   - Backend: `cargo fmt --check`, `cargo check --all-targets`, `cargo test`
   - Frontend: `npm run typecheck`, `npm test`, `npm run build`
6. Never commit real credentials, `.env` files, or `.agamotto/` database files.

## Related Documentation

- [Development Workflow](./development-workflow.md)
- [Testing](./testing.md)
- [Vulnerability Reporting](../12-security/vulnerability-reporting.md)
