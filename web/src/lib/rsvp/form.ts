import {
	attendanceOf,
	isAnswer,
	type Guest,
	type Invitation,
	type LocalDateTime,
	type Submission
} from './types.ts';

export const MAX_TEXT_CHARS = 500;

export const fieldName = {
	answer: (guestId: number, eventId: string) => `guest-${guestId}-${eventId}`,
	dietary: (guestId: number) => `guest-${guestId}-dietary`,
	note: 'note',
	arrival: 'arrival',
	departure: 'departure'
};

/** Events the guest is invited to and can still answer. */
export function openEvents(invitation: Invitation, guest: Guest): string[] {
	return invitation.events
		.filter((e) => e.open && attendanceOf(guest, e.id) !== undefined)
		.map((e) => e.id);
}

/** Whether anyone in the invitation can still change their answers. */
export function anyOpen(invitation: Invitation): boolean {
	return invitation.guests.some((g) => openEvents(invitation, g).length > 0);
}

function text(form: FormData, name: string): string {
	const value = form.get(name);
	return typeof value === 'string' ? value.trim() : '';
}

function localDateTime(form: FormData, name: string): LocalDateTime | null {
	const value = text(form, name);
	return /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/.test(value) ? value : null;
}

/**
 * Builds the API submission from the reply-card form. Only open events the
 * guest is invited to are read; guests with nothing open are left out, and
 * the invitation's greeting and stay are left out once nothing is open, so
 * the server never sees changes it would reject for the deadline.
 */
export function submissionFromForm(form: FormData, invitation: Invitation): Submission {
	const guests = invitation.guests.flatMap((guest) => {
		const open = openEvents(invitation, guest);
		if (open.length === 0) return [];
		const responses = open.flatMap((eventId) => {
			const value = form.get(fieldName.answer(guest.id, eventId));
			return isAnswer(value) ? [{ event_id: eventId, attendance: value }] : [];
		});
		return [{ guest_id: guest.id, dietary: text(form, fieldName.dietary(guest.id)), responses }];
	});
	if (!anyOpen(invitation)) return { guests };

	return {
		guests,
		stay: {
			arrival: localDateTime(form, fieldName.arrival),
			departure: localDateTime(form, fieldName.departure)
		},
		note: text(form, fieldName.note)
	};
}
