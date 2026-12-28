<script lang="ts">
	/** AI chat panel wired into the mobile bottom sheet.
	 *
	 *  Detent behaviour:
	 *    peek    — state orb + last-message snippet + suggestion badge +
	 *              quick Approve/Reject buttons when a pending action exists
	 *    partial — scrollable message history + pinned input row
	 *    full    — same as partial, more vertical space
	 *
	 *  Auto-expands to partial on first message, to full when a pending
	 *  action requires explicit confirmation.
	 */
	import {
		chat,
		pushUser,
		pushSystem,
		clearGenerating,
		recentMessages
	} from '$lib/stores/chat.svelte';
	import { app, confirmPendingAction, rejectPendingAction } from '$lib/stores/app.svelte';
	import { suggestions } from '$lib/stores/suggestions.svelte';
	import { chatMessage } from '$lib/api/commands';
	import { invoke } from '@tauri-apps/api/core';
	import { renderMarkdown } from '$lib/utils/markdown';
	import { outsideLinks } from '$lib/actions/outsideLinks';
	import QuarantinedLogWindow from '../QuarantinedLogWindow.svelte';
	import { trackChatAnnouncements } from '$lib/utils/chatAnnouncer.svelte';
	import { hapticForLevel, hapticSuccess, hapticLight } from '$lib/api/haptics';
	import BottomSheet from './BottomSheet.svelte';

	let detent: 'peek' | 'partial' | 'full' = $state('peek');
	let inputValue = $state('');
	let messagesEl: HTMLDivElement | undefined = $state();
	/** C-LOG DG3: the window of what remains readable, opened from the control below a message. */
	let showReadableLog = $state(false);
	let copiedIdx = $state<number | null>(null);

	// Voice capture (hold-to-record → Whisper STT)
	let recording = $state(false);
	let audioCtx: AudioContext | null = null;
	let audioSamples: number[] = [];
	let audioSource: MediaStreamAudioSourceNode | null = null;
	let audioProcessor: ScriptProcessorNode | null = null;
	let audioStream: MediaStream | null = null;

	let messages = $derived(recentMessages());

	// v0.0.12, F-a11y, F2: new assistant and system messages, for the polite
	// region below (the person's own are not read out again).
	const announcer = trackChatAnnouncements();

	// Auto-scroll to bottom when messages arrive
	$effect(() => {
		messages;
		if (messagesEl) {
			setTimeout(() => {
				if (messagesEl) messagesEl.scrollTop = messagesEl.scrollHeight;
			}, 0);
		}
	});

	// Auto-expand to partial when first message arrives
	$effect(() => {
		if (messages.length > 0 && detent === 'peek') {
			detent = 'partial';
		}
	});

	// Auto-expand to full only for high-gravity actions (Modify / Destruct)
	// that require explicit confirmation with full context visible.
	// Lower-gravity actions (Compose, Suggest, Observe) show quick buttons
	// in the peek row so the user can approve without opening the sheet.
	$effect(() => {
		const level = app.pendingAction?.level;
		if ((level === 'Modify' || level === 'Destruct') && detent === 'peek') {
			detent = 'full';
		}
	});

	// Haptic feedback when a pending action is proposed
	$effect(() => {
		if (app.pendingAction) {
			hapticForLevel(app.pendingAction.level).catch(() => {});
		}
	});

	// ── Voice capture ────────────────────────────────────────────────────────

	async function startVoiceCapture() {
		if (recording) return;
		recording = true;
		audioSamples = [];
		try {
			audioStream = await navigator.mediaDevices.getUserMedia({ audio: true });
			// ScriptProcessor is deprecated but has universal WebView support.
			// AudioWorklet requires a separate JS file and stricter CSP — later.
			audioCtx = new AudioContext({ sampleRate: 16000 });
			audioSource = audioCtx.createMediaStreamSource(audioStream);
			// @ts-ignore — ScriptProcessor still works despite deprecation
			audioProcessor = audioCtx.createScriptProcessor(4096, 1, 1);
			audioProcessor!.onaudioprocess = (e: AudioProcessingEvent) => {
				if (!recording) return;
				const data = e.inputBuffer.getChannelData(0);
				for (let i = 0; i < data.length; i++) audioSamples.push(data[i]);
			};
			audioSource.connect(audioProcessor!);
			audioProcessor!.connect(audioCtx.destination);
		} catch {
			recording = false;
		}
	}

	async function stopVoiceCapture() {
		if (!recording) return;
		recording = false;
		audioSource?.disconnect();
		audioProcessor?.disconnect();
		audioStream?.getTracks().forEach((t) => t.stop());
		if (audioCtx) await audioCtx.close();

		const samples = audioSamples;
		audioSamples = [];
		audioCtx = null;
		audioSource = null;
		audioProcessor = null;
		audioStream = null;

		if (samples.length === 0) return;
		try {
			const text = await invoke<string>('voice_transcribe_buffer', { samples });
			if (text.trim()) inputValue = text.trim();
		} catch {
			/* no model or feature not enabled — silently ignore */
		}
	}

	// ── Send / submit ─────────────────────────────────────────────────────────

	async function handleSubmit() {
		const text = inputValue.trim();
		if (!text) return;
		inputValue = '';

		if (app.pendingAction) {
			const lower = text.toLowerCase();
			if (['yes', 'y', 'go ahead', 'sure', 'ok', 'okay', 'approve'].includes(lower)) {
				pushUser(text);
				await confirmPendingAction();
				return;
			} else if (['no', 'n', 'cancel', 'reject', 'stop'].includes(lower)) {
				pushUser(text);
				await rejectPendingAction('User rejected via chat');
				return;
			}
			await rejectPendingAction('User provided new input');
		}

		pushUser(text);
		try {
			await chatMessage(text);
		} catch (e) {
			console.error('chat_message failed:', e);
			pushSystem("The message couldn't be sent.");
			clearGenerating();
		}
	}

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Enter' && !e.shiftKey) {
			e.preventDefault();
			handleSubmit();
		}
	}

	function rolePrefix(role: string) {
		if (role === 'user') return 'You';
		if (role === 'assistant') return 'AI';
		return '⚙';
	}

	function timeAgo(ts: number): string {
		const diff = Date.now() - ts;
		const mins = Math.floor(diff / 60000);
		if (mins < 1) return 'now';
		if (mins < 60) return `${mins}m`;
		const hrs = Math.floor(mins / 60);
		if (hrs < 24) return `${hrs}h`;
		return `${Math.floor(hrs / 24)}d`;
	}

	function provenanceClass(text: string): string {
		if (text.includes('(owned)')) return 'prov-owned';
		if (text.includes('(external)')) return 'prov-external';
		return '';
	}

	async function copyMessage(text: string, idx: number) {
		try {
			await navigator.clipboard.writeText(text);
			copiedIdx = idx;
			setTimeout(() => {
				copiedIdx = null;
			}, 1500);
		} catch {
			/* clipboard not available */
		}
	}

	function isInjectionWarning(text: string): boolean {
		return text.includes('Injection detected');
	}

	// Snippet of the most recent message (empty when there are none — the
	// "Chat with <name>" label is rendered directly in markup instead, so it
	// stays reactive to app.aiName when the nickname changes in Settings).
	let peekSnippet = $derived.by(() => {
		const m = messages[messages.length - 1];
		if (!m) return '';
		const raw = m.text.replace(/<[^>]+>/g, '').trim();
		return raw.length > 48 ? raw.slice(0, 48) + '…' : raw;
	});
