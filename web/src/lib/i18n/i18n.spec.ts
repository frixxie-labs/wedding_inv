import { describe, expect, it } from 'vitest';
import { format, formatDate, formatDateTime, formatList, locales, messages } from '.';

function keys(value: unknown, prefix = ''): string[] {
	if (typeof value === 'string') return [prefix];
	return Object.entries(value as Record<string, unknown>).flatMap(([k, v]) =>
		keys(v, prefix ? `${prefix}.${k}` : k)
	);
}

describe('messages', () => {
	it('every locale has exactly the English keys, all non-empty', () => {
		const expected = keys(messages.en).sort();
		for (const locale of locales) {
			expect(keys(messages[locale]).sort()).toEqual(expected);
			for (const key of expected) {
				const text = key
					.split('.')
					.reduce<unknown>((v, k) => (v as Record<string, unknown>)[k], messages[locale]);
				expect(text, `${locale}.${key}`).not.toBe('');
			}
		}
	});

	it('every locale uses the same placeholders', () => {
		const placeholders = (s: string) => [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();
		for (const key of keys(messages.en)) {
			const get = (l: (typeof locales)[number]) =>
				key
					.split('.')
					.reduce<unknown>((v, k) => (v as Record<string, unknown>)[k], messages[l]) as string;
			for (const locale of locales) {
				expect(placeholders(get(locale)), `${locale}.${key}`).toEqual(placeholders(get('en')));
			}
		}
	});
});

describe('formatting', () => {
	it('fills placeholders and leaves unknown ones', () => {
		expect(format('Dear {names} {x}', { names: 'Ola' })).toBe('Dear Ola {x}');
	});

	it('formats dates per locale without shifting the day', () => {
		expect(formatDate('en', '2027-06-11')).toMatch(/^Friday,? 11 June 2027$/);
		expect(formatDate('nb', '2027-06-11')).toBe('fredag 11. juni 2027');
		expect(formatDate('ru', '2027-06-11')).toMatch(/^пятница, 11 июня 2027/);
	});

	it('shows deadlines in Kraków time', () => {
		expect(formatDateTime('en', '2027-04-30T21:59:00Z')).toBe('30 April 2027 at 23:59');
	});

	it('joins names naturally', () => {
		expect(formatList('en', ['Ola', 'Kari', 'Per'])).toBe('Ola, Kari and Per');
		expect(formatList('nb', ['Ola', 'Kari'])).toBe('Ola og Kari');
		expect(formatList('ru', ['Анна', 'Иван'])).toBe('Анна и Иван');
	});
});
