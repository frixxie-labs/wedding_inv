# F09: Arrival, departure and the invitation greeting

## Goal
The couple knows when each invitation group arrives in and leaves Kraków, so they can plan transport and the days around the wedding. Each invitation can send one greeting to the couple.

## Requirements
- Asked once per invitation group, not per guest.
- Two optional fields, arrival and departure, each a local Kraków date and time (no time zone).
- Departure cannot be before arrival.
- One optional greeting ("A greeting for us") per invitation, replacing the earlier per-guest note. Existing per-guest notes are merged into their group's greeting by the migration.
- Saved with the RSVP form. A submission without `stay` or `note` leaves the saved values unchanged.
- Can be changed while at least one of the group's events is open (deadline not passed, or reopened).
- Shown in `admin responses` and in the Guests sheet of `admin export` (repeated for each guest in the group).
- `admin group note <label> <text>` sets the greeting. In CSV imports the `note` column belongs to the group: rows may repeat it or leave it empty, but two different notes in one group are an error. Imports leave existing groups' notes unchanged.

## Done when
- Arrival, departure and the greeting save, reload and can be cleared.
- Departure before arrival is rejected with `invalid`, and nothing is written.
- Changes after every deadline has passed are rejected unless the group is reopened.
- The form works without JavaScript and in all three languages.

## Dependencies
- F04, F05, F06.
