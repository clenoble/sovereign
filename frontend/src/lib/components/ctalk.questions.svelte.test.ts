/** C-TALK TK5 and TK7 (spec ch. 12, *C-TALK's second part, for v0.0.15*):
 *  the system's yes-or-no questions become the page's own dialog, and nothing
 *  else changes.
 *
 *  TK5, for each of the five questions: « a dialog of the page, named by its
 *  question, the same words as today. Two buttons: « Cancel », and the action
 *  named by its verb (« Delete », « Redact », « Delete », « Clear all »,
 *  « Abandon »). The focus starts on « Cancel » […]. Escape and the phone's
 *  Back cancel. It follows the same rules as C-PAGE's question and TK2's
 *  dialog. » « When it closes, whatever the answer, the focus returns to the
 *  control that asked, or, when the action removed that control (a record
 *  redacted, a model deleted), to the list it stood in. »
 *  « Its tests »: « the dialog's role and name, its two buttons' names, the
 *  focus on « Cancel » when it opens, Escape and Back cancelling, the action
 *  done only by its button, and the focus returned to the control that asked
 *  or to its list ».
 *
 *  TK7: « what each action does is unchanged ». Each action's backend call is
 *  compared with the one the code made through v0.0.14 after `confirm`
 *  returned true, read in that code: `deleteModel(filename)` →
 *  `delete_model { filename }`; `redactPiiRecord(record.id)` →
 *  `redact_pii_record { id }`; `deleteCookie(c.name, c.domain, c.path)` →
 *  `delete_cookie { name, domain, path }`; `clearEntityCookies(entityId)` →
 *  `clear_entity_cookies { entityId }`; the recovery's `cancel()` →
 *  `cancel_access_recovery` with no arguments.
 *
 *  A clause decided the same night, not yet in the contract's text: a
 *  question that holds a name from elsewhere (a cookie's name and domain, a
 *  model's file name) shows it with its control and direction characters as
 *  marks, as mail shows a sender's name (ch. 13, CM19b; the desktop writes
 *  « [U+202E] » for U+202E). The dialog's name holds the marked form, never
 *  the raw character. A line break is a control character too: mail's names
 *  turn it into a space, and « [U+000A] » would also be a mark, so either is
 *  taken; the raw line break is not.
 *
 *  Written before the code, by another author than its implementer: whoever
 *  implements TK5 makes these pass without editing this file; a test that
 *  looks wrong is reported, not worked around.
 *
 *  Seams (what the code must provide; nothing else is assumed):
 *  - the panels open as today: the model panel with `app.modelPanelVisible`,
 *    its rows from `scan_models`, each row's delete button named « Del » (or
 *    a name beginning with « Delete »); the personal-data dashboard with
 *    `app.piiDashboardVisible`, on `piiState` (records of the selected entity
 *    on the « inventory » tab, each row's button « Redact »; cookies on the
 *    « cookies » tab, each row's button « Delete », and « Clear all cookies… »
 *    above them); the recovery wizard with `recovery.visible`, its « Abandon »
 *    button in the wait for the guardians (`recovery.status` waiting for
 *    shares, `recovery.sessionOpen`);
 *  - the question is rendered by the component, or by a component it renders,
 *    anywhere in the page; its role is `dialog` or `alertdialog` (C-PAGE's
 *    question is an `alertdialog`, TK2's a `dialog`), modal
 *    (`aria-modal="true"`), with two buttons and no other;
 *  - the backend calls are `invoke`'s (mocked through `mockTauriCommand`);
 *  - Back is heard through `onBackButtonPress` of `@tauri-apps/api/app`
 *    (mocked here), registered while the question is open, as C-PAGE's
 *    question and TK2's dialog do;
 *  - « the list it stood in »: an element in the panel that holds the list's
 *    remaining rows and not the panel's « Close » button (so not the panel
 *    itself). For « Clear all », which stands above the list and is removed
 *    with the last cookie, it is read as the cookie list: the element that
 *    holds its empty line (« No cookies on this entity's domains… »). The
 *    recovery has no list: after « Abandon », the focus is only held to stay
 *    in the recovery's dialog, never on the page's document.
 *  What TalkBack says of all this is « in the tree, not heard » until someone
 *  hears it on a build of v0.0.15. */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, waitFor, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import { mockTauriCommand } from '$lib/test/tauri';
