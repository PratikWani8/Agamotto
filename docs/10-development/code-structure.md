# Code Structure

```text
Agamotto/
├── assets/                     # Branding assets (agamotto.png)
├── docs/                       # Technical documentation (this directory)
├── server/                     # Rust / Axum security engine
│   ├── Cargo.toml
│   ├── .env.example
│   ├── src/
│   │   ├── main.rs             # Server entrypoint & admin bootstrap
│   │   ├── lib.rs              # Library exports
│   │   ├── bin/agamotto-hook.rs# Loopback hook bridge CLI
│   │   ├── config/             # AppConfig & AuthConfig validation
│   │   ├── api/                # Router, middleware, OpenAPI, handlers
│   │   ├── auth/               # Argon2id, TOTP MFA, recovery, passkeys, sessions, RBAC
│   │   ├── security/           # Policy, blast radius, taint, lineage, path guard, redaction, audit
│   │   ├── approvals/          # Human approval lifecycle
│   │   ├── integrations/       # Claude Code & Antigravity adapters
│   │   ├── storage/            # Embedded redb authoritative ledger
│   │   ├── database/           # Optional MongoDB Atlas mirror & sync worker
│   │   ├── websocket/          # EventBroadcaster & /ws handler
│   │   ├── models/             # Shared Serde/Utoipa domain models
│   │   └── errors/             # AgamottoError & API error envelope
│   └── tests/                  # Integration & security tests
└── client/                     # React 18 + TypeScript + Vite frontend
    ├── package.json
    ├── .env.example
    └── src/
        ├── App.tsx             # Routes & provider hierarchy
        ├── auth/               # Auth pages, AuthContext, StepUpModal, SecuritySettingsPage
        ├── pages/              # 12 console pages
        ├── landing/            # Public landing page & AeroShards visual
        ├── features/lineage/   # React Flow node cards & DAG layout
        ├── components/         # Shared & Radix UI components
        ├── layouts/            # AppLayout (sidebar, header, user menu)
        ├── services/           # Typed Axios API clients
        ├── hooks/              # RealtimeContext, SettingsContext, queryKeys
        ├── config/             # Sidebar navigation config
        └── test/               # Vitest unit tests
```

## Related Documentation

- [System Architecture](../02-architecture/system-architecture.md)
- [Development Workflow](./development-workflow.md)
