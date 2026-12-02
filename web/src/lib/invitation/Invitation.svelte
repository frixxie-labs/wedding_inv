<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { WeddingContent } from '#lib/content/types.ts';
	import { getI18n } from '#lib/i18n/context.ts';
	import Card from './Card.svelte';
	import DetailView from './DetailView.svelte';
	import Nav from './Nav.svelte';
	import Ornament from './Ornament.svelte';
	import Program from './Program.svelte';

	let { content, greeting, rsvp }: { content: WeddingContent; greeting?: string; rsvp: Snippet } =
		$props();
	const i18n = getI18n();
</script>

<svelte:head>
	<title>{i18n.t.meta.title}</title>
</svelte:head>

<div class="column">
	<Nav />

	<main>
		<Card labelledby="cover-title">
			<header class="cover">
				{#if greeting}<p class="greeting">{greeting}</p>{/if}
				<p class="eyebrow">{i18n.t.cover.invite}</p>
				<h1 id="cover-title" class="script">
					<DetailView detail={content.couple}>
						{#snippet children(names)}{names}{/snippet}
					</DetailView>
				</h1>
				<Ornament variant="flourish" />
				<p class="where">{i18n.t.cover.where}</p>
			</header>
		</Card>

		<Card tone="pink" labelledby="letter-title">
			<h2 id="letter-title">{i18n.t.letter.heading}</h2>
			<Ornament variant="divider" />
			<div class="letter">
				<DetailView detail={content.letter}>
					{#snippet children(letter)}
						{#each i18n.l(letter).split('\n\n') as paragraph, index (index)}<p>
								{paragraph}
							</p>{/each}
					{/snippet}
				</DetailView>
			</div>
		</Card>

		<Program day1={content.day1} day2={content.day2} />

		<Card id="details" tone="cream" labelledby="details-title">
			<h2 id="details-title">{i18n.t.details.heading}</h2>
			<Ornament variant="divider" />
			<dl>
				{#each content.details as item, index (index)}
					<div class="detail">
						<dt>{i18n.l(item.title)}</dt>
						<dd>
							<DetailView detail={item.body}>
								{#snippet children(body)}{i18n.l(body)}{/snippet}
							</DetailView>
						</dd>
					</div>
				{/each}
			</dl>
		</Card>

		<Card id="rsvp" labelledby="rsvp-title">
			<h2 id="rsvp-title">{i18n.t.rsvp.heading}</h2>
			<Ornament variant="divider" />
			{@render rsvp()}
		</Card>
	</main>

	<footer class="closing">
		<Ornament variant="rings" />
		<p class="script">{i18n.t.closing.signoff}</p>
		<p class="names">
			<DetailView detail={content.closing}>{#snippet children(names)}{names}{/snippet}</DetailView>
		</p>
	</footer>
</div>

<style>
	.column {
		max-width: var(--column);
		margin-inline: auto;
		background: var(--paper);
		overflow-x: clip;
	}

	.cover {
		text-align: center;
		padding-block: 3rem 2rem;
	}

	.cover h1 {
		font-size: var(--step-h1);
		margin-block: 1.5rem 0.25rem;
	}

	.cover h1 :global(.tbc) {
		display: block;
		margin-top: 0.5rem;
		font-family: var(--font-body);
		font-size: 0.75rem;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.25em;
	}

	.greeting {
		font-style: italic;
		font-size: 1.2em;
		color: var(--pink-ink);
		margin-bottom: 2rem;
	}

	.where {
		margin-top: 1.5rem;
		font-size: 0.85rem;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.25em;
		color: var(--ink-soft);
	}

	.letter {
		text-align: center;
		font-style: italic;
		font-size: 1.1em;
	}

	dl {
		margin: 0;
		text-align: center;
	}

	.detail + .detail {
		margin-top: 1.75rem;
		padding-top: 1.75rem;
		border-top: 1px solid var(--sage);
	}

	dt {
		font-size: 0.8rem;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.22em;
		color: var(--sage-ink);
		margin-bottom: 0.4rem;
	}

	dd {
		margin: 0;
	}

	.closing {
		text-align: center;
		padding: calc(var(--space) * 2.5) var(--space) calc(var(--space) * 3);
		background: var(--cream);
	}

	.closing .script {
		margin-bottom: 0.25rem;
	}

	.names {
		font-size: 0.85rem;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.25em;
		color: var(--ink-soft);
	}

	@media (min-width: 40rem) {
		.column {
			margin-block: 3rem;
			box-shadow:
				0 1px 2px rgb(110 60 60 / 0.08),
				0 30px 60px -30px rgb(110 60 60 / 0.35);
		}
	}
</style>
