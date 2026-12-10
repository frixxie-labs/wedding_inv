# F00: Project foundation

## Goal
A working skeleton of the web app, API, admin CLI and database. It runs locally and deploys to the homelab Kubernetes cluster, so every later feature ships through the same path.

## Requirements
- `web/`: SvelteKit + TypeScript, server-rendered, and passes strict type checks.
- `api/`: a Rust workspace with an Axum API binary and an admin CLI binary that share one library crate. Uses SQLx with versioned migrations in `api/migrations/`.
- One origin: locally the SvelteKit dev server proxies `/api/*`. In the cluster only the web app is public (through Caddy on the VPS) and it calls the API internally.
- The API has a `/api/health` endpoint that checks the database.
- Security headers on all responses: `X-Robots-Tag: noindex`, `Referrer-Policy: no-referrer`.
- Container images for both services, published to GHCR on semver tags. Kubernetes manifests for the Deployments and Services live in `Frixxie/server-infra` (`applications/wedding-inv`). The database is `wedding` on the shared homelab PostgreSQL.
- CI runs format, lint and tests for both projects. Local PostgreSQL runs through compose or a container.
- Placeholder content only. All event details are marked "to be confirmed".

## Done when
- One documented command starts the full stack locally, and the placeholder page and `/api/health` work through one origin.
- Migrations apply cleanly to an empty database.
- `admin --help` runs and connects using `DATABASE_URL`.
- The manifests apply to the cluster, the site is reachable over HTTPS with the headers set, and a backup restores into a fresh database.

## Dependencies
- Domain, TLS and how the homelab is exposed publicly; needed only for the cluster part of "Done when".

## Issues

### F00-1 Scaffold the Rust workspace with the API, admin CLI and migrations
- Scope: `api/` workspace with a `core` lib crate, an `api` binary (Axum, `/api/health` checks the DB, security headers) and an `admin` binary (clap, reads `DATABASE_URL`). An initial empty migration. Local PostgreSQL in `compose.yaml`.
- Done when: `cargo fmt --check`, `cargo clippy -D warnings` and `cargo test` pass. A health integration test against PostgreSQL passes. `admin --help` runs.

### F00-2 Scaffold the SvelteKit app with a placeholder page and API proxy
- Scope: `web/` with strict TypeScript, Vitest and Playwright installed. A placeholder page with a "to be confirmed" marker. The dev server proxies `/api` to the API. Security headers in hooks.
- Done when: `check`, `lint` and `test` pass. A Playwright smoke test loads `/` and `/api/health` through one origin.

### F00-3 Run the whole stack locally with one command
- Scope: `compose.yaml` runs db, api (`cargo run` with watch restart) and web (Vite dev, `/api` proxied to the api service). A `justfile` and a short `README.md`.
- Done when: a fresh clone starts the stack with the documented command.
- Dependencies: F00-1, F00-2.

### F00-4 CI pipeline
- Scope: run format, lint and tests for both projects, with a PostgreSQL service for the integration tests. Build both container images.
- Done when: CI passes on main and fails on a lint or test error.
- Dependencies: F00-1, F00-2.

### F00-5 Deploy to the homelab Kubernetes cluster
- Scope: server-infra manifests for the Deployments and Services, Flux image automation, migrations on API start-up, and the `wedding` database on the shared PostgreSQL. TLS and public exposure through Caddy on the VPS.
- Done when: the site is reachable over HTTPS on the domain, the headers are present, and the data survives a pod restart.
- Dependencies: F00-1, F00-2; the domain and exposure decision.

### F00-6 Backups and a tested restore
- Scope: a CronJob that runs `pg_dump` and stores the dumps outside the cluster with retention. A documented restore procedure.
- Done when: a dump restores into a fresh database and the restored data matches.
- Dependencies: F00-5.
