// @vitest-environment jsdom
/** C-PAGE PG2 (spec ch. 12, *Links in what the app shows*): which links are
 *  web addresses, the address « Open » would open, and the host it leads to.
 *
 *  Written before the code, by another author than its implementer: whoever
 *  implements lot P makes these pass without editing this file; a test that
 *  looks wrong is reported, not worked around.
 *
 *  What the code author provides, in `$lib/utils/outsideLink.ts`:
 *  `webAddressOf(href: string): { address: string; host: string } | null`
 *  - a web address (`http`, `https`, or written without its scheme) gives the
 *    address « Open » would open, as the address's parser writes it, whole,
 *    and the host as that parser reads it;
 *  - an address written without its scheme (`//host/…`) is `https://host/…`;
 *  - anything else (a fragment, a path, another scheme, an address the parser
 *    cannot read) gives `null`. */
import { describe, expect, it } from 'vitest';
import { webAddressOf } from './outsideLink';

describe('PG2: a web address and the host it leads to', () => {
	it('https: the address as the parser writes it, and its host', () => {
		expect(webAddressOf('https://example.org/a/b?c=d#e')).toEqual({
			address: 'https://example.org/a/b?c=d#e',
			host: 'example.org'
		});
	});

	it('http is a web address too, kept as http', () => {
		expect(webAddressOf('http://example.org/x')).toEqual({
			address: 'http://example.org/x',
			host: 'example.org'
		});
	});

	it('an address without its scheme is shown and opened as https', () => {
		expect(webAddressOf('//example.org/page?q=1')).toEqual({
			address: 'https://example.org/page?q=1',
			host: 'example.org'
		});
	});

	it('the host is the one the parser reads: a name before « @ » is not the host', () => {
		const r = webAddressOf('https://known-name.example@other-host.example/login');
		expect(r).not.toBeNull();
		expect(r!.host).toBe('other-host.example');
		expect(r!.address).toContain('other-host.example');
	});

	it('the scheme and the host are read without regard to case', () => {
		const r = webAddressOf('HTTPS://Example.ORG/Path');
		expect(r).toEqual({ address: 'https://example.org/Path', host: 'example.org' });
	});

	it('a long address is kept whole, never cut', () => {
		const long = 'https://example.org/' + 'a'.repeat(5000);
		const r = webAddressOf(long);
		expect(r).not.toBeNull();
		expect(r!.address).toBe(long);
	});
});

describe('PG3: what is not a web address gives nothing to open', () => {
	for (const href of [
		'#section',
		'/a/path/of/the/app',
		'relative/path',
		'../up',
		'mailto:someone@example.org',
		'tel:+41000000000',
		'sms:+41000000000',
		'geo:46.9,7.4',
		'ftp://example.org/file',
		'file:///C:/Users/x/secret.txt',
		'javascript:alert(1)',
		'data:text/html,<p>x</p>',
		'https://[::1',
		''
	]) {
		it(`${JSON.stringify(href)} is not a web address`, () => {
			expect(webAddressOf(href)).toBeNull();
		});
	}
});