import type { AccessRecoveryStatusDto, BrowserCookie, ModelEntry, PiiEntity, PiiRecord } from '$lib/api/commands';

const h = vi.hoisted(() => ({
	back: [] as Array<(payload: { canGoBack: boolean }) => void>
}));

vi.mock('@tauri-apps/api/app', async (importOriginal) => {
	const actual = await importOriginal<typeof import('@tauri-apps/api/app')>();
	return {
		...actual,
		onBackButtonPress: vi.fn(async (handler: (payload: { canGoBack: boolean }) => void) => {
			h.back.push(handler);
			return {
				unregister: vi.fn(async () => {
					const i = h.back.indexOf(handler);
					if (i >= 0) h.back.splice(i, 1);
				})
			};
		})
	};
});

import { app } from '$lib/stores/app.svelte';
import { piiState } from '$lib/stores/pii.svelte';
import { recovery, closeRecovery } from '$lib/stores/recovery.svelte';
import ModelPanel from './ModelPanel.svelte';
import PiiDashboardPanel from './PiiDashboardPanel.svelte';
import RecoveryWizard from './RecoveryWizard.svelte';

/** Every backend call the actions under test make, in order. */
let calls: Array<{ cmd: string; args: unknown }>;
let confirmSpy: ReturnType<typeof vi.fn>;

const ACTION_COMMANDS = [
	'delete_model',
	'redact_pii_record',
	'delete_cookie',
	'clear_entity_cookies',
	'cancel_access_recovery'
];
const actionCalls = () => calls.filter((c) => ACTION_COMMANDS.includes(c.cmd));

// ---- the model panel ----------------------------------------------------

const model = (filename: string): ModelEntry =>
	({ filename, size_mb: 512, is_router: false, is_reasoning: false }) as ModelEntry;

let models: ModelEntry[];

function mockModels() {
	mockTauriCommand('scan_models', () => models.map((m) => ({ ...m })));
	mockTauriCommand('delete_model', (args: { filename: string }) => {
		calls.push({ cmd: 'delete_model', args });
		models = models.filter((m) => m.filename !== args.filename);
	});
}

// ---- the personal-data dashboard ----------------------------------------

const ENTITY: PiiEntity = {
	id: 'entity:shop',
	name: 'Shop',
	kind: 'org',
	domains: ['shop.example'],
	contact_ids: [],
	notes: '',
	is_owned: false,
	created_at: '2026-01-01T00:00:00Z',
	modified_at: '2026-01-01T00:00:00Z'
};

const record = (id: string, label: string, kind = 'email'): PiiRecord => ({
	id,
	kind,
	label,
	entity_id: ENTITY.id,
	stored_secret: false,
	confidence: 0.9,
	review_state: 'confirmed',
	discovered_at: '2026-01-01T00:00:00Z',
	last_revealed_at: null,
	use_count: 0,
	sources: []
});

const cookie = (name: string, domain = 'shop.example', path = '/'): BrowserCookie => ({
	name,
	value: 'abc',
	domain,
	path,
	expires: null,
	http_only: true,
	secure: true,
	same_site: 'lax'
});

let records: PiiRecord[];
let cookies: BrowserCookie[];

function mockPii() {
	mockTauriCommand('pii_review_groups', () => []);
	mockTauriCommand('pii_signal', () => ({ waiting: 0 }));
	mockTauriCommand('list_pii_entities', () => [ENTITY]);
	mockTauriCommand('list_pii_records', () => records.map((r) => ({ ...r })));
	mockTauriCommand('list_cookies_for_entity', () => cookies.map((c) => ({ ...c })));
	mockTauriCommand('redact_pii_record', (args: { id: string }) => {
		calls.push({ cmd: 'redact_pii_record', args });
		records = records.filter((r) => r.id !== args.id);
	});
	mockTauriCommand('delete_cookie', (args: { name: string; domain: string; path: string }) => {
		calls.push({ cmd: 'delete_cookie', args });
		cookies = cookies.filter((c) => !(c.name === args.name && c.domain === args.domain && c.path === args.path));
	});
	mockTauriCommand('clear_entity_cookies', (args: { entityId: string }) => {
		calls.push({ cmd: 'clear_entity_cookies', args });
		const n = cookies.length;
		cookies = [];
		return n;
	});
}

