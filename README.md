# Wedding invitation

Digital wedding invitation and RSVP for Kraków and Zakopane, June 2027. See [PRODUCT.md](PRODUCT.md) and [features/](features/).

- `web/`: SvelteKit + TypeScript guest site
- `api/`: Rust (Axum, SQLx) API and the `admin` CLI, with migrations in `api/migrations/`

## Development

Requirements: Docker, [just](https://github.com/casey/just). Running checks and the admin CLI outside Docker also needs Rust and pnpm.

```sh
cp .env.example .env
just dev            # db + api + web with file watching → http://localhost:5173
just admin ping     # admin CLI against the compose database
just check          # format, lint, unit and integration tests
just e2e            # Playwright, mobile and desktop (reuses the API if it is running)
```

The web app proxies `/api/*` to the API, which mirrors the single-origin routing in production. API code changes restart the `api` container, which recompiles it. Web changes hot-reload.
