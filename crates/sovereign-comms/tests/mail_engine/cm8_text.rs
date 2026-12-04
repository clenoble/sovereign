//! **CM8 — Fetched whole, kept whole; shown as text only, by a MIME walk.**
//!
//! « Each message is fetched whole, once, by `BODY.PEEK[]`, and its original is kept whole and
//! encrypted, attachments included (CM10). « Text only » is about what is parsed and shown: the body
//! shown is the first `text/plain` part of the message's tree that is not an attachment (no
//! `Content-Disposition: attachment`, no file name), failing one, its first such `text/html` part
//! turned into plain text. No HTML is kept apart, and no remote content (an image, a font, a style)
//! is ever loaded. Charsets and transfer encodings are decoded; a part that cannot be decoded is said
//! as such, never shown as empty […]. Attachments are listed by name, type and decoded size […]. »
//! (spec v2.0.192 for « that is not an attachment » and « decoded size »)
//!
//! «
//! - A sender cannot exhaust the device. A message's size, its parts' depth and number, and its
//!   decoded size are bounded. A bound reached is said in the message's place, never a crash or a
//!   hang.
//! - A message past the size bound is not fetched whole, so it has no identity (CM7) and is not
//!   stored. In its place the folder shows one line: a message too large, with its size and date.
//!   Nothing guesses an identity for it. »
//!
//! The walk is the engine's: what it makes of a message (its text, or what is said in its place,
//! and its attachments' list) is read through `message_text`, computed from the kept original. How
//! the inbox draws it is for the inbox's tests. Its tests, as the contract asks: synthetic mails
//! that imitate both providers' structures, and mails past each bound. The structure survey of her
//! two mailboxes and her check on real mail come later, with her permission.
//!
//! **Readings of these tests', not the contract's words:** a body made from HTML holds no tag and
//! its entities decoded. A
//! bound is said by `Body::BoundReached`, naming which bound; the walk is held to its bounds for any
//! bytes it is given, also bytes past the size bound, which the engine never fetches.
//!
//! **Not here:** « No HTML is kept apart » has no seam to read: the store exposes the original and
//! the walk's text, nothing else. A promotion that reads an attachment from the kept original, with
//! no second trip to the server, comes with the promotion (CM12).

use std::time::Duration;

use sovereign_comms::mail::{
    message_text, Body, Bound, MessageText, MAX_DECODED_SIZE, MAX_DEPTH, MAX_MESSAGE_SIZE, MAX_PARTS,
};
use sovereign_comms::gate::Purpose;

use crate::support::*;

/// The walk of `raw`, bounded in time: a walk that hangs fails the test.
async fn walk(raw: Vec<u8>) -> MessageText {
    let task = tokio::task::spawn_blocking(move || message_text(&raw));
    match tokio::time::timeout(Duration::from_secs(30), task).await {
        Ok(Ok(t)) => t,
        Ok(Err(e)) => panic!("the MIME walk crashed: {e}"),
        Err(_) => panic!("the MIME walk did not end within 30 s"),
    }
}

fn text_of(t: &MessageText) -> &str {
    match &t.body {
        Body::Text(s) => s,
        other => panic!("expected a text body, the walk said {other:?}"),
    }
}

const HEAD: &str = "From: A Sender <sender@example.test>\r\nTo: person@one.test\r\nSubject: cm8\r\n\
                    Date: Mon, 23 Nov 2026 10:00:00 +0000\r\nMessage-ID: <cm8@example.test>\r\nMIME-Version: 1.0\r\n";

fn message(content_headers: &str, body: &str) -> Vec<u8> {
    format!("{HEAD}{content_headers}\r\n\r\n{body}").into_bytes()
}

fn b64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + bytes.len() / 57 * 2 + 4);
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

// ---------------------------------------------------------------------------------------------
// The body shown
// ---------------------------------------------------------------------------------------------