function openPii(tab: 'inventory' | 'cookies') {
	piiState.entities = [ENTITY];
	piiState.records = records.map((r) => ({ ...r }));
	piiState.loaded = true;
	piiState.selectedEntityId = ENTITY.id;
	piiState.activeTab = tab;
	piiState.cookiesByEntity = { [ENTITY.id]: cookies.map((c) => ({ ...c })) };
}

// ---- the recovery --------------------------------------------------------

const awaiting: AccessRecoveryStatusDto = {
	recovery_id: 'acc-1',
	phase: 'awaiting_shares',
	shares_collected: 1,
	threshold: 3,
	guardians: [{ guardian_id: 'g1', released: true }],
	error: null
};

function mockRecovery() {
	mockTauriCommand('cancel_access_recovery', (args: unknown) => {
		calls.push({ cmd: 'cancel_access_recovery', args });
	});
	mockTauriCommand('access_recovery_poll', () => awaiting);
	mockTauriCommand('access_recovery_status', () => awaiting);
}

beforeEach(() => {
	calls = [];
	h.back.length = 0;
	models = [model('alpha.gguf'), model('beta.gguf')];
	records = [record('pii:1', 'work address'), record('pii:2', 'home address')];
	cookies = [cookie('session'), cookie('prefs')];
	// The system's question is a spy that answers « no »: it must never be
	// asked, and a code that still asks through it opens no dialog of the page.
	confirmSpy = vi.fn(() => false);
	window.confirm = confirmSpy as unknown as typeof window.confirm;
	mockModels();
	mockPii();
	mockRecovery();
});

afterEach(() => {
	cleanup();
	app.modelPanelVisible = false;
	app.piiDashboardVisible = false;
	piiState.cookiesByEntity = {};
	piiState.selectedEntityId = null;
	piiState.activeTab = 'inventory';
	closeRecovery();
});

// ---- helpers ---------------------------------------------------------------

/** The page's question named `name`, role `dialog` or `alertdialog`. */
function questionNamed(name: string | RegExp): HTMLElement | null {
	const body = within(document.body);
	return body.queryByRole('dialog', { name }) ?? body.queryByRole('alertdialog', { name });
}

async function findQuestion(name: string | RegExp): Promise<HTMLElement> {
	await waitFor(() => expect(questionNamed(name), `a dialog of the page named « ${name} »`).not.toBeNull());
	return questionNamed(name)!;
}

/** Among the buttons of `scope` named `name`, the one nearest an element whose
 *  text holds every one of `texts`: the button of that row. */
function rowButton(scope: HTMLElement, name: string | RegExp, texts: string[]): HTMLElement {
	const all = within(scope).queryAllByRole('button', { name });
	const distance = (b: HTMLElement) => {
		let e: HTMLElement | null = b.parentElement;
		for (let i = 1; e && e !== scope.parentElement; i++, e = e.parentElement) {
			const t = e.textContent ?? '';
			if (texts.every((x) => t.includes(x))) return i;
		}
		return Infinity;
	};
	const sorted = [...all].sort((a, b) => distance(a) - distance(b));
	expect(sorted.length && distance(sorted[0]), `a button ${name} in the row of ${texts.join(', ')}`).toBeLessThan(Infinity);
	return sorted[0];
}

/** A tap on a control: it takes the focus, as a tap or a key does, then the click. */
async function tap(el: HTMLElement) {
	el.focus();
	await fireEvent.click(el);
	await tick();
}

