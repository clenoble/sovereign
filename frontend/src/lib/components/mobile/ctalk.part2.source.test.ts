/** C-TALK's second part (spec ch. 12, *C-TALK's second part, for v0.0.15*),
 *  « Its tests », the two source scans over every file the layout mounts on
 *  the phone:
 *  - TK5: « a scan of every file the layout mounts on the phone finds no
 *    `confirm(`, `alert(` or `prompt(` »;
 *  - TK6: « for the others, a scan of the files the layout mounts on the phone
 *    finds no error value put into a shown text, with the list of what it
 *    read ».
 *
 *  Which files: the same as TK1's and TK2's scan (`ctalk.source.test.ts`, in
 *  this folder): the root layout, the components it renders on the phone
 *  (`PHONE_MOUNTS`), and everything of the app's own those import, followed
 *  through `$lib/…` and relative imports. The first test holds that the two
 *  lists below are every component the layout renders, so a new mount must be
 *  named here too. Comments are left out: a comment that names `confirm(`
 *  calls nothing.
 *
 *  The guardian app (`crates/sovereign-guardian-app/frontend`) is out: its
 *  four such lines go with the guardians' lot (TK6, decision made by Claude
 *  Fable 5.2, 2026-12-08, based on principles set by the project owner,
 *  2026-11-14). It is a separate application that the layout does not mount,
 *  so the scan never reaches it; a test holds that no file read lies in it.
 *
 *  What TK6's scan counts as « an error value put into a shown text », on a
 *  line outside a `console.…(…)` call (the console's log is where TK6 sends
 *  the error's own text):
 *  - `String(x)`, `x.message`, `` `${x}` `` and `` `${x.message}` ``, where `x`
 *    is a value a `catch` received in that file (`catch (x)`,
 *    `.catch((x) => …)`), or one of the usual names `e`, `err`, `error`, `ex`,
 *    `reason`, `cause`;
 *  - « Error: » followed by an interpolation (`Error: ${…}`);
 *  - a caught value assigned whole to a variable or to an object's field
 *    (`msg = x`, `{ text: x }`), or added to a string (`'…' + x`).
 *  It is a reading of the source, crude on purpose: a site it lists is either
 *  mended or, if it never reaches the screen, said so by whoever codes it, to
 *  the contract's author; this file is not edited to let it pass.
 *
 *  Written before the code, by another author than its implementer: whoever
 *  implements TK5 and TK6 makes these pass without editing this file; a test
 *  that looks wrong is reported, not worked around. */
import { describe, expect, it } from 'vitest';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';

const SRC = resolve(process.cwd(), 'src');
const LIB = join(SRC, 'lib');
const LAYOUT = join(SRC, 'routes', '+layout.svelte');
const C = (f: string) => join(LIB, 'components', f);

/** What the root layout renders on the phone (as in `ctalk.source.test.ts`). */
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

/** The layout, and everything of the app's own it brings to the phone. */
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

/** The text without its comments, each keeping its line breaks so the lines
 *  found keep their numbers. */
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

describe("C-TALK's second part, source scans: the files the layout mounts on the phone", () => {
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

	it('the files read include the three that ask the five questions, and none of the guardian app', () => {
		const files = phoneFiles().map(rel);
		for (const f of [
			'src/lib/components/ModelPanel.svelte',
			'src/lib/components/PiiDashboardPanel.svelte',
			'src/lib/components/RecoveryWizard.svelte'
		]) {
			expect(files, f).toContain(f);
		}
		expect(files.filter((f) => /guardian-app/i.test(f)), 'the guardian app is out (its own lot)').toEqual([]);
	});
});

