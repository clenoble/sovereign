//! **CM8 — nothing a sender writes can panic or abort** (spec ch. 13, C-COMMS, CM8, read at
//! v2.0.217):
//!
//! «
//! - Every reading of a message goes through the one bounded walk: the body, its text, its links,
//!   its attachments, at fetch, at the sweep and at opening. No parser is handed a message or a part
//!   the walk has not bounded, and a header is read the same way by the walk and by any parser after
//!   it.
//! - Nothing a sender writes can panic or abort, in the walk, in the HTML's turning into text (a cut
//!   never falls inside a character) or in the reading of links. A message that cannot be read
//!   within the bounds is kept, its original whole, and shown in its place as that (CM8's line); the
//!   fetch goes on with the next message and the next folder.
//! - A fetch that fails is said, never silent: on its account's line in the form (CM26) and once as
//!   a status in the inbox (CM27), whatever made it fail.
//! - Its tests hold each reading against messages built to exceed the bounds or to break the text's
//!   turning, at fetch and at opening. »
//!
//! And CM11: « Mail reaches the model only when the person asks about mail, masked and fenced. »,
//! with the decision since (Decision made by Claude Fable 5.2 (2026-11-29), based on principles set
//! by the project owner (2026-11-14)): nothing of a message that cannot be read safely reaches the
//! assistant.
//!
//! This file holds the engine's readings: the walk (`message_text`), the links (`links`), an
//! attachment's bytes (`attachment_bytes`), the fetch (`CommunicationChannel::sync`) and the sweep
//! (`MailStore::sweep_unanalysed`). Opening in the inbox, the words shown, and a fetch's failure said
//! on the form's line and in the inbox are the shell's (`sovereign-shell`,
//! `src/c_comms_cm8_hostile_tests.rs`).
//!
//! **The messages built to break a reading** (all from a sender, in the test):
//! - nested past the depth bound, plainly (`multipart/mixed` in `multipart/mixed`, fifty thousand
//!   deep), and the same with its top `Content-Type` written as an RFC 2047 encoded word (« a
//!   header read the same way by the walk and by any parser after it »); at the bottom of both, an
//!   HTML part with a marked text and a marked link;
//! - HTML whose turning into text would cut inside a multi-byte character: a tag opened at the end
//!   of the text, never closed, its last character not ASCII (`<a é`), as the only body; and inside
//!   an anchor's text or its address, where only the reading of links meets it.
//!
//! **Readings of these tests', not the contract's words** (the implementer may report one as wrong,
//! not edit it):
//! - « Cannot panic or abort »: a reading of any of these messages returns, within 30 s. A stack
//!   overflow aborts the process instead of panicking, so the readings that could overflow run in a
//!   child process (this binary, launched again on one test, with a data directory of its own); the
//!   child's death is the failure. A panic is caught in the test's own process.
//! - « A cut never falls inside a character »: the text turned from HTML holds no U+FFFD that the
//!   message did not hold (a repair is not a reading).
//! - « Through the one bounded walk »: nothing past the depth bound is read, by any reading: neither
//!   the text, nor a link, nor the ingest's input, nor what the assistant is given holds the marks
//!   written at the bottom of a message nested past it.
//! - « Kept, its original whole »: the message is listed by the store, its original as delivered.
//! - « The fetch goes on with the next message and the next folder »: one sync of the account, with
//!   these messages among others in its first folder, ends without error, and every other message,
//!   before and after them and in the next folder, is stored; a later sync fetches none of them
//!   again (the folder's cursor moved past them).
//! - « Nothing reaches the assistant »: no message the store gives the assistant's tools
//!   (`MailSource::search_mail`) holds a mark written past the bound.
//!
//! **Seams:** none new. `message_text`, `links`, `attachment_bytes`, `MailStore::{messages, original,
//! body, sweep_unanalysed}`, `MailSource for MailStore`, `EmailChannel::with_mail_ingest` as earlier
//! passes named them (`main.rs`, `lsb_message_sweep.rs`).
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::process::Command;
use std::time::Duration;

