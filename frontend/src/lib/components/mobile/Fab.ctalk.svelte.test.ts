/** C-TALK TK2 (spec ch. 12, *The phone, for TalkBack — contract (C-TALK)*):
 *  « New document » and « New lane » ask in the page's own dialog, and the
 *  « + » menu's other messages are shown by the page's own notices.
 *
 *  - The dialog: a dialog of the page, named by its title (« New document »,
 *    « New lane »). Its field is named (« Title », « Name ») and takes the
 *    focus when the dialog opens. Enter creates. Escape and the phone's Back
 *    cancel. Afterwards, the focus returns to the « + » button. An empty name
 *    creates nothing, and the dialog says why, as text that a screen reader
 *    reads.
 *  - It follows the same rules as C-PAGE's question: here, that it is modal
 *    (`aria-modal="true"`), and that Back is heard as C-PAGE's question hears
 *    it.
 *  - The « + » menu's other messages, an error included (« Couldn't create … »)
 *    and the three « arrives later » lines of Message, Capture and Secret, are
 *    shown by the page's own notices, not by the system's alert.
 *
 *  Written before the code, by another author than its implementer: whoever
 *  implements C-TALK makes these pass without editing this file; a test that
 *  looks wrong is reported, not worked around.
 *
 *  Seams (what the code must provide; nothing else is assumed):
 *  - the « + » button stays `button.fab` in `Fab.svelte` (as the C-HOST AT8 and
 *    C-MERGE tests already find it); a short tap on it asks for a new document
 *    when a lane exists, for a new lane when none does; a press held 500 ms
 *    opens its menu, whose items are `menuitem`s named « New lane », « New
 *    doc », « New message », « Capture », « Secret » (as today; matched
 *    without case, by those words);
 *  - the dialog is rendered by `Fab.svelte` or by a component it renders, with
 *    role `dialog` (or `alertdialog`), `aria-modal="true"`, named exactly
 *    « New document » or « New lane »; its field is a textbox named exactly
 *    « Title » or « Name »;
 *  - Enter in the field creates: either a keydown handler on the field, or a
 *    form the field belongs to (the test does the browser's implicit
 *    submission: a form's `requestSubmit()` when the keydown was not
 *    prevented);
 *  - the creation calls are `createDocument(title, threadId)` and
 *    `createThread(name, …)` of `$lib/api/commands` (mocked here);
 *  - Back is heard through `onBackButtonPress` of `@tauri-apps/api/app`
 *    (mocked here), registered while the dialog is open, as C-PAGE's question
 *    does;
 *  - the empty name's reason is text in the dialog, inside a live region
 *    (`role="alert"`, `role="status"` or `aria-live`) or referenced by the
 *    field's `aria-describedby` or `aria-errormessage`;
 *  - a notice is text in an element of role `status` or `alert` (or with
 *    `aria-live`), rendered by `Fab.svelte` itself or by the page's toast,
 *    `UndoToast.svelte` (mounted on the phone by the root layout); both are
 *    rendered here. If the code puts the notice in another component, say so,
 *    and the test author renders it.
 *  What TalkBack says of all this is « in the tree, not heard » until someone
 *  hears it on a build of v0.0.14. */
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, waitFor, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import type { ThreadDto } from '$lib/api/commands';

const h = vi.hoisted(() => ({
	docs: [] as Array<[string, string]>,
	lanes: [] as Array<[string, string]>,
	threads: [] as unknown[],
	failDocument: null as string | null,
	back: [] as Array<(payload: { canGoBack: boolean }) => void>
}));

vi.mock('$lib/api/commands', async (importOriginal) => {
	const actual = await importOriginal<typeof import('$lib/api/commands')>();
	return {
		...actual,
		createDocument: vi.fn(async (title: string, threadId: string) => {
			if (h.failDocument) throw new Error(h.failDocument);
			h.docs.push([title, threadId]);
			return 'document:new';
		}),
		createThread: vi.fn(async (name: string, description: string) => {
			h.lanes.push([name, description]);
			return 'thread:new';
		}),
		canvasLoad: vi.fn(async () => ({ documents: [], threads: h.threads, relationships: [], milestones: [] }))
	};
});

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