async function pressEscape(target: Element) {
	await fireEvent.keyDown(target, { key: 'Escape', code: 'Escape' });
	await tick();
}

/** The phone's Back, as the host hands it to the page: to the listeners
 *  registered since the question opened. */
async function pressBack(before: number) {
	await waitFor(() => expect(h.back.length, 'a Back listener while the question is open').toBeGreaterThan(before));
	for (const handler of h.back.slice(before)) handler({ canGoBack: false });
	await tick();
}

const settle = async () => {
	for (let i = 0; i < 5; i++) {
		await new Promise((r) => setTimeout(r, 0));
		await tick();
	}
};

/** The text that gives a dialog its name, as written in the page (before any
 *  normalisation of white space): its `aria-label`, or the text of the
 *  elements its `aria-labelledby` names. */
function nameSource(dialog: HTMLElement): string {
	const label = dialog.getAttribute('aria-label');
	if (label !== null) return label;
	const ids = (dialog.getAttribute('aria-labelledby') ?? '').split(/\s+/).filter(Boolean);
	return ids.map((id) => document.getElementById(id)?.textContent ?? '').join(' ');
}

// ---- the five questions ------------------------------------------------------

interface Case {
	what: string;
	question: string;
	verb: string;
	/** Renders the panel and returns the control that asks. */
	open: () => Promise<HTMLElement>;
	/** The call the action makes, as through v0.0.14 after `confirm` said yes (TK7). */
	call: { cmd: string; args: unknown };
	/** Where the focus goes after the action: the control, or « the list it
	 *  stood in » (the element is checked by `isTheList`). */
	afterAction: 'control' | 'list' | 'inside';
	isTheList?: (el: HTMLElement) => boolean;
	/** The dialog the panel itself is (for « inside »). */
	panel: () => HTMLElement | null;
}

const panelNamed = (name: string) => () => within(document.body).queryByRole('dialog', { name });
const closeButtonOf = (panel: HTMLElement | null) =>
	panel ? within(panel).queryAllByRole('button').filter((b) => /^close\b/i.test(b.getAttribute('aria-label') ?? b.textContent?.trim() ?? '')) : [];

/** « The list it stood in »: an element in the panel, not the panel itself
 *  (it does not hold the panel's « Close »), that holds every one of `rows`. */
const listHolding = (panelName: string, rows: string[]) => (el: HTMLElement) => {
	const panel = panelNamed(panelName)();
	if (!panel || !panel.contains(el) || el === panel) return false;
	if (closeButtonOf(panel).some((b) => el.contains(b))) return false;
	const t = el.textContent ?? '';
	return rows.every((r) => t.includes(r));
};

async function openModels(): Promise<HTMLElement> {
	render(ModelPanel);
	app.modelPanelVisible = true;
	await settle();
	const panel = await waitFor(() => within(document.body).getByRole('dialog', { name: 'Models' }));
	await waitFor(() => expect(panel.textContent).toContain('alpha.gguf'));
	return panel;
}

async function openPiiPanel(tab: 'inventory' | 'cookies'): Promise<HTMLElement> {
	openPii(tab);
	render(PiiDashboardPanel);
	app.piiDashboardVisible = true;
	await settle();
	return await waitFor(() => within(document.body).getByRole('dialog', { name: /PII/i }));
}

