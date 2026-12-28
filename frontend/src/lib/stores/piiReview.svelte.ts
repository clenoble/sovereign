/** C-SWEEP on the phone (spec ch. 09, lot LS(a)): the review window grouped
 *  by type (SW5), the queue's signal and the notice at login (SW6).
 *
 *  - The window groups every record by type; each row says its state in
 *    words (`PII suspected - TBC`, `PII confirmed`, `PII dismissed`; Céline,
 *    2026-11-17). Checkboxes select one record or several; the gestures act on
 *    the selection, never on a whole type (Céline, 2026-11-17).
 *  - The status: `{n} personal data to review` while suspected values wait.
 *  - The notice at login, in the words decided by Claude Fable 5.2 (role `status` on the
 *    phone), shown only when no other notice is due: it yields to the setup
 *    notice, the migration notice and the sync-stopped notice.
 *
 *  Signatures by the test author of lot LS(a); the bodies are the
 *  implementer's. */

import {
	getPiiSignal,
	listPiiReviewGroups,
	reviewPiiRecords,
	takePiiLoginNotice,
	type ReviewGesture,
	type ReviewGroupDto
} from '$lib/api/commands';
import { setupNotice } from './setupNotice.svelte';
import { migrationNotice } from './migrationNotice.svelte';
import { syncStopped } from './syncStopped.svelte';

export const piiReview = $state({
	groups: [] as ReviewGroupDto[],
	/** The record ids selected by their checkboxes. */
	selected: [] as string[],
	loaded: false,
	/** SW10 (v0.0.14): what the last gesture left, naming the button pressed
	 *  (« {n} documents could not be changed. Press « {button} » again to try
	 *  them again. »), shown as an alert; null when it left nothing. Field by
	 *  the test author of lot F; setting it is the implementer's. */
	leftWords: null as string | null
});

export const piiSignal = $state({
	/** Suspected values waiting. */
	waiting: 0
});

export const piiLoginNotice = $state({
	title: null as string | null,
	body: null as string | null
});

/** Loads the review window (`pii_review_groups`). */
export async function loadReviewGroups(): Promise<void> {
	piiReview.groups = await listPiiReviewGroups();
	// A selection names only records still in the window.
	const shown = new Set(piiReview.groups.flatMap((g) => g.rows.map((r) => r.record_id)));
	piiReview.selected = piiReview.selected.filter((id) => shown.has(id));
	piiReview.loaded = true;
}

/** Selects or unselects one record. */
export function toggleSelected(recordId: string): void {
	if (piiReview.selected.includes(recordId)) {
		piiReview.selected = piiReview.selected.filter((id) => id !== recordId);
	} else {
		piiReview.selected = [...piiReview.selected, recordId];
	}
}

/** SW10: the sentence for what a gesture left, naming the button pressed; null
 *  when it left nothing. The same words as the shell's
 *  (`sovereign_ai::pii::review::left_words`). */
export function leftWordsOf(left: number, button: string): string | null {
	if (left <= 0) return null;
	return left === 1
		? `1 document could not be changed. Press « ${button} » again to try it again.`
		: `${left} documents could not be changed. Press « ${button} » again to try them again.`;
}

/** One gesture on the selection, in the order the rows were selected; then
 *  the window and the signal are read again. Nothing is sent when nothing is
 *  selected.
 *
 *  SW10: the documents the gesture left are said, naming `button`, and the rows
 *  found in them stay selected, so that pressing the same button again is the
 *  whole gesture; the other rows are unselected. A gesture that left nothing
 *  empties the selection and clears what the previous one said. */
async function onSelected(gesture: ReviewGesture, button: string): Promise<void> {
	const ids = [...piiReview.selected];
	if (ids.length === 0) return;
	const outcome = await reviewPiiRecords(gesture, ids);
	const left = new Set(outcome?.left ?? []);
	const documentsOf = new Map(
		piiReview.groups.flatMap((g) => g.rows.map((r) => [r.record_id, r.documents] as const))
	);
	piiReview.selected = ids.filter((id) => (documentsOf.get(id) ?? []).some((d) => left.has(d)));
	piiReview.leftWords = leftWordsOf(left.size, button);
	await Promise.all([loadReviewGroups(), loadPiiSignal()]);
}

/** Confirms the records selected (`pii_review`, "confirm"), and reloads the
 *  window and the signal. */
export async function confirmSelected(): Promise<void> {
	await onSelected('confirm', 'Confirm selected');
}

/** Dismisses the records selected (`pii_review`, "dismiss"), as above. */
export async function dismissSelected(): Promise<void> {
	await onSelected('dismiss', 'Dismiss selected');
}

/** Takes back the dismissal of the records selected. */
export async function takeBackDismissalSelected(): Promise<void> {
	await onSelected('take_back_dismissal', 'Take back dismissal');
}

/** Takes back the confirmation of the records selected. */
export async function takeBackConfirmationSelected(): Promise<void> {
	await onSelected('take_back_confirmation', 'Take back confirmation');
}

/** Loads the queue's signal (`pii_signal`). */
export async function loadPiiSignal(): Promise<void> {
	const signal = await getPiiSignal();
	piiSignal.waiting = signal.waiting;
}

/** The status words for `piiSignal.waiting`: `{n} personal data to review`,
 *  or null when none waits. */
export function piiStatusWords(): string | null {
	return piiSignal.waiting > 0 ? `${piiSignal.waiting} personal data to review` : null;
}

/** Whether another notice is due at this login: the setup notice, the
 *  migration notice or the sync-stopped notice. */
function anotherNoticeIsDue(): boolean {
	return setupNotice.visible || migrationNotice.text !== null || syncStopped.noticeShown;
}

/** After a login: asks the backend once (`pii_login_notice`) and shows its
 *  notice only if no other notice is due. The backend renews the count seen
 *  at the last login either way. */
export async function offerPiiLoginNotice(): Promise<void> {
	const notice = await takePiiLoginNotice();
	if (!notice || anotherNoticeIsDue()) return;
	piiLoginNotice.title = notice.title;
	piiLoginNotice.body = notice.body;
}

/** The person closed the notice. */
export function dismissPiiLoginNotice(): void {
	piiLoginNotice.title = null;
	piiLoginNotice.body = null;
}
