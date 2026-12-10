# Wedding invitation

- Product overview and roadmap: `PRODUCT.md`. Full spec: `docs/WEDDING-SPEC-v3.md`.
- Feature specs go in `features/F-XX-name.md`, created only when a feature starts.
- Planned layout: `web/` (SvelteKit + TypeScript), `api/` (Rust, Axum, SQLx), `api/migrations/` (PostgreSQL), admin CLI as a binary in the `api/` workspace. No web admin.
- Languages: Norwegian, English, Russian.
- Hosting: the lebeaut homelab Kubernetes cluster. Manifests live in `Frixxie/server-infra` (`applications/wedding-inv`), not in this repo; Flux deploys new semver image tags. The database is `wedding` on the shared homelab PostgreSQL. No plus-ones. Wedding content is placeholder, marked as "to be confirmed".
- Version control: jj.
- Do not use real guest data in fixtures. Do not log tokens or dietary details.
