<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import mapboxgl from 'mapbox-gl';
	import { guardianStore } from '$lib/stores/guardianStore';
	import { apiFetch } from '$lib/api/client';

	mapboxgl.accessToken = import.meta.env.VITE_MAPBOX_TOKEN ?? '';

	// setup form state
	let setupMode = !$guardianStore.enabled;
	let guardianName = '';
	let guardianPhone = '';
	let setupSaving = false;
	let setupError = '';

	// map state (guardian view)
	let mapContainer: HTMLDivElement;
	let map: mapboxgl.Map;
	let userMarker: mapboxgl.Marker | null = null;
	let isOnline = false;
	let lastSeen = '';

	let pollInterval: ReturnType<typeof setInterval> | null = null;

	onMount(() => {
		if ($guardianStore.enabled) {
			initMap();
			startPolling();
		}
	});

	onDestroy(() => {
		map?.remove();
		if (pollInterval) clearInterval(pollInterval);
	});

	function initMap() {
		if (!mapContainer) return;
		map = new mapboxgl.Map({
			container: mapContainer,
			style: 'mapbox://styles/mapbox/light-v11',
			center: [72.8777, 19.076],
			zoom: 14,
		});
	}

	function startPolling() {
		pollInterval = setInterval(async () => {
			try {
				const res = await apiFetch<any>(`/guardian/live/${$guardianStore.sessionId}`);
				if (res.is_online) {
					isOnline = true;
					lastSeen = 'just now';
					updateMarker(res.lat, res.lng);
				} else {
					isOnline = false;
					lastSeen = 'offline';
				}
			} catch { /* silent */ }
		}, 8000);
	}

	function updateMarker(lat: number, lng: number) {
		if (!map) return;
		if (!userMarker) {
			const el = document.createElement('div');
			el.className = 'guardian-dot';
			userMarker = new mapboxgl.Marker({ element: el })
				.setLngLat([lng, lat])
				.addTo(map);
		} else {
			userMarker.setLngLat([lng, lat]);
		}
		map.easeTo({ center: [lng, lat], duration: 1200 });
	}

	async function saveSetup() {
		if (!guardianName.trim() || !guardianPhone.trim()) {
			setupError = 'Both name and phone are required.';
			return;
		}
		setupSaving = true;
		setupError = '';
		try {
			await guardianStore.setup(guardianName.trim(), guardianPhone.trim());
			setupMode = false;
			guardianStore.startSharing();
			initMap();
			startPolling();
		} catch (e) {
			setupError = 'Could not save guardian settings. Try again.';
		} finally {
			setupSaving = false;
		}
	}

	function toggleSharing() {
		if ($guardianStore.isSharing) {
			guardianStore.stopSharing();
		} else {
			guardianStore.startSharing();
		}
	}
</script>

<svelte:head><title>Guardian — Neuro Navigator</title></svelte:head>

