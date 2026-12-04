/** C-TALK TK2 (spec ch. 12, *The phone, for TalkBack — contract (C-TALK)*,
 *  v2.0.170): the « + » menu's other messages « are shown by the page's own
 *  notices, not by the system's alert. So is the personal-data dashboard's
 *  line on promoting a value to the vault, which also says a feature comes
 *  later. »
 *
 *  The dashboard is rendered open on an entity's cookies, and its « Vault »
 *  button pressed: the line is a notice of the page, never `alert`. The
 *  dashboard's yes-or-no questions (`confirm`) stay out of TK2 for now, as TK2
 *  says; nothing here touches them.
 *
 *  Written before the code, by another author than its implementer: whoever
 *  implements C-TALK makes these pass without editing this file; a test that
 *  looks wrong is reported, not worked around.
 *
 *  Seams:
 *  - the dashboard opens with `app.piiDashboardVisible`, shows the cookies of
 *    `piiState.cookiesByEntity[piiState.selectedEntityId]` when
 *    `piiState.activeTab` is `'cookies'`, and each cookie row has a button
 *    named « Vault » (as today);
 *  - the notice is text in an element of role `status` or `alert` (or with
 *    `aria-live`), rendered by `PiiDashboardPanel.svelte` itself or by the
 *    page's toast, `UndoToast.svelte` (mounted on the phone by the root
 *    layout); both are rendered here; its text names the vault. If the code
 *    puts the notice in another component, say so, and the test author renders
 *    it. */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, waitFor, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import { mockTauriCommand } from '$lib/test/tauri';
import { app } from '$lib/stores/app.svelte';
import { piiState } from '$lib/stores/pii.svelte';
import { undo } from '$lib/stores/deleteUndo.svelte';
import type { BrowserCookie, PiiEntity } from '$lib/api/commands';
import PiiDashboardPanel from './PiiDashboardPanel.svelte';
import UndoToast from './UndoToast.svelte';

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

let alertSpy: ReturnType<typeof vi.fn>;

beforeEach(() => {
	mockTauriCommand('pii_review_groups', () => []);
	mockTauriCommand('pii_signal', () => ({ waiting: 0 }));
	piiState.entities = [ENTITY];
	piiState.records = [];
	piiState.loaded = true;
	piiState.selectedEntityId = ENTITY.id;
	piiState.activeTab = 'cookies';
	piiState.cookiesByEntity = { [ENTITY.id]: [COOKIE] };
	undo.notice = null;
	undo.info = null;
	undo.error = null;
	alertSpy = vi.fn();
	window.alert = alertSpy as unknown as typeof window.alert;
});

afterEach(() => {
	app.piiDashboardVisible = false;
	piiState.cookiesByEntity = {};
	piiState.selectedEntityId = null;
	piiState.activeTab = 'inventory';
});

/** The texts of the page's notices: live regions in the whole page. */
function noticeTexts(): string[] {
	return Array.from(
		document.body.querySelectorAll<HTMLElement>(
			'[role="status"], [role="alert"], [aria-live="polite"], [aria-live="assertive"]'
		)
	)
		.map((e) => (e.textContent ?? '').replace(/\s+/g, ' ').trim())
		.filter((t) => t.length > 0);
}

describe("TK2: the personal-data dashboard's « comes later » line is a notice of the page", () => {
	it('« Vault » on a cookie shows its line as a notice, never the system’s alert', async () => {
		const r = render(PiiDashboardPanel);
		render(UndoToast);
		app.piiDashboardVisible = true;
		await tick();
		const panel = await r.findByRole('dialog');
		// The cookie row's « Vault », not the « Vault » tab: the one nearest to
		// an element that shows the cookie's name and domain.
		const all = await within(panel).findAllByRole('button', { name: 'Vault' });
		const distance = (b: HTMLElement) => {
			let e: HTMLElement | null = b.parentElement;
			for (let i = 1; e; i++, e = e.parentElement) {
				const t = e.textContent ?? '';
				if (t.includes(COOKIE.name) && t.includes(COOKIE.domain)) return i;
			}
			return Infinity;
		};
		const vault = [...all].sort((a, b) => distance(a) - distance(b))[0];
		expect(distance(vault), "the cookie row's « Vault »").toBeLessThan(Infinity);
		await fireEvent.click(vault);
		await waitFor(() =>
			expect(noticeTexts().some((t) => /vault/i.test(t)), 'a notice of the page about the vault').toBe(true)
		);
		expect(alertSpy).not.toHaveBeenCalled();
	});
});
