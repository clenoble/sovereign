/** Svelte action for the shown text of a host (spec ch. 12, C-PAGE, PG2 and
 *  PG3): a click on a link in it never moves the app's page. A link to a part
 *  of the text scrolls to it; a web link asks « Open {address} in your
 *  browser? », and only « Open » hands the address to the system's browser;
 *  any other link does nothing. The question returns the focus to the link
 *  when it closes. A click, Enter on a focused link and a screen reader's
 *  activation all arrive here as a click.
 *
 * Usage: <div use:outsideLinks>{@html renderMarkdown(text)}</div> */
import { mount, unmount } from 'svelte';
import OutsideLinkQuestion from '$lib/components/OutsideLinkQuestion.svelte';
import { openInBrowser } from '$lib/api/outsideLink';
import { webAddressOf } from '$lib/utils/outsideLink';

export function outsideLinks(node: HTMLElement) {
	let question: Record<string, unknown> | null = null;

	function close(link: HTMLElement | null) {
		if (question) {
			const q = question;
			question = null;
			void unmount(q);
		}
		link?.focus();
	}

	function ask(link: HTMLAnchorElement, address: string, host: string) {
		close(null);
		question = mount(OutsideLinkQuestion, {
			target: document.body,
			props: {
				address,
				host,
				onopen: () => {
					close(link);
					openInBrowser(address).catch((e) =>
						console.warn('the address could not be handed to the browser', e)
					);
				},
				oncancel: () => close(link)
			}
		});
	}

	function onclick(e: MouseEvent) {
		const link = (e.target as Element | null)?.closest?.('a');
		if (!link || !node.contains(link)) return;
		const href = link.getAttribute('href') ?? '';
		if (href.startsWith('#')) return; // the page scrolls to the part
		e.preventDefault();
		const web = webAddressOf(href);
		if (web) ask(link as HTMLAnchorElement, web.address, web.host);
	}

	node.addEventListener('click', onclick);
	return {
		destroy() {
			node.removeEventListener('click', onclick);
			close(null);
		}
	};
}
