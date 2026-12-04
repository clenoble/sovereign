//! Spec ch. 12, *The palette* (C-PAL, PL1 to PL10; v0.0.14, spec v2.0.168). Decided by the project owner
//! (2026-11-25; its dark theme made stronger on 2026-11-26), chosen by eye in working sessions; two of its cases by
//! delegation (2026-11-26: the state marks of the light theme take the
//! text colour; every colour comes from the palette or one named table of meaning). Written before the code, by
//! another author than the contract's and the code's: whoever implements it makes these pass **without editing this
//! file**; a test that looks wrong is reported on the channel, not worked around.
//!
//! Drawing needs a GPU, so the colours are checked by contrast and the drawings by reading their source, as
//! `text_on_fill_tests` does. The phone's page (PL9) is held by `frontend/src/lib/theme/colors.pal.test.ts`.
//!
//! **The accent is read from one place** (`ACCENT`): if the project owner changes the orange, one value changes here.
//!
//! **Seams, signature by the test author; the bodies are the implementer's:**
//! - `Palette::dark()` and `Palette::light()` carry two new entries, `card_edge` and `backdrop` (PL1).
//! - `crate::theme::state_mark(p: &Palette) -> Color`: the colour of every mark that shows a state (PL7).
//! - `crate::canvas::lane_band(hue: Option<usize>, lane: usize, p: &Palette) -> Color`: a lane's band as it is
//!   seen (opaque), for the hue `hue` of PL3's table (`None`: the Unfiled lane) on the lane's index `lane` (even or
//!   odd), in `p`'s theme (PL4).
//! - `crate::canvas::card_outline(p: &Palette) -> Option<Color>`: a card's outline under its provenance border,
//!   none in the dark theme (PL5).
//! - `Palette` says its theme to these functions however the implementer likes; the tests only pass
//!   `Palette::dark()` or `Palette::light()`.
//!
//! **Readings chosen** (the contract leaves them open; reported with the tests):
//! - PL2's « every fill it is drawn on » is every fill of the palette as built: PL1's fills, and the builder's
//!   `surface_alt` and `minimap_bg`, which carry text or lie under it; and every band of PL4, for the twelve hues and
//!   the Unfiled grey, even and odd. The builder's `selection_text` on `selection` is held at 4.5:1 (WCAG 1.4.3).
//! - PL7's drawings are found by their functions in the shell's source as they are today: `draw_choice`,
//!   `draw_bubble_step` and `draw_theme_step` (`onboarding.rs`), `draw_deck_fan` (`app.rs`), `draw_bubble_picker`,
//!   `draw_settings` and `draw_inbox` (`panels.rs`). Each calls `state_mark`, and none uses the accent opaque (a
//!   wash, `accent.with_alpha(..)`, stays allowed). In these seven functions the accent drew nothing but marks and
//!   texts today, so any opaque use of it in a stroke or a fill counts; a button filled in the accent added there
//!   later is reported, and the test follows. `draw_choice` is the setup's primary choice, which PL7 gives the same
//!   colour; `draw_deck_fan` holds the lifted card's border. A function renamed or split is reported, and this list
//!   follows.
//! - PL8's open-window mark is in `draw_taskbar`: its outline is not the category accent opaque.
//! - « No text in the accent » reads every call of the shell's three text drawers: `draw_text(..)` and the setup's
//!   `text_at(..)` (the colour is the last argument), and the setup's `button(..)` (its fifth, the label's). The
//!   colour is not the accent (`accent`, `….accent`). A local variable holding the accent under another name is not
//!   seen. Today it finds the contract's six.
//! - PL10's « named table » lives in `theme.rs` with the palette: a colour literal (`Color::from_rgb8(` or
//!   `from_rgba8(` with a number) is allowed in `theme.rs` and in test files only. The lane hues' table, the
//!   Unfiled grey and the meaning table all move there.
//! - The dialogs' outlines in the accent (`same_name.rs`, `log_window.rs`, `orphans_ui.rs`, `trash_ui.rs`, the action
//!   prompt) are not a state: PL7 does not name them, and no test here holds them.

