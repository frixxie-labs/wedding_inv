<script lang="ts">
	import '@fontsource/cormorant-garamond/400.css';
	import '@fontsource/cormorant-garamond/500.css';
	import '@fontsource/cormorant-garamond/600.css';
	import '@fontsource/cormorant-garamond/400-italic.css';
	import '@fontsource/cormorant-garamond/500-italic.css';
	import '@fontsource/great-vibes/400.css';
	import '../app.css';
	import favicon from '#lib/assets/favicon.svg';
	import { setI18n } from '#lib/i18n/context.ts';
	import type { LayoutProps } from './$types';

	let { children, data }: LayoutProps = $props();

	setI18n(() => data.locale);
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<link rel="apple-touch-icon" href="/apple-touch-icon.png" />
</svelte:head>

{@render children()}
