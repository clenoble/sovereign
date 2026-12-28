/** The yes-or-no question a component asks in the page's own dialog (spec ch. 12, C-TALK TK5), and where the focus
 *  goes when it closes: back to the control that asked, or, when the action removed that control, to the list it
 *  stood in. The component renders `ConfirmQuestion` while `open` is set, with `answer` as its `onanswer`. */
import { tick } from 'svelte';

export class Asker {
	/** The question shown, if one is open. */
	open = $state<{ question: string; verb: string } | null>(null);
	#resolve: ((yes: boolean) => void) | null = null;
	#opener: HTMLElement | null = null;

	/** Opens the question; resolves `true` for the action, `false` for « Cancel », Escape or Back. */
	ask(question: string, verb: string): Promise<boolean> {
		this.#resolve?.(false);
		this.#opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
		this.open = { question, verb };
		return new Promise((resolve) => (this.#resolve = resolve));
	}

	/** The question's answer: it closes. */
	answer = (yes: boolean) => {
		this.open = null;
		const resolve = this.#resolve;
		this.#resolve = null;
		resolve?.(yes);
	};

	/** Gives the focus back once the page has settled: to the control that asked while it is still there, else to
	 *  `list`. */
	async giveBack(list?: HTMLElement | null) {
		await tick();
		const opener = this.#opener;
		this.#opener = null;
		if (opener && opener.isConnected) opener.focus();
		else list?.focus();
	}
}