use crate::canvas::{card_outline, hue_color, lane_band, HUE_COUNT, UNFILED_COLOR};
use crate::theme::{state_mark, text_on_fill, Palette};
use vello::peniko::Color;

// ======================================================================= shared

/// The brand orange (PL6), the one place these tests read it.
const ACCENT: &str = "#F59E0B";

fn hex(s: &str) -> Color {
    let s = s.trim_start_matches('#');
    let v = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).unwrap();
    Color::from_rgb8(v(0), v(2), v(4))
}

fn rgb(c: Color) -> (u8, u8, u8) {
    let p = c.to_rgba8();
    (p.r, p.g, p.b)
}

fn show(c: Color) -> String {
    let (r, g, b) = rgb(c);
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn luminance(c: Color) -> f64 {
    let p = c.to_rgba8();
    let lin = |v: u8| {
        let s = v as f64 / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(p.r) + 0.7152 * lin(p.g) + 0.0722 * lin(p.b)
}

fn contrast(a: Color, b: Color) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// `fg` at `alpha` over the opaque `bg`, as the renderer blends in sRGB (TC1's compositing).
fn over(fg: Color, alpha: f64, bg: Color) -> Color {
    let (f, b) = (fg.to_rgba8(), bg.to_rgba8());
    let mix = |x: u8, y: u8| (x as f64 * alpha + y as f64 * (1.0 - alpha)).round() as u8;
    Color::from_rgb8(mix(f.r, b.r), mix(f.g, b.g), mix(f.b, b.b))
}

fn themes() -> [(&'static str, Palette); 2] {
    [("dark", Palette::dark()), ("light", Palette::light())]
}

/// PL1's table: (entry, dark, light).
fn pl1(p_dark: &Palette, p_light: &Palette) -> Vec<(&'static str, Color, Color, &'static str, &'static str)> {
    let a = ACCENT;
    vec![
        ("base", p_dark.base, p_light.base, "#121419", "#fcfcfc"),
        ("lane_even", p_dark.lane_even, p_light.lane_even, "#191c22", "#fcfcfc"),
        ("lane_odd", p_dark.lane_odd, p_light.lane_odd, "#16181e", "#fcfcfc"),
        ("card", p_dark.card, p_light.card, "#304b61", "#faffff"),
        ("card_ext", p_dark.card_ext, p_light.card_ext, "#603d3a", "#fffcfb"),
        ("taskbar", p_dark.taskbar, p_light.taskbar, "#191c22", "#fdfdfd"),
        ("input", p_dark.input, p_light.input, "#14161c", "#fafafa"),
        ("panel", p_dark.panel, p_light.panel, "#1f2129", "#ffffff"),
        ("modal", p_dark.modal, p_light.modal, "#3a3d46", "#ffffff"),
        ("popup", p_dark.popup, p_light.popup, "#3a3d46", "#ffffff"),
        ("header", p_dark.header, p_light.header, "#191c22", "#f3f3f3"),
        ("surface", p_dark.surface, p_light.surface, "#282b33", "#f3f3f3"),
        ("surface_hover", p_dark.surface_hover, p_light.surface_hover, "#353840", "#e9e9e9"),
        ("border", p_dark.border, p_light.border, "#60636d", "#d1d1d1"),
        ("input_border", p_dark.input_border, p_light.input_border, "#9498a2", "#747268"),
        ("text", p_dark.text, p_light.text, "#e6e8eb", "#191a1f"),
        ("text_body", p_dark.text_body, p_light.text_body, "#e2e2e6", "#4c4c4c"),
        ("text_dim", p_dark.text_dim, p_light.text_dim, "#c9c9cd", "#5c5c5c"),
        ("text_faint", p_dark.text_faint, p_light.text_faint, "#b8b8bc", "#676767"),
        ("accent", p_dark.accent, p_light.accent, a, a),
        ("now_line", p_dark.now_line, p_light.now_line, a, "#C97500"),
        ("caret", p_dark.caret, p_light.caret, a, "#C97500"),
        ("owned", p_dark.owned, p_light.owned, "#66abe5", "#0f68a2"),
        ("accent_warm", p_dark.accent_warm, p_light.accent_warm, "#e68677", "#ab4235"),
        ("link", p_dark.link, p_light.link, "#86c5fa", "#00579a"),
        ("pin", p_dark.pin, p_light.pin, "#e8be62", "#a37800"),
        ("card_edge", p_dark.card_edge, p_light.card_edge, "#8d929f", "#c0beb3"),
        ("backdrop", p_dark.backdrop, p_light.backdrop, "#050609", "#202127"),
    ]
}

/// PL3's table, in order.
const HUES: [&str; 12] =
    ["#9f4d48", "#3b793f", "#4966a8", "#985521", "#007d65", "#6e5ba1", "#866300", "#007a87", "#88518c", "#677014", "#01729f", "#994b6c"];
const UNFILED: &str = "#696969";
/// PL4's light bands, hue 1 to 12 then Unfiled.
const LIGHT_EVEN: [&str; 13] = [
    "#ffebe7", "#e5fce4", "#e7f5ff", "#ffeedc", "#dafef3", "#f6f0ff", "#fff3d7", "#d6fdff", "#ffecff", "#f3f8da", "#dcfaff", "#ffeaf6", "#f4f4f4",
];
const LIGHT_ODD: [&str; 13] = [
    "#ffefec", "#eaffea", "#ecf8ff", "#fff2e2", "#e1fff6", "#f9f4ff", "#fff7de", "#deffff", "#fff0ff", "#f7fbe1", "#e2fcff", "#ffeff9", "#f8f8f8",
];

fn hue_choices() -> Vec<Option<usize>> {
    (0..HUE_COUNT).map(Some).chain(std::iter::once(None)).collect()
}

/// Every band of PL4 in `p`'s theme, as built: (what, colour).
fn bands(p: &Palette) -> Vec<(String, Color)> {
    let mut v = Vec::new();
    for h in hue_choices() {
        for lane in [0usize, 1] {
            v.push((format!("band {h:?} lane {lane}"), lane_band(h, lane, p)));
        }
    }
    v
}

/// The fills text is drawn on, in `p` as built (see the header), and the bands.
fn text_fills(p: &Palette) -> Vec<(String, Color)> {
    let mut v: Vec<(String, Color)> = [
        ("base", p.base),
        ("lane_even", p.lane_even),
        ("lane_odd", p.lane_odd),
        ("card", p.card),
        ("card_ext", p.card_ext),
        ("taskbar", p.taskbar),
        ("input", p.input),
        ("panel", p.panel),
        ("modal", p.modal),
        ("popup", p.popup),
        ("header", p.header),
        ("surface", p.surface),
        ("surface_hover", p.surface_hover),
        ("surface_alt", p.surface_alt),
        ("minimap_bg", p.minimap_bg),
    ]
    .into_iter()
    .map(|(n, c)| (n.to_string(), c))
    .collect();
    v.extend(bands(p));
    v
}

// ======================================================================= PL1

/// PL1: the palette's entries take the contract's values, in both themes.
#[test]
fn pl1_the_entries_take_their_values() {
    let (d, l) = (Palette::dark(), Palette::light());
    let mut wrong = Vec::new();
    for (name, dark, light, want_d, want_l) in pl1(&d, &l) {
        if rgb(dark) != rgb(hex(want_d)) {
            wrong.push(format!("dark {name}: {} want {want_d}", show(dark)));
        }
        if rgb(light) != rgb(hex(want_l)) {
            wrong.push(format!("light {name}: {} want {want_l}", show(light)));
        }
    }
    assert!(wrong.is_empty(), "PL1:\n{}", wrong.join("\n"));
}

/// PL1: the light theme's builder entries are neutral grey (no hue).
#[test]
fn pl1_the_builders_entries_are_neutral_grey_in_the_light_theme() {
    let l = Palette::light();
    let mut wrong = Vec::new();
    for (name, c) in [
        ("minimap_bg", l.minimap_bg),
        ("border_soft", l.border_soft),
        ("surface_alt", l.surface_alt),
        ("divider", l.divider),
        ("divider_strong", l.divider_strong),
        ("scrollbar", l.scrollbar),
        ("selection", l.selection),
        ("selection_text", l.selection_text),
        ("scrim", l.scrim),
    ] {
        let (r, g, b) = rgb(c);
        if !(r == g && g == b) {
            wrong.push(format!("{name}: {} has a hue", show(c)));
        }
    }
    assert!(wrong.is_empty(), "PL1, the light theme's builder entries:\n{}", wrong.join("\n"));
}

// ======================================================================= PL2

/// PL2: each text level reaches its floor against every fill it is drawn on, in both themes.
#[test]
fn pl2_each_text_level_reaches_its_floor_on_every_fill() {
    let mut wrong = Vec::new();
    for (theme, p) in themes() {
        for (level, c, floor) in [("text", p.text, 7.0), ("text_body", p.text_body, 7.0), ("text_dim", p.text_dim, 5.5), ("text_faint", p.text_faint, 4.5)] {
            for (fill, f) in text_fills(&p) {
                let r = contrast(c, f);
                if r < floor {
                    wrong.push(format!("{theme}: {level} {} on {fill} {}: {r:.2}:1 < {floor}:1", show(c), show(f)));
                }
            }
        }
        let r = contrast(p.selection_text, p.selection);
        if r < 4.5 {
            wrong.push(format!("{theme}: selection_text on selection: {r:.2}:1 < 4.5:1"));
        }
    }
    assert!(wrong.is_empty(), "PL2:\n{}", wrong.join("\n"));
}

// ======================================================================= PL3

/// PL3: the twelve lane hues in their order, and the Unfiled grey, the same in both themes.
#[test]
fn pl3_the_twelve_hues_in_their_order_and_the_unfiled_grey() {
    assert_eq!(HUE_COUNT, 12);
    let mut wrong = Vec::new();
    for (i, want) in HUES.iter().enumerate() {
        if rgb(hue_color(i)) != rgb(hex(want)) {
            wrong.push(format!("hue {}: {} want {want}", i + 1, show(hue_color(i))));
        }
    }
    if rgb(UNFILED_COLOR) != rgb(hex(UNFILED)) {
        wrong.push(format!("Unfiled: {} want {UNFILED}", show(UNFILED_COLOR)));
    }
    assert!(wrong.is_empty(), "PL3:\n{}", wrong.join("\n"));
}

/// PL3: a lane's label and a contact's avatar take TC1's text colour, white, at 4.5:1 or more on each hue and on
/// the grey.
#[test]
fn pl3_text_on_each_hue_is_white_and_reaches_4_5() {
    let mut wrong = Vec::new();
    for (i, c) in (0..HUE_COUNT).map(|i| (format!("hue {}", i + 1), hue_color(i))).chain(std::iter::once(("Unfiled".to_string(), UNFILED_COLOR))) {
        let t = text_on_fill(c);
        if rgb(t) != (255, 255, 255) {
            wrong.push(format!("{i}: TC1 gives {} on {}, want white", show(t), show(c)));
        }
        let r = contrast(t, c);
        if r < 4.5 {
            wrong.push(format!("{i}: {r:.2}:1 < 4.5:1"));
        }
    }
    assert!(wrong.is_empty(), "PL3:\n{}", wrong.join("\n"));
}

// ======================================================================= PL4

/// PL4, dark: a lane's band is its hue at 0.34 over `lane_even` and `lane_odd`, alternating.
#[test]
fn pl4_dark_bands_are_the_hue_at_0_34_over_the_alternating_lanes() {
    let p = Palette::dark();
    let mut wrong = Vec::new();
    for h in hue_choices() {
        let hue = h.map_or(UNFILED_COLOR, hue_color);
        for (lane, under) in [(0usize, p.lane_even), (1, p.lane_odd), (2, p.lane_even), (3, p.lane_odd)] {
            let want = over(hue, 0.34, under);
            let got = lane_band(h, lane, &p);
            if rgb(got) != rgb(want) {
                wrong.push(format!("hue {h:?} lane {lane}: {} want {}", show(got), show(want)));
            }
        }
    }
    assert!(wrong.is_empty(), "PL4, dark:\n{}", wrong.join("\n"));
}

/// PL4, light: a lane's band is its hue's own light colour, from the table, even and odd.
#[test]
fn pl4_light_bands_are_the_tables_colours() {
    let p = Palette::light();
    let mut wrong = Vec::new();
    for (i, h) in hue_choices().into_iter().enumerate() {
        for (lane, want) in [(0usize, LIGHT_EVEN[i]), (1, LIGHT_ODD[i]), (2, LIGHT_EVEN[i]), (3, LIGHT_ODD[i])] {
            let got = lane_band(h, lane, &p);
            if rgb(got) != rgb(hex(want)) {
                wrong.push(format!("hue {h:?} lane {lane}: {} want {want}", show(got)));
            }
        }
    }
    assert!(wrong.is_empty(), "PL4, light:\n{}", wrong.join("\n"));
}

// ======================================================================= PL5

/// PL5: no outline in the dark theme; `card_edge` in the light theme.
#[test]
fn pl5_a_card_is_outlined_in_card_edge_in_the_light_theme_only() {
    assert_eq!(card_outline(&Palette::dark()).map(show), None, "dark: a card has no outline");
    let l = Palette::light();
    assert_eq!(card_outline(&l).map(show), Some(show(l.card_edge)), "light: a card is outlined in card_edge");
}

// ======================================================================= PL6

/// PL6: one orange in both themes; text on it is TC1's near-black at 8.54:1.
#[test]
fn pl6_one_accent_in_both_themes_and_near_black_text_on_it() {
    for (theme, p) in themes() {
        assert_eq!(show(p.accent), show(hex(ACCENT)), "{theme}: the accent");
        let t = text_on_fill(p.accent);
        let r = contrast(t, p.accent);
        assert!(luminance(t) < 0.05, "{theme}: text on the accent is near-black, got {}", show(t));
        assert!(r >= 8.5, "{theme}: text on the accent at {r:.2}:1");
    }
}

/// PL6: the light theme's "now" line reaches 3:1 against `base` and every band; its caret against the fields' fills.
#[test]
fn pl6_the_light_now_line_and_caret_reach_3_to_1() {
    let p = Palette::light();
    let mut wrong = Vec::new();
    let mut unders: Vec<(String, Color)> = vec![("base".into(), p.base)];
    unders.extend(bands(&p));
    for (n, u) in unders {
        let r = contrast(p.now_line, u);
        if r < 3.0 {
            wrong.push(format!("now line on {n}: {r:.2}:1"));
        }
    }
    for (n, u) in [("input", p.input), ("panel", p.panel), ("modal", p.modal), ("popup", p.popup), ("surface", p.surface)] {
        let r = contrast(p.caret, u);
        if r < 3.0 {
            wrong.push(format!("caret on {n}: {r:.2}:1"));
        }
    }
    assert!(wrong.is_empty(), "PL6, light:\n{}", wrong.join("\n"));
}

// ======================================================================= PL7

/// PL7: one function gives the state marks' colour: the accent in the dark theme, the text colour in the light.
#[test]
fn pl7_the_state_mark_is_the_accent_in_dark_and_the_text_colour_in_light() {
    let (d, l) = (Palette::dark(), Palette::light());
    assert_eq!(show(state_mark(&d)), show(d.accent), "dark: the accent");
    assert_eq!(show(state_mark(&l)), show(l.text), "light: the text colour");
}

/// PL7: the mark reaches 3:1 against every fill it is drawn on, in both themes.
#[test]
fn pl7_the_state_mark_reaches_3_to_1_on_every_fill() {
    let mut wrong = Vec::new();
    for (theme, p) in themes() {
        let m = state_mark(&p);
        let mut fills: Vec<(String, Color)> = [
            ("base", p.base),
            ("panel", p.panel),
            ("modal", p.modal),
            ("popup", p.popup),
            ("header", p.header),
            ("surface", p.surface),
            ("surface_hover", p.surface_hover),
            ("input", p.input),
            ("taskbar", p.taskbar),
            ("card", p.card),
            ("card_ext", p.card_ext),
        ]
        .into_iter()
        .map(|(n, c)| (n.to_string(), c))
        .collect();
        fills.extend(bands(&p));
        for (n, f) in fills {
            let r = contrast(m, f);
            if r < 3.0 {
                wrong.push(format!("{theme}: the mark {} on {n} {}: {r:.2}:1", show(m), show(f)));
            }
        }
    }
    assert!(wrong.is_empty(), "PL7:\n{}", wrong.join("\n"));
}

// ======================================================================= PL8

/// PL8: the setup's card edge against the backdrop and a window's outline against `base` (dark), and the open-window
/// mark's outline against the dock.
#[test]
fn pl8_the_setup_card_edge_and_the_taskbar_mark_reach_3_to_1() {
    let d = Palette::dark();
    let r = contrast(d.card_edge, d.backdrop);
    assert!(r >= 3.0, "dark: card_edge on backdrop at {r:.2}:1");
    let r = contrast(d.border, d.base);
    assert!(r >= 3.0, "dark: a window's outline (border) on base at {r:.2}:1");
    for (theme, p) in themes() {
        let r = contrast(p.text, p.taskbar);
        assert!(r >= 3.0, "{theme}: the open-window mark's outline on the dock at {r:.2}:1");
    }
}

// ======================================================================= the source

/// The shell's source files, but tests: (path, text).
fn shell_sources() -> Vec<(String, String)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
    let mut stack = vec![root.clone()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let name = p.file_name().unwrap().to_string_lossy().to_string();
                if name.ends_with("_tests.rs") || name == "tests.rs" {
                    continue;
                }
                let text = std::fs::read_to_string(&p).unwrap();
                let rel = p.strip_prefix(&root).unwrap().to_string_lossy().to_string();
                out.push((rel, without_test_modules(&text)));
            }
        }
    }
    out.sort();
    out
}

