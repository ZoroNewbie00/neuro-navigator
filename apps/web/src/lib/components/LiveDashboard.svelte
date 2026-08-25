<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { goto } from '$app/navigation';
	import ScoreBadge from './ScoreBadge.svelte';

	interface CalmLocation {
		id: string;
		name?: string;
		score: number;
	}

	let locations: CalmLocation[] = [];
	let ws: WebSocket | null = null;
	let connected = false;

	onMount(() => {
		const wsUrl = (import.meta.env.VITE_WS_URL ?? 'ws://localhost:8080').replace('http', 'ws');
		ws = new WebSocket(`${wsUrl}/api/ws/dashboard`);

		ws.onopen = () => { connected = true; };
		ws.onclose = () => { connected = false; };

		ws.onmessage = (event) => {
			try {
				const data = JSON.parse(event.data);
				if (data.type === 'initial') {
					locations = data.locations ?? [];
				} else if (data.location_id) {
					// live update — replace or add
					const idx = locations.findIndex((l) => l.id === data.location_id);
					if (idx >= 0) {
						locations[idx] = { ...locations[idx], score: data.new_score };
						locations = [...locations];
					} else {
						locations = [...locations, { id: data.location_id, score: data.new_score }];
					}
					// keep sorted by score
					locations.sort((a, b) => a.score - b.score);
				}
			} catch { /* ignore malformed messages */ }
		};
	});

	onDestroy(() => ws?.close());
</script>

<div class="dashboard">
	<div class="header">
		<h2>Calm right now</h2>
		<span class="live-dot" class:connected aria-hidden="true" />
		<span class="live-label" aria-live="polite">{connected ? 'Live' : 'Connecting…'}</span>
	</div>

	{#if locations.length === 0}
		<p class="empty">No check-ins yet in this area. Submit the first report!</p>
	{:else}
		<ul class="list" role="list">
			{#each locations.slice(0, 8) as loc, i}
				<li class="item" role="listitem">
					<span class="rank" aria-hidden="true">{i + 1}</span>
					<div class="item-info">
						<p class="item-name">{loc.name ?? `Location ${loc.id.slice(0, 6)}`}</p>
					</div>
					<ScoreBadge score={loc.score} size="sm" />
					<button
						class="view-btn"
						on:click={() => goto(`/?highlight=${loc.id}`)}
						aria-label="View {loc.name ?? 'location'} on map"
					>→</button>
				</li>
			{/each}
		</ul>
	{/if}
</div>

<style>
	.dashboard {
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-lg);
		padding: 16px;
	}

	.header {
		display: flex;
		align-items: center;
		gap: 7px;
		margin-bottom: 14px;
	}

	h2 { font-size: 15px; font-weight: 600; margin: 0; flex: 1; }

	.live-dot {
		width: 8px; height: 8px;
		border-radius: 50%;
		background: var(--border-mid);
		transition: background var(--transition);
	}

	.live-dot.connected { background: var(--calm); }

	.live-label { font-size: 12px; color: var(--text-3); }

	.empty { font-size: 14px; color: var(--text-3); }

	.list { list-style: none; display: flex; flex-direction: column; gap: 1px; }

	.item {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 8px 4px;
		border-bottom: 1px solid var(--border);
	}

	.item:last-child { border-bottom: none; }

	.rank {
		font-size: 12px;
		color: var(--text-3);
		min-width: 16px;
		text-align: right;
	}

	.item-info { flex: 1; min-width: 0; }

	.item-name {
		font-size: 14px;
		font-weight: 500;
		margin: 0;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.view-btn {
		background: none;
		border: none;
		color: var(--calm);
		font-size: 16px;
		padding: 4px 8px;
		border-radius: var(--radius-sm);
	}

	.view-btn:hover { background: var(--calm-light); }
</style>
