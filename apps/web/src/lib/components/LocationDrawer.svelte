<script lang="ts">
	import { createEventDispatcher, onMount } from 'svelte';
	import { apiFetch } from '$lib/api/client';
	import TrendHeatmap from './TrendHeatmap.svelte';
	import ReportForm from './ReportForm.svelte';

	export let locationId: string;

	const dispatch = createEventDispatcher();

	type Tab = 'info' | 'report' | 'trends';

	let location: any = null;
	let reports: any[] = [];
	let tab: Tab = 'info';
	const tabs: [Tab, string][] = [['info','Info'], ['report','Report'], ['trends','Trends']];
	let loading = true;

	onMount(async () => {
		try {
			[location, reports] = await Promise.all([
				apiFetch<any>(`/locations/${locationId}`),
				apiFetch<any[]>(`/reports/${locationId}`),
			]);

			// fetch AI briefing if no reports yet cached one
			if (!location.ai_briefing && reports.length > 0) {
				const res = await apiFetch<{ briefing: string }>('/ai/briefing', {
					method: 'POST',
					body: JSON.stringify({ location_id: locationId, recent_reports: reports.slice(0, 8) }),
				});
				location = { ...location, ai_briefing: res.briefing };
			}
		} finally {
			loading = false;
		}
	});

	function scoreColor(s: number) {
		if (s <= 25) return '#5A8A6A';
		if (s <= 45) return '#7AAE82';
		if (s <= 65) return '#C4923A';
		return '#B05050';
	}
</script>

<div
	class="drawer-wrap"
	role="presentation"
	on:click|self={() => dispatch('close')}
	on:keydown={(e) => e.key === 'Escape' && dispatch('close')}
>
	<div
		class="drawer"
		role="dialog"
		aria-modal="true"
		aria-label={location?.name ?? 'Location details'}
	>
		<div class="handle" aria-hidden="true" />

		{#if loading}
			<div class="loading-state" aria-live="polite">Loading...</div>
		{:else if location}
			<div class="drawer-header">
				<div>
					<h2 class="loc-name">{location.name}</h2>
					<p class="loc-meta">{location.category}{location.address ? ` · ${location.address}` : ''}</p>
				</div>
				<button class="close-btn" on:click={() => dispatch('close')} aria-label="Close">
					<svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5">
						<line x1="2" y1="2" x2="14" y2="14" /><line x1="14" y1="2" x2="2" y2="14" />
					</svg>
				</button>
			</div>

			<!-- score banner -->
			<div class="score-banner" style="--score-color: {scoreColor(location.live_scores?.overall ?? 50)}">
				<span class="score-num">{location.live_scores?.overall ?? '?'}</span>
				<span class="score-label">/100</span>
			</div>

			<!-- tabs -->
			<div class="tabs" role="tablist">
				{#each tabs as [id, label]}
					<button
						class="tab"
						class:active={tab === id}
						role="tab"
						aria-selected={tab === id}
						on:click={() => (tab = id)}
					>{label}</button>
				{/each}
			</div>

			<div class="drawer-body">
				{#if tab === 'info'}
					{#if location.ai_briefing}
						<p class="briefing">{location.ai_briefing}</p>
					{/if}

					<h3 class="section-title">Recent reports</h3>
					{#if reports.length === 0}
						<p class="empty-state">No reports yet. Be the first to check in!</p>
					{:else}
						{#each reports.slice(0, 5) as r}
							<div class="report-row">
								<span class="report-score" style="color: {scoreColor(r.sensory_score)}">{r.sensory_score}</span>
								<div class="report-tags">
									<span>{r.sound_level.replace('_', ' ')}</span>
									<span>{r.crowd_level}</span>
									<span>{r.lighting_type.replace('_', ' ')}</span>
								</div>
								<span class="report-time">{r.reported_at}</span>
							</div>
						{/each}
					{/if}
				{:else if tab === 'report'}
					<ReportForm {locationId} on:submitted={() => (tab = 'info')} />
				{:else if tab === 'trends'}
					<TrendHeatmap {locationId} />
				{/if}
			</div>
		{/if}
	</div>
</div>

<style>
	.drawer-wrap {
		position: fixed;
		inset: 0;
		z-index: 30;
		display: flex;
		align-items: flex-end;
	}

	.drawer {
		width: 100%;
		background: var(--surface);
		border-radius: var(--radius-lg) var(--radius-lg) 0 0;
		border-top: 1px solid var(--border);
		max-height: 75dvh;
		display: flex;
		flex-direction: column;
		animation: slide-up 280ms cubic-bezier(0.4, 0, 0.2, 1);
		padding-bottom: env(safe-area-inset-bottom, 0);
	}

	@keyframes slide-up {
		from { transform: translateY(100%); }
		to   { transform: translateY(0); }
	}

	.handle {
		width: 36px; height: 4px;
		background: var(--border-mid);
		border-radius: 2px;
		margin: 10px auto 0;
		flex-shrink: 0;
	}

	.drawer-header {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		padding: 12px 18px 8px;
		flex-shrink: 0;
	}

	.loc-name { font-size: 18px; font-weight: 600; margin: 0; }
	.loc-meta { font-size: 13px; color: var(--text-3); margin: 2px 0 0; text-transform: capitalize; }

	.close-btn {
		width: 36px; height: 36px;
		display: flex; align-items: center; justify-content: center;
		background: none; border: none;
		color: var(--text-2); border-radius: 50%;
	}

	.score-banner {
		display: flex;
		align-items: baseline;
		gap: 2px;
		padding: 6px 18px 10px;
		flex-shrink: 0;
	}

	.score-num {
		font-size: 36px;
		font-weight: 700;
		color: var(--score-color);
		line-height: 1;
	}

	.score-label { font-size: 16px; color: var(--text-3); }

	.tabs {
		display: flex;
		border-bottom: 1px solid var(--border);
		padding: 0 18px;
		flex-shrink: 0;
	}

	.tab {
		padding: 10px 16px;
		font-size: 14px;
		font-weight: 500;
		color: var(--text-3);
		background: none;
		border: none;
		border-bottom: 2px solid transparent;
		margin-bottom: -1px;
		transition: color var(--transition), border-color var(--transition);
	}

	.tab.active {
		color: var(--calm);
		border-bottom-color: var(--calm);
	}

	.drawer-body {
		overflow-y: auto;
		padding: 16px 18px;
		flex: 1;
	}

	.briefing {
		font-size: 14px;
		line-height: 1.65;
		color: var(--text-2);
		background: rgba(90, 138, 106, 0.07);
		border-left: 2.5px solid var(--calm);
		padding: 10px 12px;
		border-radius: 0 var(--radius-sm) var(--radius-sm) 0;
		margin: 0 0 16px;
	}

	.section-title {
		font-size: 12px;
		font-weight: 600;
		color: var(--text-3);
		text-transform: uppercase;
		letter-spacing: 0.06em;
		margin-bottom: 10px;
	}

	.report-row {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 8px 0;
		border-bottom: 1px solid var(--border);
		font-size: 13px;
	}

	.report-score {
		font-size: 18px;
		font-weight: 700;
		min-width: 32px;
	}

	.report-tags {
		flex: 1;
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
		color: var(--text-2);
		text-transform: capitalize;
	}

	.report-tags span::after { content: ' ·'; }
	.report-tags span:last-child::after { content: ''; }

	.report-time { font-size: 11px; color: var(--text-3); white-space: nowrap; }

	.empty-state { font-size: 14px; color: var(--text-3); }
	.loading-state { padding: 40px; text-align: center; color: var(--text-3); }
</style>
