import { API_ORIGIN } from '$app/env/private';
import {
	apiErrors,
	type ApiErrorCode,
	type ApiResult,
	type Invitation,
	type Submission
} from '#lib/rsvp/types.ts';

type Fetch = typeof fetch;

function errorCode(body: unknown, status: number): ApiErrorCode {
	const code = (body as { error?: unknown } | null)?.error;
	if (typeof code === 'string' && (apiErrors as readonly string[]).includes(code))
		return code as ApiErrorCode;
	return status === 404 ? 'not_found' : 'internal';
}

async function call<T>(
	fetch: Fetch,
	path: string,
	clientAddress: string,
	init: RequestInit = {}
): Promise<ApiResult<T>> {
	let response: Response;
	try {
		response = await fetch(`${API_ORIGIN}${path}`, {
			...init,
			headers: {
				'content-type': 'application/json',
				// The API rate-limits per client; pass the guest's address through.
				'x-forwarded-for': clientAddress,
				...init.headers
			}
		});
	} catch {
		return { ok: false, error: 'unavailable' };
	}
	const body: unknown = await response.json().catch(() => null);
	return response.ok
		? { ok: true, value: body as T }
		: { ok: false, error: errorCode(body, response.status) };
}

/** Only well-formed tokens are forwarded, so arbitrary paths never reach the API. */
export function isTokenShaped(token: string): boolean {
	return /^[A-Za-z0-9_-]{43}$/.test(token);
}

export function getInvitation(
	fetch: Fetch,
	token: string,
	clientAddress: string
): Promise<ApiResult<Invitation>> {
	if (!isTokenShaped(token)) return Promise.resolve({ ok: false, error: 'not_found' });
	return call(fetch, `/api/invitations/${token}`, clientAddress);
}

export function putRsvp(
	fetch: Fetch,
	token: string,
	submission: Submission,
	clientAddress: string
): Promise<ApiResult<Invitation>> {
	if (!isTokenShaped(token)) return Promise.resolve({ ok: false, error: 'not_found' });
	return call(fetch, `/api/invitations/${token}/rsvp`, clientAddress, {
		method: 'PUT',
		body: JSON.stringify(submission)
	});
}
