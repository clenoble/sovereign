/** C-TALK TK1 and TK2 (spec ch. 12, *The phone, for TalkBack — contract
 *  (C-TALK)*, v2.0.173), « Its tests »: « a source scan that finds no
 *  `window.prompt` and no `alert` in every file the layout mounts on the
 *  phone, named in the test (`confirm` is not counted, as TK2 says) ».
 *
 *  What the scan reads, tests excepted:
 *  - the root layout, `src/routes/+layout.svelte`, and the components it
 *    renders on the phone, named below (`PHONE_MOUNTS`); the first test
 *    holds that this list and the desktop-only one (`DESKTOP_ONLY`) are
 *    every component the layout renders, so a new mount must be named here;
 *  - everything of the app's own that those import, followed through
 *    `$lib/…` and relative imports, so a dialog or notice they bring in is
 *    read too.
 *  Comments are left out: a comment that names `alert(` calls nothing.
 *
 *  `confirm` is not counted: the system's yes-or-no questions (the
 *  personal-data dashboard's three, the model panel's « Delete model … ? »,
 *  the recovery's « Abandon this recovery? ») stay out of TK2 until one is
 *  heard on an emulator (decision made by Claude Fable 5.2, 2026-11-26, based
 *  on principles set by the project owner, 2026-11-14).
 *
 *  TK1's rule in the source: no `<button>` is named by a close sign alone
 *  (« × », « ✕ »…, as a character or an entity): either it has an
 *  `aria-label` (or `aria-labelledby`) that is not a sign, or its text is not
 *  a sign. It reads the same files: the close buttons the phone reaches. (The
 *  suggestions panel is not among them: the phone has no suggestions panel,
 *  as TK1 says since v2.0.173.) The rendered check of the four panels is
 *  `../ctalk.close.svelte.test.ts`.
 *
 *  Written before the code, by another author than its implementer: whoever
 *  implements C-TALK makes these pass without editing this file; a test that
 *  looks wrong is reported, not worked around. */
import { describe, expect, it } from 'vitest';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';

const SRC = resolve(process.cwd(), 'src');
const LIB = join(SRC, 'lib');
const LAYOUT = join(SRC, 'routes', '+layout.svelte');
const C = (f: string) => join(LIB, 'components', f);

/** What the root layout renders on the phone: the setup, the login and the
 *  recovery, the phone's shell, and the panels and notices mounted for both. */
const PHONE_MOUNTS = [
	'OnboardingWizard.svelte',
	'LoginScreen.svelte',
	'RecoveryWizard.svelte',
	'mobile/MobileShell.svelte',
	'Search.svelte',
	'ConfirmAction.svelte',
	'ModelPanel.svelte',
	'InboxPanel.svelte',
	'ContactPanel.svelte',
	'PiiDashboardPanel.svelte',
	'SignupCapturePrompt.svelte',
	'AutofillPrompt.svelte',
	'ContextMenu.svelte',
	'UndoToast.svelte',
	'MigrationNotice.svelte',
	'SyncStoppedNotice.svelte',
	'SetupIncompleteNotice.svelte',
	'PiiLoginNotice.svelte',
	'SettingsPanel.svelte'
].map(C);

/** What it renders only when the device is not a phone. */
const DESKTOP_ONLY = ['Bubble.svelte', 'Taskbar.svelte', 'Chat.svelte'].map(C);

const isTest = (f: string) => /\.(test|spec)\.[jt]s$/.test(f);
const isSource = (f: string) => /\.(svelte|ts|js)$/.test(f) && !isTest(f) && !f.endsWith('.d.ts');
const rel = (f: string) => relative(process.cwd(), f).replace(/\\/g, '/');

/** The file an import names, if it is one of the app's own. */
function resolveImport(from: string, spec: string): string | null {
	let base: string;
	if (spec.startsWith('$lib/')) base = join(LIB, spec.slice('$lib/'.length));
	else if (spec.startsWith('.')) base = resolve(dirname(from), spec);
	else return null;
	for (const c of [base, `${base}.ts`, `${base}.js`, `${base}.svelte`, `${base}.svelte.ts`, join(base, 'index.ts')]) {
		if (existsSync(c) && statSync(c).isFile()) return resolve(c);
	}
	return null;
}

function importsOf(f: string): string[] {
	const text = readFileSync(f, 'utf8');
	const out: string[] = [];
	for (const m of text.matchAll(/\bfrom\s+['"]([^'"]+)['"]|\bimport\s*\(\s*['"]([^'"]+)['"]\s*\)|\bimport\s+['"]([^'"]+)['"]/g)) {
		const r = resolveImport(f, m[1] ?? m[2] ?? m[3]);
		if (r && isSource(r)) out.push(r);
	}
	return out;
}

/** The layout, and everything of the app's own it brings to the phone:
 *  its imports except the desktop-only components, followed transitively. */
function phoneFiles(): string[] {
	const desktop = new Set(DESKTOP_ONLY.map((f) => resolve(f)));
	const seen = new Set<string>([resolve(LAYOUT)]);
	const todo = importsOf(LAYOUT).filter((f) => !desktop.has(f));
	while (todo.length) {
		const f = todo.pop()!;
		if (seen.has(f)) continue;
		seen.add(f);
		todo.push(...importsOf(f));
	}
	return [...seen].sort();
}

/** The text without its comments (`//…`, `/* … *\/`, `<!-- … -->`), each
 *  keeping its line breaks so the lines found keep their numbers. Crude, and
 *  enough here: a `//` inside a string only hides the rest of its line. */
