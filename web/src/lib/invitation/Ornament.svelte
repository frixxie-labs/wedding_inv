<script lang="ts">
	let {
		variant = 'divider',
		tone = 'pink',
		class: className = ''
	}: {
		variant?: 'divider' | 'flourish' | 'rings' | 'rose';
		/** Bloom colour for the rose variant. */
		tone?: 'pink' | 'green';
		class?: string;
	} = $props();

	const viewBoxes = {
		divider: '0 0 200 24',
		flourish: '0 0 320 60',
		rings: '0 0 64 40',
		rose: '0 0 160 56'
	} as const;
</script>

<!-- Hairline ornaments drawn in the current text colour. -->
<svg
	class="ornament {variant} {variant === 'rose' ? tone : ''} {className}"
	viewBox={viewBoxes[variant]}
	aria-hidden="true"
	focusable="false"
>
	{#if variant === 'divider'}
		<path d="M10 12 H84" />
		<path d="M116 12 H190" />
		<path d="M100 4 L108 12 L100 20 L92 12 Z" />
		<circle cx="100" cy="12" r="1.4" class="fill" />
	{:else if variant === 'flourish'}
		<!-- A single pen stroke that loops into a heart near the middle. -->
		<path
			d="M4 40 C60 52 110 46 142 34 C160 27 166 14 158 10 C150 6 143 15 150 22 C156 28 163 30 160 22
			C157 14 168 10 174 16 C182 24 170 36 160 40 C196 50 262 50 316 30"
		/>
	{:else if variant === 'rose'}
		<!-- Stem with leaves either side of a central bloom. -->
		<g class="stem">
			<path d="M6 30 C40 34 60 30 66 29" />
			<path d="M94 29 C100 30 120 34 154 30" />
			<path class="leaf" d="M40 32 C46 20 58 20 62 24 C56 30 48 33 40 32 Z" />
			<path class="leaf" d="M30 32 C26 40 16 42 12 40 C16 34 24 31 30 32 Z" />
			<path class="leaf" d="M120 32 C114 20 102 20 98 24 C104 30 112 33 120 32 Z" />
			<path class="leaf" d="M130 32 C134 40 144 42 148 40 C144 34 136 31 130 32 Z" />
		</g>
		<g class="bloom">
			<circle class="petal" cx="80" cy="28" r="17" />
			<path d="M66 32 C66 18 80 10 92 18 C98 24 96 36 86 40 C76 44 68 38 70 30" />
			<path d="M73 30 C73 22 82 18 88 23 C92 28 88 35 82 35 C77 35 75 31 78 27" />
			<path d="M80 27 C82 25 85 27 84 29 C83 31 80 30 81 28" />
		</g>
	{:else}
		<circle cx="25" cy="22" r="13" />
		<circle cx="39" cy="22" r="13" />
		<path d="M36 6 L39 2 L42 6 L39 9 Z" />
	{/if}
</svg>

<style>
	.ornament {
		display: block;
		margin-inline: auto;
		fill: none;
		stroke: currentColor;
		stroke-width: 1;
		stroke-linecap: round;
		stroke-linejoin: round;
		vector-effect: non-scaling-stroke;
		color: var(--sage-ink);
	}

	.ornament :global(path),
	.ornament :global(circle) {
		vector-effect: non-scaling-stroke;
	}

	.fill {
		fill: currentColor;
	}

	.divider {
		width: 9rem;
		margin-block: 0.25rem 1.5rem;
	}

	.flourish {
		width: min(100%, 20rem);
		margin-block: 0.5rem;
	}

	.rings {
		width: 3.5rem;
		margin-block: 0.5rem 1rem;
	}

	.rose {
		width: 11rem;
		margin-block: 0 1rem;
	}

	.rose .stem {
		color: var(--sage-ink);
	}

	.rose .leaf {
		fill: var(--sage);
	}

	.rose .bloom {
		stroke-width: 1.2;
	}

	.rose.pink .bloom {
		color: var(--pink-ink);
	}

	.rose.pink .petal {
		fill: var(--pink);
		stroke: none;
	}

	.rose.green .bloom {
		color: var(--sage-ink);
	}

	.rose.green .petal {
		fill: var(--sage);
		stroke: none;
	}
</style>
