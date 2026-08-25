import { writable } from 'svelte/store';
import { apiFetch } from '$lib/api/client';

interface GuardianState {
	enabled: boolean;
	guardianName: string;
	guardianPhone: string;
	sessionId: string;
	isSharing: boolean;
	panicSent: boolean;
}

function createGuardianStore() {
	const { subscribe, update, set } = writable<GuardianState>({
		enabled: false,
		guardianName: '',
		guardianPhone: '',
		sessionId: crypto.randomUUID(),
		isSharing: false,
		panicSent: false,
	});

	let pingInterval: ReturnType<typeof setInterval> | null = null;

	function startSharing() {
		update((s) => ({ ...s, isSharing: true }));

		if (!navigator.geolocation) return;

		pingInterval = setInterval(() => {
			navigator.geolocation.getCurrentPosition(async (pos) => {
				const { latitude: lat, longitude: lng, accuracy } = pos.coords;
				const sessionId = crypto.randomUUID();

				try {
					await apiFetch('/guardian/location', {
						method: 'POST',
						body: JSON.stringify({
							session_id: sessionId,
							lat,
							lng,
							accuracy_m: accuracy,
							timestamp: new Date().toISOString(),
						}),
					});
				} catch (e) {
					console.warn('location ping failed:', e);
				}
			});
		}, 10_000);
	}

	function stopSharing() {
		if (pingInterval) {
			clearInterval(pingInterval);
			pingInterval = null;
		}
		update((s) => ({ ...s, isSharing: false }));
	}

	async function sendPanic() {
		try {
			await apiFetch('/guardian/panic', { method: 'POST' });
			update((s) => ({ ...s, panicSent: true }));
			setTimeout(() => update((s) => ({ ...s, panicSent: false })), 5000);
		} catch (e) {
			console.error('panic send failed:', e);
		}
	}

	async function setup(name: string, phone: string) {
		await apiFetch('/guardian/setup', {
			method: 'POST',
			body: JSON.stringify({
				guardian_name: name,
				guardian_phone: phone,
				permissions: ['location', 'panic_alert', 'crowd_alert'],
			}),
		});
		update((s) => ({ ...s, enabled: true, guardianName: name, guardianPhone: phone }));
	}

	return { subscribe, startSharing, stopSharing, sendPanic, setup };
}

export const guardianStore = createGuardianStore();
