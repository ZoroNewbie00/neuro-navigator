<script lang="ts">
	import { onMount } from 'svelte';
	import { apiFetch } from '$lib/api/client';

	export let locationId: string;

	interface HeatCell { day: number; hour: number; score: number; label: string; }
	interface HeatData { heatmap: HeatCell[]; quietest: { day: string; hour: number; score: number; label: string } }

	let data: HeatData | null = null;
	let loading = true;
	let error = false;

	const DAYS  = ['Sun','Mon','Tue','Wed','Thu','Fri','Sat'];
	const HOURS = Array.from({ length: 24 }, (_, i) =>
		i === 0 ? '12a' : i < 12 ? `${i}a` : i === 12 ? '12p' : `${i - 12}p`
	);

	onMount(async () => {
		try {
			data = await apiFetch<HeatData>(`/ml/trends/${locationId}/heatmap`);
		} catch {
			error = true;
		} finally {
			loading = false;
		}
	});

	function cellColor(score: number): string {
		if (score <= 20) return '#2D6A4F';
		if (score <= 35) return '#5A8A6A';
		if (score <= 50) return '#95B89A';
		if (score <= 65) return '#C4923A';
		if (score <= 80) return '#B05050';
		return '#8B3030';
	}

	function cellByDayHour(day: number, hour: number): HeatCell | undefined {
		return data?.heatmap.find((c) => c.day === day && c.hour === hour);
	}
</script>

<div class="heatmap-wrap">
	{#if loading}
		<p class="state-msg" aria-live="polite">Analysing patterns…</p>
	{:else if error || !data}
		<p class="state-msg">Not enough data yet — check back after more reports.</p>
	{:else}
		<div class="quietest-hint" role="status">
			Typically quietest: <strong>{data.quietest.day} at {data.quietest.hour}:00</strong>
			— predicted score {data.quietest.score}
		</div>

		<div class="grid-wrap" role="img" aria-label="Weekly sensory trend heatmap">
			<!-- hour labels row -->
			<div class="grid" style="--cols: {HOURS.length + 1}">
				<div class="corner-cell" aria-hidden="true" />
				{#each HOURS as h, i}
					<div class="hour-label" aria-hidden="true">
						{i % 3 === 0 ? h : ''}
					</div>
				{/each}

				<!-- day rows -->
				{#each DAYS as day, dayIdx}
					<div class="day-label" aria-hidden="true">{day}</div>
					{#each HOURS as _, hourIdx}
						{@const cell = cellByDayHour(dayIdx, hourIdx)}
						<div
							class="cell"
							style="background: {cell ? cellColor(cell.score) : '#e8e5e0'}"
							title="{day} {HOURS[hourIdx]}:00 — {cell?.label ?? 'no data'} ({cell?.score ?? '?'})"
							role="presentation"
						/>
					{/each}
				{/each}
			</div>
		</div>

		<div class="legend" aria-label="Heatmap legend">
			{#each [['Very calm','#2D6A4F'],['Calm','#5A8A6A'],['Moderate','#C4923A'],['Busy','#B05050']] as [l,c]}
				<div class="legend-item">
					<span class="legend-swatch" style="background: {c}" aria-hidden="true" />
					<span>{l}</span>
				</div>
			{/each}
		</div>
	{/if}
</div>

<style>
	.heatmap-wrap { padding-bottom: 8px; }

	.state-msg {
		font-size: 14px;
		color: var(--text-3);
		padding: 24px 0;
		text-align: center;
	}

	.quietest-hint {
		font-size: 13px;
		color: var(--text-2);
		background: var(--calm-light);
		border-radius: var(--radius-sm);
		padding: 8px 12px;
		margin-bottom: 14px;
	}

	.quietest-hint strong { color: var(--calm); }

	.grid-wrap { overflow-x: auto; }

	.grid {
		display: grid;
		grid-template-columns: 28px repeat(24, 1fr);
		gap: 2px;
		min-width: 480px;
	}

	.corner-cell { width: 28px; }

	.hour-label {
		font-size: 9px;
		color: var(--text-3);
		text-align: center;
	}

	.day-label {
		font-size: 10px;
		color: var(--text-3);
		display: flex;
		align-items: center;
	}

	.cell {
		height: 14px;
		border-radius: 2px;
		transition: opacity 200ms;
	}

	.cell:hover { opacity: 0.75; }

	.legend {
		display: flex;
		gap: 14px;
		margin-top: 10px;
		flex-wrap: wrap;
	}

	.legend-item {
		display: flex;
		align-items: center;
		gap: 5px;
		font-size: 11px;
		color: var(--text-2);
	}

	.legend-swatch {
		width: 10px;
		height: 10px;
		border-radius: 2px;
		flex-shrink: 0;
	}
</style>
