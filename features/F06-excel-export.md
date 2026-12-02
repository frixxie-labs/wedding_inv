# F06: Excel export

## Goal
One command produces an up-to-date `.xlsx` guest list the couple and venue can use.

## Requirements
- `admin export <path>.xlsx` reads the current database state.
- Sheets: Guests (one row per person, with attendance for both days, dietary needs and note), Day 1 (attending), Day 2 – Zakopane (attending), Summary (counts per event and status).
- User text is written as string cells. Values starting with `= + - @` must never become formulas.
- Unicode (Norwegian, Polish, Cyrillic) is preserved. Tokens and digests are never included.
- An option exports only the dietary list, for sharing with the venue.

## Done when
- The workbook opens in Excel and LibreOffice.
- The Summary matches `admin summary`.
- A round-trip test (write, then read back) confirms text cells, Unicode and the absence of formulas and tokens.

## Dependencies
- F05-3 (shared summary query).

## Issues

### F06-1 Workbook export command
- Scope: the `exports` module, which builds the sheet rows as pure functions over a snapshot, and a writer using an xlsx crate (needs dependency approval).
- Done when: the round-trip and summary-match tests pass. A sample file is opened manually in Excel.

### F06-2 Venue dietary export
- Scope: `admin export --dietary` with only names, the attending day and dietary needs.
- Done when: a test confirms that only these columns are present.
- Dependencies: F06-1.
