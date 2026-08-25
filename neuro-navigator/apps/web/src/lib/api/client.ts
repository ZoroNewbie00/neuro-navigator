const BASE = import.meta.env.VITE_API_URL ?? 'http://localhost:8080';

let token = '';

export function setToken(t: string) {
	token = t;
}

export async function apiFetch<T>(path: string, init: RequestInit = {}): Promise<T> {
	const res = await fetch(`${BASE}/api${path}`, {
		...init,
		headers: {
			'Content-Type': 'application/json',
			...(token ? { Authorization: `Bearer ${token}` } : {}),
			...(init.headers ?? {}),
		},
	});

	if (!res.ok) {
		const body = await res.text().catch(() => res.statusText);
		throw new Error(`API ${res.status}: ${body}`);
	}

	return res.json();
}
