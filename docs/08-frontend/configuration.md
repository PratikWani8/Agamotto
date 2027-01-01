# Frontend Configuration

Configure `client/.env` from `client/.env.example`:

```env
VITE_API_BASE_URL=http://localhost:8000/api/v1
VITE_WS_URL=ws://localhost:8000/ws
```

## Runtime Settings (`client/src/hooks/SettingsContext.tsx`)

Stores non-sensitive UI preferences locally:
- Theme (`light` / `dark` / `system`)
- Operator fallback display name/email (used only when unauthenticated)
- Default workspace filters and polling preferences

> [!NOTE]
> The console Settings page previously included a legacy `apiAuthToken` input field; `client/src/services/api.ts` no longer reads or persists authentication tokens in `localStorage`.

## Build & Scripts (`client/package.json`)

| Script | Command | Purpose |
|---|---|---|
| `npm run dev` | `vite` | Local dev server (`http://localhost:5173`) |
| `npm run typecheck` | `tsc --noEmit` | TypeScript check |
| `npm test` | `vitest run` | Unit tests |
| `npm run build` | `tsc -b && vite build` | Production bundle in `client/dist/` |
| `npm run preview` | `vite preview` | Preview production bundle |

## Related Documentation

- [Environment Configuration](../03-setup/environment-configuration.md)
- [Dashboard](./dashboard.md)
