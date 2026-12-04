//! **CM8 at v2.0.226 — a text part that names no charset** (spec ch. 13, C-COMMS, CM8):
//!
//! « […] a charset no library knows leaves the part said as one that cannot be read, never guessed.
//! A text part that names no charset is read as UTF-8 when its bytes are valid UTF-8, and as
//! windows-1252 otherwise: one pass to know, then one decoding, as most mail programs do; a charset
//! that is named is never overruled by it. » Decision made by Claude Fable 5.2 (2026-11-30), based
//! on principles set by the project owner (2026-11-14).
//!
//! Why: an unlabelled part was read as UTF-8 with every invalid byte replaced, so old Latin-1 mail
//! with accents showed replacement marks; her mailboxes hold many unlabelled text parts and much
//! ISO-8859-1 mail.
//!
//! **What this file holds**, each for `text/plain` and `text/html`, through 8bit (and no transfer
//! encoding written), quoted-printable and base64:
//! - unlabelled Latin-1 bytes with accents are shown as those accents, with no replacement mark;
//! - unlabelled bytes that only windows-1252 gives a letter to (0x80, 0x92, 0x9C) are shown as €, ’
//!   and œ, not as the control characters ISO-8859-1 has there;
//! - unlabelled valid UTF-8 is shown as UTF-8, never as « cafÃ© »;
//! - unlabelled ASCII is shown unchanged;
//! - a part labelled ISO-8859-1 whose bytes happen to be valid UTF-8 is read as labelled (« Ã© »);
//! - a part labelled UTF-8 whose bytes are not valid is read as UTF-8 with replacement marks, as
//!   labelled, never switched to windows-1252;
//! - a part in a charset no library knows is still said as one that cannot be read, whatever its
//!   bytes;
//! - bytes valid UTF-8 but for one stray byte at the very end are read as windows-1252 as a whole;
//! - an unlabelled part with no `Content-Type` at all, and one inside a multipart, read the same way;
//! - what the assistant's tools are given, and what the ingest is handed, read the same way.
//!
//! **Readings of these tests', not the contract's words** (the implementer may report one as wrong,
//! not edit it):
//! - « Its bytes » are the part's bytes once its transfer encoding is undone: the whole part, one
//!   verdict for all of it, never line by line nor character by character. So a single invalid byte
//!   anywhere, even the very last, makes the whole part windows-1252.
//! - « Names no charset » holds for a part with no `Content-Type`, and for a `Content-Type` with no
//!   `charset` parameter.
//! - A text shown from HTML is compared after its turning into text; a plain text by what it holds.
//!
//! **Not here:** what the decoding costs. `reading_steps()` counts header fields, the turning of
//! HTML into text and the links; it does not count a body's decoding, so no test of growth could
//! fail by the decoding alone.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::time::Duration;

use sovereign_comms::mail::{line_in_place, message_text, Body, MessageText};
use sovereign_comms::mail_for_model::{MailBody, MailSource};

use crate::ingest_hook::*;
use crate::support::*;

/// The walk of `raw`, bounded in time.
async fn walk(raw: Vec<u8>) -> MessageText {
    let task = tokio::task::spawn_blocking(move || message_text(&raw));
    match tokio::time::timeout(Duration::from_secs(30), task).await {
        Ok(Ok(t)) => t,
        Ok(Err(e)) => panic!("the MIME walk crashed: {e}"),
        Err(_) => panic!("the MIME walk did not end within 30 s"),
    }
}

fn text_of(t: &MessageText, what: &str) -> String {
    match &t.body {
        Body::Text(s) => s.clone(),
        other => panic!("{what}: expected a text body, the walk said {other:?}"),
    }
}

const HEAD: &str = "From: A Sender <sender@example.test>\r\nTo: person@one.test\r\nSubject: no charset\r\n\
                    Date: Mon, 30 Nov 2026 10:00:00 +0000\r\nMessage-ID: <no-charset@example.test>\r\nMIME-Version: 1.0\r\n";

