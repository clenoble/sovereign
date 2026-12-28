/** C-TALK TK6 (spec ch. 12, *C-TALK's second part, for v0.0.15*): « The
 *  phone's messages say what failed in a plain sentence; the error's own text
 *  never reaches the screen, as on the desktop (C-READ RD1). Every message,
 *  notice and line of an error that a file the phone's layout mounts shows
 *  says what did not happen […]; the error's own text goes to the console's
 *  log, and never into what is shown. »
 *  « Its tests »: « for each place a test can make fail, the line shown holds
 *  the sentence and not a marked error text the test gives ». The places no
 *  test here reaches are held by the source scan,
 *  `mobile/ctalk.part2.source.test.ts`.
 *
 *  How a place is made to fail: through the backend mock every component test
 *  uses (`invoke`, from `vitest-setup.ts`). Each failing call throws an
 *  `Error` whose text carries a marker no sentence of the app holds; the
 *  marker must then appear nowhere in the page: not in its text, not in an
 *  accessible name or description, not in a title, not in a field's value.
 *  - « Targeted » tests make one place fail and also hold that a line is
 *    shown that says something did not happen. The contract does not give
 *    the words (« words of the same kind as the desktop's »), so the line is
 *    only held to read as a failure: it holds « not », « n't », « failed »,
 *    « unable » or « cannot ».
 *  - « Sweeps » render a component the phone mounts, let its loading calls
 *    succeed or fail, then press every button it shows, once per name, for a
 *    few rounds (fields filled in first), with every other call failing; the
 *    test lists each button after which the marker was shown. Buttons that
 *    close or cancel are not pressed. The system's questions answer « yes »
 *    here, so an action behind one still runs before TK5 is built; after it,
 *    the page's question is answered by its action button in the next round.
 *  The guardian app is out (TK6: its four lines go with the guardians' lot,
 *  decision made by Claude Fable 5.2, 2026-12-08, based on principles set by
 *  the project owner, 2026-11-14); it is not rendered here.
 *
 *  Written before the code, by another author than its implementer: whoever
 *  implements TK6 makes these pass without editing this file; a test that
 *  looks wrong is reported, not worked around.
 *
 *  Seams: the components' props and stores as their existing tests use them;
 *  a notice of the page's toast is rendered by `UndoToast.svelte`, which is
 *  rendered beside every component here. */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, waitFor, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import { mockTauriCommand } from '$lib/test/tauri';
import type {
	AccessRecoveryStatusDto,
	BrowserCookie,
	BrowserFormExtraction,
	ModelEntry,
	PiiEntity,
	PiiRecord,
	ReviewGroupDto,
	ThreadDto
} from '$lib/api/commands';
import { app } from '$lib/stores/app.svelte';
import { piiState } from '$lib/stores/pii.svelte';
import { piiReview } from '$lib/stores/piiReview.svelte';
import { recovery, closeRecovery } from '$lib/stores/recovery.svelte';
import { syncAlerts, reloadSyncAlerts } from '$lib/stores/syncAlerts.svelte';
import { undo } from '$lib/stores/deleteUndo.svelte';
import { canvas, mobileCanvas } from '$lib/stores/canvas.svelte';
import UndoToast from './UndoToast.svelte';
import ModelPanel from './ModelPanel.svelte';
import SettingsPanel from './SettingsPanel.svelte';
import SyncAlerts from './SyncAlerts.svelte';
import PiiReviewGroups from './PiiReviewGroups.svelte';
import PiiDashboardPanel from './PiiDashboardPanel.svelte';
import VaultAddDialog from './VaultAddDialog.svelte';
import SignupCapturePrompt from './SignupCapturePrompt.svelte';
import AutofillPrompt from './AutofillPrompt.svelte';
import RecoveryWizard from './RecoveryWizard.svelte';
import QuarantinedLogWindow from './QuarantinedLogWindow.svelte';
import PairQrPanel from './PairQrPanel.svelte';
import Fab from './mobile/Fab.svelte';

