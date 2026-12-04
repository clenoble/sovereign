//! Spec ch. 12, *What the desktop shows, as it says it* (C-SHOW, SH1 to SH9; spec v2.0.169, v0.0.14). Decided by the
//! project owner (2026-11-25), from what she saw on her captures and said in passing during her passes on v0.0.13's
//! release candidate. Written before the code, by another author than the contract's and the code's: whoever
//! implements it makes these pass **without editing this file**; a test that looks wrong is reported on the channel,
//! not worked around.
//!
//! **Seams, signatures by the test author; the bodies are the implementer's:**
//! - `crate::text::take_drawn() -> Vec<crate::text::DrawnText>`, `#[cfg(test)]`: what `crate::text::draw_text` drew
//!   on this thread since the last call, in order. `DrawnText { text: String, rect: vello::kurbo::Rect, lines: usize }`:
//!   the text the layout was shaped from (after the shaper's size cap), its rectangle in the scene's coordinates (the
//!   layout's width and height, moved by the transform), and its number of lines. The tests read it after
//!   `App::build_scene`.
//! - `crate::app::WINDOW_TITLE: &str` (« Sovereign GE »), and
//!   `crate::app::title_with_counters(enabled: bool, fps: f64, cards: usize, links: usize, zoom: f64) -> String`: the
//!   window's title, `WINDOW_TITLE` alone unless `enabled`. The window is created with `WINDOW_TITLE`, and the
//!   per-frame title goes through `title_with_counters` with a development switch as `enabled`.
//!
//! **Readings chosen** (the contract leaves them open; reported with the tests):
//! - « Every UI scale the shell offers » (SH1) is tested at the two the contract's tests name: a 1920×1080 screen at
//!   UI scales 1.0 and 2.0, that is a layout of 1920×1080 and of 960×540. « Its drawn rectangle meets no other text's »:
//!   the two rectangles share an area.
//! - SH2 runs in a child process on a fresh profile (no device preferences): the palette is one per process.
//! - SH3 reads the title through the seam and the two places that set it (`with_title`, `set_title` in `app.rs`).
//! - SH4: « Loading the model… » and « Assistant is thinking… » are matched by their words, with or without the
//!   ellipsis and whatever follows them: the drawn status today reads « Loading the model… the first reply takes a
//!   moment (CPU) », and C-SAY's tests hear « Assistant is thinking » without its ellipsis.
//! - SH5: « the shell's own texts » are the string and character literals of the shell's sources, outside its tests.
//!   The glyph test runs on the machine's own fonts: on Windows it is the contract's case (Segoe UI); on Linux it says
//!   what that system lacks.
//! - SH6: « at its narrowest » is the window's opening width, 1180 logical, at UI scale 2.0 (590 wide), beside the
//!   test layout's 1280; « every item shown » is every notice the status line holds at once (sync stopped, documents
//!   of a deleted thread, documents that could not be read, personal data to review), an unlocked primary persona.
//!   An item is cut when a drawn piece of the bar is not one whole item (split at its « · »). The key hints are
//!   copied from `status_text` (v0.0.13), as other tests copy titles.
//! - SH8: what the assistant receives is the user message the Chat sends (`ChatPanel::submit` returns the text
//!   `dispatch_chat` gets).
//! - SH9: the tree's lines are those of `GuardianEnrollModal::accessibility_tree`: the dialog's name and its labels,
//!   but its keys' sentence (« Enter or Space presses Done, Escape closes. »), which describes the keyboard. Each is a
//!   text the enrolment draws (the texts drawn with it, minus those drawn without it). « The spoken code » is the code
//!   as drawn. The footer is drawn; the contract does not list it among the lines, so it is allowed, not required.

use std::path::PathBuf;
use std::sync::OnceLock;

use accesskit::{Live, NodeId, Role as AkRole, TreeUpdate};
use vello::kurbo::Rect;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::first_run_tests::{launch, profile, shut_runtime, CHILD_VAR, H, W};
use super::{App, WindowContent, WindowKind};
use crate::onboarding::{OnboardingWizard, WizAction, STEP_PASSWORD};
use crate::panels::{GuardianEnrollModal, Role as ChatRole};
use crate::text::DrawnText;

// ======================================================================= shared

fn ensure_test_data_dir() {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        if let Some(d) = std::env::var_os("SOVEREIGN_DATA_DIR") {
            return d.into();
        }
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let d = std::env::temp_dir().join(format!("sov-cshow-tests-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::env::set_var("SOVEREIGN_DATA_DIR", &d);
        d
    });
}

fn done(mut app: App) {
    shut_runtime(&mut app);
    std::mem::forget(app);
}

fn module() -> &'static str {
    module_path!()
}

fn unlocked() -> App {
    ensure_test_data_dir();
    let mut app = App::new();
    app.test_view = Some((W, H));
    app.wizard = None;
    app.locked = false;
    app.windows.clear();
    app
}

