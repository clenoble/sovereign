//! Spec ch. 12, *The palette* (C-PAL), **PL11**: text in a colour of meaning reads at 4.5:1, with one value per
//! theme (spec v2.0.175). Decided by the project owner (2026-11-26), after seeing each colour drawn on its fills in
//! both themes. Written before the code, by another author than the contract's and the code's: whoever implements it
//! makes these pass **without editing this file**; a test that looks wrong is reported on the channel, not worked
//! around.
//!
//! As in `cpal_tests`, drawing needs a GPU: the colours are held by their values and their contrast, and the drawings
//! by reading their source.
//!
//! **Seams, signature by the test author; the body is the implementer's:**
//! - `crate::theme::Meaning`, one variant per row of PL11's table:
//!   `Error`, `DangerRow`, `DangerRowUnderPointer`, `Warning`, `Success`, `ChatUser`, `Assistant`, `Reasoning`.
//!   `Assistant` is the row « the assistant's name and pending line; a router in Models ».
//! - `crate::theme::meaning_text(m: Meaning, p: &Palette) -> Color`: that text's colour in `p`'s theme. The tests
//!   pass `Palette::dark()` or `Palette::light()` only.
//! - The inbox's unread pill keeps its name, `crate::theme::meaning::UNREAD`, and takes the brand orange's value; its
//!   count is drawn in `text_on_fill(meaning::UNREAD)` (TC1).
//!
//! **Readings chosen** (the contract leaves them open; reported with the tests):
//! - « Every fill it is drawn on » is the fill each text is drawn on today, as PANDA2's record of the 22 texts lists
//!   it (`doc/plans/v0.0.14-cpal-colours.md`, last section; read on `main` at `2a3ee03a`), taken from the palette as
//!   built: `modal`, `panel`, `popup` and `surface`, and `meaning::DANGER_ROW` under the pointer. The record names the
//!   fill by its palette entry; a text moved onto another fill is reported, and the table below follows.
//! - **No fill under these texts changes under the pointer or the focus** (read in these functions on `2a3ee03a`,
//!   for the Fable maille's question): pairing's Copy button is filled `surface` whatever the pointer, and its focus
//!   is an outline (`focus_outline`); the Chat's and Models' rows take no hover fill; the error and status lines lie
//!   on their card. The hover fills in `draw_inbox`, `draw_devices` and `draw_settings` are under rows no text of
//!   PL11 is drawn on. The assistant's and the reasoning colours are drawn in windows (`panel`), never in a dialog
//!   (`modal`). The one text whose fill changes under the pointer is the menu's destructive row, held in both states.
//! - The drawings are found by their functions, as they are today: `draw_onboarding` (`onboarding.rs`);
//!   `draw_context_menu` (`app.rs`); `draw_auth`, `draw_recovery_wizard`, `draw_comms_form`, `draw_compose_form`,
//!   `draw_pairing_modal`, `draw_guardian_enroll_modal`, `draw_injection_prompt`, `draw_chat`, `draw_models` and
//!   `draw_inbox` (`panels.rs`). Each must call `meaning_text` with its row's variant. In all of them but
//!   `draw_models`, the single-valued names these texts used through v0.0.13 no longer appear: `meaning::ERROR`,
//!   `ERROR_RECOVERY`, `SUCCESS`, `SUCCESS_DONE`, `WARNING`, `CAUTION`, `CHAT_USER`, `CHAT_ASSISTANT` and
//!   `DANGER_ROW_TEXT`. `draw_models` also draws a mark and two button fills in its roles' colours, which PL11 does
//!   not set, so only its call is asked for there. A function renamed or split is reported, and this list follows.
//! - The menu's destructive row has two texts, at rest and under the pointer: `draw_context_menu` calls both
//!   variants.
//! - The labels on their own button fills (Delete, Keep, Forget) keep their values; PL11 says so and nothing here
//!   holds them again (`cpal_tests` and the record measured them).

use crate::theme::{meaning, meaning_text, text_on_fill, Meaning, Palette};
use vello::peniko::Color;

// ======================================================================= shared

fn hex(s: &str) -> Color {
    let s = s.trim_start_matches('#');
    let v = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).unwrap();
    Color::from_rgb8(v(0), v(2), v(4))
}

