import { describe, expect, it } from 'vitest';
import fc from 'fast-check';
import { logLine, redactTokens, requestFields, type Level } from './log.ts';

const levelArb = fc.constantFrom<Level>('INFO', 'WARN', 'ERROR');
const fieldsArb = fc.dictionary(fc.stringMatching(/^[a-z][a-z_]{0,11}$/), fc.jsonValue());
const tokenArb = fc.stringMatching(/^[A-Za-z0-9_-]{43}$/);

describe('logLine', () => {
	it('writes one JSON object per line with timestamp, level, message and the fields', () => {
		fc.assert(
			fc.property(
				levelArb,
				fc.string(),
				fieldsArb,
				fc.date({ noInvalidDate: true, min: new Date(0) }),
				(level, message, fields, now) => {
					const line = logLine(level, message, fields, now);
					const parsed = JSON.parse(line) as Record<string, unknown>;

					expect(line).not.toContain('\n');
					expect(parsed.timestamp).toBe(now.toISOString());
					expect(parsed.level).toBe(level);
					expect(parsed.message).toBe(message);
					for (const [key, value] of Object.entries(fields)) {
						if (!['timestamp', 'level', 'message'].includes(key)) {
							expect(parsed[key]).toEqual(JSON.parse(JSON.stringify(value)));
						}
					}
				}
			)
		);
	});
});

describe('requestFields', () => {
	it('logs the route template, never the token in the URL', () => {
		fc.assert(
			fc.property(tokenArb, (token) => {
				const fields = requestFields({
					request: new Request(`https://wedding.example/i/${token}?next=/i/${token}`),
					route: { id: '/i/[token]' }
				});

				expect(fields).toEqual({ method: 'GET', route: '/i/[token]' });
				expect(JSON.stringify(fields)).not.toContain(token);
			})
		);
	});

	it('marks requests that match no route', () => {
		const fields = requestFields({
			request: new Request('https://wedding.example/wp-login.php', { method: 'POST' }),
			route: { id: null }
		});

		expect(fields).toEqual({ method: 'POST', route: '<unmatched>' });
	});
});

describe('redactTokens', () => {
	it('removes invitation tokens from free text', () => {
		fc.assert(
			fc.property(fc.string(), tokenArb, fc.string(), (before, token, after) => {
				expect(redactTokens(`${before} ${token} ${after}`)).not.toContain(token);
			})
		);
	});

	it('leaves text without tokens unchanged', () => {
		expect(redactTokens('fetch failed at /app/build/server/index.js:12:3')).toBe(
			'fetch failed at /app/build/server/index.js:12:3'
		);
	});
});
