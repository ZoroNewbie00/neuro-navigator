<script lang="ts">
	import { createEventDispatcher } from 'svelte';
	import type { Location } from '$lib/stores/sensoryStore';
	import { scoreColor } from '$lib/stores/sensoryStore';
	import { apiFetch } from '$lib/api/client';

	export let location: Location;

	const dispatch = createEventDispatcher<{ favourited: string }>();

	function scoreLabel(s: number) {
		if (s <= 25) return { text: 'Very calm', color: '#5A8A6A' };
		if (s <= 45) return { text: 'Calm',      color: '#7AAE82' };
		if (s <= 65) return { text: 'Moderate',  color: '#C4923A' };
		return           { text: 'Busy',         color: '#B05050' };
	}

	async function toggleFavourite() {
		try {
			if (location.is_favourite) {
				await apiFetch(`/favourites/${location.id}`, { method: 'DELETE' });
			} else {
				await apiFetch('/favourites', {
					method: 'POST',
					body: JSON.stringify({ location_id: location.id }),
				});
			}
			dispatch('favourited', location.id);
		} catch (e) {
			console.error('favourite toggle failed:', e);
		}
	}

	$: label = scoreLabel(location.current_score);
</script>

<article
	class="card"
	role="article"
	aria-label="{location.name} — sensory score {location.current_score} out of 100"
>
	<!-- score bar across the top — width represents intensity -->
	<div
		class="score-bar"
		style="width: {location.current_score}%; background: {label.color}"
		role="presentation"
		aria-hidden="true"
	/>

	<div class="body">
		<div class="header">
			<div class="info">
				<h3 class="name">{location.name}</h3>
				<p class="meta">
					{location.category}
					{#if location.distance_m}
						· {location.distance_m < 1000
							? `${Math.round(location.distance_m)}m`
							: `${(location.distance_m / 1000).toFixed(1)}km`} away
					{/if}
				</p>
			</div>

			<button
				class="fav-btn"
				on:click|stopPropagation={toggleFavourite}
				aria-label={location.is_favourite ? 'Remove from favourites' : 'Save to favourites'}
				aria-pressed={location.is_favourite}
			>
				<svg
					width="22"
					height="22"
					viewBox="0 0 24 24"
					fill={location.is_favourite ? '#C4923A' : 'none'}
					stroke="#C4923A"
					stroke-width="1.8"
					stroke-linecap="round"
					stroke-linejoin="round"
				>
					<polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2" />
				</svg>
			</button>
		</div>

		<!-- score pill -->
		<div class="score-row">
			<span class="score-pill" style="color: {label.color}; background: {label.color}1a">
				{location.current_score} — {label.text}
			</span>
			{#if location.last_report_ago}
				<span class="updated">{location.last_report_ago}</span>
			{/if}
		</div>

		<!-- sensory tags -->
		{#if location.active_tags?.length}
			<ul class="tags" role="list" aria-label="Sensory conditions">
				{#each location.active_tags as tag}
					<li class="tag" role="listitem">
						<span aria-hidden="true">{tag.icon}</span>
						{tag.label}
					</li>
				{/each}
			</ul>
		{/if}

		<!-- AI briefing — if available -->
		{#if location.ai_briefing}
			<p class="briefing" aria-label="AI sensory briefing">
				{location.ai_briefing}
			</p>
		{/if}
	</div>
</article>

<style>
	.card {
		background: var(--surface);
		border-radius: var(--radius-lg);
		border: 1px solid var(--border);
		overflow: hidden;
		transition: transform var(--transition), border-color var(--transition);
	}

	.card:hover {
		transform: translateY(-1px);
		border-color: var(--border-mid);
	}

	.score-bar {
		height: 3px;
		min-width: 4px;
		transition: width 500ms ease;
	}

	.body {
		padding: 14px 16px 16px;
	}

	.header {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 8px;
	}

	.info { flex: 1; min-width: 0; }

	.name {
		font-size: 17px;
		font-weight: 600;
		color: var(--text-1);
		margin: 0;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.meta {
		font-size: 13px;
		color: var(--text-3);
		margin: 2px 0 0;
		text-transform: capitalize;
	}

	.fav-btn {
		width: var(--touch);
		height: var(--touch);
		display: flex;
		align-items: center;
		justify-content: center;
		background: none;
		border: none;
		border-radius: 50%;
		flex-shrink: 0;
		transition: background var(--transition);
	}

	.fav-btn:hover { background: rgba(196, 146, 58, 0.1); }

	.score-row {
		display: flex;
		align-items: center;
		gap: 8px;
		margin: 10px 0 8px;
	}

	.score-pill {
		font-size: 12px;
		font-weight: 500;
		padding: 3px 10px;
		border-radius: var(--radius-pill);
	}

	.updated {
		font-size: 11px;
		color: var(--text-3);
	}

	.tags {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
		list-style: none;
		margin: 0 0 10px;
	}

	.tag {
		display: flex;
		align-items: center;
		gap: 4px;
		font-size: 12px;
		padding: 3px 9px;
		border-radius: var(--radius-pill);
		background: var(--calm-light);
		color: var(--calm);
		font-weight: 500;
	}

	.briefing {
		font-size: 13px;
		line-height: 1.6;
		color: var(--text-2);
		background: rgba(90, 138, 106, 0.07);
		border-left: 2.5px solid var(--calm);
		padding: 8px 12px;
		border-radius: 0 var(--radius-sm) var(--radius-sm) 0;
		margin: 0;
	}
</style>
