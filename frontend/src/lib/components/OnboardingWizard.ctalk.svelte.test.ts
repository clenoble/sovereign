/** C-TALK TK3 and TK4 (spec ch. 12, *The phone, for TalkBack — contract
 *  (C-TALK)*, v2.0.173), held « as far as the page's tree reaches »:
 *  - TK3: « when a step appears, the page says « Step N of 8 » and the step's
 *    title through a live region, and the page's title changes with it. […] A
 *    focus moved onto a heading is not followed and says nothing, so it does
 *    not meet this guarantee. » Its tests: « when the step changes, the live
 *    region holds « Step N of 8 » and the step's title, and the page's title
 *    changes ».
 *  - TK4: « when the last step appears, the page moves the focus onto « Get
 *    Started » ». Its tests: « when the last step appears, the focus is on
 *    « Get Started ». A focus set on a heading does not count ».
 *  The cause was heard on an emulator with TalkBack (2026-11-26): the page's
 *  title stayed « Sovereign GE », no focus moved and no live region spoke; on
 *  the last step, the button that said « Next » changed its words under
 *  TalkBack's focus, and TalkBack does not say a focused node's new words.
 *
 *  The phone's setup as the phone mounts it: `OnboardingWizard.svelte` with
 *  `device.isMobile` true and encryption on, the first-device flow, eight
 *  steps (the bubble step skipped). Every forward and back move the test can
 *  drive is held: Welcome → … → Keystroke enrollment, then Back down to
 *  Welcome. The page's title starts as `src/app.html` sets it, a `<title>`
 *  « Sovereign GE » already in the head, so a title the wizard adds after it
 *  would not be the page's title.
 *
 *  Written before the code, by another author than its implementer: whoever
 *  implements C-TALK makes these pass without editing this file; a test that
 *  looks wrong is reported, not worked around. Whoever codes it also hears
 *  TK3 and TK4 on the emulator before it is called done (the contract).
 *
 *  Seams (nothing else is assumed):
 *  - a live region is an element with `aria-live` (not `off`) or a role
 *    `status`, `log` or `alert` (`$lib/test/announced`), anywhere in the page;
 *    one region holds both « Step N of 8 » and the step's title, as the steps'
 *    headings read today (below);
 *  - the page's title is `document.title`; it must differ from the title before
 *    the move;
 *  - the steps' buttons keep their names: « First device », « Next », « Back »,
 *    « Get Started »; the fields « Password » and « Confirm password ».
 *  What TalkBack says is « in the tree, not heard » until someone hears it on
 *  a build of v0.0.14. */
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { fireEvent, render, waitFor } from '@testing-library/svelte';
import { tick } from 'svelte';
import { mockTauriCommand } from '$lib/test/tauri';
import { announcers, settle as settleTimers } from '$lib/test/announced';
import { device } from '$lib/stores/device.svelte';
import { app } from '$lib/stores/app.svelte';
import OnboardingWizard from './OnboardingWizard.svelte';

/** The phone's eight steps, as their headings read today. */
const STEPS = [
	'Welcome to Sovereign GE',
	'Name your AI',
	'Choose your theme',
	'Sample data',
	'Set your password',
	'Duress password',
	'Canary phrase',
	'Keystroke enrollment'
] as const;

const PASSWORD = 'Correct!Horse9Battery';

type Screen = ReturnType<typeof render<typeof OnboardingWizard>>;

beforeEach(() => {
	device.isMobile = true;
	app.authState = 'onboarding';
	mockTauriCommand('check_auth_state', () => ({ needs_onboarding: true, needs_login: false, crypto_enabled: true }));
	mockTauriCommand('onboarding_designation', () => 'Ikshal-TEST-Ω');
	mockTauriCommand('validate_password_policy', () => ({ valid: true, errors: [] }));
	mockTauriCommand('toggle_theme', () => 'dark');
	mockTauriCommand('complete_onboarding', () => new Promise(() => {}));
	// The page's title as `src/app.html` sets it: one <title> in the head.
	for (const t of Array.from(document.head.querySelectorAll('title'))) t.remove();
	const title = document.createElement('title');
	title.textContent = 'Sovereign GE';
	document.head.appendChild(title);
});

afterEach(() => {
	device.isMobile = false;
	app.authState = 'checking';
});

async function settle() {
	for (let i = 0; i < 5; i++) {
		await tick();
		await Promise.resolve();
	}
	await settleTimers();
}

function button(s: Screen, name: string | RegExp): HTMLButtonElement {
	return s.getByRole('button', { name }) as HTMLButtonElement;
}

async function type(el: HTMLElement, value: string) {
	await fireEvent.input(el, { target: { value } });
	await settle();
}

