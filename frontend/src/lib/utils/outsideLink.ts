/** Which links in what the app shows lead out of it (spec ch. 12, C-PAGE, PG2
 *  and PG3): a web address is one whose scheme is `http` or `https`, or one
 *  written without its scheme (`//host/…`), shown and opened as `https`. */

export type WebAddress = {
	/** What « Open » would open, as the address's parser writes it, whole. */
	address: string;
	/** The host it leads to, as that parser reads it. */
	host: string;
};

/** The web address `href` leads to, or `null` when it is not one (a fragment,
 *  a path, another scheme, an address the parser cannot read). */
export function webAddressOf(href: string): WebAddress | null {
	const raw = (href ?? '').trim();
	const written = raw.startsWith('//') ? `https:${raw}` : raw;
	if (!/^https?:/i.test(written)) return null;
	let url: URL;
	try {
		url = new URL(written);
	} catch {
		return null;
	}
	if ((url.protocol !== 'http:' && url.protocol !== 'https:') || !url.hostname) return null;
	return { address: url.href, host: url.hostname };
}
