<script lang="ts">
	let {
		variant = 'blush',
		class: className = ''
	}: {
		variant?: 'blush' | 'blue' | 'mountains' | 'corner' | 'sprig';
		class?: string;
	} = $props();

	const petals = [0, 72, 144, 216, 288];
</script>

<!-- Decorative botanical art; placeholder until final watercolour artwork is chosen. -->
<svg
	class="floral {variant} {className}"
	viewBox={variant === 'corner' ? '0 0 120 120' : variant === 'sprig' ? '0 0 160 24' : '0 0 240 70'}
	aria-hidden="true"
	focusable="false"
>
	{#snippet flower(x: number, y: number, r: number, tone: string)}
		<g class="flower {tone}" transform="translate({x} {y})">
			{#each petals as angle (angle)}
				<ellipse cx="0" cy={-r * 0.55} rx={r * 0.42} ry={r * 0.6} transform="rotate({angle})" />
			{/each}
			<circle class="heart" r={r * 0.28} />
		</g>
	{/snippet}

	{#snippet rose(x: number, y: number, r: number, tone: 'pink' | 'blue')}
		<g class="rose-bloom {tone}" transform="translate({x} {y})">
			<circle class="outer" {r} />
			{#each petals as angle (angle)}
				<ellipse
					class="petal"
					cx="0"
					cy={-r * 0.42}
					rx={r * 0.5}
					ry={r * 0.38}
					transform="rotate({angle + 36})"
				/>
			{/each}
			<circle class="inner" r={r * 0.48} />
			<path
				class="swirl"
				d="M{-r * 0.1} 0 a{r * 0.14} {r * 0.14} 0 1 1 {r * 0.2} {r * 0.08} a{r * 0.3} {r *
					0.3} 0 1 1 {-r * 0.46} {-r * 0.2}"
			/>
		</g>
	{/snippet}

	{#snippet leaf(x: number, y: number, angle: number, size = 1)}
		<path
			class="leaf"
			d="M0 0 q{6 * size} {-5 * size} {14 * size} 0 q{-8 * size} {5 * size} {-14 * size} 0z"
			transform="translate({x} {y}) rotate({angle})"
		/>
	{/snippet}

	{#snippet berries(x: number, y: number)}
		<g class="berries">
			<circle cx={x} cy={y} r="1.6" />
			<circle cx={x + 4} cy={y - 3} r="1.3" />
			<circle cx={x + 3} cy={y + 3} r="1.2" />
		</g>
	{/snippet}

	{#if variant === 'mountains'}
		<path class="wash" d="M10 60 L62 26 L88 42 L120 14 L156 44 L180 30 L230 60 Z" />
		<path class="line" d="M10 60 L62 26 L88 42 L120 14 L156 44 L180 30 L230 60" />
		<path class="water" d="M40 66 q10 -4 20 0 t20 0 t20 0 M140 66 q10 -4 20 0 t20 0 t20 0" />
		{@render leaf(14, 58, -60, 1.1)}
		{@render leaf(18, 60, -20, 0.9)}
		{@render flower(24, 52, 6, 'blush')}
		{@render rose(34, 56, 5, 'blue')}
		{@render rose(206, 56, 5, 'pink')}
		{@render flower(216, 54, 5, 'peach')}
		{@render leaf(222, 58, -150, 1.1)}
	{:else if variant === 'corner'}
		<path
			class="line"
			d="M14 106 C34 86, 54 60, 92 16 M20 100 C40 96, 60 98, 84 90 M30 88 C30 60, 40 40, 44 22"
		/>
		{@render leaf(60, 56, -40, 1.3)}
		{@render leaf(72, 40, -130, 1.2)}
		{@render leaf(40, 92, 10, 1.2)}
		{@render leaf(66, 94, -160, 1.1)}
		{@render leaf(36, 46, -100, 1.1)}
		{@render leaf(84, 26, -30, 1)}
		{@render berries(52, 70)}
		{@render berries(88, 84)}
		{@render flower(44, 22, 9, 'peach')}
		{@render flower(96, 12, 8, 'accent')}
		{@render flower(84, 90, 9, 'accent')}
		{@render flower(28, 82, 13, 'blush')}
		{@render rose(56, 62, 11, 'pink')}
		{@render rose(70, 76, 7, 'blue')}
		{@render rose(16, 98, 7, 'blue')}
		{@render rose(64, 30, 6, 'pink')}
	{:else if variant === 'sprig'}
		<path class="line" d="M10 12 C50 4, 110 20, 150 12" />
		{@render leaf(30, 9, -30, 0.9)}
		{@render leaf(52, 9, 160, 0.9)}
		{@render leaf(108, 15, 20, 0.9)}
		{@render leaf(128, 14, -150, 0.9)}
		{@render rose(80, 12, 7, 'pink')}
		{@render rose(42, 10, 4, 'blue')}
		{@render rose(118, 14, 4, 'blue')}
		{@render flower(66, 10, 4, 'peach')}
		{@render flower(95, 14, 4, 'blush')}
	{:else}
		<path class="line" d="M14 48 C60 26, 90 56, 120 36 S180 20, 226 48" />
		<path class="line" d="M70 38 q-6 -14 6 -18 M150 32 q-2 -14 12 -14" />
		{@render leaf(36, 40, -25, 1.2)}
		{@render leaf(52, 36, 160, 1)}
		{@render leaf(134, 40, 20, 1.2)}
		{@render leaf(188, 30, -20, 1.1)}
		{@render leaf(206, 40, 150, 1)}
		{@render berries(96, 46)}
		{@render berries(170, 18)}
		{@render flower(76, 20, 8, 'peach')}
		{@render rose(120, 34, 12, variant === 'blue' ? 'blue' : 'pink')}
		{@render rose(58, 30, 7, variant === 'blue' ? 'pink' : 'blue')}
		{@render rose(186, 40, 7, variant === 'blue' ? 'pink' : 'blue')}
		{@render rose(150, 44, 5, 'pink')}
		{@render rose(90, 40, 5, 'blue')}
		{@render flower(102, 28, 7, 'blush')}
		{@render flower(140, 26, 7, 'blush')}
		{@render flower(162, 18, 7, variant === 'blue' ? 'blush' : 'powder')}
		{@render flower(22, 46, 5, 'blush')}
		{@render flower(220, 46, 6, 'peach')}
	{/if}
</svg>

<style>
	.floral {
		display: block;
		width: min(20rem, 85%);
		height: auto;
		margin: 0 auto;
		overflow: visible;
	}

	.sprig {
		width: min(11rem, 55%);
		margin-block: 1.25rem;
	}

	.corner {
		width: 100%;
		margin: 0;
	}

	.line,
	.water {
		fill: none;
		stroke: var(--sage-deep);
		stroke-width: 0.9;
		stroke-linecap: round;
		opacity: 0.6;
	}

	.leaf {
		fill: var(--sage);
		opacity: 0.85;
	}

	.berries circle {
		fill: var(--rose);
		opacity: 0.55;
	}

	.flower ellipse {
		opacity: 0.92;
		stroke: rgb(156 84 104 / 0.18);
		stroke-width: 0.4;
	}

	.flower.blush ellipse {
		fill: var(--blush);
	}

	.rose-bloom .outer,
	.rose-bloom .petal {
		stroke: rgb(59 51 48 / 0.15);
		stroke-width: 0.4;
	}

	.rose-bloom.pink .outer {
		fill: var(--blush);
	}

	.rose-bloom.pink .petal {
		fill: var(--dusty-rose);
		opacity: 0.75;
	}

	.rose-bloom.pink .inner {
		fill: var(--rose);
		opacity: 0.55;
	}

	.rose-bloom.blue .outer {
		fill: var(--powder);
	}

	.rose-bloom.blue .petal {
		fill: #a9c2d9;
		opacity: 0.85;
	}

	.rose-bloom.blue .inner {
		fill: var(--blue);
		opacity: 0.45;
	}

	.rose-bloom .swirl {
		fill: none;
		stroke: var(--paper);
		stroke-width: 0.6;
		stroke-linecap: round;
		opacity: 0.8;
	}

	.flower.peach ellipse {
		fill: var(--peach);
	}

	.flower.powder ellipse {
		fill: var(--powder);
	}

	.flower.accent ellipse {
		fill: var(--accent, var(--blush));
	}

	.heart {
		fill: var(--honey);
	}

	.wash {
		fill: var(--powder);
		opacity: 0.6;
	}

	.water {
		stroke: var(--blue);
		opacity: 0.4;
	}
</style>