/// One frame laid out at `w`×`h`, and what it drew.
fn drawn(app: &mut App, w: f64, h: f64) -> Vec<DrawnText> {
    crate::text::take_drawn();
    app.build_scene(w, h);
    crate::text::take_drawn()
}

fn flat(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn show(d: &[DrawnText]) -> String {
    d.iter()
        .map(|t| format!("  {:?} at ({:.1}, {:.1})-({:.1}, {:.1}), {} line(s)", t.text, t.rect.x0, t.rect.y0, t.rect.x1, t.rect.y1, t.lines))
        .collect::<Vec<_>>()
        .join("\n")
}

fn overlap(a: Rect, b: Rect) -> bool {
    let i = a.intersect(b);
    i.width() > 0.0 && i.height() > 0.0
}

fn tree_now(app: &mut App) -> TreeUpdate {
    app.build_scene(W, H);
    app.build_a11y_tree()
}

fn spoken(up: &TreeUpdate, id: NodeId) -> String {
    crate::a11y_spoken::spoken_name(&up.nodes, id)
}

fn names(up: &TreeUpdate) -> Vec<String> {
    up.nodes.iter().map(|(id, _)| spoken(up, *id)).collect()
}

fn press(app: &mut App, key: Key, text: Option<&str>) {
    app.key_pressed(&key, text, ModifiersState::empty());
}

fn type_text(app: &mut App, s: &str) {
    for c in s.chars() {
        let t = c.to_string();
        press(app, Key::Character(t.as_str().into()), Some(&t));
    }
}

fn chat_mut(app: &mut App) -> &mut crate::panels::ChatPanel {
    let i = app.window_index_of(WindowKind::Chat).expect("the chat is open");
    match &mut app.windows[i].content {
        WindowContent::Chat(c) => c,
        _ => unreachable!(),
    }
}

// ======================================================================= SH1

const STRENGTH_WORDS: [&str; 5] = ["Very weak", "Weak", "Fair", "Strong", "Very strong"];

/// The setup at its password step, both fields holding `password`.
fn password_step(password: &str) -> App {
    ensure_test_data_dir();
    let mut app = App::new();
    app.locked = true;
    app.test_view = Some((W, H));
    let mut w = OnboardingWizard::new("Designation-7".into(), false);
    w.nickname = "Ada".into();
    w.password = "Wz!Cshow-Pass-1x".into();
    w.password_confirm = "Wz!Cshow-Pass-1x".into();
    app.wizard = Some(w);
    while app.wizard.as_ref().unwrap().step < STEP_PASSWORD {
        let from = app.wizard.as_ref().unwrap().step;
        app.handle_wiz_action(WizAction::Next);
        assert_eq!(app.wizard.as_ref().unwrap().step, from + 1, "setup: Next leaves step {from}");
    }
    let w = app.wizard.as_mut().unwrap();
    w.password = password.into();
    w.password_confirm = password.into();
    w.error = None;
    app
}

/// SH1: the strength word's drawn rectangle meets no other text's, the « Confirm password » label included, at UI
/// scales 1.0 and 2.0.
#[test]
fn sh1_the_strength_word_covers_no_other_text_at_two_ui_scales() {
    let mut problems = Vec::new();
    for password in ["Wz!Cshow-Pass-1x", "abc"] {
        for scale in [1.0, 2.0] {
            let mut app = password_step(password);
            app.ui_scale = scale;
            let (w, h) = (1920.0 / scale, 1080.0 / scale);
            let d = drawn(&mut app, w, h);
            assert!(
                d.iter().any(|t| t.text == "Confirm password"),
                "precondition: the « Confirm password » label is drawn at scale {scale}\n{}",
                show(&d)
            );
            let word = d
                .iter()
                .position(|t| STRENGTH_WORDS.contains(&t.text.as_str()))
                .unwrap_or_else(|| panic!("precondition: a strength word is drawn for « {password} » at scale {scale}\n{}", show(&d)));
            for (i, t) in d.iter().enumerate() {
                if i != word && overlap(d[word].rect, t.rect) {
                    problems.push(format!(
                        "scale {scale}, « {password} »: « {} » at {:?} meets « {} » at {:?}",
                        d[word].text, d[word].rect, t.text, t.rect
                    ));
                }
            }
            done(app);
        }
    }
    assert!(problems.is_empty(), "SH1: the strength word covers a text:\n{}", problems.join("\n"));
}

// ======================================================================= SH2

/// SH2: before the setup has saved a theme, the shell draws the theme the default configuration names.
#[test]
fn sh2_a_fresh_install_starts_in_the_theme_of_the_default_configuration() {
    let p = profile();
    launch(module(), "sh2_fresh_install", p.path());
}

fn sh2_fresh_install() {
    let want_name = sovereign_core::config::AppConfig::default().ui.theme;
    let want = crate::theme::palette_for(&want_name);
    let mut app = App::new();
    app.test_view = Some((W, H));
    for _ in 0..2 {
        app.build_scene(W, H);
    }
    let got = crate::theme::pal();
    let pairs = [("base", got.base, want.base), ("panel", got.panel, want.panel), ("text", got.text, want.text)];
    for (entry, g, w) in pairs {
        assert_eq!(
            format!("{:?}", g.to_rgba8()),
            format!("{:?}", w.to_rgba8()),
            "SH2: a fresh install draws the default configuration's theme (« {want_name} »): `{entry}`"
        );
    }
    done(app);
}

// ======================================================================= SH3

/// The text of each `name(` .. its matching `)` in `text`.
fn calls<'a>(text: &'a str, name: &str) -> Vec<(usize, &'a str)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = text[from..].find(name) {
        let start = from + i;
        from = start + name.len();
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
        out.push((text[..start].matches('\n').count() + 1, &text[start..=end]));
    }
    out
}

