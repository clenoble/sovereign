/** SW10 on the phone (spec ch. 09, v2.0.161; its sentence: Decision made by
 *  Claude Fable 5.2 (2026-11-24), based on principles set by the project owner
 *  (2026-11-14)): a review gesture that left
 *  documents says so, naming the button pressed, « {n} documents could not be
 *  changed. Press « {button} » again to try them again. » (one: « 1 document
 *  could not be changed. Press « {button} » again to try it again. »), and a
 *  screen reader gets it as a failure is announced, an alert (`role="alert"`).
 *  The rows whose documents were left stay selected, so that one press is the
 *  whole gesture; a gesture that left nothing empties the selection, as today,
 *  and clears what the previous one said. The button is there to press on a row
 *  already in the state the gesture reached.
 *
 *  Written before the code by the test author of lot F; the implementer does
 *  not edit this file. */
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render } from '@testing-library/svelte';
import { tick } from 'svelte';
import type { ReviewGroupDto, ReviewOutcomeDto } from '$lib/api/commands';

const words = (n: number, button: string) =>
	n === 1
		? `1 document could not be changed. Press « ${button} » again to try it again.`
		: `${n} documents could not be changed. Press « ${button} » again to try them again.`;

const GROUPS: ReviewGroupDto[] = [
	{
		kind: 'iban',
		label: 'IBAN',
		rows: [
			{ record_id: 'pii_record:1', state: 'confirmed', state_words: 'PII confirmed', documents: ['document:a'] },
			{ record_id: 'pii_record:2', state: 'dismissed', state_words: 'PII dismissed', documents: ['document:b'] },
			{ record_id: 'pii_record:3', state: 'dismissed', state_words: 'PII dismissed', documents: ['document:c', 'document:d'] }
		]
	}
];

const h = vi.hoisted(() => ({
	reviewed: [] as Array<[string, string[]]>,
	outcome: { rewritten: [] } as ReviewOutcomeDto,
	groups: [] as unknown[]
}));

vi.mock('$lib/api/commands', async (importOriginal) => {
	const actual = await importOriginal<typeof import('$lib/api/commands')>();
	return {
		...actual,
		listPiiReviewGroups: vi.fn(async () => h.groups),
		reviewPiiRecords: vi.fn(async (gesture: string, ids: string[]) => {
			h.reviewed.push([gesture, ids]);
			return h.outcome;
		}),
		getPiiSignal: vi.fn(async () => ({ waiting: 0, status: null }))
	};
});

import { dismissSelected, piiReview } from '$lib/stores/piiReview.svelte';
import PiiReviewGroups from './PiiReviewGroups.svelte';

async function select(ids: string[]) {
	piiReview.selected = [...ids];
	await tick();
}

async function press(getByRole: (role: string, options: { name: RegExp }) => HTMLElement, name: RegExp) {
	await fireEvent.click(getByRole('button', { name }));
	// The gesture, then the window and the signal read again.
	for (let i = 0; i < 5; i++) await tick();
}

beforeEach(() => {
	h.reviewed = [];
	h.outcome = { rewritten: [] };
	h.groups = GROUPS;
	piiReview.groups = GROUPS;
	piiReview.selected = [];
	piiReview.loaded = true;
	piiReview.leftWords = null;
});

