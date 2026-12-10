import type { Handle, HandleServerError } from '@sveltejs/kit/hooks';
import { withSecurityHeaders } from '#lib/server/security-headers.ts';
import { log, redactTokens, requestFields } from '#lib/server/log.ts';
import { isLocale, LOCALE_COOKIE, localeTags, negotiateLocale } from '#lib/i18n/locales.ts';

export const handle: Handle = async ({ event, resolve }) => {
	const started = performance.now();
	const fromCookie = event.cookies.get(LOCALE_COOKIE);
	const locale = isLocale(fromCookie)
		? fromCookie
		: negotiateLocale(event.request.headers.get('accept-language'));
	event.locals.locale = locale;

	const response = await resolve(event, {
		transformPageChunk: ({ html }) => html.replace('%lang%', localeTags[locale])
	});
	withSecurityHeaders(response.headers);

	// Kubernetes probes would otherwise dominate the request log.
	if (!event.request.headers.get('user-agent')?.startsWith('kube-probe/')) {
		log('INFO', 'request', {
			...requestFields(event),
			status: response.status,
			duration_ms: Math.round(performance.now() - started)
		});
	}
	return response;
};

// Replaces SvelteKit's default multi-line console output with one JSON line.
// Expected errors (from `error(...)`, unknown paths) are already in the request log.
export const handleError: HandleServerError = (caught) => {
	if (caught.kind !== 'unknown') return;
	const { error, event } = caught;
	log('ERROR', 'unexpected error', {
		...requestFields(event),
		error: redactTokens(error instanceof Error ? error.message : String(error)),
		stack: error instanceof Error && error.stack ? redactTokens(error.stack) : undefined
	});
};
