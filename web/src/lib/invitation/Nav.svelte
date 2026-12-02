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
		padding: 0.4rem var(--space);
		background: rgb(255 252 246 / 0.94);
		backdrop-filter: blur(8px);
		border-bottom: 1px solid var(--rule);
		font-size: 0.72rem;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.2em;
	}

	ul {
		display: flex;
		align-items: center;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.sections {
		gap: clamp(0.75rem, 3vw, 1.5rem);
		min-width: 0;
	}

	a {
		color: var(--ink-soft);
		text-decoration: none;
	}

	a:hover {
		color: var(--pink-ink);
	}

	.sections a {
		display: inline-block;
		padding: 0.75rem 0;
		white-space: nowrap;
	}

	.languages {
		flex-shrink: 0;
	}

	.languages li + li::before {
		content: '·';
		color: var(--rule);
	}

	.languages a {
		display: inline-grid;
		place-items: center;
		min-width: 2.25rem;
		min-height: 2.5rem;
		padding: 0 0.35rem;
	}

	.languages a[aria-current] {
		color: var(--pink-ink);
		text-decoration: underline;
		text-decoration-color: var(--pink);
		text-underline-offset: 0.5em;
	}

	.languages li {
		display: flex;
		align-items: center;
	}

	.full {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}

	@media (max-width: 24rem) {
		.nav {
			letter-spacing: 0.12em;
			padding-inline: 0.75rem;
		}

		.sections {
			gap: 0.6rem;
		}

		.languages a {
			min-width: 2rem;
			padding: 0 0.2rem;
		}
	}
</style>
