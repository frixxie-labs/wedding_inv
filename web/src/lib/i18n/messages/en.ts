/** UI strings. Norwegian and Russian must provide every key (checked by the type system). */
export const en = {
	meta: { title: 'Wedding invitation' },
	nav: {
		label: 'Invitation sections',
		program: 'Program',
		details: 'Details',
		rsvp: 'RSVP',
		language: 'Language'
	},
	tbc: 'To be confirmed',
	provisional: 'to be confirmed',
	cover: {
		invite: 'Together with our families, we invite you to celebrate our wedding',
		where: 'Kraków'
	},
	letter: { heading: 'Dear friends and family' },
	program: {
		heading: 'The wedding weekend',
		attendance: 'Each day is a separate invitation. You can reply to each one on its own.',
		timeline: 'Timeline',
		venue: 'Venue',
		directions: 'Directions',
		openMap: 'Open in maps'
	},
	day2: {
		itinerary: 'Itinerary',
		meetingPoint: 'Meeting point',
		transport: 'Transport',
		baths: 'Thermal baths',
		bring: 'What to bring',
		costs: 'Costs and inclusions',
		return: 'Return'
	},
	details: { heading: 'Practical details' },
	rsvp: {
		heading: 'Kindly reply',
		deadline: 'Please reply by {date}.',
		noDeadline: 'The reply date will be announced soon.',
		personalLink: 'Please reply using the personal link in your invitation.',
		greeting: 'Dear {names}',
		attending: 'Joyfully accepts',
		declined: 'Regretfully declines',
		dietary: 'Dietary requirements or allergies',
		dietaryHint: 'Leave empty if none.',
		together: 'For all of you',
		travel: 'Your travel (optional)',
		arrival: 'Arrival in Kraków',
		departure: 'Departure from Kraków',
		travelHint: 'Local time in Kraków. It helps us plan the days around the wedding.',
		note: 'A greeting for us (optional)',
		closed: 'Replies for this day are closed. Please contact us if something has changed.',
		submit: 'Send reply',
		update: 'Update reply',
		sending: 'Sending…',
		saved: 'Thank you! Your reply has been saved. You can change it here until the reply date.',
		summary: 'Your reply',
		pending: 'No reply yet',
		errors: {
			not_found: 'This invitation link is no longer valid. Please contact us for a new one.',
			not_invited: 'Something did not match your invitation. Please reload the page and try again.',
			deadline_passed: 'The reply date has passed. Please contact us if something has changed.',
			invalid:
				'Please check your reply. Texts can be at most 500 characters, and departure cannot be before arrival.',
			internal: 'Something went wrong on our side. Please try again in a moment.',
			unavailable: 'We could not reach the server. Please try again in a moment.'
		}
	},
	invalidLink: {
		heading: 'This link does not work',
		body: 'The invitation link may be incomplete or replaced. Please check the link in your invitation, or contact us for a new one.',
		home: 'See the invitation'
	},
	closing: { signoff: 'With love' }
};

type Widen<T> = { [K in keyof T]: T[K] extends string ? string : Widen<T[K]> };
export type Messages = Widen<typeof en>;
