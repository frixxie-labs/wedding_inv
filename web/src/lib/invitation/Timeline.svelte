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
				{#if item.description}<br /><span class="description">{i18n.l(item.description)}</span>{/if}
			</span>
		</li>
	{/each}
</ol>

<style>
	.timeline {
		margin: 0 0 1.5rem;
		padding: 0;
		list-style: none;
		border-left: 1px solid var(--rule);
	}

	li {
		position: relative;
		display: grid;
		grid-template-columns: 7.5rem 1fr;
		gap: 0.75rem;
		padding: 0.35rem 0 0.35rem 1rem;
	}

	li::before {
		content: '';
		position: absolute;
		left: -0.25rem;
		top: 0.95rem;
		width: 0.5rem;
		height: 0.5rem;
		border-radius: 50%;
		background: var(--accent, var(--blush));
	}

	.time {
		font-family: var(--font-heading);
		font-size: 0.95rem;
	}

	.description {
		color: var(--ink-soft);
		font-size: 0.95em;
	}

	@media (max-width: 22rem) {
		li {
			grid-template-columns: 1fr;
			gap: 0;
		}
	}
</style>
