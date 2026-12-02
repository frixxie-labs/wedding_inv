export const locales = ['nb', 'en', 'ru'] as const;
export type Locale = (typeof locales)[number];
export const defaultLocale: Locale = 'en';
export const LOCALE_COOKIE = 'lang';

/** BCP 47 tags used for `Intl` formatting and the `lang` attribute. */
export const localeTags: Record<Locale, string> = {
	nb: 'nb-NO',
	en: 'en-GB',
	ru: 'ru-RU'
};

export const localeNames: Record<Locale, string> = {
	nb: 'Norsk',
	en: 'English',
	ru: 'Русский'
};

export function isLocale(value: unknown): value is Locale {
	return typeof value === 'string' && (locales as readonly string[]).includes(value);
}

/** Maps a language tag such as `nb-NO`, `no` or `ru` to a supported locale. */
export function localeFromTag(tag: string): Locale | undefined {
	const primary = tag.trim().toLowerCase().split('-')[0];
	if (primary === 'nb' || primary === 'no' || primary === 'nn') return 'nb';
	return isLocale(primary) ? primary : undefined;
}

/** Picks the best supported locale from an `Accept-Language` header. */
export function negotiateLocale(acceptLanguage: string | null): Locale {
	if (!acceptLanguage) return defaultLocale;
	const ranked = acceptLanguage
		.split(',')
		.map((part, index) => {
			const [tag, ...params] = part.split(';');
			const q = params.map((p) => p.trim()).find((p) => p.startsWith('q='));
			const quality = q ? Number(q.slice(2)) : 1;
			return { tag, quality: Number.isFinite(quality) ? quality : 0, index };
		})
		.filter((entry) => entry.quality > 0)
		.sort((a, b) => b.quality - a.quality || a.index - b.index);
	for (const { tag } of ranked) {
		const locale = localeFromTag(tag);
		if (locale) return locale;
	}
	return defaultLocale;
}
