<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { getI18n } from '#lib/i18n/context.ts';
	import { localeNames, locales } from '#lib/i18n/locales.ts';

	const i18n = getI18n();
	const next = $derived(page.url.pathname);
	const shortNames = { nb: 'NO', en: 'EN', ru: 'RU' } as const;
</script>

<nav class="nav" aria-label={i18n.t.nav.label}>
	<ul class="sections">
		<li><a href="#program">{i18n.t.nav.program}</a></li>
		<li><a href="#details">{i18n.t.nav.details}</a></li>
		<li><a href="#rsvp">{i18n.t.nav.rsvp}</a></li>
	</ul>
	<ul class="languages" aria-label={i18n.t.nav.language}>
		{#each locales as locale (locale)}
			<li>
				<a
					href="{resolve('/lang')}?to={locale}&next={encodeURIComponent(next)}"
					hreflang={locale}
					lang={locale}
					aria-current={locale === i18n.locale ? 'true' : undefined}
					data-sveltekit-reload
				>
					<span class="full">{localeNames[locale]}</span>
					<span class="short" aria-hidden="true">{shortNames[locale]}</span>
				</a>
			</li>
		{/each}
	</ul>
</nav>

<style>
	.nav {
		position: sticky;
		top: 0;
		z-index: 10;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		padding: 0.35rem clamp(0.6rem, 2vw, var(--space));
		background: rgb(253 248 240 / 0.92);
		backdrop-filter: blur(6px);
		border-bottom: 1px solid var(--rule);
		font-family: var(--font-heading);
		font-size: 0.95rem;
	}

	ul {
		display: flex;
		align-items: center;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.sections {
		gap: clamp(0.6rem, 3vw, 1.25rem);
		min-width: 0;
	}

	.sections a {
		display: inline-block;
		padding: 0.5rem 0;
		text-decoration: none;
		white-space: nowrap;
	}

	.sections a:hover {
		text-decoration: underline;
	}

	/* Segmented switch: every language is one tap away. */
	.languages {
		flex-shrink: 0;
		padding: 0.15rem;
		background: var(--paper-deep);
		border: 1px solid var(--rule);
		border-radius: 999px;
	}

	.languages a {
		display: grid;
		place-items: center;
		min-width: 2.75rem;
		min-height: 2.25rem;
		padding: 0 0.8rem;
		border-radius: 999px;
		color: var(--ink-soft);
		text-decoration: none;
	}

	.languages a:hover {
		color: var(--rose);
	}

	.languages a[aria-current] {
		background: var(--paper);
		color: var(--rose);
		box-shadow: 0 1px 3px rgb(90 60 40 / 0.18);
	}

	.short {
		display: none;
		font-size: 0.85rem;
		letter-spacing: 0.06em;
	}

	@media (max-width: 40rem) {
		.full {
			position: absolute;
			width: 1px;
			height: 1px;
			overflow: hidden;
			clip-path: inset(50%);
			white-space: nowrap;
		}

		.short {
			display: inline;
		}

		.languages a {
			min-width: 2.4rem;
			padding: 0 0.4rem;
		}
	}

	@media (max-width: 24rem) {
		.nav {
			font-size: 0.875rem;
		}

		.sections {
			gap: 0.5rem;
		}
	}

	@media (max-width: 21rem) {
		.nav {
			font-size: 0.8rem;
		}

		.languages a {
			min-width: 2.2rem;
			padding: 0 0.3rem;
		}
	}
</style>