/// `text` without its `#[cfg(test)]` items: the attribute, any attributes after it, and the item, to its `;` or to
/// its matching closing brace. Lines are kept as blank lines, so line numbers stay true.
fn without_test_modules(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i].trim() != "#[cfg(test)]" {
            out.push_str(lines[i]);
            out.push('\n');
            i += 1;
            continue;
        }
        out.push('\n');
        i += 1;
        while i < lines.len() && lines[i].trim_start().starts_with("#[") {
            out.push('\n');
            i += 1;
        }
        let mut depth = 0i32;
        let mut opened = false;
        while i < lines.len() {
            let l = lines[i];
            out.push('\n');
            i += 1;
            for ch in l.chars() {
                match ch {
                    '{' => {
                        depth += 1;
                        opened = true
                    }
                    '}' => depth -= 1,
                    _ => {}
                }
            }
            if (opened && depth <= 0) || (!opened && l.trim_end().ends_with(';')) {
                break;
            }
        }
    }
    out
}

/// The text of each call `name(` .. its matching `)`, with its line number.
fn calls<'a>(text: &'a str, name: &str) -> Vec<(usize, &'a str)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = text[from..].find(name) {
        let start = from + i;
        let before = text[..start].chars().last();
        from = start + name.len();
        let word = name.starts_with(|c: char| c.is_alphanumeric() || c == '_');
        if word && before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
            continue;
        }
        let open = start + name.len() - 1;
        let mut depth = 0i32;
        let mut end = open;
        for (k, ch) in text[open..].char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = open + k;
                        break;
                    }
                }
                _ => {}
            }
        }
        let line = text[..start].matches('\n').count() + 1;
        out.push((line, &text[start..=end]));
    }
    out
}