/** No sentence of the app holds this: if it is shown, the error's own text was. */
const MARK = 'QX7-RAW-ERROR-TEXT';

// ---- making the backend fail ---------------------------------------------------

type Handler = (args: unknown) => unknown;
const handlers = () => globalThis.__tauriHandlers as Map<string, Handler> & { get: (k: string) => Handler | undefined };

/** Every call not handled by `ok` (or by a `mockTauriCommand` of the test)
 *  fails with an error that carries the marker. */
function failAllBut(ok: Record<string, Handler> = {}) {
	const map = handlers();
	const own = Map.prototype.get;
	map.get = (cmd: string) =>
		ok[cmd] ??
		own.call(map, cmd) ??
		(() => {
			throw new Error(`${MARK} ${cmd}: the backend broke deep inside`);
		});
}

afterEach(() => {
	delete (handlers() as { get?: unknown }).get;
});

// ---- reading what is shown ---------------------------------------------------------

const ATTRS = ['aria-label', 'aria-description', 'aria-valuetext', 'aria-roledescription', 'title', 'alt', 'placeholder'];

/** Where the marker is shown: the page's text, an accessible name or
 *  description, a title, a field's value. */
function leaks(): string[] {
	const out: string[] = [];
	const text = document.body.textContent ?? '';
	const at = text.indexOf(MARK);
	if (at >= 0) out.push(`text: …${text.slice(Math.max(0, at - 60), at + MARK.length + 20).replace(/\s+/g, ' ')}…`);
	for (const el of Array.from(document.body.querySelectorAll<HTMLElement>('*'))) {
		for (const a of ATTRS) {
			const v = el.getAttribute(a);
			if (v?.includes(MARK)) out.push(`${a} of <${el.tagName.toLowerCase()}>: ${v}`);
		}
		if ((el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement) && el.value.includes(MARK)) {
			out.push(`value of <${el.tagName.toLowerCase()}>: ${el.value}`);
		}
	}
	return out;
}

/** The text of every element that holds no other element: the page's lines. */
function lines(): string[] {
	return Array.from(document.body.querySelectorAll<HTMLElement>('*'))
		.filter((e) => e.children.length === 0 && !['SCRIPT', 'STYLE'].includes(e.tagName))
		.map((e) => (e.textContent ?? '').replace(/\s+/g, ' ').trim())
		.filter((t) => t.length > 0);
}

const SAYS_WHAT_FAILED = /n't\b|\bnot\b|\bfailed\b|\bunable\b|\bcannot\b/i;

/** A line shown since `before` that says something did not happen, and the
 *  marker nowhere. */
async function expectASentenceNotTheError(before: string[]) {
	await waitFor(() => {
		const fresh = lines().filter((l) => !before.includes(l));
		expect(fresh.filter((l) => SAYS_WHAT_FAILED.test(l)), 'a new line that says what did not happen').not.toEqual([]);
	});
	expect(leaks(), "the error's own text is not shown").toEqual([]);
}

const settle = async (n = 6) => {
	for (let i = 0; i < n; i++) {
		await new Promise((r) => setTimeout(r, 0));
		await tick();
	}
};

// ---- the sweep -----------------------------------------------------------------------

const NOT_PRESSED = /^(close|cancel|back|log ?out|lock|sign out|×|✕)/i;

const nameOf = (b: HTMLElement) =>
	(b.getAttribute('aria-label') ?? b.textContent ?? '').replace(/\s+/g, ' ').trim();

/** Fills the empty fields, picks the first choice of an empty list, and ticks
 *  each box once, so a button that waits for them can be pressed. */
