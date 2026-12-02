# F04: RSVP collection

## Goal
Each eligible guest can answer attending or declined separately for each event, add dietary needs and a note, and change their response later.

## Requirements
- Attendance per guest and event: `pending | attending | declined`. Declining one day never changes the other.
- Only eligible guest/event pairs in the token's group can be submitted. Anything else is rejected on the server.
- Submissions are transactional upserts, so a repeat submission updates instead of duplicating, and a partial failure changes nothing.
- The deadline is per-event configuration and currently unset (TBD). With no deadline, editing is open. After a deadline, edits are rejected unless the CLI reopens them.
- Typed errors (not eligible, deadline passed, validation) map to clear localized messages.
- A progressively enhanced form (works without JS) with accessible validation and a confirmation summary.
- Dietary details are never logged.

## Done when
- A mixed household (one guest attends Day 1 only, another declines both, a third leaves Day 2 pending) saves and reloads correctly.
- Resubmitting updates the rows in place.
- Submitting for a guest or event outside the group fails, and nothing is written.
- Deadline tests: unset means open; passed means rejected; reopened means open.

## Dependencies
- F03.

## Issues

### F04-1 RSVP domain rules
- Scope: `rsvp` module with an `Attendance` enum, a submission type parsed into validated per-guest/event changes, and a pure deadline check. Property tests: the result is independent of the order of changes, a guest's decision for one event never affects another event, and submitting the same RSVP twice gives the same result.
- Done when: the unit and property tests pass.

### F04-2 RSVP API endpoint
- Scope: `PUT /api/invitations/{token}/rsvp` with transactional upserts, eligibility checks against the DB, and typed error responses.
- Done when: the integration tests for the conditions in Done when pass.
- Dependencies: F04-1, F03-3.

### F04-3 RSVP reply-card form
- Scope: a SvelteKit form action with per-guest/per-day choices, dietary needs and a note, prefilled with the current answers, a confirmation view, and works without JS.
- Done when: Playwright tests cover the mixed household, editing, and a server error message, at mobile width with JS on and off.
- Dependencies: F04-2, F03-5.

### F04-4 CLI: set deadline and reopen
- Scope: `admin event set-deadline`, `admin rsvp reopen --group`.
- Done when: an integration test shows edits allowed and rejected according to the deadline and reopen state.
- Dependencies: F04-2.
