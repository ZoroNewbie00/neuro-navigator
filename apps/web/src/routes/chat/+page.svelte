<script lang="ts">
	import { tick } from 'svelte';
	import { goto } from '$app/navigation';
	import { chatStore, toolLabel, type ChatMessage } from '$lib/stores/chatStore';

	let input = '';
	let chatEl: HTMLDivElement;

	const starters = [
		"I want to go for a walk then find a quiet café. What's calm nearby?",
		"Check my starred places — which ones are calm right now?",
		"I need somewhere with natural light, not too loud, for 2 hours",
		"Plan me a calm afternoon — park then bookstore",
		"Is Crossword Books usually quiet on weekday mornings?",
	];

	async function send(text = input) {
		if (!text.trim() || $chatStore.loading) return;
		input = '';
		await chatStore.send(text);
		await tick();
		chatEl?.scrollTo({ top: chatEl.scrollHeight, behavior: 'smooth' });
	}

	function viewOnMap(ids: string[]) {
		goto(`/?highlight=${ids.join(',')}`);
	}
</script>

<svelte:head><title>Ask — Neuro Navigator</title></svelte:head>

<div class="chat-page">
	<header class="chat-header">
		<div class="avatar" aria-hidden="true">N</div>
		<div>
			<p class="agent-name">Neuro Navigator</p>
			<p class="agent-sub">Your sensory guide</p>
		</div>
	</header>

	<div class="messages" bind:this={chatEl} role="log" aria-live="polite" aria-label="Chat messages">
		{#if $chatStore.messages.length === 0}
			<div class="starters-wrap">
				<p class="starters-label">Try asking…</p>
				<div class="starters">
					{#each starters as s}
						<button class="starter" on:click={() => send(s)}>{s}</button>
					{/each}
				</div>
			</div>
		{/if}

		{#each $chatStore.messages as msg}
			<div class="row" class:user={msg.role === 'user'}>
				<div class="bubble" class:user-bubble={msg.role === 'user'}>
					<p class="text">{msg.content}</p>

					{#if msg.toolsUsed?.length}
						<div class="tools" aria-label="Data sources used">
							{#each msg.toolsUsed as t}
								<span class="tool-badge">{toolLabel(t)}</span>
							{/each}
						</div>
					{/if}

					{#if msg.locationIds?.length}
						<button
							class="map-link"
							on:click={() => viewOnMap(msg.locationIds ?? [])}
						>View on map →</button>
					{/if}
				</div>
			</div>
		{/each}

		{#if $chatStore.loading}
			<div class="row">
				<div class="bubble typing" aria-label="Thinking">
					<span class="dot" /><span class="dot" /><span class="dot" />
				</div>
			</div>
		{/if}
	</div>

	<div class="input-row">
		<input
			bind:value={input}
			on:keydown={(e) => e.key === 'Enter' && !e.shiftKey && send()}
			placeholder="Describe what you need today…"
			aria-label="Ask the assistant"
			disabled={$chatStore.loading}
		/>
		<button
			class="send-btn"
			on:click={() => send()}
			disabled={$chatStore.loading || !input.trim()}
			aria-label="Send message"
		>
			<svg width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
				<line x1="15" y1="3" x2="3" y2="9" />
				<line x1="15" y1="3" x2="9" y2="15" />
				<line x1="3" y1="9" x2="9" y2="15" />
			</svg>
		</button>
	</div>
</div>

<style>
	.chat-page {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: var(--bg);
	}

	.chat-header {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 14px 16px;
		background: var(--surface);
		border-bottom: 1px solid var(--border);
		flex-shrink: 0;
	}

	.avatar {
		width: 38px; height: 38px;
		border-radius: 50%;
		background: var(--calm);
		color: white;
		font-size: 15px;
		font-weight: 600;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.agent-name { font-size: 15px; font-weight: 600; margin: 0; }
	.agent-sub  { font-size: 12px; color: var(--text-3); margin: 1px 0 0; }

	.messages {
		flex: 1;
		overflow-y: auto;
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.starters-wrap { padding-bottom: 8px; }
	.starters-label {
		font-size: 13px;
		color: var(--text-3);
		margin-bottom: 10px;
	}

	.starters {
		display: flex;
		flex-direction: column;
		gap: 7px;
	}

	.starter {
		text-align: left;
		padding: 11px 14px;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-md);
		font-size: 14px;
		color: var(--text-2);
		line-height: 1.4;
		transition: border-color var(--transition);
	}

	.starter:hover { border-color: var(--calm); color: var(--text-1); }

	.row { display: flex; }
	.row.user { justify-content: flex-end; }

	.bubble {
		max-width: 82%;
		padding: 11px 14px;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-lg);
		border-bottom-left-radius: 4px;
	}

	.user-bubble {
		background: var(--calm);
		border: none;
		border-radius: var(--radius-lg);
		border-bottom-right-radius: 4px;
	}

	.user-bubble .text { color: white; }

	.text {
		font-size: 15px;
		line-height: 1.6;
		color: var(--text-1);
		margin: 0;
		white-space: pre-wrap;
	}

	.tools {
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
		margin-top: 8px;
	}

	.tool-badge {
		font-size: 11px;
		padding: 2px 8px;
		border-radius: var(--radius-pill);
		background: var(--calm-light);
		color: var(--calm);
		border: 1px solid var(--calm-ring);
	}

	.map-link {
		display: block;
		margin-top: 8px;
		font-size: 13px;
		color: var(--calm);
		background: none;
		border: none;
		padding: 0;
		cursor: pointer;
		text-decoration: underline;
	}

	.typing {
		display: flex;
		gap: 5px;
		align-items: center;
		padding: 14px 16px;
	}

	.dot {
		width: 7px; height: 7px;
		border-radius: 50%;
		background: var(--border-mid);
		animation: bounce 1.1s infinite;
	}
	.dot:nth-child(2) { animation-delay: 0.15s; }
	.dot:nth-child(3) { animation-delay: 0.3s; }

	@keyframes bounce {
		0%, 80%, 100% { transform: translateY(0); }
		40%           { transform: translateY(-6px); }
	}

	.input-row {
		display: flex;
		gap: 8px;
		padding: 10px 14px;
		border-top: 1px solid var(--border);
		background: var(--surface);
		flex-shrink: 0;
	}

	.input-row input {
		flex: 1;
		height: 44px;
		padding: 0 14px;
		border: 1.5px solid var(--border);
		border-radius: var(--radius-pill);
		background: var(--bg);
		font-family: var(--font);
		font-size: 15px;
		color: var(--text-1);
		transition: border-color var(--transition);
	}

	.input-row input:focus {
		outline: none;
		border-color: var(--calm);
	}

	.send-btn {
		width: 44px; height: 44px;
		border-radius: 50%;
		background: var(--calm);
		color: white;
		border: none;
		display: flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
		transition: opacity var(--transition);
	}

	.send-btn:disabled { opacity: 0.4; cursor: not-allowed; }
</style>
