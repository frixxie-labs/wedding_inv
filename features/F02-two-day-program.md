# F02: Two-day wedding program

## Goal
Guests can tell Day 1 (Kraków reception) and Day 2 (Zakopane thermal-bath excursion) apart, and can find the timelines, venues and travel guidance at any time, including during the wedding weekend.

## Requirements
- Each day shows its date, venue, description, timeline and instructions. Day 1 has blush styling; Day 2 has a powder-blue postcard with mountain and water motifs.
- The Day 2 itinerary is flexible: departure, baths, optional activities and return, plus meeting point, transport, bath venue and what to bring.
- Provisional items are visibly marked "to be confirmed" and never look confirmed.
- Map and direction links. A deep link to the program (for example `#program`).
- The program can be read without a token and without submitting an RSVP.

## Done when
- A guest can find each day's timeline and directions from the top of the page in one tap.
- Unconfirmed fields render as "to be confirmed".
- Updating the content files updates the program without an RSVP.

## Dependencies
- F01-2, F01-3.

## Issues

### F02-1 Day 1 program card
- Scope: venue (Hotel Kossak rooftop), timeline component, directions link.
- Done when: renders from content, and a test covers a confirmed and a provisional timeline item.

### F02-2 Day 2 Zakopane postcard and itinerary
- Scope: postcard styling, itinerary steps, logistics block (meeting point, transport, baths, packing, costs, return), each item able to be provisional.
- Done when: renders from content, provisional items are marked, and it is reachable via the program deep link.
- Dependencies: F02-1 (shares the timeline component).
