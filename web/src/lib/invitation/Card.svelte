<script lang="ts">
	import type { Snippet } from 'svelte';

	let {
		id,
		tone = 'paper',
		labelledby,
		children
	}: {
		id?: string;
		tone?: 'paper' | 'cream' | 'pink' | 'sage';
		labelledby?: string;
		children: Snippet;
	} = $props();
</script>

<section {id} class="card {tone}" aria-labelledby={labelledby}>
	<div class="inner">
		{@render children()}
	</div>
</section>

<style>
	/* Full-bleed panels stacked into one tall stationery column. */
	.card {
		padding: calc(var(--space) * 2.5) var(--space);
		background: var(--paper);
	}

	.inner {
		max-width: var(--measure);
		margin-inline: auto;
	}

	.cream {
		background: var(--cream);
	}

	.pink {
		background: var(--blush);
		border-block: 1px solid var(--pink);
	}

	.sage {
		background: var(--sage-mist);
		border-block: 1px solid var(--sage);
	}

	.sage :global(:is(h2, .script)) {
		color: var(--sage-ink);
	}

	.sage :global(h3),
	.sage :global(.eyebrow),
	.sage :global(dt) {
		color: var(--pink-ink);
	}
</style>