/// SH3: the window's title is « Sovereign GE », with no counters unless a development switch says so.
#[test]
fn sh3_the_windows_title_is_sovereign_ge_without_counters() {
    assert_eq!(super::WINDOW_TITLE, "Sovereign GE", "SH3: the title");
    assert_eq!(
        super::title_with_counters(false, 70.0, 3, 2, 0.6),
        "Sovereign GE",
        "SH3: without the development switch, no frame rate, card count or zoom"
    );
    let app = without_test_modules(&std::fs::read_to_string(src_dir().join("app.rs")).unwrap());
    let mut problems = Vec::new();
    for (line, call) in calls(&app, ".with_title(") {
        if !call.contains("WINDOW_TITLE") {
            problems.push(format!("app.rs l. {line}: {}", flat(call)));
        }
    }
    let sets = calls(&app, "set_title(");
    for (line, call) in &sets {
        if !call.contains("title_with_counters(") || !call.contains("dev::") {
            problems.push(format!("app.rs l. {line}: {} (not `title_with_counters` behind a development switch)", flat(call)));
        }
    }
    assert!(problems.is_empty(), "SH3: the window's title is set elsewhere than through the seam:\n{}", problems.join("\n"));
}

// ======================================================================= SH4

/// SH4: the Chat opens empty, with no developer's text drawn or in the tree; its placeholder is drawn.
#[test]
fn sh4_the_chat_opens_empty_without_a_developers_text() {
    let mut app = unlocked();
    app.focus_or_toggle(WindowKind::Chat);
    assert!(chat_mut(&mut app).msgs.is_empty(), "SH4: the Chat opens with no message: {:?}", chat_mut(&mut app).msgs.iter().map(|m| &m.text).collect::<Vec<_>>());
    let d = drawn(&mut app, W, H);
    let dev = ["Native chat", "Vello", "parley", "WebView", "orchestrator", "Tauri"];
    let bad: Vec<&DrawnText> = d.iter().filter(|t| dev.iter().any(|w| t.text.contains(w))).collect();
    assert!(bad.is_empty(), "SH4: a developer's text is drawn: {bad:?}");
    assert!(
        d.iter().any(|t| t.text == crate::chat_field::MESSAGE_PLACEHOLDER),
        "SH4: the field's placeholder is drawn\n{}",
        show(&d)
    );
    let up = tree_now(&mut app);
    let said: Vec<String> = names(&up).into_iter().filter(|n| n.starts_with("Assistant:") || dev.iter().any(|w| n.contains(w))).collect();
    assert!(said.is_empty(), "SH4: the tree says a message the Chat should not hold: {said:?}");
    done(app);
}

const LOADING: &str = "Loading the model";
const THINKING: &str = "Assistant is thinking";

fn waiting(loading: bool) -> (App, Vec<DrawnText>, Vec<String>) {
    let mut app = unlocked();
    app.focus_or_toggle(WindowKind::Chat);
    let c = chat_mut(&mut app);
    c.msgs.push(crate::panels::ChatMsg { role: ChatRole::User, text: "What did I write about the garden?".into() });
    c.pending = true;
    c.loading = loading;
    let d = drawn(&mut app, W, H);
    let up = tree_now(&mut app);
    let n = names(&up);
    (app, d, n)
}

/// SH4: while the first reply loads the model, the Chat draws « Loading the model… » and the tree says it, not
/// « Assistant is thinking ».
#[test]
fn sh4_the_tree_says_loading_the_model_when_that_is_drawn() {
    let (app, d, n) = waiting(true);
    assert!(d.iter().any(|t| t.text.starts_with(LOADING)), "SH4: « Loading the model… » is drawn\n{}", show(&d));
    assert!(!d.iter().any(|t| t.text.starts_with(THINKING)), "SH4: only one of the two is drawn\n{}", show(&d));
    assert!(n.iter().any(|s| s.starts_with(LOADING)), "SH4: the tree says « Loading the model… »: {n:#?}");
    assert!(!n.iter().any(|s| s.starts_with(THINKING)), "SH4: the tree does not say « thinking » while the model loads: {n:#?}");
    done(app);
}

