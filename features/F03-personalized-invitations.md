# F03: Personalized guest invitations

## Goal
Each invitation group gets a private, unguessable link that shows only that group's guests and RSVP data. The couple can revoke or replace links.

## Requirements
- Schema: `invitation_group` (label, token digest, revoked flag), `guest` (name, group, dietary needs, note), `event` (stable ID, date, venue, nullable deadline), `event_invitation` (guest + event, unique, attendance state, responded_at). Constraints and foreign keys are enforced in the database.
- Tokens: at least 128 bits from a CSPRNG, URL-safe. Only a SHA-256 digest is stored. Lookups compare digests. Tokens are never logged.
- `GET /api/invitations/{token}` returns the group, its guests and eligible events. Unknown and revoked tokens return the same generic 404.
- Rate limiting on token endpoints.
- No plus-ones: the guest list is fixed by the couple.
- Web route `/i/{token}` personalizes the invitation and RSVP; the referrer policy prevents token leaks.
- Minimal CLI: `admin group create` creates a group with guests and eligibility and prints the link once. `admin group rotate` issues a new link and invalidates the old one.

## Done when
- Integration tests: a token only returns its own group; unknown and revoked tokens fail identically; a rotated token makes the old one fail.
- A property test: generated tokens are unique and well-formed, and the digest is deterministic.
- An invalid link shows a friendly page with no data.

## Dependencies
- F00.

## Issues

### F03-1 Domain schema and migrations
- Scope: tables, constraints (unique guest/event, attendance enum, FKs), seed of the `day1`/`day2` events with placeholder details.
- Done when: migrations apply, and constraint tests reject duplicate guest/event pairs and invalid states.

### F03-2 Token generation, hashing and lookup
- Scope: `invitations` module covering the token newtype, digest, lookup and revocation; a pure core with property tests.
- Done when: the unit and property tests pass.
- Dependencies: F03-1.

### F03-3 Invitation API endpoint with rate limiting
- Scope: `GET /api/invitations/{token}`, the generic failure response, rate limiting, no token in logs.
- Done when: the integration tests in Done when pass, plus a test that rate limiting kicks in.
- Dependencies: F03-2.

### F03-4 CLI: create group and rotate link
- Scope: `admin group create|rotate|revoke` using the core crate.
- Done when: a CLI integration test creates a group, and the printed link resolves through the API.
- Dependencies: F03-2.

### F03-5 Personalized web route
- Scope: `/i/[token]` loads the group server-side and greets the guests by name. Invalid tokens get a friendly page.
- Done when: a Playwright test covers a valid and an invalid link.
- Dependencies: F03-3, F01-3.
