<script lang="ts">
	import { wedding } from '#lib/content/wedding.ts';
	import { getI18n } from '#lib/i18n/context.ts';
	import Invitation from '#lib/invitation/Invitation.svelte';

	const i18n = getI18n();
</script>

<Invitation content={wedding}>
	{#snippet rsvp()}
		<p class="center">{i18n.t.rsvp.personalLink}</p>
	{/snippet}
</Invitation>

<style>
	.center {
		text-align: center;
	}
</style>