/// SH4: once the model is loaded, a reply awaited is « Assistant is thinking… », drawn and in the tree.
#[test]
fn sh4_the_tree_says_assistant_is_thinking_when_that_is_drawn() {
    let (app, d, n) = waiting(false);
    assert!(d.iter().any(|t| t.text.starts_with(THINKING)), "SH4: « Assistant is thinking… » is drawn\n{}", show(&d));
    assert!(!d.iter().any(|t| t.text.starts_with(LOADING)), "SH4: only one of the two is drawn\n{}", show(&d));
    assert!(n.iter().any(|s| s.starts_with(THINKING)), "SH4: the tree says « Assistant is thinking »: {n:#?}");
    assert!(!n.iter().any(|s| s.starts_with(LOADING)), "SH4: the tree does not say « Loading the model » then: {n:#?}");
    done(app);
}

// ======================================================================= SH5

fn src_dir() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// The shell's sources outside its tests: (path, text without its `#[cfg(test)]` items).
fn shell_sources() -> Vec<(String, String)> {
    let root = src_dir();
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

/// `text` without its `#[cfg(test)]` items (the attribute, the attributes after it, and the item to its `;` or its
/// matching brace). Lines are kept as blank lines, so line numbers stay true.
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

/// The characters of `src`'s string and character literals, escapes resolved, with their line. Comments are skipped.
fn literal_chars(src: &str) -> Vec<(usize, char)> {
    literals(src).into_iter().map(|(line, ch, _)| (line, ch)).collect()
}

/// As `literal_chars`, each character also saying whether it is a character literal (`'x'`) rather than a string's.
fn literals(src: &str) -> Vec<(usize, char, bool)> {
    let c: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut line = 1;
    let mut i = 0;
    let ident = |ch: char| ch.is_alphanumeric() || ch == '_';
    // Reads the escape at `c[i] == '\\'`; returns the character it stands for, if any, and the index after it.
    let escape = |i: usize, line: &mut usize| -> (Option<char>, usize) {
        match c.get(i + 1) {
            Some('u') if c.get(i + 2) == Some(&'{') => {
                let mut j = i + 3;
                let mut hex = String::new();
                while j < c.len() && c[j] != '}' {
                    hex.push(c[j]);
                    j += 1;
                }
                (u32::from_str_radix(&hex.replace('_', ""), 16).ok().and_then(char::from_u32), j + 1)
            }
            Some('x') => (None, i + 4),
            Some('\n') => {
                *line += 1;
                let mut j = i + 2;
                while j < c.len() && c[j].is_whitespace() {
                    if c[j] == '\n' {
                        *line += 1;
                    }
                    j += 1;
                }
                (None, j)
            }
            Some(_) => (None, i + 2),
            None => (None, i + 1),
        }
    };
    while i < c.len() {
        let ch = c[i];
        if ch == '\n' {
            line += 1;
            i += 1;
        } else if ch == '/' && c.get(i + 1) == Some(&'/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if ch == '/' && c.get(i + 1) == Some(&'*') {
            let mut depth = 0;
            while i < c.len() {
                if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    if c[i] == '\n' {
                        line += 1;
                    }
                    i += 1;
                }
            }
        } else if ch == 'r' && (i == 0 || !ident(c[i - 1])) && matches!(c.get(i + 1), Some('"') | Some('#')) {
            let mut j = i + 1;
            let mut hashes = 0;
            while c.get(j) == Some(&'#') {
                hashes += 1;
                j += 1;
            }
            if c.get(j) != Some(&'"') {
                i += 1;
                continue;
            }
            j += 1;
            loop {
                if j >= c.len() {
                    break;
                }
                if c[j] == '"' && (0..hashes).all(|k| c.get(j + 1 + k) == Some(&'#')) {
                    j += 1 + hashes;
                    break;
                }
                if c[j] == '\n' {
                    line += 1;
                }
                out.push((line, c[j], false));
                j += 1;
            }
            i = j;
        } else if ch == '"' {
            let mut j = i + 1;
            while j < c.len() && c[j] != '"' {
                if c[j] == '\\' {
                    let (got, next) = escape(j, &mut line);
                    if let Some(g) = got {
                        out.push((line, g, false));
                    }
                    j = next;
                    continue;
                }
                if c[j] == '\n' {
                    line += 1;
                }
                out.push((line, c[j], false));
                j += 1;
            }
            i = j + 1;
        } else if ch == '\'' {
            if c.get(i + 1) == Some(&'\\') {
                let (got, next) = escape(i + 1, &mut line);
                if let Some(g) = got {
                    out.push((line, g, true));
                }
                i = next + 1;
            } else if c.get(i + 2) == Some(&'\'') {
                out.push((line, c[i + 1], true));
                i += 3;
            } else {
                i += 1; // a lifetime
            }
        } else {
            i += 1;
        }
    }
    out
}

/// SH5: ✗, ✓ and ⏱ leave the shell's own lines.
#[test]
fn sh5_no_sign_a_default_font_lacks_in_the_shells_own_texts() {
    let signs = ['\u{2717}', '\u{2713}', '\u{23f1}'];
    let mut found = Vec::new();
    for (file, text) in shell_sources() {
        for (line, ch) in literal_chars(&text) {
            if signs.contains(&ch) {
                found.push(format!("{file} l. {line}: {ch} (U+{:04X})", ch as u32));
            }
        }
    }
    assert!(found.is_empty(), "SH5: words, not signs; the shell's texts still hold:\n{}", found.join("\n"));
}