/// The last top-level argument of a call's text `f(a, b, c)`.
fn last_arg(call: &str) -> String {
    let inner = &call[call.find('(').unwrap() + 1..call.len() - 1];
    let mut depth = 0i32;
    let mut last = 0;
    for (i, ch) in inner.char_indices() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => last = i + 1,
            _ => {}
        }
    }
    inner[last..].trim().trim_end_matches(',').trim().to_string()
}

/// Whether `expr` is the palette's accent, opaque: `accent`, `….accent`, not `on_accent` nor `accent_warm`, and
/// not with an alpha.
fn is_opaque_accent(expr: &str) -> bool {
    let e = expr.trim();
    (e == "accent" || e.ends_with(".accent") || e.ends_with(".accent()")) && !e.contains("with_alpha")
}

/// The body of `fn name` in `text` (from its line to its matching closing brace).
fn fn_body<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let at = text.find(&format!("fn {name}("))?;
    let open = at + text[at..].find('{')?;
    let mut depth = 0i32;
    for (k, ch) in text[open..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&text[at..=open + k]);
                }
            }
            _ => {}
        }
    }
    None
}

fn source(file: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(file);
    without_test_modules(&std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{file}: {e}")))
}

/// PL6: no text is drawn in the accent, in either theme.
#[test]
fn pl6_no_text_is_drawn_in_the_accent() {
    let mut found = Vec::new();
    for (file, text) in shell_sources() {
        // The text's colour: the last argument of `draw_text` and of the setup's `text_at`; the fifth of the
        // setup's `button` (its label's colour, before its fill).
        let mut colours: Vec<(usize, &str, String)> = Vec::new();
        for name in ["draw_text(", "text_at("] {
            colours.extend(calls(&text, name).into_iter().map(|(l, c)| (l, c, last_arg(c))));
        }
        for (l, c) in calls(&text, "button(") {
            let args = split_top(&c[c.find('(').unwrap() + 1..c.len() - 1]);
            if args.len() >= 6 {
                colours.push((l, c, args[4].clone()));
            }
        }
        for (line, call, colour) in colours {
            if is_opaque_accent(&colour) {
                found.push(format!("{file}:{line}: {}", call.split_whitespace().collect::<Vec<_>>().join(" ")));
            }
        }
    }
    assert!(found.is_empty(), "PL6: {} text(s) drawn in the accent:\n{}", found.len(), found.join("\n"));
}

/// The opaque accent's uses in `body`: a stroke's or a fill's colour, or a colour bound to a name.
fn opaque_accent_uses(body: &str) -> Vec<String> {
    let mut v = Vec::new();
    for name in [".stroke(", ".fill("] {
        for (_, call) in calls(body, name) {
            let inner = &call[call.find('(').unwrap() + 1..call.len() - 1];
            let parts = split_top(inner);
            for p in parts {
                if is_opaque_accent(&p) || p.contains("{ pal().accent }") || p.contains("{ accent }") {
                    v.push(call.split_whitespace().collect::<Vec<_>>().join(" "));
                }
            }
        }
    }
    v
}

fn split_top(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    for ch in s.chars() {
        match ch {
            '(' | '[' => {
                depth += 1;
                cur.push(ch)
            }
            ')' | ']' => {
                depth -= 1;
                cur.push(ch)
            }
            ',' if depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear()
            }
            _ => cur.push(ch),
        }
    }
    out.push(cur.trim().to_string());
    out
}

