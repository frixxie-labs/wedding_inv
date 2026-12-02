<script lang="ts">
	import '@fontsource/lora/400.css';
	import '@fontsource/lora/500.css';
	import '@fontsource/lora/400-italic.css';
	import '@fontsource/lora/500-italic.css';
	import '@fontsource/alegreya/400.css';
	import '@fontsource/alegreya/400-italic.css';
	import '@fontsource/parisienne/400.css';
	import '../app.css';
	import favicon from '#lib/assets/favicon.svg';
	import { setI18n } from '#lib/i18n/context.ts';
	import type { LayoutProps } from './$types';

	let { children, data }: LayoutProps = $props();

	setI18n(() => data.locale);
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
</svelte:head>

{@render children()}
