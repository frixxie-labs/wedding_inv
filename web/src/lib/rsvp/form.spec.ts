import { describe, expect, it } from 'vitest';
import fc from 'fast-check';
import { fieldName, openEvents, submissionFromForm } from './form.ts';
import type { Answer, Attendance, Guest, Invitation } from './types.ts';

const eventIds = ['day1', 'day2'];

const invitationArb: fc.Arbitrary<Invitation> = fc
	.record({
		open: fc.record({ day1: fc.boolean(), day2: fc.boolean() }),
		guests: fc.uniqueArray(
			fc.record({
				id: fc.integer({ min: 1, max: 10_000 }),
				name: fc.string({ minLength: 1 }),
				invited: fc.subarray(eventIds, { minLength: 1 }),
				attendance: fc.constantFrom<Attendance>('pending', 'attending', 'declined')
			}),
			{ selector: (g) => g.id, minLength: 1, maxLength: 4 }
		)
	})
	.map(({ open, guests }) => ({
		events: eventIds.map((id) => ({
			id,
			starts_on: '2027-06-11',
			rsvp_deadline: null,
			open: open[id as 'day1']
		})),
		guests: guests.map((g): Guest => ({
			id: g.id,
			name: g.name,
			dietary: '',
			responses: g.invited.map((event_id) => ({ event_id, attendance: g.attendance }))
		})),
		stay: { arrival: null, departure: null },
		note: ''
	}));

const choicesArb = (invitation: Invitation) =>
	fc.tuple(
		...invitation.guests.map(() =>
			fc.record({
				answers: fc.tuple(
					...eventIds.map(() =>
						fc.constantFrom<Answer | undefined>('attending', 'declined', undefined)
					)
				),
				dietary: fc.string({ maxLength: 20 })
			})
		)
	);

describe('submissionFromForm', () => {
	it('reads exactly the open, invited, answered events and trimmed texts', () => {
		fc.assert(
			fc.property(
				invitationArb.chain((inv) => fc.tuple(fc.constant(inv), choicesArb(inv))),
				([invitation, choices]) => {
					const form = new FormData();
					invitation.guests.forEach((guest, i) => {
						eventIds.forEach((eventId, j) => {
							const answer = choices[i].answers[j];
							if (answer) form.set(fieldName.answer(guest.id, eventId), answer);
						});
						form.set(fieldName.dietary(guest.id), choices[i].dietary);
					});

					const submission = submissionFromForm(form, invitation);

					const expected = invitation.guests.flatMap((guest, i) => {
						const open = openEvents(invitation, guest);
						if (open.length === 0) return [];
						return [
							{
								guest_id: guest.id,
								dietary: choices[i].dietary.trim(),
								responses: eventIds.flatMap((eventId, j) => {
									const answer = choices[i].answers[j];
									return open.includes(eventId) && answer
										? [{ event_id: eventId, attendance: answer }]
										: [];
								})
							}
						];
					});
					expect(submission.guests).toEqual(expected);
				}
			)
		);
	});

	it('ignores values that are not valid answers', () => {
		const invitation: Invitation = {
			events: [{ id: 'day1', starts_on: '2027-06-11', rsvp_deadline: null, open: true }],
			guests: [
				{
					id: 1,
					name: 'Ola',
					dietary: '',
					responses: [{ event_id: 'day1', attendance: 'pending' }]
				}
			],
			stay: { arrival: null, departure: null },
			note: ''
		};
		const form = new FormData();
		form.set(fieldName.answer(1, 'day1'), 'pending');

		expect(submissionFromForm(form, invitation).guests[0].responses).toEqual([]);
	});

	it('never answers for an event the guest is not invited to', () => {
		const invitation: Invitation = {
			events: [
				{ id: 'day1', starts_on: '2027-06-11', rsvp_deadline: null, open: true },
				{ id: 'day2', starts_on: '2027-06-12', rsvp_deadline: null, open: true }
			],
			guests: [
				{
					id: 1,
					name: 'Per',
					dietary: '',
					responses: [{ event_id: 'day1', attendance: 'pending' }]
				}
			],
			stay: { arrival: null, departure: null },
			note: ''
		};
		const form = new FormData();
		form.set(fieldName.answer(1, 'day2'), 'attending');

		expect(submissionFromForm(form, invitation).guests[0].responses).toEqual([]);
	});
});

describe('submissionFromForm for the whole invitation', () => {
	const invitation = (open: boolean): Invitation => ({
		events: [{ id: 'day1', starts_on: '2027-06-11', rsvp_deadline: null, open }],
		guests: [
			{
				id: 1,
				name: 'Ola',
				dietary: '',
				responses: [{ event_id: 'day1', attendance: 'pending' }]
			}
		],
		stay: { arrival: null, departure: null },
		note: ''
	});

	it('reads the trimmed greeting and the arrival and departure', () => {
		const form = new FormData();
		form.set(fieldName.note, '  Gratulerer! ');
		form.set(fieldName.arrival, '2027-06-10T14:30');
		form.set(fieldName.departure, '2027-06-13T09:15');

		const submission = submissionFromForm(form, invitation(true));

		expect(submission.note).toBe('Gratulerer!');
		expect(submission.stay).toEqual({
			arrival: '2027-06-10T14:30',
			departure: '2027-06-13T09:15'
		});
	});

	it.each(['', '   ', 'tomorrow', '2027-06-10'])('treats %j as an unknown time', (value) => {
		const form = new FormData();
		form.set(fieldName.arrival, value);

		expect(submissionFromForm(form, invitation(true)).stay?.arrival).toBeNull();
	});

	it('leaves the greeting and stay unchanged when every event is closed', () => {
		const form = new FormData();
		form.set(fieldName.note, 'Hei');
		form.set(fieldName.arrival, '2027-06-10T14:30');

		const submission = submissionFromForm(form, invitation(false));

		expect(submission.note).toBeUndefined();
		expect(submission.stay).toBeUndefined();
	});
});

describe('openEvents', () => {
	it('lists only invited events that are open', () => {
		fc.assert(
			fc.property(invitationArb, (invitation) => {
				for (const guest of invitation.guests) {
					for (const id of openEvents(invitation, guest)) {
						expect(invitation.events.find((e) => e.id === id)?.open).toBe(true);
						expect(guest.responses.some((r) => r.event_id === id)).toBe(true);
					}
				}
			})
		);
	});
});