function withoutComments(text: string): string {
	const blank = (c: string) => c.replace(/[^\n]/g, '');
	return text
		.replace(/<!--[\s\S]*?-->/g, blank)
		.replace(/\/\*[\s\S]*?\*\//g, blank)
		.replace(/(^|[^:'"`\\])\/\/[^\n]*/g, '$1');
}

function linesMatching(files: string[], re: RegExp): string[] {
	const found: string[] = [];
	for (const f of files) {
		withoutComments(readFileSync(f, 'utf8'))
			.split('\n')
			.forEach((line, i) => {
				if (re.test(line)) found.push(`${rel(f)}:${i + 1}: ${line.trim()}`);
			});
	}
	return found;
}

describe("C-TALK's source scan: the files the layout mounts on the phone", () => {
	it('the components named here are every component the layout renders', () => {
		const text = readFileSync(LAYOUT, 'utf8');
		const script = text.slice(0, text.indexOf('</script>'));
		const markup = withoutComments(text.slice(text.indexOf('</script>')).replace(/<style[\s\S]*?<\/style>/g, ''));
		const imported = new Map<string, string>();
		for (const m of script.matchAll(/import\s+([A-Z]\w*)\s+from\s+['"]([^'"]+\.svelte)['"]/g)) {
			const r = resolveImport(LAYOUT, m[2]);
			if (r) imported.set(m[1], r);
		}
		const rendered = [...new Set([...markup.matchAll(/<([A-Z]\w*)/g)].map((m) => m[1]))]
			.map((tag) => imported.get(tag) ?? `(not imported: ${tag})`)
			.map(rel)
			.sort();
		expect(rendered).toEqual([...PHONE_MOUNTS, ...DESKTOP_ONLY].map((f) => rel(resolve(f))).sort());
	});

	it('the files read include the « + », the four panels TK1 names, and the PII dashboard', () => {
		const files = phoneFiles().map(rel);
		for (const f of [
			'src/routes/+layout.svelte',
			'src/lib/components/mobile/Fab.svelte',
			'src/lib/components/InboxPanel.svelte',
			'src/lib/components/ContactPanel.svelte',
			'src/lib/components/SettingsPanel.svelte',
			'src/lib/components/ModelPanel.svelte',
			'src/lib/components/PiiDashboardPanel.svelte'
		]) {
			expect(files, f).toContain(f);
		}
	});

	it('no `window.prompt`, no `prompt(`', () => {
		expect(linesMatching(phoneFiles(), /\bwindow\s*\.\s*prompt\b|(^|[^\w$])prompt\s*\(/)).toEqual([]);
	});

	it('no `alert(` (`confirm` is not counted)', () => {
		expect(linesMatching(phoneFiles(), /\bwindow\s*\.\s*alert\b|(^|[^\w$])alert\s*\(/)).toEqual([]);
	});
});

/** Every `<button …>…</button>` of a Svelte file: its opening tag's attributes
 *  (braces and quotes followed, since `onclick={() => …}` holds a `>`) and its
 *  content. */
function buttons(text: string): Array<{ attrs: string; content: string; line: number }> {
	const out: Array<{ attrs: string; content: string; line: number }> = [];
	const re = /<button\b/g;
	let m: RegExpExecArray | null;
	while ((m = re.exec(text))) {
		let i = m.index + m[0].length;
		let depth = 0;
		let quote: string | null = null;
		for (; i < text.length; i++) {
			const c = text[i];
			if (quote) {
				if (c === quote) quote = null;
			} else if (c === '"' || c === "'" || c === '`') {
				quote = c;
			} else if (c === '{') depth++;
			else if (c === '}') depth--;
			else if (c === '>' && depth === 0) break;
		}
		const attrs = text.slice(m.index + m[0].length, i);
		const end = text.indexOf('</button>', i);
		const content = end < 0 ? '' : text.slice(i + 1, end);
		out.push({ attrs, content, line: text.slice(0, m.index).split('\n').length });
	}
	return out;
}

const ENTITIES: Record<string, string> = { '&times;': '×', '&#215;': '×', '&#xd7;': '×', '&#xD7;': '×', '&#x2715;': '✕', '&#10005;': '✕', '&#x2716;': '✖', '&#10006;': '✖', '&#x2717;': '✗', '&#10007;': '✗' };
const SIGN_ONLY = /^[×✕✖✗✘╳⨯]+$/;

function decode(s: string): string {
	return s.replace(/&[#\w]+;/g, (e) => ENTITIES[e] ?? e);
}

describe('C-TALK TK1 in the source: no button the phone reaches is named by a close sign alone', () => {
	it('every button with a close sign has a name in words', () => {
		const found: string[] = [];
		const files = phoneFiles().filter((p) => p.endsWith('.svelte'));
		for (const f of files) {
			for (const b of buttons(withoutComments(readFileSync(f, 'utf8')))) {
				const label = /\baria-label\s*=\s*"([^"]*)"/.exec(b.attrs)?.[1] ?? /\baria-label\s*=\s*'([^']*)'/.exec(b.attrs)?.[1];
				const labelled = /\baria-label(ledby)?\s*=/.test(b.attrs);
				const text = decode(b.content.replace(/<[^>]*>/g, '').replace(/\{[^}]*\}/g, '')).replace(/\s+/g, '');
				const byLabel = label !== undefined && SIGN_ONLY.test(decode(label).replace(/\s+/g, ''));
				const byText = !labelled && SIGN_ONLY.test(text);
				if (byLabel || byText) found.push(`${rel(f)}:${b.line}: <button${b.attrs.replace(/\s+/g, ' ')}>${b.content.trim()}`);
			}
		}
		expect(found).toEqual([]);
	});
});
