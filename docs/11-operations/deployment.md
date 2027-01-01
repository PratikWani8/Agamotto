# Deployment

## Backend (`agamotto-server`)

1. Build release binaries:
   ```bash
   cd server
   cargo build --release --bin agamotto-server --bin agamotto-hook
   ```
2. Configure production environment variables (see [Production Setup](../03-setup/production-setup.md) and [Environment Configuration](../03-setup/environment-configuration.md)).
3. Run behind a TLS-terminating reverse proxy (Nginx, Caddy, etc.) keeping `HOST=127.0.0.1`.
4. Proxy `/api/v1`, `/health`, and WebSocket upgrades on `/ws` (forwarding `Origin` and `Cookie` headers).
5. Mount persistent encrypted storage for `LOCAL_DATA_DIR`.

## Frontend (`client`)

1. Set `VITE_API_BASE_URL` and `VITE_WS_URL` to your HTTPS/WSS endpoints.
2. Build static assets:
   ```bash
   cd client
   npm run build
   ```
3. Serve `client/dist/` via your static host or reverse proxy with SPA fallback to `index.html`.

## Related Documentation

- [Production Setup](../03-setup/production-setup.md)
- [Monitoring](./monitoring.md)
- [Maintenance](./maintenance.md)