#[tokio::test]
async fn cm8_a_plain_message_shows_its_text() {
    let t = walk(message("Content-Type: text/plain; charset=UTF-8", "Hello from a plain message.\r\n")).await;
    assert!(text_of(&t).contains("Hello from a plain message."));
    assert!(t.attachments.is_empty(), "a plain message lists attachments: {:?}", t.attachments);
}

#[tokio::test]
async fn cm8_the_first_text_plain_part_is_shown_before_any_html() {
    // As a common sender writes it: the HTML alternative first, the plain one after it.
    let raw = message(
        "Content-Type: multipart/alternative; boundary=\"alt\"",
        "--alt\r\nContent-Type: text/html; charset=UTF-8\r\n\r\n<html><body><p>THE HTML VERSION</p></body></html>\r\n\
         --alt\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nthe plain version\r\n--alt--\r\n",
    );
    let t = walk(raw).await;
    let s = text_of(&t);
    assert!(s.contains("the plain version"), "the first text/plain part is not the body: {s:?}");
    assert!(!s.contains("THE HTML VERSION"), "the HTML part was shown although a text/plain part exists: {s:?}");
}

#[tokio::test]
async fn cm8_gmail_like_structure_mixed_alternative_and_an_attachment() {
    // multipart/mixed { multipart/alternative { text/plain, text/html }, application/pdf }, as Gmail
    // writes a message with an attachment.
    let pdf: Vec<u8> = (0..3000u32).map(|i| (i * 7 % 251) as u8).collect();
    let raw = message(
        "Content-Type: multipart/mixed; boundary=\"000000000000mixed\"",
        &format!(
            "--000000000000mixed\r\nContent-Type: multipart/alternative; boundary=\"000000000000alt\"\r\n\r\n\
             --000000000000alt\r\nContent-Type: text/plain; charset=\"UTF-8\"\r\n\r\nGmail plain body\r\n\
             --000000000000alt\r\nContent-Type: text/html; charset=\"UTF-8\"\r\n\r\n<div dir=\"ltr\">Gmail html body</div>\r\n\
             --000000000000alt--\r\n\
             --000000000000mixed\r\nContent-Type: application/pdf; name=\"report.pdf\"\r\n\
             Content-Disposition: attachment; filename=\"report.pdf\"\r\nContent-Transfer-Encoding: base64\r\n\
             X-Attachment-Id: f_abc\r\n\r\n{}\r\n--000000000000mixed--\r\n",
            b64(&pdf)
        ),
    );
    let t = walk(raw).await;
    let s = text_of(&t);
    assert!(s.contains("Gmail plain body"));
    assert!(!s.contains("Gmail html body"));
    assert_eq!(t.attachments.len(), 1, "the attachment is not listed once: {:?}", t.attachments);
    let a = &t.attachments[0];
    assert_eq!(a.name.as_deref(), Some("report.pdf"), "the attachment's name");
    assert!(a.content_type.eq_ignore_ascii_case("application/pdf"), "the attachment's type: {}", a.content_type);
    assert_eq!(a.size, pdf.len() as u64, "the attachment's size is not its decoded size (« listed by name, type and decoded size », v2.0.192)");
}

#[tokio::test]
async fn cm8_fastmail_like_structure_html_only_is_turned_into_plain_text() {
    // A message with only an HTML body, quoted-printable, as Fastmail's web client sends a
    // formatted message; a remote image, a remote font and a remote style in it.
    let raw = message(
        "Content-Type: text/html; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable",
        "<!DOCTYPE html><html><head><style type=3D\"text/css\">@font-face { font-family: X; src: url(h=\r\n\
         ttps://fonts.remote.test/x.woff2); } p { color: red; }</style>\r\n\
         <link rel=3D\"stylesheet\" href=3D\"https://css.remote.test/s.css\"></head>\r\n\
         <body><div>Fish &amp; chips at <b>noon</b></div><p>Second paragraph.</p>\r\n\
         <img src=3D\"https://tracker.remote.test/pixel.png\" width=3D\"1\"></body></html>\r\n",
    );
    let t = walk(raw).await;
    let s = text_of(&t);
    assert!(s.contains("Fish & chips at"), "the HTML's text is not shown, or its entities are not decoded: {s:?}");
    assert!(s.contains("noon") && s.contains("Second paragraph."), "the HTML's text is not shown whole: {s:?}");
    for tag in ["<div", "<p>", "<b>", "</", "<img", "<html", "<style", "<link"] {
        assert!(!s.contains(tag), "a body made from HTML still holds markup ({tag}): {s:?}");
    }
}

