# Digital Wedding Invitation — Product & Design Specification

Status: Draft · Target: Wedding in June 2027 (year assumed) · Visual direction selected: warm, romantic stationery

## 1. Product vision

Create a personal, elegant digital wedding invitation that tells our story, communicates the plans for a wedding weekend in Kraków and Zakopane, and allows invited guests to RSVP. It should remain useful as a wedding program throughout the celebration and provide the couple with a reliable guest list and Excel export.

The guest experience is a digital wedding invitation, not a dashboard. The administrative experience is deliberately simple and functional.

### Objectives

- Give guests one authoritative place for wedding information.
- Communicate the two days independently, including optional attendance on the Zakopane excursion.
- Collect accurate attendance, dietary requirements and relevant guest information.
- Make the guest list accessible and exportable to Excel.
- Provide a polished, accessible experience on mobile devices without requiring accounts or an app installation.

### Event context

| | Day 1 | Day 2 |
|---|---|---|
| Date | Friday, 11 June 2027 | Saturday, 12 June 2027 |
| Event | Wedding reception and party | Zakopane excursion and thermal baths |
| Location | Hotel Kossak rooftop restaurant, Kraków, Poland | Zakopane area, Poland; thermal bath venue to be confirmed |
| Program | Reception and party; exact schedule to be confirmed | Relaxed day trip centred on thermal baths; exact itinerary to be confirmed |

The year and consecutive second day are assumptions. The Zakopane excursion is confirmed as the concept for Day 2, with thermal baths as its main activity. The specific baths, transport arrangements, timings, costs, RSVP deadline and attendance eligibility remain to be agreed.

## 2. Users and journeys

**Guests:** Open their invitation link → read the invitation → explore both days and practical information → RSVP for each invited person and day → receive confirmation → return to review or amend their response.

**Couple:** Create invitation groups → distribute private links → monitor responses → review dietary requirements and attendance per day → export the latest guest list.

An invitation group represents one person, a couple, or a household. Responses belong to individual guests, even when one person submits the form for the whole group.

## 3. Experience and visual design

### Design concept: Warm, romantic stationery (selected direction)

The couple has selected the warm, romantic stationery aesthetic as the primary visual direction. The invitation should feel like a beautifully crafted personal letter on ivory paper, with delicate pastel florals, intimate typography and thoughtful illustrations. Prefer the warmth of traditional printed wedding stationery over luxury fashion editorial, glossy digital effects or a conventional application interface.

Design language:

- Warm ivory paper with a barely visible grain; set on a dusty-rose backdrop, with blush, soft sage and white floral accents inspired by the wedding decorations.
- Soft watercolor botanical illustrations, delicate stems, ribbons, fine borders and occasional scalloped or gently irregular paper edges. Keep ornamentation around content rather than behind legible text.
- Personal, book-like serif typography with restrained handwritten accents; sentence case and comfortable spacing instead of dramatic uppercase titles.
- A continuous, mobile-first composition resembling a sequence of stationery pieces: invitation cover, personal letter, program cards, venue postcard, excursion postcard, RSVP reply card and closing signature.
- Use authentic couple and venue photography selectively, as a printed photograph or postcard framed by the paper layout rather than as a dominant full-screen editorial treatment.
- Both days belong to the same stationery collection. Day 1 uses blush florals and romantic details; Day 2 uses soft sage accents with soft watercolor mountain and water motifs, evoking a handwritten travel postcard from the Tatras. Do not introduce a separate outdoor-adventure brand.

Draw on the supplied references for their vertical storytelling, traditional stationery details, visual timelines and personal line illustrations, but use the selected pastel stationery direction rather than copying their deep olive, burgundy or high-fashion styling.

Palette (selected; tokens in `web/src/app.css`). Inspired by printed stationery: one ivory paper surface, a dark ink for text, pastels only as panels and hairlines. Text colours meet WCAG AA on paper and the pastel panels, but not on the rose backdrop, so text outside the paper uses Ink.

| Token | Hex | Use |
|---|---|---|
| Backdrop | #E6BFB8 | Dusty-rose page background behind the paper |
| Paper | #FBF7EF | Main surface for the invitation |
| Cream | #F7F1E6 | Alternate panels, form fields |
| Blush | #F5E3DD | Day 1 and letter panels |
| Rose line | #D4A296 | Hairlines and underlines on blush |
| Rose ink | #8A4A52 | Names, headings, script accents |
| Sage mist | #E6ECE5 | Practical-details panels |
| Sage line | #B3C4B3 | Hairlines on sage panels |
| Sage ink | #4D6A5C | Links, primary actions, small capitals |
| Ink | #2C3229 | Body copy and controls |
| Ink soft | #5A6156 | Secondary text, 'to be confirmed' notes |
| Rule | #DCDCCB | Fine dividers |

Typography: prefer warm, rounded, bookish serif letterforms over sharp high-contrast fashion typography or all-caps headlines. Use the following proposed type system:

| Role | Font | Treatment |
|---|---|---|
| Main headings and names | Lora | Medium weight or italic, sentence case; warm and intimate |
| Body text and personal messages | Alegreya | Regular weight, comfortable line spacing and short paragraphs |
| Forms, labels and practical details | Lora | Regular or medium weight; clear and consistent with the invitation |
| Decorative accents | Parisienne or equivalent (provisional) | Small sign-offs, initials or brief romantic phrases only; never essential information |

Both serif families are proposed for their welcoming, literary character. Use approximately 32–44 px main headings, 24–32 px section headings and 17–19 px body text on mobile; keep form controls at least 16 px. Prefer relaxed line heights (around 1.5–1.7 for body copy), natural sentence case, and modest letter spacing. Use italic serif text for romantic emphasis rather than relying on a script font. Verify the chosen font files cover Norwegian, Polish and any selected Cyrillic languages, and check contrast and readability on mobile.

Use generous whitespace, fine rules, soft paper textures, authentic photography and botanical line art. Let ivory paper remain the dominant surface, on a dusty-rose backdrop, with blush and soft sage as subtle accents. Controls should be recognizable and accessible: thin borders, clear labels, understated buttons and visible focus. Avoid dashboard cards in the guest experience, heavy shadows, excessive animation, compulsory envelope animations and autoplay music. Mobile is the primary layout; desktop should resemble an open stationery collection with a comfortable reading column rather than a stretched mobile page. The administrative experience remains functional and need not use decorative stationery styling.

### Invitation structure

1. Cover — classic invitation card with names, wedding date, Kraków and a delicate floral composition.
2. Welcome — personal letter and optional short story, with a framed photograph if desired.
3. Wedding day — stationery-inspired program card with venue, reception and party timeline, navigation link.
4. A day in Zakopane — illustrated travel postcard with a relaxed excursion centred on thermal baths, itinerary, meeting point, transport and packing guidance once confirmed, and optional attendance where applicable.
5. Practical details — a simple details card with dress code if applicable, accommodation, transport, gifts, contacts and FAQ.
6. RSVP — reply-card-inspired form with deadline, invited guests, attendance, dietary needs and confirmation.
7. Closing — handwritten-style personal sign-off, small floral detail and optional countdown elsewhere on the page.

The day programs must be easy to locate on the wedding weekend. Provide unobtrusive navigation directly to the program and RSVP. Use real event details and photographs once available, not invented final content.

## 4. Feature scope

| ID | Feature | Priority |
|---|---|---|
| F01 | Invitation experience | P0 |
| F02 | Two-day wedding program | P0 |
| F03 | Personalized guest invitations | P0 |
| F04 | RSVP collection | P0 |
| F05 | Guest management | P0 |
| F06 | Excel export | P0 |
| F07 | Guest information and localization | P0 core / P1 additional languages |
| F08 | Decorative enhancements | P1 |

P0 = minimum lovable product (MLP); P1 = optional enhancements.

### F01 — Invitation experience

Deliver a coherent, responsive invitation with the selected warm, romantic stationery visual identity. Guests can read the content without signing in, use the navigation and reach RSVP easily. Acceptance: the experience works at mobile and desktop widths, text and controls are accessible, placeholder wedding content can be replaced without redesigning the application, and the cover, program, Zakopane postcard and RSVP reply card clearly feel like one stationery collection. Decorative artwork does not obstruct content or controls.

### F02 — Two-day wedding program

Present each day separately with its date, venue, description, timeline and relevant instructions. Attendance expectations must be clear. Day 1 covers the Kraków reception and party. Day 2 covers the Zakopane excursion, with thermal baths as the main activity. Support a flexible excursion itinerary (departure, thermal baths, optional activities and return), with meeting point, transport arrangements, estimated travel/return times, bath venue and what to bring shown once confirmed. Acceptance: a guest can distinguish the two days, find the Day 2 itinerary and travel instructions when available, locate venue directions, and access updated schedules without submitting another RSVP. Do not present provisional excursions or transport as confirmed.

### F03 — Personalized guest invitations

Create one opaque, unguessable private link per invitation group. Predefine invited guests and event eligibility; do not allow arbitrary additional guests by default. Acceptance: a link exposes only the assigned group's RSVP data, invalid or revoked links fail safely, and links can be redistributed or replaced by the couple.

### F04 — RSVP collection

Record an independent response per eligible guest and event: pending, attending or declined. Collect dietary restrictions/allergies and an optional note; request meal choices only if the venue needs them. Guests can review and edit responses until the deadline, unless the couple explicitly reopens them. Acceptance: mixed household attendance is supported, attendance is saved transactionally, repeat submissions update rather than duplicate responses, and success/failure is communicated clearly. Declining one day must not implicitly decline the other.

### F05 — Guest management

Provide a protected administrative area to create/edit guests and invitation groups, copy invitation links, view responses, filter by event and response status, inspect dietary requirements and correct records when necessary. Acceptance: counts reconcile with individual event responses, pending guests are distinct from declined guests, and administrative actions are not accessible to guests.

### F06 — Excel export

