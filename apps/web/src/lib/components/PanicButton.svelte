<script lang="ts">
	import { guardianStore } from '$lib/stores/guardianStore';

	let pressing = false;
	let progress = 0;
	let intervalId: ReturnType<typeof setInterval> | null = null;

	const HOLD_MS = 3000;
	const TICKS   = 30;

	function startPress() {
		pressing = true;
		progress = 0;

		intervalId = setInterval(() => {
			progress += 100 / TICKS;
			if (progress >= 100) triggerSOS();
		}, HOLD_MS / TICKS);
	}

	function cancelPress() {
		pressing = false;
		progress = 0;
		if (intervalId) {
			clearInterval(intervalId);
			intervalId = null;
		}
	}

	async function triggerSOS() {
		cancelPress();
		await guardianStore.sendPanic();
	}

	// SVG ring math
	const R   = 42;
	const CIRC = 2 * Math.PI * R;
	$: dashOffset = CIRC - (CIRC * progress) / 100;
</script>

<div class="wrap" aria-live="assertive">
	<button
		class="btn"
		class:pressing
		aria-label="Hold 3 seconds to send emergency alert to your guardian"
		on:pointerdown={startPress}
		on:pointerup={cancelPress}
		on:pointerleave={cancelPress}
		on:touchstart|preventDefault={startPress}
		on:touchend={cancelPress}
	>
		<svg
			class="ring"
			viewBox="0 0 100 100"
			aria-hidden="true"
		>
			<circle cx="50" cy="50" r={R} fill="none" stroke="rgba(255,255,255,0.25)" stroke-width="4" />
			<circle
				cx="50" cy="50" r={R}
				fill="none"
				stroke="white"
				stroke-width="4"
				stroke-linecap="round"
				stroke-dasharray={CIRC}
				stroke-dashoffset={dashOffset}
				transform="rotate(-90 50 50)"
			/>
		</svg>

		{#if $guardianStore.panicSent}
			<span class="icon" aria-hidden="true">✓</span>
			<span class="label">Sent</span>
		{:else}
			<span class="icon" aria-hidden="true">🆘</span>
			<span class="label">{pressing ? 'Hold…' : 'SOS'}</span>
		{/if}
	</button>

	<p class="hint">Hold 3 sec to alert guardian</p>
</div>

<style>
	.wrap {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 6px;
	}

	.btn {
		position: relative;
		width: 72px;
		height: 72px;
		border-radius: 50%;
		background: var(--sos);
		border: none;
		cursor: pointer;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 1px;
		box-shadow: 0 2px 12px rgba(192, 57, 43, 0.35);
		transition: box-shadow 200ms;
		-webkit-tap-highlight-color: transparent;
		touch-action: none;
		user-select: none;
	}

	.btn.pressing {
		box-shadow: 0 0 0 14px var(--sos-ring), 0 2px 12px rgba(192, 57, 43, 0.35);
	}

	.ring {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
	}

	.icon {
		font-size: 22px;
		line-height: 1;
		position: relative;
		z-index: 1;
	}

	.label {
		font-size: 10px;
		font-weight: 700;
		color: white;
		letter-spacing: 0.05em;
		position: relative;
		z-index: 1;
	}

	.hint {
		font-size: 11px;
		color: var(--text-3);
		text-align: center;
		max-width: 120px;
		line-height: 1.4;
	}
</style>
