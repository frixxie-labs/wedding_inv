import { expect, test } from '@playwright/test';

test('placeholder invitation renders with privacy headers', async ({ page }) => {
	const response = await page.goto('/');

	await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
	await expect(page.getByText('to be confirmed')).toBeVisible();
	expect(response?.headers()['x-robots-tag']).toBe('noindex, nofollow');
	expect(response?.headers()['referrer-policy']).toBe('no-referrer');
});

test('API health is reachable through the same origin', async ({ request }) => {
	const response = await request.get('/api/health');

	expect(response.status()).toBe(200);
	expect(await response.json()).toEqual({ status: 'ok', database: 'ok' });
});
