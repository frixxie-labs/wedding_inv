import type { Locale } from './locales';
import { localeTags } from './locales';
import { en, type Messages } from './messages/en';
import { nb } from './messages/nb';
import { ru } from './messages/ru';

export * from './locales';
export type { Messages };

export const messages: Record<Locale, Messages> = { en, nb, ru };

/** Text in every supported language; content files use this so none can be missing. */
export type Localized = Record<Locale, string>;

export function format(template: string, values: Record<string, string>): string {
	return template.replace(/\{(\w+)\}/g, (match, key: string) => values[key] ?? match);
}

const warsaw = 'Europe/Warsaw';

export function formatDate(locale: Locale, isoDate: string): string {
	return new Intl.DateTimeFormat(localeTags[locale], {
		dateStyle: 'full',
		timeZone: 'UTC'
	}).format(new Date(`${isoDate}T00:00:00Z`));
}

export function formatDateTime(locale: Locale, instant: string): string {
	return new Intl.DateTimeFormat(localeTags[locale], {
		dateStyle: 'long',
		timeStyle: 'short',
		timeZone: warsaw
	}).format(new Date(instant));
}

/** Joins names as "A, B and C" in the locale's style. */
export function formatList(locale: Locale, items: string[]): string {
	return new Intl.ListFormat(localeTags[locale], { type: 'conjunction' }).format(items);
}
