<script lang="ts" generics="T">
	import type { Snippet } from 'svelte';
	import type { Detail } from '#lib/content/types.ts';
	import { getI18n } from '#lib/i18n/context.ts';

	let { detail, children }: { detail: Detail<T>; children: Snippet<[T]> } = $props();
	const i18n = getI18n();
</script>

{#if detail.status === 'tbc'}
	<span class="tbc">{i18n.t.tbc}</span>
{:else}
	{@render children(detail.value)}
	{#if detail.status === 'provisional'}
		<span class="tbc">({i18n.t.provisional})</span>
	{/if}
{/if}