import Fab from './Fab.svelte';
import UndoToast from '../UndoToast.svelte';
import { canvas, mobileCanvas } from '$lib/stores/canvas.svelte';
import { undo } from '$lib/stores/deleteUndo.svelte';

const thread = (id: string, name: string): ThreadDto => ({ id, name, description: '', created_at: '2026-01-01T00:00:00Z' });
const GARDEN = thread('thread:g', 'Garden');
const KITCHEN = thread('thread:k', 'Kitchen');

let promptSpy: ReturnType<typeof vi.fn>;
let alertSpy: ReturnType<typeof vi.fn>;

beforeEach(() => {
	h.docs.length = 0;
	h.lanes.length = 0;
	h.back.length = 0;
	h.failDocument = null;
	canvas.threads = [GARDEN, KITCHEN];
	canvas.documents = [];
	h.threads = canvas.threads;
	mobileCanvas.currentLaneIndex = 1;
	mobileCanvas.currentLaneId = KITCHEN.id;
	undo.notice = null;
	undo.info = null;
	undo.error = null;
	// The system's prompt and alert are spies: they must never be called, and
	// they answer nothing, so a code that still asks through them shows no dialog.
	promptSpy = vi.fn(() => null);
	alertSpy = vi.fn();
	window.prompt = promptSpy as unknown as typeof window.prompt;
	window.alert = alertSpy as unknown as typeof window.alert;
});

/** The phone's « + » and the page's toast, as the root layout mounts them. */
function renderPhone() {
	const fab = render(Fab);
	render(UndoToast);
	const plus = () => {
		const b = fab.container.querySelector('button.fab') as HTMLButtonElement | null;
		expect(b, 'the « + » button').not.toBeNull();
		return b!;
	};
	return { ...fab, plus };
}

/** A tap on the « + »: the button takes the focus, as a tap or a key does. */
async function tapPlus(plus: HTMLButtonElement) {
	plus.focus();
	await fireEvent.click(plus);
	await tick();
}

/** A press held on the « + » until its menu opens. */
async function openMenu(plus: HTMLButtonElement) {
	await fireEvent.pointerDown(plus, { isPrimary: true, clientX: 10, clientY: 10, pointerId: 1 });
	await new Promise((r) => setTimeout(r, 600));
	await tick();
}

async function tapMenuItem(name: RegExp) {
	const item = document.body.querySelector('[role="menu"]')
		? within(document.body.querySelector('[role="menu"]') as HTMLElement).getByRole('menuitem', { name })
		: null;
	expect(item, `the menu's item ${name}`).not.toBeNull();
	item!.focus();
	await fireEvent.click(item!);
	await tick();
}

/** The dialog named `name`, role `dialog` or `alertdialog`. */
function dialogNamed(name: string): HTMLElement | null {
	const body = within(document.body);
	return body.queryByRole('dialog', { name }) ?? body.queryByRole('alertdialog', { name });
}

async function findDialog(name: string): Promise<HTMLElement> {
	await waitFor(() => expect(dialogNamed(name), `a dialog of the page named « ${name} »`).not.toBeNull());
	return dialogNamed(name)!;
}

async function type(field: HTMLInputElement, text: string) {
	field.value = text;
	await fireEvent.input(field, { target: { value: text } });
}

/** Enter in a field, as a browser does it: the keydown, then, if it was not
 *  prevented and the field belongs to a form, the form's implicit submission. */
async function pressEnter(field: HTMLInputElement) {
	const ev = new KeyboardEvent('keydown', { key: 'Enter', code: 'Enter', bubbles: true, cancelable: true });
	const notPrevented = field.dispatchEvent(ev);
	if (notPrevented && field.form) field.form.requestSubmit();
	await tick();
}

async function pressEscape(target: HTMLElement) {
	await fireEvent.keyDown(target, { key: 'Escape', code: 'Escape' });
	await tick();
}

/** The phone's Back, as the host hands it to the page. */
async function pressBack() {
	await waitFor(() => expect(h.back.length, 'a Back listener while the dialog is open').toBeGreaterThan(0));
	for (const handler of [...h.back]) handler({ canGoBack: false });
	await tick();
}

/** The texts of the page's notices: live regions in the whole page. */
function noticeTexts(): string[] {
	const els = Array.from(
		document.body.querySelectorAll<HTMLElement>(
			'[role="status"], [role="alert"], [aria-live="polite"], [aria-live="assertive"]'
		)
	);
	return els.map((e) => (e.textContent ?? '').replace(/\s+/g, ' ').trim()).filter((t) => t.length > 0);
}

