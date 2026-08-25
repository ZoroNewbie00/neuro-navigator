<script lang="ts">
	import { onMount, onDestroy, createEventDispatcher } from 'svelte';
	import mapboxgl from 'mapbox-gl';
	import { userLocation, scoreColor } from '$lib/stores/sensoryStore';
	import type { Location } from '$lib/stores/sensoryStore';

	export let locations: Location[] = [];
	export let loading = false;
	export let highlighted: string[] = [];

	const dispatch = createEventDispatcher<{ selectLocation: string }>();

	let mapContainer: HTMLDivElement;
	let map: mapboxgl.Map;
	let markers: Map<string, mapboxgl.Marker> = new Map();
	let userMarker: mapboxgl.Marker | null = null;

	mapboxgl.accessToken = import.meta.env.VITE_MAPBOX_TOKEN ?? '';

	onMount(() => {
		map = new mapboxgl.Map({
			container: mapContainer,
			style: 'mapbox://styles/mapbox/light-v11',
			center: [$userLocation.lng, $userLocation.lat],
			zoom: 13,
			attributionControl: false,
		});

		map.addControl(new mapboxgl.AttributionControl({ compact: true }), 'bottom-left');

		// user dot
		const dotEl = document.createElement('div');
		dotEl.className = 'user-dot';
		userMarker = new mapboxgl.Marker({ element: dotEl })
			.setLngLat([$userLocation.lng, $userLocation.lat])
			.addTo(map);

		// track location changes
		const unsub = userLocation.subscribe((loc) => {
			userMarker?.setLngLat([loc.lng, loc.lat]);
		});

		return unsub;
	});

	onDestroy(() => map?.remove());

	// re-render pins whenever locations list changes
	$: if (map && locations) {
		updateMarkers(locations);
	}

	$: if (highlighted.length && map) {
		highlighted.forEach((id) => {
			const m = markers.get(id);
			if (m) {
				const el = m.getElement();
				el.classList.add('highlighted');
				setTimeout(() => el.classList.remove('highlighted'), 3000);
			}
		});
	}

	function updateMarkers(locs: Location[]) {
		// remove markers for locations no longer in list
		const currentIds = new Set(locs.map((l) => l.id));
		markers.forEach((marker, id) => {
			if (!currentIds.has(id)) {
				marker.remove();
				markers.delete(id);
			}
		});

		// add or update
		locs.forEach((loc) => {
			if (markers.has(loc.id)) {
				// update color if score changed
				const el = markers.get(loc.id)!.getElement();
				el.style.setProperty('--pin-color', scoreColor(loc.current_score));
				return;
			}

			const el = document.createElement('button');
			el.className = 'map-pin';
			el.style.setProperty('--pin-color', scoreColor(loc.current_score));
			el.setAttribute('aria-label', `${loc.name} — ${loc.score_label}`);
			el.innerHTML = `<span class="pin-score">${loc.current_score}</span>`;

			el.addEventListener('click', () => dispatch('selectLocation', loc.id));

			const marker = new mapboxgl.Marker({ element: el, anchor: 'bottom' })
				.setLngLat([loc.lng, loc.lat])
				.addTo(map);

			markers.set(loc.id, marker);
		});
	}
</script>

<div class="map-wrap">
	<div bind:this={mapContainer} class="map" role="application" aria-label="Sensory map of nearby locations" />

	{#if loading}
		<div class="map-loading" aria-live="polite" aria-label="Loading locations">
			<span class="loading-dot" />
			<span class="loading-dot" />
			<span class="loading-dot" />
		</div>
	{/if}
</div>

<style>
	.map-wrap {
		position: relative;
		flex: 1;
		min-height: 0;
	}

	.map {
		width: 100%;
		height: 100%;
	}

	/* custom pin */
	:global(.map-pin) {
		width: 40px;
		height: 40px;
		border-radius: 50% 50% 50% 0;
		transform: rotate(-45deg);
		background: var(--pin-color, #5a8a6a);
		border: 2px solid white;
		cursor: pointer;
		display: flex;
		align-items: center;
		justify-content: center;
		transition: transform 200ms;
		box-shadow: 0 2px 8px rgba(0, 0, 0, 0.15);
	}

	:global(.map-pin:hover) {
		transform: rotate(-45deg) scale(1.15);
	}

	:global(.map-pin.highlighted) {
		animation: pin-pulse 0.6s ease-out 3;
	}

	:global(.pin-score) {
		transform: rotate(45deg);
		font-size: 11px;
		font-weight: 600;
		color: white;
		line-height: 1;
	}

	/* user location dot — gentle pulse */
	:global(.user-dot) {
		width: 14px;
		height: 14px;
		border-radius: 50%;
		background: #4A90D9;
		border: 2.5px solid white;
		box-shadow: 0 0 0 4px rgba(74, 144, 217, 0.2);
		animation: user-pulse 2.5s ease-in-out infinite;
	}

	@keyframes user-pulse {
		0%, 100% { box-shadow: 0 0 0 4px rgba(74, 144, 217, 0.2); }
		50%       { box-shadow: 0 0 0 8px rgba(74, 144, 217, 0.08); }
	}

	@keyframes pin-pulse {
		0%   { transform: rotate(-45deg) scale(1); }
		50%  { transform: rotate(-45deg) scale(1.3); }
		100% { transform: rotate(-45deg) scale(1); }
	}

	.map-loading {
		position: absolute;
		top: 70px;
		left: 50%;
		transform: translateX(-50%);
		display: flex;
		gap: 5px;
		background: var(--surface);
		padding: 8px 14px;
		border-radius: var(--radius-pill);
		border: 1px solid var(--border);
	}

	.loading-dot {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: var(--calm);
		animation: bounce 1.1s infinite;
	}

	.loading-dot:nth-child(2) { animation-delay: 0.15s; }
	.loading-dot:nth-child(3) { animation-delay: 0.3s; }

	@keyframes bounce {
		0%, 80%, 100% { transform: translateY(0); }
		40%           { transform: translateY(-5px); }
	}
</style>
