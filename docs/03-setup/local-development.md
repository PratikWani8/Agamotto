# Local Development

Run the backend and frontend in separate terminals.

## 1. Start the Backend Server

```bash
cd server
cargo run --bin agamotto-server
```

On Windows with MSVC `vcvars64.bat`:

```cmd
"C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul && cd /d server && cargo run --bin agamotto-server
```

Default local endpoints:
- Health: `http://127.0.0.1:8000/health`
- REST API: `http://127.0.0.1:8000/api/v1`
- OpenAPI JSON: `http://127.0.0.1:8000/api/v1/openapi.json`
- WebSocket: `ws://127.0.0.1:8000/ws`

## 2. Start the Frontend

```bash
cd client
npm run dev
```

Open `http://localhost:5173`.

- `/` — Public landing page
- `/auth/register` — Open self-registration (first user becomes `Administrator`; subsequent signups become `ReadOnlyAuditor`). Auto signs in to `/dashboard`.
- `/auth/login` — Sign in with email/password or passkey
- `/dashboard` — Protected Security Console

## 3. Optional: Verify Health

```bash
curl http://127.0.0.1:8000/health
```

Without `MONGODB_URI`, the server starts in offline local-only mode and reports `"database": "offline_local_only"` and `"status": "ok"`.

## 4. Development Verification Commands

```bash
# Backend
cd server
cargo fmt --check
cargo check --all-targets
cargo test          # On Windows, use `cargo test -j 1` if link.exe hits LNK1104

# Frontend
cd client
npm run typecheck
npm test
npm run build
```

## Related Documentation

- [Environment Configuration](./environment-configuration.md)
- [Development Workflow](../10-development/development-workflow.md)
- [Testing](../10-development/testing.md)
