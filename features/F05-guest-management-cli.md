# F05: Guest management CLI

## Goal
The couple manages the whole guest list and reviews responses from the terminal, with counts they can trust.

## Requirements
- Commands for groups (list, create, edit, revoke, rotate, show link), guests (add, edit, remove, move), eligibility (invite or uninvite a guest per event), responses (list and filter by event and status, correct a response).
- Bulk import of groups and guests from CSV, so the list need not be typed one at a time.
- Summary counts per event and status. "Pending" is kept separate from "declined", and "not invited" from "pending".
- Uses the same `core` domain rules as the API; no logic is duplicated.
- Connects through `DATABASE_URL` (for production, the shared homelab PostgreSQL). Nothing is exposed on the public API.
- Destructive commands ask for confirmation or need `--yes`.

## Done when
- Summary totals equal the counts of the individual `event_invitation` rows (tested with generated data).
- The CSV import is idempotent and reports invalid rows without a partial import.
- No admin endpoints exist on the public API.

## Dependencies
- F03, F04.

## Issues

### F05-1 Group and guest management commands
- Scope: CRUD for groups and guests, eligibility, link display and rotation (extends F03-4).
- Done when: CLI integration tests cover each command.

### F05-2 CSV import
- Scope: `admin import guests.csv` with a header format, validation and a single transaction.
- Done when: a valid file imports, re-importing changes nothing, and an invalid row rolls back with a report.
- Dependencies: F05-1.

### F05-3 Response listing, filters, summary and corrections
- Scope: `admin responses [--event] [--status]`, `admin summary`, `admin rsvp set`, dietary view.
- Done when: a property test checks that the summary matches the row counts, and a pending vs declined vs not-invited test passes.
