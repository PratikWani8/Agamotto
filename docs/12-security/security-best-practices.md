# Security Best Practices

## Deployment & Network
- Keep `HOST=127.0.0.1` and place TLS termination in front of Agamotto for remote console access.
- Never expose the hook interception endpoints directly to the public internet.
- Set `CORS_ORIGINS` explicitly; never use wildcards in production.

## Secrets & Authentication
- Generate `AUTH_ENCRYPTION_KEY` with `openssl rand -base64 32` and store it outside the `redb` backup directory.
- Use distinct, randomly generated `API_AUTH_TOKEN` and `APPROVAL_AUTH_TOKEN` values (≥ 24 chars).
- Enroll TOTP MFA or WebAuthn passkeys on all `Administrator` and `SecurityOperator` accounts.
- Create your `Administrator` account immediately on fresh deployments.
- Never commit `.env`, `.agamotto/`, recovery codes, or API tokens.

## Hook & Agent Operations
- Build `agamotto-hook` in `--release` mode and point agent configs to the absolute binary path.
- Keep `HOOK_TIMEOUT_SECONDS` low enough to stay within host hook timeouts (especially for Antigravity, where host timeouts fail open).
- Treat `ACT` on `TAINTED + LOW` carefully: tainted content can still enter source files even when low-impact edits are permitted.

## Related Documentation

- [Threat Model](./threat-model.md)
- [Production Setup](../03-setup/production-setup.md)
- [Known Limitations](./known-limitations.md)
