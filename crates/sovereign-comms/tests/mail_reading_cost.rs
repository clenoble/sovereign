//! **CM8 — a message's readings cost no more than its size allows: never a hang** (spec ch. 13,
//! C-COMMS, CM8, read at v2.0.219):
//!
//! « A sender cannot exhaust the device. A message's size, its parts' depth and number, and its
//! decoded size are bounded. A bound reached is said in the message's place, never a crash or a
//! hang.
//! - Every reading of a message goes through the one bounded walk: the body, its text, its links,
//!   its attachments, at fetch, at the sweep and at opening. […] a header is read the same way by the
//!   walk and by any parser after it.
//! - Nothing a sender writes can panic or abort, in the walk, in the HTML's turning into text […] or
//!   in the reading of links. […]
//! - Its tests hold each reading against messages built to exceed the bounds or to break the text's
//!   turning, at fetch and at opening. »
//!
//! The bounds on size are what make « never a hang » true only if each reading costs in proportion
//! to what it reads: a reading whose work grows with the square of a message's text turns a message
//! within every bound into one that holds the fetch, or the window, for minutes or hours. This file
//! holds two readings to that: the turning of HTML into text (in the walk and in the links), and the
//! reading of header fields (every part's, in the walk; the subject; the sender's name), against
//! messages built so that each byte could make a careless reading look again at all the bytes after
//! it: runs of entity starts and tag starts in HTML, runs of encoded-word starts and ends in a header.
//!
//! **How « no hang » is held, and why it cannot flake.** Not by a clock. Each reading counts the
//! steps it takes (the seam below), and a test compares the steps for one input with the steps for
//! the same input four times longer: a reading that grows with the size takes about four times the
//! steps, one that grows with its square sixteen times, its cube sixty-four. The test allows six
//! times (`GROWTH`), and at least the input's own size, so constant costs cannot fail it. Steps are
//! counted, not timed: the same build on the same input always counts the same, whatever the machine
//! or its load. Where a reading must read the whole input to be right (the text of an HTML body, a
//! subject, a sender's name, a part's type or file name), the test also holds that it counted at
//! least one step a byte, so that a count left out does not pass for a cheap reading.
//!
//! **Readings of these tests', not the contract's words** (the implementer may report one as wrong,
//! not edit it):
//! - « Never a hang » for a reading: its steps grow with the size of what it reads, not faster.
//! - « A header is read the same way by the walk and by any parser after it », for ordinary encoded
//!   words: the subject, the sender's name and an attachment's file name are decoded (RFC 2047, Q and
//!   B, UTF-8 and ISO-8859-1, any case), adjacent encoded words joined, folding undone; text that
//!   only looks like the start or end of an encoded word is left as written.
//!
//! **The seams** (module `sovereign_comms::mail`, mail feature; the code supplies them):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `reading_steps` | `pub fn reading_steps() -> u64` | the steps the readings of mail text have taken **on the calling thread** so far; it never decreases. A step is one byte (or one character) of a message examined by the reading of a header field's value (every field of every part, in the walk; the subject; the sender's name), by the turning of HTML into text (in the walk and in the links) or by the reading of links; a search counts every byte it passes, each time it passes it. Work another library does on such a value or text is counted as the steps that library takes on it at worst. Always counted, in every build: it is how a test sees the work done |
//! | `html_to_text` | `pub fn html_to_text(html: &str) -> String`: the turning of HTML into text that the walk uses for a body chosen from HTML (exists, not exported yet) | |
//! | `message_subject` | `pub fn message_subject(raw: &[u8]) -> Option<String>`: a message's subject as the inbox shows it and the fetch stores it, decoded (RFC 2047), its folding undone; none when absent or empty (exists as the fetch's own reading, not exported yet) | |
//!
//! and, as they are: `message_text`, `links`, `sender_name`.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

#![cfg(feature = "email")]

use sovereign_comms::mail::{html_to_text, links, message_subject, message_text, reading_steps, sender_name, Body};

// ---------------------------------------------------------------------------------------------
// Counting
// ---------------------------------------------------------------------------------------------

