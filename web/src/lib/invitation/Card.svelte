<script lang="ts">
	import type { Snippet } from 'svelte';
	import Floral from './Floral.svelte';

	let {
		id,
		tone = 'paper',
		labelledby,
		children
	}: {
		id?: string;
		tone?: 'paper' | 'blush' | 'blue';
		labelledby?: string;
		children: Snippet;
	} = $props();
</script>

<section {id} class="card {tone}" aria-labelledby={labelledby}>
	<Floral variant="corner" class="corner-top" />
	<Floral variant="corner" class="corner-bottom" />
	{@render children()}
</section>

<style>
	.card {
		position: relative;
		margin: 0 auto 3rem;
		padding: calc(var(--space) * 2.25) calc(var(--space) * 1.5);
		max-width: var(--measure);
		background:
			radial-gradient(ellipse at 50% 0%, rgb(255 250 240 / 0.9), transparent 70%), var(--paper);
		border: 1px solid var(--rule);
		border-radius: 6px;
		box-shadow:
			0 1px 2px rgb(90 60 40 / 0.06),
			0 12px 30px -12px rgb(90 60 40 / 0.18);
		--accent: var(--dusty-rose);
	}

	/* Fine inner border, like printed stationery. */
	.card::before {
		content: '';
		position: absolute;
		inset: 0.45rem;
		border: 1px solid var(--edge, var(--rule));
		border-radius: 4px;
		pointer-events: none;
	}

	.card :global(.corner-top),
	.card :global(.corner-bottom) {
		position: absolute;
		width: clamp(6rem, 4.5rem + 6vw, 9rem);
		pointer-events: none;
	}

	.card :global(.corner-top) {
		top: -1.4rem;
		left: -1.4rem;
		transform: scaleY(-1);
	}

	.card :global(.corner-bottom) {
		bottom: -1.4rem;
		right: -1.4rem;
		transform: scaleX(-1);
	}

	.blush {
		--edge: var(--blush);
		--accent: var(--blush);
		background:
			radial-gradient(ellipse at 50% 0%, var(--blush-soft), transparent 65%), var(--paper);
	}

	.blue {
		--edge: var(--powder);
		--accent: var(--powder);
		background: linear-gradient(var(--powder-soft), var(--paper) 9rem);
	}

	@media (min-width: 48rem) {
		.card {
			padding: calc(var(--space) * 2.75) calc(var(--space) * 2.75);
		}
	}
</style>
