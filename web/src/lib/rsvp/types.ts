/** Shapes of the Rust API's guest endpoints (`/api/invitations/{token}`). */

export const answers = ['attending', 'declined'] as const;
export type Answer = (typeof answers)[number];
export type Attendance = 'pending' | Answer;

export type GuestResponse = { readonly event_id: string; readonly attendance: Attendance };

export type Guest = {
	readonly id: number;
	readonly name: string;
	readonly dietary: string;
	readonly responses: readonly GuestResponse[];
};

export type InvitedEvent = {
	readonly id: string;
	readonly starts_on: string;
	readonly rsvp_deadline: string | null;
	readonly open: boolean;
};

/** A local Kraków date and time, `YYYY-MM-DDTHH:MM` (as from `datetime-local`). */
export type LocalDateTime = string;

export type Stay = {
	readonly arrival: LocalDateTime | null;
	readonly departure: LocalDateTime | null;
};

export type Invitation = {
	readonly guests: readonly Guest[];
	readonly events: readonly InvitedEvent[];
	readonly stay: Stay;
	/** A greeting to the couple from the whole invitation. */
	readonly note: string;
};

export type Submission = {
	guests: {
		guest_id: number;
		dietary: string;
		responses: { event_id: string; attendance: Answer }[];
	}[];
	/** Omitted to leave the saved value unchanged. */
	stay?: Stay;
	note?: string;
};

export const apiErrors = [
	'not_found',
	'not_invited',
	'deadline_passed',
	'invalid',
	'internal',
	'unavailable'
] as const;
export type ApiErrorCode = (typeof apiErrors)[number];

export type ApiResult<T> = { ok: true; value: T } | { ok: false; error: ApiErrorCode };

export function isAnswer(value: unknown): value is Answer {
	return typeof value === 'string' && (answers as readonly string[]).includes(value);
}

export function attendanceOf(guest: Guest, eventId: string): Attendance | undefined {
	return guest.responses.find((r) => r.event_id === eventId)?.attendance;
}