describe('SW10: what a review gesture left', () => {
	it('« Dismiss selected » left two documents: the sentence names it, as an alert', async () => {
		h.outcome = { rewritten: ['document:a'], left: ['document:c', 'document:d'] };
		const { getByRole, findByRole } = render(PiiReviewGroups);
		await select(['pii_record:1', 'pii_record:3']);
		await press(getByRole, /dismiss selected/i);
		const alert = await findByRole('alert');
		expect(alert.textContent?.trim()).toBe(words(2, 'Dismiss selected'));
		expect(piiReview.leftWords).toBe(words(2, 'Dismiss selected'));
	});

	it('the rows whose documents were left stay selected; the others are not', async () => {
		h.outcome = { rewritten: ['document:a'], left: ['document:c'] };
		const { getByRole } = render(PiiReviewGroups);
		await select(['pii_record:1', 'pii_record:3']);
		await press(getByRole, /dismiss selected/i);
		expect(piiReview.selected).toEqual(['pii_record:3']);
	});

	it('one press of the same button is the whole gesture again', async () => {
		h.outcome = { rewritten: [], left: ['document:b'] };
		const { getByRole } = render(PiiReviewGroups);
		await select(['pii_record:2']);
		await press(getByRole, /dismiss selected/i);
		expect(piiReview.leftWords).toBe(words(1, 'Dismiss selected'));
		h.outcome = { rewritten: ['document:b'], left: [] };
		await press(getByRole, /dismiss selected/i);
		expect(h.reviewed).toEqual([
			['dismiss', ['pii_record:2']],
			['dismiss', ['pii_record:2']]
		]);
		expect(piiReview.leftWords).toBeNull();
		expect(piiReview.selected).toEqual([]);
	});

	it('« Take back dismissal »: the sentence names it', async () => {
		h.outcome = { rewritten: [], left: ['document:b'] };
		const { getByRole, findByRole } = render(PiiReviewGroups);
		await select(['pii_record:2']);
		await press(getByRole, /take back dismissal/i);
		expect(h.reviewed).toEqual([['take_back_dismissal', ['pii_record:2']]]);
		const alert = await findByRole('alert');
		expect(alert.textContent?.trim()).toBe(words(1, 'Take back dismissal'));
	});

	it('« Confirm selected » that took a dismissal back: the sentence names it', async () => {
		h.outcome = { rewritten: [], left: ['document:b'] };
		const { getByRole, findByRole } = render(PiiReviewGroups);
		await select(['pii_record:2']);
		await press(getByRole, /confirm selected/i);
		const alert = await findByRole('alert');
		expect(alert.textContent?.trim()).toBe(words(1, 'Confirm selected'));
	});

	it('nothing left: no alert, no document named, and the selection emptied as today', async () => {
		h.outcome = { rewritten: ['document:a'], left: [] };
		const { getByRole, queryByRole, container } = render(PiiReviewGroups);
		await select(['pii_record:1']);
		await press(getByRole, /dismiss selected/i);
		expect(queryByRole('alert')).toBeNull();
		expect(container.textContent ?? '').not.toContain('document:');
		expect(piiReview.selected).toEqual([]);
	});

	it('a gesture that left nothing clears what the previous one said', async () => {
		h.outcome = { rewritten: [], left: ['document:b'] };
		await select(['pii_record:2']);
		await dismissSelected();
		expect(piiReview.leftWords).toBe(words(1, 'Dismiss selected'));
		h.outcome = { rewritten: ['document:b'], left: [] };
		await dismissSelected();
		expect(piiReview.leftWords).toBeNull();
	});

	it('the alert names no document', async () => {
		h.outcome = { rewritten: ['document:a'], left: ['document:c', 'document:d'] };
		const { getByRole, findByRole } = render(PiiReviewGroups);
		await select(['pii_record:3']);
		await press(getByRole, /dismiss selected/i);
		const alert = await findByRole('alert');
		for (const id of ['document:a', 'document:c', 'document:d']) {
			expect(alert.textContent ?? '').not.toContain(id);
		}
	});

	it('the button is there to press on a row already in the state the gesture reached', async () => {
		const { getByRole } = render(PiiReviewGroups);
		await select(['pii_record:2']); // dismissed
		expect((getByRole('button', { name: /dismiss selected/i }) as HTMLButtonElement).disabled).toBe(false);
		expect((getByRole('button', { name: /take back dismissal/i }) as HTMLButtonElement).disabled).toBe(false);
		await select(['pii_record:1']); // confirmed
		expect((getByRole('button', { name: /confirm selected/i }) as HTMLButtonElement).disabled).toBe(false);
	});
});
