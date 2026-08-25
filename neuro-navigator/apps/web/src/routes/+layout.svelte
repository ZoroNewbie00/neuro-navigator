<script lang="ts">
	import '../app.css';
	import { page } from '$app/stores';
	import { guardianStore } from '$lib/stores/guardianStore';
	import PanicButton from '$lib/components/PanicButton.svelte';

	const nav = [
		{ href: '/',           label: 'Map',       icon: '🗺' },
		{ href: '/chat',       label: 'Ask',       icon: '💬' },
		{ href: '/favourites', label: 'Saved',     icon: '★' },
		{ href: '/guardian',   label: 'Guardian',  icon: '🛡' },
	];
</script>

<div class="layout">
	<main class="main">
		<slot />
	</main>

	<!-- floating SOS button — always accessible, always red -->
	{#if $guardianStore.enabled}
		<div class="sos-float" aria-label="Emergency SOS">
			<PanicButton />
		</div>
	{/if}

	<nav class="bottom-nav" aria-label="Main navigation">
		{#each nav as item}
			<a
				href={item.href}
				class="nav-item"
				class:active={$page.url.pathname === item.href ||
					($page.url.pathname.startsWith(item.href) && item.href !== '/')}
				aria-current={$page.url.pathname === item.href ? 'page' : undefined}
			>
				<span class="nav-icon" aria-hidden="true">{item.icon}</span>
				<span class="nav-label">{item.label}</span>
			</a>
		{/each}
	</nav>
</div>

<style>
	.layout {
		display: flex;
		flex-direction: column;
		height: 100dvh;
		overflow: hidden;
	}

	.main {
		flex: 1;
		overflow-y: auto;
		overflow-x: hidden;
	}

	.sos-float {
		position: fixed;
		bottom: 88px;
		right: 20px;
		z-index: 100;
	}

	.bottom-nav {
		display: flex;
		background: var(--surface);
		border-top: 1px solid var(--border);
		padding-bottom: env(safe-area-inset-bottom, 0);
		flex-shrink: 0;
	}

	.nav-item {
		flex: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 3px;
		padding: 10px 4px;
		color: var(--text-3);
		text-decoration: none;
		transition: color var(--transition);
		min-height: var(--touch);
	}

	.nav-item.active {
		color: var(--calm);
	}

	.nav-icon {
		font-size: 20px;
		line-height: 1;
	}

	.nav-label {
		font-size: 11px;
		font-weight: 500;
	}
</style>
