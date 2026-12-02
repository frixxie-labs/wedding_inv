import { describe, expect, it } from 'vitest';
import { securityHeaders, withSecurityHeaders } from './security-headers';

describe('withSecurityHeaders', () => {
	it('sets every privacy header and overrides existing values', () => {
		const headers = withSecurityHeaders(
			new Headers({ 'referrer-policy': 'unsafe-url', 'content-type': 'text/html' })
		);

		for (const [name, value] of Object.entries(securityHeaders)) {
			expect(headers.get(name)).toBe(value);
		}
		expect(headers.get('content-type')).toBe('text/html');
	});
});