const CASES = [
	{
		what: 'New document',
		title: 'New document',
		field: 'Title',
		open: async (plus: HTMLButtonElement) => tapPlus(plus),
		created: () => h.docs.map(([title]) => title)
	},
	{
		what: 'New lane',
		title: 'New lane',
		field: 'Name',
		open: async (plus: HTMLButtonElement) => {
			// With no lane, a tap on the « + » asks for a new lane.
			canvas.threads = [];
			h.threads = [];
			mobileCanvas.currentLaneIndex = 0;
			mobileCanvas.currentLaneId = null;
			await tick();
			await tapPlus(plus);
		},
		created: () => h.lanes.map(([name]) => name)
	}
] as const;

for (const c of CASES) {
	describe(`TK2: « ${c.what} » asks in the page's own dialog`, () => {
		it(`opens a modal dialog named « ${c.title} », never the system's prompt`, async () => {
			const p = renderPhone();
			await c.open(p.plus());
			const dialog = await findDialog(c.title);
			expect(dialog.getAttribute('aria-modal'), 'modal, as C-PAGE’s question').toBe('true');
			expect(promptSpy).not.toHaveBeenCalled();
		});

		it(`its field is named « ${c.field} » and has the focus when the dialog opens`, async () => {
			const p = renderPhone();
			await c.open(p.plus());
			const dialog = await findDialog(c.title);
			const field = within(dialog).getByRole('textbox', { name: c.field });
			await waitFor(() => expect(document.activeElement, 'the focus is in the field').toBe(field));
		});

		it('Enter creates with the typed text, closes the dialog, and the focus returns to the « + »', async () => {
			const p = renderPhone();
			await c.open(p.plus());
			const dialog = await findDialog(c.title);
			const field = within(dialog).getByRole('textbox', { name: c.field }) as HTMLInputElement;
			await type(field, 'Minutes');
			await pressEnter(field);
			await waitFor(() => expect(c.created()).toEqual(['Minutes']));
			await waitFor(() => expect(dialogNamed(c.title), 'the dialog is closed').toBeNull());
			await waitFor(() => expect(document.activeElement, 'the focus is on the « + »').toBe(p.plus()));
			expect(promptSpy).not.toHaveBeenCalled();
		});

		it('Escape cancels: nothing is created, and the focus returns to the « + »', async () => {
			const p = renderPhone();
			await c.open(p.plus());
			const dialog = await findDialog(c.title);
			const field = within(dialog).getByRole('textbox', { name: c.field }) as HTMLInputElement;
			await type(field, 'Minutes');
			await pressEscape(field);
			await waitFor(() => expect(dialogNamed(c.title), 'the dialog is closed').toBeNull());
			expect(h.docs).toEqual([]);
			expect(h.lanes).toEqual([]);
			await waitFor(() => expect(document.activeElement, 'the focus is on the « + »').toBe(p.plus()));
		});

		it("the phone's Back cancels: nothing is created, and the focus returns to the « + »", async () => {
			const p = renderPhone();
			await c.open(p.plus());
			const dialog = await findDialog(c.title);
			const field = within(dialog).getByRole('textbox', { name: c.field }) as HTMLInputElement;
			await type(field, 'Minutes');
			await pressBack();
			await waitFor(() => expect(dialogNamed(c.title), 'the dialog is closed').toBeNull());
			expect(h.docs).toEqual([]);
			expect(h.lanes).toEqual([]);
			await waitFor(() => expect(document.activeElement, 'the focus is on the « + »').toBe(p.plus()));
		});

		it('an empty name creates nothing, and the dialog says why, as text a screen reader reads', async () => {
			const p = renderPhone();
			await c.open(p.plus());
			const dialog = await findDialog(c.title);
			const field = within(dialog).getByRole('textbox', { name: c.field }) as HTMLInputElement;
			await type(field, '');
			await pressEnter(field);
			await new Promise((r) => setTimeout(r, 50));
			await tick();
			expect(h.docs).toEqual([]);
			expect(h.lanes).toEqual([]);
			const still = dialogNamed(c.title);
			expect(still, 'the dialog stays open to say why').not.toBeNull();

			// The reason: text in the dialog that a screen reader is given, in a
			// live region of the dialog or as the field's description or error.
			const live = Array.from(
				still!.querySelectorAll<HTMLElement>(
					'[role="alert"], [role="status"], [aria-live="polite"], [aria-live="assertive"]'
				)
			);
			const ids = [field.getAttribute('aria-describedby'), field.getAttribute('aria-errormessage')]
				.filter((v): v is string => !!v)
				.flatMap((v) => v.split(/\s+/));
			const described = ids
				.map((id) => document.getElementById(id))
				.filter((e): e is HTMLElement => !!e && still!.contains(e));
			const said = [...live, ...described]
				.filter((e) => !e.closest('[aria-hidden="true"]'))
				.map((e) => (e.textContent ?? '').trim())
				.filter((t) => t.length > 0);
			expect(said, 'a reason, as text in the dialog that a screen reader reads').not.toEqual([]);
		});
	});
}