<div class="page">
	{#if setupMode}
		<div class="setup-card">
			<div class="setup-icon" aria-hidden="true">🛡</div>
			<h1>Set up your guardian</h1>
			<p class="setup-desc">
				Add someone you trust. They'll receive a WhatsApp message if you press SOS,
				and can optionally track your location when you're out.
			</p>

			<div class="field">
				<label for="g-name">Guardian's name</label>
				<input
					id="g-name"
					type="text"
					bind:value={guardianName}
					placeholder="e.g. Mum, Priya, Rahul"
					autocomplete="name"
				/>
			</div>

			<div class="field">
				<label for="g-phone">WhatsApp number</label>
				<input
					id="g-phone"
					type="tel"
					bind:value={guardianPhone}
					placeholder="+91 98765 43210"
					autocomplete="tel"
				/>
				<p class="field-hint">Include country code. They'll get a WhatsApp message if you need help.</p>
			</div>

			{#if setupError}
				<p class="error" role="alert">{setupError}</p>
			{/if}

			<button class="save-btn" on:click={saveSetup} disabled={setupSaving}>
				{setupSaving ? 'Saving…' : 'Save guardian'}
			</button>
		</div>

	{:else}
		<header class="page-header">
			<div>
				<h1>Guardian</h1>
				<p class="sub">{$guardianStore.guardianName}</p>
			</div>
			<button class="edit-btn" on:click={() => (setupMode = true)}>Edit</button>
		</header>

		<!-- sharing toggle -->
		<div class="sharing-row">
			<div class="sharing-info">
				<p class="sharing-title">Location sharing</p>
				<p class="sharing-sub">
					{$guardianStore.isSharing ? 'Your guardian can see your location' : 'Not currently sharing'}
				</p>
			</div>
			<button
				class="toggle"
				class:on={$guardianStore.isSharing}
				on:click={toggleSharing}
				aria-label="{$guardianStore.isSharing ? 'Stop' : 'Start'} sharing location"
				role="switch"
				aria-checked={$guardianStore.isSharing}
			>
				<span class="toggle-thumb" />
			</button>
		</div>

		<!-- live map (guardian sees this when they view the app) -->
		<div class="map-section">
			<div class="map-label">
				<span>Live view</span>
				<span class="status-dot" class:online={isOnline} aria-hidden="true" />
				<span class="status-text" aria-live="polite">{isOnline ? `Live · ${lastSeen}` : 'Offline'}</span>
			</div>
			<div bind:this={mapContainer} class="mini-map" role="application" aria-label="Live location map" />
		</div>

		<div class="info-card">
			<h3>What your guardian receives</h3>
			<ul>
				<li>🆘 An instant WhatsApp message if you press SOS</li>
				<li>📍 Your last known location with a Google Maps link</li>
				<li>👥 An alert if a place you visit often suddenly gets crowded</li>
			</ul>
		</div>

		<p class="privacy-note">
			You control this completely. Your guardian never knows you set this up unless an alert is triggered,
			or you choose to tell them. You can remove it any time.
		</p>
	{/if}
</div>

<style>
	.page {
		padding: 20px 16px;
		max-width: 560px;
		margin: 0 auto;
	}

	/* setup card */
	.setup-card {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.setup-icon {
		font-size: 40px;
		margin-bottom: 4px;
	}

	h1 { font-size: 22px; font-weight: 600; margin: 0; }

	.setup-desc {
		font-size: 15px;
		color: var(--text-2);
		line-height: 1.6;
		margin: 0;
	}

	.field {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	label {
		font-size: 14px;
		font-weight: 500;
		color: var(--text-2);
	}

	input {
		height: 48px;
		padding: 0 14px;
		border: 1.5px solid var(--border);
		border-radius: var(--radius-md);
		background: var(--bg);
		font-family: var(--font);
		font-size: 15px;
		color: var(--text-1);
		transition: border-color var(--transition);
	}

	input:focus {
		outline: none;
		border-color: var(--calm);
	}

	.field-hint {
		font-size: 12px;
		color: var(--text-3);
		margin: 0;
	}

	.error {
		font-size: 14px;
		color: var(--intense);
		background: rgba(176, 80, 80, 0.08);
		padding: 10px 12px;
		border-radius: var(--radius-sm);
		margin: 0;
	}

	.save-btn {
		height: 50px;
		border-radius: var(--radius-md);
		background: var(--calm);
		color: white;
		border: none;
		font-size: 16px;
		font-weight: 500;
		transition: opacity var(--transition);
	}

	.save-btn:disabled { opacity: 0.45; }

	/* guardian view */
	.page-header {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		margin-bottom: 20px;
	}

	.sub { font-size: 14px; color: var(--text-3); margin: 2px 0 0; }

	.edit-btn {
		background: none;
		border: 1px solid var(--border);
		padding: 6px 14px;
		border-radius: var(--radius-pill);
		font-size: 13px;
		color: var(--text-2);
	}

	.sharing-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		padding: 16px;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-lg);
		margin-bottom: 16px;
	}

	.sharing-title { font-size: 15px; font-weight: 500; margin: 0; }
	.sharing-sub { font-size: 13px; color: var(--text-3); margin: 2px 0 0; }

	.toggle {
		width: 50px; height: 28px;
		border-radius: 14px;
		background: var(--border-mid);
		border: none;
		position: relative;
		transition: background var(--transition);
		flex-shrink: 0;
	}

	.toggle.on { background: var(--calm); }

	.toggle-thumb {
		position: absolute;
		top: 3px; left: 3px;
		width: 22px; height: 22px;
		border-radius: 50%;
		background: white;
		transition: transform var(--transition);
	}

	.toggle.on .toggle-thumb { transform: translateX(22px); }

	.map-section { margin-bottom: 16px; }

	.map-label {
		display: flex;
		align-items: center;
		gap: 6px;
		font-size: 13px;
		color: var(--text-3);
		margin-bottom: 8px;
	}

	.status-dot {
		width: 8px; height: 8px;
		border-radius: 50%;
		background: var(--border-mid);
	}

	.status-dot.online { background: var(--calm); }

	.mini-map {
		height: 240px;
		border-radius: var(--radius-lg);
		overflow: hidden;
		border: 1px solid var(--border);
	}

	:global(.guardian-dot) {
		width: 16px; height: 16px;
		border-radius: 50%;
		background: var(--calm, #5A8A6A);
		border: 3px solid white;
		box-shadow: 0 1px 6px rgba(0,0,0,0.2);
	}

	.info-card {
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-lg);
		padding: 16px;
		margin-bottom: 14px;
	}

	.info-card h3 {
		font-size: 14px;
		font-weight: 600;
		margin: 0 0 10px;
		color: var(--text-2);
	}

	.info-card ul {
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.info-card li { font-size: 14px; color: var(--text-2); }

	.privacy-note {
		font-size: 12px;
		color: var(--text-3);
		line-height: 1.6;
	}
</style>
