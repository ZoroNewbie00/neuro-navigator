import { writable, derived } from 'svelte/store';
import { apiFetch } from '$lib/api/client';

export interface ChatMessage {
	role: 'user' | 'assistant';
	content: string;
	toolsUsed?: string[];
	locationIds?: string[];
	timestamp: Date;
}

const TOOL_LABELS: Record<string, string> = {
	query_nearby_locations: '📍 searched nearby',
	get_live_sensory_score: '📊 checked live score',
	get_location_trend: '📈 checked trends',
	get_user_favourites: '★ checked favourites',
	plan_quiet_route: '🗺 planned quiet route',
	get_calm_feed: '🟢 checked calm feed',
};

export function toolLabel(name: string) {
	return TOOL_LABELS[name] ?? name;
}

function createChatStore() {
	const messages = writable<ChatMessage[]>([]);
	const loading = writable(false);
	const highlightIds = writable<string[]>([]);

	async function send(text: string) {
		loading.set(true);

		let history: { role: string; content: string }[] = [];
		messages.update((msgs) => {
			history = msgs.map((m) => ({ role: m.role, content: m.content }));
			return [...msgs, { role: 'user', content: text, timestamp: new Date() }];
		});

		try {
			const res = await apiFetch<{
				message: string;
				tool_calls_made: string[];
				location_ids: string[];
			}>('/chat', {
				method: 'POST',
				body: JSON.stringify({ message: text, history }),
			});

			messages.update((msgs) => [
				...msgs,
				{
					role: 'assistant',
					content: res.message,
					toolsUsed: res.tool_calls_made,
					locationIds: res.location_ids,
					timestamp: new Date(),
				},
			]);

			if (res.location_ids?.length) {
				highlightIds.set(res.location_ids);
			}
		} catch (e) {
			messages.update((msgs) => [
				...msgs,
				{
					role: 'assistant',
					content: "Something went wrong on my end. Give it another try.",
					timestamp: new Date(),
				},
			]);
		} finally {
			loading.set(false);
		}
	}

	// Combined snapshot so components can auto-subscribe with $chatStore.
	const { subscribe } = derived(
		[messages, loading, highlightIds],
		([$messages, $loading, $highlightIds]) => ({
			messages: $messages,
			loading: $loading,
			highlightIds: $highlightIds,
		}),
	);

	return { subscribe, messages, loading, highlightIds, send };
}

export const chatStore = createChatStore();