describe('TK5 in the source: no system question, alert or prompt in what the phone mounts', () => {
	it('no `confirm(` (nor `window.confirm`)', () => {
		expect(linesMatching(phoneFiles(), /\bwindow\s*\.\s*confirm\b|(^|[^\w$.])confirm\s*\(/)).toEqual([]);
	});

	it('no `alert(` (nor `window.alert`)', () => {
		expect(linesMatching(phoneFiles(), /\bwindow\s*\.\s*alert\b|(^|[^\w$.])alert\s*\(/)).toEqual([]);
	});

	it('no `prompt(` (nor `window.prompt`)', () => {
		expect(linesMatching(phoneFiles(), /\bwindow\s*\.\s*prompt\b|(^|[^\w$.])prompt\s*\(/)).toEqual([]);
	});
});

/** The line with every `console.…(…)` call blanked, its parentheses followed
 *  (a call may hold `String(e)` or a template of its own). A call left open at
 *  the end of the line blanks the rest of the line. */
function withoutConsoleCalls(line: string): string {
	let out = '';
	let i = 0;
	const re = /\bconsole\s*\.\s*\w+\s*\(/g;
	let m: RegExpExecArray | null;
	while ((m = re.exec(line))) {
		out += line.slice(i, m.index);
		let depth = 1;
		let j = m.index + m[0].length;
		for (; j < line.length && depth > 0; j++) {
			if (line[j] === '(') depth++;
			else if (line[j] === ')') depth--;
		}
		i = j;
		re.lastIndex = j;
	}
	return out + line.slice(i);
}

const USUAL_NAMES = ['e', 'err', 'error', 'ex', 'reason', 'cause'];

/** The names a `catch` binds in this text. */
function caughtNames(text: string): string[] {
	const names = new Set<string>();
	for (const m of text.matchAll(/\bcatch\s*\(\s*([A-Za-z_$][\w$]*)/g)) names.add(m[1]);
	for (const m of text.matchAll(/\.catch\s*\(\s*(?:async\s*)?\(?\s*([A-Za-z_$][\w$]*)\s*(?::[^)=]*)?\)?\s*=>/g)) names.add(m[1]);
	return [...names];
}

const alternation = (names: string[]) => `(?:${names.map((n) => n.replace(/\$/g, '\\$')).join('|')})`;
/** A value as it is usually cast: `x`, `(x as Error)`, `(x as any)`. */
const castable = (names: string) => `(?:\\(\\s*${names}\\s+as\\s+[\\w.<>\\[\\]|' ]+\\)|${names}(?![\\w$]))`;

/** The sites of a file where an error value is put into a text.
 *  A local that only holds the error's text (`const msg = String(e)`) is not a
 *  site by itself, since it may only be read to choose a sentence
 *  (`msg.includes('expired')`); it is followed instead, and the line that puts
 *  it, or a piece of it, into another value is the site. A line that only
 *  compares the error's text is not a site either. */
function errorTextSites(f: string): string[] {
	const text = withoutComments(readFileSync(f, 'utf8'));
	const caught = caughtNames(text);
	const any = castable(alternation([...new Set([...USUAL_NAMES, ...caught])]));
	const textOf = [
		`\\bString\\s*\\(\\s*${any}\\s*\\)`,
		`(?:^|[^\\w$.])${any}\\s*\\??\\.\\s*message\\b`,
		`\\$\\{\\s*${any}\\s*(?:\\??\\.\\s*message\\s*)?\\}`
	];
	// Locals that hold the error's text: `const msg = String(e)`, `let m = e.message`.
	const holders = new Set<string>();
	for (const m of text.matchAll(new RegExp(`\\b(?:const|let|var)\\s+([A-Za-z_$][\\w$]*)\\s*(?::\\s*string\\s*)?=\\s*(?:${textOf.join('|')})`, 'g'))) {
		holders.add(m[1]);
	}
	const holderDecl = holders.size
		? new RegExp(`\\b(?:const|let|var)\\s+${alternation([...holders])}\\s*(?::\\s*string\\s*)?=`)
		: null;
	const whole = castable(alternation([...new Set([...caught, ...holders])]));
	const holderUse = holders.size ? `\\$\\{\\s*${alternation([...holders])}(?![\\w$])[^}]*\\}` : '(?!)';
	const patterns: Array<[string, RegExp]> = [
		['String(error)', new RegExp(textOf[0])],
		['error.message', new RegExp(textOf[1])],
		['${error}', new RegExp(`${textOf[2]}|${holderUse}`)],
		['Error: ${…}', /Error:\s*\$\{/],
		[
			'error assigned',
			caught.length || holders.size
				? new RegExp(`(?:^|[^=!<>+\\-*/%&|^?:])=\\s*${whole}\\s*(?:\\??\\.\\s*(?:slice|substring|substr|replace|trim|split)\\b[^;]*)?(?:;|$|\\?\\?|\\|\\|)`)
				: /(?!)/
		],
		[
			'error as a field',
			caught.length || holders.size
				? new RegExp(`\\b(?:text|message|msg|error|detail|reason|line|notice|label|title|status)\\s*:\\s*${whole}\\s*[,}]`)
				: /(?!)/
		],
		[
			'error added to a string',
			caught.length || holders.size ? new RegExp(`(['"\`])\\s*\\+\\s*${whole}|${whole}\\s*\\+\\s*['"\`]`) : /(?!)/
		],
		[
			'error passed as text',
			caught.length || holders.size ? new RegExp(`\\b(?:pushSystem|notify|showError|setError|toast)\\s*\\(\\s*${whole}\\s*\\)`) : /(?!)/
		]
	];
	const compares = /!==?|===?|\.includes\s*\(|\.startsWith\s*\(|\.endsWith\s*\(|\.test\s*\(|\.match\s*\(/;
	// `return false` after a comparison returns no text.
	const assigns = /(?:^|[^=!<>])=(?!=)|\breturn\b(?!\s*(?:false|true|null|undefined)\b)|\bpushSystem\b/;
	const found: string[] = [];
	text.split('\n').forEach((raw, i) => {
		const line = withoutConsoleCalls(raw);
		if (/^\s*throw\b/.test(line)) return;
		if (holderDecl?.test(line)) return;
		if (compares.test(line) && !assigns.test(line)) return;
		for (const [what, re] of patterns) {
			if (re.test(line)) {
				found.push(`${rel(f)}:${i + 1}: [${what}] ${raw.trim()}`);
				break;
			}
		}
	});
	return found;
}

describe("TK6 in the source: no error value put into a shown text in what the phone mounts", () => {
	it('finds none, and lists what it read', () => {
		const files = phoneFiles();
		const sites = files.flatMap(errorTextSites);
		// The list of what it read, printed whatever the outcome (straight to
		// the output: the runner keeps a passing test's console to itself).
		process.stdout.write(
			`TK6 scan: ${files.length} files read:\n` +
				files.map((f) => `  ${rel(f)}`).join('\n') +
				`\nTK6 scan: ${sites.length} sites found:\n` +
				sites.map((s) => `  ${s}`).join('\n') +
				'\n'
		);
		expect(files.length, 'the scan read the files the phone mounts').toBeGreaterThan(20);
		expect(sites).toEqual([]);
	});
});
