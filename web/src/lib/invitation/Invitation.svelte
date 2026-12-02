<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { WeddingContent } from '#lib/content/types.ts';
	import { getI18n } from '#lib/i18n/context.ts';
	import Card from './Card.svelte';
	import DetailView from './DetailView.svelte';
	import Floral from './Floral.svelte';
	import Nav from './Nav.svelte';
	import Program from './Program.svelte';

	let { content, greeting, rsvp }: { content: WeddingContent; greeting?: string; rsvp: Snippet } =
		$props();
	const i18n = getI18n();
</script>

<svelte:head>
	<title>{i18n.t.meta.title}</title>
</svelte:head>

<Nav />

<main class="collection">
	<Card tone="blush" labelledby="cover-title">
		<header class="cover">
			<Floral variant="blush" />
			{#if greeting}<p class="greeting">{greeting}</p>{/if}
			<p class="invite">{i18n.t.cover.invite}</p>
			<h1 id="cover-title">
				<DetailView detail={content.couple}>{#snippet children(names)}{names}{/snippet}</DetailView>
			</h1>
			<p class="where">{i18n.t.cover.where}</p>
			<Floral variant="blue" />
		</header>
	</Card>

	<Card labelledby="letter-title">
		<h2 id="letter-title">{i18n.t.letter.heading}</h2>
		<Floral variant="sprig" />
		<DetailView detail={content.letter}>
			{#snippet children(letter)}
				{#each i18n.l(letter).split('\n\n') as paragraph, index (index)}<p>{paragraph}</p>{/each}
			{/snippet}
		</DetailView>
	</Card>

	<Program day1={content.day1} day2={content.day2} />

	<Card id="details" labelledby="details-title">
		<h2 id="details-title">{i18n.t.details.heading}</h2>
		<Floral variant="sprig" />
		<dl>
			{#each content.details as item, index (index)}
				<dt>{i18n.l(item.title)}</dt>
				<dd>
					<DetailView detail={item.body}>
						{#snippet children(body)}{i18n.l(body)}{/snippet}
					</DetailView>
				</dd>
			{/each}
		</dl>
	</Card>

	<Card id="rsvp" tone="blush" labelledby="rsvp-title">
		<h2 id="rsvp-title">{i18n.t.rsvp.heading}</h2>
		<Floral variant="sprig" />
		{@render rsvp()}
	</Card>

	<footer class="closing">
		<Floral variant="blush" />
		<p class="script">{i18n.t.closing.signoff}</p>
		<p class="names">
			<DetailView detail={content.closing}>{#snippet children(names)}{names}{/snippet}</DetailView>
		</p>
	</footer>
</main>

<style>
	.collection {
		padding: 1.5rem 0.75rem 3rem;
		overflow-x: clip;
	}

	.cover {
		text-align: center;
		padding-block: 1.5rem;
	}

	.cover h1 {
		margin-block: 1rem;
		font-style: italic;
	}

	.greeting {
		font-family: var(--font-heading);
		font-style: italic;
		color: var(--rose);
	}

	.invite,
	.where {
		max-width: 24rem;
		margin-inline: auto;
	}

	.where {
		font-family: var(--font-heading);
		margin-bottom: 1.5rem;
	}

	#letter-title,
	#details-title,
	#rsvp-title {
		text-align: center;
	}

	dt {
		font-family: var(--font-heading);
		font-weight: 500;
		margin-top: 0.75rem;
	}

	dd {
		margin: 0;
	}

	.closing {
		text-align: center;
		padding-block: 1rem 2rem;
	}

	.names {
		font-family: var(--font-heading);
		font-style: italic;
	}

	@media (min-width: 48rem) {
		.collection {
			padding-top: 3rem;
		}
	}
</style>