fn show(c: Color) -> String {
    let p = c.to_rgba8();
    format!("#{:02x}{:02x}{:02x}", p.r, p.g, p.b)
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

fn themes() -> [(&'static str, Palette); 2] {
    [("dark", Palette::dark()), ("light", Palette::light())]
}

/// PL11's table: each row's variant, what it colours, and its value in the light and the dark theme.
const TABLE: [(Meaning, &str, &str, &str); 8] = [
    (Meaning::Error, "every error line (the setup, the login, the recovery)", "#BE5355", "#FA8887"),
    (Meaning::DangerRow, "a card menu's destructive row, at rest", "#A5443B", "#FF99BC"),
    (Meaning::DangerRowUnderPointer, "the same row under the pointer", "#FFF6F5", "#FFF6F5"),
    (Meaning::Warning, "warnings and cautions (the injection prompt's title, the recognition proof)", "#A76617", "#E6A05A"),
    (Meaning::Success, "every success (a status done, « copied », « released »)", "#557656", "#96C896"),
    (Meaning::ChatUser, "the Chat's « You »", "#4E799F", "#82AFD7"),
    (Meaning::Assistant, "the assistant's name and pending line; a router in Models", "#4B805B", "#78AF87"),
    (Meaning::Reasoning, "a reasoning model in Models", "#6972A6", "#96A0D7"),
];

/// Each text in a colour of meaning and the fill it is drawn on (PANDA2's record, the readings above).
fn texts(p: &Palette) -> Vec<(&'static str, Meaning, Color)> {
    vec![
        ("the setup's error line, on the setup's card", Meaning::Error, p.modal),
        ("the login's error line, on its card", Meaning::Error, p.panel),
        ("the recovery's three error lines, on its card", Meaning::Error, p.modal),
        ("the card menu's destructive row, at rest", Meaning::DangerRow, p.popup),
        ("the card menu's destructive row, under the pointer", Meaning::DangerRowUnderPointer, meaning::DANGER_ROW),
        ("the injection prompt's title", Meaning::Warning, p.modal),
        ("the recognition proof's heading (guardian enrolment)", Meaning::Warning, p.modal),
        ("email setup's status, done", Meaning::Success, p.modal),
        ("compose's status, sent", Meaning::Success, p.modal),
        ("pairing's « copied », on the Copy button", Meaning::Success, p.surface),
        ("the recovery's « released »", Meaning::Success, p.modal),
        ("the Chat's « You »", Meaning::ChatUser, p.panel),
        ("the Chat's assistant name and pending line", Meaning::Assistant, p.panel),
        ("Models: a router's meta line", Meaning::Assistant, p.panel),
        ("Models: a reasoning model's meta line", Meaning::Reasoning, p.panel),
    ]
}

// ======================================================================= the values

/// PL11: each row takes its value in each theme.
#[test]
fn pl11_each_colour_of_meaning_takes_its_value_in_each_theme() {
    let mut wrong = Vec::new();
    for (m, what, light, dark) in TABLE {
        for (theme, p, want) in [("light", Palette::light(), light), ("dark", Palette::dark(), dark)] {
            let got = meaning_text(m, &p);
            if show(got) != show(hex(want)) {
                wrong.push(format!("{what}, {theme}: {} (PL11: {want})", show(got)));
            }
        }
    }
    assert!(wrong.is_empty(), "PL11's values:\n{}", wrong.join("\n"));
}

/// PL11: each text in a colour of meaning reads at 4.5:1 on the fill it is drawn on, in each theme.
#[test]
fn pl11_each_text_in_a_colour_of_meaning_reads_at_4_5_on_its_fill() {
    let mut low = Vec::new();
    for (theme, p) in themes() {
        for (what, m, fill) in texts(&p) {
            let r = contrast(meaning_text(m, &p), fill);
            if r < 4.5 {
                low.push(format!(
                    "{what}, {theme}: {} on {} = {r:.2}:1",
                    show(meaning_text(m, &p)),
                    show(fill)
                ));
            }
        }
    }
    assert!(low.is_empty(), "under 4.5:1 (PL11):\n{}", low.join("\n"));
}

/// PL11: the inbox's unread count is drawn on the brand orange, its number in TC1's text, at 4.5:1.
#[test]
fn pl11_the_unread_count_is_on_the_brand_orange_in_tc1s_text() {
    assert_eq!(show(meaning::UNREAD), "#f59e0b", "the unread pill is the brand orange (PL11)");
    let number = text_on_fill(meaning::UNREAD);
    let r = contrast(number, meaning::UNREAD);
    assert!(r >= 4.5, "the count {} on {} = {r:.2}:1", show(number), show(meaning::UNREAD));
}

// ======================================================================= the drawings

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
                        opened = true;
                    }
                    '}' => depth -= 1,
                    _ => {}
                }
            }
            if opened && depth <= 0 {
                break;
            }
            if !opened && l.trim_end().ends_with(';') {
                break;
            }
        }
    }
    out
}