/// The string methods that take a character to look for, not to show.
const MATCHING: [&str; 20] = [
    ".replace(", ".replacen(", ".trim_matches(", ".trim_start_matches(", ".trim_end_matches(", ".split(",
    ".rsplit(", ".splitn(", ".split_once(", ".rsplit_once(", ".split_terminator(", ".contains(", ".starts_with(",
    ".ends_with(", ".strip_prefix(", ".strip_suffix(", ".find(", ".rfind(", ".matches(", ".match_indices(",
];

/// A character literal on a line that calls one of `MATCHING` is taken as a pattern: it is looked for in a text,
/// not drawn. (A line-wide reading: a character drawn on the same line as such a call would be missed.)
fn only_matched(line: &str) -> bool {
    MATCHING.iter().any(|m| line.contains(m))
}

/// SH5: each character the shell's own texts use is shaped to a glyph of the system's fonts (glyph 0 is « none »).
/// The texts are its string literals, and its character literals but those it only looks for (`only_matched`).
#[test]
fn sh5_each_character_of_the_shells_texts_has_a_glyph() {
    let mut chars: Vec<(char, String)> = Vec::new();
    for (file, text) in shell_sources() {
        let lines: Vec<&str> = text.lines().collect();
        for (line, ch, in_char) in literals(&text) {
            if in_char && only_matched(lines.get(line - 1).copied().unwrap_or("")) {
                continue;
            }
            if !ch.is_ascii() && !ch.is_control() && !chars.iter().any(|(c, _)| *c == ch) {
                chars.push((ch, format!("{file} l. {line}")));
            }
        }
    }
    assert!(chars.iter().any(|(c, _)| *c == '\u{2026}'), "precondition: the scan finds the ellipsis the shell uses");
    let mut shaper = crate::text::TextShaper::new();
    let mut missing = Vec::new();
    for (ch, at) in &chars {
        let layout = shaper.shape(&ch.to_string(), 1000.0, 14.0);
        let mut ids = Vec::new();
        for line in layout.lines() {
            for item in line.items() {
                if let parley::PositionedLayoutItem::GlyphRun(gr) = item {
                    ids.extend(gr.glyphs().map(|g| g.id));
                }
            }
        }
        if ids.is_empty() || ids.contains(&0) {
            missing.push(format!("{ch} (U+{:04X}), first at {at}: glyphs {ids:?}", *ch as u32));
        }
    }
    assert!(missing.is_empty(), "SH5: characters the system's fonts have no glyph for:\n{}", missing.join("\n"));
}

/// The non-ASCII characters of `text` that `shaper` shapes to no glyph (none at all, or glyph 0).
fn without_glyph(shaper: &mut crate::text::TextShaper, text: &str) -> Vec<char> {
    let mut missing = Vec::new();
    for ch in text.chars().filter(|c| !c.is_ascii() && !c.is_control()) {
        let layout = shaper.shape(&ch.to_string(), 1000.0, 14.0);
        let mut ids = Vec::new();
        for line in layout.lines() {
            for item in line.items() {
                if let parley::PositionedLayoutItem::GlyphRun(gr) = item {
                    ids.extend(gr.glyphs().map(|g| g.id));
                }
            }
        }
        if (ids.is_empty() || ids.contains(&0)) && !missing.contains(&ch) {
            missing.push(ch);
        }
    }
    missing
}

