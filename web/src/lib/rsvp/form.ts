import { attendanceOf, isAnswer, type Guest, type Invitation, type Submission } from './types.ts';

export const MAX_TEXT_CHARS = 500;

export const fieldName = {
	answer: (guestId: number, eventId: string) => `guest-${guestId}-${eventId}`,
	dietary: (guestId: number) => `guest-${guestId}-dietary`,
	note: (guestId: number) => `guest-${guestId}-note`
};

/** Events the guest is invited to and can still answer. */
export function openEvents(invitation: Invitation, guest: Guest): string[] {
	return invitation.events
		.filter((e) => e.open && attendanceOf(guest, e.id) !== undefined)
		.map((e) => e.id);
}

function text(form: FormData, name: string): string {
	const value = form.get(name);
	return typeof value === 'string' ? value.trim() : '';
}

/**
 * Builds the API submission from the reply-card form. Only open events the
 * guest is invited to are read; guests with nothing open are left out, so
 * the server never sees changes it would reject for the deadline.
 */
export function submissionFromForm(form: FormData, invitation: Invitation): Submission {
	return {
		guests: invitation.guests.flatMap((guest) => {
			const open = openEvents(invitation, guest);
			if (open.length === 0) return [];
			const responses = open.flatMap((eventId) => {
				const value = form.get(fieldName.answer(guest.id, eventId));
				return isAnswer(value) ? [{ event_id: eventId, attendance: value }] : [];
			});
			return [
				{
					guest_id: guest.id,
					dietary: text(form, fieldName.dietary(guest.id)),
					note: text(form, fieldName.note(guest.id)),
					responses
				}
			];
		})
	};
}