async function fillFields(ticked: Set<Element>) {
	for (const el of Array.from(document.body.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>('input, textarea'))) {
		if (el.disabled || el.readOnly) continue;
		const type = el instanceof HTMLInputElement ? el.type : 'text';
		if ((type === 'checkbox' || type === 'radio') && !ticked.has(el)) {
			ticked.add(el);
			if (!(el as HTMLInputElement).checked) {
				await fireEvent.click(el);
				await settle(2);
			}
			continue;
		}
		if (!['text', 'password', 'email', 'search', 'url', 'tel', 'number'].includes(type)) continue;
		if (el.value) continue;
		const value = type === 'number' ? '1' : type === 'email' ? 'me@example.org' : type === 'url' ? 'https://example.org' : 'Correct-Horse-9!';
		el.value = value;
		await fireEvent.input(el, { target: { value } });
	}
	for (const s of Array.from(document.body.querySelectorAll<HTMLSelectElement>('select'))) {
		if (s.disabled || s.value) continue;
		const option = Array.from(s.options).find((o) => o.value && !o.disabled);
		if (!option) continue;
		s.value = option.value;
		await fireEvent.change(s, { target: { value: option.value } });
	}
	await tick();
}

/** Presses every button shown, once per name (fields filled in before each
 *  press), until none is left or `most` were pressed; holds that it pressed a
 *  button matching each of `mustPress` (so a sweep that never reached the
 *  actions cannot pass), and returns the buttons after which the marker was
 *  shown, with where it was. `avoid` names buttons left alone so the sweep
 *  stays where the actions are (a tab or a row that would hide them). */
async function sweep(mustPress: RegExp[], opts: { avoid?: RegExp; most?: number } = {}): Promise<string[]> {
	const { found, pressed } = await press(opts.most ?? 60, opts.avoid);
	for (const re of mustPress) {
		expect(pressed.some((p) => re.test(p)), `the sweep pressed a button ${re} (it pressed: ${pressed.join(', ')})`).toBe(true);
	}
	return found;
}

/** The buttons a press made appear are pressed first, so what a tab or a
 *  step shows is pressed before the next tab or step hides it. */
async function press(most: number, avoid?: RegExp): Promise<{ found: string[]; pressed: string[] }> {
	const found: string[] = [];
	const pressed = new Set<string>();
	const ticked = new Set<Element>();
	const first = leaks();
	if (first.length) found.push(`before any press: ${first.join(' | ')}`);
	const all = () => Array.from(document.body.querySelectorAll<HTMLButtonElement>('button'));
	let before = new Set<HTMLButtonElement>(all());
	for (let n = 0; n < most; n++) {
		await fillFields(ticked);
		const l0 = leaks();
		const last = found[found.length - 1] ?? '';
		if (l0.length && !last.endsWith(l0.join(' | '))) found.push(`after filling the fields: ${l0.join(' | ')}`);
		const open = all().filter((b) => {
			const name = nameOf(b);
			return b.isConnected && !b.disabled && !pressed.has(name) && !NOT_PRESSED.test(name) && !avoid?.test(name);
		});
		if (open.length === 0) break;
		const b = open.find((x) => !before.has(x)) ?? open[0];
		const name = nameOf(b);
		before = new Set(all());
		pressed.add(name);
		b.focus();
		await fireEvent.click(b);
		await settle();
		const l = leaks();
		if (l.length) found.push(`after « ${name} »: ${l.join(' | ')}`);
	}
	// What was pressed, for whoever reads the run.
	console.log(`TK6 sweep pressed: ${[...pressed].map((p) => `« ${p} »`).join(', ')}`);
	return { found: [...new Set(found)], pressed: [...pressed] };
}

// ---- data ------------------------------------------------------------------------------

const model = (filename: string, over: Partial<ModelEntry> = {}): ModelEntry =>
	({ filename, size_mb: 512, is_router: false, is_reasoning: false, ...over }) as ModelEntry;

const ENTITY: PiiEntity = {
	id: 'entity:shop',
	name: 'Shop',
	kind: 'service',
	domains: ['shop.example'],
	contact_ids: [],
	notes: '',
	is_owned: false,
	created_at: '2026-01-01T00:00:00Z',
	modified_at: '2026-01-01T00:00:00Z'
};