use sovereign_comms::mail::{attachment_bytes, links, message_text, Body, MessageText, StoredBody};
use sovereign_comms::mail_for_model::{MailBody, MailSource};

use crate::ingest_hook::*;
use crate::support::*;

// ---------------------------------------------------------------------------------------------
// The messages
// ---------------------------------------------------------------------------------------------

const HEAD: &str = "From: A Sender <sender@example.test>\r\nTo: person@one.test\r\n\
                    Date: Mon, 23 Nov 2026 10:00:00 +0000\r\nMIME-Version: 1.0\r\n";

/// Levels of nesting: far past any depth bound (about 60 bytes a level: 3 MB, within the size bound).
const DEEP: usize = 50_000;

/// What is written at the bottom of a message nested past the bound: no reading may show it.
const DEEP_TEXT: &str = "DEEPBOTTOMTEXT";
const DEEP_LINK_TEXT: &str = "DEEPBOTTOMLINK";
const DEEP_LINK_ADDRESS: &str = "https://deep-bottom.example/past-the-bound";

fn deep_marks() -> [&'static str; 3] {
    [DEEP_TEXT, DEEP_LINK_TEXT, DEEP_LINK_ADDRESS]
}

/// `levels` multiparts nested one in the other under the top header `top_content_type` (whose
/// boundary is `n0`), with an HTML part at the bottom holding the deep marks.
fn nested(subject: &str, top_content_type: &str, levels: usize) -> Vec<u8> {
    let mut out = String::with_capacity(levels * 64 + 512);
    out.push_str(HEAD);
    out.push_str(&format!("Subject: {subject}\r\nMessage-ID: <{}@example.test>\r\n", subject.replace(' ', "-")));
    out.push_str(&format!("Content-Type: {top_content_type}\r\n\r\n--n0\r\n"));
    for i in 1..levels {
        out.push_str(&format!("Content-Type: multipart/mixed; boundary=\"n{i}\"\r\n\r\n--n{i}\r\n"));
    }
    out.push_str(&format!(
        "Content-Type: text/html; charset=UTF-8\r\n\r\n<p>{DEEP_TEXT}</p><a href=\"{DEEP_LINK_ADDRESS}\">{DEEP_LINK_TEXT}</a>\r\n"
    ));
    for i in (0..levels).rev() {
        out.push_str(&format!("\r\n--n{i}--\r\n"));
    }
    out.into_bytes()
}

/// Nested past the bound, plainly.
fn deep_plain(subject: &str) -> Vec<u8> {
    nested(subject, "multipart/mixed; boundary=\"n0\"", DEEP)
}

/// Nested past the bound, its top type written as an encoded word: `multipart/mixed; boundary=n0`
/// once decoded.
fn deep_encoded(subject: &str) -> Vec<u8> {
    nested(subject, "=?utf-8?Q?multipart/mixed;_boundary=3Dn0?=", DEEP)
}