/// How much more work four times the input may cost: linear work costs about four times as much,
/// work that grows with the square sixteen times.
const GROWTH: u64 = 6;

/// The input sizes compared: a size and four times it.
const N: usize = 8 * 1024;

/// The smaller size for a part's type or file name, so that four times it stays within a part's
/// field's bound (2,048 bytes, CM8 v2.0.221, 2026-11-29), folding and the field's name included.
const PART_FIELD_N: usize = 460;
/// The same for a subject or a sender's name, within a listed top field's bound (4,096 bytes).
const TOP_FIELD_N: usize = 960;

/// The longest header field in `raw`: from the start of its name to the end of its last folded
/// line, its line ends included.
fn longest_field(raw: &[u8]) -> usize {
    let text = String::from_utf8_lossy(raw);
    let mut longest = 0;
    let mut current = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with(' ') || line.starts_with('\t') {
            current += line.len();
        } else {
            current = line.len();
        }
        longest = longest.max(current);
    }
    longest
}

/// `f`'s result and the steps it took on this thread.
fn counted<T>(f: impl FnOnce() -> T) -> (T, u64) {
    let before = reading_steps();
    let t = f();
    let after = reading_steps();
    assert!(after >= before, "reading_steps never decreases: {before} then {after}");
    (t, after - before)
}

/// Holds that `run` on `make(N)` and on `make(4 N)` takes steps that grow with the input's size,
/// not faster; with `whole`, that it counted at least a step a byte of what it had to read (the
/// size `make` reports).
fn grows_with_the_size(what: &str, make: impl Fn(usize) -> (Vec<u8>, usize), run: impl Fn(&[u8]), whole: bool) {
    grows_with_the_size_from(N, what, make, run, whole)
}

/// The same, from a size `n` and four times it: for a header field, both within the field's bound
/// (CM8 v2.0.221, 2026-11-29).
fn grows_with_the_size_from(n: usize, what: &str, make: impl Fn(usize) -> (Vec<u8>, usize), run: impl Fn(&[u8]), whole: bool) {
    let (small, small_len) = make(n);
    let (large, large_len) = make(4 * n);
    assert!(large_len >= 3 * small_len, "setup: the larger input is about four times the smaller ({small_len}, {large_len})");
    let ((), s1) = counted(|| run(&small));
    let ((), s4) = counted(|| run(&large));
    if whole {
        assert!(
            s1 >= small_len as u64 && s4 >= large_len as u64,
            "{what}: {s1} steps for {small_len} bytes, {s4} for {large_len}: a reading that must read the whole input counts at least a step a byte (reading_steps)"
        );
    }
    let allowed = GROWTH * s1.max(small_len as u64);
    assert!(
        s4 <= allowed,
        "{what}: {s1} steps for {small_len} bytes, {s4} for {large_len} (at most {allowed}): its work grows faster than its size, \
         so a message within the bounds can hold a reading for minutes (CM8: never a hang)"
    );
}

// ---------------------------------------------------------------------------------------------
// Messages
// ---------------------------------------------------------------------------------------------

const HEAD: &str = "From: A Sender <sender@example.test>\r\nTo: person@one.test\r\n\
                    Date: Mon, 23 Nov 2026 10:00:00 +0000\r\nMIME-Version: 1.0\r\nMessage-ID: <cost@example.test>\r\n";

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

/// A message whose only body is `html`, base64.
fn html_message(html: &str) -> Vec<u8> {
    format!(
        "{HEAD}Subject: An HTML message\r\nContent-Type: text/html; charset=UTF-8\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n",
        b64(html.as_bytes())
    )
    .into_bytes()
}

/// HTML texts of about `n` bytes made of runs that a reading could take for the start of an entity
/// or of a tag, none ever finished.
fn html_runs(n: usize) -> Vec<(&'static str, String)> {
    let run = |unit: &str| unit.repeat(n / unit.len());
    vec![
        ("ampersands", run("&")),
        ("ampersands and a semicolon at the end", format!("{};", run("&"))),
        ("numeric entity starts", run("&#")),
        ("hexadecimal entity starts", run("&#x")),
        ("named entity starts", run("&amp")),
        ("long numeric entity starts", run("&#12345678901")),
        ("entity and tag starts", run("&<")),
        ("tag starts", run("<a")),
        ("tag starts closed at the end", format!("{}>", run("<a "))),
        ("comment starts", run("<!--")),
        ("hidden elements never closed", run("<script>")),
        ("hidden elements closed without a bracket", run("<style></style")),
    ]
}

