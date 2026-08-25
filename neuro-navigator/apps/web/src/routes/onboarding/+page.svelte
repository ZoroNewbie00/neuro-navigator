<script lang="ts">
	import { goto } from '$app/navigation';
	import { apiFetch } from '$lib/api/client';

	let step = 0;
	let username = '';
	let sensitivities: string[] = [];
	let avoid: string[] = [];
	let prefer: string[] = [];
	let saving = false;

	const sensitivityOptions = [
		{ value: 'sound',      label: 'Loud sounds',       icon: '🔊', desc: 'Sudden noises, music, crowds' },
		{ value: 'lighting',   label: 'Bright / flickering lights', icon: '💡', desc: 'Fluorescent, strobe, glare' },
		{ value: 'crowds',     label: 'Crowded spaces',    icon: '👥', desc: 'Queues, packed areas' },
		{ value: 'fragrance',  label: 'Strong smells',     icon: '🌸', desc: 'Perfume, cleaning products, food' },
		{ value: 'textures',   label: 'Temperature',       icon: '🌡', desc: 'Very hot, very cold spaces' },
	];

	const avoidOptions = ['loud', 'sudden_noises', 'fluorescent', 'flickering', 'crowded', 'packed', 'strong', 'overwhelming'];
	const preferOptions = ['quiet', 'silent', 'natural', 'dim', 'empty', 'spaced', 'none', 'mild'];

	function toggleArr(arr: string[], val: string): string[] {
		return arr.includes(val) ? arr.filter(v => v !== val) : [...arr, val];
	}

	async function finish() {
		saving = true;
		try {
			await apiFetch('/users/profile', {
				method: 'POST',
				body: JSON.stringify({
					username: username.trim() || 'Friend',
					email: '',
					sensory_preferences: { sensitivities, avoid, prefer },
				}),
			});
			goto('/');
		} finally {
			saving = false;
		}
	}
</script>

<svelte:head><title>Welcome — Neuro Navigator</title></svelte:head>

