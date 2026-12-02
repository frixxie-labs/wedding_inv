<script lang="ts">
	import type { TimelineItem } from '#lib/content/types.ts';
	import { getI18n } from '#lib/i18n/context.ts';
	import DetailView from './DetailView.svelte';

	let { items, heading }: { items: readonly TimelineItem[]; heading: string } = $props();
	const i18n = getI18n();
</script>

<h3>{heading}</h3>
<ol class="timeline">
	{#each items as item, index (index)}
		<li>
			<span class="time">
				<DetailView detail={item.time}>{#snippet children(time)}{time}{/snippet}</DetailView>
			</span>
			<span class="what">
				{i18n.l(item.title)}
				{#if item.description}<span class="description">{i18n.l(item.description)}</span>{/if}
			</span>
		</li>
	{/each}
</ol>

<style>
	.timeline {
		margin: 0 0 1.5rem;
		padding: 0;
		list-style: none;
	}

	li {
		display: grid;
		grid-template-columns: 6.5rem 1fr;
		gap: 1.25rem;
		align-items: baseline;
		padding-block: 0.9rem;
	}

	li + li {
		border-top: 1px solid var(--rule);
	}

	/* Large italic numerals, as in a printed order of the day. */
	.time {
		font-size: 1.9rem;
		font-style: italic;
		font-weight: 400;
		line-height: 1;
		color: var(--pink-ink);
		text-align: right;
		font-feature-settings: 'lnum';
	}

	.time :global(.tbc) {
		font-size: 1rem;
	}

	.description {
		display: block;
		color: var(--ink-soft);
		font-style: italic;
		font-size: 0.95em;
	}

	@media (max-width: 22rem) {
		li {
			grid-template-columns: 1fr;
			gap: 0.25rem;
		}

		.time {
			text-align: left;
		}
	}
</style>
