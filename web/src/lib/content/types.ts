import type { Localized } from '#lib/i18n/index.ts';

/**
 * A piece of wedding information and how settled it is. Provisional and
 * unknown details are always shown to guests as "to be confirmed".
 */
export type Detail<T> =
	| { readonly status: 'confirmed'; readonly value: T }
	| { readonly status: 'provisional'; readonly value: T }
	| { readonly status: 'tbc' };

export const confirmed = <T>(value: T): Detail<T> => ({ status: 'confirmed', value });
export const provisional = <T>(value: T): Detail<T> => ({ status: 'provisional', value });
export const tbc: Detail<never> = { status: 'tbc' };

export type TimelineItem = {
	readonly time: Detail<string>;
	readonly title: Localized;
	readonly description?: Localized;
};

export type Place = {
	readonly name: Localized;
	readonly address: Detail<string>;
	readonly mapUrl: Detail<string>;
};

/** Stable IDs shared with the backend's `event` table. */
export type EventId = 'day1' | 'day2';

export type WeddingDay = {
	readonly id: EventId;
	/** ISO date (YYYY-MM-DD). */
	readonly date: Detail<string>;
	readonly title: Localized;
	readonly description: Localized;
	readonly venue: Detail<Place>;
	readonly timeline: readonly TimelineItem[];
};

export type Excursion = WeddingDay & {
	readonly meetingPoint: Detail<Localized>;
	readonly transport: Detail<Localized>;
	readonly bring: Detail<Localized>;
	readonly costs: Detail<Localized>;
	readonly return: Detail<Localized>;
};

export type InfoItem = { readonly title: Localized; readonly body: Detail<Localized> };

export type WeddingContent = {
	readonly couple: Detail<string>;
	readonly letter: Detail<Localized>;
	readonly day1: WeddingDay;
	readonly day2: Excursion;
	readonly details: readonly InfoItem[];
	readonly closing: Detail<string>;
};
