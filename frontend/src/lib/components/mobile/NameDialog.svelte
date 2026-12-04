<script lang="ts">
	/** The page's own dialog for a name the « + » asks for: « New document »,
	 *  « New lane » (spec ch. 12, C-TALK, TK2). It follows C-PAGE's question:
	 *  modal, Escape and the phone's Back cancel, and the focus stays inside.
	 *  An empty name creates nothing and the dialog says why; so does a
	 *  creation that fails, and the typed name stays in the field. */
	import { onMount } from 'svelte';
	import { onBackButtonPress } from '@tauri-apps/api/app';

	let {
		title,
		label,
		oncreate,
		oncancel
	}: {
		/** The dialog's name, said when it opens. */
		title: string;
		/** The field's name. */
		label: string;
		/** Creates with the trimmed name; a returned text is the reason it failed. */
		oncreate: (name: string) => Promise<string | null>;
		oncancel: () => void;
	} = $props();

	const uid = Math.random().toString(36).slice(2, 10);
	const titleId = `name-dialog-title-${uid}`;
	const reasonId = `name-dialog-reason-${uid}`;

	let value = $state('');
	let reason = $state('');
	let busy = $state(false);
	let field: HTMLInputElement | undefined = $state();
	let dialog: HTMLDivElement | undefined = $state();

	onMount(() => {
		field?.focus();
		// On the phone, Back does what Escape does, as C-PAGE's question does.
		// Tauri hands Back to the page only while a listener is registered.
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

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		if (busy) return;
		const name = value.trim();
		if (!name) {
			reason = `Type a ${label.toLowerCase()} first: nothing was created.`;
			field?.focus();
			return;
		}
		busy = true;
		reason = '';
		const failed = await oncreate(name);
		busy = false;
		if (failed) {
			reason = failed;
			field?.focus();
		}
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			e.preventDefault();
			e.stopPropagation();
			oncancel();
			return;
		}
		if (e.key === 'Tab' && dialog) {
			// The focus stays in the dialog.
			const stops = Array.from(dialog.querySelectorAll<HTMLElement>('input, button:not([disabled])'));
			if (stops.length === 0) return;
			const i = stops.indexOf(document.activeElement as HTMLElement);
			const next = e.shiftKey ? (i <= 0 ? stops.length - 1 : i - 1) : (i + 1) % stops.length;
			e.preventDefault();
			e.stopPropagation();
			stops[next].focus();
		}
	}
</script>

<div class="name-overlay">
	<div class="name-backdrop" aria-hidden="true" onclick={oncancel}></div>
	<div
		class="name-dialog"
		role="dialog"
		aria-modal="true"
		aria-labelledby={titleId}
		tabindex="-1"
		bind:this={dialog}
		{onkeydown}
	>
		<form onsubmit={submit}>
			<h2 class="name-title" id={titleId}>{title}</h2>
			<label class="name-label">
				<span>{label}</span>
				<input
					type="text"
					bind:this={field}
					bind:value
					aria-describedby={reasonId}
					aria-invalid={reason ? 'true' : undefined}
					autocomplete="off"
				/>
			</label>
			<p class="name-reason" id={reasonId} role="alert">{reason}</p>
			<div class="name-actions">
				<button type="button" class="btn" onclick={oncancel}>Cancel</button>
				<button type="submit" class="btn primary" disabled={busy}>Create</button>
			</div>
		</form>
	</div>
</div>

<style>
	.name-overlay {
		position: fixed;
		inset: 0;
		z-index: 320;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.name-backdrop {
		position: absolute;
		inset: 0;
		background: rgba(0, 0, 0, 0.6);
	}

	.name-dialog {
		position: relative;
		width: 360px;
		max-width: calc(100vw - 16px);
		background: var(--bg-panel);
		border: 1px solid var(--border);
		border-radius: 12px;
		padding: 20px;
		box-shadow: 0 12px 48px rgba(0, 0, 0, 0.5);
	}

	.name-title {
		margin: 0 0 14px;
		font-size: 1rem;
		font-weight: 600;
		color: var(--text-primary);
	}

	.name-label {
		display: flex;
		flex-direction: column;
		gap: 6px;
		font-size: 0.85rem;
		color: var(--text-secondary);
	}

	.name-label input {
		padding: 10px 12px;
		font-size: 1rem;
		font-family: inherit;
		color: var(--text-primary);
		background: var(--bg-secondary, transparent);
		border: 1px solid var(--border);
		border-radius: 6px;
	}

	.name-label input:focus-visible {
		outline: 2px solid var(--accent, #4a9eff);
		outline-offset: 1px;
	}

	.name-reason {
		margin: 8px 0 0;
		min-height: 1.2em;
		font-size: 0.85rem;
		color: var(--error, #ef4444);
	}

	.name-actions {
		display: flex;
		gap: 10px;
		justify-content: flex-end;
		margin-top: 14px;
	}

	.btn {
		padding: 12px 20px;
		border: 1px solid var(--border);
		border-radius: 6px;
		font-size: 0.95rem;
		font-weight: 600;
		cursor: pointer;
		background: var(--bg-secondary, transparent);
		color: var(--text-primary);
	}

	.btn.primary {
		background: var(--accent, #f59e0b);
		color: var(--bg-primary, #1a1a20);
		border-color: transparent;
	}

	.btn:focus-visible {
		outline: 2px solid var(--accent, #4a9eff);
		outline-offset: 2px;
	}
</style>