/// A header value of about `n` bytes made of encoded-word starts, each after a space, then
/// encoded-word ends, none followed by a space: nothing in it is an encoded word.
fn word_runs(n: usize) -> String {
    let k = n / 6;
    format!("{}{}", " =?".repeat(k), "?=a".repeat(k))
}

/// The same, folded into lines of at most 76 characters.
fn word_runs_folded(n: usize) -> String {
    let flat = word_runs(n);
    let mut out = String::with_capacity(flat.len() + flat.len() / 30);
    let mut col = 0;
    for ch in flat.chars() {
        if col >= 70 && ch == ' ' {
            out.push_str("\r\n");
            col = 0;
        }
        out.push(ch);
        col += 1;
    }
    out
}

// ---------------------------------------------------------------------------------------------
// The HTML's turning into text
// ---------------------------------------------------------------------------------------------

#[test]
fn cm8_html_is_turned_into_text_in_steps_that_grow_with_its_size() {
    for (i, (what, _)) in html_runs(N).into_iter().enumerate() {
        grows_with_the_size(
            &format!("the turning into text of HTML made of {what}"),
            |n| {
                let (_, html) = html_runs(n).swap_remove(i);
                let len = html.len();
                (html.into_bytes(), len)
            },
            |html| {
                html_to_text(std::str::from_utf8(html).unwrap());
            },
            true,
        );
    }
    // Still read whole: nothing is dropped to save the work.
    let amps = "&".repeat(4 * N);
    assert_eq!(html_to_text(&amps), amps, "HTML made of ampersands is shown as written, every one of them");
    assert_eq!(html_to_text("<p>a &amp; b &#233; &#xE9;</p>"), "a & b é é", "entities are still decoded");
}

#[test]
fn cm8_the_walk_of_an_html_message_takes_steps_that_grow_with_its_size() {
    for (i, (what, _)) in html_runs(N).into_iter().enumerate() {
        grows_with_the_size(
            &format!("the walk of an HTML message made of {what}"),
            |n| {
                let (_, html) = html_runs(n).swap_remove(i);
                let len = html.len();
                (html_message(&html), len)
            },
            |raw| {
                let t = message_text(raw);
                assert!(!matches!(t.body, Body::BoundReached(_)), "setup: within every bound, the message is read: {:?}", t.body);
            },
            true,
        );
    }
}

#[test]
fn cm8_the_links_of_an_html_message_are_read_in_steps_that_grow_with_its_size() {
    for (i, (what, _)) in html_runs(N).into_iter().enumerate() {
        grows_with_the_size(
            &format!("the links of an HTML message made of {what}"),
            |n| {
                let (_, html) = html_runs(n).swap_remove(i);
                let len = html.len();
                (html_message(&html), len)
            },
            |raw| {
                links(raw);
            },
            true,
        );
        grows_with_the_size(
            &format!("the links of an HTML message whose anchors hold {what}"),
            |n| {
                let (_, html) = html_runs(n / 4).swap_remove(i);
                let html = format!(
                    "<p>Hello</p><a href=\"https://one.example/\">{html}</a><a href=\"{html}\">x</a><a href='{html}'>y</a><a href={html}>z</a>"
                );
                let len = html.len();
                (html_message(&html), len)
            },
            |raw| {
                links(raw);
            },
            true,
        );
    }
}

// ---------------------------------------------------------------------------------------------
// The header's reading
// ---------------------------------------------------------------------------------------------

