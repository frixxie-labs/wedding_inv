set dotenv-load

# Start db, API and web in Docker with file watching (http://localhost:5173)
dev:
    docker compose up --watch

# Start the stack in the background and wait until it is healthy
up:
    docker compose up -d --wait

down:
    docker compose down

logs *service:
    docker compose logs -f {{service}}

# Run the admin CLI against the compose database, e.g. `just admin ping`
admin *args:
    cargo run --manifest-path api/Cargo.toml --bin admin -- {{args}}

# Format, lint and test both projects (needs the db: `just up`)
check:
    cd api && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
    cd web && pnpm check && pnpm lint && pnpm test:unit --run

e2e:
    cd web && pnpm test:e2e
