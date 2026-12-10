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

## Admin CLI

```sh
just admin group create "Nordmann" --guest Ola --guest Kari   # prints the private link once
just admin group note "Nordmann" "Gleder oss!"   # the invitation's greeting; "" clears it
just admin import guests.csv          # columns: group,guest,events,dietary,note (events: day1;day2; note is per group)
just admin group rotate "Nordmann"    # new link; the old one stops working
just admin event set-deadline day1 2027-04-30T23:59:00+02:00   # or `none`
just admin responses --event day2 --status attending
just admin summary
just admin export guests.xlsx         # add --dietary for the venue list
```

Links are only shown when they are created or rotated, because the database stores only a digest of each token. Exported workbooks contain personal data, so keep them private.

## Deployment

CI runs on the `arc-frixxie-runner` scale set. Pushing a semver tag publishes `ghcr.io/frixxie-labs/wedding_inv/api` and `ghcr.io/frixxie-labs/wedding_inv/web`, and Flux on the lebeaut cluster rolls out the newest tag:

```sh
git tag 0.2.0 main && git push origin 0.2.0
```

The manifests live in [server-infra](https://github.com/Frixxie/server-infra) under `applications/wedding-inv`. The API applies migrations on start-up against the `wedding` database on the shared homelab PostgreSQL. Only the web app is public, at https://wedding.frikk.io through Caddy, and it calls the API inside the cluster. To run the admin CLI against production, set `DATABASE_URL` to that database and `PUBLIC_BASE_URL=https://wedding.frikk.io`.

Both services log one JSON object per line to stdout (`timestamp`, `level`, `message` and fields), which the cluster's collector ships to VictoriaLogs. Query them with `kubernetes.pod_namespace:wedding-inv`. The web app logs each request with its route template, never the URL, so invitation tokens stay out of the logs.
