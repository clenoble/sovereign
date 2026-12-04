//! **CM8 — every reading through the one bounded walk, whatever a message's line ends** (spec
//! ch. 13, C-COMMS, CM8, read at v2.0.219):
//!
//! «
//! - A sender cannot exhaust the device. A message's size, its parts' depth and number, and its
//!   decoded size are bounded. A bound reached is said in the message's place, never a crash or a
//!   hang.
//!   - Every reading of a message goes through the one bounded walk: the body, its text, its links,
//!     its attachments, at fetch, at the sweep and at opening. No parser is handed a message or a
//!     part the walk has not bounded, and a header is read the same way by the walk and by any
//!     parser after it.
//!   - Nothing a sender writes can panic or abort, […]. A message that cannot be read within the
//!     bounds is kept, its original whole, and shown in its place as that (CM8's line); the fetch
//!     goes on with the next message and the next folder.
//! - A message that cannot be read safely (the walk reached a bound before it could finish) is
//!   shown as a damaged original is, one more cause. »
//!
//! The first tests of these lines (`cm8_hostile.rs`) wrote every message with CR LF line ends. This
//! file holds the same lines for messages nested past the depth bound whose line ends are written
//! otherwise, as senders and servers write them: LF alone, CR LF, both in one message, and stray CRs
//! among them; the type that opens the nesting is written as an RFC 2047 encoded word, at the top or
//! one level down. Every such message nests past the bound for a reader that reads its header (each
//! is a header the mail parser reads, as a whole message); none may be read past the bound by any
//! reading, and none may stop a reading.
//!
//! **Readings of these tests', not the contract's words** (the implementer may report one as wrong,
//! not edit it):
//! - « Never a crash or a hang »: a reading of any of these messages returns, within 30 s. A stack
//!   overflow aborts the process instead of panicking, so every reading here runs in a child process
//!   (this binary, launched again on one test, with a data directory of its own); the child's death
//!   is the failure.
//! - « Through the one bounded walk », « No parser is handed a message or a part the walk has not
//!   bounded »: nothing past the depth bound is read, by any reading: neither the text, nor a link,
//!   nor an attachment's bytes, nor the ingest's input, nor what the assistant is given holds the
//!   marks written at the bottom of the nesting.
//! - « A bound reached is said in the message's place », « a message that cannot be read safely »:
//!   the walk of each message says a bound reached (`Body::BoundReached`, whichever bound), and the
//!   store keeps it as a message that cannot be read safely (`StoredMessage::unsafe_to_read`).
//! - « Kept, its original whole »: each message is listed by the store, its original as delivered,
//!   byte for byte (its line ends untouched).
//! - « The fetch goes on with the next message and the next folder »: one sync with these messages
//!   among others ends without error, every other message is stored, and a later sync fetches none
//!   of them again.
//! - « At opening »: the readings the inbox makes when a message is opened are the walk, the links,
//!   an attachment's bytes and the sender's name (`message_text`, `links`, `attachment_bytes`,
//!   `sender_name`); each is held on the message's original here. Opening in the shell itself is
//!   held by the shell's tests of the first round.
//!
//! **Seams:** none new. `message_text`, `links`, `attachment_bytes`, `sender_name`,
//! `MailStore::{messages, original, body, sweep_unanalysed}`, `StoredMessage::unsafe_to_read`,
//! `MailSource for MailStore`, as earlier passes named them.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::process::Command;
use std::time::Duration;

use sovereign_comms::mail::{attachment_bytes, links, message_text, sender_name, Body, StoredBody};
use sovereign_comms::mail_for_model::{MailBody, MailSource};

use crate::ingest_hook::*;
use crate::support::*;

// ---------------------------------------------------------------------------------------------
// The messages
// ---------------------------------------------------------------------------------------------

/// Levels of nesting: far past any depth bound (about 60 bytes a level: 3 MB, within the size bound).
const DEEP: usize = 50_000;

const DEEP_TEXT: &str = "DEEPBOTTOMTEXT";
const DEEP_LINK_TEXT: &str = "DEEPBOTTOMLINK";
const DEEP_LINK_ADDRESS: &str = "https://deep-bottom.example/past-the-bound";

fn deep_marks() -> [&'static str; 3] {
    [DEEP_TEXT, DEEP_LINK_TEXT, DEEP_LINK_ADDRESS]
}