const piiRecord = (id: string, label: string, over: Partial<PiiRecord> = {}): PiiRecord => ({
	id,
	kind: 'email',
	label,
	entity_id: ENTITY.id,
	stored_secret: false,
	confidence: 0.9,
	review_state: 'confirmed',
	discovered_at: '2026-01-01T00:00:00Z',
	last_revealed_at: null,
	use_count: 0,
	sources: [],
	...over
});

const COOKIE: BrowserCookie = {
	name: 'session',
	value: 'abc',
	domain: 'shop.example',
	path: '/',
	expires: null,
	http_only: true,
	secure: true,
	same_site: 'lax'
};

const GROUPS: ReviewGroupDto[] = [
	{
		kind: 'iban',
		label: 'IBAN',
		rows: [{ record_id: 'pii_record:1', state: 'unreviewed', state_words: 'PII suspected - TBC', documents: ['document:a'] }]
	}
];

const field = (kind: string, selector: string) => ({ kind, selector, value: '', placeholder: '', label: '' });
const extraction = (url: string, fields: ReturnType<typeof field>[]): BrowserFormExtraction => ({ url, fields });

const alertDto = (id: string, prev: string | null) => ({
	doc_id: id,
	title: `Notes ${id}`,
	device: `peer-${id}`,
	device_name: 'Laptop',
	finding: 'injected instructions in the new content',
	previous_version: prev
});

const settingsOk: Record<string, Handler> = {
	get_profile: () => ({ user_id: 'u', designation: 'Me', nickname: null, bubble_style: 'icon', display_name: null }),
	get_config: () => ({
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
	}),
	list_trash: () => [],
	list_paired_devices: () => [],
	get_local_peer_id: () => '12D3KooWPhone',
	get_p2p_settings: () => ({
		available: true,
		enabled: true,
		device_name: 'Pixel',
		enable_mdns: true,
		wifi_only: true,
		running: true
	})
};

const awaiting: AccessRecoveryStatusDto = {
	recovery_id: 'acc-1',
	phase: 'awaiting_shares',
	shares_collected: 1,
	threshold: 3,
	guardians: [{ guardian_id: 'g1', released: true }],
	error: null
};

const thread = (id: string, name: string): ThreadDto => ({ id, name, description: '', created_at: '2026-01-01T00:00:00Z' });

beforeEach(() => {
	// The system's question answers « yes », so an action behind it still runs
	// before TK5 is built; its alert and prompt say nothing.
	window.confirm = vi.fn(() => true) as unknown as typeof window.confirm;
	window.alert = vi.fn() as unknown as typeof window.alert;
	window.prompt = vi.fn(() => 'Minutes') as unknown as typeof window.prompt;
	undo.notice = null;
	undo.info = null;
	undo.error = null;
	render(UndoToast);
});

afterEach(() => {
	cleanup();
	app.modelPanelVisible = false;
	app.settingsVisible = false;
	app.piiDashboardVisible = false;
	piiState.cookiesByEntity = {};
	piiState.selectedEntityId = null;
	piiState.activeTab = 'inventory';
	closeRecovery();
});

// ---- targeted ----------------------------------------------------------------------------

