<script lang="ts">
	import { onMount } from 'svelte';
	import { app } from '$lib/stores/app.svelte';
	import { undo } from '$lib/stores/deleteUndo.svelte';
	import { focusTrap } from '$lib/actions/focusTrap';
	import {
		piiState,
		loadPii,
		loadShareRecordsForEntity,
		loadCookiesForEntity,
		refreshCookiesForEntity,
		recordsForEntity,
		inventoryForEntity,
		piiCountForEntity,
		refreshPiiRecords,
		kindForRecordId
	} from '$lib/stores/pii.svelte';
	import {
		revealPiiRecord,
		redactPiiRecord,
		deleteCookie,
		clearEntityCookies,
		type BrowserCookie,
		type PiiRecord,
		type PiiEntity
	} from '$lib/api/commands';
	import VaultAddDialog from './VaultAddDialog.svelte';
	import ConfirmQuestion from './ConfirmQuestion.svelte';
	import { Asker } from '$lib/question.svelte';
	import { markedName } from '$lib/marked';

	// C-TALK TK5: the page's own question, and the list the focus goes to when a row it asked from is removed.
	const asker = new Asker();
	let listEl: HTMLDivElement | undefined = $state();
	import PiiReviewGroups from './PiiReviewGroups.svelte';
	import { loadReviewGroups, loadPiiSignal, piiStatusWords } from '$lib/stores/piiReview.svelte';

	/** C-SWEEP SW5: a state in words (Céline, 2026-11-17), never the code's name. */
	function stateWords(state: string): string {
		switch (state) {
			case 'unreviewed':
				return 'PII suspected - TBC';
			case 'confirmed':
				return 'PII confirmed';
			case 'dismissed':
				return 'PII dismissed';
			default:
				return state;
		}
	}

	// Drag state — modeled on InboxPanel.
	let position = $state({ x: 80, y: 60 });
	let dragging = false;
	let dragStart = { x: 0, y: 0 };
	let dragOriginal = { x: 0, y: 0 };

	// Per-record revealed state. Map<recordId, plaintext>; absent = hidden.
	let revealed = $state<Record<string, string>>({});
	// Records whose reveal call is in flight, to disable repeated clicks.
	let revealing = $state<Record<string, boolean>>({});
	// Vault add dialog open/close.
	let vaultAddOpen = $state(false);

	onMount(() => {
		if (!piiState.loaded) {
			loadPii();
		}
		// C-SWEEP SW5, SW6: the review window, grouped by type, and the count.
		void loadReviewGroups().catch((e) => console.error('review window failed:', e));
		void loadPiiSignal().catch(() => {});
	});

	async function toggleReveal(record: PiiRecord) {
		if (record.id in revealed) {
			delete revealed[record.id];
			revealed = { ...revealed };
			return;
		}
		revealing[record.id] = true;
		revealing = { ...revealing };
		try {
			const plaintext = await revealPiiRecord(record.id);
			revealed[record.id] = plaintext;
			revealed = { ...revealed };
			// Refresh metadata so last_revealed_at updates in the UI.
			refreshPiiRecords();
		} catch (e) {
			console.error('reveal failed:', e);
		} finally {
			delete revealing[record.id];
			revealing = { ...revealing };
		}
	}

	async function copyValue(record: PiiRecord) {
		// Fetch fresh plaintext (don't trust the cached reveal map — the
		// user may have hidden it after a previous reveal).
		try {
			const plaintext = await revealPiiRecord(record.id);
			await navigator.clipboard.writeText(plaintext);
			// Per the plan: clipboard auto-clears after 30s.
			setTimeout(() => {
				navigator.clipboard.readText().then((current) => {
					if (current === plaintext) {
						navigator.clipboard.writeText('');
					}
				}).catch(() => { /* clipboard read denied — best effort */ });
			}, 30_000);
			refreshPiiRecords();
		} catch (e) {
			console.error('copy failed:', e);
		}
	}

	async function redact(record: PiiRecord) {
		// Confirm before destructive action — L5 per the plan.
		const ok = await asker.ask(
			`Redact this ${record.kind} record? It will be soft-deleted from the inventory.`,
			'Redact'
		);
		if (!ok) {
			await asker.giveBack();
			return;
		}
		try {
			await redactPiiRecord(record.id);
			delete revealed[record.id];
			revealed = { ...revealed };
			await refreshPiiRecords();
		} catch (e) {
			console.error('redact failed:', e);
		}
		await asker.giveBack(listEl);
	}




	function selectEntity(id: string | null) {
		piiState.selectedEntityId = id;
		piiState.activeTab = 'inventory';
	}

	// Sort entities by descending PII count, with "Self" pinned to top.
	let sortedEntities = $derived.by(() => {
		const list = [...piiState.entities];
		list.sort((a, b) => {
			if (a.kind === 'self' && b.kind !== 'self') return -1;
			if (b.kind === 'self' && a.kind !== 'self') return 1;
			return piiCountForEntity(b.id) - piiCountForEntity(a.id);
		});
		return list;
	});

	// Records with no entity_id (typically Self-PII like the user's IBAN/AVS).
	let unattributedCount = $derived(
		piiState.records.filter((r) => r.entity_id === null && r.review_state !== 'dismissed')
			.length
	);

	// Selected entity object (or null when "Unattributed" is selected).
	let selectedEntity = $derived.by(() =>
		piiState.selectedEntityId === null
			? null
			: piiState.entities.find((e) => e.id === piiState.selectedEntityId) ?? null
	);

	// Records to show in the center column based on the active tab.
	let visibleRecords = $derived.by(() => {
		const all = recordsForEntity(piiState.selectedEntityId);
		switch (piiState.activeTab) {
			case 'inventory':
				return all.filter(
					(r) => !r.stored_secret && r.review_state !== 'dismissed'
				);
			case 'vault':
				return all.filter((r) => r.stored_secret);
			default:
				// Shared / cookies tabs render their own data outside this
				// derivation.
				return [] as PiiRecord[];
		}
	});

	// Lazy-load share records when the user switches into the Shared
	// tab on a real entity (Unattributed has no share records since
	// ShareRecord requires a to_entity_id).
	$effect(() => {
		if (
			piiState.activeTab === 'shared' &&
			piiState.selectedEntityId !== null &&
			!(piiState.selectedEntityId in piiState.shareRecordsByEntity)
		) {
			loadShareRecordsForEntity(piiState.selectedEntityId);
		}
	});

	let visibleShares = $derived.by(() => {
		if (piiState.selectedEntityId === null) return [];
		return piiState.shareRecordsByEntity[piiState.selectedEntityId] ?? [];
	});

	// Lazy-load cookies on Cookies tab activation. Cookies live in
	// the native webview store, so this requires the browser to be
	// open at least once — when not open, the backend returns []
	// gracefully and we render the empty state.
	$effect(() => {
		if (
			piiState.activeTab === 'cookies' &&
			piiState.selectedEntityId !== null &&
			!(piiState.selectedEntityId in piiState.cookiesByEntity)
		) {
			loadCookiesForEntity(piiState.selectedEntityId);
		}
	});

	let visibleCookies = $derived.by(() => {
		if (piiState.selectedEntityId === null) return [] as BrowserCookie[];
		return piiState.cookiesByEntity[piiState.selectedEntityId] ?? [];
	});

	// Per-cookie revealed state (Map<"name@domain", value>).
	let cookieRevealed = $state<Record<string, string>>({});

	function cookieKey(c: BrowserCookie): string {
		return `${c.name}@${c.domain}`;
	}

	function toggleCookieReveal(c: BrowserCookie) {
		const key = cookieKey(c);
		if (key in cookieRevealed) {
			delete cookieRevealed[key];
			cookieRevealed = { ...cookieRevealed };
		} else {
			// Cookie values come back from the backend in plaintext —
			// no decrypt needed. Store in the local map so the UI
			// shows the value until the user toggles back.
			cookieRevealed[key] = c.value;
			cookieRevealed = { ...cookieRevealed };
		}
	}

	async function copyCookie(c: BrowserCookie) {
		try {
			await navigator.clipboard.writeText(c.value);
			setTimeout(() => {
				navigator.clipboard.readText().then((current) => {
					if (current === c.value) {
						navigator.clipboard.writeText('');
					}
				}).catch(() => { /* clipboard read denied */ });
			}, 30_000);
		} catch (e) {
			console.error('cookie copy failed:', e);
		}
	}

	async function deleteCookieRow(c: BrowserCookie) {
		// The cookie's name and domain came from a site: shown with their marks; the action keeps them (TK5).
		const ok = await asker.ask(
			`Delete cookie "${markedName(c.name)}" for ${markedName(c.domain)}? The site may sign you out.`,
			'Delete'
		);
		if (!ok) {
			await asker.giveBack();
			return;
		}
		try {
			await deleteCookie(c.name, c.domain, c.path);
			if (piiState.selectedEntityId !== null) {
				await refreshCookiesForEntity(piiState.selectedEntityId);
			}
		} catch (e) {
			console.error('delete_cookie failed:', e);
		}
		await asker.giveBack(listEl);
	}

	async function clearAllCookies() {
		if (piiState.selectedEntityId === null) return;
		const entity = piiState.selectedEntityId;
		const ok = await asker.ask(
			`Clear ALL cookies for this entity? You'll be signed out everywhere on its domains.`,
			'Clear all'
		);
		if (!ok) {
			await asker.giveBack();
			return;
		}
		try {
			await clearEntityCookies(entity);
			cookieRevealed = {};
			await refreshCookiesForEntity(entity);
		} catch (e) {
			console.error('clear_entity_cookies failed:', e);
		}
		await asker.giveBack(listEl);
	}

	async function promoteCookieToVault(_c: BrowserCookie) {
		// Promote-to-vault — opens the vault add dialog with the cookie's
		// value pre-filled. Implementation lives in 8c polish; for now
		// the user can copy the value and paste into the New Secret form.
		// The page's own notice, never the system's alert (C-TALK TK2).
		undo.notice = null;
		undo.error = null;
		undo.info = {
			text: 'Moving a value to the vault comes later: copy it, then use "+ New secret".',
			shownAt: Date.now()
		};
	}

	// Drag handlers
	function handleHeaderPointerDown(e: PointerEvent) {
		if (e.button !== 0) return;
		// Don't start a drag if the user clicked an interactive element
		// (close button, etc.) — setPointerCapture would otherwise steal
		// the click event before it reaches the button.
		if ((e.target as HTMLElement).closest('button, input, select, textarea, a')) return;
		dragging = true;
		dragStart = { x: e.clientX, y: e.clientY };
		dragOriginal = { x: position.x, y: position.y };
		(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
	}
	function handleHeaderPointerMove(e: PointerEvent) {
		if (!dragging) return;
		position = {
			x: dragOriginal.x + (e.clientX - dragStart.x),
			y: dragOriginal.y + (e.clientY - dragStart.y)
		};
	}
	function handleHeaderPointerUp(e: PointerEvent) {
		dragging = false;
		(e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId);
	}

	// Per-kind label for the column-1 record-count chip and the column-2 row.
	function kindLabel(kind: string): string {
		switch (kind) {
			case 'email':
				return 'Email';
			case 'phone':
				return 'Phone';
			case 'ssn':
				return 'SSN';
			case 'credit_card':
				return 'Card';
			case 'ipv4':
				return 'IP';
			case 'avs':
				return 'AVS';
			case 'iban':
				return 'IBAN';
			case 'passport':
				return 'Passport';
			case 'dob':
				return 'DOB';
			case 'address':
				return 'Address';
			case 'person_name':
				return 'Name';
			case 'org_name':
				return 'Org';
			case 'password':
				return 'Password';
			case 'api_token':
				return 'API Token';
			case 'bank_account':
				return 'Bank Account';
			case 'document_id':
				return 'Document ID';
			case 'note':
				return 'Note';
			default:
				return 'PII';
		}
	}

	function entityKindShape(kind: string): string {
		// Sovereignty Halo cue: rounded rect for Self, parallelogram for
		// external. Implemented via class so the CSS controls the actual
		// visual.
		return kind === 'self' ? 'shape-self' : 'shape-external';
	}
</script>

{#if app.piiDashboardVisible}
	<div
		class="pii-panel"
		role="dialog"
		aria-modal="false"
		aria-label="PII management dashboard"
		style="left: {position.x}px; top: {position.y}px;"
		use:focusTrap={{
			active: app.piiDashboardVisible,
			onEscape: () => (app.piiDashboardVisible = false)
		}}
	>
		<!-- svelte-ignore a11y_no_static_element_interactions -->
		<div
			class="pii-header"
			onpointerdown={handleHeaderPointerDown}
			onpointermove={handleHeaderPointerMove}
			onpointerup={handleHeaderPointerUp}
		>
			<h3>
				PII Dashboard
				{#if piiStatusWords()}
					<span class="header-badge">{piiStatusWords()}</span>
				{/if}
			</h3>
			<button
				class="close-btn"
				aria-label="Close PII dashboard"
				onclick={() => (app.piiDashboardVisible = false)}>&times;</button
			>
		</div>

		<div class="pii-body">
			<!-- Column 1: Entity list -->
			<aside class="entity-column" aria-label="Entities">
				<button
					class="entity-row {piiState.selectedEntityId === null ? 'selected' : ''}"
					onclick={() => selectEntity(null)}
				>
					<span class="entity-shape shape-unattributed"></span>
					<span class="entity-info">
						<span class="entity-name">Unattributed</span>
						<span class="entity-kind">no entity link</span>
					</span>
					<span class="entity-count">{unattributedCount}</span>
				</button>

				{#each sortedEntities as entity (entity.id)}
					<button
						class="entity-row {piiState.selectedEntityId === entity.id ? 'selected' : ''}"
						onclick={() => selectEntity(entity.id)}
					>
						<span class="entity-shape {entityKindShape(entity.kind)}"></span>
						<span class="entity-info">
							<span class="entity-name">{entity.name}</span>
							<span class="entity-kind">{entity.kind}</span>
						</span>
						<span class="entity-count">{piiCountForEntity(entity.id)}</span>
					</button>
				{/each}

				{#if sortedEntities.length === 0 && unattributedCount === 0}
					<div class="empty">No entities yet</div>
				{/if}
			</aside>

			<!-- Column 2: Entity detail -->
			<section class="detail-column">
				<header class="detail-header">
					<h4>
						{selectedEntity ? selectedEntity.name : 'Unattributed'}
					</h4>
					<nav class="tab-row" aria-label="Entity tabs">
						<button
							class="tab {piiState.activeTab === 'inventory' ? 'active' : ''}"
							onclick={() => (piiState.activeTab = 'inventory')}
						>
							Inventory ({inventoryForEntity(piiState.selectedEntityId).length})
						</button>
						<button
							class="tab {piiState.activeTab === 'vault' ? 'active' : ''}"
							onclick={() => (piiState.activeTab = 'vault')}
						>
							Vault
						</button>
						<button
							class="tab {piiState.activeTab === 'shared' ? 'active' : ''}"
							onclick={() => (piiState.activeTab = 'shared')}
							disabled={piiState.selectedEntityId === null}
							title={piiState.selectedEntityId === null
								? 'Select an entity to view its sharing ledger'
								: 'Outbound disclosures of PII to this entity'}
						>
							Shared
						</button>
						<button
							class="tab {piiState.activeTab === 'cookies' ? 'active' : ''}"
							onclick={() => (piiState.activeTab = 'cookies')}
							disabled={piiState.selectedEntityId === null}
							title={piiState.selectedEntityId === null
								? 'Select an entity to view its cookies'
								: 'Webview cookies attributable to this entity'}
						>
							Cookies
						</button>
					</nav>
				</header>

				{#if piiState.activeTab === 'vault'}
					<div class="tab-toolbar">
						<button class="primary" onclick={() => (vaultAddOpen = true)}>
							+ New secret
						</button>
					</div>
				{/if}

				{#if piiState.activeTab === 'cookies' && visibleCookies.length > 0}
					<div class="tab-toolbar">
						<button class="row-btn redact" onclick={clearAllCookies}>
							Clear all cookies (L5)
						</button>
					</div>
				{/if}

				<div class="record-list" tabindex="-1" bind:this={listEl}>
					{#if piiState.activeTab === 'cookies'}
						{#each visibleCookies as cookie (cookieKey(cookie))}
							<div class="record-row cookie-row">
								<span class="record-kind">[Cookie]</span>
								<span class="record-label">
									<code class="cookie-name">{cookie.name}</code>
									<span class="cookie-domain">{cookie.domain}</span>
								</span>
								<span class="record-value">
									{#if cookieKey(cookie) in cookieRevealed}
										<code class="value-plain">{cookieRevealed[cookieKey(cookie)]}</code>
									{:else}
										<span class="value-hidden">(hidden)</span>
									{/if}
								</span>
								<span class="record-meta">
									{#if cookie.expires}
										expires {new Date(cookie.expires).toLocaleDateString()}
									{:else}
										session
									{/if}
									{#if cookie.http_only}· HttpOnly{/if}
									{#if cookie.secure}· Secure{/if}
									{#if cookie.same_site}· {cookie.same_site}{/if}
								</span>
								<span class="record-actions">
									<button
										class="row-btn"
										onclick={() => toggleCookieReveal(cookie)}
										title={cookieKey(cookie) in cookieRevealed
											? 'Hide value'
											: 'Reveal value (L3)'}
									>
										{cookieKey(cookie) in cookieRevealed ? 'Hide' : 'Reveal'}
									</button>
									<button
										class="row-btn"
										onclick={() => copyCookie(cookie)}
										title="Copy to clipboard (auto-clears after 30s)"
									>
										Copy
									</button>
									<button
										class="row-btn"
										onclick={() => promoteCookieToVault(cookie)}
										title="Save this cookie's value as a vault entry"
									>
										Vault
									</button>
									<button
										class="row-btn redact"
										onclick={() => deleteCookieRow(cookie)}
										title="Delete cookie (L5 — irreversible session loss)"
									>
										Delete
									</button>
								</span>
							</div>
						{:else}
							<div class="empty">
								{#if piiState.selectedEntityId === null}
									Select an entity to view its cookies.
								{:else}
									No cookies on this entity's domains. Open the embedded
									browser and visit a page on the entity's domain to populate.
								{/if}
							</div>
						{/each}
					{:else if piiState.activeTab === 'shared'}
						{#each visibleShares as share (share.id)}
							<div class="record-row share-row">
								<span class="record-kind">
									[{kindLabel(kindForRecordId(share.pii_record_id))}]
								</span>
								<span class="record-label">
									via {share.channel}
									{#if share.via_url}
										· {share.via_url}
									{/if}
								</span>
								<span class="record-meta">
									{new Date(share.shared_at).toLocaleString()}
								</span>
							</div>
						{:else}
							<div class="empty">
								{#if piiState.selectedEntityId === null}
									Select an entity to view its sharing ledger.
								{:else}
									No outbound disclosures recorded for this entity yet.
								{/if}
							</div>
						{/each}
					{:else}
						{#each visibleRecords as record (record.id)}
							<div class="record-row">
								<span class="record-kind">[{kindLabel(record.kind)}]</span>
								<span class="record-label">
									{record.label ?? '(no label)'}
								</span>
								<span class="record-value">
									{#if revealing[record.id]}
										<span class="value-loading">…</span>
									{:else if record.id in revealed}
										<code class="value-plain">{revealed[record.id]}</code>
									{:else}
										<span class="value-hidden">(hidden)</span>
									{/if}
								</span>
								<span class="record-meta">
									{(record.confidence * 100).toFixed(0)}%
									{#if record.last_revealed_at}
										· {new Date(record.last_revealed_at).toLocaleDateString()}
									{/if}
								</span>
								<span class="record-actions">
									<button
										class="row-btn"
										onclick={() => toggleReveal(record)}
										title={record.id in revealed ? 'Hide value' : 'Reveal (L3)'}
									>
										{record.id in revealed ? 'Hide' : 'Reveal'}
									</button>
									<button
										class="row-btn"
										onclick={() => copyValue(record)}
										title="Copy to clipboard (auto-clears after 30s)"
									>
										Copy
									</button>
									<button
										class="row-btn redact"
										onclick={() => redact(record)}
										title="Redact (L5 — soft delete)"
									>
										Redact
									</button>
								</span>
								<span class="record-state state-{record.review_state}">
									{stateWords(record.review_state)}
								</span>
							</div>
						{/each}
						{#if visibleRecords.length === 0}
							<div class="empty">
								{#if piiState.activeTab === 'vault'}
									No secrets stored yet — click "+ New secret" above.
								{:else}
									No {piiState.activeTab} entries.
								{/if}
							</div>
						{/if}
					{/if}
				</div>
			</section>

			<!-- Column 3: the review window, grouped by type (C-SWEEP SW5): every
			     record, whatever its state, one or several selected at a time,
			     never a whole type. -->
			<aside class="review-column" aria-label="Review queue">
				<header class="review-header">
					<h4>Review queue</h4>
					{#if piiStatusWords()}
						<span class="review-count">{piiStatusWords()}</span>
					{/if}
				</header>
				<div class="review-list">
					<PiiReviewGroups />
				</div>
			</aside>
		</div>
	</div>

	<VaultAddDialog
		open={vaultAddOpen}
		onClose={() => (vaultAddOpen = false)}
		defaultEntityId={piiState.selectedEntityId}
	/>
{/if}

{#if asker.open}
	<ConfirmQuestion question={asker.open.question} verb={asker.open.verb} onanswer={asker.answer} />
{/if}

<style>
	.pii-panel {
		position: fixed;
		width: 880px;
		height: min(600px, calc(100vh - 80px));
		background: var(--bg-panel);
		border: 1px solid var(--border);
		border-radius: 12px;
		z-index: 90;
		display: flex;
		flex-direction: column;
		box-shadow: 0 8px 32px rgba(0, 0, 0, 0.4);
		overflow: hidden;
	}

	.pii-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 10px 14px;
		border-bottom: 1px solid var(--border);
		cursor: grab;
		user-select: none;
	}
	.pii-header:active {
		cursor: grabbing;
	}
	.pii-header h3 {
		margin: 0;
		font-size: 0.9rem;
		font-weight: 600;
		color: var(--text-primary);
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.header-badge {
		font-size: 0.7rem;
		padding: 2px 8px;
		border-radius: 10px;
		background: var(--accent);
		color: #000;
		font-weight: 500;
	}
	.close-btn {
		background: none;
		border: none;
		color: var(--text-secondary);
		cursor: pointer;
		font-size: 1.2rem;
		padding: 0 4px;
	}
	.close-btn:hover {
		color: var(--text-primary);
	}

	.pii-body {
		display: grid;
		grid-template-columns: 220px 1fr 240px;
		flex: 1;
		min-height: 0;
	}

	.entity-column {
		border-right: 1px solid var(--border);
		overflow-y: auto;
	}
	.entity-row {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 8px 12px;
		background: none;
		border: none;
		border-bottom: 1px solid var(--border);
		cursor: pointer;
		text-align: left;
		color: var(--text-primary);
	}
	.entity-row:hover {
		background: var(--bg-hover);
	}
	.entity-row.selected {
		background: var(--bg-selected, var(--bg-hover));
	}
	.entity-shape {
		width: 14px;
		height: 14px;
		flex-shrink: 0;
		background: var(--accent);
	}
	.entity-shape.shape-self {
		border-radius: 4px;
	}
	.entity-shape.shape-external {
		/* Parallelogram via skew. */
		transform: skewX(-20deg);
	}
	.entity-shape.shape-unattributed {
		border-radius: 50%;
		opacity: 0.5;
	}
	.entity-info {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
	}
	.entity-name {
		font-size: 0.85rem;
		font-weight: 500;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.entity-kind {
		font-size: 0.7rem;
		color: var(--text-secondary);
	}
	.entity-count {
		font-size: 0.75rem;
		color: var(--text-secondary);
		min-width: 24px;
		text-align: right;
	}

	.detail-column {
		display: flex;
		flex-direction: column;
		min-width: 0;
		min-height: 0;
	}
	.detail-header {
		padding: 10px 14px;
		border-bottom: 1px solid var(--border);
	}
	.detail-header h4 {
		margin: 0 0 8px 0;
		font-size: 0.95rem;
		color: var(--text-primary);
	}
	.tab-row {
		display: flex;
		gap: 4px;
	}
	.tab {
		background: none;
		border: 1px solid transparent;
		padding: 4px 10px;
		border-radius: 6px;
		font-size: 0.8rem;
		color: var(--text-secondary);
		cursor: pointer;
	}
	.tab:hover:not(:disabled) {
		color: var(--text-primary);
	}
	.tab.active {
		color: var(--text-primary);
		border-color: var(--border);
		background: var(--bg-hover);
	}
	.tab:disabled {
		opacity: 0.4;
		cursor: not-allowed;
	}

	.record-list {
		flex: 1;
		overflow-y: auto;
	}
	.record-row {
		display: grid;
		grid-template-columns: 80px 1fr auto auto;
		align-items: center;
		gap: 10px;
		padding: 8px 14px;
		border-bottom: 1px solid var(--border);
		font-size: 0.82rem;
	}
	.record-kind {
		font-weight: 500;
		color: var(--text-primary);
	}
	.record-label {
		color: var(--text-primary);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.record-meta {
		color: var(--text-secondary);
		font-size: 0.7rem;
	}
	.record-state {
		font-size: 0.7rem;
		padding: 2px 6px;
		border-radius: 4px;
	}
	.state-unreviewed {
		background: var(--accent);
		color: #000;
	}
	.state-confirmed {
		color: var(--text-secondary);
	}
	.state-dismissed {
		color: var(--text-secondary);
		text-decoration: line-through;
	}

	.review-column {
		border-left: 1px solid var(--border);
		display: flex;
		flex-direction: column;
		min-height: 0;
	}
	.review-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 10px 14px;
		border-bottom: 1px solid var(--border);
	}
	.review-header h4 {
		margin: 0;
		font-size: 0.9rem;
		color: var(--text-primary);
	}
	.review-count {
		font-size: 0.8rem;
		color: var(--text-secondary);
	}
	.cookie-row .cookie-name {
		font-family: monospace;
		font-size: 0.78rem;
		color: var(--text-primary);
	}
	.cookie-row .cookie-domain {
		font-size: 0.7rem;
		color: var(--text-secondary);
		margin-left: 6px;
	}

	.review-list {
		flex: 1;
		overflow-y: auto;
	}

	.review-list {
		padding: 10px 14px;
	}

	.row-btn.confirm {
		background: var(--accent);
		color: #000;
		border-color: var(--accent);
	}
	.row-btn.dismiss {
		background: var(--bg-hover);
	}

	.empty {
		padding: 16px;
		text-align: center;
		color: var(--text-secondary);
		font-size: 0.85rem;
	}

	@media (max-width: 768px) {
		/* Override drag-position inline style and collapse the 3-column
		   grid into a single column on phone-sized viewports. The user
		   navigates via in-panel state (selectedEntity / selectedRecord)
		   rather than seeing all three columns at once. */
		.pii-panel {
			left: 0 !important;
			top: max(env(safe-area-inset-top), 56px) !important;
			width: 100vw;
			max-height: calc(100vh - 56px - max(env(safe-area-inset-top), 56px));
			border-radius: 0;
			border-left: none;
			border-right: none;
		}
		.pii-body {
			grid-template-columns: 1fr;
		}
		.entity-column {
			border-right: none;
			border-bottom: 1px solid var(--border);
		}
	}
</style>
