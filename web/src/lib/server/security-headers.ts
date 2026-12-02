/** Headers applied to every response so guest pages stay private. */
export const securityHeaders: Readonly<Record<string, string>> = {
	'x-robots-tag': 'noindex, nofollow',
	'referrer-policy': 'no-referrer',
	'x-content-type-options': 'nosniff'
};

export function withSecurityHeaders(headers: Headers): Headers {
	for (const [name, value] of Object.entries(securityHeaders)) headers.set(name, value);
	return headers;
}