describe('TK2: the dialogs asked from the « + » menu', () => {
	it('« New lane » from the menu: Enter creates, and the focus returns to the « + »', async () => {
		const p = renderPhone();
		await openMenu(p.plus());
		await tapMenuItem(/new lane/i);
		const dialog = await findDialog('New lane');
		const field = within(dialog).getByRole('textbox', { name: 'Name' }) as HTMLInputElement;
		await waitFor(() => expect(document.activeElement).toBe(field));
		await type(field, 'Garden shed');
		await pressEnter(field);
		await waitFor(() => expect(h.lanes.map(([n]) => n)).toEqual(['Garden shed']));
		await waitFor(() => expect(document.activeElement, 'the focus is on the « + »').toBe(p.plus()));
	});

	it('« New doc » from the menu: Escape cancels, and the focus returns to the « + »', async () => {
		const p = renderPhone();
		await openMenu(p.plus());
		await tapMenuItem(/new doc/i);
		const dialog = await findDialog('New document');
		const field = within(dialog).getByRole('textbox', { name: 'Title' }) as HTMLInputElement;
		await pressEscape(field);
		await waitFor(() => expect(dialogNamed('New document')).toBeNull());
		expect(h.docs).toEqual([]);
		await waitFor(() => expect(document.activeElement, 'the focus is on the « + »').toBe(p.plus()));
	});
});

describe("TK2: the « + » menu's other messages are the page's own notices", () => {
	it("« Couldn't create … » is a notice of the page, never the system's alert", async () => {
		h.failDocument = 'the disk is full';
		const p = renderPhone();
		await tapPlus(p.plus());
		const dialog = await findDialog('New document');
		const field = within(dialog).getByRole('textbox', { name: 'Title' }) as HTMLInputElement;
		await type(field, 'Minutes');
		await pressEnter(field);
		await waitFor(() =>
			expect(noticeTexts().some((t) => t.includes("Couldn't create")), "a notice « Couldn't create … »").toBe(true)
		);
		expect(alertSpy).not.toHaveBeenCalled();
	});

	for (const [item, what] of [
		[/new message/i, 'Message'],
		[/capture/i, 'Capture'],
		[/secret/i, 'Secret']
	] as const) {
		it(`${what}'s « arrives later » line is a notice of the page, never the system's alert`, async () => {
			const p = renderPhone();
			await openMenu(p.plus());
			await tapMenuItem(item);
			await waitFor(() =>
				expect(noticeTexts().some((t) => /arriv/i.test(t)), `a notice that ${what} arrives later`).toBe(true)
			);
			expect(alertSpy).not.toHaveBeenCalled();
		});
	}

	it('« New doc » with no lane yet says so by a notice of the page, never the system’s alert', async () => {
		canvas.threads = [];
		h.threads = [];
		mobileCanvas.currentLaneIndex = 0;
		mobileCanvas.currentLaneId = null;
		const p = renderPhone();
		await openMenu(p.plus());
		await tapMenuItem(/new doc/i);
		await new Promise((r) => setTimeout(r, 50));
		await tick();
		expect(alertSpy).not.toHaveBeenCalled();
		expect(promptSpy).not.toHaveBeenCalled();
		expect(h.docs).toEqual([]);
		expect(noticeTexts(), 'a notice of the page says why').not.toEqual([]);
	});
});