#[tokio::test]
async fn cm8_an_attachment_s_text_is_not_the_body() {
    let raw = message(
        "Content-Type: multipart/mixed; boundary=\"b\"",
        "--b\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nthe message itself\r\n\
         --b\r\nContent-Type: text/plain; charset=UTF-8; name=\"notes.txt\"\r\n\
         Content-Disposition: attachment; filename=\"notes.txt\"\r\n\r\nATTACHED NOTES TEXT\r\n--b--\r\n",
    );
    let t = walk(raw).await;
    let s = text_of(&t);
    assert!(s.contains("the message itself"));
    assert!(!s.contains("ATTACHED NOTES TEXT"), "an attachment's text was shown as the body: {s:?}");
    assert_eq!(t.attachments.len(), 1, "a text attachment is not listed: {:?}", t.attachments);
    assert_eq!(t.attachments[0].name.as_deref(), Some("notes.txt"));
    assert!(t.attachments[0].content_type.eq_ignore_ascii_case("text/plain"));
    // The CRLF before a boundary belongs to the boundary (RFC 2046, §5.1.1).
    assert_eq!(t.attachments[0].size, "ATTACHED NOTES TEXT".len() as u64, "a text attachment's decoded size");
}

#[tokio::test]
async fn cm8_a_text_attachment_after_an_html_body_is_listed_never_shown() {
    // « the first `text/plain` part […] that is not an attachment (no `Content-Disposition:
    // attachment`, no file name), failing one, its first such `text/html` part » (v2.0.192). The
    // `.txt` is marked an attachment by its disposition, by its file name alone, or by both.
    let cases = [
        ("by its disposition", "Content-Type: text/plain; charset=UTF-8\r\nContent-Disposition: attachment"),
        ("by its file name", "Content-Type: text/plain; charset=UTF-8; name=\"notes.txt\""),
        (
            "by both",
            "Content-Type: text/plain; charset=UTF-8; name=\"notes.txt\"\r\nContent-Disposition: attachment; filename=\"notes.txt\"",
        ),
        ("by an inline disposition with a file name", "Content-Type: text/plain; charset=UTF-8\r\nContent-Disposition: inline; filename=\"notes.txt\""),
    ];
    for (how, headers) in cases {
        let raw = message(
            "Content-Type: multipart/mixed; boundary=\"b\"",
            &format!(
                "--b\r\nContent-Type: text/html; charset=UTF-8\r\n\r\n<p>The HTML body itself</p>\r\n\
                 --b\r\n{headers}\r\n\r\nATTACHED NOTES TEXT\r\n--b--\r\n"
            ),
        );
        let t = walk(raw).await;
        let s = text_of(&t);
        assert!(s.contains("The HTML body itself"), "{how}: the HTML body is not the body shown: {s:?}");
        assert!(!s.contains("ATTACHED NOTES TEXT"), "{how}: a text attachment was shown as the body: {s:?}");
        assert!(!s.contains("<p>"), "{how}: the HTML body was not turned into plain text: {s:?}");
        assert_eq!(t.attachments.len(), 1, "{how}: the text attachment is not listed: {:?}", t.attachments);
        assert!(t.attachments[0].content_type.eq_ignore_ascii_case("text/plain"), "{how}");
        // « Attachments are listed by name, type and decoded size » (v2.0.192); the CRLF before a
        // boundary belongs to the boundary (RFC 2046, §5.1.1).
        assert_eq!(t.attachments[0].size, "ATTACHED NOTES TEXT".len() as u64, "{how}: the attachment's decoded size");
    }
}

