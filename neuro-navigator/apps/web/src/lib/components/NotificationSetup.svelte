<script lang="ts">
	import { apiFetch } from '$lib/api/client';

	let status: 'idle' | 'loading' | 'granted' | 'denied' = 'idle';

	async function subscribe() {
		if (!('Notification' in window) || !('serviceWorker' in navigator)) {
			status = 'denied';
			return;
		}

		status = 'loading';

		try {
			const permission = await Notification.requestPermission();
			if (permission !== 'granted') {
				status = 'denied';
				return;
			}

			const reg = await navigator.serviceWorker.ready;
			const sub = await reg.pushManager.subscribe({
				userVisibleOnly: true,
				applicationServerKey: urlBase64ToUint8Array(
					import.meta.env.VITE_VAPID_PUBLIC_KEY ?? ''
				),
			});

			await apiFetch('/users/push-subscribe', {
				method: 'POST',
				body: JSON.stringify({
					endpoint: sub.endpoint,
					keys: {
						p256dh: btoa(String.fromCharCode(...new Uint8Array(sub.getKey('p256dh')!))),
						auth:   btoa(String.fromCharCode(...new Uint8Array(sub.getKey('auth')!))),
					},
				}),
			});

			status = 'granted';
		} catch (e) {
			console.error('push subscribe failed:', e);
			status = 'denied';
		}
	}

	function urlBase64ToUint8Array(base64String: string) {
		const padding = '='.repeat((4 - (base64String.length % 4)) % 4);
		const base64 = (base64String + padding).replace(/-/g, '+').replace(/_/g, '/');
		const raw = atob(base64);
		return Uint8Array.from([...raw].map((c) => c.charCodeAt(0)));
	}
</script>

{#if status === 'idle'}
	<div class="nudge">
		<p>Get notified when your starred places become crowded or calm again.</p>
		<button class="enable-btn" on:click={subscribe}>
			Enable notifications
		</button>
	</div>
{:else if status === 'loading'}
	<p class="state-msg">Setting up notifications…</p>
{:else if status === 'granted'}
	<p class="state-msg success" role="status">
		✓ Notifications enabled
	</p>
{:else if status === 'denied'}
	<p class="state-msg" role="alert">
		Notifications blocked. You can change this in your browser settings.
	</p>
{/if}

<style>
	.nudge {
		background: var(--calm-light);
		border: 1px solid var(--calm-ring);
		border-radius: var(--radius-md);
		padding: 14px 16px;
		display: flex;
		gap: 12px;
		align-items: center;
	}

	.nudge p {
		flex: 1;
		font-size: 14px;
		color: var(--text-2);
		margin: 0;
		line-height: 1.5;
	}

	.enable-btn {
		background: var(--calm);
		color: white;
		border: none;
		padding: 9px 16px;
		border-radius: var(--radius-md);
		font-size: 13px;
		font-weight: 500;
		white-space: nowrap;
		flex-shrink: 0;
	}

	.state-msg {
		font-size: 14px;
		color: var(--text-3);
		padding: 8px 0;
	}

	.success { color: var(--calm); }
</style>