/// How a part's bytes travel.
#[derive(Clone, Copy, Debug)]
enum Transfer {
    /// `Content-Transfer-Encoding: 8bit`.
    EightBit,
    /// No `Content-Transfer-Encoding` written: as written.
    Unnamed,
    QuotedPrintable,
    Base64,
}

const TRANSFERS: [Transfer; 4] = [Transfer::EightBit, Transfer::Unnamed, Transfer::QuotedPrintable, Transfer::Base64];

#[derive(Clone, Copy, Debug)]
enum Kind {
    Plain,
    Html,
}

const KINDS: [Kind; 2] = [Kind::Plain, Kind::Html];

fn b64(bytes: &[u8]) -> Vec<u8> {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::new();
    for (i, c) in bytes.chunks(3).enumerate() {
        if i > 0 && i % 19 == 0 {
            out.extend_from_slice(b"\r\n");
        }
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63]);
        out.push(T[(n >> 12) as usize & 63]);
        out.push(if c.len() > 1 { T[(n >> 6) as usize & 63] } else { b'=' });
        out.push(if c.len() > 2 { T[n as usize & 63] } else { b'=' });
    }
    out
}

/// Quoted-printable: every byte outside printable ASCII, and `=`, as `=XX`; line ends kept.
fn qp(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for &b in bytes {
        if b == b'\r' || b == b'\n' || (b' '..=b'~').contains(&b) && b != b'=' {
            out.push(b);
        } else {
            out.extend_from_slice(format!("={b:02X}").as_bytes());
        }
    }
    out
}

/// A part's header and body: `content` (bytes as they are once decoded, before any HTML wrapping)
/// as a `kind` part, its type written with `charset` when one is given, through `transfer`.
fn part(kind: Kind, charset: Option<&str>, transfer: Transfer, content: &[u8]) -> (String, Vec<u8>) {
    let mime = match kind {
        Kind::Plain => "text/plain",
        Kind::Html => "text/html",
    };
    let mut header = match charset {
        Some(cs) => format!("Content-Type: {mime}; charset={cs}"),
        None => format!("Content-Type: {mime}"),
    };
    let mut decoded = match kind {
        Kind::Plain => content.to_vec(),
        Kind::Html => [b"<html><body><p>".as_slice(), content, b"</p></body></html>".as_slice()].concat(),
    };
    decoded.extend_from_slice(b"\r\n");
    let body = match transfer {
        Transfer::EightBit => {
            header.push_str("\r\nContent-Transfer-Encoding: 8bit");
            decoded
        }
        Transfer::Unnamed => decoded,
        Transfer::QuotedPrintable => {
            header.push_str("\r\nContent-Transfer-Encoding: quoted-printable");
            qp(&decoded)
        }
        Transfer::Base64 => {
            header.push_str("\r\nContent-Transfer-Encoding: base64");
            let mut b = b64(&decoded);
            b.extend_from_slice(b"\r\n");
            b
        }
    };
    (header, body)
}

/// A one-part message.
fn message(kind: Kind, charset: Option<&str>, transfer: Transfer, content: &[u8]) -> Vec<u8> {
    let (header, body) = part(kind, charset, transfer, content);
    [HEAD.as_bytes(), header.as_bytes(), b"\r\n\r\n", &body].concat()
}

/// The text shown for `content` in every kind and transfer, with what each case is.
async fn shown_everywhere(charset: Option<&str>, content: &[u8]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for kind in KINDS {
        for transfer in TRANSFERS {
            let what = format!("{kind:?}, {transfer:?}, charset {charset:?}");
            let t = walk(message(kind, charset, transfer, content)).await;
            out.push((what.clone(), text_of(&t, &what)));
        }
    }
    out
}

const REPLACEMENT: char = '\u{FFFD}';

// ---------------------------------------------------------------------------------------------
// Names no charset: Latin-1 and windows-1252 bytes
// ---------------------------------------------------------------------------------------------

