import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { admin, createGroup } from './support.ts';

function household() {
	return createGroup([
		{ name: 'Ola', events: ['day1', 'day2'] },
		{ name: 'Kari', events: ['day1', 'day2'] },
		{ name: 'Per', events: ['day1'] }
	]);
}

const guest = (page: Page, name: string) => page.getByRole('group', { name, exact: true });
const day = (page: Page, name: string, title: RegExp) =>
	guest(page, name).getByRole('group', { name: title });

async function answerMixedHousehold(page: Page) {
	await day(page, 'Ola', /The wedding day/)
		.getByLabel('Joyfully accepts')
		.check();
	await day(page, 'Ola', /thermal baths/)
		.getByLabel('Regretfully declines')
		.check();
	await guest(page, 'Ola').getByLabel('Dietary requirements or allergies').fill('Nut allergy');
	await day(page, 'Kari', /The wedding day/)
		.getByLabel('Joyfully accepts')
		.check();
	await page.getByRole('button', { name: 'Send reply' }).click();
}

async function expectMixedHouseholdSaved(page: Page) {
	await expect(day(page, 'Ola', /The wedding day/).getByLabel('Joyfully accepts')).toBeChecked();
	await expect(day(page, 'Ola', /thermal baths/).getByLabel('Regretfully declines')).toBeChecked();
	await expect(day(page, 'Kari', /The wedding day/).getByLabel('Joyfully accepts')).toBeChecked();
	await expect(day(page, 'Kari', /thermal baths/).getByLabel('Joyfully accepts')).not.toBeChecked();
	await expect(
		day(page, 'Kari', /thermal baths/).getByLabel('Regretfully declines')
	).not.toBeChecked();
	await expect(guest(page, 'Per').getByRole('group', { name: /thermal baths/ })).toHaveCount(0);
	await expect(guest(page, 'Ola').getByLabel('Dietary requirements or allergies')).toHaveValue(
		'Nut allergy'
	);
}

test('a personal link greets the household', async ({ page }) => {
	const { token } = household();
	await page.goto(`/i/${token}`);

	await expect(page.getByText('Dear Ola, Kari and Per')).toBeVisible();
	await expect(page.getByText('The reply date will be announced soon.')).toBeVisible();
	const results = await new AxeBuilder({ page }).analyze();
	expect(
		results.violations.filter((v) => v.impact === 'serious' || v.impact === 'critical')
	).toEqual([]);
});

test('an invalid link shows a friendly page without data', async ({ page }) => {
	const response = await page.goto(`/i/${'A'.repeat(43)}`);

	expect(response?.status()).toBe(404);
	await expect(page.getByRole('heading', { name: 'This link does not work' })).toBeVisible();
	await expect(page.getByRole('button')).toHaveCount(0);
});

test('a revoked link stops working', async ({ page }) => {
	const { label, token } = household();
	admin('group', 'revoke', label);

	const response = await page.goto(`/i/${token}`);
	expect(response?.status()).toBe(404);
});

test('a mixed household can reply and change the reply', async ({ page }) => {
	const { token } = household();
	await page.goto(`/i/${token}`);

	await answerMixedHousehold(page);

	await expect(page.getByRole('status')).toContainText('Thank you!');
	await page.reload();
	await expectMixedHouseholdSaved(page);
	await expect(page.getByRole('region', { name: 'Your reply' })).toContainText(
		'Ola: The wedding day – Joyfully accepts'
	);

	await day(page, 'Ola', /thermal baths/)
		.getByLabel('Joyfully accepts')
		.check();
	await page.getByRole('button', { name: 'Update reply' }).click();
	await expect(page.getByRole('status')).toContainText('Thank you!');
	await page.reload();
	await expect(day(page, 'Ola', /thermal baths/).getByLabel('Joyfully accepts')).toBeChecked();
});

test('a closed day cannot be changed while the other stays open', async ({ page }) => {
	const { token } = household();
	admin('event', 'set-deadline', 'day2', '2020-01-01T00:00:00Z');
	try {
		await page.goto(`/i/${token}`);
		await expect(day(page, 'Ola', /thermal baths/).getByLabel('Joyfully accepts')).toBeDisabled();
		await day(page, 'Ola', /The wedding day/)
			.getByLabel('Joyfully accepts')
			.check();
		await page.getByRole('button', { name: 'Send reply' }).click();
		await expect(page.getByRole('status')).toContainText('Thank you!');
	} finally {
		admin('event', 'set-deadline', 'day2', 'none');
	}
});

test.describe('without JavaScript', () => {
	test.use({ javaScriptEnabled: false });

	test('the reply card still works', async ({ page }) => {
		const { token } = household();
		await page.goto(`/i/${token}`);

		await answerMixedHousehold(page);

		await expect(page.getByRole('status')).toContainText('Thank you!');
		await page.goto(`/i/${token}`);
		await expectMixedHouseholdSaved(page);
	});
});

test('a Russian guest stays in Russian through the reply', async ({ page }) => {
	const { token } = household();
	await page.goto(`/lang?to=ru&next=/i/${token}`);

	await expect(page.locator('html')).toHaveAttribute('lang', 'ru-RU');
	await guest(page, 'Per')
		.getByRole('group', { name: /День свадьбы/ })
		.getByLabel('С радостью приду')
		.check();
	await page.getByRole('button', { name: 'Отправить ответ' }).click();

	await expect(page.getByRole('status')).toContainText('Спасибо!');
	await expect(page.locator('html')).toHaveAttribute('lang', 'ru-RU');
});
