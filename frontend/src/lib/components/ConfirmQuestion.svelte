<script lang="ts">
	/** A yes-or-no question as the page's own dialog (spec ch. 12, C-TALK TK5), in the place of the system's
	 *  question: named by its question, two buttons, « Cancel » and the action by its verb. The focus starts on
	 *  « Cancel », so a stray tap on the focused button changes nothing; Escape and the phone's Back cancel; the
	 *  focus stays inside while it is open. It follows C-PAGE's question and TK2's dialog. Whoever asks gives the
	 *  focus back when it closes (the control that asked, or the list it stood in). */
	import { onMount } from 'svelte';
	import { onBackButtonPress } from '@tauri-apps/api/app';

	let {
		question,
		verb,
		onanswer
	}: {
		/** The question, the dialog's name: the same words the system's question had. */
		question: string;
		/** The action's verb, the second button's name. */
		verb: string;
		/** `true` for the action, `false` for « Cancel », Escape or Back. */
		onanswer: (yes: boolean) => void;
	} = $props();

	const uid = Math.random().toString(36).slice(2, 10);
	const questionId = `confirm-question-${uid}`;

	let dialog: HTMLDivElement | undefined = $state();
	let cancelButton: HTMLButtonElement | undefined = $state();
	let answered = false;

	function answer(yes: boolean) {
		if (answered) return;
		answered = true;
		onanswer(yes);
	}

	onMount(() => {
		cancelButton?.focus();
		// On the phone, Back does what Escape does, as C-PAGE's question does. Tauri hands Back to the page
		// only while a listener is registered.
		let closed = false;
		let stop: (() => void) | null = null;
		try {
			onBackButtonPress(() => answer(false))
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
			// The question's, not the panel's under it: it closes the question only.
			e.preventDefault();
			e.stopPropagation();
			answer(false);
			return;
		}
		if (e.key === 'Tab' && dialog) {
			// The focus stays in the question.
			const stops = Array.from(dialog.querySelectorAll<HTMLElement>('button'));
			const i = stops.indexOf(document.activeElement as HTMLElement);
			const next = e.shiftKey ? (i <= 0 ? stops.length - 1 : i - 1) : (i + 1) % stops.length;
			e.preventDefault();
			e.stopPropagation();
			stops[next]?.focus();
		}
	}
</script>

<div class="confirm-overlay">
	<div class="confirm-backdrop" aria-hidden="true" onclick={() => answer(false)}></div>
	<div
		class="confirm-dialog"
		role="alertdialog"
		aria-modal="true"
		aria-labelledby={questionId}
		tabindex="-1"
		bind:this={dialog}
		{onkeydown}
	>
		<p class="confirm-question" id={questionId}>{question}</p>
		<div class="confirm-actions">
			<button type="button" class="btn" bind:this={cancelButton} onclick={() => answer(false)}>Cancel</button>
			<button type="button" class="btn danger" onclick={() => answer(true)}>{verb}</button>
		</div>
	</div>
</div>

<style>
	.confirm-overlay {
		position: fixed;
		inset: 0;
		z-index: 330;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.confirm-backdrop {
		position: absolute;
		inset: 0;
		background: rgba(0, 0, 0, 0.6);
	}

	.confirm-dialog {
		position: relative;
		width: 360px;
		max-width: calc(100vw - 16px);
		background: var(--bg-panel);
		border: 1px solid var(--border);
		border-radius: 12px;
		padding: 16px;
		box-shadow: 0 12px 40px rgba(0, 0, 0, 0.5);
	}

	.confirm-question {
		margin: 0 0 16px;
		color: var(--text-primary);
		font-size: 15px;
		line-height: 1.4;
		overflow-wrap: anywhere;
	}

	.confirm-actions {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
	}

	.btn {
		min-height: 44px;
		min-width: 88px;
		padding: 8px 14px;
		border-radius: 8px;
		border: 1px solid var(--border);
		background: var(--bg-input);
		color: var(--text-primary);
		font-size: 14px;
		cursor: pointer;
	}

	.btn.danger {
		border-color: var(--accent-error, var(--border));
	}

	.btn:focus-visible {
		outline: 2px solid var(--text-primary);
		outline-offset: 2px;
	}
</style>
