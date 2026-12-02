import { error, fail } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';
import { getInvitation, putRsvp } from '#lib/server/api.ts';
import { submissionFromForm } from '#lib/rsvp/form.ts';
import type { ApiErrorCode } from '#lib/rsvp/types.ts';

function failStatus(code: ApiErrorCode): number {
	switch (code) {
		case 'not_found':
			return 404;
		case 'unavailable':
		case 'internal':
			return 503;
		default:
			return 422;
	}
}

export const load: PageServerLoad = async ({ params, fetch, getClientAddress }) => {
	const result = await getInvitation(fetch, params.token, getClientAddress());
	if (!result.ok) {
		error(failStatus(result.error), { message: result.error });
	}
	return { invitation: result.value };
};

export const actions: Actions = {
	rsvp: async ({ params, request, fetch, getClientAddress }) => {
		const clientAddress = getClientAddress();
		const [form, current] = await Promise.all([
			request.formData(),
			getInvitation(fetch, params.token, clientAddress)
		]);
		if (!current.ok) return fail(failStatus(current.error), { error: current.error });

		const result = await putRsvp(
			fetch,
			params.token,
			submissionFromForm(form, current.value),
			clientAddress
		);
		if (!result.ok) return fail(failStatus(result.error), { error: result.error });
		return { saved: true };
	}
};
