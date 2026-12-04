// @vitest-environment jsdom
//
// jsdom: the hosts render through `renderMarkdown`, and DOMPurify
// mis-sanitizes under happy-dom (see `markdown.test.ts`).
/** C-PAGE PG2 and PG3 in the hosts (spec ch. 12, *Links in what the app
 *  shows*): everywhere the app renders Markdown into its own page, a tapped
 *  web link asks before anything leaves, and nothing navigates the page.
 *  The four places the contract names: the phone's document reader (preview)
 *  and chat sheet; the desktop Tauri app's document panel (preview) and chat.
 *
 *  Written before the code, by another author than its implementer: whoever
 *  implements lot P makes these pass without editing this file; a test that
 *  looks wrong is reported, not worked around.
 *
 *  What the code author provides:
 *  - `$lib/api/outsideLink.ts` exporting `openInBrowser(address: string):
 *    Promise<void>`, which hands an address to the system's browser (mocked
 *    here: nothing leaves a test);
 *  - in each host, a click on a web link in the shown text is not followed by
 *    the page (its default is prevented) and shows the question
 *    (`OutsideLinkQuestion`, an alert dialog named « Open {address} in your
 *    browser? »); « Open » calls `openInBrowser` with that address, once, and
 *    closes the question; « Cancel » and Escape open nothing, close it, and
 *    put the focus back on the link.
 *  The barrier around the main window (PG1) is the host's, in Rust: its tests
 *  are `crates/sovereign-app/src/cpage_guard_tests.rs`. */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { tick } from 'svelte';
import type { OpenPanel } from '$lib/stores/documents.svelte';
import { app } from '$lib/stores/app.svelte';
import { chat, type ChatMessage } from '$lib/stores/chat.svelte';
import { suggestions } from '$lib/stores/suggestions.svelte';

const opened = vi.hoisted(() => ({ calls: [] as string[] }));

vi.mock('$lib/api/outsideLink', () => ({
	openInBrowser: vi.fn(async (address: string) => {
		opened.calls.push(address);
	})
}));

vi.mock('$lib/api/commands', async (importOriginal) => {
	const actual = await importOriginal<typeof import('$lib/api/commands')>();
	return { ...actual, listSkillsForDoc: vi.fn(async () => []) };
});

import MobileDocReader from './mobile/MobileDocReader.svelte';
import MobileChatSheet from './mobile/MobileChatSheet.svelte';
import DocumentPanel from './DocumentPanel.svelte';
import Chat from './Chat.svelte';

const BODY =
	'Read [the site](https://example.org/x), or [the other](//example.org/y), ' +
	'or [mail me](mailto:someone@example.org), or [the part](#part).';

function panel(mode: OpenPanel['mode'], body = BODY): OpenPanel {
	return {
		doc: {
			id: 'document:links',
			title: 'Links',
			body,
			images: [],
			videos: [],
			thread_id: 'thread:t',
			is_owned: false,
			created_at: '2026-11-24T00:00:00Z',
			modified_at: '2026-11-24T00:00:00Z',
			revision: 'r1',
			labelled_title: 'Links',
			labelled_body: body
		},
		dirty: false,
		position: { x: 0, y: 0 },
		size: { width: 400, height: 600 },
		zIndex: 100,
		mode,
		commits: [],
		commitsLoaded: false,
		selectedCommit: null,
		skillsOverflowOpen: false,
		saveError: null,
		saveInfo: null,
		conflict: false
	} as OpenPanel;
}

const assistant = (text: string): ChatMessage => ({ role: 'assistant', text, timestamp: Date.now() });

type Host = { name: string; mount: () => void };

const HOSTS: Host[] = [
	{ name: "the phone's document reader", mount: () => render(MobileDocReader, { props: { panel: panel('preview') } }) },
	{
		name: "the phone's chat sheet",
		mount: () => {
			chat.messages = [assistant(BODY)];
			render(MobileChatSheet);
		}
	},
	{ name: "the desktop app's document panel", mount: () => render(DocumentPanel, { props: { panel: panel('preview') } }) },
	{
		name: "the desktop app's chat",
		mount: () => {
			chat.messages = [assistant(BODY)];
			chat.visible = true;
			render(Chat);
		}
	}
];

function link(name: string): HTMLAnchorElement {
	const a = Array.from(document.querySelectorAll('a')).find((e) => e.textContent === name);
	if (!a) throw new Error(`no link named « ${name} » in the shown text`);
	return a as HTMLAnchorElement;
}

beforeEach(() => {
	opened.calls = [];
	app.bubbleState = 'Idle';
	app.pendingAction = null;
	app.aiName = 'AI';
	chat.messages = [];
	chat.generating = false;
	chat.visible = true;
	suggestions.pending = [];
	suggestions.visible = false;
});

afterEach(() => cleanup());

for (const host of HOSTS) {
	describe(`PG2 in ${host.name}`, () => {
		it('a tapped web link is not followed, and asks', async () => {
			host.mount();
			await tick();
			const followed = await fireEvent.click(link('the site'));
			expect(followed).toBe(false);
			await waitFor(() =>
				screen.getByRole('alertdialog', { name: 'Open https://example.org/x in your browser?' })
			);
			expect(opened.calls).toEqual([]);
		});

		it('« Open » hands that address to the browser, once, and closes the question', async () => {
			host.mount();
			await tick();
			await fireEvent.click(link('the site'));
			await fireEvent.click(await screen.findByRole('button', { name: 'Open' }));
			expect(opened.calls).toEqual(['https://example.org/x']);
			await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
		});

		it('an address without its scheme asks, and opens, as https', async () => {
			host.mount();
			await tick();
			expect(await fireEvent.click(link('the other'))).toBe(false);
			await screen.findByRole('alertdialog', { name: 'Open https://example.org/y in your browser?' });
			await fireEvent.click(screen.getByRole('button', { name: 'Open' }));
			expect(opened.calls).toEqual(['https://example.org/y']);
		});

		it('« Cancel » opens nothing, closes the question, and the focus is back on the link', async () => {
			host.mount();
			await tick();
			const a = link('the site');
			a.focus();
			await fireEvent.click(a);
			await fireEvent.click(await screen.findByRole('button', { name: 'Cancel' }));
			await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
			expect(opened.calls).toEqual([]);
			expect(document.activeElement).toBe(link('the site'));
		});

		it('Escape opens nothing and closes the question', async () => {
			host.mount();
			await tick();
			await fireEvent.click(link('the site'));
			await screen.findByRole('alertdialog');
			await tick();
			await fireEvent.keyDown((document.activeElement as HTMLElement) ?? document.body, { key: 'Escape' });
			await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
			expect(opened.calls).toEqual([]);
		});
	});

	describe(`PG3 in ${host.name}`, () => {
		it('a mail address is shown as text, not as a link', async () => {
			host.mount();
			await tick();
			expect(Array.from(document.querySelectorAll('a')).some((a) => a.textContent === 'mail me')).toBe(false);
			expect(document.body.textContent).toContain('mail me (mailto:someone@example.org)');
		});

		it('a link to a part of the text asks nothing and opens nothing', async () => {
			host.mount();
			await tick();
			await fireEvent.click(link('the part'));
			await tick();
			expect(screen.queryByRole('alertdialog')).toBeNull();
			expect(opened.calls).toEqual([]);
		});
	});
}