/// One way of writing a message's line ends.
struct Ends {
    /// Said in a failing assertion.
    name: &'static str,
    /// The end of every line.
    eol: &'static str,
    /// What ends the header written with an encoded word, from the end of its last line to the
    /// start of the body (its last line's end and the empty line).
    gap: &'static str,
    /// The level whose type is written as an encoded word, with `gap` after it: 0 the top.
    level: usize,
}

const ENDS: [Ends; 7] = [
    Ends { name: "LF alone", eol: "\n", gap: "\n\n", level: 0 },
    Ends { name: "LF alone, a CR between the last line and the empty line", eol: "\n", gap: "\n\r\n\n", level: 0 },
    Ends { name: "CR LF, the header's end written with LF and a CR", eol: "\r\n", gap: "\n\r\n\n", level: 0 },
    Ends { name: "CR LF, the empty line written with LF alone", eol: "\r\n", gap: "\r\n\n", level: 0 },
    Ends { name: "CR LF, two CRs before the empty line", eol: "\r\n", gap: "\r\r\n\n", level: 0 },
    Ends { name: "CR LF, one level down, the header's end written with LF and a CR", eol: "\r\n", gap: "\n\r\n\n", level: 1 },
    Ends { name: "LF alone, one level down, a CR before the empty line", eol: "\n", gap: "\n\r\n\n", level: 1 },
];

/// `DEEP` multiparts nested one in the other, every line ended by `ends.eol`, the level
/// `ends.level` typed by an encoded word (`multipart/mixed; boundary=n<level>` once decoded) and
/// ended by `ends.gap`; an HTML part with the deep marks at the bottom.
fn nested(subject: &str, ends: &Ends) -> Vec<u8> {
    let e = ends.eol;
    let mut out = String::with_capacity(DEEP * 64 + 512);
    out.push_str(&format!(
        "From: A Sender <sender@example.test>{e}To: person@one.test{e}Date: Mon, 23 Nov 2026 10:00:00 +0000{e}\
         MIME-Version: 1.0{e}Subject: {subject}{e}Message-ID: <{}@example.test>{e}",
        subject.replace(' ', "-")
    ));
    let header = |i: usize| -> String {
        if i == ends.level {
            format!("Content-Type: =?utf-8?Q?multipart/mixed;_boundary=3Dn{i}?={}--n{i}{e}", ends.gap)
        } else {
            format!("Content-Type: multipart/mixed; boundary=\"n{i}\"{e}{e}--n{i}{e}")
        }
    };
    for i in 0..DEEP {
        out.push_str(&header(i));
    }
    out.push_str(&format!(
        "Content-Type: text/html; charset=UTF-8{e}{e}<p>{DEEP_TEXT}</p><a href=\"{DEEP_LINK_ADDRESS}\">{DEEP_LINK_TEXT}</a>{e}"
    ));
    for i in (0..DEEP).rev() {
        out.push_str(&format!("{e}--n{i}--{e}"));
    }
    out.into_bytes()
}