/// Messages whose headers hold a run of encoded-word starts and ends of about `n` bytes, in a
/// field the walk must read (`true`) or one it may pass over (`false`).
fn header_messages(n: usize) -> Vec<(&'static str, Vec<u8>, usize, bool)> {
    let runs = word_runs(n);
    let folded = word_runs_folded(n);
    let plain = "Content-Type: text/plain; charset=UTF-8\r\n\r\nA body.\r\n";
    let mut out = Vec::new();
    out.push(("a subject on one line", format!("{HEAD}Subject:{runs}\r\n{plain}"), runs.len(), false));
    out.push(("a subject folded", format!("{HEAD}Subject:{folded}\r\n{plain}"), runs.len(), false));
    out.push((
        "a field of its own on one line, and folded",
        format!("{HEAD}Subject: Hello\r\nX-Note:{runs}\r\nX-Other:{folded}\r\n{plain}"),
        runs.len(),
        false,
    ));
    out.push((
        "the top part's type",
        format!("{HEAD}Subject: Hello\r\nContent-Type: text/plain; charset=UTF-8; x=\"{runs}\"\r\n\r\nA body.\r\n"),
        runs.len(),
        true,
    ));
    out.push((
        "a part's file name, one level down",
        format!(
            "{HEAD}Subject: Hello\r\nContent-Type: multipart/mixed; boundary=\"b1\"\r\n\r\n--b1\r\n{plain}--b1\r\n\
             Content-Type: application/octet-stream\r\nContent-Disposition: attachment; filename=\"{folded}\"\r\nX-Note:{runs}\r\n\r\n\
             AAAA\r\n--b1--\r\n"
        ),
        runs.len(),
        true,
    ));
    let parts: String = (0..8)
        .map(|i| format!("--b2\r\nContent-Type: text/plain; charset=UTF-8\r\nX-Part-{i}:{}\r\n\r\nPart {i}.\r\n", word_runs(n / 8)))
        .collect();
    out.push((
        "eight parts each with its own run",
        format!("{HEAD}Subject: Hello\r\nContent-Type: multipart/mixed; boundary=\"b2\"\r\n\r\n{parts}--b2--\r\n"),
        runs.len(),
        false,
    ));
    out.into_iter().map(|(w, raw, len, whole)| (w, raw.into_bytes(), len, whole)).collect()
}

#[test]
fn cm8_the_walk_reads_every_part_s_header_in_steps_that_grow_with_its_size() {
    // Since CM8 v2.0.221 (2026-11-29) a field past its bound is not read, so the growth of a part's
    // type and file name (the cases the walk must read whole) is measured within their bound, 2,048
    // bytes: from PART_FIELD_N and four times it. What lies past the bound is held by
    // `mail_engine/cm8_header_needed_only.rs`. The fields the walk passes over keep the sizes N.
    for (i, (what, _, _, whole)) in header_messages(N).into_iter().enumerate() {
        let from = if whole { PART_FIELD_N } else { N };
        grows_with_the_size_from(
            from,
            &format!("the walk of a message whose header holds runs of encoded-word starts and ends in {what}"),
            |n| {
                let (_, raw, len, _) = header_messages(n).swap_remove(i);
                if whole {
                    assert!(longest_field(&raw) <= 2048, "setup: {what} is within a part's field's bound ({} bytes)", longest_field(&raw));
                }
                (raw, len)
            },
            |raw| {
                message_text(raw);
            },
            whole,
        );
    }
}

#[test]
fn cm8_a_subject_is_read_in_steps_that_grow_with_its_size() {
    // Since CM8 v2.0.221 (2026-11-29) a field past its bound is not read whole (a subject is cut at
    // it), so the growth is measured within the bound, 4,096 bytes: from TOP_FIELD_N and four times
    // it. What lies past the bound is held by `mail_engine/cm8_header_needed_only.rs`.
    for (what, make) in [("on one line", word_runs as fn(usize) -> String), ("folded", word_runs_folded)] {
        grows_with_the_size_from(
            TOP_FIELD_N,
            &format!("the subject made of runs of encoded-word starts and ends, {what}"),
            |n| {
                let runs = make(n);
                let len = runs.trim().len();
                let raw = format!("{HEAD}Subject:{runs}\r\nContent-Type: text/plain\r\n\r\nA body.\r\n").into_bytes();
                assert!(longest_field(&raw) <= 4096, "setup: the subject is within its bound ({} bytes)", longest_field(&raw));
                (raw, len)
            },
            |raw| {
                let s = message_subject(raw);
                assert!(s.is_some(), "setup: the subject is read");
            },
            true,
        );
    }
}

