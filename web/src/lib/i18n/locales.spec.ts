import { describe, expect, it } from 'vitest';
import fc from 'fast-check';
import { defaultLocale, isLocale, locales, localeFromTag, negotiateLocale } from './locales';

describe('negotiateLocale', () => {
	it.each([
		['nb-NO,nb;q=0.9,en;q=0.8', 'nb'],
		['no', 'nb'],
		['nn-NO', 'nb'],
		['ru-RU,ru;q=0.9', 'ru'],
		['de-DE,ru;q=0.5,en;q=0.7', 'en'],
		['de,fr', 'en'],
		['en;q=0, ru', 'ru'],
		['', 'en']
	])('%s → %s', (header, expected) => {
		expect(negotiateLocale(header)).toBe(expected);
	});

	it('always returns a supported locale', () => {
		fc.assert(
			fc.property(fc.string(), (header) => {
				expect(isLocale(negotiateLocale(header))).toBe(true);
			})
		);
	});

	it('picks a supported locale when it is the only listed language', () => {
		fc.assert(
			fc.property(
				fc.constantFrom(...locales),
				fc.constantFrom('', '-XX', ';q=0.4'),
				(l, suffix) => {
					expect(negotiateLocale(`${l}${suffix}`)).toBe(l);
				}
			)
		);
	});

	it('falls back for missing headers', () => {
		expect(negotiateLocale(null)).toBe(defaultLocale);
		expect(localeFromTag('xx')).toBeUndefined();
	});
});