/// PL7: each drawing of a state mark strokes with PL7's function, and none draws the accent opaque.
#[test]
fn pl7_each_state_mark_drawing_takes_the_one_function() {
    let mut wrong = Vec::new();
    for (file, func) in [
        ("onboarding.rs", "draw_choice"),
        ("onboarding.rs", "draw_bubble_step"),
        ("onboarding.rs", "draw_theme_step"),
        ("app.rs", "draw_deck_fan"),
        ("panels.rs", "draw_bubble_picker"),
        ("panels.rs", "draw_settings"),
        ("panels.rs", "draw_inbox"),
    ] {
        let text = source(file);
        let Some(body) = fn_body(&text, func) else {
            wrong.push(format!("{file}: fn {func} not found (renamed or split? report it)"));
            continue;
        };
        if !body.contains("state_mark(") {
            wrong.push(format!("{file} {func}: does not call state_mark"));
        }
        for u in opaque_accent_uses(body) {
            wrong.push(format!("{file} {func}: the accent opaque: {u}"));
        }
    }
    assert!(wrong.is_empty(), "PL7:\n{}", wrong.join("\n"));
}

/// PL8: the taskbar's open-window mark is not outlined in the category accent opaque.
#[test]
fn pl8_the_open_window_mark_is_outlined_in_text() {
    let text = source("app.rs");
    let body = fn_body(&text, "draw_taskbar").expect("fn draw_taskbar");
    let strokes: Vec<String> = calls(body, ".stroke(")
        .into_iter()
        .map(|(_, c)| c.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|c| split_top(&c[c.find('(').unwrap() + 1..c.len() - 1]).iter().any(|p| p.trim().ends_with("accent")))
        .collect();
    assert!(strokes.is_empty(), "PL8: the open-window mark strokes with the accent: {strokes:?}");
}

