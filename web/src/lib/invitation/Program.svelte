<script lang="ts">
	import type { Detail, Excursion, WeddingDay } from '#lib/content/types.ts';
	import type { Localized } from '#lib/i18n/index.ts';
	import { getI18n } from '#lib/i18n/context.ts';
	import { formatDate } from '#lib/i18n/index.ts';
	import Card from './Card.svelte';
	import DetailView from './DetailView.svelte';
	import Ornament from './Ornament.svelte';
	import PlaceView from './PlaceView.svelte';
	import Timeline from './Timeline.svelte';

	let { day1, day2 }: { day1: WeddingDay; day2: Excursion } = $props();
	const i18n = getI18n();

	const logistics = $derived<[string, Detail<Localized>][]>([
		[i18n.t.day2.meetingPoint, day2.meetingPoint],
		[i18n.t.day2.transport, day2.transport],
		[i18n.t.day2.bring, day2.bring],
		[i18n.t.day2.costs, day2.costs],
		[i18n.t.day2.return, day2.return]
	]);
</script>

{#snippet date(day: WeddingDay)}
	<p class="date eyebrow">
		<DetailView detail={day.date}>
			{#snippet children(iso)}{formatDate(i18n.locale, iso)}{/snippet}
		</DetailView>
	</p>
{/snippet}

<div id="program">
	<Card id="day1" labelledby="day1-title">
		<header class="intro">
			<h2 class="script">{i18n.t.program.heading}</h2>
			<p class="attendance">{i18n.t.program.attendance}</p>
			<Ornament variant="divider" />
		</header>
		<Ornament variant="rose" />
		<h2 id="day1-title">{i18n.l(day1.title)}</h2>
		{@render date(day1)}
		<p class="description">{i18n.l(day1.description)}</p>
		<Timeline heading={i18n.t.program.timeline} items={day1.timeline} />
		<PlaceView heading={i18n.t.program.venue} place={day1.venue} />
	</Card>

	<Card id="day2" tone="cream" labelledby="day2-title">
		<Ornament variant="rose" tone="green" />
		<h2 id="day2-title">{i18n.l(day2.title)}</h2>
		{@render date(day2)}
		<p class="description">{i18n.l(day2.description)}</p>
		<Timeline heading={i18n.t.day2.itinerary} items={day2.timeline} />
		<PlaceView heading={i18n.t.day2.baths} place={day2.venue} />
		<dl class="logistics">
			{#each logistics as [label, detail] (label)}
				<dt>{label}</dt>
				<dd><DetailView {detail}>{#snippet children(text)}{i18n.l(text)}{/snippet}</DetailView></dd>
			{/each}
		</dl>
	</Card>
</div>

<style>
	.intro {
		text-align: center;
		margin-bottom: 2.5rem;
	}

	.intro .script {
		margin-bottom: 0.5rem;
	}

	.attendance {
		font-style: italic;
		color: var(--ink-soft);
	}

	/* Dates read as prose, not as spaced micro-capitals. */
	.date {
		text-align: center;
		margin-top: -0.25rem;
		font-size: 1.35rem;
		font-style: italic;
		font-weight: 500;
		text-transform: none;
		letter-spacing: 0.01em;
		color: var(--pink-ink);
	}

	.description {
		text-align: center;
	}

	.logistics {
		margin: 2rem 0 0;
		display: grid;
		grid-template-columns: max-content 1fr;
		gap: 0.75rem 1.25rem;
		padding-top: 1.5rem;
		border-top: 1px solid var(--rule);
	}

	dt {
		font-size: 0.75rem;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.18em;
		color: var(--sage-ink);
		padding-top: 0.3em;
	}

	dd {
		margin: 0;
	}

	@media (max-width: 26rem) {
		.logistics {
			grid-template-columns: 1fr;
			gap: 0.1rem;
		}

		dd {
			margin-bottom: 0.75rem;
		}
	}
</style>
