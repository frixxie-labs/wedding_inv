import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

test('invitation renders with privacy headers', async ({ page }) => {
	const response = await page.goto('/');

	await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
	expect(response?.headers()['x-robots-tag']).toBe('noindex, nofollow');
	expect(response?.headers()['referrer-policy']).toBe('same-origin');
	await expect(page.getByText('Please reply using the personal link')).toBeVisible();
});

for (const { locale, heading, opening, provisional, tbc } of [
	{
		locale: 'en',
		heading: 'Dear friends and family',
		opening: 'we are getting married!',
		provisional: 'to be confirmed',
		tbc: 'To be confirmed'
	},
	{
		locale: 'nb',
		heading: 'Kjære venner og familie',
		opening: 'vi skal gifte oss!',
		provisional: 'ikke bekreftet',
		tbc: 'Kommer senere'
	},
	{
		locale: 'ru',
		heading: 'Дорогие друзья и родные',
		opening: 'мы женимся!',
		provisional: 'уточняется',
		tbc: 'Будет уточнено'
	}
]) {
	test(`greeting has no confirmation notice in ${locale}`, async ({ page }) => {
		await page.goto(`/lang?to=${locale}`);

		const greeting = page.getByRole('region', { name: heading });
		await expect(greeting.getByText(opening)).toBeVisible();
		await expect(greeting.locator('.tbc')).toHaveCount(0);
		await expect(greeting).not.toContainText(provisional);
		await expect(greeting).not.toContainText(tbc);
	});
}

test('API health is reachable through the same origin', async ({ request }) => {
	const response = await request.get('/api/health');

	expect(response.status()).toBe(200);
	expect(await response.json()).toEqual({ status: 'ok', database: 'ok' });
});

test('both days and their logistics are one tap from the top', async ({ page }) => {
	await page.goto('/');
	await page.getByRole('navigation').getByRole('link', { name: 'Program' }).click();

	await expect(page).toHaveURL(/#program$/);
	await expect(page.getByRole('heading', { name: 'The wedding day' })).toBeInViewport();
	const day2 = page.getByRole('region', { name: 'A day at the thermal baths' });
	await expect(day2.getByText('Meeting point')).toBeVisible();
	await expect(day2.getByText('A towel, swimwear and flip-flops.')).toBeVisible();
	await expect(page.getByRole('link', { name: 'Open in maps' })).toHaveAttribute('rel', /noopener/);
});

test('navigation reaches the program and RSVP by keyboard', async ({ page, browserName }) => {
	test.skip(browserName !== 'chromium');
	await page.goto('/');
	await page.keyboard.press('Tab');
	await expect(page.getByRole('link', { name: 'Program' })).toBeFocused();
	await page.keyboard.press('Tab');
	await page.keyboard.press('Tab');
	await expect(page.getByRole('link', { name: 'RSVP' })).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/#rsvp$/);
});

test('has no serious accessibility violations', async ({ page }) => {
	await page.goto('/');
	const results = await new AxeBuilder({ page }).analyze();
	const serious = results.violations.filter(
		(v) => v.impact === 'serious' || v.impact === 'critical'
	);
	expect(serious.map((v) => `${v.id}: ${v.help}`)).toEqual([]);
});

test('content does not overflow horizontally', async ({ page }) => {
	await page.goto('/');
	const overflow = await page.evaluate(
		() => document.documentElement.scrollWidth - window.innerWidth
	);
	expect(overflow).toBeLessThanOrEqual(0);
});

test('the favicon and home-screen icon are linked and served', async ({ page }) => {
	await page.goto('/');

	for (const [rel, type] of [
		['icon', 'image/svg+xml'],
		['apple-touch-icon', 'image/png']
	]) {
		const icon = await page.evaluate(async (rel) => {
			const href = document.querySelector<HTMLLinkElement>(`link[rel="${rel}"]`)?.href;
			if (!href) return null;
			const response = await fetch(href);
			return { ok: response.ok, type: response.headers.get('content-type') };
		}, rel);
		expect(icon?.ok).toBe(true);
		expect(icon?.type).toContain(type);
	}
});

test('language choice persists and translates the page', async ({ page }) => {
	await page.goto('/');
	await page.getByRole('link', { name: 'Русский' }).click();

	await expect(page.locator('html')).toHaveAttribute('lang', 'ru-RU');
	await expect(page.getByRole('heading', { name: 'День в термальных бассейнах' })).toBeVisible();
	await page.goto('/');
	await expect(page.getByRole('heading', { name: 'День в термальных бассейнах' })).toBeVisible();
});

test('the language switch only redirects to local paths', async ({ page }) => {
	await page.goto('/lang?to=nb&next=//evil.test/');
	expect(new URL(page.url()).host).toBe(new URL(test.info().project.use.baseURL ?? '').host);
	await expect(page.getByRole('heading', { name: 'Bryllupsdagen' })).toBeVisible();
});