const CASES: Case[] = [
	{
		what: "the model panel's « Delete model »",
		question: 'Delete model "alpha.gguf"?',
		verb: 'Delete',
		open: async () => rowButton(await openModels(), /^(Del|Delete\b)/, ['alpha.gguf']),
		call: { cmd: 'delete_model', args: { filename: 'alpha.gguf' } },
		afterAction: 'list',
		isTheList: listHolding('Models', ['beta.gguf']),
		panel: panelNamed('Models')
	},
	{
		what: "the personal-data dashboard's « Redact »",
		question: 'Redact this email record? It will be soft-deleted from the inventory.',
		verb: 'Redact',
		open: async () => rowButton(await openPiiPanel('inventory'), 'Redact', ['work address']),
		call: { cmd: 'redact_pii_record', args: { id: 'pii:1' } },
		afterAction: 'list',
		isTheList: (el) => {
			const panel = within(document.body).queryByRole('dialog', { name: /PII/i });
			if (!panel || !panel.contains(el) || el === panel) return false;
			if (closeButtonOf(panel).some((b) => el.contains(b))) return false;
			return (el.textContent ?? '').includes('home address');
		},
		panel: () => within(document.body).queryByRole('dialog', { name: /PII/i })
	},
	{
		what: "the personal-data dashboard's « Delete cookie »",
		question: 'Delete cookie "session" for shop.example? The site may sign you out.',
		verb: 'Delete',
		open: async () => rowButton(await openPiiPanel('cookies'), 'Delete', ['session', 'shop.example']),
		call: { cmd: 'delete_cookie', args: { name: 'session', domain: 'shop.example', path: '/' } },
		afterAction: 'list',
		isTheList: (el) => {
			const panel = within(document.body).queryByRole('dialog', { name: /PII/i });
			if (!panel || !panel.contains(el) || el === panel) return false;
			if (closeButtonOf(panel).some((b) => el.contains(b))) return false;
			return (el.textContent ?? '').includes('prefs');
		},
		panel: () => within(document.body).queryByRole('dialog', { name: /PII/i })
	},
	{
		what: "the personal-data dashboard's « Clear all cookies »",
		question: "Clear ALL cookies for this entity? You'll be signed out everywhere on its domains.",
		verb: 'Clear all',
		open: async () => within(await openPiiPanel('cookies')).getByRole('button', { name: /^Clear all cookies/ }),
		call: { cmd: 'clear_entity_cookies', args: { entityId: ENTITY.id } },
		afterAction: 'list',
		isTheList: (el) => {
			const panel = within(document.body).queryByRole('dialog', { name: /PII/i });
			if (!panel || !panel.contains(el) || el === panel) return false;
			if (closeButtonOf(panel).some((b) => el.contains(b))) return false;
			return /No cookies on this entity's domains/.test(el.textContent ?? '');
		},
		panel: () => within(document.body).queryByRole('dialog', { name: /PII/i })
	},
	{
		what: "the recovery's « Abandon »",
		question:
			'Abandon this recovery? Any guardian who already released a share will need to release again if you restart.',
		verb: 'Abandon',
		open: async () => {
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
			render(RecoveryWizard);
			await settle();
			const card = within(document.body).getByRole('dialog', { name: 'Recover your account' });
			return within(card).getByRole('button', { name: 'Abandon' });
		},
		call: { cmd: 'cancel_access_recovery', args: undefined },
		afterAction: 'inside',
		panel: panelNamed('Recover your account')
	}
];