/// SH5 reaches the texts Sovereign writes itself and the shell draws (decided 2026-11-26): the line every action
/// and every chat turn ends with, written under the interfaces and drawn in the Chat as it is. Each carries words,
/// not ✗, ✓ or ⏱, each of its characters is shaped to a glyph, and it says its outcome by its first words.
#[test]
fn sh5_the_outcome_lines_the_chat_draws_are_words_with_glyphs() {
    use sovereign_core::interfaces::{ActionOutcome, ChatEnd, ChatOutcome, TraceLink, WriteOutcome, WriteResult};
    let w = |tool: &str, outcome: WriteOutcome| WriteResult { tool: tool.to_string(), outcome };
    let turn = |writes: Vec<WriteResult>, end: ChatEnd| ChatOutcome { writes, end }.summary_line();
    let lines = vec![
        ActionOutcome::Changed { summary: String::new() }.summary_line(),
        ActionOutcome::Changed { summary: "Renamed thread 'Work' to 'Projects'".into() }.summary_line(),
        ActionOutcome::Reported { summary: String::new() }.summary_line(),
        ActionOutcome::Reported { summary: "Model switched".into() }.summary_line(),
        ActionOutcome::NoChange { reason: String::new() }.summary_line(),
        ActionOutcome::NoChange { reason: "the document is already yours".into() }.summary_line(),
        ActionOutcome::Failed { reason: String::new() }.summary_line(),
        ActionOutcome::Failed { reason: "the thread was deleted meanwhile".into() }.summary_line(),
        turn(vec![w("rename_thread", WriteOutcome::Succeeded)], ChatEnd::Completed),
        turn(vec![w("move_document", WriteOutcome::Failed("thread not found".into()))], ChatEnd::Completed),
        turn(vec![w("move_document", WriteOutcome::Declined)], ChatEnd::Completed),
        turn(vec![w("rename_thread", WriteOutcome::NoChange(String::new()))], ChatEnd::Completed),
        turn(vec![w("rename_thread", WriteOutcome::NoChange("already named 'Plans'".into()))], ChatEnd::Completed),
        turn(vec![], ChatEnd::Completed),
        turn(vec![], ChatEnd::GenerationFailed("the model stopped".into())),
        turn(vec![], ChatEnd::StoppedForInjection),
        turn(
            vec![],
            ChatEnd::RoundLimit {
                steps: 8,
                trace: TraceLink::Saved { doc_id: "document:t1".into(), title: "Trace of a turn".into() },
            },
        ),
        turn(vec![], ChatEnd::RoundLimit { steps: 8, trace: TraceLink::NotSaved { reason: "locked".into() } }),
    ];
    let signs = ['\u{2717}', '\u{2713}', '\u{23f1}'];
    let mut shaper = crate::text::TextShaper::new();
    let mut problems = Vec::new();
    for line in &lines {
        for ch in line.chars().filter(|c| signs.contains(c)) {
            problems.push(format!("{line:?}: the sign {ch} (U+{:04X})", ch as u32));
        }
        for ch in without_glyph(&mut shaper, line) {
            problems.push(format!("{line:?}: no glyph for {ch} (U+{:04X})", ch as u32));
        }
    }
    // Each says its outcome by its first words (decided 2026-11-26): a change « Done », as the chat turn's own line.
    let starts = [
        (ActionOutcome::Changed { summary: String::new() }.summary_line(), "Done"),
        (ActionOutcome::Failed { reason: String::new() }.summary_line(), "Not carried out"),
        (ActionOutcome::Failed { reason: "the thread was deleted meanwhile".into() }.summary_line(), "Not carried out: "),
        (turn(vec![w("rename_thread", WriteOutcome::Succeeded)], ChatEnd::Completed), "Done: rename_thread"),
        (turn(vec![w("move_document", WriteOutcome::Failed("gone".into()))], ChatEnd::Completed), "Failed: move_document"),
        (turn(vec![], ChatEnd::GenerationFailed("the model stopped".into())), "Reply failed: the model stopped"),
    ];
    for (line, start) in &starts {
        if !line.starts_with(start) {
            problems.push(format!("{line:?} does not start with {start:?}"));
        }
    }
    let change = ActionOutcome::Changed { summary: "Renamed thread 'Work' to 'Projects'".into() }.summary_line();
    if change != "Done: Renamed thread 'Work' to 'Projects'" {
        problems.push(format!("a change reads « Done: » and its summary: {change:?}"));
    }
    assert!(problems.is_empty(), "SH5: the outcome lines the Chat draws:\n{}", problems.join("\n"));
}

#[test]
fn the_literal_scan_reads_strings_and_escapes_not_comments() {
    let sample = "// a comment ✗\nlet a = \"x \\u{2713} y\";\nlet b = '\\u{23f1}';\nlet c = r#\"⏱\"#;\nfn f<'a>(x: &'a str) {}\nlet d = \"\\\n    é\";\n";
    let got: Vec<char> = literal_chars(sample).into_iter().map(|(_, c)| c).filter(|c| !c.is_ascii()).collect();
    assert_eq!(got, vec!['\u{2713}', '\u{23f1}', '\u{23f1}', 'é']);
    let lines: Vec<usize> = literal_chars(sample).into_iter().filter(|(_, c)| !c.is_ascii()).map(|(l, _)| l).collect();
    assert_eq!(lines, vec![2, 3, 4, 7]);
}

#[test]
fn a_character_only_looked_for_is_not_a_text() {
    let sample = "let a = s.replace(['\u{27e8}', '\u{27e9}'], \"\u{2192}\");\nlet b = t.push('\u{2190}');\n";
    let kept: Vec<char> = literals(sample)
        .into_iter()
        .filter(|(l, _, in_char)| !(*in_char && only_matched(sample.lines().nth(l - 1).unwrap())))
        .map(|(_, c, _)| c)
        .collect();
    assert_eq!(kept, vec!['\u{2192}', '\u{2190}'], "the brackets looked for are left; the replacement and the pushed arrow are kept");
}

// ======================================================================= SH6

/// `status_text`'s key hints, in order (v0.0.13).
const HINTS: [&str; 12] = [
    "c chat",
    "i inbox",
    "m models",
    "p pii",
    "a alerts",
    "v previous values",
    "b browser",
    "d devices",
    "s settings",
    "arrows pan",
    "wheel scroll",
    "ctrl+wheel zoom",
];
const NARROWEST: f64 = 1180.0 / 2.0;

