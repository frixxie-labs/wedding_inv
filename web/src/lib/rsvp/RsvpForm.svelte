<script lang="ts">
	import { enhance } from '$app/forms';
	import { wedding } from '#lib/content/wedding.ts';
	import { getI18n } from '#lib/i18n/context.ts';
	import { format, formatDate, formatDateTime, type Localized } from '#lib/i18n/index.ts';
	import { fieldName, MAX_TEXT_CHARS, openEvents } from './form.ts';
	import { attendanceOf, type ApiErrorCode, type Attendance, type Invitation } from './types.ts';

	let {
		invitation,
		result
	}: {
		invitation: Invitation;
		result: { saved?: boolean; error?: ApiErrorCode } | null | undefined;
	} = $props();

	const i18n = getI18n();
	let submitting = $state(false);

	const titles: Record<string, Localized> = { day1: wedding.day1.title, day2: wedding.day2.title };
	const eventTitle = (id: string) => (titles[id] ? i18n.l(titles[id]) : id);

	const deadline = $derived(
		invitation.events
			.map((e) => e.rsvp_deadline)
			.filter((d): d is string => d !== null)
			.sort()[0]
	);
	const anyOpen = $derived(invitation.guests.some((g) => openEvents(invitation, g).length > 0));
	const answered = $derived(
		invitation.guests.some((g) => g.responses.some((r) => r.attendance !== 'pending'))
	);

	function statusText(attendance: Attendance): string {
		return attendance === 'pending' ? i18n.t.rsvp.pending : i18n.t.rsvp[attendance];
	}
</script>

<p class="deadline">
	{deadline
		? format(i18n.t.rsvp.deadline, { date: formatDateTime(i18n.locale, deadline) })
		: i18n.t.rsvp.noDeadline}
</p>

<div class="messages">
	{#if result?.saved}
		<p class="saved" role="status">{i18n.t.rsvp.saved}</p>
	{:else if result?.error}
		<p class="error" role="alert">{i18n.t.rsvp.errors[result.error]}</p>
	{/if}
</div>

{#if answered}
	<section class="summary" aria-labelledby="rsvp-summary">
		<h3 id="rsvp-summary">{i18n.t.rsvp.summary}</h3>
		<ul>
			{#each invitation.guests as guest (guest.id)}
				<li>
					<strong>{guest.name}</strong>:
					{guest.responses
						.map((r) => `${eventTitle(r.event_id)} – ${statusText(r.attendance)}`)
						.join('; ')}
				</li>
			{/each}
		</ul>
	</section>
{/if}

<form
	method="POST"
	action="?/rsvp"
	use:enhance={() => {
		submitting = true;
		return async ({ update }) => {
			await update({ reset: false });
			submitting = false;
		};
	}}
>
	{#each invitation.guests as guest (guest.id)}
		{@const open = openEvents(invitation, guest)}
		<fieldset class="guest">
			<legend>{guest.name}</legend>

			{#each invitation.events.filter((e) => attendanceOf(guest, e.id) !== undefined) as event (event.id)}
				{@const current = attendanceOf(guest, event.id)}
				{@const name = fieldName.answer(guest.id, event.id)}
				<fieldset class="event" disabled={!event.open}>
					<legend>
						{eventTitle(event.id)}
						<span class="date">· {formatDate(i18n.locale, event.starts_on)}</span>
					</legend>
					<label>
						<input type="radio" {name} value="attending" checked={current === 'attending'} />
						{i18n.t.rsvp.attending}
					</label>
					<label>
						<input type="radio" {name} value="declined" checked={current === 'declined'} />
						{i18n.t.rsvp.declined}
					</label>
					{#if !event.open}<p class="closed">{i18n.t.rsvp.closed}</p>{/if}
				</fieldset>
			{/each}

			{#if open.length > 0}
				<label class="text" for={fieldName.dietary(guest.id)}>{i18n.t.rsvp.dietary}</label>
				<textarea
					id={fieldName.dietary(guest.id)}
					name={fieldName.dietary(guest.id)}
					maxlength={MAX_TEXT_CHARS}
					rows="2"
					aria-describedby="{fieldName.dietary(guest.id)}-hint">{guest.dietary}</textarea
				>
				<p class="hint" id="{fieldName.dietary(guest.id)}-hint">{i18n.t.rsvp.dietaryHint}</p>

				<label class="text" for={fieldName.note(guest.id)}>{i18n.t.rsvp.note}</label>
				<textarea
					id={fieldName.note(guest.id)}
					name={fieldName.note(guest.id)}
					maxlength={MAX_TEXT_CHARS}
					rows="2">{guest.note}</textarea
				>
			{/if}
		</fieldset>
	{/each}

	{#if anyOpen}
		<button type="submit" disabled={submitting} aria-busy={submitting}>
			{submitting ? i18n.t.rsvp.sending : answered ? i18n.t.rsvp.update : i18n.t.rsvp.submit}
		</button>
	{/if}
</form>

<style>
	.deadline {
		text-align: center;
		font-style: italic;
	}

	.messages:empty {
		display: none;
	}

	.saved,
	.error {
		padding: 0.75rem 1rem;
		border: 1px solid;
		border-radius: var(--radius);
	}

	.saved {
		border-color: var(--powder);
		background: var(--powder-soft);
	}

	.error {
		border-color: var(--rose);
		background: var(--blush-soft);
	}

	.summary ul {
		padding-left: 1.2rem;
	}

	fieldset {
		margin: 0 0 1.25rem;
		padding: 0;
		border: 0;
		min-width: 0;
	}

	.guest {
		padding-top: 1rem;
		border-top: 1px solid var(--rule);
	}

	.guest > legend {
		font-family: var(--font-heading);
		font-size: 1.3rem;
		font-style: italic;
		padding: 0;
		margin-bottom: 0.5rem;
	}

	.event legend {
		font-family: var(--font-heading);
		font-weight: 500;
		margin-bottom: 0.25rem;
	}

	.event .date {
		font-weight: 400;
		color: var(--ink-soft);
	}

	.event label {
		display: flex;
		align-items: center;
		gap: 0.6rem;
		min-height: 2.75rem;
	}

	.event[disabled] label {
		color: var(--ink-soft);
	}

	input[type='radio'] {
		width: 1.25rem;
		height: 1.25rem;
		accent-color: var(--blue);
	}

	.closed,
	.hint {
		font-size: 0.95rem;
		color: var(--ink-soft);
	}

	.text {
		display: block;
		font-family: var(--font-heading);
		margin-top: 0.5rem;
	}

	textarea {
		display: block;
		width: 100%;
		font: inherit;
		font-size: max(1rem, 16px);
		padding: 0.5rem 0.75rem;
		color: var(--ink);
		background: #fff;
		border: 1px solid var(--rule);
		border-radius: var(--radius);
	}

	.hint {
		margin: 0.25rem 0 0.5rem;
	}

	button {
		display: block;
		margin: 1.5rem auto 0;
		padding: 0.75rem 2rem;
		min-height: 2.75rem;
		font-family: var(--font-heading);
		font-size: 1.05rem;
		color: #fff;
		background: var(--blue);
		border: 1px solid var(--blue);
		border-radius: 999px;
		cursor: pointer;
	}

	button:hover:not([disabled]) {
		background: var(--rose);
		border-color: var(--rose);
	}

	button[disabled] {
		opacity: 0.7;
		cursor: progress;
	}
</style>