<div class="onboard">
	{#if step === 0}
		<div class="step">
			<div class="hero-icon" aria-hidden="true">🌿</div>
			<h1>Welcome to Neuro Navigator</h1>
			<p class="intro">
				A calm way to find sensory-friendly spaces near you. Community reports, real-time data,
				and an AI guide that knows your needs.
			</p>

			<div class="what-grid">
				{#each [
					['🗺', 'Sensory map', 'Filter by sound, light, and crowd levels'],
					['⭐', 'Save favourites', 'Get alerts when they change'],
					['💬', 'AI assistant', 'Plan your day in plain language'],
					['🛡', 'Guardian link', 'Share location, SOS alerts'],
				] as [icon, title, desc]}
					<div class="what-item">
						<span class="what-icon" aria-hidden="true">{icon}</span>
						<div>
							<p class="what-title">{title}</p>
							<p class="what-desc">{desc}</p>
						</div>
					</div>
				{/each}
			</div>

			<button class="next-btn" on:click={() => (step = 1)}>
				Get started
			</button>
		</div>

	{:else if step === 1}
		<div class="step">
			<div class="step-num" aria-hidden="true">1 of 2</div>
			<h1>What's your name?</h1>
			<p class="intro">We'll use it to personalise your experience and the assistant's responses.</p>

			<input
				type="text"
				bind:value={username}
				placeholder="Your first name or nickname"
				autocomplete="given-name"
				class="name-input"
				aria-label="Your name"
			/>

			<div class="step-actions">
				<button class="skip-btn" on:click={() => (step = 2)}>Skip</button>
				<button class="next-btn" on:click={() => (step = 2)}>Continue</button>
			</div>
		</div>

	{:else if step === 2}
		<div class="step">
			<div class="step-num" aria-hidden="true">2 of 2</div>
			<h1>What affects you most?</h1>
			<p class="intro">
				Select everything that applies. This helps the AI give you better, more personal suggestions.
				You can change these anytime.
			</p>

			<div class="sens-grid">
				{#each sensitivityOptions as opt}
					<button
						class="sens-card"
						class:selected={sensitivities.includes(opt.value)}
						on:click={() => (sensitivities = toggleArr(sensitivities, opt.value))}
						aria-pressed={sensitivities.includes(opt.value)}
					>
						<span class="sens-icon" aria-hidden="true">{opt.icon}</span>
						<p class="sens-label">{opt.label}</p>
						<p class="sens-desc">{opt.desc}</p>
					</button>
				{/each}
			</div>

			<div class="step-actions">
				<button class="skip-btn" on:click={finish}>Skip for now</button>
				<button class="next-btn" on:click={finish} disabled={saving}>
					{saving ? 'Saving…' : 'Done — go to map'}
				</button>
			</div>
		</div>
	{/if}
</div>

<style>
	.onboard {
		min-height: 100dvh;
		background: var(--bg);
		padding: 32px 20px 48px;
		display: flex;
		align-items: flex-start;
		justify-content: center;
	}

	.step {
		max-width: 480px;
		width: 100%;
	}

	.hero-icon {
		font-size: 52px;
		margin-bottom: 20px;
		display: block;
	}

	h1 {
		font-size: 26px;
		font-weight: 600;
		color: var(--t1);
		margin-bottom: 12px;
		line-height: 1.25;
	}

	.intro {
		font-size: 16px;
		color: var(--t2);
		line-height: 1.7;
		margin-bottom: 28px;
	}

	.step-num {
		font-size: 13px;
		color: var(--t3);
		margin-bottom: 12px;
	}

	.what-grid {
		display: flex;
		flex-direction: column;
		gap: 14px;
		margin-bottom: 32px;
	}

	.what-item {
		display: flex;
		gap: 14px;
		align-items: flex-start;
	}

	.what-icon {
		font-size: 22px;
		width: 40px;
		height: 40px;
		background: var(--calm-light);
		border-radius: var(--radius-md);
		display: flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
	}

	.what-title {
		font-size: 15px;
		font-weight: 500;
		color: var(--t1);
		margin: 0 0 2px;
	}

	.what-desc {
		font-size: 13px;
		color: var(--t3);
		margin: 0;
	}

	.name-input {
		width: 100%;
		height: 52px;
		padding: 0 16px;
		border: 1.5px solid var(--border);
		border-radius: var(--radius-md);
		background: var(--surface);
		font-family: var(--font);
		font-size: 17px;
		color: var(--t1);
		margin-bottom: 24px;
		transition: border-color var(--transition);
	}

	.name-input:focus {
		outline: none;
		border-color: var(--calm);
	}

	.sens-grid {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 10px;
		margin-bottom: 28px;
	}

	.sens-card {
		background: var(--surface);
		border: 1.5px solid var(--border);
		border-radius: var(--radius-lg);
		padding: 14px 12px;
		text-align: left;
		cursor: pointer;
		transition: all var(--transition);
	}

	.sens-card.selected {
		border-color: var(--calm);
		background: var(--calm-light);
	}

	.sens-icon {
		font-size: 24px;
		display: block;
		margin-bottom: 8px;
	}

	.sens-label {
		font-size: 14px;
		font-weight: 500;
		color: var(--t1);
		margin: 0 0 4px;
	}

	.sens-desc {
		font-size: 12px;
		color: var(--t3);
		margin: 0;
		line-height: 1.4;
	}

	.step-actions {
		display: flex;
		gap: 10px;
	}

	.next-btn {
		flex: 2;
		height: 52px;
		background: var(--calm);
		color: white;
		border: none;
		border-radius: var(--radius-md);
		font-size: 16px;
		font-weight: 500;
		cursor: pointer;
		transition: opacity var(--transition);
	}

	.next-btn:disabled { opacity: 0.45; cursor: not-allowed; }

	.skip-btn {
		flex: 1;
		height: 52px;
		background: none;
		border: 1.5px solid var(--border);
		border-radius: var(--radius-md);
		font-size: 15px;
		color: var(--t2);
		cursor: pointer;
	}
</style>
