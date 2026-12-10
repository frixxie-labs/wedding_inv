import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

test('placeholder invitation renders with privacy headers', async ({ page }) => {
	const response = await page.goto('/');

	await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
	expect(response?.headers()['x-robots-tag']).toBe('noindex, nofollow');
	expect(response?.headers()['referrer-policy']).toBe('same-origin');
	await expect(page.getByText('to be confirmed').first()).toBeVisible();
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
	test(`greeting has no confirmation notice in ${locale}, but details still do`, async ({
		page
	}) => {
		await page.goto(`/lang?to=${locale}`);

		const greeting = page.getByRole('region', { name: heading });
		await expect(greeting.getByText(opening)).toBeVisible();
		await expect(greeting.locator('.tbc')).toHaveCount(0);
		await expect(greeting).not.toContainText(provisional);
		await expect(greeting).not.toContainText(tbc);
		await expect(page.locator('#program').getByText(tbc, { exact: true }).first()).toBeVisible();
		await expect(
			page.locator('#details').getByText(`(${provisional})`, { exact: true }).first()
		).toBeVisible();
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
	const day2 = page.getByRole('region', { name: 'A day in Zakopane' });
	await expect(day2.getByText('Meeting point')).toBeVisible();
	await expect(day2.getByText('Swimwear, a towel and comfortable shoes.')).toBeVisible();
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

test('language choice persists and translates the page', async ({ page }) => {
	await page.goto('/');
	await page.getByRole('link', { name: 'Русский' }).click();

	await expect(page.locator('html')).toHaveAttribute('lang', 'ru-RU');
	await expect(page.getByRole('heading', { name: 'День в Закопане' })).toBeVisible();
	await page.goto('/');
	await expect(page.getByRole('heading', { name: 'День в Закопане' })).toBeVisible();
});

test('the language switch only redirects to local paths', async ({ page }) => {
	await page.goto('/lang?to=nb&next=//evil.test/');
	expect(new URL(page.url()).host).toBe(new URL(test.info().project.use.baseURL ?? '').host);
	await expect(page.getByRole('heading', { name: 'Bryllupsdagen' })).toBeVisible();
});
