import type { Messages } from './en';

export const nb: Messages = {
	meta: { title: 'Bryllupsinvitasjon' },
	nav: {
		label: 'Deler av invitasjonen',
		program: 'Program',
		details: 'Praktisk',
		rsvp: 'Svar',
		language: 'Språk'
	},
	tbc: 'Kommer senere',
	provisional: 'ikke bekreftet',
	cover: {
		invite: 'Sammen med våre familier inviterer vi deg til å feire bryllupet vårt',
		where: 'Kraków'
	},
	letter: { heading: 'Kjære venner og familie' },
	program: {
		heading: 'Bryllupshelgen',
		attendance: 'Hver dag er en egen invitasjon, og du kan svare på hver av dem for seg.',
		timeline: 'Program',
		venue: 'Sted',
		directions: 'Veibeskrivelse',
		openMap: 'Åpne i kart'
	},
	day2: {
		itinerary: 'Dagsplan',
		meetingPoint: 'Oppmøtested',
		transport: 'Transport',
		baths: 'Termalbad',
		bring: 'Ta med',
		costs: 'Kostnader',
		return: 'Hjemreise'
	},
	details: { heading: 'Praktisk informasjon' },
	rsvp: {
		heading: 'Vennligst svar',
		deadline: 'Vennligst svar innen {date}.',
		noDeadline: 'Svarfristen kommer snart.',
		personalLink: 'Bruk den personlige lenken i invitasjonen din for å svare.',
		greeting: 'Kjære {names}',
		attending: 'Kommer med glede',
		declined: 'Kan dessverre ikke komme',
		dietary: 'Matbehov eller allergier',
		dietaryHint: 'La feltet stå tomt hvis du ikke har noen.',
		together: 'For dere alle',
		travel: 'Reisen deres (valgfritt)',
		arrival: 'Ankomst i Kraków',
		departure: 'Avreise fra Kraków',
		travelHint: 'Lokal tid i Kraków. Det hjelper oss å planlegge dagene rundt bryllupet.',
		note: 'En hilsen til oss (valgfritt)',
		closed: 'Svarfristen for denne dagen er ute. Ta kontakt med oss hvis noe har endret seg.',
		submit: 'Send svar',
		update: 'Oppdater svar',
		sending: 'Sender …',
		saved: 'Tusen takk! Svaret ditt er lagret. Du kan endre det her frem til svarfristen.',
		summary: 'Ditt svar',
		pending: 'Ikke svart ennå',
		errors: {
			not_found: 'Denne invitasjonslenken er ikke lenger gyldig. Ta kontakt med oss for en ny.',
			not_invited: 'Noe stemte ikke med invitasjonen din. Last inn siden på nytt og prøv igjen.',
			deadline_passed: 'Svarfristen er ute. Ta kontakt med oss hvis noe har endret seg.',
			invalid:
				'Sjekk svaret ditt. Tekstene kan være på høyst 500 tegn, og avreise kan ikke være før ankomst.',
			internal: 'Noe gikk galt hos oss. Prøv igjen om litt.',
			unavailable: 'Vi fikk ikke kontakt med serveren. Prøv igjen om litt.'
		}
	},
	invalidLink: {
		heading: 'Denne lenken fungerer ikke',
		body: 'Invitasjonslenken kan være ufullstendig eller erstattet. Sjekk lenken i invitasjonen din, eller ta kontakt for en ny.',
		home: 'Se invitasjonen'
	},
	closing: { signoff: 'Med kjærlig hilsen' }
};
