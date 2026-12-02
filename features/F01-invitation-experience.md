# F01: Invitation experience

## Goal
A coherent, mobile-first invitation in the warm romantic stationery style. It reads as one stationery collection and is easy to fill with real content later.

## Requirements
- Sections in order: cover, welcome letter, Day 1 card, Zakopane postcard, practical details, RSVP reply card, closing.
- Design tokens from spec §3 (palette, Lora / Alegreya, type scale). The script font is decorative only and has a Cyrillic fallback.
- Content comes from version-controlled files and is not hard-coded in components. Placeholders are clearly marked "to be confirmed".
- Unobtrusive navigation to the program and the RSVP.
- Accessibility: keyboard use, visible focus, AA contrast, alt text, `prefers-reduced-motion`. Decorative art never covers text or controls.
- Desktop shows a comfortable reading column, not a stretched mobile layout.

## Done when
- At 360 px and 1280 px widths, every section renders without overlap, and the axe check reports no serious violations.
- Swapping in content needs no component changes.
- Navigation reaches the program and the RSVP by keyboard.

## Dependencies
- F00.

## Issues

### F01-1 Design tokens, fonts and base stationery layout
- Scope: CSS custom properties for colour, type and spacing. Self-hosted Lora, Alegreya and a script font, subset for Latin Extended and Cyrillic. Paper background, fine rules and focus styles.
- Done when: a token preview page renders Norwegian, Polish and Russian sample text in every font with no fallback glyphs, and contrast passes.

### F01-2 Content model and placeholder content
- Scope: typed content schema for the sections and events (stable event IDs `day1`, `day2`), with a "to be confirmed" flag. Placeholder content files.
- Done when: the schema rejects invalid content at build time, and the placeholders load.

### F01-3 Invitation sections and navigation
- Scope: cover, letter, practical-details shell, RSVP placeholder slot and closing, built as stationery pieces. A sticky or minimal nav with "Program" and "RSVP" links.
- Done when: the Playwright tests at mobile and desktop widths pass the conditions in Done when above.
- Dependencies: F01-1, F01-2.
