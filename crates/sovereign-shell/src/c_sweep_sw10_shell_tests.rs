//! SW10 in the native shell (spec ch. 09, v2.0.161; its sentence: Decision made
//! by Claude Fable 5.2 (2026-11-24), based on principles set by the project
//! owner (2026-11-14)): a review gesture that left
//! documents says so in a notice that names the button she pressed, « {n}
//! documents could not be changed. Press « Dismiss » again to try them again. »
//! (one: « 1 document could not be changed. Press « Keep » again to try it
//! again. »), with no title and no value of a document, and a screen reader
//! gets it as the shell's notice (an alert dialog in the tree). Nothing is said
//! when nothing was left.
//!
//! The outcome is given to `App::pii_review_said`, with the state the row's
//! button asked (« Dismiss »: dismissed; « Keep »: confirmed); `review_pii`
//! calls it, which is read in the source here, with that reading's limits. That
//! a document is left by the review itself is held in `sovereign-ai` (its SW10
//! tests). The button is there to press again on a row already in the state it
//! asked: the shell draws its three buttons on every row whatever its state
//! (`panels::pii_row_buttons` takes no state); read, not tested here.
//!
//! A child module of `app`: a real, headless `App`, `SOVEREIGN_DATA_DIR` set
//! to a fresh temporary folder before any `App` is made.
//!
//! Written before the code by the test author of lot F; whoever implements
//! does not edit this file.

use std::path::PathBuf;
use std::sync::OnceLock;

use accesskit::Role as AkRole;
use sovereign_ai::pii::review::ReviewOutcome;
use sovereign_db::schema::ReviewState;

use super::first_run_tests::{notice_text, read_tree};
use super::App;

const TWO_DISMISS: &str = "2 documents could not be changed. Press \u{ab} Dismiss \u{bb} again to try them again.";
const ONE_KEEP: &str = "1 document could not be changed. Press \u{ab} Keep \u{bb} again to try it again.";

fn ensure_test_data_dir() {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        if let Some(d) = std::env::var_os("SOVEREIGN_DATA_DIR") {
            return d.into();
        }
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let d = std::env::temp_dir().join(format!("sov-sw10-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::env::set_var("SOVEREIGN_DATA_DIR", &d);
        d
    });
}

fn open_shell() -> App {
    ensure_test_data_dir();
    let mut app = App::new();
    app.locked = false;
    app
}

fn outcome(rewritten: &[&str], left: &[&str]) -> ReviewOutcome {
    ReviewOutcome {
        rewritten: rewritten.iter().map(|s| s.to_string()).collect(),
        left: left.iter().map(|s| s.to_string()).collect(),
    }
}

/// SW10: « Dismiss » left two documents: the notice says so and names the
/// button; it names no document.
#[test]
fn sw10_the_shell_says_what_a_dismissal_left_and_names_its_button() {
    let mut app = open_shell();
    app.pii_review_said(ReviewState::Dismissed, &outcome(&["document:a"], &["document:b", "document:c"]));
    let said = notice_text(&app).unwrap_or_else(|| panic!("a notice says what was left"));
    assert!(said.contains(TWO_DISMISS), "the sentence, whole: {said:?}");
    for id in ["document:a", "document:b", "document:c"] {
        assert!(!said.contains(id), "no document named: {said:?}");
    }
}

/// SW10: « Keep » (taking a dismissal back) left one document: the singular,
/// and its button.
#[test]
fn sw10_the_shell_says_what_keep_left_in_the_singular() {
    let mut app = open_shell();
    app.pii_review_said(ReviewState::Confirmed, &outcome(&[], &["document:b"]));
    let said = notice_text(&app).unwrap_or_else(|| panic!("a notice says what was left"));
    assert!(said.contains(ONE_KEEP), "the sentence, whole: {said:?}");
}

/// SW10: nothing left: nothing said.
#[test]
fn sw10_the_shell_says_nothing_when_nothing_was_left() {
    let mut app = open_shell();
    app.pii_review_said(ReviewState::Dismissed, &outcome(&["document:a"], &[]));
    assert!(notice_text(&app).is_none(), "no notice: {:?}", notice_text(&app));
}

/// SW10, accessible from the start: the sentence reaches the accessibility
/// tree as the shell's notice, an alert dialog.
#[test]
fn sw10_a_screen_reader_gets_it_as_the_shells_notice() {
    let mut app = open_shell();
    app.pii_review_said(ReviewState::Dismissed, &outcome(&[], &["document:b", "document:c"]));
    let t = read_tree(&mut app);
    assert!(
        !t.names_with_role(AkRole::AlertDialog).is_empty(),
        "an alert dialog in the tree:\n{}",
        t.dump()
    );
    assert!(t.every_string().iter().any(|s| s.contains(TWO_DISMISS)), "the sentence is in the tree:\n{}", t.dump());
}

/// The body of the first `fn name(` in `src`, braces matched.
fn fn_body<'a>(src: &'a str, name: &str) -> Option<&'a str> {
    let at = src.find(&format!("fn {name}("))?;
    let open = at + src[at..].find('{')?;
    let mut depth = 0usize;
    for (i, c) in src[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&src[open..open + i + 1]);
                }
            }
            _ => {}
        }
    }
    None
}

/// SW10, read in the source: the row's buttons go through `review_pii`, which
/// says the gesture's outcome by `pii_review_said`. Its limits: it reads the
/// names the body holds, not that the code runs.
#[test]
fn sw10_review_pii_says_the_outcome() {
    let app_rs = include_str!("app.rs");
    let body = fn_body(app_rs, "review_pii").expect("review_pii");
    assert!(body.contains("pii_review_said"), "review_pii says what its gesture left");
}
