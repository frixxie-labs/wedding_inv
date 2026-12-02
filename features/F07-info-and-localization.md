# F07: Guest information and localization

## Goal
Practical information and the full invitation available in Norwegian, English and Russian, with consistent details across languages.

## Requirements
- A practical details card: dress code, accommodation, transport, gifts, contacts, FAQ, map links. Zakopane guidance is separate (meeting point, transport, baths, swimwear, costs, return). Every item can be marked "to be confirmed".
- i18n: locales `nb`, `en`, `ru`. All UI strings and prose are translated; event facts (dates, times, venues) are shared and not duplicated per language.
- Language selection via the URL or a cookie. It persists across navigation, the token route and RSVP submission. The default comes from `Accept-Language`, otherwise English.
- Dates and times formatted per locale (`Intl`) in Europe/Warsaw time.
- Server error messages are mapped to localized text.

## Done when
- A build-time check fails if any key is missing in any locale.
- Playwright: switch to Russian, open the token link, submit an RSVP, and the confirmation is still in Russian.
- Dates render correctly in all three locales.

## Dependencies
- F01-2. RSVP persistence relies on F04-3.

## Issues

### F07-1 i18n infrastructure and language switcher
- Scope: locale routing or cookie, a typed message catalog, a missing-key check, `lang` attribute, an accessible switcher.
- Done when: the missing-key check runs in CI, and the language persists across pages.

### F07-2 Practical details and Zakopane guidance content
- Scope: placeholder content in all three languages, rendered in the details card.
- Done when: it renders in every locale with "to be confirmed" markers.
- Dependencies: F07-1, F01-3.

### F07-3 Localized RSVP and errors
- Scope: RSVP labels, validation messages and confirmation in each locale; the locale is kept through the form action.
- Done when: the Russian RSVP Playwright test passes.
- Dependencies: F07-1, F04-3.