for (const c of CASES) {
	describe(`TK5: ${c.what} asks in the page's own dialog`, () => {
		it(`is a modal dialog of the page named « ${c.question} », never the system's question`, async () => {
			const asker = await c.open();
			await tap(asker);
			const q = await findQuestion(c.question);
			expect(q.getAttribute('aria-modal'), 'modal, as C-PAGE’s question and TK2’s dialog').toBe('true');
			expect(confirmSpy).not.toHaveBeenCalled();
		});

		it(`has two buttons, « Cancel » and « ${c.verb} », and no other`, async () => {
			await tap(await c.open());
			const q = await findQuestion(c.question);
			const names = within(q)
				.queryAllByRole('button')
				.map((b) => (b.getAttribute('aria-label') ?? b.textContent ?? '').replace(/\s+/g, ' ').trim());
			expect(names.sort()).toEqual(['Cancel', c.verb].sort());
			expect(within(q).getByRole('button', { name: 'Cancel' })).toBeTruthy();
			expect(within(q).getByRole('button', { name: c.verb })).toBeTruthy();
		});

		it('the focus is on « Cancel » when it opens, and nothing is done before an answer', async () => {
			await tap(await c.open());
			const q = await findQuestion(c.question);
			const cancel = within(q).getByRole('button', { name: 'Cancel' });
			await waitFor(() => expect(document.activeElement, 'the focus is on « Cancel »').toBe(cancel));
			await settle();
			expect(actionCalls(), 'no action while the question is open').toEqual([]);
		});

		it('« Cancel » does nothing, closes the question, and the focus returns to the control that asked', async () => {
			const asker = await c.open();
			await tap(asker);
			const q = await findQuestion(c.question);
			await tap(within(q).getByRole('button', { name: 'Cancel' }));
			await waitFor(() => expect(questionNamed(c.question), 'the question is closed').toBeNull());
			await settle();
			expect(actionCalls()).toEqual([]);
			expect(confirmSpy).not.toHaveBeenCalled();
			await waitFor(() => expect(document.activeElement, 'the focus is on the control that asked').toBe(asker));
		});

		it('Escape cancels: nothing is done, and the focus returns to the control that asked', async () => {
			const asker = await c.open();
			await tap(asker);
			const q = await findQuestion(c.question);
			const cancel = within(q).getByRole('button', { name: 'Cancel' });
			await waitFor(() => expect(document.activeElement).toBe(cancel));
			await pressEscape(document.activeElement ?? q);
			await waitFor(() => expect(questionNamed(c.question), 'the question is closed').toBeNull());
			await settle();
			expect(actionCalls()).toEqual([]);
			await waitFor(() => expect(document.activeElement, 'the focus is on the control that asked').toBe(asker));
		});

		it("the phone's Back cancels: nothing is done, and the focus returns to the control that asked", async () => {
			const asker = await c.open();
			const before = h.back.length;
			await tap(asker);
			await findQuestion(c.question);
			await pressBack(before);
			await waitFor(() => expect(questionNamed(c.question), 'the question is closed').toBeNull());
			await settle();
			expect(actionCalls()).toEqual([]);
			await waitFor(() => expect(document.activeElement, 'the focus is on the control that asked').toBe(asker));
		});

		it(`« ${c.verb} » does the action, as before (TK7), and the focus goes where TK5 says`, async () => {
			const asker = await c.open();
			await tap(asker);
			const q = await findQuestion(c.question);
			await tap(within(q).getByRole('button', { name: c.verb }));
			await waitFor(() => expect(questionNamed(c.question), 'the question is closed').toBeNull());
			await waitFor(() => expect(actionCalls(), 'the same call as through v0.0.14 (TK7)').toEqual([c.call]));
			await settle();
			expect(confirmSpy).not.toHaveBeenCalled();
			// Each of these actions removes the control that asked (its row, or
			// « Clear all » with the last cookie), so the list is the target; a
			// row's button reused for another row is not « the control that asked ».
			if (c.afterAction === 'control') {
				await waitFor(() => expect(document.activeElement, 'the focus is on the control that asked').toBe(asker));
			} else if (c.afterAction === 'list') {
				await waitFor(() => {
					const el = document.activeElement as HTMLElement | null;
					expect(el && el !== document.body && c.isTheList!(el), `the focus is on the list it stood in (it is on ${el?.outerHTML.slice(0, 120)})`).toBe(true);
				});
			} else {
				await waitFor(() => {
					const el = document.activeElement as HTMLElement | null;
					const panel = c.panel();
					expect(el && el !== document.body && !!panel && panel.contains(el), `the focus stays in the dialog, never on the page's document (it is on ${el?.outerHTML.slice(0, 120)})`).toBe(true);
				});
			}
		});
	});
}

// ---- names from elsewhere, shown with marks ------------------------------------

const RLO = '‮';
/** The marked forms the clause takes for `before` + U+202E + `middle` + line
 *  break + `after`: the line break as a space (mail's names) or as a mark. */
const markedForms = (before: string, middle: string, after: string) => [
	`${before}[U+202E]${middle} ${after}`,
	`${before}[U+202E]${middle}[U+000A]${after}`
];