/// An unlocked primary shell whose status line holds every notice at once.
fn every_item() -> App {
    let mut app = unlocked();
    app.persona = Some(sovereign_core::auth::PersonaKind::Primary);
    app.sync_stopped = true;
    app.orphan_count = 2;
    app.unreadable_count = 3;
    app.pii_waiting = 4;
    app
}

fn state_items(app: &App) -> Vec<String> {
    vec![
        "primary".into(),
        format!("{} docs", app.cards.len()),
        format!("{} threads", app.lanes.thread_count()),
        "encrypted".into(),
        format!("zoom {:.0}%", app.cam.zoom * 100.0),
    ]
}

/// SH6: at its narrowest and at the test layout's width, with every item shown, the status bar holds on one line;
/// no item is cut; the hints give way from the last, each whole, then « … »; the state never gives way; the notice's
/// pill is one line, then an ellipsis, and whole while a key hint is drawn.
#[test]
fn sh6_the_status_bar_never_cuts_an_item() {
    let mut problems = Vec::new();
    for w in [W, NARROWEST] {
        let mut app = every_item();
        let notice = app.status_notice().expect("precondition: the status line holds a notice").0;
        let state = state_items(&app);
        let d = drawn(&mut app, w, H);
        let bar_top = H - crate::canvas::STATUS_H - 0.5;
        let bar: Vec<&DrawnText> = d.iter().filter(|t| t.rect.y0 >= bar_top).collect();
        let at = format!("width {w}:\n{}", show(&bar.iter().map(|t| (*t).clone()).collect::<Vec<_>>()));
        for t in &bar {
            if t.lines != 1 {
                problems.push(format!("width {w}: « {} » is drawn on {} lines", t.text, t.lines));
            }
            if t.rect.x0 < 0.0 || t.rect.x1 > w + 0.5 || t.rect.y1 > H + 0.5 {
                problems.push(format!("width {w}: « {} » leaves the bar ({:?})", t.text, t.rect));
            }
        }
        for (i, a) in bar.iter().enumerate() {
            for b in &bar[i + 1..] {
                if overlap(a.rect, b.rect) {
                    problems.push(format!("width {w}: « {} » and « {} » overlap", a.text, b.text));
                }
            }
        }
        // The notice's pill: the notice whole, or its beginning then an ellipsis.
        let is_notice = |t: &str| {
            let head = t.trim_end_matches('\u{2026}').trim_end();
            !head.is_empty() && notice.starts_with(head) && head.len() >= notice.len().min(8)
        };
        let pills: Vec<&&DrawnText> = bar.iter().filter(|t| is_notice(&t.text)).collect();
        let notice_whole = pills.iter().any(|t| t.text == notice);
        if pills.len() != 1 {
            problems.push(format!("width {w}: the notice is drawn once, whole or then « … »; found {}\n{at}", pills.len()));
        } else if !notice_whole && !pills[0].text.ends_with('\u{2026}') {
            problems.push(format!("width {w}: the notice is cut without an ellipsis: « {} »", pills[0].text));
        }
        // The rest: whole items, split at « · ».
        let mut segments = Vec::new();
        let mut ellipsis = false;
        for t in bar.iter().filter(|t| !is_notice(&t.text)) {
            for s in t.text.split('\u{00b7}') {
                let s = s.trim();
                let s = if let Some(head) = s.strip_suffix('\u{2026}') {
                    ellipsis = true;
                    head.trim()
                } else {
                    s
                };
                if !s.is_empty() {
                    segments.push(s.to_string());
                }
            }
        }
        for s in &segments {
            if !state.contains(s) && !HINTS.contains(&s.as_str()) {
                problems.push(format!("width {w}: « {s} » is not one whole item (cut?)"));
            }
        }
        for s in &state {
            if !segments.contains(s) {
                problems.push(format!("width {w}: the state « {s} » gave way\n{at}"));
            }
        }
        let shown: Vec<bool> = HINTS.iter().map(|h| segments.iter().any(|s| s == h)).collect();
        if let Some(first_gone) = shown.iter().position(|s| !s) {
            if shown[first_gone..].iter().any(|s| *s) {
                problems.push(format!("width {w}: the hints do not give way from the last: {shown:?}"));
            }
            if !ellipsis {
                problems.push(format!("width {w}: hints gave way without « … »"));
            }
        }
        if shown.iter().any(|s| *s) && !notice_whole {
            problems.push(format!("width {w}: the notice is shortened while a key hint is still drawn"));
        }
        done(app);
    }
    assert!(problems.is_empty(), "SH6:\n{}", problems.join("\n"));
}

