# Known Limitations

This page honestly documents current implementation gaps and boundaries verified in the repository.

1. **No OS/kernel-level interception**: Agamotto intercepts only operations routed through agent `PreToolUse` hooks (Claude Code, Antigravity) or explicit API calls. Arbitrary child processes spawned outside hooks are not intercepted.
2. **Antigravity user/workspace fail-open host behavior**: If a user/workspace hook exits non-zero, times out, or outputs invalid JSON, Antigravity's runtime fails open. `agamotto-hook` mitigates this by returning exit `0` + JSON `decision: "deny"`, but host-level process kills/timeouts remain outside Agamotto's control.
3. **OpenAI Codex not yet implemented**: Listed as upcoming on the landing page; no adapter exists in `server/src/integrations/`.
4. **Open self-registration enforced unconditionally**: `register_user` in `server/src/auth/service.rs` currently permits self-registration regardless of `ALLOW_OPEN_REGISTRATION` (assigning `Administrator` only to the very first account, then `ReadOnlyAuditor` thereafter).
5. **No SMTP email delivery**: `POST /api/v1/auth/password/forgot` returns `dev_reset_token` in non-production environments only. Production deployments need an SMTP/notification integration.
6. **OpenAPI coverage gap**: `server/src/api/openapi.rs` does not yet annotate `/api/v1/auth/*` endpoints.
7. **Policy rules are read-only via REST**: `GET /api/v1/policies` and `GET /api/v1/policies/{id}` exist; rule mutation endpoints are not implemented.
8. **`APPROVAL_AUTH_TOKEN` scoping**: Currently resolves to `AuthPrincipal::Machine { can_approve: true }`, which permits other machine endpoints in addition to approval resolution.
9. **Passkey & step-up E2E test depth**: `server/tests/auth_tests.rs` does not yet simulate full WebAuthn authenticator signatures, challenge expiration, or HTTP step-up approval ceremonies.
10. **Progressive login delay**: Brute-force protection uses rate limiting and temporary account lockout rather than artificial per-attempt sleep delays.
11. **Tamper-evident (not tamper-proof) audit log**: An attacker with direct OS write access to `agamotto_ledger.redb` can modify or truncate the local file unless `head_hash` is anchored externally.
12. **Legacy Settings UI field**: Check `client/src/pages/SettingsPage.tsx` for any legacy `apiAuthToken` UI input; `client/src/services/api.ts` no longer reads or stores auth tokens in `localStorage`.

## Related Documentation

- [Threat Model](./threat-model.md)
- [Security Best Practices](./security-best-practices.md)
