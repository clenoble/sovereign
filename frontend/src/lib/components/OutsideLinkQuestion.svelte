<script lang="ts">
	/** The question a tapped web link asks before anything leaves the app
	 *  (spec ch. 12, C-PAGE, PG2 and PG4). The address shown is the one
	 *  « Open » would open, whole; the host it leads to comes first. */
	import { onMount } from 'svelte';
	import { onBackButtonPress } from '@tauri-apps/api/app';

	let {
		address,
		host,
		onopen,
		oncancel
	}: { address: string; host: string; onopen: () => void; oncancel: () => void } = $props();

	let openButton: HTMLButtonElement | undefined = $state();
	let cancelButton: HTMLButtonElement | undefined = $state();

	onMount(() => {
		cancelButton?.focus();
		// On the phone, Back does what Escape does (PG4). Tauri hands Back to
		// the page only while a listener is registered, so it is registered
		// for as long as the question is open. Outside the app's host (tests,
		// a desktop without the event) there is nothing to listen to.
		let closed = false;
		let stop: (() => void) | null = null;
		try {
			onBackButtonPress(() => oncancel())
				.then((listener) => {
					if (closed) void listener.unregister();
					else stop = () => void listener.unregister();
				})
				.catch(() => {});
		} catch {
			// no host to listen to
		}
		return () => {
			closed = true;
			stop?.();
		};
	});

	function onkeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			e.preventDefault();
			e.stopPropagation();
			oncancel();
			return;
		}
		if (e.key === 'Tab') {
			// Two buttons, and the focus stays between them.
			e.preventDefault();
			e.stopPropagation();
			const next = document.activeElement === cancelButton ? openButton : cancelButton;
			next?.focus();
		}
	}
</script>

<div class="outside-overlay">
	<div class="outside-backdrop" aria-hidden="true" onclick={oncancel}></div>
	<div
		class="outside-dialog"
		role="alertdialog"
		aria-modal="true"
		aria-label="Open {address} in your browser?"
		tabindex="-1"
		{onkeydown}
	>
		<p class="outside-title">Open this address in your browser?</p>
		<p class="outside-host">{host}</p>
		<p class="outside-address">{address}</p>
		<div class="outside-actions">
			<button class="btn open" bind:this={openButton} onclick={onopen}>Open</button>
			<button class="btn cancel" bind:this={cancelButton} onclick={oncancel}>Cancel</button>
		</div>
	</div>
</div>

<style>
	.outside-overlay {
		position: fixed;
		inset: 0;
		z-index: 320;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.outside-backdrop {
		position: absolute;
		inset: 0;
		background: rgba(0, 0, 0, 0.6);
	}

	.outside-dialog {
		position: relative;
		width: 420px;
		max-width: calc(100vw - 16px);
		max-height: calc(100vh - 32px);
		display: flex;
		flex-direction: column;
		background: var(--bg-panel);
		border: 1px solid var(--border);
		border-radius: 12px;
		padding: 20px;
		box-shadow: 0 12px 48px rgba(0, 0, 0, 0.5);
	}

	.outside-title {
		margin: 0 0 12px;
		font-size: 0.9rem;
		font-weight: 600;
		color: var(--text-primary);
	}

	.outside-host {
		margin: 0 0 8px;
		font-size: 1rem;
		font-weight: 700;
		color: var(--text-primary);
		overflow-wrap: anywhere;
	}

	/* The address is never cut: it wraps, and scrolls when it does not fit. */
	.outside-address {
		margin: 0 0 18px;
		font-family: monospace;
		font-size: 0.8rem;
		line-height: 1.4;
		color: var(--text-secondary);
		overflow-wrap: anywhere;
		white-space: pre-wrap;
		overflow-y: auto;
		min-height: 1.4em;
		flex: 0 1 auto;
	}

	.outside-actions {
		display: flex;
		gap: 10px;
		justify-content: flex-end;
	}

	.btn {
		padding: 8px 18px;
		border: 1px solid var(--border);
		border-radius: 6px;
		font-size: 0.85rem;
		font-weight: 600;
		cursor: pointer;
		background: var(--bg-secondary, transparent);
		color: var(--text-primary);
	}

	.btn:focus-visible {
		outline: 2px solid var(--accent, #4a9eff);
		outline-offset: 2px;
	}

	@media (max-width: 768px) {
		.btn {
			padding: 12px 20px; /* larger touch target */
			font-size: 0.95rem;
		}
	}
</style>
