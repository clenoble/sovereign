/** C-TALK TK1 (spec ch. 12, *The phone, for TalkBack — contract (C-TALK)*,
 *  v2.0.173): « Every close button the phone reaches says « Close ». The
 *  Inbox's, a contact's details', Settings' and the model panel's close
 *  buttons are named « Close », as the lane switcher's already is. » Through
 *  v0.0.13 they were named by their sign, so TalkBack said « times » or
 *  « multiplication X ».
 *
 *  Each panel is rendered open, on its own. In it, a button named exactly
 *  « Close » closes the panel, and no button is named by a close sign alone.
 *  The source scan of the same rule over every file the layout mounts on the
 *  phone is `mobile/ctalk.source.test.ts`.
 *
 *  The suggestions panel is not among them: the phone has no suggestions
 *  panel (ch. 03, the panel belongs to the desktop layout). Its close test,
 *  written for v2.0.170, is gone. TK1's line on the Chat sheet's badge holds
 *  instead: « While the phone has no panel, the badge gives the number of
 *  suggestions as text » and « is not a button » (decision made by Claude
 *  Fable 5.2, 2026-11-26, based on principles set by the project owner,
 *  2026-11-14).
 *
 *  Written before the code, by another author than its implementer: whoever
 *  implements C-TALK makes these pass without editing this file; a test that
 *  looks wrong is reported, not worked around.
 *
 *  Seams: the panels keep their dialog's names (« Inbox », « Contact details
 *  for {name} », « Settings », « Models ») and their open state in `app`
 *  (`inboxVisible`, `contactPanelState`, `settingsVisible`,
 *  `modelPanelVisible`). The badge is in `mobile/MobileChatSheet.svelte`, in
 *  its first (peek) height, while `suggestions.pending` is not empty. What
 *  TalkBack says is « in the tree, not heard » until someone hears it on a
 *  build of v0.0.14. */
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { fireEvent, render, waitFor, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import { mockTauriCommand } from '$lib/test/tauri';
import { app } from '$lib/stores/app.svelte';
import InboxPanel from './InboxPanel.svelte';
import ContactPanel from './ContactPanel.svelte';
import SettingsPanel from './SettingsPanel.svelte';
import ModelPanel from './ModelPanel.svelte';
import LaneSwitcherSheet from './mobile/LaneSwitcherSheet.svelte';
import MobileChatSheet from './mobile/MobileChatSheet.svelte';
import { suggestions, type LinkSuggestion } from '$lib/stores/suggestions.svelte';
import { chat } from '$lib/stores/chat.svelte';

/** A name that is a close sign and nothing else: what TalkBack read as
 *  « times » or « multiplication X ». */
const SIGN_ONLY = /^\s*[×✕✖✗✘╳⨯]\s*$/;

function mockSettings() {
	mockTauriCommand('get_profile', () => ({
		user_id: 'u',
		designation: 'Me',
		nickname: null,
		bubble_style: 'icon',
		display_name: null
	}));
	mockTauriCommand('get_config', () => ({
		ai_model_dir: '',
		ai_router_model: '',
		ai_reasoning_model: '',
		ai_n_gpu_layers: 0,
		ai_n_ctx: 2048,
		ai_prompt_format: 'chatml',
		crypto_enabled: true,
		crypto_keystroke_enabled: false,
		crypto_max_login_attempts: 10,
		crypto_lockout_seconds: 300,
		ui_theme: 'dark'
	}));
	mockTauriCommand('list_trash', () => []);
	mockTauriCommand('list_paired_devices', () => []);
	mockTauriCommand('get_local_peer_id', () => '12D3KooWPhone');
	mockTauriCommand('get_p2p_settings', () => ({
		available: true,
		enabled: true,
		device_name: 'Pixel',
		enable_mdns: true,
		wifi_only: true,
		running: true
	}));
}

function noSignOnlyButton(panel: HTMLElement) {
	// The accessible name, as the tree gives it (aria-label first, then the content).
	const named = within(panel).queryAllByRole('button', { name: SIGN_ONLY });
	expect(
		named.map((b) => b.outerHTML.slice(0, 120)),
		'no button named by a close sign alone'
	).toEqual([]);
}

beforeEach(() => {
	app.inboxVisible = false;
	app.contactPanelState = null;
	app.settingsVisible = false;
	mockTauriCommand('list_contacts', () => [
		{ id: 'contact:a', name: 'Ada', avatar: null, unread_count: 0, channels: ['email'] }
	]);
	mockTauriCommand('get_contact_detail', () => ({
		id: 'contact:a',
		name: 'Ada',
		avatar: null,
		notes: '',
		addresses: [{ channel: 'email', address: 'ada@example.org', display_name: null, is_primary: true }],
		conversations: []
	}));
	mockSettings();
	mockTauriCommand('scan_models', () => []);
	app.modelPanelVisible = false;
	suggestions.visible = false;
	suggestions.pending = [];
});

afterEach(() => {
	app.inboxVisible = false;
	app.contactPanelState = null;
	app.settingsVisible = false;
	app.modelPanelVisible = false;
	suggestions.visible = false;
});

describe('TK1: the four close buttons say « Close »', () => {
	it("the Inbox's close button is named « Close », and closes it", async () => {
		const r = render(InboxPanel);
		app.inboxVisible = true;
		await tick();
		const panel = await r.findByRole('dialog', { name: 'Inbox' });
		noSignOnlyButton(panel);
		await fireEvent.click(within(panel).getByRole('button', { name: 'Close' }));
		await tick();
		expect(app.inboxVisible).toBe(false);
	});

	it("a contact's details' close button is named « Close », and closes them", async () => {
		const r = render(ContactPanel);
		app.contactPanelState = { contactId: 'contact:a' };
		const panel = await r.findByRole('dialog', { name: 'Contact details for Ada' });
		noSignOnlyButton(panel);
		await fireEvent.click(within(panel).getByRole('button', { name: 'Close' }));
		await tick();
		expect(app.contactPanelState).toBeNull();
	});

	it("Settings' close button is named « Close », and closes it", async () => {
		const r = render(SettingsPanel);
		app.settingsVisible = true;
		await tick();
		const panel = await r.findByRole('dialog', { name: 'Settings' });
		noSignOnlyButton(panel);
		await fireEvent.click(within(panel).getByRole('button', { name: 'Close' }));
		await waitFor(() => expect(app.settingsVisible).toBe(false));
	});

	it("the model panel's close button is named « Close », and closes it", async () => {
		const r = render(ModelPanel);
		app.modelPanelVisible = true;
		await tick();
		const panel = await r.findByRole('dialog', { name: 'Models' });
		noSignOnlyButton(panel);
		await fireEvent.click(within(panel).getByRole('button', { name: 'Close' }));
		await tick();
		expect(app.modelPanelVisible).toBe(false);
	});

	it("as the lane switcher's already is (the reference, green today)", async () => {
		const r = render(LaneSwitcherSheet, { props: { open: true } });
		await tick();
		expect(r.getAllByRole('button', { name: 'Close' }).length).toBeGreaterThan(0);
		noSignOnlyButton(r.container as HTMLElement);
	});
});

const suggestion = (i: number): LinkSuggestion => ({
	id: `suggestion:${i}`,
	fromDocId: `document:a${i}`,
	fromTitle: `From ${i}`,
	toDocId: `document:b${i}`,
	toTitle: `To ${i}`,
	relationType: 'references',
	strength: 0.5,
	rationale: '',
	source: 'test'
});

/** Text a screen reader reads: not under `aria-hidden="true"`, not hidden. */
function readable(e: HTMLElement): boolean {
	return !e.closest('[aria-hidden="true"], [hidden]');
}

describe('TK1: the suggestions badge says a number, and is not a button', () => {
	// Seven, a number nothing else in the sheet shows.
	const COUNT = 7;

	async function sheetWithSuggestions() {
		app.pendingAction = null;
		app.aiName = 'AI';
		chat.messages = [];
		chat.generating = false;
		suggestions.pending = Array.from({ length: COUNT }, (_, i) => suggestion(i));
		const r = render(MobileChatSheet);
		await tick();
		await tick();
		return r;
	}

	it('no button is there for the suggestions: none named « View suggestions », none named by the number', async () => {
		const r = await sheetWithSuggestions();
		const buttons = within(r.container).queryAllByRole('button');
		const forSuggestions = buttons.filter((b) => {
			const name = (b.getAttribute('aria-label') ?? b.textContent ?? '').replace(/\s+/g, ' ').trim();
			return /suggestion/i.test(name) || name === String(COUNT) || (b.textContent ?? '').trim() === String(COUNT);
		});
		expect(forSuggestions.map((b) => b.outerHTML.slice(0, 120)), 'no button for the suggestions').toEqual([]);
		expect(within(r.container).queryByRole('button', { name: /view suggestions/i })).toBeNull();
	});

	it('the number of suggestions is in the sheet as text a screen reader reads', async () => {
		const r = await sheetWithSuggestions();
		const holders = Array.from(r.container.querySelectorAll<HTMLElement>('*')).filter(
			(e) =>
				new RegExp(`(^|\\D)${COUNT}(\\D|$)`).test(
					Array.from(e.childNodes)
						.filter((n) => n.nodeType === Node.TEXT_NODE)
						.map((n) => n.textContent ?? '')
						.join('')
				) &&
				readable(e) &&
				!e.closest('button')
		);
		expect(holders.length, `the number ${COUNT}, as text outside any button`).toBeGreaterThan(0);
	});
});
