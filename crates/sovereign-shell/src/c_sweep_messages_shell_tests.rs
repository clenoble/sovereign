//! C-SWEEP, the message half, in the native shell (spec ch. 09, *Idle sweep*, SW1 and SW5, as of
//! v2.0.204): what the personal-data window draws for a value found in a message, and where the
//! shell runs the sweep on messages and gives the review its messages.
//!
//! - SW5: « A value found in a message […] is a row of the same window, in the same form as a
//!   document's: its label, its state in words, its line of details, its sources counting the
//!   message as a document is counted, and the same buttons and keys. Its node in the accessibility
//!   tree is named as a document's row is, so a screen reader cannot tell them apart by their form.
//!   Nothing of the message is in the row (not its subject, not its sender), as nothing of a
//!   document's text is. »
//! - SW1: « When it runs: after a login, once the session is open, and after a sync round that
//!   brought content not yet analysed, in bounded batches. »
//!
//! **How the tests read it:**
//! - « in the same form », « named as a document's row is », « counting the message as a document
//!   is counted »: a row whose record is found in one message reads, in the tree, exactly as a row
//!   whose record is found in one document, of the same type and state; a record found in a
//!   document and a message reads as one found in two documents. The words of the count are the
//!   shell's (as built, « in {n} document(s) »); only their sameness is held.
//! - « Nothing of the message »: no word of the message's text, and not the id the record names
//!   it by, is in the tree.
//! - the same buttons: the shell draws its three buttons on every row whatever its record
//!   (`panels::pii_row_buttons` takes the row's rectangle only), and its keys find a row by its
//!   index; read, not tested here.
//! - where it runs and what the review is given, read in the source (the limits of LS(a)'s scans:
//!   names in function bodies, two levels of helpers followed, not that the code runs): the login
//!   runs the sweep on messages (`MailStore::sweep_unanalysed`); the engine the shell builds for a
//!   fetch is given the persona's ingest (`with_mail_ingest`), so that a fetch scans what it brings
//!   and retries what is « not scanned » (CM10), which is the sweep « after a sync round » for mail
//!   (device sync carries no message, CM4); the review her buttons run reaches her messages
//!   (`PiiReview::with_mail`).
//!
//! The seams are named in `sovereign-ai`'s `src/pii/c_sweep_messages_tests.rs` and in
//! `sovereign-comms`'s `tests/mail_engine/lsb_message_sweep.rs`.
//!
//! A child module of `app`: a real, headless `App`, `SOVEREIGN_DATA_DIR` set to a fresh temporary
//! folder before any `App` is made. Nothing drives or captures the desktop.
//!
//! Written before the code by another author than the implementer; whoever implements does not
//! edit this file. A test that looks wrong is reported, not worked around.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use accesskit::Role as AkRole;
use sovereign_ai::pii::review::{ReviewGroup, ReviewRow};
use sovereign_comms::pii_hook::MailIngestHook;
use sovereign_db::schema::{PiiKind, ReviewState, SourceKind};
use sovereign_db::traits::GraphDB;

use super::first_run_tests::read_tree;
use super::{App, WindowKind};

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
        let d = std::env::temp_dir().join(format!("sov-lsb-{}-{nanos}", std::process::id()));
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

const IBAN: &str = "CH93 0076 2011 6238 5295 7";
/// A word of the message's text that names nothing else: the row must not carry it.
const MESSAGE_WORD: &str = "Zorglubian";

// ======================================================================= SW5, the row's form

fn row(id: &str, documents: &[&str]) -> ReviewRow {
    ReviewRow {
        record_id: id.into(),
        state: ReviewState::Unreviewed,
        state_words: "PII suspected - TBC".into(),
        documents: documents.iter().map(|s| s.to_string()).collect(),
    }
}

/// The accessibility line of each row, in order (the type's heading left out).
fn row_lines(groups: Vec<ReviewGroup>) -> Vec<String> {
    let panel = crate::panels::PiiPanel::from_groups(groups);
    panel.a11y_lines().into_iter().filter(|l| l.contains("PII suspected - TBC")).collect()
}

/// SW5: a row whose record is found in a message reads as a row whose record is found in a
/// document; a message counts in its sources as a document does.
#[test]
fn sw5_a_message_row_reads_as_a_document_row() {
    let lines = row_lines(vec![ReviewGroup {
        kind: PiiKind::Iban,
        rows: vec![
            row("pii_record:a", &["document:one"]),
            row("pii_record:b", &["mail:3c3c3c3c"]),
            row("pii_record:c", &["document:one", "document:two"]),
            row("pii_record:d", &["document:one", "mail:3c3c3c3c"]),
        ],
    }]);
    assert_eq!(lines.len(), 4, "four rows: {lines:?}");
    assert_eq!(lines[1], lines[0], "a message's row does not read as a document's");
    assert_eq!(lines[3], lines[2], "a message does not count in the sources as a document does");
    assert_ne!(lines[0], lines[2], "the control: one source and two read otherwise");
    for l in &lines {
        assert!(!l.contains("mail:") && !l.contains("3c3c3c3c"), "the id a record names its message by is in the row: {l:?}");
    }
}

// ======================================================================= SW5, in the tree

