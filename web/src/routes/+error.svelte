<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { getI18n } from '#lib/i18n/context.ts';
	import { apiErrors, type ApiErrorCode } from '#lib/rsvp/types.ts';
	import Card from '#lib/invitation/Card.svelte';
	import Floral from '#lib/invitation/Floral.svelte';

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
	<Card tone="blush" labelledby="error-title">
		<Floral variant="blush" />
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
		padding: 3rem 0.75rem;
		text-align: center;
	}
</style>
