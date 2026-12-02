import { describe, expect, it } from 'vitest';
import { wedding } from './wedding.ts';

describe('wedding content', () => {
	it('uses the backend event IDs', () => {
		expect([wedding.day1.id, wedding.day2.id]).toEqual(['day1', 'day2']);
	});

	it('has valid ISO dates where known, with day 2 after day 1', () => {
		const dates = [wedding.day1.date, wedding.day2.date].flatMap((d) =>
			d.status === 'tbc' ? [] : [d.value]
		);
		for (const date of dates) expect(date).toMatch(/^\d{4}-\d{2}-\d{2}$/);
		if (dates.length === 2) expect(dates[0] < dates[1]).toBe(true);
	});

	it('uses https map links', () => {
		for (const day of [wedding.day1, wedding.day2]) {
			if (day.venue.status !== 'tbc' && day.venue.value.mapUrl.status !== 'tbc') {
				expect(day.venue.value.mapUrl.value).toMatch(/^https:\/\//);
			}
		}
	});
});
