import { redirect } from '@sveltejs/kit';
import type { RequestHandler } from './$types';
import { isLocale, LOCALE_COOKIE } from '#lib/i18n/locales.ts';

/** Language switch that works without JavaScript: `/lang?to=ru&next=/i/…`. */
export const GET: RequestHandler = ({ url, cookies }) => {
	const to = url.searchParams.get('to');
	if (isLocale(to)) {
		cookies.set(LOCALE_COOKIE, to, {
			path: '/',
			maxAge: 60 * 60 * 24 * 365,
			sameSite: 'lax',
			httpOnly: false
		});
	}
	const next = url.searchParams.get('next') ?? '/';
	// Only allow same-site paths, never protocol-relative or absolute URLs.
	const safeNext =
		next.startsWith('/') && !next.startsWith('//') && !next.startsWith('/\\') ? next : '/';
	redirect(303, safeNext);
};
