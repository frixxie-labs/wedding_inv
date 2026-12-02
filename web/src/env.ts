import { defineEnvVars } from '@sveltejs/kit/env';

export const variables = defineEnvVars({
	API_ORIGIN: {
		description:
			'Origin of the Rust API, reached server-side (e.g. http://api:3000 in the cluster).',
		schema: (value) => value || 'http://127.0.0.1:3000'
	}
});
