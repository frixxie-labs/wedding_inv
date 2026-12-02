<script lang="ts">
	import { wedding } from '#lib/content/wedding.ts';
	import { getI18n } from '#lib/i18n/context.ts';
	import { format, formatList } from '#lib/i18n/index.ts';
	import Invitation from '#lib/invitation/Invitation.svelte';
	import RsvpForm from '#lib/rsvp/RsvpForm.svelte';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();
	const i18n = getI18n();

	const greeting = $derived(
		format(i18n.t.rsvp.greeting, {
			names: formatList(
				i18n.locale,
				data.invitation.guests.map((g) => g.name)
			)
		})
	);
</script>

<Invitation content={wedding} {greeting}>
	{#snippet rsvp()}
		<RsvpForm invitation={data.invitation} result={form} />
	{/snippet}
</Invitation>
