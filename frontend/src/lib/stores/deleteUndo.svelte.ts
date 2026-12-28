/** The one-click delete and its Undo notice on the phone (C-DOC adoption
 *  step 5, S5-8 and S5-11).
 *
 *  Spec ch. 03, *Soft delete and 30-day purge*, decided 2026-10-17 (Céline):
 *  "Deleting a document is one click; the notice says it is in the trash and
 *  can be restored for 30 days, and offers Undo." Plan: the notice reads
 *  "Moved to the trash — it can be restored for 30 days"; Undo restores it
 *  (`restore_from_trash`) while the notice is shown (**[choice]** 10 s).
 *  Times are passed in (milliseconds), so the window is testable.
 */

import { deleteDocument, restoreFromTrash } from '$lib/api/commands';

/** How long the notice and its Undo stay shown. **[choice]** */
export const UNDO_WINDOW_MS = 10_000;

export const NOTICE_TEXT = 'Moved to the trash — it can be restored for 30 days';

/** What a Delete says when the document was in the trash already (a deletion
 *  made elsewhere, or earlier): no Undo, since that deletion is not this
 *  Delete's (v0.0.12 item 9, T3). */
export const ALREADY_TEXT = 'Already in the trash — nothing was changed';

/** A notice with no Undo. */
export interface InfoNotice {
	text: string;
	shownAt: number;
}

export interface UndoNotice {
	docId: string;
	text: string;
	shownAt: number;
}

export const undo = $state({
	notice: null as UndoNotice | null,
	/** The last refusal or failure, for the user. */
	error: null as string | null,
	/** A notice that offers nothing to undo ("Already in the trash"). */
	info: null as InfoNotice | null
});


/** One click on Delete: moves `docId` to the trash and shows the notice
 *  with Undo. When the host answers that it was in the trash already, the
 *  notice says so and offers no Undo (T3); a missing answer (an older host)
 *  counts as moved. */
export async function deleteWithUndo(docId: string, now: number = Date.now()): Promise<void> {
	try {
		const outcome = await deleteDocument(docId);
		undo.error = null;
		if (outcome === 'already_in_trash') {
			// An Undo restores only a deletion this Delete made.
			undo.notice = null;
			undo.info = { text: ALREADY_TEXT, shownAt: now };
			return;
		}
		undo.info = null;
		undo.notice = { docId, text: NOTICE_TEXT, shownAt: now };
	} catch (e) {
		// C-TALK TK6: the error's own text to the log, a sentence to the screen.
		console.error('trash_document failed:', e);
		undo.error = "The document couldn't be moved to the trash. Nothing was changed.";
	}
}

/** Whether the notice (and its Undo) is still shown at `now`. */
export function undoAvailable(now: number = Date.now()): boolean {
	return undo.notice !== null && now - undo.notice.shownAt < UNDO_WINDOW_MS;
}

/** Undo, clicked at `now`: restores the document while the notice is shown.
 *  `false` (nothing done, `undo.error` says why) once it is gone or when the
 *  document has left the trash. */
export async function undoDelete(now: number = Date.now()): Promise<boolean> {
	const notice = undo.notice;
	if (!notice || !undoAvailable(now)) {
		undo.notice = null;
		undo.error = 'Too late to undo here: the document is in Settings → Trash.';
		return false;
	}
	try {
		await restoreFromTrash(notice.docId, null);
		undo.notice = null;
		undo.error = null;
		return true;
	} catch (e) {
		undo.notice = null;
		console.error('restore_from_trash failed:', e);
		// A refusal the person can act on, recognised by comparison and said in the phone's words (C-TALK TK6;
		// decision made by Claude Fable 5.2, 2026-12-09, based on principles set by the project owner, 2026-11-14).
		// If the backend's wording moves, this misses and the plain sentence is said.
		undo.error = threadIsGone(e)
			? 'Its thread was deleted, so it stays in the trash. Open Settings → Trash to restore it into another thread.'
			: "The document couldn't be restored here. It is in Settings → Trash.";
		return false;
	}
}

/** Whether the backend refused the restore because the document's thread was deleted: compared, never shown. */
function threadIsGone(e: unknown): boolean {
	if (/thread was deleted/i.test(e instanceof Error ? e.message : `${e}`)) return true;
	return false;
}
