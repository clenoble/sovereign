<script lang="ts">
	/** Floating "+" action button for the mobile shell.
	 *
	 *  Short tap  → context-aware primary action:
	 *               · at least one lane exists → new doc in the current lane
	 *               · no lanes → new lane
	 *  Long press → open the full five-option fan menu (lane / doc / message /
	 *               capture / secret)
	 */
	import { createDocument, createThread } from '$lib/api/commands';
	import { canvas, currentLaneThreadId, isEnded, load as canvasLoad } from '$lib/stores/canvas.svelte';
	import { longPress } from '$lib/actions/longPress';
	import { undo } from '$lib/stores/deleteUndo.svelte';
	import { tick } from 'svelte';
	import NameDialog from './NameDialog.svelte';

	let menuOpen = $state(false);
	// C-MERGE MG3: no « + » on an ended thread's lane (decision made by Claude Fable 5.2 (2026-11-17), based on
	// principles set by the project owner (2026-11-14)).
	let onEndedLane = $derived.by(() => {
		const id = currentLaneThreadId();
		const t = id ? canvas.threads.find((x) => x.id === id) : undefined;
		return !!t && isEnded(t);
	});
	let longPressWasFired = false; // suppress the click that follows a long-press release

	function openMenu() {
		longPressWasFired = true;
		menuOpen = true;
	}

	function close() {
		menuOpen = false;
	}

	function handleFabTap() {
		if (longPressWasFired) {
			longPressWasFired = false;
			return;
		}
		// Short tap: primary action for the current context
		if (canvas.threads.length > 0) {
			handleNewDoc();
		} else {
			handleNewLane();
		}
	}

	/** What the « + » is asking for, in the page's own dialog (C-TALK TK2). */
	let asking: { kind: 'document'; threadId: string } | { kind: 'lane' } | null = $state(null);
	let plusButton: HTMLButtonElement | undefined = $state();

	/** A line of the page's own notice, never the system's alert (C-TALK TK2). */
	function notice(text: string) {
		undo.notice = null;
		undo.error = null;
		undo.info = { text, shownAt: Date.now() };
	}

	/** Closes the dialog, and gives the focus back to the « + ». */
	async function endAsking() {
		asking = null;
		await tick();
		plusButton?.focus();
	}

	function handleNewDoc() {
		close();
		// C-HOST AT8: the lane the person is on, by its thread id — never the
		// thread that a reload has put at that lane's old position. Checked
		// before the title is asked, so a typed title is never thrown away
		// (DEL-0001).
		const threadId = currentLaneThreadId();
		if (!threadId || onEndedLane) {
			notice(
				canvas.threads.length === 0
					? 'Create a lane first.'
					: "This lane can't take a new document. Pick another lane first."
			);
			return;
		}
		asking = { kind: 'document', threadId };
	}

	function handleNewLane() {
		close();
		asking = { kind: 'lane' };
	}

	/** Creates what the dialog asked for; a returned text is why it failed. */
	async function create(name: string): Promise<string | null> {
		const a = asking;
		if (!a) return null;
		try {
			if (a.kind === 'document') await createDocument(name, a.threadId);
			else await createThread(name, '');
		} catch (e) {
			console.error(a.kind === 'document' ? 'createDocument failed' : 'createThread failed', e);
			return `Couldn't create the ${a.kind}. Nothing was created.`;
		}
		await endAsking();
		try {
			await canvasLoad();
		} catch (e) {
			console.error('canvas reload failed', e);
		}
		return null;
	}

	function handleNewMessage() {
		close();
		// Phase 4: opens contact picker → message composer
		notice('Message composer arrives in Phase 4.');
	}

	function handleCapture() {
		close();
		// Phase 4: full-screen camera view → save as image doc + on-device OCR
		notice('Camera capture arrives in Phase 4.');
	}

	function handleSecret() {
		close();
		// Phase 5: biometric-gated secret entry
		notice('Biometric secrets arrive in Phase 5.');
	}
</script>

<!-- Backdrop intercepts taps when menu is open -->
{#if menuOpen}
	<button class="backdrop" onclick={close} aria-label="Close menu"></button>
{/if}

{#if !onEndedLane}
<div class="fab-stack" class:open={menuOpen}>
	{#if menuOpen}
		<div class="menu" role="menu">
			<button class="menu-item" role="menuitem" onclick={handleNewLane}>
				<span class="menu-icon">&#8597;</span><span>New lane</span>
			</button>
			<button class="menu-item" role="menuitem" onclick={handleNewDoc}>
				<span class="menu-icon">&#128196;</span><span>New doc</span>
			</button>
			<button class="menu-item" role="menuitem" onclick={handleNewMessage}>
				<span class="menu-icon">&#128172;</span><span>New message</span>
			</button>
			<button class="menu-item" role="menuitem" onclick={handleCapture}>
				<span class="menu-icon">&#128247;</span><span>Capture</span>
			</button>
			<button class="menu-item" role="menuitem" onclick={handleSecret}>
				<span class="menu-icon">&#128272;</span><span>Secret</span>
			</button>
		</div>
	{/if}

	<button
		class="fab"
		bind:this={plusButton}
		onclick={handleFabTap}
		use:longPress={{ onLongPress: openMenu, duration: 500 }}
		aria-label={menuOpen ? 'Close create menu' : 'Open create menu'}
	>
		<span class="plus" class:rotated={menuOpen}>+</span>
	</button>
</div>
{/if}

{#if asking}
	<NameDialog
		title={asking.kind === 'document' ? 'New document' : 'New lane'}
		label={asking.kind === 'document' ? 'Title' : 'Name'}
		oncreate={create}
		oncancel={endAsking}
	/>
{/if}

<style>
	.backdrop {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.35);
		border: none;
		padding: 0;
		z-index: 100;
		cursor: default;
	}

	.fab-stack {
		position: fixed;
		left: 50%;
		bottom: calc(env(safe-area-inset-bottom, 0px) + 56px + 12px);
		transform: translateX(-50%);
		z-index: 110;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 12px;
		pointer-events: none;
	}

	.fab-stack > * {
		pointer-events: auto;
	}

	.menu {
		display: flex;
		flex-direction: column;
		gap: 4px;
		align-items: stretch;
		min-width: 180px;
		background: var(--bg-panel, #22222a);
		border: 1px solid var(--border, #333);
		border-radius: 12px;
		padding: 8px;
		box-shadow: 0 10px 30px rgba(0, 0, 0, 0.5);
	}

	.menu-item {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 10px 12px;
		background: none;
		border: none;
		color: var(--text-primary, #e0e0e0);
		font-size: 0.9rem;
		font-family: inherit;
		text-align: left;
		border-radius: 8px;
		cursor: pointer;
	}
	.menu-item:active {
		background: var(--bg-hover, #2a2a32);
	}

	.menu-icon {
		font-size: 1.1rem;
		width: 24px;
		text-align: center;
	}

	.fab {
		width: 56px;
		height: 56px;
		border-radius: 50%;
		background: var(--accent, #f59e0b);
		color: var(--bg-primary, #1a1a20);
		border: none;
		font-size: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
		box-shadow: 0 6px 16px rgba(0, 0, 0, 0.45);
		touch-action: none; /* let longPress own the pointer events */
	}
	.fab:active {
		filter: brightness(0.9);
	}

	.plus {
		font-size: 1.8rem;
		font-weight: 300;
		line-height: 1;
		transition: transform 0.18s ease;
	}

	.plus.rotated {
		transform: rotate(45deg);
	}
</style>