/// « café, élève, naïve, garçon » in ISO-8859-1 bytes (the same in windows-1252).
const LATIN1_ACCENTS: &[u8] = b"caf\xE9, \xE9l\xE8ve, na\xEFve, gar\xE7on";

#[tokio::test]
async fn cm8_an_unlabelled_part_in_latin1_shows_its_accents() {
    for (what, s) in shown_everywhere(None, LATIN1_ACCENTS).await {
        assert!(s.contains("café, élève, naïve, garçon"), "{what}: Latin-1 accents not shown as such: {s:?}");
        assert!(!s.contains(REPLACEMENT), "{what}: a replacement mark in an unlabelled Latin-1 part: {s:?}");
    }
}

#[tokio::test]
async fn cm8_an_unlabelled_part_with_no_content_type_at_all_shows_its_latin1_accents() {
    // No `Content-Type` field: a text/plain part that names no charset.
    for (transfer, body) in [
        ("", [LATIN1_ACCENTS, b"\r\n".as_slice()].concat()),
        ("Content-Transfer-Encoding: quoted-printable\r\n", qp(&[LATIN1_ACCENTS, b"\r\n".as_slice()].concat())),
    ] {
        let raw = [HEAD.as_bytes(), transfer.as_bytes(), b"\r\n", &body].concat();
        let s = text_of(&walk(raw).await, "no Content-Type");
        assert!(s.contains("café, élève, naïve, garçon"), "no Content-Type ({transfer:?}): accents not shown: {s:?}");
        assert!(!s.contains(REPLACEMENT), "no Content-Type ({transfer:?}): a replacement mark: {s:?}");
    }
}

#[tokio::test]
async fn cm8_an_unlabelled_latin1_part_inside_a_multipart_shows_its_accents() {
    // As an old mail program writes it: an alternative whose plain part names no charset.
    let (plain_h, plain_b) = part(Kind::Plain, None, Transfer::EightBit, LATIN1_ACCENTS);
    let (html_h, html_b) = part(Kind::Html, None, Transfer::QuotedPrintable, LATIN1_ACCENTS);
    let raw = [
        HEAD.as_bytes(),
        b"Content-Type: multipart/alternative; boundary=\"alt\"\r\n\r\n--alt\r\n",
        plain_h.as_bytes(),
        b"\r\n\r\n",
        &plain_b,
        b"--alt\r\n",
        html_h.as_bytes(),
        b"\r\n\r\n",
        &html_b,
        b"--alt--\r\n",
    ]
    .concat();
    let s = text_of(&walk(raw).await, "multipart");
    assert!(s.contains("café, élève, naïve, garçon"), "an unlabelled part in a multipart: {s:?}");
    assert!(!s.contains(REPLACEMENT), "an unlabelled part in a multipart: a replacement mark: {s:?}");
}

