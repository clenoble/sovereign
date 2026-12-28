/** A name that came from elsewhere (a site's cookie and its domain, a model's file name), as a sentence shows
 *  it: its control and direction characters as marks, never obeyed, and its line breaks and runs of white space
 *  as single spaces, as mail shows a sender's name (spec ch. 13, CM19b; ch. 12, C-TALK TK5). For what is shown
 *  only: the name itself is kept, compared and acted on as written. */

/** Characters that turn the direction of the text around them. */
const DIRECTION = /[؜‎‏‪-‮⁦-⁩]/;

export function markedName(text: string): string {
	let out = '';
	for (const c of text) {
		if (/\s/.test(c)) {
			out += ' ';
		} else if (/\p{Cc}/u.test(c) || DIRECTION.test(c)) {
			out += `[U+${c.codePointAt(0)!.toString(16).toUpperCase().padStart(4, '0')}]`;
		} else {
			out += c;
		}
	}
	return out.split(/\s+/).filter(Boolean).join(' ');
}