/// SH6: the whole status, hints included, is in the tree in full, as a plain label, not a live one.
#[test]
fn sh6_the_whole_status_is_in_the_tree_as_a_plain_label() {
    let mut app = every_item();
    let notice = app.status_notice().unwrap().0;
    let state = state_items(&app);
    app.build_scene(NARROWEST, H);
    let up = app.build_a11y_tree();
    let holds = |s: &str| state.iter().all(|x| s.contains(x.as_str())) && HINTS.iter().all(|h| s.contains(h));
    let nodes: Vec<(NodeId, String)> = up.nodes.iter().map(|(id, _)| (*id, spoken(&up, *id))).filter(|(_, s)| holds(s)).collect();
    assert!(!nodes.is_empty(), "SH6: a node holds the state and every key hint: {:#?}", names(&up));
    for (id, s) in &nodes {
        let n = up.nodes.iter().find(|(i, _)| i == id).unwrap().1.clone();
        assert_eq!(n.role(), AkRole::Label, "SH6: the status is a plain label: « {s} »");
        assert!(matches!(n.live(), None | Some(Live::Off)), "SH6: the status is not live: « {s} » {:?}", n.live());
    }
    assert!(names(&up).iter().any(|s| s.contains(notice.as_str())), "SH6: the notice is in the tree whole: « {notice} »");
    done(app);
}

// ======================================================================= SH7

/// SH7: a notice draws « Escape or click anywhere to close »; with « Restart sync », « Escape or click elsewhere to
/// close ».
#[test]
fn sh7_a_notices_drawn_hint_names_escape() {
    for (restart, want) in [(false, "Escape or click anywhere to close"), (true, "Escape or click elsewhere to close")] {
        let mut app = unlocked();
        app.set_notice("Saved", "The document was saved.");
        app.notice.as_mut().unwrap().restart = restart;
        let d = drawn(&mut app, W, H);
        assert!(d.iter().any(|t| t.text == want), "SH7: the hint « {want} » is drawn (restart {restart})\n{}", show(&d));
        assert!(!d.iter().any(|t| t.text.contains("dismiss")), "SH7: no « dismiss » hint is drawn\n{}", show(&d));
        done(app);
    }
}

// ======================================================================= SH8

/// SH8: Enter in Search sends the assistant « search » followed by the typed text, in the Chat.
#[test]
fn sh8_enter_in_search_asks_the_assistant_to_search() {
    let mut app = unlocked();
    app.focus_or_toggle(WindowKind::Search);
    app.build_scene(W, H);
    type_text(&mut app, "garden notes");
    press(&mut app, Key::Named(NamedKey::Enter), Some("\r"));
    let msgs: Vec<(ChatRole, String)> = chat_mut(&mut app).msgs.iter().map(|m| (m.role, m.text.clone())).collect();
    let mine: Vec<&String> = msgs.iter().filter(|(r, _)| *r == ChatRole::User).map(|(_, t)| t).collect();
    assert_eq!(mine, vec!["search garden notes"], "SH8: the Chat sends « search » then the typed text");
    done(app);
}

// ======================================================================= SH9

const GUARDIAN_KEYS: &str = "Enter or Space presses Done, Escape closes.";
const GUARDIAN_CODE: &str = "48291-30576";

/// SH9: the enrolment's tree lines are the drawn words: the title, the instruction, the spoken code, the proof's
/// heading and its body; no line the screen does not draw.
#[test]
fn sh9_the_guardian_enrolment_says_what_it_draws_no_more() {
    let mut app = unlocked();
    let before: Vec<String> = drawn(&mut app, W, H).into_iter().map(|t| flat(&t.text)).collect();
    app.guardian_modal = Some(GuardianEnrollModal::new("GUARDIAN-OFFER".into(), GUARDIAN_CODE.into(), 2));
    let with: Vec<String> = drawn(&mut app, W, H).into_iter().map(|t| flat(&t.text)).collect();
    let modal: Vec<&String> = with.iter().filter(|t| !before.contains(t)).collect();
    assert!(modal.len() >= 6, "precondition: the enrolment draws its texts: {modal:#?}");

    let up = app.guardian_modal.as_ref().unwrap().accessibility_tree();
    let mut lines = Vec::new();
    for (id, n) in &up.nodes {
        let s = flat(&spoken(&up, *id));
        match n.role() {
            AkRole::Dialog | AkRole::AlertDialog => lines.push(s),
            AkRole::Label if s != GUARDIAN_KEYS => lines.push(s),
            _ => {}
        }
    }
    let undrawn: Vec<&String> = lines.iter().filter(|l| !modal.contains(l)).collect();
    assert!(undrawn.is_empty(), "SH9: the tree says lines the screen does not draw: {undrawn:#?}\ndrawn: {modal:#?}");
    assert!(lines.len() >= 5, "SH9: the title, the instruction, the code, the proof's heading and body: {lines:#?}");
    assert!(lines.iter().any(|l| l.starts_with("Enroll guardian 2 of 5")), "SH9: the title is a line: {lines:#?}");
    assert!(lines.iter().any(|l| l == GUARDIAN_CODE), "SH9: the spoken code, as drawn, is a line: {lines:#?}");
    done(app);
}

// ======================================================================= the child process

#[test]
#[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    match scenario.as_str() {
        "sh2_fresh_install" => sh2_fresh_install(),
        other => panic!("unknown scenario {other}"),
    }
}
