<script lang="ts">
	/** Top-level mobile chrome.
	 *
	 *  Compose order (top to bottom):
	 *    1. LaneHeader      (sticky)
	 *    2. MobileCanvas    (fills remaining space)
	 *    3. MobileChatSheet (bottom sheet — AI chat + pending actions)
	 *    4. MobileDocReader (full-screen overlay when a doc is open)
	 *    5. Fab             (floating + above the taskbar)
	 *    6. MobileTaskbar   (anchored to bottom of the flex flow)
	 *
	 *  Existing desktop overlay panels (Search, ConfirmAction, ModelPanel,
	 *  InboxPanel, ContactPanel, PiiDashboardPanel, SettingsPanel,
	 *  SignupCapturePrompt, AutofillPrompt, ContextMenu) are still mounted
	 *  by the root +layout.svelte and overlay on top of this shell.
	 */
	import { onMount } from 'svelte';
	import { app } from '$lib/stores/app.svelte';
	import { load as canvasLoad } from '$lib/stores/canvas.svelte';
	import { panels } from '$lib/stores/documents.svelte';
	import { listPendingSuggestions, getStatus, setConnectivityState } from '$lib/api/commands';
	import { setSuggestions, type LinkSuggestion } from '$lib/stores/suggestions.svelte';
	import LaneHeader from './LaneHeader.svelte';
	import MobileCanvas from './MobileCanvas.svelte';
	import MobileTaskbar from './MobileTaskbar.svelte';
	import Fab from './Fab.svelte';
	import MobileChatSheet from './MobileChatSheet.svelte';
	import MobileDocReader from './MobileDocReader.svelte';
	import SharePickerSheet from './SharePickerSheet.svelte';
	import SyncAlerts from '../SyncAlerts.svelte';
	import { reloadSyncAlerts } from '$lib/stores/syncAlerts.svelte';

	let error = $state('');

	// Report network class to the P2P sync gate. On Android the gate holds
	// auto-sync at `Unknown` until it hears a real state; the proper source is
	// the Kotlin SovereignSyncPlugin (NetworkCallback), but until that's wired
	// the WebView's own signals open the gate on Wi-Fi.
	function reportConnectivity() {
		let kind = 'wifi';
		if (typeof navigator !== 'undefined') {
			if (navigator.onLine === false) kind = 'offline';
			// eslint-disable-next-line @typescript-eslint/no-explicit-any
			else if ((navigator as any).connection?.type === 'cellular') kind = 'cellular';
		}
		setConnectivityState(kind).catch(() => {});
	}

	onMount(() => {
		reportConnectivity();
		// eslint-disable-next-line @typescript-eslint/no-explicit-any
		const conn = (navigator as any)?.connection;
		window.addEventListener('online', reportConnectivity);
		window.addEventListener('offline', reportConnectivity);
		conn?.addEventListener?.('change', reportConnectivity);
		return () => {
			window.removeEventListener('online', reportConnectivity);
			window.removeEventListener('offline', reportConnectivity);
			conn?.removeEventListener?.('change', reportConnectivity);
		};
	});

	onMount(async () => {
		try {
			const status = await getStatus();
			app.orchestratorAvailable = status.orchestrator_available;
			await canvasLoad();
			// Alerts on changes from your devices, and previous values (C-WIRE 13).
			await reloadSyncAlerts();

			const dtos = await listPendingSuggestions();
			setSuggestions(
				dtos.map(
					(d): LinkSuggestion => ({
						id: d.id,
						fromDocId: d.from_doc_id,
						fromTitle: d.from_title,
						toDocId: d.to_doc_id,
						toTitle: d.to_title,
						relationType: d.relation_type,
						strength: d.strength,
						rationale: d.rationale,
						source: d.source
					})
				)
			);
		} catch (e) {
			console.error('list_pending_suggestions failed:', e);
			error = "The suggested links couldn't be read.";
		}
	});
</script>

<div class="mobile-shell">
	<LaneHeader />

	<main class="canvas-area" aria-label="Canvas">
		<MobileCanvas />
	</main>

	{#if error}
		<p class="error">{error}</p>
	{/if}

	<!-- Chat bottom sheet — sits above taskbar, below doc reader -->
	<MobileChatSheet />

	<!-- Full-screen doc reader — shown whenever a panel is opened.
	     Shows the topmost panel (last in array). Desktop panels array is
	     the same store; on mobile we intercept the render here instead of
	     in +page.svelte. -->
	{#if panels.length > 0}
		<MobileDocReader panel={panels[panels.length - 1]} />
	{/if}

	<Fab />
	<MobileTaskbar />

	<!-- Alerts on changes from your devices: a banner over the canvas that
	     opens a sheet; older-version notice (C-WIRE 12–13) -->
	<SyncAlerts variant="mobile" />

	<!-- Share picker — full-screen sheet when OS share sheet delivers content -->
	<SharePickerSheet />
</div>

<style>
	.mobile-shell {
		width: 100vw;
		height: 100vh;
		display: flex;
		flex-direction: column;
		overflow: hidden;
		position: relative;
		background: var(--bg-primary, #1a1a20);
	}

	.canvas-area {
		flex: 1;
		position: relative;
		overflow: hidden;
		min-height: 0;
	}

	.error {
		position: absolute;
		left: 50%;
		bottom: 120px;
		transform: translateX(-50%);
		color: var(--error, #ef4444);
		background: var(--bg-panel, #22222a);
		padding: 6px 12px;
		border-radius: 6px;
		border: 1px solid var(--border, #333);
		font-size: 0.8rem;
		z-index: 80;
		pointer-events: none;
	}
</style>
