/** Spec ch. 12, *The palette* (C-PAL), PL9: the phone's palette takes the shell's values (PL1) for the entries it
 *  shares with it, in both themes; and on the phone, no text is drawn in the accent. Decided by the project owner
 *  (2026-11-25). Written before the code, by another author than the contract's and the code's; whoever implements
 *  it does not edit this file, and a test that looks wrong is reported.
 *
 *  **Which phone variable is which shell entry** (a reading: the contract names the groups, not the variables). It
 *  follows the comments of the shell's `theme.rs`, which named the `colors.ts` variable of each entry, with one
 *  change: `--bg-hover` is `surface_hover`, the row or button under the finger, which is what the phone uses it for
 *  (`:active`, a chosen row), where `theme.rs` had written it beside `surface_alt`. `--bg-secondary` is written beside
 *  both `lane_even` and `taskbar`; the two differ in the light theme only (`#fcfcfc`, `#fdfdfd`), and the phone does
 *  not use it today, so either holds.
 *
 *  **Where the phone draws text:** the components of `src/lib/components/mobile/`. A text's colour is a CSS
 *  `color:` that takes `var(--accent…)` (`--accent`, `--accent-hover`, `--accent-dim`), with or without a fallback.
 *  A fill (`background`, `fill`, `border-color`) stays allowed: PL6 lets the accent fill a button, with TC1's text
 *  on it. Today it finds seven, links included. */
import { describe, expect, it } from 'vitest';
import { readdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { themes } from './colors';

/** The brand orange, the one place this file reads it (PL6). */
const ACCENT = '#f59e0b';

/** PL1, for the variables the phone shares with the shell: variable → [dark, light], or several allowed values. */
const SHARED: Record<string, [string | string[], string | string[]]> = {
	'--bg-primary': ['#121419', '#fcfcfc'], // base
	'--bg-secondary': ['#191c22', ['#fcfcfc', '#fdfdfd']], // lane_even or taskbar (see above)
	'--bg-tertiary': ['#282b33', '#f3f3f3'], // surface
	'--bg-panel': ['#1f2129', '#ffffff'], // panel
	'--bg-input': ['#14161c', '#fafafa'], // input
	'--bg-hover': ['#353840', '#e9e9e9'], // surface_hover
	'--text-primary': ['#e6e8eb', '#191a1f'], // text
	'--text-secondary': ['#e2e2e6', '#4c4c4c'], // text_body
	'--text-muted': ['#c9c9cd', '#5c5c5c'], // text_dim
	'--accent': [ACCENT, ACCENT], // accent
	'--border': ['#60636d', '#d1d1d1'], // border
	'--prov-owned': ['#66abe5', '#0f68a2'], // owned
	'--prov-external': ['#e68677', '#ab4235'], // accent_warm
	'--prov-owned-bg': ['#304b61', '#faffff'], // card
	'--prov-external-bg': ['#603d3a', '#fffcfb'] // card_ext
};

describe('PL9: the phone takes the shell values it shares', () => {
	for (const theme of ['dark', 'light'] as const) {
		it(`${theme}: each shared variable takes PL1's value`, () => {
			const page = themes[theme] as Record<string, string>;
			const wrong: string[] = [];
			for (const [name, pair] of Object.entries(SHARED)) {
				const want = pair[theme === 'dark' ? 0 : 1];
				const allowed = (Array.isArray(want) ? want : [want]).map((v) => v.toLowerCase());
				const got = (page[name] ?? '(absent)').toLowerCase();
				if (!allowed.includes(got)) wrong.push(`${name}: ${got}, want ${allowed.join(' or ')}`);
			}
			expect(wrong, wrong.join('\n')).toEqual([]);
		});
	}
});

describe('PL9: on the phone, no text in the accent', () => {
	it('no mobile component colours a text with the accent', () => {
		const dir = resolve(process.cwd(), 'src/lib/components/mobile');
		const found: string[] = [];
		for (const f of readdirSync(dir).filter((n) => n.endsWith('.svelte'))) {
			const lines = readFileSync(resolve(dir, f), 'utf8').split('\n');
			lines.forEach((line, i) => {
				if (/(^|[^-\w])color\s*:\s*var\(\s*--accent(-[a-z]+)?\s*[,)]/.test(line)) {
					found.push(`${f}:${i + 1}: ${line.trim()}`);
				}
			});
		}
		expect(found, found.join('\n')).toEqual([]);
	});

	it('the scan finds what it looks for', () => {
		const re = /(^|[^-\w])color\s*:\s*var\(\s*--accent(-[a-z]+)?\s*[,)]/;
		expect(re.test('\t\tcolor: var(--accent, #f59e0b);')).toBe(true);
		expect(re.test('.x :global(a) { color: var(--accent); }')).toBe(true);
		expect(re.test('color: var(--accent-hover);')).toBe(true);
		expect(re.test('background-color: var(--accent);')).toBe(false);
		expect(re.test('border-color: var(--accent);')).toBe(false);
		expect(re.test('color: var(--text-primary);')).toBe(false);
	});
});
