# Development Workflow

1. **Inspect before editing**: Confirm API contract changes across both `server/src/` and `client/src/`.
2. **Backend changes**: Run `cargo fmt --check`, `cargo check --all-targets`, and `cargo test` inside `server/`.
3. **Frontend changes**: Run `npm run typecheck`, `npm test`, and `npm run build` inside `client/`.
4. **Commit discipline**: Use Conventional Commits (`feat`, `fix`, `security`, `refactor`, `docs`, `build`, `chore`). Never commit `.env` files, `.agamotto/` ledgers, or secrets.
5. **Security checks**: Never bypass `WorkspacePathGuard`, `SourceClassifier`, `BlastRadiusClassifier`, `X-CSRF-Token`, or fail-closed defaults.

## Related Documentation

- [Testing](./testing.md)
- [Code Structure](./code-structure.md)
- [Contributing](./contributing.md)
