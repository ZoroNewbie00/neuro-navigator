<script lang="ts">
	import { filters, toggleTag } from '$lib/stores/sensoryStore';

	export let open = false;

	const soundOptions = [
		{ value: 'silent',        label: 'Silent',         icon: '🔇' },
		{ value: 'quiet',         label: 'Quiet',          icon: '🔉' },
		{ value: 'low_hum',       label: 'Low hum',        icon: '〰️' },
	];

	const lightingOptions = [
		{ value: 'natural',       label: 'Natural light',  icon: '☀️' },
		{ value: 'dim',           label: 'Dim',            icon: '🕯' },
		{ value: 'bright',        label: 'Bright',         icon: '💡' },
	];

	const crowdOptions = [
		{ value: 'empty',         label: 'Empty',          icon: '🧘' },
		{ value: 'spaced',        label: 'Spaced out',     icon: '🚶' },
		{ value: 'moderate',      label: 'Moderate',       icon: '👥' },
	];

	function reset() {
		filters.set({ sound: [], lighting: [], crowd: [], maxScore: 100, radiusKm: 2.5 });
	}

	function handleBackdrop(e: MouseEvent) {
		if (e.target === e.currentTarget) open = false;
	}
</script>

{#if open}
	<!-- backdrop -->
	<div
		class="backdrop"
		role="presentation"
		on:click={handleBackdrop}
		on:keydown={() => {}}
	/>
{/if}

<aside
	class="drawer"
	class:open
	role="dialog"
	aria-modal="true"
	aria-label="Sensory filters"
>
	<div class="drawer-handle" aria-hidden="true" />

	<div class="drawer-header">
		<h2>Filter by sensory conditions</h2>
		<button class="close-btn" on:click={() => (open = false)} aria-label="Close filters">
			<svg width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5">
				<line x1="3" y1="3" x2="15" y2="15" />
				<line x1="15" y1="3" x2="3" y2="15" />
			</svg>
		</button>
	</div>

	<div class="drawer-body">
		<section>
			<h3 class="section-title">Sound</h3>
			<div class="tag-group" role="group" aria-label="Sound filters">
				{#each soundOptions as opt}
					<button
						class="filter-tag"
						class:active={$filters.sound.includes(opt.value)}
						on:click={() => toggleTag('sound', opt.value)}
						aria-pressed={$filters.sound.includes(opt.value)}
					>
						<span aria-hidden="true">{opt.icon}</span>
						{opt.label}
					</button>
				{/each}
			</div>
		</section>

		<section>
			<h3 class="section-title">Lighting</h3>
			<div class="tag-group" role="group" aria-label="Lighting filters">
				{#each lightingOptions as opt}
					<button
						class="filter-tag"
						class:active={$filters.lighting.includes(opt.value)}
						on:click={() => toggleTag('lighting', opt.value)}
						aria-pressed={$filters.lighting.includes(opt.value)}
					>
						<span aria-hidden="true">{opt.icon}</span>
						{opt.label}
					</button>
				{/each}
			</div>
		</section>

		<section>
			<h3 class="section-title">Crowd level</h3>
			<div class="tag-group" role="group" aria-label="Crowd filters">
				{#each crowdOptions as opt}
					<button
						class="filter-tag"
						class:active={$filters.crowd.includes(opt.value)}
						on:click={() => toggleTag('crowd', opt.value)}
						aria-pressed={$filters.crowd.includes(opt.value)}
					>
						<span aria-hidden="true">{opt.icon}</span>
						{opt.label}
					</button>
				{/each}
			</div>
		</section>

		<section>
			<h3 class="section-title">
				Max sensory score
				<span class="score-val" aria-live="polite">{$filters.maxScore}</span>
			</h3>
			<p class="hint">Lower = calmer only</p>
			<input
				type="range"
				min="10"
				max="100"
				step="5"
				bind:value={$filters.maxScore}
				aria-label="Maximum sensory score"
				class="score-slider"
			/>
			<div class="slider-labels" aria-hidden="true">
				<span>Very calm</span>
				<span>Any</span>
			</div>
		</section>

		<section>
			<h3 class="section-title">
				Search radius
				<span class="score-val" aria-live="polite">{$filters.radiusKm} km</span>
			</h3>
			<input
				type="range"
				min="0.5"
				max="10"
				step="0.5"
				bind:value={$filters.radiusKm}
				aria-label="Search radius in km"
				class="score-slider"
			/>
		</section>
	</div>

	<div class="drawer-footer">
		<button class="reset-btn" on:click={reset}>Clear all</button>
		<button class="apply-btn" on:click={() => (open = false)}>Show results</button>
	</div>
</aside>

<style>
	.backdrop {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.3);
		z-index: 40;
	}

	.drawer {
		position: fixed;
		bottom: 0;
		left: 0;
		right: 0;
		z-index: 50;
		background: var(--surface);
		border-radius: var(--radius-lg) var(--radius-lg) 0 0;
		border-top: 1px solid var(--border);
		transform: translateY(100%);
		transition: transform var(--transition);
		max-height: 88dvh;
		display: flex;
		flex-direction: column;
		padding-bottom: env(safe-area-inset-bottom, 0);
	}

	.drawer.open {
		transform: translateY(0);
	}

	.drawer-handle {
		width: 36px;
		height: 4px;
		border-radius: 2px;
		background: var(--border-mid);
		margin: 10px auto 0;
		flex-shrink: 0;
	}

	.drawer-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 16px 20px 8px;
		flex-shrink: 0;
	}

	h2 {
		font-size: 17px;
		font-weight: 600;
		color: var(--text-1);
	}

	.close-btn {
		width: var(--touch);
		height: var(--touch);
		display: flex;
		align-items: center;
		justify-content: center;
		background: none;
		border: none;
		color: var(--text-2);
		border-radius: 50%;
	}

	.drawer-body {
		overflow-y: auto;
		padding: 4px 20px 16px;
		display: flex;
		flex-direction: column;
		gap: 24px;
	}

	.section-title {
		font-size: 13px;
		font-weight: 600;
		color: var(--text-3);
		text-transform: uppercase;
		letter-spacing: 0.06em;
		margin-bottom: 10px;
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	.score-val {
		font-size: 15px;
		font-weight: 600;
		color: var(--calm);
		text-transform: none;
		letter-spacing: 0;
	}

	.tag-group {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.filter-tag {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 8px 14px;
		border-radius: var(--radius-pill);
		border: 1.5px solid var(--border);
		background: none;
		font-size: 14px;
		color: var(--text-2);
		transition: all var(--transition);
		min-height: var(--touch);
	}

	.filter-tag.active {
		border-color: var(--calm);
		background: var(--calm-light);
		color: var(--calm);
		font-weight: 500;
	}

	.hint {
		font-size: 12px;
		color: var(--text-3);
		margin-bottom: 10px;
	}

	.score-slider {
		width: 100%;
		accent-color: var(--calm);
	}

	.slider-labels {
		display: flex;
		justify-content: space-between;
		font-size: 11px;
		color: var(--text-3);
		margin-top: 4px;
	}

	.drawer-footer {
		display: flex;
		gap: 10px;
		padding: 12px 20px 16px;
		border-top: 1px solid var(--border);
		flex-shrink: 0;
	}

	.reset-btn {
		flex: 1;
		height: 48px;
		border-radius: var(--radius-md);
		border: 1.5px solid var(--border);
		background: none;
		font-size: 15px;
		color: var(--text-2);
	}

	.apply-btn {
		flex: 2;
		height: 48px;
		border-radius: var(--radius-md);
		border: none;
		background: var(--calm);
		color: white;
		font-size: 15px;
		font-weight: 500;
	}
</style>