#[tokio::test]
async fn cm8_an_unlabelled_part_reads_bytes_only_windows_1252_names() {
    // 0x80 the euro sign, 0x92 a right single quote, 0x9C œ: letters in windows-1252, control
    // characters in ISO-8859-1.
    let content: &[u8] = b"Prix : 20 \x80, l\x92\x9Cuvre, un c\x9Cur";
    for (what, s) in shown_everywhere(None, content).await {
        assert!(s.contains("Prix : 20 €, l’œuvre, un cœur"), "{what}: windows-1252's letters not shown: {s:?}");
        assert!(!s.contains(REPLACEMENT), "{what}: a replacement mark: {s:?}");
        assert!(
            !s.chars().any(|c| ('\u{80}'..='\u{9F}').contains(&c)),
            "{what}: a control character where windows-1252 has a letter (read as ISO-8859-1?): {s:?}"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Names no charset: valid UTF-8, ASCII
// ---------------------------------------------------------------------------------------------

#[tokio::test]
async fn cm8_an_unlabelled_part_in_valid_utf8_is_read_as_utf8() {
    let content = "café, élève, naïve, garçon — 20 €, l’œuvre".as_bytes();
    for (what, s) in shown_everywhere(None, content).await {
        assert!(s.contains("café, élève, naïve, garçon — 20 €, l’œuvre"), "{what}: valid UTF-8 not read as UTF-8: {s:?}");
        assert!(!s.contains('Ã') && !s.contains('â'), "{what}: valid UTF-8 read as windows-1252 (mojibake): {s:?}");
        assert!(!s.contains(REPLACEMENT), "{what}: a replacement mark: {s:?}");
    }
}

#[tokio::test]
async fn cm8_an_unlabelled_part_in_ascii_is_unchanged() {
    let content: &[u8] = b"Plain words, digits 0123456789, and marks: ! ? ; : ( ) [ ] / + -";
    for (what, s) in shown_everywhere(None, content).await {
        assert!(
            s.contains("Plain words, digits 0123456789, and marks: ! ? ; : ( ) [ ] / + -"),
            "{what}: ASCII not shown unchanged: {s:?}"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// A stray byte: one verdict for the whole part
// ---------------------------------------------------------------------------------------------

#[tokio::test]
async fn cm8_valid_utf8_but_for_one_stray_byte_at_the_end_is_read_as_windows_1252_whole() {
    // Follows the contract's words: the part is read as UTF-8 « when its bytes are valid UTF-8 », and
    // these are not (one 0xE9 at the very end), so all of it is windows-1252: the UTF-8 « é » of the
    // first lines shows as « Ã© », and the last byte as « é ». Neither UTF-8 with one replacement
    // mark, nor a choice made line by line.
    let content: &[u8] = b"premi\xC3\xA8re ligne, caf\xC3\xA9\r\nseconde ligne, d\xC3\xA9but lu\r\nfin \xE9";
    let expected_lines = ["premiÃ¨re ligne, cafÃ©", "seconde ligne, dÃ©but lu", "fin é"];
    for (what, s) in shown_everywhere(None, content).await {
        assert!(!s.contains(REPLACEMENT), "{what}: one stray byte read as a replacement mark: {s:?}");
        assert!(!s.contains("première") && !s.contains("café"), "{what}: part of the text read as UTF-8: {s:?}");
        for line in expected_lines {
            assert!(s.contains(line), "{what}: not read as windows-1252 as a whole, missing {line:?}: {s:?}");
        }
    }
}

#[tokio::test]
async fn cm8_a_stray_byte_in_the_middle_also_makes_the_whole_part_windows_1252() {
    let content: &[u8] = b"caf\xC3\xA9 \xE9 caf\xC3\xA9";
    for (what, s) in shown_everywhere(None, content).await {
        assert!(s.contains("cafÃ© é cafÃ©"), "{what}: not read as windows-1252 as a whole: {s:?}");
        assert!(!s.contains(REPLACEMENT), "{what}: a replacement mark: {s:?}");
    }
}

// ---------------------------------------------------------------------------------------------
// A named charset is never overruled
// ---------------------------------------------------------------------------------------------

#[tokio::test]
async fn cm8_a_part_labelled_iso_8859_1_is_read_as_labelled_even_when_valid_utf8() {
    // The UTF-8 bytes of « é » (C3 A9) under an ISO-8859-1 label: « Ã© », as labelled.
    let content: &[u8] = b"caf\xC3\xA9 cr\xC3\xA8me";
    for label in ["iso-8859-1", "ISO-8859-1", "\"iso-8859-1\""] {
        for (what, s) in shown_everywhere(Some(label), content).await {
            assert!(s.contains("cafÃ© crÃ¨me"), "{what}: a named ISO-8859-1 was overruled: {s:?}");
            assert!(!s.contains("café"), "{what}: a named ISO-8859-1 read as UTF-8: {s:?}");
        }
    }
}

#[tokio::test]
async fn cm8_a_part_labelled_utf8_with_invalid_bytes_is_read_as_labelled() {
    // Latin-1 bytes under a UTF-8 label: read as UTF-8, each invalid byte a replacement mark, never
    // switched to windows-1252.
    for label in ["utf-8", "UTF-8"] {
        for (what, s) in shown_everywhere(Some(label), LATIN1_ACCENTS).await {
            assert!(s.contains(&format!("caf{REPLACEMENT}, {REPLACEMENT}l{REPLACEMENT}ve")), "{what}: a named UTF-8 not read as labelled: {s:?}");
            assert!(!s.contains("café"), "{what}: a named UTF-8 was overruled by windows-1252: {s:?}");
        }
    }
}

#[tokio::test]
async fn cm8_a_part_in_an_unknown_charset_is_still_one_that_cannot_be_read() {
    // Whatever its bytes: valid UTF-8, Latin-1 or ASCII, an unknown label is never guessed, also not
    // by the rule for a part that names none.
    for content in ["café, élève".as_bytes(), LATIN1_ACCENTS, b"plain ascii words".as_slice()] {
        for kind in KINDS {
            for transfer in TRANSFERS {
                let t = walk(message(kind, Some("x-unknown-test"), transfer, content)).await;
                assert_eq!(t.body, Body::Undecodable, "{kind:?}, {transfer:?}, {content:?}: an unknown charset was read");
                assert_eq!(
                    line_in_place(&t.body).as_deref(),
                    Some("A part of this message cannot be read."),
                    "{kind:?}, {transfer:?}: the line in its place"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// What the assistant's tools and the ingest are given
// ---------------------------------------------------------------------------------------------

fn latin1_mail(marker: &str) -> Vec<u8> {
    [
        format!(
            "From: A Sender <sender@example.test>\r\nTo: person@one.test\r\nSubject: {marker}\r\nDate: {}\r\n\
             Message-ID: <{}@example.test>\r\nMIME-Version: 1.0\r\nContent-Type: text/plain\r\n\
             Content-Transfer-Encoding: 8bit\r\n\r\nZeppelin ",
            ago(2).to_rfc2822(),
            marker.replace(' ', "-")
        )
        .as_bytes(),
        LATIN1_ACCENTS,
        b"\r\n",
    ]
    .concat()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8_an_unlabelled_latin1_message_reaches_the_tools_with_its_accents() {
    let servers = Servers::start().await;
    let one = &servers.one;
    one.deliver(USER_ONE, "INBOX", &latin1_mail("no charset pending"), ago(2));
    let device = Device::new("cm8-no-charset-pending", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);
    account.sync().await;

    let found = persona.store.search_mail("Zeppelin");
    assert_eq!(found.len(), 1, "expected the one message: {found:?}");
    match &found[0].body {
        MailBody::NotScanned(t) => {
            assert!(t.contains("café, élève, naïve, garçon"), "the tools are not given the accents: {t:?}");
            assert!(!t.contains(REPLACEMENT), "the tools are given a replacement mark: {t:?}");
        }
        other => panic!("a message not yet scanned is not given as « not scanned »: {other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8_an_unlabelled_latin1_message_reaches_the_ingest_and_the_tools_with_its_accents() {
    let servers = Servers::start().await;
    let one = &servers.one;
    one.deliver(USER_ONE, "INBOX", &latin1_mail("no charset scanned"), ago(2));
    let device = Device::new("cm8-no-charset-scanned", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let hook = FakeIngest::new(&[EMAIL_VALUE]);
    let mut account = ingested(persona.account(one, USER_ONE), hook.clone());
    account.sync().await;

    let calls = hook.calls();
    assert!(
        calls.iter().any(|c| c.text.contains("Zeppelin café, élève, naïve, garçon")),
        "the ingest is not handed the accents: {calls:?}"
    );
    assert!(calls.iter().all(|c| !c.text.contains(REPLACEMENT)), "the ingest is handed a replacement mark: {calls:?}");

    let found = persona.store.search_mail("Zeppelin");
    assert_eq!(found.len(), 1, "expected the one message: {found:?}");
    match &found[0].body {
        MailBody::Tokenised(t) => assert!(t.contains("café, élève, naïve, garçon"), "the tools are not given the accents: {t:?}"),
        other => panic!("a scanned message is not given as its tokenised body: {other:?}"),
    }
}
