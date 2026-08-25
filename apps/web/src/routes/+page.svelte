<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/stores';
	import SensoryMap from '$lib/components/SensoryMap.svelte';
	import FilterDrawer from '$lib/components/FilterDrawer.svelte';
	import LocationDrawer from '$lib/components/LocationDrawer.svelte';
	import AISearchBar from '$lib/components/AISearchBar.svelte';
	import {
		locationsData,
		locationsLoading,
		selectedLocationId,
		userLocation,
		highlightedIds,
	} from '$lib/stores/sensoryStore';

	let filterOpen = false;
	let mapReady = false;

	onMount(() => {
		// get user's real location
		navigator.geolocation?.getCurrentPosition((pos) => {
			userLocation.set({ lat: pos.coords.latitude, lng: pos.coords.longitude });
		});

		// handle ?highlight= query param (from chat responses)
		const h = $page.url.searchParams.get('highlight');
		if (h) highlightedIds.set(h.split(','));

		mapReady = true;
	});
</script>

<svelte:head>
	<title>Neuro Navigator — Find calm places</title>
</svelte:head>

<div class="map-page">
	<div class="top-bar">
		<AISearchBar />
		<button
			class="filter-btn"
			on:click={() => (filterOpen = true)}
			aria-label="Open sensory filters"
			aria-expanded={filterOpen}
		>
			<svg width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5">
				<line x1="3" y1="5" x2="15" y2="5" />
				<line x1="5" y1="9" x2="13" y2="9" />
				<line x1="7" y1="13" x2="11" y2="13" />
			</svg>
			Filter
		</button>
	</div>

	{#if mapReady}
		<SensoryMap
			locations={$locationsData}
			loading={$locationsLoading}
			highlighted={$highlightedIds}
			on:selectLocation={(e) => selectedLocationId.set(e.detail)}
		/>
	{/if}

	<FilterDrawer bind:open={filterOpen} />

	{#if $selectedLocationId}
		<LocationDrawer
			locationId={$selectedLocationId}
			on:close={() => selectedLocationId.set(null)}
		/>
	{/if}
</div>

<style>
	.map-page {
		position: relative;
		height: 100%;
		display: flex;
		flex-direction: column;
	}

	.top-bar {
		position: absolute;
		top: 12px;
		left: 12px;
		right: 12px;
		z-index: 10;
		display: flex;
		gap: 8px;
	}

	.filter-btn {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 0 14px;
		height: 44px;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		color: var(--text-2);
		font-size: 14px;
		font-weight: 500;
		white-space: nowrap;
		flex-shrink: 0;
		transition: border-color var(--transition);
	}

	.filter-btn:hover {
		border-color: var(--calm);
		color: var(--calm);
	}
</style>
