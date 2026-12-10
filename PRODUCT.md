# Digital Wedding Invitation — Product Overview

Source specification: [docs/WEDDING-SPEC-v3.md](docs/WEDDING-SPEC-v3.md) (authoritative for design, domain model and cross-cutting requirements).

## Goal

A personal digital wedding invitation in a warm, romantic stationery style for a wedding weekend in Kraków (Day 1, reception) and Zakopane (Day 2, thermal-bath excursion). Guests use a private link, with no account, to read the invitation, follow the program and RSVP per person and per day. The couple manages the guest list and exports it to Excel with a command-line admin tool, not a web admin area.

## Scope

- Guest experience: mobile-first invitation (cover → letter → Day 1 → Zakopane postcard → practical details → RSVP reply card → closing), and later a program for the weekend itself.
- Per-group private links. Separate attendance for each guest and each event (pending / attending / declined). Dietary needs and an optional note.
- Admin through a CLI tool (Rust, in the backend workspace, reusing the backend's domain modules): groups, guests, eligibility, links, responses, filters, `.xlsx` export.
- **Non-goals (initially):** seating planner, payments, guest accounts, CMS, automated messaging, live chat, photo uploads, multi-wedding SaaS, native apps.

## Constraints

- SvelteKit + TypeScript frontend; Rust (Axum, SQLx) backend that owns all business rules; PostgreSQL with versioned migrations.
- One public origin: `/api/*` goes to Rust, everything else to SvelteKit. Two deployable services, no queue.
- Hosting: the couple's homelab Kubernetes cluster (lebeaut). The web app and API are separate Deployments. Caddy on the public VPS terminates TLS and forwards to the web app, which calls the API inside the cluster, so `/api/*` is not public. The database is `wedding` on the homelab's shared PostgreSQL server, which the admin CLI reaches from the home network. *(Decision.)*
- No plus-ones: only predefined guests can RSVP. *(Decision.)*
- Event details stay as placeholders until confirmed, and the guest experience shows them as "to be confirmed". *(Decision.)*
- Admin access is the CLI tool only. There are no public admin endpoints. Access comes from operator-held database credentials (and, if needed, a private network or SSH tunnel). No web login is needed. *(Decision: replaces the spec's admin-auth requirement.)*
- Languages: Norwegian, English and Russian, all P0. *(Decision.)*
- Content (prose, timelines, translations) is version-controlled and uses stable event IDs shared with the backend.
- Privacy: store token digests only, keep tokens and dietary data out of logs, use HTTPS, `noindex`, a strict referrer policy and rate limiting. No public guest list.
- Accessibility: keyboard use, labels, visible focus, contrast, reduced motion, localized dates.
- Never present provisional details (Day 2 venue, transport, times) as confirmed.

## Success (MLP)

A real guest can open their link, understand both days, and submit or change an RSVP for a household with mixed attendance. The couple sees the correct responses and exports a matching workbook. This is checked on real phones with invalid links, dietary notes and the workbook opened in Excel, followed by a full rehearsal before the wedding.

## Feature roadmap

| ID | Feature | Outcome | Priority | Depends on |
|---|---|---|---|---|
| F00 | Project foundation | The SvelteKit app, Rust API and PostgreSQL run locally behind one origin and deploy to the homelab Kubernetes cluster, with migrations, CI checks and database backups | P0 (enabler) | — |
| F01 | Invitation experience | A coherent, accessible stationery-style invitation that works on mobile and desktop, with replaceable placeholder content | P0 | F00 |
| F02 | Two-day wedding program | Guests can tell Day 1 and Day 2 apart and find timelines, venues, directions and excursion logistics (once confirmed) | P0 | F01 |
| F03 | Personalized guest invitations | Each group gets an unguessable, revocable link that exposes only its own data | P0 | F00 |
| F04 | RSVP collection | Each eligible guest has a separate, editable response per event, saved in a transaction and enforced by the deadline | P0 | F03 |
| F05 | Guest management CLI | An admin CLI to create and edit groups, guests and eligibility, issue, copy or revoke links, list and filter responses (by event and status), and correct records, with totals that reconcile | P0 | F03, F04 |
| F06 | Excel export | A CLI command writes an `.xlsx` workbook with Guests, Day 1, Day 2 and Summary sheets that matches the CLI totals and is safe from formula injection | P0 | F05 |
| F07 | Guest information & localization | Practical info and Zakopane guidance in Norwegian, English and Russian; the chosen language persists through navigation and RSVP | P0 | F01 |
| F08 | Decorative enhancements | Countdown, gallery, illustrations and subtle transitions that never block use or reduced motion | P1 | F01 |

F00 is added as an explicit enabler (the spec implies it in §5 and §6). Feature specs and issues are in `features/F-XX-*.md`.

## Coverage notes and gaps

- **Operational readiness** (backups with a tested restore, hosting, domain, retention and deletion after the wedding, rehearsal) is not yet a feature. I suggest including it in F00 and in a pre-wedding checklist instead of creating a new feature.
- **RSVP deadline is TBD.** F04 stores the deadline per event as configuration, so the date can be set later without code changes. Until then there is no deadline and editing stays open. Reopening for a guest is done through the CLI.
- **Plus-ones:** none. Only predefined guests can RSVP.
- **Meal choices** are only collected if the venue requires them. Until that is confirmed, F04 collects only dietary needs and a note.
- **Languages:** NO/EN/RU are confirmed. Lora, Alegreya and the decorative script must cover Cyrillic. Parisienne does not, so Russian needs a fallback or no script accents.
- **Admin CLI against production:** connect to the shared homelab PostgreSQL from the home network. Workbooks are written locally and must be treated as private.
- **Homelab reliability:** a public HTTPS entry point (TLS certificate, DNS, and a tunnel or port forwarding), scheduled `pg_dump` backups stored off the cluster with a tested restore, and uptime around the wedding weekend all belong in F00 and the pre-wedding rehearsal.

## Recommended first slice

F00 → F01 + F02 shell with placeholder content → F03 + F04 end to end for one seeded group. This proves the hardest part (private link → mixed-household RSVP → stored correctly) early. A minimal CLI command to seed a group and print its link is part of the F03 work, so the slice can be tested without F05.

## Open decisions that block delivery

1. Public exposure of the homelab: domain, TLS, and a tunnel or port forwarding (F00).
2. RSVP deadline date (TBD; configurable, does not block the build) and which guests are invited to which day (data entered through the CLI, does not block the build).
3. Final content: names, text, photos, Day 2 logistics (placeholders for now; does not block the build).