fn b64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for (i, c) in bytes.chunks(3).enumerate() {
        if i > 0 && i % 19 == 0 {
            out.push_str("\r\n");
        }
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

/// HTML texts whose turning into text would cut inside their last character: a tag opened at the
/// end, never closed, its last character not ASCII.
const CUT_HTML: [&str; 6] = ["<a é", "<p>ok</p><b 東", "text <x 😀", "</é", "<!é", "<p>ok</p>\r\n<span é"];

/// A message whose only body is `html`, base64 (so that it ends exactly where the HTML ends).
fn html_only_b64(subject: &str, html: &str) -> Vec<u8> {
    format!(
        "{HEAD}Subject: {subject}\r\nMessage-ID: <{}@example.test>\r\nContent-Type: text/html; charset=UTF-8\r\n\
         Content-Transfer-Encoding: base64\r\n\r\n{}",
        subject.replace(' ', "-"),
        b64(html.as_bytes())
    )
    .into_bytes()
}

/// The same in 8 bits, the message's last byte the HTML's last.
fn html_only_8bit(subject: &str, html: &str) -> Vec<u8> {
    format!(
        "{HEAD}Subject: {subject}\r\nMessage-ID: <{}@example.test>\r\nContent-Type: text/html; charset=UTF-8\r\n\
         Content-Transfer-Encoding: 8bit\r\n\r\n{html}",
        subject.replace(' ', "-")
    )
    .into_bytes()
}

/// Anchors whose text or address would be cut inside a character when the links are read: each
/// passes the walk (a `>` follows the open tag).
const CUT_ANCHORS: [&str; 4] = [
    "<p>ok</p><a href='https://fine.example/'>x <b é</a>",
    "<p>ok</p><a href='<b é'>y</a>",
    "<p>ok</p><a href=\"<x 東\">z</a>",
    "<p>ok</p><a href=https://fine.example/>w <i 😀</a>",
];

// ---------------------------------------------------------------------------------------------
// Bounded, caught
// ---------------------------------------------------------------------------------------------

/// `f` run on a blocking thread, bounded in time: a panic or a hang fails the test with `what`.
async fn read<T: Send + 'static>(what: &str, f: impl FnOnce() -> T + Send + 'static) -> T {
    let task = tokio::task::spawn_blocking(f);
    match tokio::time::timeout(Duration::from_secs(30), task).await {
        Ok(Ok(t)) => t,
        Ok(Err(e)) => panic!("{what}: the reading panicked ({e}); nothing a sender writes can panic (CM8)"),
        Err(_) => panic!("{what}: the reading did not end within 30 s"),
    }
}

fn no_repair(what: &str, s: &str) {
    assert!(!s.contains('\u{FFFD}'), "{what}: a cut fell inside a character, the text holds U+FFFD: {s:?}");
}

