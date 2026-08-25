<script lang="ts">
	import { apiFetch } from '$lib/api/client';
	import { locationsData, userLocation } from '$lib/stores/sensoryStore';

	let query = '';
	let loading = false;
	let interpretedAs = '';

	async function search() {
		if (!query.trim()) return;
		loading = true;
		interpretedAs = '';

		try {
			const res = await apiFetch<{ locations: any[]; interpreted_as: string }>('/ai/search', {
				method: 'POST',
				body: JSON.stringify({
					query: query.trim(),
					lat: $userLocation.lat,
					lng: $userLocation.lng,
				}),
			});
			locationsData.set(res.locations);
			interpretedAs = res.interpreted_as;
			setTimeout(() => (interpretedAs = ''), 4000);
		} catch (e) {
			console.error('ai search failed:', e);
		} finally {
			loading = false;
		}
	}
</script>

<div class="search-wrap">
	<div class="bar">
		<span class="search-icon" aria-hidden="true">
			{loading ? '⋯' : '🔍'}
		</span>
		<input
			type="search"
			bind:value={query}
			placeholder="Describe what you need…"
			aria-label="Search for sensory-friendly places"
			on:keydown={(e) => e.key === 'Enter' && search()}
			disabled={loading}
		/>
		{#if query.trim()}
			<button class="go-btn" on:click={search} disabled={loading} aria-label="Search">
				Go
			</button>
		{/if}
	</div>

	{#if interpretedAs}
		<p class="interpreted" role="status" aria-live="polite">
			Finding: {interpretedAs}
		</p>
	{/if}
</div>

<style>
	.search-wrap {
		flex: 1;
		min-width: 0;
	}

	.bar {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 44px;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		padding: 0 14px;
		transition: border-color var(--transition);
	}

	.bar:focus-within {
		border-color: var(--calm);
	}

	.search-icon {
		font-size: 16px;
		flex-shrink: 0;
	}

	input {
		flex: 1;
		border: none;
		background: none;
		font-family: var(--font);
		font-size: 14px;
		color: var(--text-1);
		min-width: 0;
	}

	input::placeholder { color: var(--text-3); }
	input:focus { outline: none; }

	.go-btn {
		background: var(--calm);
		color: white;
		border: none;
		border-radius: var(--radius-pill);
		padding: 4px 12px;
		font-size: 13px;
		font-weight: 500;
		white-space: nowrap;
		flex-shrink: 0;
	}

	.go-btn:disabled { opacity: 0.5; }

	.interpreted {
		font-size: 12px;
		color: var(--calm);
		padding: 4px 14px 0;
		animation: fade-in 200ms ease;
	}

	@keyframes fade-in {
		from { opacity: 0; transform: translateY(-4px); }
		to   { opacity: 1; transform: translateY(0); }
	}
</style>
