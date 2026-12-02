/**
 * Headers applied to every response so guest pages stay private.
 * `same-origin` keeps token URLs from leaking to other sites; `no-referrer`
 * would make browsers send `Origin: null` on form posts, which SvelteKit's
 * CSRF check rejects.
 */
export const securityHeaders: Readonly<Record<string, string>> = {
	'x-robots-tag': 'noindex, nofollow',
	'referrer-policy': 'same-origin',
	'x-content-type-options': 'nosniff'
};

export function withSecurityHeaders(headers: Headers): Headers {
	for (const [name, value] of Object.entries(securityHeaders)) headers.set(name, value);
	return headers;
}
