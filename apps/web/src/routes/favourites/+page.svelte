<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { apiFetch } from '$lib/api/client';

	interface Fav {
		location_id: string;
		location_name: string;
		category: string;
		lat: number;
		lng: number;
		current_score: number;
		score_label: string;
		personal_note?: string;
		typical_quiet_window?: string;
		added_at: string;
	}

	let favs: Fav[] = [];
	let loading = true;
	let removing = new Set<string>();

	onMount(async () => {
		try {
			favs = await apiFetch<Fav[]>('/favourites');
		} finally {
			loading = false;
		}
	});

	async function remove(id: string) {
		removing = new Set([...removing, id]);
		await apiFetch(`/favourites/${id}`, { method: 'DELETE' });
		favs = favs.filter((f) => f.location_id !== id);
		removing.delete(id);
		removing = new Set(removing);
	}

	function scoreColor(s: number) {
		if (s <= 25) return '#5A8A6A';
		if (s <= 45) return '#7AAE82';
		if (s <= 65) return '#C4923A';
		return '#B05050';
	}

	$: sorted = [...favs].sort((a, b) => a.current_score - b.current_score);
</script>

<svelte:head><title>Saved places — Neuro Navigator</title></svelte:head>

<div class="page">
	<header class="page-header">
		<h1>Saved places</h1>
		<p class="sub">Sorted by how calm they are right now</p>
	</header>

	{#if loading}
		<div class="loading" aria-live="polite">Loading your saved places…</div>
	{:else if sorted.length === 0}
		<div class="empty">
			<p>No saved places yet.</p>
			<p>Tap the ★ on any location to save it here.</p>
			<button class="go-map" on:click={() => goto('/')}>Go to map</button>
		</div>
	{:else}
		<ul class="fav-list" role="list">
			{#each sorted as fav}
				<li class="fav-card" role="listitem">
					<!-- score strip -->
					<div
						class="strip"
						style="background: {scoreColor(fav.current_score)}"
						role="presentation"
						aria-hidden="true"
					/>

					<div class="card-body">
						<div class="card-top">
							<div class="card-info">
								<h2 class="fav-name">{fav.location_name}</h2>
								<p class="fav-meta">{fav.category}</p>
							</div>

							<div class="score-badge" style="color: {scoreColor(fav.current_score)}; background: {scoreColor(fav.current_score)}1a">
								{fav.current_score}
							</div>
						</div>

						{#if fav.personal_note}
							<p class="note">📝 {fav.personal_note}</p>
						{/if}

						{#if fav.typical_quiet_window}
							<p class="quiet-hint">Typically quietest: {fav.typical_quiet_window}</p>
						{/if}

						<div class="card-actions">
							<button
								class="view-btn"
								on:click={() => goto(`/?highlight=${fav.location_id}`)}
							>View on map</button>

							<button
								class="remove-btn"
								on:click={() => remove(fav.location_id)}
								disabled={removing.has(fav.location_id)}
								aria-label="Remove {fav.location_name} from favourites"
							>
								{removing.has(fav.location_id) ? '…' : '✕'}
							</button>
						</div>
					</div>
				</li>
			{/each}
		</ul>
	{/if}
</div>

<style>
	.page {
		padding: 16px;
		max-width: 600px;
		margin: 0 auto;
	}

	.page-header { margin-bottom: 20px; }

	h1 {
		font-size: 22px;
		font-weight: 600;
		color: var(--text-1);
		margin: 0;
	}

	.sub {
		font-size: 14px;
		color: var(--text-3);
		margin: 4px 0 0;
	}

	.loading, .empty {
		padding: 48px 0;
		text-align: center;
		color: var(--text-3);
		font-size: 15px;
		display: flex;
		flex-direction: column;
		gap: 8px;
		align-items: center;
	}

	.go-map {
		margin-top: 8px;
		padding: 10px 24px;
		border-radius: var(--radius-md);
		background: var(--calm);
		color: white;
		border: none;
		font-size: 15px;
	}

	.fav-list {
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.fav-card {
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-lg);
		overflow: hidden;
		display: flex;
	}

	.strip {
		width: 4px;
		flex-shrink: 0;
	}

	.card-body {
		padding: 14px 16px;
		flex: 1;
		min-width: 0;
	}

	.card-top {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 10px;
	}

	.card-info { min-width: 0; flex: 1; }

	.fav-name {
		font-size: 16px;
		font-weight: 600;
		margin: 0;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.fav-meta {
		font-size: 13px;
		color: var(--text-3);
		margin: 2px 0 0;
		text-transform: capitalize;
	}

	.score-badge {
		font-size: 18px;
		font-weight: 700;
		padding: 4px 10px;
		border-radius: var(--radius-sm);
		flex-shrink: 0;
	}

	.note {
		font-size: 13px;
		color: var(--text-2);
		margin: 10px 0 0;
		line-height: 1.5;
	}

	.quiet-hint {
		font-size: 12px;
		color: var(--calm);
		margin: 6px 0 0;
	}

	.card-actions {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-top: 12px;
	}

	.view-btn {
		font-size: 13px;
		color: var(--calm);
		background: var(--calm-light);
		border: none;
		padding: 7px 16px;
		border-radius: var(--radius-pill);
		font-weight: 500;
	}

	.remove-btn {
		width: 36px; height: 36px;
		border-radius: 50%;
		background: none;
		border: 1px solid var(--border);
		color: var(--text-3);
		font-size: 13px;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.remove-btn:disabled { opacity: 0.4; }
</style>
