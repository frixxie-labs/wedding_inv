<script lang="ts">
	import type { Detail, Place } from '#lib/content/types.ts';
	import { getI18n } from '#lib/i18n/context.ts';
	import DetailView from './DetailView.svelte';

	let { place, heading }: { place: Detail<Place>; heading: string } = $props();
	const i18n = getI18n();
</script>

<h3>{heading}</h3>
<p class="place">
	<DetailView detail={place}>
		{#snippet children(p)}
			<span class="name">{i18n.l(p.name)}</span><br />
			<DetailView detail={p.address}>{#snippet children(address)}{address}{/snippet}</DetailView><br
			/>
			<DetailView detail={p.mapUrl}>
				{#snippet children(url)}
					<a href={url} target="_blank" rel="noopener noreferrer">{i18n.t.program.openMap}</a>
				{/snippet}
			</DetailView>
		{/snippet}
	</DetailView>
</p>

<style>
	.place {
		text-align: center;
	}

	.name {
		font-size: 1.3em;
		font-style: italic;
		color: var(--pink-ink);
	}
</style>