// ---------------------------------------------------------------------------------------------
// Charsets and transfer encodings
// ---------------------------------------------------------------------------------------------

#[tokio::test]
async fn cm8_charsets_and_transfer_encodings_are_decoded() {
    let latin1_qp = message(
        "Content-Type: text/plain; charset=ISO-8859-1\r\nContent-Transfer-Encoding: quoted-printable",
        "Un caf=E9 =E0 No=EBl, s'il vous pla=EEt.\r\n",
    );
    assert!(text_of(&walk(latin1_qp).await).contains("Un café à Noël, s'il vous plaît."), "ISO-8859-1 in quoted-printable");

    let utf8_b64 = message(
        "Content-Type: text/plain; charset=UTF-8\r\nContent-Transfer-Encoding: base64",
        &b64("Grüße aus Zürich — 東京".as_bytes()),
    );
    assert!(text_of(&walk(utf8_b64).await).contains("Grüße aus Zürich — 東京"), "UTF-8 in base64");

    let cp1252 = message(
        "Content-Type: text/plain; charset=windows-1252\r\nContent-Transfer-Encoding: quoted-printable",
        "=93quoted=94 =96 dash\r\n",
    );
    assert!(text_of(&walk(cp1252).await).contains("\u{201c}quoted\u{201d} \u{2013} dash"), "windows-1252");

    let html_b64 = message(
        "Content-Type: text/html; charset=UTF-8\r\nContent-Transfer-Encoding: base64",
        &b64("<p>Bonjour, d\u{e9}j\u{e0} lu</p>".as_bytes()),
    );
    assert!(text_of(&walk(html_b64).await).contains("Bonjour, déjà lu"), "HTML in base64");
}

#[tokio::test]
async fn cm8_a_part_that_cannot_be_decoded_is_said_as_such_never_empty() {
    // Base64 with nothing decodable in it.
    let raw = message(
        "Content-Type: text/plain; charset=UTF-8\r\nContent-Transfer-Encoding: base64",
        "@@@@ ### this is not base64 at all !!! ***\r\n",
    );
    let t = walk(raw).await;
    assert_eq!(t.body, Body::Undecodable, "a body that cannot be decoded is not said as such");
}

#[tokio::test]
async fn cm8_a_part_in_an_unknown_charset_is_never_shown_as_empty() {
    let raw = message("Content-Type: text/plain; charset=x-no-such-charset", "words in a charset nobody knows\r\n");
    let t = walk(raw).await;
    match &t.body {
        Body::Text(s) => assert!(!s.trim().is_empty(), "a part in an unknown charset was shown as empty"),
        Body::Undecodable => {}
        other => panic!("a part in an unknown charset: {other:?}"),
    }
}

// ---------------------------------------------------------------------------------------------
// The bounds: a sender cannot exhaust the device
// ---------------------------------------------------------------------------------------------

/// `depth` multiparts nested one in the other, with the text at the bottom.
fn nested(depth: usize) -> Vec<u8> {
    let mut out = String::from(HEAD);
    for i in 0..depth {
        out.push_str(&format!("Content-Type: multipart/mixed; boundary=\"n{i}\"\r\n\r\n--n{i}\r\n"));
    }
    out.push_str("Content-Type: text/plain; charset=UTF-8\r\n\r\nat the bottom\r\n");
    for i in (0..depth).rev() {
        out.push_str(&format!("\r\n--n{i}--\r\n"));
    }
    out.into_bytes()
}

