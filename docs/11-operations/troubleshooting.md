# Troubleshooting

| Symptom | Likely Cause | Resolution |
|---|---|---|
| `LINK : fatal error LNK1104` or Git `link.exe` error on Windows | Parallel MSVC linking or Git's `link.exe` shadowing MSVC | Run inside `vcvars64.bat` shell and pass `cargo test -j 1` |
| Server refuses to start in production | Missing `AUTH_ENCRYPTION_KEY`, `AUTH_ENABLED=false`, or invalid `COOKIE_SAMESITE=None` without `COOKIE_SECURE=true` | Set valid base64 32-byte `AUTH_ENCRYPTION_KEY` and review `server/.env` |
| `403 Invalid or missing CSRF token` | Cookie request missing `X-CSRF-Token` header | Ensure client sends `X-CSRF-Token` returned by login / `/auth/me` |
| `403 STEP_UP_REQUIRED` on approve/reject | Step-up timestamp expired (> `STEP_UP_TTL_SECONDS`) | Re-authenticate via `POST /api/v1/auth/step-up` (or `StepUpModal`) |
| `GET /health` shows `"database": "disconnected"` | MongoDB Atlas unreachable or bad `MONGODB_URI` | Local enforcement continues safely; verify Atlas URI, IP allowlist, and TLS |
| `GET /health` returns HTTP `503` | Local `redb` ledger unavailable/corrupted | Stop server, inspect permissions/disk on `LOCAL_DATA_DIR`, restore from backup if needed |
| `agamotto-hook` blocks all agent calls | Server not running, wrong `AGAMOTTO_PORT`/`API_AUTH_TOKEN`, or timeout | Confirm `agamotto-server` is reachable on loopback and matches `API_AUTH_TOKEN` |
| WebSocket closes immediately with `auth.session.expired` | Session revoked, idle-expired, or deleted | Sign in again to establish a new session |
| Passkey registration/login fails | Origin/RP ID mismatch or non-HTTPS outside `localhost` | Match `WEBAUTHN_RP_ID` and `WEBAUTHN_RP_ORIGIN` to the exact frontend URL |

## Related Documentation

- [Monitoring](./monitoring.md)
- [Recovery & Backup](../09-database/recovery-and-backup.md)