/// PL4: the bands are drawn by `lane_band`, not as a lane colour at a fixed alpha.
#[test]
fn pl4_the_bands_are_drawn_by_lane_band() {
    let text = source("app.rs");
    assert!(text.contains("lane_band("), "PL4: the canvas draws its bands with lane_band");
    let old: Vec<String> = text.lines().filter(|l| l.contains("lane_color(lane).with_alpha(")).map(|l| l.trim().to_string()).collect();
    assert!(old.is_empty(), "PL4: a band is still a lane colour at a fixed alpha: {old:?}");
}

/// PL10: no colour literal outside `theme.rs` (the palette and the named table of meaning) and the tests.
#[test]
fn pl10_no_colour_literal_outside_the_palette_and_its_named_table() {
    let mut found = Vec::new();
    for (file, text) in shell_sources() {
        if file == "theme.rs" {
            continue;
        }
        for name in ["from_rgb8(", "from_rgba8("] {
            for (line, call) in calls(&text, name) {
                let inner = call[call.find('(').unwrap() + 1..].trim_start();
                if inner.starts_with(|c: char| c.is_ascii_digit()) {
                    found.push(format!("{file}:{line}: {call}"));
                }
            }
        }
    }
    assert!(found.is_empty(), "PL10: {} colour literal(s) outside theme.rs:\n{}", found.len(), found.join("\n"));
}

