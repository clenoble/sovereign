/** CSS custom property definitions for dark and light themes.
 *
 *  The entries the phone shares with the desktop shell take the shell's values (spec ch. 12, *The palette*, C-PAL
 *  PL1 and PL9, decided by the project owner, 2026-11-25 and 2026-11-26): the backgrounds, the three text levels, the
 *  accent (the same orange in both themes, a fill only, never text), the border, the provenance pair and its two card
 *  fills, and links. `--bg-hover` is `surface_hover`; `--bg-secondary` is the dock's `taskbar`. The other colours
 *  (success, error, the bubble's states, reliability) are not redrawn here. */

export const themes = {
	dark: {
		'--bg-primary': '#121419',
		'--bg-secondary': '#191c22',
		'--bg-tertiary': '#282b33',
		'--bg-panel': '#1f2129',
		'--bg-input': '#14161c',
		'--bg-hover': '#353840',
		'--text-primary': '#e6e8eb',
		'--text-secondary': '#e2e2e6',
		'--text-muted': '#c9c9cd',
		'--accent': '#F59E0B',
		'--link': '#86c5fa',
		'--accent-hover': '#D97706',
		'--accent-dim': '#92610a',
		'--success': '#10B981',
		'--error': '#EF4444',
		'--warning': '#F59E0B',
		'--info': '#3B82F6',
		'--border': '#60636d',
		'--bubble-idle': '#3B82F6',
		'--bubble-processing': '#6366F1',
		'--bubble-executing': '#10B981',
		'--bubble-proposing': '#F59E0B',
		'--bubble-suggesting': '#8B5CF6',
		'--chat-user': '#3B82F6',
		'--chat-assistant': '#F59E0B',
		'--chat-system': '#9a9a9a',
		'--prov-owned': '#66abe5',
		'--prov-owned-bg': '#304b61',
		'--prov-external': '#e68677',
		'--prov-external-bg': '#603d3a',
		'--reliability-high': '#10B981',
		'--reliability-high-bg': '#064e3b',
		'--reliability-medium': '#F59E0B',
		'--reliability-medium-bg': '#78350f',
		'--reliability-low': '#EF4444',
		'--reliability-low-bg': '#7f1d1d'
	},
	light: {
		'--bg-primary': '#fcfcfc',
		'--bg-secondary': '#fdfdfd',
		'--bg-tertiary': '#f3f3f3',
		'--bg-panel': '#ffffff',
		'--bg-input': '#fafafa',
		'--bg-hover': '#e9e9e9',
		'--text-primary': '#191a1f',
		'--text-secondary': '#4c4c4c',
		'--text-muted': '#5c5c5c',
		'--accent': '#F59E0B',
		'--link': '#00579a',
		'--accent-hover': '#B45309',
		'--accent-dim': '#92610a',
		'--success': '#059669',
		'--error': '#DC2626',
		'--warning': '#D97706',
		'--info': '#2563EB',
		'--border': '#d1d1d1',
		'--bubble-idle': '#2563EB',
		'--bubble-processing': '#4F46E5',
		'--bubble-executing': '#059669',
		'--bubble-proposing': '#D97706',
		'--bubble-suggesting': '#7C3AED',
		'--chat-user': '#2563EB',
		'--chat-assistant': '#D97706',
		'--chat-system': '#6e6e6e',
		'--prov-owned': '#0f68a2',
		'--prov-owned-bg': '#faffff',
		'--prov-external': '#ab4235',
		'--prov-external-bg': '#fffcfb',
		'--reliability-high': '#059669',
		'--reliability-high-bg': '#d1fae5',
		'--reliability-medium': '#D97706',
		'--reliability-medium-bg': '#fef3c7',
		'--reliability-low': '#DC2626',
		'--reliability-low-bg': '#fee2e2'
	}
} as const;

export type ThemeName = keyof typeof themes;
