<script lang="ts">
	import type { Detail, Excursion, WeddingDay } from '#lib/content/types.ts';
	import type { Localized } from '#lib/i18n/index.ts';
	import { getI18n } from '#lib/i18n/context.ts';
	import { formatDate } from '#lib/i18n/index.ts';
	import Card from './Card.svelte';
	import DetailView from './DetailView.svelte';
	import Floral from './Floral.svelte';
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
	<p class="date">
		<DetailView detail={day.date}>
			{#snippet children(iso)}{formatDate(i18n.locale, iso)}{/snippet}
		</DetailView>
	</p>
{/snippet}

<div id="program">
	<h2 class="program-heading">{i18n.t.program.heading}</h2>
	<Floral variant="sprig" />
	<p class="program-intro">{i18n.t.program.attendance}</p>

	<Card id="day1" tone="blush" labelledby="day1-title">
		<Floral variant="blush" />
		<h2 id="day1-title">{i18n.l(day1.title)}</h2>
		{@render date(day1)}
		<p>{i18n.l(day1.description)}</p>
		<Timeline heading={i18n.t.program.timeline} items={day1.timeline} />
		<PlaceView heading={i18n.t.program.venue} place={day1.venue} />
	</Card>

	<Card id="day2" tone="blue" labelledby="day2-title">
		<Floral variant="mountains" />
		<h2 id="day2-title">{i18n.l(day2.title)}</h2>
		{@render date(day2)}
		<p>{i18n.l(day2.description)}</p>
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
	.program-heading,
	.program-intro {
		max-width: var(--measure);
		margin-inline: auto;
		text-align: center;
	}

	.program-intro {
		margin-bottom: 1.5rem;
		color: var(--ink-soft);
	}

	h2 {
		text-align: center;
	}

	.date {
		text-align: center;
		font-family: var(--font-heading);
		font-style: italic;
	}

	.logistics {
		margin: 0;
	}

	dt {
		font-family: var(--font-heading);
		font-weight: 500;
		margin-top: 0.75rem;
	}

	dd {
		margin: 0;
	}
</style>
