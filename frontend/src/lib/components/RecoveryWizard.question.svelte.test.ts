/** C-TALK TK5 (spec ch. 12): « The system's yes-or-no questions become the page's own dialog », the recovery's
 *  « Abandon this recovery? » among them, « a dialog of the page, named by its question », its focus starting on
 *  « Cancel ». A dialog of the page asks only if it is seen where it is asked: drawn above the recovery's card that
 *  asked it, so that the pointer and the eye reach it.
 *
 *  Written for v0.0.15's audit (2026-12-18): the question was mounted beside the wizard's full-page layer, at a
 *  lower stacking order, so it was painted under it: answerable by the keyboard only, unseen.
 *
 *  **Readings of this file's, not the contract's words** (the implementer may report one as wrong, not edit it):
 *  - « Drawn above the card » is read without a layout (the test's document draws nothing): either the question is
 *    inside the wizard's own layer, so it is stacked with it and after its content, or the question's outermost
 *    layer declares a stacking order (`z-index`) higher than the wizard's. The stacking order is read from the
 *    computed style when the test's document has the components' styles, else from the rule that the element's own
 *    class names in the components' sources.
 *  - The steps that offer « Abandon » are read as the contract's recovery: « failed » (« Discard and start over »),
 *    « resume » and « awaiting » (« Abandon »).
 *
 *  Written before the code, by another author than its implementer: whoever mends it makes these pass without
 *  editing this file; a test that looks wrong is reported, not worked around. */
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import { tick } from 'svelte';
import { readFileSync, readdirSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { mockTauriCommand } from '$lib/test/tauri';
import type { AccessRecoveryStatusDto } from '$lib/api/commands';
import RecoveryWizard from './RecoveryWizard.svelte';
import { recovery, closeRecovery } from '$lib/stores/recovery.svelte';

const COMPONENTS = resolve(process.cwd(), 'src', 'lib', 'components');

function status(phase: AccessRecoveryStatusDto['phase'], shares = 0): AccessRecoveryStatusDto {
	return {
		recovery_id: 'acc-1',
		phase,
		shares_collected: shares,
		threshold: 3,
		guardians: [{ guardian_id: 'g1', released: shares > 0 }],
		error: null
	};
}

beforeEach(() => {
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
	mockTauriCommand('validate_password_policy', () => ({ valid: true, errors: [] }));
	mockTauriCommand('access_recovery_status', () => recovery.status);
	mockTauriCommand('cancel_access_recovery', () => null);
});

afterEach(() => closeRecovery());

/** Every `.svelte` file under the components, by text. */
function componentSources(): string[] {
	const out: string[] = [];
	const walk = (dir: string) => {
		for (const e of readdirSync(dir, { withFileTypes: true })) {
			const p = join(dir, e.name);
			if (e.isDirectory()) walk(p);
			else if (e.name.endsWith('.svelte')) out.push(readFileSync(p, 'utf8'));
		}
	};
	walk(COMPONENTS);
	return out;
}

/** The stacking order an element declares: its computed `z-index` when the document has the styles, else the
 *  highest `z-index` of a rule naming one of its own classes in the components' sources. */
function stackingOrder(el: Element, sources: string[]): number | null {
	const computed = Number.parseInt(getComputedStyle(el).zIndex, 10);
	if (Number.isFinite(computed)) return computed;
	let best: number | null = null;
	for (const cls of Array.from(el.classList)) {
		if (cls.startsWith('svelte-')) continue;
		const rule = new RegExp(`\\.${cls.replace(/[-]/g, '\\-')}\\b[^{]*\\{([^}]*)\\}`, 'g');
		for (const src of sources) {
			for (const m of src.matchAll(rule)) {
				const z = /z-index\s*:\s*(-?\d+)/.exec(m[1]);
				if (z) best = Math.max(best ?? -Infinity, Number(z[1]));
			}
		}
	}
	return best;
}

/** The element under `root`'s container that holds `el`: its outermost layer below the container. */
function outermostUnder(container: Element, el: Element): Element {
	let at: Element = el;
	while (at.parentElement && at.parentElement !== container) at = at.parentElement;
	return at;
}

async function asked(step: 'failed' | 'resume' | 'awaiting', button: string) {
	if (step === 'failed') recovery.status = status('failed', 1);
	if (step === 'resume') recovery.status = status('awaiting_shares', 1);
	if (step === 'awaiting') {
		recovery.status = status('awaiting_shares', 1);
		recovery.sessionOpen = true;
	}
	const r = render(RecoveryWizard);
	await tick();
	const wizardDialog = r.getAllByRole('dialog')[0];
	const wizardLayer = outermostUnder(r.container, wizardDialog);
	await fireEvent.click(r.getByRole('button', { name: button }));
	await tick();
	const question = r.getByRole('alertdialog');
	return { r, wizardLayer, question };
}

describe('TK5: the recovery\'s question is drawn above the card that asks it', () => {
	for (const [step, button] of [
		['failed', 'Discard and start over'],
		['resume', 'Abandon'],
		['awaiting', 'Abandon']
	] as const) {
		it(`on the « ${step} » step, « ${button} » opens a question above the wizard`, async () => {
			const { r, wizardLayer, question } = await asked(step, button);
			expect(question.textContent).toContain('Abandon this recovery?');
			if (wizardLayer.contains(question)) return;
			const sources = componentSources();
			const questionLayer = outermostUnder(r.container, question);
			const wizardZ = stackingOrder(wizardLayer, sources);
			const questionZ = stackingOrder(questionLayer, sources);
			expect(
				wizardZ === null || (questionZ !== null && questionZ > wizardZ),
				`TK5: the question is mounted beside the wizard's layer, so it must stack above it; ` +
					`the wizard's layer declares z-index ${wizardZ}, the question's ${questionZ}`
			).toBe(true);
		});
	}
});