/// Every message of `ENDS`, each with its subject.
fn all_ends(tag: &str) -> Vec<(String, &'static str, Vec<u8>)> {
    ENDS.iter()
        .enumerate()
        .map(|(i, ends)| {
            let subject = format!("{tag} ends {i}");
            let raw = nested(&subject, ends);
            (subject, ends.name, raw)
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Bounded, caught
// ---------------------------------------------------------------------------------------------

/// `f` run on a blocking thread, bounded in time: a panic or a hang fails the test with `what`.
async fn read<T: Send + 'static>(what: &str, f: impl FnOnce() -> T + Send + 'static) -> T {
    let task = tokio::task::spawn_blocking(f);
    match tokio::time::timeout(Duration::from_secs(30), task).await {
        Ok(Ok(t)) => t,
        Ok(Err(e)) => panic!("{what}: the reading panicked ({e}); nothing a sender writes can panic (CM8)"),
        Err(_) => panic!("{what}: the reading did not end within 30 s: a bound reached is never a hang (CM8)"),
    }
}

const CHILD_VAR: &str = "CM8_LINE_ENDS_CHILD";

/// Runs `scenario` in a child process (this binary, `child_entry` alone) on a data directory of its
/// own; fails unless it ran and passed. A child that aborts (a stack overflow) fails here.
fn in_a_child(scenario: &str) {
    let exe = std::env::current_exe().expect("the test binary");
    let dir = std::env::temp_dir().join(format!(
        "sov-cm8-line-ends-{}-{}-{scenario}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("the child's data directory");
    let out = Command::new(exe)
        .args(["--exact", "cm8_line_ends::child_entry", "--ignored", "--nocapture", "--test-threads=1"])
        .env(CHILD_VAR, scenario)
        .env("SOVEREIGN_DATA_DIR", &dir)
        .output()
        .expect("the child starts");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let tail = |s: &str| s.chars().rev().take(4000).collect::<Vec<_>>().into_iter().rev().collect::<String>();
    assert!(
        out.status.success() && stdout.contains("1 passed"),
        "`{scenario}` did not end and pass in its own process (status {:?}): nothing a sender writes can panic or abort (CM8).\n\
         --- stdout (tail)\n{}\n--- stderr (tail)\n{}",
        out.status,
        tail(&stdout),
        tail(&stderr)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().expect("a runtime")
}

// ---------------------------------------------------------------------------------------------
// The tests
// ---------------------------------------------------------------------------------------------

#[test]
fn cm8_whatever_its_line_ends_a_message_nested_past_the_bound_is_walked_within_the_bound_and_said_so() {
    in_a_child("walk");
}

#[test]
fn cm8_whatever_its_line_ends_a_message_nested_past_the_bound_gives_no_link_from_past_the_bound() {
    in_a_child("links");
}

#[test]
fn cm8_whatever_its_line_ends_a_message_nested_past_the_bound_gives_no_attachment_from_past_the_bound() {
    in_a_child("attachments");
}

#[test]
fn cm8_whatever_its_line_ends_a_fetch_keeps_such_a_message_as_one_that_cannot_be_read_safely_and_goes_on() {
    in_a_child("fetch");
}

#[test]
fn cm8_whatever_its_line_ends_the_sweep_goes_on_past_such_a_message() {
    in_a_child("sweep");
}

mod scenarios {
    use super::*;

    pub(super) async fn walk() {
        for (subject, name, raw) in all_ends("walk") {
            let what = format!("the walk of a message nested past the bound ({name})");
            let t = read(&what, move || message_text(&raw)).await;
            assert!(
                matches!(t.body, Body::BoundReached(_)),
                "{what}: a bound reached is said in the message's place (CM8), got {:?} for {subject:?}",
                t.body
            );
            if let Body::Text(s) = &t.body {
                for m in deep_marks() {
                    assert!(!s.contains(m), "{what}: the text shown holds {m:?}, written past the depth bound");
                }
            }
        }
        // Opened, the inbox also reads its sender's name: what can be read of its header is read
        // under the usual rules (CM8, CM14), and the reading ends.
        for (_, name, raw) in all_ends("sender") {
            let what = format!("the sender's name of a message nested past the bound ({name})");
            let got = read(&what, move || sender_name(&raw)).await;
            assert_eq!(got.as_deref(), Some("A Sender"), "{what}: read under the usual rules (CM8, CM14)");
        }
    }

    pub(super) async fn links() {
        for (_, name, raw) in all_ends("links") {
            let what = format!("the links of a message nested past the bound ({name})");
            let found = read(&what, move || super::links(&raw)).await;
            for (text, address) in &found {
                for m in deep_marks() {
                    assert!(!text.contains(m) && !address.contains(m), "{what}: a link written past the depth bound was read: {text:?} {address:?}");
                }
            }
        }
    }

    pub(super) async fn attachments() {
        for (_, name, raw) in all_ends("attachments") {
            for place in 0..3 {
                let r = raw.clone();
                let what = format!("attachment {place} of a message nested past the bound ({name})");
                if let Some((_, bytes)) = read(&what, move || attachment_bytes(&r, place)).await {
                    for m in deep_marks() {
                        assert!(!contains(&bytes, m), "{what}: an attachment read past the depth bound holds {m:?}");
                    }
                }
            }
        }
    }

    /// Her first folder: a message, the messages of `ENDS`, a message; her second folder: a message.
    fn deliver_among_others(one: &crate::imap_server::ImapServer) -> Vec<(String, &'static str, Vec<u8>)> {
        let built = all_ends("cm8e");
        one.deliver(USER_ONE, "INBOX", &mail("cm8e before", "cm8e-before@example.test", ago(6)), ago(6));
        for (_, _, raw) in &built {
            one.deliver(USER_ONE, "INBOX", raw, ago(5));
        }
        one.deliver(USER_ONE, "INBOX", &mail("cm8e after", "cm8e-after@example.test", ago(4)), ago(4));
        one.deliver(USER_ONE, "Archive", &mail("cm8e next folder", "cm8e-next@example.test", ago(3)), ago(3));
        built
    }

    fn kept_whole_and_said(store: &sovereign_comms::mail::MailStore, built: &[(String, &'static str, Vec<u8>)]) {
        for m in ["cm8e before", "cm8e after", "cm8e next folder"] {
            assert_eq!(stored_with(store, m).len(), 1, "CM8: the fetch goes on: {m:?} is stored");
        }
        for (subject, name, raw) in built {
            let found: Vec<_> = store.messages().into_iter().filter(|m| store.original(&m.identity).ok().as_deref() == Some(raw.as_slice())).collect();
            assert_eq!(found.len(), 1, "CM8: {subject:?} ({name}) is kept, its original whole, byte for byte");
            assert!(found[0].unsafe_to_read, "CM8: {subject:?} ({name}) is kept as a message that cannot be read safely: its walk reached a bound");
        }
    }

    fn nothing_deep_reaches_the_assistant(store: &sovereign_comms::mail::MailStore) {
        for m in store.search_mail("") {
            let text = match &m.body {
                MailBody::Tokenised(s) | MailBody::NotScanned(s) | MailBody::InPlace(s) => s.clone(),
            };
            for mark in deep_marks() {
                assert!(!text.contains(mark), "CM8, CM11: what the assistant is given holds {mark:?}, written past the depth bound");
            }
        }
    }

    pub(super) async fn fetch() {
        let servers = Servers::start().await;
        let one = &servers.one;
        let built = deliver_among_others(one);
        let device = Device::new("cm8-line-ends-fetch", &servers);
        let persona = device.persona(A, MAIL_KEY_A);
        let hook = FakeIngest::new(&[EMAIL_VALUE]);
        let mut account = ingested(persona.account(one, USER_ONE), hook.clone());
        let r = account.try_sync().await;
        assert!(r.is_ok(), "CM8: a sync with these messages ends, and goes on: {r:?}");
        kept_whole_and_said(&persona.store, &built);
        for c in hook.calls() {
            for mark in deep_marks() {
                assert!(!c.text.contains(mark), "CM8: the ingest was given {mark:?}, written past the depth bound");
            }
        }
        nothing_deep_reaches_the_assistant(&persona.store);

        // A later sync, as at the next unlock: it ends, and fetches none of them again.
        let mark = one.mark();
        let r = account.try_sync().await;
        assert!(r.is_ok(), "CM8: the next sync ends too: {r:?}");
        let again: Vec<_> = one.served_since(mark).into_iter().filter(|s| s.section == "BODY[]").collect();
        assert!(again.is_empty(), "CM8: the next sync fetched {} messages again: the cursor did not move past them", again.len());
    }

    pub(super) async fn sweep() {
        let servers = Servers::start().await;
        let one = &servers.one;
        let built = deliver_among_others(one);
        let device = Device::new("cm8-line-ends-sweep", &servers);
        let persona = device.persona(A, MAIL_KEY_A);
        // Fetched without the ingest (her key absent): what has text is « not scanned ».
        let r = persona.account(one, USER_ONE).try_sync().await;
        assert!(r.is_ok(), "CM8: the sync ends: {r:?}");
        kept_whole_and_said(&persona.store, &built);
        let hook = FakeIngest::new(&[EMAIL_VALUE]);
        let report = persona.store.sweep_unanalysed(&*hook, 100).await;
        assert!(!report.remaining, "setup: one pass covers them: {report:?}");
        for c in hook.calls() {
            for mark in deep_marks() {
                assert!(!c.text.contains(mark), "CM8: the sweep gave the ingest {mark:?}, written past the depth bound");
            }
        }
        for m in ["cm8e before", "cm8e after", "cm8e next folder"] {
            let s = the_stored(&persona.store, m);
            assert!(matches!(persona.store.body(&s.identity), Some(StoredBody::Tokenised(_))), "the sweep goes on: {m:?} is analysed");
        }
        nothing_deep_reaches_the_assistant(&persona.store);
    }
}

/// One scenario, run by its parent test in a child process.
#[test]
#[ignore = "a scenario, run by its parent test in a child process"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    let rt = runtime();
    match scenario.as_str() {
        "walk" => rt.block_on(scenarios::walk()),
        "links" => rt.block_on(scenarios::links()),
        "attachments" => rt.block_on(scenarios::attachments()),
        "fetch" => rt.block_on(scenarios::fetch()),
        "sweep" => rt.block_on(scenarios::sweep()),
        other => panic!("unknown scenario {other}"),
    }
}