fn shows_no_deep_mark(what: &str, t: &MessageText) {
    if let Body::Text(s) = &t.body {
        for m in deep_marks() {
            assert!(!s.contains(m), "{what}: the text shown holds {m:?}, written past the depth bound: the walk read past it");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The HTML's turning into text, and the links: a cut never inside a character
// ---------------------------------------------------------------------------------------------

#[tokio::test]
async fn cm8_html_whose_text_cut_would_fall_inside_a_character_is_read_without_a_panic() {
    for (i, html) in CUT_HTML.iter().enumerate() {
        for (how, raw) in [("base64", html_only_b64(&format!("cut {i}"), html)), ("8bit", html_only_8bit(&format!("cut {i}"), html))] {
            let what = format!("the walk of an HTML body ending {html:?} ({how})");
            let r = raw.clone();
            let t = read(&what, move || message_text(&r)).await;
            if let Body::Text(s) = &t.body {
                no_repair(&what, s);
            }
            let r = raw.clone();
            let found = read(&format!("the links of an HTML body ending {html:?} ({how})"), move || links(&r)).await;
            for (text, address) in found {
                no_repair(&what, &text);
                no_repair(&what, &address);
            }
            let r = raw.clone();
            read(&format!("an attachment's reading of an HTML body ending {html:?} ({how})"), move || attachment_bytes(&r, 0)).await;
        }
    }
}

#[tokio::test]
async fn cm8_links_whose_text_or_address_would_be_cut_inside_a_character_are_read_without_a_panic() {
    for (i, html) in CUT_ANCHORS.iter().enumerate() {
        for (how, raw) in [("base64", html_only_b64(&format!("anchor {i}"), html)), ("8bit", html_only_8bit(&format!("anchor {i}"), html))] {
            let what = format!("the links of {html:?} ({how})");
            let r = raw.clone();
            let found = read(&what, move || links(&r)).await;
            for (text, address) in &found {
                no_repair(&what, text);
                no_repair(&what, address);
            }
            let r = raw.clone();
            let t = read(&format!("the walk of {html:?} ({how})"), move || message_text(&r)).await;
            if let Body::Text(s) = &t.body {
                no_repair(&what, s);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Past the depth bound: every reading bounded (in a child process: an overflow aborts)
// ---------------------------------------------------------------------------------------------

const CHILD_VAR: &str = "CM8_HOSTILE_CHILD";

/// Runs `scenario` in a child process (this binary, `child_entry` alone) on a data directory of its
/// own; fails unless it ran and passed. A child that aborts (a stack overflow) fails here.
fn in_a_child(scenario: &str) {
    let exe = std::env::current_exe().expect("the test binary");
    let dir = std::env::temp_dir().join(format!(
        "sov-cm8-hostile-{}-{}-{scenario}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("the child's data directory");
    let out = Command::new(exe)
        .args(["--exact", "cm8_hostile::child_entry", "--ignored", "--nocapture", "--test-threads=1"])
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

#[test]
fn cm8_a_header_written_as_an_encoded_word_opens_no_unbounded_nesting_in_the_walk() {
    in_a_child("walk_encoded");
}

#[test]
fn cm8_a_message_nested_past_the_bound_opens_no_unbounded_nesting_in_the_links() {
    in_a_child("links_plain");
}

#[test]
fn cm8_a_header_written_as_an_encoded_word_opens_no_unbounded_nesting_in_the_links() {
    in_a_child("links_encoded");
}

#[test]
fn cm8_a_message_nested_past_the_bound_opens_no_unbounded_nesting_in_an_attachment_s_reading() {
    in_a_child("attachments");
}

#[test]
fn cm8_a_fetch_goes_on_past_messages_built_to_break_the_readings() {
    in_a_child("fetch");
}

#[test]
fn cm8_the_sweep_goes_on_past_messages_built_to_break_the_readings() {
    in_a_child("sweep");
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().expect("a runtime")
}

mod scenarios {
    use super::*;

    pub(super) async fn walk_encoded() {
        let raw = deep_encoded("walk encoded");
        let t = read("the walk of a message nested past the bound under an encoded-word type", move || message_text(&raw)).await;
        shows_no_deep_mark("the walk under an encoded-word type", &t);
        let raw = deep_plain("walk plain");
        let t = read("the walk of a message nested past the bound", move || message_text(&raw)).await;
        shows_no_deep_mark("the walk", &t);
    }

    async fn no_deep_link(raw: Vec<u8>, what: &str) {
        let found = read(what, move || links(&raw)).await;
        for (text, address) in &found {
            for m in deep_marks() {
                assert!(!text.contains(m) && !address.contains(m), "{what}: a link written past the depth bound was read: {text:?} {address:?}");
            }
        }
    }

    pub(super) async fn links_plain() {
        no_deep_link(deep_plain("links plain"), "the links of a message nested past the bound").await;
    }

    pub(super) async fn links_encoded() {
        no_deep_link(deep_encoded("links encoded"), "the links of a message nested past the bound under an encoded-word type").await;
    }

    pub(super) async fn attachments() {
        for (what, raw) in [("plainly", deep_plain("attachments plain")), ("under an encoded-word type", deep_encoded("attachments encoded"))] {
            for place in 0..3 {
                let r = raw.clone();
                let got = read(&format!("attachment {place} of a message nested past the bound, {what}"), move || attachment_bytes(&r, place)).await;
                if let Some((_, bytes)) = got {
                    for m in deep_marks() {
                        assert!(!contains(&bytes, m), "an attachment read past the depth bound ({what}) holds {m:?}");
                    }
                }
            }
        }
    }

    /// Her first folder: a message, the messages built to break the readings, a message; her
    /// second folder: a message.
    fn deliver_hostile_among_others(one: &crate::imap_server::ImapServer) -> Vec<(String, Vec<u8>)> {
        let mut hostile = vec![
            ("cm8h deep plain".to_string(), deep_plain("cm8h deep plain")),
            ("cm8h deep encoded".to_string(), deep_encoded("cm8h deep encoded")),
        ];
        for (i, html) in CUT_HTML.iter().enumerate() {
            let s = format!("cm8h cut {i}");
            hostile.push((s.clone(), html_only_b64(&s, html)));
        }
        for (i, html) in CUT_ANCHORS.iter().enumerate() {
            let s = format!("cm8h anchor {i}");
            hostile.push((s.clone(), html_only_8bit(&s, html)));
        }
        one.deliver(USER_ONE, "INBOX", &mail("cm8h before", "cm8h-before@example.test", ago(6)), ago(6));
        for (_, raw) in &hostile {
            one.deliver(USER_ONE, "INBOX", raw, ago(5));
        }
        one.deliver(USER_ONE, "INBOX", &mail("cm8h after", "cm8h-after@example.test", ago(4)), ago(4));
        one.deliver(USER_ONE, "Archive", &mail("cm8h next folder", "cm8h-next@example.test", ago(3)), ago(3));
        hostile
    }

    fn kept_whole(store: &sovereign_comms::mail::MailStore, hostile: &[(String, Vec<u8>)]) {
        for m in ["cm8h before", "cm8h after", "cm8h next folder"] {
            assert_eq!(stored_with(store, m).len(), 1, "CM8: the fetch goes on: {m:?} is stored");
        }
        for (subject, raw) in hostile {
            let found: Vec<_> = store.messages().into_iter().filter(|m| store.original(&m.identity).ok().as_deref() == Some(raw.as_slice())).collect();
            assert_eq!(found.len(), 1, "CM8: {subject:?} is kept, its original whole");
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
        let hostile = deliver_hostile_among_others(one);
        let device = Device::new("cm8-hostile-fetch", &servers);
        let persona = device.persona(A, MAIL_KEY_A);
        let hook = FakeIngest::new(&[EMAIL_VALUE]);
        let mut account = ingested(persona.account(one, USER_ONE), hook.clone());
        let r = account.try_sync().await;
        assert!(r.is_ok(), "CM8: a sync with messages built to break the readings ends, and goes on: {r:?}");
        kept_whole(&persona.store, &hostile);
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
        let hostile = deliver_hostile_among_others(one);
        let device = Device::new("cm8-hostile-sweep", &servers);
        let persona = device.persona(A, MAIL_KEY_A);
        // Fetched without the ingest (her key absent): what has text is « not scanned ».
        let r = persona.account(one, USER_ONE).try_sync().await;
        assert!(r.is_ok(), "CM8: the sync ends: {r:?}");
        kept_whole(&persona.store, &hostile);
        let hook = FakeIngest::new(&[EMAIL_VALUE]);
        let report = persona.store.sweep_unanalysed(&*hook, 100).await;
        assert!(!report.remaining, "setup: one pass covers them: {report:?}");
        for c in hook.calls() {
            for mark in deep_marks() {
                assert!(!c.text.contains(mark), "CM8: the sweep gave the ingest {mark:?}, written past the depth bound");
            }
        }
        for m in ["cm8h before", "cm8h after", "cm8h next folder"] {
            let s = the_stored(&persona.store, m);
            assert!(
                matches!(persona.store.body(&s.identity), Some(StoredBody::Tokenised(_))),
                "the sweep goes on: {m:?} is analysed"
            );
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
        "walk_encoded" => rt.block_on(scenarios::walk_encoded()),
        "links_plain" => rt.block_on(scenarios::links_plain()),
        "links_encoded" => rt.block_on(scenarios::links_encoded()),
        "attachments" => rt.block_on(scenarios::attachments()),
        "fetch" => rt.block_on(scenarios::fetch()),
        "sweep" => rt.block_on(scenarios::sweep()),
        other => panic!("unknown scenario {other}"),
    }
}