describe('TK6, targeted: the line shown says what failed, never the error', () => {
	it('the model panel: its list could not be read', async () => {
		failAllBut();
		const before = lines();
		render(ModelPanel);
		app.modelPanelVisible = true;
		await settle();
		await expectASentenceNotTheError(before);
	});

	it('the model panel: a role could not be given to a model', async () => {
		failAllBut({ scan_models: () => [model('alpha.gguf')] });
		render(ModelPanel);
		app.modelPanelVisible = true;
		await settle();
		const panel = within(document.body).getByRole('dialog', { name: 'Models' });
		await waitFor(() => expect(panel.textContent).toContain('alpha.gguf'));
		const before = lines();
		const assign = within(panel).getAllByRole('button').find((b) => b.getAttribute('title') === 'Set as router model');
		expect(assign, 'the « Set as router model » button').toBeTruthy();
		await fireEvent.click(assign!);
		await settle();
		await expectASentenceNotTheError(before);
	});

	it('Settings: the profile could not be read', async () => {
		failAllBut();
		const before = lines();
		render(SettingsPanel);
		app.settingsVisible = true;
		await settle();
		await expectASentenceNotTheError(before);
	});

	it('the sync alerts: an alert could not be dismissed', async () => {
		syncAlerts.alerts = [];
		syncAlerts.previousValues = [];
		syncAlerts.olderDevices = [];
		syncAlerts.open = false;
		mockTauriCommand('list_sync_alerts', () => ({ alerts: [alertDto('a', 'commit:p')], could_not_check: null }));
		mockTauriCommand('list_previous_values', () => []);
		failAllBut();
		render(SyncAlerts, { props: { variant: 'mobile' } });
		await reloadSyncAlerts();
		await settle();
		await fireEvent.click(within(document.body).getByText(/See the alert/));
		await settle();
		const dialog = within(document.body).getByRole('dialog');
		const dismiss = within(dialog)
			.getAllByRole('button')
			.find((b) => /dismiss/i.test(nameOf(b)));
		expect(dismiss, 'a « Dismiss » button').toBeTruthy();
		const before = lines();
		await fireEvent.click(dismiss!);
		await settle();
		await expectASentenceNotTheError(before);
	});

	it('the recovery: it could not start', async () => {
		Object.assign(recovery, {
			visible: true,
			available: true,
			status: null,
			sessionOpen: false,
			starting: false,
			resuming: false,
			finalizing: false,
			polling: false,
			nextPollAt: null,
			error: null
		});
		failAllBut({ validate_password_policy: () => ({ valid: true, errors: [] }) });
		const { getByLabelText, getByRole } = render(RecoveryWizard);
		await fireEvent.input(getByLabelText('New password'), { target: { value: 'Correct-Horse-9!' } });
		await fireEvent.input(getByLabelText('Confirm new password'), { target: { value: 'Correct-Horse-9!' } });
		await settle();
		const before = lines();
		await fireEvent.click(getByRole('button', { name: 'Start recovery' }));
		await settle();
		await expectASentenceNotTheError(before);
	});

	it("the « + »: a document could not be created (« Couldn't create … » without the error)", async () => {
		const LANE = thread('thread:k', 'Kitchen');
		canvas.threads = [LANE];
		canvas.documents = [];
		mobileCanvas.currentLaneIndex = 0;
		mobileCanvas.currentLaneId = LANE.id;
		failAllBut({ canvas_load: () => ({ documents: [], threads: [LANE], relationships: [], milestones: [] }) });
		const fab = render(Fab);
		const plus = fab.container.querySelector('button.fab') as HTMLButtonElement;
		expect(plus, 'the « + » button').not.toBeNull();
		plus.focus();
		await fireEvent.click(plus);
		await settle();
		const dialog = await waitFor(() => within(document.body).getByRole('dialog', { name: 'New document' }));
		const title = within(dialog).getByRole('textbox', { name: 'Title' }) as HTMLInputElement;
		title.value = 'Minutes';
		await fireEvent.input(title, { target: { value: 'Minutes' } });
		const before = lines();
		const form = title.form;
		if (form) form.requestSubmit();
		else await fireEvent.keyDown(title, { key: 'Enter', code: 'Enter' });
		await settle();
		await waitFor(() => expect(lines().some((l) => l.includes("Couldn't create")), "« Couldn't create … » is said").toBe(true));
		await expectASentenceNotTheError(before);
	});
});

// ---- sweeps ------------------------------------------------------------------------------