#[tokio::test]
async fn cm8_a_message_nested_a_little_is_read() {
    assert!(text_of(&walk(nested(4)).await).contains("at the bottom"), "a message nested four deep is not read");
}

#[tokio::test]
async fn cm8_a_message_nested_past_the_depth_bound_is_said_so() {
    let t = walk(nested(MAX_DEPTH + 5)).await;
    assert_eq!(t.body, Body::BoundReached(Bound::Depth), "the depth bound reached is not said in the message's place");
}

#[tokio::test]
async fn cm8_a_message_nested_ten_thousand_deep_does_not_crash() {
    // Deep enough to exhaust a thread's stack if the walk recursed once per level, unbounded. A
    // crash here aborts the whole test binary: that is the failure.
    let raw = nested(10_000.max(MAX_DEPTH + 5));
    let t = walk(raw).await;
    assert_eq!(t.body, Body::BoundReached(Bound::Depth));
}

#[tokio::test]
async fn cm8_a_message_with_parts_past_the_number_bound_is_said_so() {
    // Many small images, the text last: finding the body walks every part.
    let mut body = String::from("Content-Type: multipart/mixed; boundary=\"p\"\r\n\r\n");
    for i in 0..MAX_PARTS + 5 {
        body.push_str(&format!(
            "--p\r\nContent-Type: image/png; name=\"i{i}.png\"\r\nContent-Transfer-Encoding: base64\r\n\r\niVBORw0KGgo=\r\n"
        ));
    }
    body.push_str("--p\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nthe text, last\r\n--p--\r\n");
    let t = walk(format!("{HEAD}{body}").into_bytes()).await;
    assert_eq!(t.body, Body::BoundReached(Bound::Parts), "the parts' number bound reached is not said in the message's place");
}

#[tokio::test]
async fn cm8_a_part_past_the_decoded_size_bound_is_said_so() {
    let big = vec![b'a'; MAX_DECODED_SIZE + 4096];
    let raw = message("Content-Type: text/plain; charset=UTF-8\r\nContent-Transfer-Encoding: base64", &b64(&big));
    let t = walk(raw).await;
    assert_eq!(t.body, Body::BoundReached(Bound::DecodedSize), "the decoded size bound reached is not said in the message's place");
}