Generate a downloadable .xlsx workbook from the current database state. Suggested sheets: Guests (one row per person with attendance for both days and dietary notes), Day 1 (confirmed attendees), Day 2 — Zakopane (confirmed attendees for excursion planning), and Summary (counts per event and status). Acceptance: workbook opens in Excel, preserves international characters, matches administrative totals, and exports user-entered text as text rather than spreadsheet formulas. Exclude invitation tokens and unnecessary personal data.

### F07 — Guest information and localization

Provide practical information, maps/direction links, contacts and relevant dress-code guidance. Include separate excursion guidance for Zakopane: meeting point, transport, thermal bath location, what to bring (e.g. swimwear), costs or inclusions and return arrangements once agreed. Keep content localization-ready; English, Norwegian and Russian are proposed, not confirmed. Acceptance: wedding details and RSVP remain consistent across enabled languages; chosen language persists when navigating and submitting the form. No CMS is needed initially; version-controlled content is sufficient.

### F08 — Decorative enhancements (optional)

Add a countdown, personal photo gallery, stationery-inspired illustrations or subtle scroll transitions if they enhance the invitation. Acceptance: no enhancement blocks navigation, RSVP, reduced-motion settings or basic use on a slow connection.

## 5. Technical design

- Frontend: SvelteKit with TypeScript, server rendering where useful, responsive CSS and progressively enhanced forms.
- Backend: Rust with Axum and SQLx; the backend owns business rules, authorization, validation, database operations and exports.
- Persistence: PostgreSQL with versioned migrations, constraints and transactions.
- Deployment: one public origin routes `/api/*` to Rust and other requests to SvelteKit; separate deployable services, no need for distributed architecture or a queue.
- Admin authentication: use an established authentication solution or a trusted identity-aware proxy with verified identity and backend authorization; no guest accounts.
- Content: keep invitation prose, timelines and translations version-controlled initially, with stable event IDs shared with backend records.

### Conceptual domain model

- InvitationGroup: label, private token digest, revocation state.
- Guest: name, invitation group, dietary requirements and optional note.
- Event: stable identifier, date/time, venue and response deadline.
- EventInvitation: guest + event eligibility; independent attendance state and response timestamp.

Relationships: one group has many guests; each guest may be invited to one or both events; each eligible guest/event pair has exactly one attendance state. An absent event invitation is not the same as a pending response. Enforce uniqueness for guest/event pairs. Validate group membership, event eligibility and deadlines on the server.

Suggested Rust modules: `invitations`, `rsvp`, `guests`, `events`, `exports`; shared infrastructure only where genuinely cross-cutting. Use explicit domain types for attendance and eligibility, typed errors for expected failures, and feature-oriented SvelteKit routes/components. Keep pure business rules testable independently of HTTP and SQL.

## 6. Cross-cutting requirements

- Privacy: no public guest list; restrict all guest-specific records to authorized invitation groups and administrators. Store token digests, avoid logging tokens or dietary details, use HTTPS, noindex and a restrictive referrer policy. Rate-limit sensitive endpoints.
- Data: collect only needed information, establish a deletion/retention plan after the wedding, and share only necessary dietary information with the venue. Treat exports as private.
- Reliability: database backups and a tested restore, transactional RSVP changes, persistent data across deployments, and a pre-wedding end-to-end rehearsal.
- Accessibility: keyboard navigation, labelled controls, visible focus, readable contrast, meaningful alt text, reduced motion, localized dates and accessible validation.
- Testing: unit and property-based tests for domain invariants, integration tests against PostgreSQL for authorization and RSVP updates, and browser tests for guest/admin workflows and mobile layouts.

## 7. Delivery and exclusions

Suggested order: establish design and public invitation shell (F01/F02/F07 core); implement invitation and RSVP end-to-end (F03/F04); add admin and exports (F05/F06); finalize visual polish, content and localization (F07/F08).

MLP is complete when a real guest can open their invitation, understand both days, submit or revise their RSVP, and the couple can see the correct response and export it. Validate with representative phones, mixed household attendance, dietary notes, invalid links and Excel.

Out of scope initially: seating planner, payments, guest accounts, CMS, automated messaging, live chat, photo uploads, general-purpose multi-wedding SaaS and native apps.

## 8. Open product decisions

- Confirm 2027 and the date of the Zakopane excursion; select the thermal bath venue and confirm the itinerary, transport, meeting point, costs/inclusions and return arrangements.
- Confirm supported languages, final text and couple names.
- Decide RSVP deadline, guest editing policy and who may attend each event.
- Confirm dietary and meal-selection requirements with the restaurant; define plus-one rules.
- Choose final illustrations, photography, font files and precise palette shades within the selected warm romantic stationery direction; confirm dress code, gifts, transport and accommodation details.
- Select hosting, domain and administrative authentication.

## 9. Feature planning convention

Product → Feature → Issues/Tasks. Each feature should be a guest or administrative capability with an observable outcome. Each issue should have a short objective, scope and testable acceptance criteria. Create implementation tasks only when starting the feature; avoid a speculative backlog of component-level tasks.
