import { getContext, setContext } from 'svelte';
import { messages, type Locale, type Localized, type Messages } from './index.ts';

export type I18n = {
	readonly locale: Locale;
	readonly t: Messages;
	/** Picks the current language from localized content. */
	l(text: Localized): string;
};

const key = Symbol('i18n');

export function setI18n(locale: () => Locale): void {
	setContext<I18n>(key, {
		get locale() {
			return locale();
		},
		get t() {
			return messages[locale()];
		},
		l(text) {
			return text[locale()];
		}
	});
}

export function getI18n(): I18n {
	return getContext<I18n>(key);
}
