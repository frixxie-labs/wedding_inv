import type { Handle } from '@sveltejs/kit/hooks';
import { withSecurityHeaders } from '#lib/server/security-headers.ts';
import { isLocale, LOCALE_COOKIE, localeTags, negotiateLocale } from '#lib/i18n/locales.ts';

export const handle: Handle = async ({ event, resolve }) => {
	const fromCookie = event.cookies.get(LOCALE_COOKIE);
	const locale = isLocale(fromCookie)
		? fromCookie
		: negotiateLocale(event.request.headers.get('accept-language'));
	event.locals.locale = locale;

	const response = await resolve(event, {
		transformPageChunk: ({ html }) => html.replace('%lang%', localeTags[locale])
	});
	withSecurityHeaders(response.headers);
	return response;
};
