// @vitest-environment jsdom
/** C-PAGE PG2 and PG4 (spec ch. 12, *Links in what the app shows*): the
 *  question a tapped web link asks, on its own.
 *
 *  Written before the code, by another author than its implementer: whoever
 *  implements lot P makes these pass without editing this file; a test that
 *  looks wrong is reported, not worked around.
 *
 *  What the code author provides: `$lib/components/OutsideLinkQuestion.svelte`,
 *  with the props `address` (what « Open » would open, whole), `host` (the host
 *  it leads to, as the parser reads it), `onopen` and `oncancel`.
 *  - an alert dialog, modal (`aria-modal="true"`), named by the question
 *    « Open {address} in your browser? »;
 *  - two buttons, named « Open » and « Cancel », and no other;
 *  - the host shown first, on a line of its own (an element whose whole text is
 *    the host), then the address, whole;
 *  - the focus on « Cancel » when it opens; Tab and Shift+Tab move between the
 *    two buttons and stay in the question; Escape is « Cancel ».
 *  Enter and Space on a focused button are the platform's own, not tested here.
 *  What a screen reader says of it is « not heard yet » until someone hears it
 *  (the release checklist). */
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import OutsideLinkQuestion from './OutsideLinkQuestion.svelte';

const ADDRESS = 'https://other-host.example/login?next=%2Fhome';
const HOST = 'other-host.example';

function ask(address = ADDRESS, host = HOST) {
	const onopen = vi.fn();
	const oncancel = vi.fn();
	const r = render(OutsideLinkQuestion, { props: { address, host, onopen, oncancel } });
	return { ...r, onopen, oncancel };
}

afterEach(() => cleanup());

describe('PG4: the question in the accessibility tree', () => {
	it('is a modal alert dialog named by the question, address included', () => {
		ask();
		const dialog = screen.getByRole('alertdialog', { name: `Open ${ADDRESS} in your browser?` });
		expect(dialog.getAttribute('aria-modal')).toBe('true');
	});

	it('has two buttons, « Open » and « Cancel », and no other', () => {
		ask();
		const dialog = screen.getByRole('alertdialog');
		const buttons = Array.from(dialog.querySelectorAll('button'));
		expect(buttons).toHaveLength(2);
		expect(screen.getByRole('button', { name: 'Open' })).toBeTruthy();
		expect(screen.getByRole('button', { name: 'Cancel' })).toBeTruthy();
	});
});

describe('PG2: what the question shows', () => {
	it('the host first, on a line of its own, then the address whole', () => {
		const { container } = ask();
		const all = Array.from(container.querySelectorAll('*'));
		const hostLine = all.find((e) => e.textContent?.trim() === HOST);
		expect(hostLine).toBeTruthy();
		const text = container.textContent ?? '';
		expect(text).toContain(ADDRESS);
		expect(text.indexOf(HOST)).toBeLessThan(text.indexOf(ADDRESS));
	});

	it('a long address is shown whole, never cut', () => {
		const long = 'https://example.org/' + 'b'.repeat(4000);
		const { container } = ask(long, 'example.org');
		expect(container.textContent ?? '').toContain(long);
	});
});

describe('PG2: only « Open » opens', () => {
	it('« Open » calls onopen once, never oncancel', async () => {
		const { onopen, oncancel } = ask();
		await fireEvent.click(screen.getByRole('button', { name: 'Open' }));
		expect(onopen).toHaveBeenCalledTimes(1);
		expect(oncancel).not.toHaveBeenCalled();
	});

	it('« Cancel » calls oncancel, never onopen', async () => {
		const { onopen, oncancel } = ask();
		await fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
		expect(oncancel).toHaveBeenCalledTimes(1);
		expect(onopen).not.toHaveBeenCalled();
	});

	it('Escape is « Cancel »', async () => {
		const { onopen, oncancel } = ask();
		await tick();
		const target = (document.activeElement as HTMLElement) ?? screen.getByRole('alertdialog');
		await fireEvent.keyDown(target, { key: 'Escape' });
		expect(oncancel).toHaveBeenCalledTimes(1);
		expect(onopen).not.toHaveBeenCalled();
	});
});

describe('PG4: the focus and the keys', () => {
	it('the focus is on « Cancel » when the question opens', async () => {
		ask();
		await tick();
		expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Cancel' }));
	});

	it('Tab and Shift+Tab move between the two buttons and stay in the question', async () => {
		ask();
		await tick();
		const open = screen.getByRole('button', { name: 'Open' });
		const cancel = screen.getByRole('button', { name: 'Cancel' });
		const seen: Element[] = [];
		for (let i = 0; i < 4; i++) {
			await fireEvent.keyDown(document.activeElement as HTMLElement, { key: 'Tab' });
			await tick();
			seen.push(document.activeElement as Element);
		}
		for (const e of seen) expect([open, cancel]).toContain(e);
		expect(seen).toContain(open);
		expect(seen).toContain(cancel);
		await fireEvent.keyDown(document.activeElement as HTMLElement, { key: 'Tab', shiftKey: true });
		await tick();
		expect([open, cancel]).toContain(document.activeElement);
	});
});