</script>

<BottomSheet bind:detent peekHeight={100}>
	{#snippet children()}
		{#if detent === 'peek'}
			<!-- ── Peek: snippet + badges + quick action buttons ── -->
			<div class="peek-row">
				<!-- svelte-ignore a11y_no_static_element_interactions -->
				<span
					class="peek-label"
					onclick={() => (detent = 'partial')}
					onkeydown={(e) => e.key === 'Enter' && (detent = 'partial')}
				>
					{#if chat.generating}
						Thinking…
					{:else if app.pendingAction}
						Action pending &middot; {app.pendingAction.level}
					{:else if !messages.length}
						Chat with {app.aiName}
					{:else}
						{peekSnippet}
					{/if}
				</span>

				{#if suggestions.pending.length > 0}
					<!-- The phone has no suggestions panel, so the badge only says how many there are. -->
					<span class="sugg-badge">{suggestions.pending.length}</span><span class="sugg-word">suggestions</span>
				{/if}

				{#if app.pendingAction}
					<button
						class="peek-approve"
						onclick={async () => { await hapticSuccess(); await confirmPendingAction(); }}
						aria-label="Approve"
					>
						&#10003;
					</button>
					<button
						class="peek-reject"
						onclick={async () => { await hapticLight(); await rejectPendingAction('User rejected via button'); }}
						aria-label="Reject"
					>
						&#10005;
					</button>
				{/if}
			</div>
		{:else}
			<!-- ── Partial / Full: scrollable message history ── -->
			<!-- v0.0.12, F-a11y, F2: the conversation, named; not live, the region below speaks. -->
			<div class="messages" bind:this={messagesEl} role="log" aria-label="Conversation" aria-live="off">
				{#each messages as msg, i}
					<div
						class="message {msg.role} {provenanceClass(msg.text)}"
						class:injection-warning={msg.role === 'system' && isInjectionWarning(msg.text)}
					>
						<div class="msg-header">
							<span class="prefix">{rolePrefix(msg.role)}</span>
							{#if msg.timestamp}
								<span class="timestamp">{timeAgo(msg.timestamp)}</span>
							{/if}
							{#if msg.role === 'assistant'}
								<button class="copy-btn" onclick={() => copyMessage(msg.text, i)} title="Copy">
									{copiedIdx === i ? '✓' : '⎘'}
								</button>
							{/if}
						</div>
						{#if msg.role === 'assistant'}
							<div class="text msg-markdown" use:outsideLinks>{@html renderMarkdown(msg.text)}</div>
						{:else}
							<span class="text">{msg.text}</span>
						{/if}
						{#if msg.offersReadableLog}
							<button class="readable-log-btn" onclick={() => (showReadableLog = true)}>Show what remains readable</button>
						{/if}
					</div>
				{/each}
				{#if showReadableLog}
					<QuarantinedLogWindow onclose={() => (showReadableLog = false)} />
				{/if}

				{#if app.pendingAction}
					<div class="action-card">
						<p class="action-desc">{app.pendingAction.description}</p>
						<div class="action-btns">
							<button
								class="qr-approve"
								onclick={async () => { await hapticSuccess(); await confirmPendingAction(); }}
							>Approve</button>
							<button
								class="qr-reject"
								onclick={async () => { await hapticLight(); await rejectPendingAction('User rejected via button'); }}
							>Reject</button>
						</div>
					</div>
				{/if}

				{#if chat.generating}
					<div class="message system">
						<span class="prefix">&hellip;</span>
						<span class="text thinking">Thinking&hellip;</span>
					</div>
				{/if}
			</div>
		{/if}
	{/snippet}

	{#snippet footer()}
		<div class="input-row">
			<button
				class="mic-btn"
				class:recording
				onpointerdown={startVoiceCapture}
				onpointerup={stopVoiceCapture}
				onpointercancel={stopVoiceCapture}
				aria-label={recording ? 'Recording… release to transcribe' : 'Hold to speak'}
				style="touch-action: none"
			>
				{recording ? '⏹' : '🎤'}
			</button>
			<input
				type="text"
				placeholder={recording ? 'Recording…' : 'Type a message…'}
				bind:value={inputValue}
				onkeydown={handleKeydown}
				readonly={recording}
			/>
			<button class="send-btn" onclick={handleSubmit} disabled={recording}>Send</button>
		</div>
	{/snippet}
</BottomSheet>

<!-- v0.0.12, F-a11y, F2: outside the detent branch (and the sheet), so the
     first message, which arrives in peek, is announced too. -->
<div class="sr-only" aria-live="polite">
	{#key announcer.seq}
		{#if announcer.announcement}<p>{announcer.announcement}</p>{/if}
	{/key}
</div>

<style>
	/* Visually hidden, still read by screen readers (v0.0.12, F-a11y, F2). */
	.sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		padding: 0;
		margin: -1px;
		overflow: hidden;
		clip: rect(0, 0, 0, 0);
		white-space: nowrap;
		border: 0;
	}

	/* ── Peek row ─────────────────────────────────────────────── */
	.peek-row {
		display: flex;
		align-items: center;
		gap: 8px;
		min-height: 44px;
		padding: 2px 0;
	}

	.peek-label {
		flex: 1;
		font-size: 0.8rem;
		color: var(--text-secondary, #bbb);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		cursor: pointer;
	}

	.sugg-badge {
		flex-shrink: 0;
		min-width: 22px;
		height: 22px;
		border-radius: 11px;
		background: var(--accent, #f59e0b);
		color: #000;
		font-size: 0.65rem;
		font-weight: 700;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 0 5px;
	}

	/* Said by a screen reader with the number, not drawn: the badge has room for the number only. */
	.sugg-word {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
		white-space: nowrap;
	}

	.peek-approve,
	.peek-reject {
		flex-shrink: 0;
		width: 32px;
		height: 32px;
		border-radius: 50%;
		border: none;
		font-size: 0.9rem;
		font-weight: 700;
		cursor: pointer;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 0;
	}
	.peek-approve {
		background: var(--success, #10b981);
		color: #fff;
	}
	.peek-reject {
		background: transparent;
		border: 1px solid var(--border, #444);
		color: var(--text-muted, #888);
	}

	/* ── Messages ─────────────────────────────────────────────── */
	.messages {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding-right: 2px; /* room for scrollbar */
	}

	.message {
		font-size: 0.85rem;
		line-height: 1.45;
		word-wrap: break-word;
	}

	.msg-header {
		display: flex;
		align-items: center;
		gap: 6px;
		margin-bottom: 2px;
	}

	.prefix { font-weight: 600; }
	.message.user .prefix     { color: var(--chat-user, #a78bfa); }
	.message.assistant .prefix { color: var(--chat-assistant, #34d399); }
	.message.system .prefix   { color: var(--chat-system, #888); }
	.message.system .text     { color: var(--text-muted, #888); font-style: italic; }

	.timestamp {
		font-size: 0.7rem;
		color: var(--text-muted, #666);
	}

	.copy-btn {
		background: none;
		border: none;
		color: var(--text-muted, #666);
		cursor: pointer;
		font-size: 0.7rem;
		padding: 0 2px;
		opacity: 0;
		transition: opacity 0.15s;
	}
	.message:hover .copy-btn { opacity: 1; }

	.prov-owned   { border-left: 2px solid var(--prov-owned, #10b981); padding-left: 8px; }
	.prov-external { border-left: 2px solid var(--prov-external, #f59e0b); padding-left: 8px; }

	.msg-markdown :global(p)    { margin: 4px 0; }
	.msg-markdown :global(code) { background: rgba(255,255,255,0.08); padding: 1px 4px; border-radius: 3px; font-size: 0.8rem; }
	.msg-markdown :global(pre)  { background: rgba(0,0,0,0.3); padding: 8px 10px; border-radius: 6px; overflow-x: auto; margin: 6px 0; }
	.msg-markdown :global(pre code) { background: none; padding: 0; }
	.msg-markdown :global(ul), .msg-markdown :global(ol) { padding-left: 18px; margin: 4px 0; }
	.msg-markdown :global(a)   { color: var(--link); }

	.thinking {
		animation: blink 1.5s ease-in-out infinite;
	}
	@keyframes blink {
		0%, 100% { opacity: 0.4; }
		50%       { opacity: 1; }
	}

	.injection-warning {
		background: color-mix(in srgb, var(--error, #ef4444) 10%, transparent);
		border-left: 3px solid var(--error, #ef4444);
		padding-left: 8px;
		border-radius: 4px;
	}
	.injection-warning .text {
		color: var(--error, #ef4444) !important;
		font-style: normal !important;
	}

	/* ── Pending action card ──────────────────────────────────── */
	.action-card {
		background: color-mix(in srgb, var(--accent, #f59e0b) 8%, transparent);
		border: 1px solid color-mix(in srgb, var(--accent, #f59e0b) 30%, transparent);
		border-radius: 8px;
		padding: 10px 12px;
		margin-top: 4px;
	}
	.action-desc {
		font-size: 0.82rem;
		color: var(--text-secondary, #ccc);
		margin: 0 0 8px;
	}
	.action-btns {
		display: flex;
		gap: 8px;
	}
	.qr-approve {
		background: var(--success, #10b981);
		color: #fff;
		border: none;
		border-radius: 6px;
		padding: 9px 18px;
		font-size: 0.85rem;
		font-weight: 600;
		cursor: pointer;
		flex: 1;
	}
	.qr-approve:active { filter: brightness(0.85); }
	.qr-reject {
		background: transparent;
		color: var(--text-secondary, #bbb);
		border: 1px solid var(--border, #444);
		border-radius: 6px;
		padding: 9px 18px;
		font-size: 0.85rem;
		cursor: pointer;
		flex: 1;
	}
	.qr-reject:active { background: var(--bg-hover, #2a2a32); }

	/* ── Input row (footer slot) ──────────────────────────────── */
	.input-row {
		display: flex;
		gap: 8px;
		align-items: center;
	}

	.mic-btn {
		flex-shrink: 0;
		width: 40px;
		height: 40px;
		border-radius: 50%;
		border: 1px solid var(--border, #333);
		background: none;
		cursor: pointer;
		font-size: 1rem;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 0;
		transition: background 0.15s;
		user-select: none;
	}
	.mic-btn.recording {
		background: color-mix(in srgb, var(--error, #ef4444) 20%, transparent);
		border-color: var(--error, #ef4444);
		animation: pulse-mic 1s ease-in-out infinite;
	}
	@keyframes pulse-mic {
		0%, 100% { box-shadow: 0 0 0 0 color-mix(in srgb, var(--error, #ef4444) 30%, transparent); }
		50%       { box-shadow: 0 0 0 6px transparent; }
	}

	.input-row input {
		flex: 1;
		background: var(--bg-input, #18181f);
		border: 1px solid var(--border, #333);
		border-radius: 8px;
		padding: 10px 12px;
		color: var(--text-primary, #e0e0e0);
		font-size: 0.9rem;
		font-family: inherit;
		outline: none;
	}
	.input-row input:focus {
		border-color: var(--accent, #f59e0b);
	}

	.send-btn {
		background: var(--accent, #f59e0b);
		color: #000;
		border: none;
		border-radius: 8px;
		padding: 10px 18px;
		font-size: 0.85rem;
		font-weight: 600;
		cursor: pointer;
		white-space: nowrap;
	}
	.send-btn:active { filter: brightness(0.88); }
	.readable-log-btn {
		margin-top: 4px;
		padding: 3px 8px;
		background: none;
		border: 1px solid var(--border);
		border-radius: 4px;
		color: var(--text-secondary);
		font-size: 0.75rem;
		cursor: pointer;
	}
</style>
