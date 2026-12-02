<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { getI18n } from '#lib/i18n/context.ts';
	import { apiErrors, type ApiErrorCode } from '#lib/rsvp/types.ts';
	import Card from '#lib/invitation/Card.svelte';
	import Ornament from '#lib/invitation/Ornament.svelte';

	const i18n = getI18n();
	const code = $derived(
		(apiErrors as readonly string[]).includes(page.error?.message ?? '')
			? (page.error?.message as ApiErrorCode)
			: 'internal'
	);
</script>

<svelte:head>
	<title>{i18n.t.meta.title}</title>
</svelte:head>

<main class="wrap">
	<Card labelledby="error-title">
		<Ornament variant="rings" />
		{#if page.status === 404}
			<h1 id="error-title">{i18n.t.invalidLink.heading}</h1>
			<p>{i18n.t.invalidLink.body}</p>
		{:else}
			<h1 id="error-title">{i18n.t.meta.title}</h1>
			<p>{i18n.t.rsvp.errors[code]}</p>
		{/if}
		<p><a href={resolve('/')}>{i18n.t.invalidLink.home}</a></p>
	</Card>
</main>

<style>
	.wrap {
		max-width: var(--column);
		margin: 3rem auto;
		text-align: center;
	}

	h1 {
		font-size: var(--step-h2);
	}
</style>