/** The dashboard's entity rows and tabs: left alone, so the sweep stays on the
 *  rows whose actions it presses. */
const TABS_AND_ENTITIES = /^(Unattributed|Shop|Inventory|Vault|Shared|Cookies|\+ New secret)\b/;

describe('TK6, sweeps: no button of a component the phone mounts shows the error, whatever fails', () => {
	it('the model panel, its list failing', async () => {
		failAllBut();
		render(ModelPanel);
		app.modelPanelVisible = true;
		await settle();
		expect(await sweep([/^Refresh$/])).toEqual([]);
	});

	it('the model panel, its list read and every action failing', async () => {
		failAllBut({ scan_models: () => [model('alpha.gguf'), model('beta.gguf'), model('gamma.gguf', { is_router: true })] });
		render(ModelPanel);
		app.modelPanelVisible = true;
		await settle();
		expect(await sweep([/^R$/, /^Q$/, /^Del/])).toEqual([]);
	});

	it('Settings, everything failing', async () => {
		failAllBut();
		render(SettingsPanel);
		app.settingsVisible = true;
		await settle();
		expect(await sweep([/^Trust$/, /^Comms$/, /^Devices$/, /^Recovery$/, /^Trash/])).toEqual([]);
	});

	it('Settings, its loading read and every action failing', async () => {
		failAllBut(settingsOk);
		render(SettingsPanel);
		app.settingsVisible = true;
		await settle();
		expect(await sweep([/^Trust$/, /^Comms$/, /^Devices$/, /^Sync now$/, /^Recovery$/, /^Trash/])).toEqual([]);
	});

	it('the sync alerts, every action failing', async () => {
		syncAlerts.alerts = [];
		syncAlerts.previousValues = [];
		syncAlerts.olderDevices = [];
		syncAlerts.open = false;
		failAllBut({
			list_sync_alerts: () => ({ alerts: [alertDto('a', 'commit:p'), alertDto('b', null)], could_not_check: null }),
			list_previous_values: () => [
				{ id: 'prev:1', doc_id: 'a', title: 'Notes a', field: 'body', value: 'old', device_name: 'Laptop', replaced_at: '2026-01-01T00:00:00Z' }
			]
		});
		render(SyncAlerts, { props: { variant: 'mobile' } });
		await reloadSyncAlerts();
		await settle();
		expect(await sweep([/^See the alert/, /dismiss/i], { avoid: /^Open the/ })).toEqual([]);
	});

	it('the personal-data review groups, every action failing', async () => {
		piiReview.groups = GROUPS;
		piiReview.selected = [];
		piiReview.loaded = true;
		failAllBut();
		render(PiiReviewGroups);
		await settle();
		expect(await sweep([/./])).toEqual([]);
	});

	it('the personal-data dashboard, its lists read and every action failing', async () => {
		piiState.entities = [ENTITY];
		piiState.records = [piiRecord('pii:1', 'work address'), piiRecord('pii:2', 'bank login', { stored_secret: true, kind: 'password' })];
		piiState.loaded = true;
		piiState.selectedEntityId = ENTITY.id;
		piiState.activeTab = 'inventory';
		piiState.cookiesByEntity = { [ENTITY.id]: [COOKIE] };
		failAllBut({
			pii_review_groups: () => [],
			pii_signal: () => ({ waiting: 0 }),
			list_pii_entities: () => [ENTITY],
			list_pii_records: () => piiState.records,
			list_cookies_for_entity: () => [COOKIE],
			list_share_records_for_entity: () => []
		});
		render(PiiDashboardPanel);
		app.piiDashboardVisible = true;
		await settle();
		expect(await sweep([/^Reveal$/, /^Copy$/, /^Redact$/], { avoid: TABS_AND_ENTITIES })).toEqual([]);
	});

	it("the personal-data dashboard's cookies, read, and every action failing", async () => {
		piiState.entities = [ENTITY];
		piiState.records = [];
		piiState.loaded = true;
		piiState.selectedEntityId = ENTITY.id;
		piiState.activeTab = 'cookies';
		piiState.cookiesByEntity = { [ENTITY.id]: [COOKIE, { ...COOKIE, name: 'prefs' }] };
		failAllBut({
			pii_review_groups: () => [],
			pii_signal: () => ({ waiting: 0 }),
			list_pii_entities: () => [ENTITY],
			list_pii_records: () => [],
			list_cookies_for_entity: () => [COOKIE, { ...COOKIE, name: 'prefs' }]
		});
		render(PiiDashboardPanel);
		app.piiDashboardVisible = true;
		await settle();
		expect(await sweep([/^Delete$/, /^Clear all cookies/], { avoid: TABS_AND_ENTITIES })).toEqual([]);
	});

	it('the vault entry dialog, its saving failing', async () => {
		failAllBut();
		render(VaultAddDialog, { props: { open: true, onClose: () => {} } });
		await settle();
		expect(await sweep([/^Save secret$/])).toEqual([]);
	});

	it('the sign-up capture, generating and saving failing', async () => {
		piiState.entities = [];
		piiState.records = [];
		failAllBut();
		render(SignupCapturePrompt, {
			props: {
				open: true,
				extraction: extraction('https://shop.example/signup', [field('email', '#email'), field('password', '#pw')]),
				onClose: () => {}
			}
		});
		await settle();
		expect(await sweep([/^Generate$/, /^Save credentials$/])).toEqual([]);
	});

	it('the autofill question, filling failing', async () => {
		piiState.entities = [ENTITY];
		piiState.records = [piiRecord('pii:v', 'shop login', { stored_secret: true, kind: 'password' })];
		failAllBut();
		render(AutofillPrompt, {
			props: {
				open: true,
				extraction: extraction('https://shop.example/login', [field('email', '#email'), field('password', '#pw')]),
				onClose: () => {}
			}
		});
		await settle();
		expect(await sweep([/./])).toEqual([]);
	});

	it('the recovery, starting failing', async () => {
		Object.assign(recovery, {
			visible: true,
			available: true,
			status: null,
			sessionOpen: false,
			starting: false,
			resuming: false,
			finalizing: false,
			polling: false,
			nextPollAt: null,
			error: null
		});
		failAllBut({ validate_password_policy: () => ({ valid: true, errors: [] }) });
		render(RecoveryWizard);
		await settle();
		expect(await sweep([/^Start recovery$/])).toEqual([]);
	});

	it('the recovery, resuming and checking failing', async () => {
		Object.assign(recovery, {
			visible: true,
			available: true,
			status: { ...awaiting },
			sessionOpen: false,
			starting: false,
			resuming: false,
			finalizing: false,
			polling: false,
			nextPollAt: null,
			error: null
		});
		failAllBut({ validate_password_policy: () => ({ valid: true, errors: [] }) });
		render(RecoveryWizard);
		await settle();
		expect(await sweep([/^Resume$/])).toEqual([]);
	});

	it('the recovery, waiting for the guardians, checking failing', async () => {
		Object.assign(recovery, {
			visible: true,
			available: true,
			status: { ...awaiting },
			sessionOpen: true,
			starting: false,
			resuming: false,
			finalizing: false,
			polling: false,
			nextPollAt: null,
			error: null
		});
		failAllBut();
		render(RecoveryWizard);
		await settle();
		expect(await sweep([/^Check now$/], { avoid: /^Abandon$/ })).toEqual([]);
	});

	it('the quarantined log window, reading failing', async () => {
		failAllBut();
		render(QuarantinedLogWindow, { props: { onclose: () => {} } });
		await settle();
		expect(await sweep([])).toEqual([]);
	});

	it('the pairing panel, everything failing', async () => {
		failAllBut();
		render(PairQrPanel, { props: { onClose: () => {} } });
		await settle();
		expect(await sweep([])).toEqual([]);
	});
});