// ---------------------------------------------------------------------------------------------
// Through the engine: fetched whole, once; past the size bound, not fetched, not stored
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8_each_message_is_fetched_whole_once_by_body_peek() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let raws = [
        mail("cm8 whole one", "cm8-w1@example.test", ago(6)),
        mail("cm8 whole two", "cm8-w2@example.test", ago(5)),
    ];
    one.deliver(USER_ONE, "INBOX", &raws[0], ago(6));
    one.deliver(USER_ONE, "Archive", &raws[1], ago(5));
    let device = Device::new("cm8-whole", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);
    account.sync().await;
    one.deliver(USER_ONE, "INBOX", &mail("cm8 whole three", "cm8-w3@example.test", ago(0)), ago(0));
    account.sync().await;
    account.sync().await;

    let served = one.served();
    for m in ["cm8 whole one", "cm8 whole two", "cm8 whole three"] {
        let of: Vec<_> = served.iter().filter(|s| contains(&s.raw, m)).collect();
        assert_eq!(of.len(), 1, "{m:?} was not fetched exactly once over three syncs: {:?}", of.iter().map(|s| &s.section).collect::<Vec<_>>());
        assert_eq!(of[0].section, "BODY[]", "{m:?} was not fetched whole");
        assert_eq!(original(&persona.store, &the_stored(&persona.store, m)), of[0].raw, "{m:?} is not kept whole");
    }
    // `BODY[]` answered means `BODY.PEEK[]` or `BODY[]` was asked; that it was the PEEK is CM1's
    // closed list, and that no flag changed is held here again.
    let asked: Vec<_> = one
        .commands()
        .into_iter()
        .filter(|c| c.name == "UID FETCH" && c.raw.to_ascii_uppercase().contains("BODY"))
        .collect();
    assert!(asked.iter().all(|c| c.raw.to_ascii_uppercase().contains("BODY.PEEK[]")), "a body was asked otherwise than by BODY.PEEK[]");
    assert!(one.flag_changes().is_empty(), "a fetch changed flags on the server");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8_a_message_past_the_size_bound_is_not_fetched_whole_nor_stored_and_one_line_says_it() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let when = ago(3);
    let before = mail("cm8 before the large one", "cm8-before@example.test", ago(4));
    let mut large = received("cm8 too large", "A Sender <sender@example.test>", &[], when);
    let pad = MAX_MESSAGE_SIZE as usize + 1 - large.len();
    large.extend(std::iter::repeat(b'x').take(pad));
    assert_eq!(large.len() as u64, MAX_MESSAGE_SIZE + 1);
    let after = mail("cm8 after the large one", "cm8-after@example.test", ago(2));
    one.deliver(USER_ONE, "INBOX", &before, ago(4));
    let large_uid = one.deliver(USER_ONE, "INBOX", &large, when);
    one.deliver(USER_ONE, "INBOX", &after, ago(2));

    let device = Device::new("cm8-too-large", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);
    account.sync().await;
    one.deliver(USER_ONE, "INBOX", &mail("cm8 later", "cm8-later@example.test", ago(0)), ago(0));
    account.sync().await;

    let whole: Vec<_> = one.served().into_iter().filter(|s| s.uid == large_uid && s.mailbox == "INBOX" && s.section == "BODY[]").collect();
    assert!(whole.is_empty(), "a message past the size bound was fetched whole");
    assert!(stored_with(&persona.store, "cm8 too large").is_empty(), "a message past the size bound was stored");
    assert_eq!(persona.store.messages().len(), 3, "the messages within the bound are not all stored, or a guess was stored for the large one");
    for m in ["cm8 before the large one", "cm8 after the large one", "cm8 later"] {
        the_stored(&persona.store, m);
    }

    let lines = persona.store.too_large(&account.id, "INBOX");
    assert_eq!(lines.len(), 1, "the folder does not show one line for the message too large: {lines:?}");
    assert_eq!(lines[0].size, MAX_MESSAGE_SIZE + 1, "the line does not give the message's size");
    assert_eq!(lines[0].date.timestamp(), when.timestamp(), "the line does not give the message's date");
    assert!(persona.store.too_large(&account.id, "Archive").is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8_no_remote_content_is_loaded_by_a_sync_or_by_the_walk() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let raw = message(
        "Content-Type: text/html; charset=utf-8",
        "<html><head><link rel=\"stylesheet\" href=\"https://css.remote.test/s.css\">\
         <style>@import url(https://css.remote.test/i.css); @font-face { src: url(https://fonts.remote.test/f.woff2) }</style></head>\
         <body background=\"https://img.remote.test/bg.png\"><p>cm8 remote content</p>\
         <img src=\"https://tracker.remote.test/pixel.png\"><img src=\"cid:inline1\"></body></html>\r\n",
    );
    one.deliver(USER_ONE, "INBOX", &raw, ago(1));
    let device = Device::new("cm8-remote", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account(one, USER_ONE).sync().await;
    let stored = the_stored(&persona.store, "cm8 remote content");
    let t = walk(original(&persona.store, &stored)).await;
    assert!(text_of(&t).contains("cm8 remote content"));

    let lines = persona.log.lines();
    assert!(!lines.is_empty(), "the gate saw no request: the sync did not run through it");
    for l in &lines {
        assert_eq!(l.server.host, HOST_ONE, "something was asked of the gate for another host than the mail server: {l}");
        assert_eq!(l.purpose, Some(Purpose::FetchMail), "something was asked of the gate for another purpose: {l}");
    }
}