/// The source of `file`, its comments and its test modules left out.
fn source(file: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(file);
    let text = without_test_modules(&std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{file}: {e}")));
    text.lines()
        .map(|l| match l.find("//") {
            Some(at) if !l[..at].contains('"') => &l[..at],
            _ => l,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The body of `fn name(` in `text`, braces matched.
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

/// Whether `body` calls `meaning_text` with `variant` (`Meaning::Error`, …), spaces ignored.
fn calls_meaning(body: &str, variant: &str) -> bool {
    let squashed: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    squashed.contains(&format!("meaning_text(Meaning::{variant},"))
        || squashed.contains(&format!("meaning_text(crate::theme::Meaning::{variant},"))
        || squashed.contains(&format!("meaning_text(theme::Meaning::{variant},"))
}

/// The single-valued names these texts were drawn in through v0.0.13.
const OLD_NAMES: [&str; 9] = [
    "ERROR",
    "ERROR_RECOVERY",
    "SUCCESS",
    "SUCCESS_DONE",
    "WARNING",
    "CAUTION",
    "CHAT_USER",
    "CHAT_ASSISTANT",
    "DANGER_ROW_TEXT",
];

fn old_names_in(body: &str) -> Vec<String> {
    let mut found = Vec::new();
    for name in OLD_NAMES {
        let needle = format!("meaning::{name}");
        let mut from = 0;
        while let Some(at) = body[from..].find(&needle) {
            let end = from + at + needle.len();
            let next = body[end..].chars().next();
            if !next.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                found.push(needle.clone());
                break;
            }
            from = end;
        }
    }
    found
}

/// The drawings of PL11's texts: each function, its file, the variants it calls, and whether the single-valued
/// names must be gone from it.
const DRAWINGS: [(&str, &str, &[&str], bool); 12] = [
    ("onboarding.rs", "draw_onboarding", &["Error"], true),
    ("app.rs", "draw_context_menu", &["DangerRow", "DangerRowUnderPointer"], true),
    ("panels.rs", "draw_auth", &["Error"], true),
    ("panels.rs", "draw_recovery_wizard", &["Error", "Success"], true),
    ("panels.rs", "draw_comms_form", &["Success"], true),
    ("panels.rs", "draw_compose_form", &["Success"], true),
    ("panels.rs", "draw_pairing_modal", &["Success"], true),
    ("panels.rs", "draw_guardian_enroll_modal", &["Warning"], true),
    ("panels.rs", "draw_injection_prompt", &["Warning"], true),
    ("panels.rs", "draw_chat", &["ChatUser", "Assistant"], true),
    ("panels.rs", "draw_models", &["Assistant", "Reasoning"], false),
    ("panels.rs", "draw_inbox", &[], true),
];

/// PL11: each text in a colour of meaning is drawn in its row's colour for the theme shown, through
/// `meaning_text`; the single-valued names are gone from these drawings.
#[test]
fn pl11_each_drawing_takes_its_colour_through_meaning_text() {
    let mut wrong = Vec::new();
    for (file, name, variants, no_old) in DRAWINGS {
        let text = source(file);
        let Some(body) = fn_body(&text, name) else {
            wrong.push(format!("{file}: no `fn {name}(` (renamed or split? report it, and the list follows)"));
            continue;
        };
        for v in variants {
            if !calls_meaning(body, v) {
                wrong.push(format!("{file}, {name}: no `meaning_text(Meaning::{v}, …)`"));
            }
        }
        if no_old {
            for old in old_names_in(body) {
                wrong.push(format!("{file}, {name}: still draws in `{old}`, one value for both themes"));
            }
        }
    }
    assert!(wrong.is_empty(), "PL11's drawings:\n{}", wrong.join("\n"));
}

/// PL11: the inbox's unread count is drawn in TC1's text on its pill, not in white.
#[test]
fn pl11_the_unread_count_is_drawn_in_tc1s_text() {
    let text = source("panels.rs");
    let body = fn_body(&text, "draw_inbox").expect("panels.rs has draw_inbox");
    let squashed: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(squashed.contains("meaning::UNREAD"), "the pill is filled with meaning::UNREAD");
    assert!(
        squashed.contains("text_on_fill(meaning::UNREAD)"),
        "the count is drawn in text_on_fill(meaning::UNREAD) (TC1's text)"
    );
    assert!(!squashed.contains("Color::WHITE"), "the count is no longer white on the pill");
}

/// The scans above find what they look for: a call with spaces and a path, an old name, a name that only begins like
/// one, and a function's body.
#[test]
fn pl11_the_scans_find_what_they_look_for() {
    let src = "fn draw_x(scene: &mut Scene) {\n    let c = meaning_text( Meaning::Error , &pal());\n    \
               let d = crate::theme::meaning::SUCCESS;\n    let e = meaning::ERRORS_SEEN;\n    if a { b() }\n}\n\
               fn after() {}\n";
    let body = fn_body(src, "draw_x").expect("found");
    assert!(body.ends_with("}") && !body.contains("after"), "the body stops at its brace: {body}");
    assert!(calls_meaning(body, "Error"));
    assert!(!calls_meaning(body, "Success"));
    assert_eq!(old_names_in(body), vec!["meaning::SUCCESS".to_string()], "ERRORS_SEEN is not ERROR");
}