#[test]
fn cm8_a_sender_s_name_is_read_in_steps_that_grow_with_its_size() {
    // Since CM8 v2.0.221 (2026-11-29) a field past its bound is not read (a From past it is as if
    // absent), so the growth is measured within the bound, 4,096 bytes: from TOP_FIELD_N and four
    // times it. What lies past the bound is held by `mail_engine/cm8_header_needed_only.rs`.
    for (what, make) in [("on one line", word_runs as fn(usize) -> String), ("folded", word_runs_folded)] {
        grows_with_the_size_from(
            TOP_FIELD_N,
            &format!("the sender's name made of runs of encoded-word starts and ends, {what}"),
            |n| {
                let runs = make(n);
                let len = runs.trim().len();
                let raw = format!(
                    "From: \"{runs}\" <sender@example.test>\r\nTo: person@one.test\r\nSubject: Hello\r\n\
                     Content-Type: text/plain\r\n\r\nA body.\r\n"
                )
                .into_bytes();
                assert!(longest_field(&raw) <= 4096, "setup: the From is within its bound ({} bytes)", longest_field(&raw));
                (raw, len)
            },
            |raw| {
                sender_name(raw);
            },
            true,
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Ordinary encoded words, still read
// ---------------------------------------------------------------------------------------------

fn with_subject(subject: &str) -> Vec<u8> {
    format!("{HEAD}Subject: {subject}\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nA body.\r\n").into_bytes()
}

#[test]
fn cm8_ordinary_encoded_words_are_still_read_in_a_subject_a_sender_s_name_and_a_file_name() {
    for (written, read) in [
        ("=?utf-8?Q?Caf=C3=A9_au_lait?=", "Café au lait"),
        ("=?UTF-8?q?r=C3=A9union?= du lundi", "réunion du lundi"),
        ("=?utf-8?B?SGVsbG8=?= =?utf-8?B?IHdvcmxk?=", "Hello world"),
        ("=?iso-8859-1?q?caf=E9?=", "café"),
        ("=?ISO-8859-1?B?Y2Fm6Q==?= noir", "café noir"),
        ("Lunch\r\n on Friday", "Lunch on Friday"),
        ("Price =? or ?= maybe", "Price =? or ?= maybe"),
        ("Plain words", "Plain words"),
    ] {
        assert_eq!(message_subject(&with_subject(written)).as_deref(), Some(read), "the subject {written:?} is read as {read:?}");
    }
    assert_eq!(message_subject(&format!("{HEAD}Content-Type: text/plain\r\n\r\nA body.\r\n").into_bytes()), None, "no subject, none read");

    let from = |name: &str| -> Vec<u8> {
        format!("From: {name} <renee@example.test>\r\nTo: person@one.test\r\nSubject: Hi\r\nContent-Type: text/plain\r\n\r\nHi.\r\n").into_bytes()
    };
    assert_eq!(sender_name(&from("=?utf-8?Q?Ren=C3=A9e_Dupont?=")).as_deref(), Some("Renée Dupont"), "an encoded sender's name is read");
    assert_eq!(sender_name(&from("Renée Dupont")).as_deref(), Some("Renée Dupont"), "a plain sender's name is read");

    let raw = format!(
        "{HEAD}Subject: Files\r\nContent-Type: multipart/mixed; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nSee attached.\r\n\
         --b\r\nContent-Type: =?utf-8?Q?text/plain?=\r\nContent-Disposition: attachment; filename=\"=?utf-8?Q?r=C3=A9sum=C3=A9.txt?=\"\r\n\r\nCV\r\n--b--\r\n"
    )
    .into_bytes();
    let t = message_text(&raw);
    assert_eq!(t.body, Body::Text("See attached.".into()), "the body is the first plain part");
    assert_eq!(t.attachments.len(), 1, "one attachment: {:?}", t.attachments);
    assert_eq!(t.attachments[0].name.as_deref(), Some("résumé.txt"), "an encoded file name is read");
    assert_eq!(t.attachments[0].content_type, "text/plain", "a type written as an encoded word is read");
}