async function expectMarkedQuestion(q: HTMLElement, names: string[], rawPiece: string) {
	const source = nameSource(q);
	expect(source.includes(RLO), "the dialog's name never holds the raw U+202E").toBe(false);
	expect(source.includes(rawPiece), "the dialog's name never holds the raw line break of the name").toBe(false);
	expect((q.textContent ?? '').includes(RLO), 'the question shows no raw U+202E').toBe(false);
	expect(names.some((n) => questionNamed(n) === q), `the dialog's name is one of: ${names.join(' | ')}`).toBe(true);
}

describe('TK5, names from elsewhere: the question shows them with their control and direction characters as marks', () => {
	it("a cookie's name: its U+202E as « [U+202E] » and its line break not raw, in the dialog's name; the call keeps the real name", async () => {
		const name = `sess${RLO}ion\nX`;
		cookies = [cookie(name), cookie('prefs')];
		const panel = await openPiiPanel('cookies');
		await tap(rowButton(panel, 'Delete', ['sess', 'shop.example']));
		const accepted = markedForms('sess', 'ion', 'X').map((m) => `Delete cookie "${m}" for shop.example? The site may sign you out.`);
		const q = await waitFor(() => {
			const found = accepted.map((n) => questionNamed(n)).find((x) => x);
			expect(found, `a dialog named one of: ${accepted.join(' | ')}`).toBeTruthy();
			return found!;
		});
		await expectMarkedQuestion(q, accepted, 'ion\nX');
		await tap(within(q).getByRole('button', { name: 'Delete' }));
		await waitFor(() =>
			expect(actionCalls(), 'the action is unchanged (TK7): the real name').toEqual([
				{ cmd: 'delete_cookie', args: { name, domain: 'shop.example', path: '/' } }
			])
		);
	});

	it("a cookie's domain: its U+202E as « [U+202E] » and its line break not raw, in the dialog's name; the call keeps the real domain", async () => {
		const domain = `shop${RLO}.example\nevil`;
		cookies = [cookie('session', domain), cookie('prefs')];
		const panel = await openPiiPanel('cookies');
		await tap(rowButton(panel, 'Delete', ['session', 'evil']));
		const accepted = markedForms('shop', '.example', 'evil').map(
			(m) => `Delete cookie "session" for ${m}? The site may sign you out.`
		);
		const q = await waitFor(() => {
			const found = accepted.map((n) => questionNamed(n)).find((x) => x);
			expect(found, `a dialog named one of: ${accepted.join(' | ')}`).toBeTruthy();
			return found!;
		});
		await expectMarkedQuestion(q, accepted, '.example\nevil');
		await tap(within(q).getByRole('button', { name: 'Delete' }));
		await waitFor(() =>
			expect(actionCalls(), 'the action is unchanged (TK7): the real domain').toEqual([
				{ cmd: 'delete_cookie', args: { name: 'session', domain, path: '/' } }
			])
		);
	});

	it("a model's file name: its U+202E as « [U+202E] » and its line break not raw, in the dialog's name; the call keeps the real file name", async () => {
		const filename = `alpha${RLO}fdp\nexe.gguf`;
		models = [model(filename), model('beta.gguf')];
		render(ModelPanel);
		app.modelPanelVisible = true;
		await settle();
		const panel = await waitFor(() => within(document.body).getByRole('dialog', { name: 'Models' }));
		await waitFor(() => expect(panel.textContent).toContain('beta.gguf'));
		await tap(rowButton(panel, /^(Del|Delete\b)/, ['alpha']));
		const accepted = markedForms('alpha', 'fdp', 'exe.gguf').map((m) => `Delete model "${m}"?`);
		const q = await waitFor(() => {
			const found = accepted.map((n) => questionNamed(n)).find((x) => x);
			expect(found, `a dialog named one of: ${accepted.join(' | ')}`).toBeTruthy();
			return found!;
		});
		await expectMarkedQuestion(q, accepted, 'fdp\nexe');
		await tap(within(q).getByRole('button', { name: 'Delete' }));
		await waitFor(() =>
			expect(actionCalls(), 'the action is unchanged (TK7): the real file name').toEqual([
				{ cmd: 'delete_model', args: { filename } }
			])
		);
	});
});