/** The live regions in the whole page that hold both words. */
function regionsSaying(n: number, title: string): HTMLElement[] {
	return announcers(document.body).filter((r) => {
		const t = (r.textContent ?? '').replace(/\s+/g, ' ');
		return t.includes(`Step ${n} of 8`) && t.includes(title);
	});
}

type Seen = { title: string; regions: HTMLElement[] };
const before = (): Seen => ({ title: document.title, regions: announcers(document.body) });

/** After a move to step `n` (1-based): a live region holds « Step n of 8 » and
 *  the step's title, and the page's title is not the one before the move. */
async function expectSaid(n: number, was: Seen) {
	const title = STEPS[n - 1];
	await waitFor(() =>
		expect(regionsSaying(n, title).length, `a live region holds « Step ${n} of 8 » and « ${title} »`).toBeGreaterThan(0)
	);
	expect(document.title, `the page's title changes on moving to step ${n}`).not.toBe(was.title);
}

/** The heading of the step shown, to know where the walk is. */
async function onStep(s: Screen, n: number) {
	await waitFor(() => expect(s.queryByRole('heading', { name: STEPS[n - 1] }), `on step ${n}`).not.toBeNull());
}

async function start(): Promise<Screen> {
	const s = render(OnboardingWizard);
	await settle();
	await onStep(s, 1);
	return s;
}

/** One move forward from step `n - 1` to step `n`. */
async function forward(s: Screen, n: number) {
	if (n === 2) {
		await fireEvent.click(s.getByText('First device'));
	} else {
		if (n === 6) {
			await type(s.getByLabelText('Password'), PASSWORD);
			await type(s.getByLabelText('Confirm password'), PASSWORD);
		}
		await waitFor(() => expect(button(s, 'Next')).toBeEnabled());
		await fireEvent.click(button(s, 'Next'));
	}
	await settle();
	await onStep(s, n);
}

async function back(s: Screen, n: number) {
	await fireEvent.click(button(s, 'Back'));
	await settle();
	await onStep(s, n);
}

describe('TK3: the setup’s steps say their title', () => {
	it('each move forward, Welcome to Keystroke enrollment: a live region holds « Step N of 8 » and the title, and the page’s title changes', async () => {
		const s = await start();
		for (let n = 2; n <= 8; n++) {
			const was = before();
			await forward(s, n);
			await expectSaid(n, was);
		}
	});

	it('each move back, Keystroke enrollment to Welcome: the same', async () => {
		const s = await start();
		for (let n = 2; n <= 8; n++) await forward(s, n);
		for (let n = 7; n >= 1; n--) {
			const was = before();
			await back(s, n);
			await expectSaid(n, was);
		}
	});

	it('[reading] the region that says the new step was already in the page before the move (a region inserted with its text is not reliably read)', async () => {
		const s = await start();
		for (let n = 2; n <= 3; n++) {
			const was = before();
			await forward(s, n);
			await expectSaid(n, was);
			const saying = regionsSaying(n, STEPS[n - 1]);
			expect(
				saying.some((r) => was.regions.includes(r)),
				`the region saying step ${n} was in the page before the move`
			).toBe(true);
		}
		const was = before();
		await back(s, 2);
		await expectSaid(2, was);
		expect(regionsSaying(2, STEPS[1]).some((r) => was.regions.includes(r))).toBe(true);
	});
});

describe('TK4: when the last step appears, the focus is on « Get Started »', () => {
	async function toCanary(): Promise<Screen> {
		const s = await start();
		for (let n = 2; n <= 7; n++) await forward(s, n);
		return s;
	}

	it('the focus is on « Get Started » (not on a heading)', async () => {
		const s = await toCanary();
		(document.activeElement as HTMLElement | null)?.blur?.();
		await fireEvent.click(button(s, 'Next'));
		await settle();
		await onStep(s, 8);
		await waitFor(() => expect(document.activeElement, 'the focus is on « Get Started »').toBe(button(s, 'Get Started')));
	});

	it('the page moves the focus onto « Get Started », even when « Next » had it (a focus that stays on the button whose words change is not said)', async () => {
		const s = await toCanary();
		const nextButton = button(s, 'Next');
		nextButton.focus(); // a tap or a key gives the button the focus
		expect(document.activeElement).toBe(nextButton);
		const moved: EventTarget[] = [];
		const onFocusIn = (e: Event) => moved.push(e.target as EventTarget);
		document.addEventListener('focusin', onFocusIn);
		try {
			await fireEvent.click(nextButton);
			await settle();
			await onStep(s, 8);
			const getStarted = button(s, 'Get Started');
			await waitFor(() => expect(moved, 'a focus moved onto « Get Started » after the last step appeared').toContain(getStarted));
			expect(document.activeElement).toBe(getStarted);
		} finally {
			document.removeEventListener('focusin', onFocusIn);
		}
	});
});
