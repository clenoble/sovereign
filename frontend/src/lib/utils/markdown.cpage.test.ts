// @vitest-environment jsdom
//
// jsdom, as `markdown.test.ts`: DOMPurify mis-sanitizes under happy-dom.
/** C-PAGE PG3 (spec ch. 12, *Links in what the app shows*): what is shown as a
 *  link acts. In the HTML `renderMarkdown` gives:
 *  - a link to a fragment (`#…`) stays a link;
 *  - a link to a web address (`http`, `https`, or without its scheme) stays a
 *    link (what a tap on it does is PG2's, held by the hosts' tests);
 *  - any other link is not a link: its text, then its address as plain text,
 *    in parentheses, as the HTML export does for a link it does not keep.
 *
 *  Written before the code, by another author than its implementer: whoever
 *  implements lot P makes these pass without editing this file. */
import { describe, expect, it } from 'vitest';
import { renderMarkdown } from './markdown';

function dom(html: string): HTMLElement {
	const d = document.createElement('div');
	d.innerHTML = html;
	return d;
}

describe('PG3: a fragment and a web address stay links', () => {
	it('a fragment stays a link to it', () => {
		const a = dom(renderMarkdown('[to the part](#part)')).querySelector('a');
		expect(a).not.toBeNull();
		expect(a!.getAttribute('href')).toBe('#part');
		expect(a!.textContent).toBe('to the part');
	});

	for (const href of ['https://example.org/x', 'http://example.org/x', '//example.org/x']) {
		it(`${href} stays a link, its text kept`, () => {
			const a = dom(renderMarkdown(`[the site](${href})`)).querySelector('a');
			expect(a).not.toBeNull();
			expect(a!.textContent).toBe('the site');
		});
	}
});

describe('PG3: any other link is its text, then its address as plain text', () => {
	for (const href of [
		'mailto:someone@example.org',
		'tel:+41000000000',
		'sms:+41000000000',
		'geo:46.9,7.4',
		'ftp://example.org/file',
		'/a/path/of/the/app',
		'relative/path'
	]) {
		it(`${href}: no link, « label (${href}) » as text`, () => {
			const d = dom(renderMarkdown(`see [label](${href}) here`));
			expect(d.querySelector('a')).toBeNull();
			expect(d.textContent).toContain(`label (${href})`);
		});
	}

	it('javascript: is no link, and no element carries it as an address', () => {
		const d = dom(renderMarkdown('[click](javascript:alert(1))'));
		expect(d.querySelector('a')).toBeNull();
		for (const el of Array.from(d.querySelectorAll('*'))) {
			for (const attr of Array.from(el.attributes)) {
				expect(attr.value.toLowerCase()).not.toContain('javascript:');
			}
		}
		expect(d.textContent).toContain('click');
	});

	it('an address the parser cannot read is no link', () => {
		const d = dom(renderMarkdown('[broken](https://[::1)'));
		expect(d.querySelector('a')).toBeNull();
		expect(d.textContent).toContain('broken');
	});

	it('an autolinked mail address is no link either', () => {
		const d = dom(renderMarkdown('write to <mailto:someone@example.org>'));
		expect(d.querySelector('a')).toBeNull();
		expect(d.textContent).toContain('someone@example.org');
	});
});