/// SW5, end to end in the shell: a value found in a message (the real mail ingest, as a fetch or the
/// sweep runs it) and the same kind of value in an imported document, both suspected. In the open
/// personal-data window, the two rows' nodes in the tree have the same role and the same name, and
/// nothing of the message is in the tree.
#[test]
fn sw5_the_tree_names_a_message_row_as_a_document_row_and_carries_nothing_of_the_message() {
    let mut app = open_shell();
    let store = app.rt.block_on(sovereign_ai::docs_host::testing::encrypted_memory_store("lsb-shell-tree"));
    let key = sovereign_ai::docs_host::testing::account_key();
    let docs = Arc::new(sovereign_ai::docs_host::build_document_service(store.clone(), Some(key.clone()), "t".into()));
    let text = format!("{MESSAGE_WORD} invoice, kindly pay to {IBAN} before the end of the month.");
    let source = app.rt.block_on(async {
        sovereign_ai::pii::mail::RegexMailIngest::new(store.clone(), key.clone())
            .tokenise(&[0x3C; 32], &text)
            .await
            .expect("the message is scanned");
        let page = sovereign_ai::docs_host::new_web_document("A page", "thread:t", "https://bank.example/p", format!("Pay to {IBAN}."));
        sovereign_ai::docs_host::create(&docs, page).await.expect("the document is created");
        let records = store.list_pii_records(None, None, Some(false)).await.unwrap();
        let in_message = records
            .iter()
            .find(|r| r.kind == PiiKind::Iban && r.sources.iter().any(|s| s.source_kind == SourceKind::Message))
            .expect("precondition: the message's IBAN has its record");
        in_message.sources.iter().find(|s| s.source_kind == SourceKind::Message).unwrap().source_id.clone()
    });
    app.db = Some(store.clone() as Arc<dyn GraphDB>);
    app.docs = Some(docs);
    app.account_key = Some(key);
    app.focus_or_toggle(WindowKind::Pii);
    assert!(app.window_index_of(WindowKind::Pii).is_some(), "precondition: the window opens");

    let t = read_tree(&mut app);
    let rows: Vec<(AkRole, String)> = t
        .order
        .iter()
        .filter(|s| s.name().contains("IBAN") && s.name().contains("PII"))
        .map(|s| (s.role, s.name().to_string()))
        .collect();
    assert_eq!(rows.len(), 2, "two IBAN rows in the tree:\n{}", t.dump());
    assert_eq!(rows[0], rows[1], "a message's row is not named as a document's row:\n{}", t.dump());
    assert!(rows[0].1.contains("PII suspected - TBC"), "the rows do not say the value is suspected:\n{}", t.dump());
    for s in t.every_string() {
        assert!(!s.contains(MESSAGE_WORD), "a word of the message is in the tree: {s:?}");
        assert!(!s.contains(&source), "the id the record names its message by is in the tree: {s:?}");
    }
}

// ======================================================================= SW1 and SW5, read in the source

/// The body of the first `fn name(` in `src`, braces matched (strings and comments are not removed:
/// this reads names only).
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

/// The shell's sources these scans read.
const SOURCES: [&str; 3] = [include_str!("app.rs"), include_str!("mail_host.rs"), include_str!("comms.rs")];

/// Whether `name`'s body, or the body of a function it names, or of one that function names (two
/// levels), holds `needle`.
fn reaches(name: &str, needle: &str) -> bool {
    reaches_within(name, needle, 2)
}

fn reaches_within(name: &str, needle: &str, levels: usize) -> bool {
    let Some(body) = SOURCES.iter().find_map(|s| fn_body(s, name)) else { return false };
    if body.contains(needle) {
        return true;
    }
    levels > 0
        && body
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .filter(|w| !w.is_empty() && *w != name && *w != "fn")
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .any(|w| reaches_within(w, needle, levels - 1))
}

/// SW1: the login, once the session is open, runs the sweep on messages.
#[test]
fn sw1_the_login_sweeps_the_messages_not_yet_analysed() {
    assert!(fn_body(include_str!("app.rs"), "unlock_done").is_some(), "precondition: unlock_done");
    assert!(reaches("unlock_done", "sweep_unanalysed"), "the login does not run the sweep on messages");
}

/// SW1, CM10: the engine the shell builds for a fetch, with the persona's store, is given her
/// ingest, so that a fetch scans what it brings and tries again what is « not scanned ».
#[test]
fn sw1_the_fetch_the_shell_builds_scans_what_it_brings() {
    let found = SOURCES.iter().any(|src| {
        let mut from = 0;
        while let Some(at) = src[from..].find("fn ") {
            let start = from + at;
            from = start + 3;
            let name: String = src[start + 3..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            if name.is_empty() || name.ends_with("_tests") {
                continue;
            }
            if let Some(b) = fn_body(&src[start..], &name) {
                if b.contains("with_mail_store") && b.contains("with_mail_ingest") {
                    return true;
                }
            }
        }
        false
    });
    assert!(found, "no function of the shell gives the engine it builds with the store the persona's ingest");
}

/// SW5: the review her buttons run reaches her messages.
#[test]
fn sw5_the_review_her_buttons_run_reaches_her_messages() {
    assert!(fn_body(include_str!("app.rs"), "review_pii").is_some(), "precondition: review_pii");
    assert!(reaches("review_pii", "with_mail"), "the review the window's buttons run is not given her messages");
}
