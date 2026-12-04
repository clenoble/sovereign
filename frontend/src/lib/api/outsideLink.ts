/** Hands a web address to the system's browser (spec ch. 12, C-PAGE, PG2):
 *  called only by « Open » in the question a tapped web link asks. The host
 *  checks again that it is a web address before anything leaves. */
import { invoke } from '@tauri-apps/api/core';

export async function openInBrowser(address: string): Promise<void> {
	await invoke('open_in_browser', { address });
}