// ======================================================================= the scans' own check

/// The scans find what they look for: each on a sample of the code as it was before this contract.
#[test]
fn the_scans_find_what_they_look_for() {
    let sample = r#"
fn draw_x(scene: &mut Scene) {
    draw_text(scene, &l, Affine::translate((1.0, 2.0)), accent);
    draw_text(scene, &l, Affine::translate((1.0, 2.0)), pal().accent);
    draw_text(scene, &l, Affine::translate((1.0, 2.0)), crate::theme::text_on_fill(accent));
    scene.stroke(&Stroke::new(1.2), Affine::IDENTITY, if primary { pal().accent } else { pal().border }, None, &rr);
    scene.fill(Fill::NonZero, Affine::IDENTITY, pal().accent.with_alpha(0.16), None, &rr);
    let c = Color::from_rgb8(1, 2, 3);
}
"#;
    let texts: Vec<String> = calls(sample, "draw_text(").into_iter().map(|(_, c)| last_arg(c)).filter(|a| is_opaque_accent(a)).collect();
    assert_eq!(texts, vec!["accent".to_string(), "pal().accent".to_string()]);
    let body = fn_body(sample, "draw_x").unwrap();
    assert_eq!(opaque_accent_uses(body).len(), 1, "the stroke in the accent is found, the wash is not");
    assert_eq!(calls(sample, "from_rgb8(").len(), 1);
    let with_tests = "fn a() {}\n#[cfg(test)]\n#[path = \"x.rs\"]\nmod x;\nfn b() { accent }\n#[cfg(test)]\nmod t {\n    fn c() { accent }\n}\nfn d() {}\n";
    let kept = without_test_modules(with_tests);
    assert!(kept.contains("fn b()") && kept.contains("fn d()") && !kept.contains("fn c()") && !kept.contains("mod x"), "{kept}");
    assert_eq!(kept.lines().count(), with_tests.lines().count(), "line numbers stay true");
}
