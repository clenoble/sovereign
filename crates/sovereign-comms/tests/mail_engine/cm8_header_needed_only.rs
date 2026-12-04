//! **CM8 — only what is needed is read from a header; the rest is ignored** (spec ch. 13, C-COMMS,
//! CM8, read at v2.0.221):
//!
//! «
//! - **Only what is needed is read from a header; the rest is ignored** (the project owner,
//!   2026-11-29: « seulement chercher dans l'en-tête ce dont il a besoins, et juste ignoré le reste »):
//!   - in a part's header, three fields and no other: its type (with its boundary and its charset),
//!     its transfer encoding, its disposition (with the file's name);
//!   - at a message's top, the fields the code uses and no other: `From`, `To`, `Cc`, `Bcc`,
//!     `Subject`, `Date`, `Message-ID`, `In-Reply-To`, `References` and `Authentication-Results`;
//!   - a field not listed is never decoded nor handed to any reader: it is skipped to its end,
//!     whatever its size;
//!   - in a value, only the needed parameters are read, the first occurrence of each, in one pass, by
//!     Sovereign's own reader; the rest of the value is not looked at. A file's name written in pieces
//!     is read when its pieces are ten or fewer, in that one pass; otherwise the attachment is listed
//!     with no name;
//!   - the mail parser leaves the reading path: […] the one call kept is the date's, handed the `Date`
//!     value only, within its bound.
//! - **Every field read has a bound on its length, and every list read from a field a bound on its
//!   items:** 2,048 bytes for each of a part's three fields; 4,096 bytes for a listed top field, the
//!   date's 256; 100 addresses read from each of `To`, `Cc` and `Bcc`; 100 message ids read from
//!   `References`. One of a part's three fields past its bound makes the message one that cannot be
//!   read safely (below); any other listed field past its bound is read up to it and the rest
//!   ignored, with nothing said, so that an honest long thread stays readable. […] Decision made by
//!   Claude Fable 5.2 (2026-11-29), based on principles set by the project owner (2026-11-14). »
//!
//! **And its correction, decided before these tests** (by delegation, 2026-11-29; CM8's line is to be
//! changed by the contract's author to match; these tests follow the correction): **a value the bound
//! cut is never interpreted.**
//! - (a) a field that says who sent or received a message or gives its verdict (`From`, `To`, `Cc`,
//!   `Bcc`, `Authentication-Results`) and the ids `Message-ID`, `In-Reply-To`: longer than its bound,
//!   it keeps its place (CM8 at v2.0.224: which occurrence is read is decided first, then its bound is
//!   applied; no other occurrence takes its place), and its value is not read: the provider's line
//!   leaves the message not verified, a `From` leaves it with no sender, a recipient field gives no
//!   address, an id gives none; nothing said;
//! - (b) a list of whole items (`References`, and the addresses of `To`, `Cc`, `Bcc` when the field is
//!   within its bound): the whole items within the bounds are read, an item the bound cuts is dropped;
//! - (c) a text only shown (`Subject`): cut at the bound, on a character;
//! - (d) `Date` past its bound: not read;
//! - (e) a part's three fields past their bound: the message cannot be read safely.
//!
//! The mail parser's leaving the reading path, but for the date, is held by a source scan:
//! `crates/sovereign-comms/tests/mail_parser_off_the_reading_path.rs`. The earlier rounds' tests of
//! CM8 (`cm8_text.rs`, `cm8_hostile.rs`, `cm8_line_ends.rs`, `../mail_reading_cost.rs`) hold that
//! ordinary mail still reads as before.
//!
//! **What this file holds:**
//! - an unlisted field, at the top or in a part's header, short or of a mebibyte, on one line or
//!   folded, one or thousands of them: the readings count the same steps (within a constant), and
//!   nothing written in it reaches any reading (the text, the links, the attachments, the subject,
//!   the sender's name and address); through the fetch, nothing of it reaches the ingest, the stored
//!   subject, the stored sender or what the assistant is given;
//! - a parameter list of any length in a part's field costs that field's bound at most: the steps of
//!   a message whose type or disposition holds a list of four kibibytes and one of a mebibyte differ
//!   by a constant; the first occurrence of each needed parameter (the charset, the boundary, the
//!   file's name) is the one used;
//! - a file's name in ten pieces is read, in eleven the attachment is listed with no name;
//! - each bound's two sides: a part's type, transfer encoding and disposition at their bound are read,
//!   past it the message cannot be read safely (at the top and one level down; through the fetch, the
//!   stored message says so) (e); a subject past its bound is cut at it, on a character, the message
//!   read as any other (c); a `Date` within its bound places her Sent copy, one byte past it is not
//!   read (d); a `From`, a `To`, an `Authentication-Results`, a `Message-ID` or an `In-Reply-To` at its
//!   bound is read, one byte past it keeps its place and its value is not read (a); a provider's line and a `From` cut by
//!   their bounds never give a verified sender, whatever the bound would leave of a domain (a); the
//!   hundredth address of `To`, `Cc` and `Bcc` is read and the hundred-and-first is not; the hundredth
//!   id of `References` threads a reply and the hundred-and-first does not, while a thread still
//!   threads by the ids within the bound, a `References` longer than its bound included, and an id
//!   the bound cuts is dropped (b).
//!
//! **Readings of these tests', not the contract's words** (the implementer may report one as wrong,
//! not edit it):
//! - **A field's length.** The contract does not say whether a field's length counts its name, its
//!   colon, the white space after it, its folding or its final line end. These tests hold each bound
//!   so that every one of those readings agrees: « at the bound » is a field whose whole line, from its
//!   name to its final CR LF included, is the bound's bytes; « past the bound » is a field whose value
//!   alone, without the white space around it, is the bound plus one. Each side is exact for one
//!   reading (the first for the whole line, the second for the value) and holds for all; a field's
//!   value is on one line in these tests, so that folding decides nothing.
//! - **« Cannot be read safely »**: the walk says a bound reached (`Body::BoundReached`, whichever
//!   bound: a new one may be added for it), and the store keeps the message as one that cannot be read
//!   safely (`StoredMessage::unsafe_to_read`); its readings show nothing of what lies past the field.
//! - **« Cut at the bound, on a character »** (c): a subject past its bound is shown as its first
//!   bytes, at least the bound less the field's name, colon and line end (sixteen bytes allowed), at
//!   most the bound; its last byte is not shown; where the bound falls inside a character, the cut is
//!   before it (no U+FFFD, and what is shown is the start of what was written); the message is read as
//!   any other (its body shown, not one that cannot be read safely).
//! - **« Past its bound, its value not read »** (a; CM8 at v2.0.224: an occurrence past its bound keeps
//!   its place, with its effect: not verified, no sender, no address, no id, no date): a `From` past its
//!   bound gives no sender's name or address, and the store keeps the sender not verified with no
//!   address; an `Authentication-Results` past its bound verifies no one; a `To` past its bound counts no
//!   address; a `Message-ID` or an `In-Reply-To` past its bound joins no reply. Each is written with its
//!   meaning at its start and a comment after it, so that a reading up to the bound would still find it:
//!   only « its value not read » holds. A second occurrence beside one past its bound is held in
//!   `cm8_two_steps.rs`.
//! - **A provider's line and a `From` cut by their bounds** (a): a pass for
//!   `bank.example.attacker.example` and a `From` at `ceo@bank.example.attacker.example`, each placed so
//!   that the bound, read as the value's bytes, falls just after `bank.example`: never verified, never
//!   the address `ceo@bank.example`, and no contact made for it; nor when only one of the two is cut.
//! - **An id the bound cuts is dropped** (b): a `References` of long ids, longer than its bound, its
//!   parent's id first: the reply joins its parent; the same with the parent's id as the item the bound
//!   cuts, written `<parent.example>` around a parent whose id is the part before the bound: the reply
//!   does not join it.
//! - **The date's bound** (d), seen where the date is used: her Sent copy whose server gave no date is
//!   placed by its `Date` (CM18). The date is written after words the date's reading passes over
//!   (`x x … 25 Nov 2026`), so that its last byte, the year's last digit, is the field's last: within
//!   the bound it places the copy in the window; one byte past, the date is not read and the copy is
//!   not placed. Past it too, a whole date first and a comment after it, so that a reading up to the
//!   bound would still find the date: not placed either. The `Date` is read by the mail parser's date
//!   call (the contract keeps it), and that call passes over words that are not a day, as it does today.
//! - **The lists' bounds**, seen where the lists are used: the addresses of her Sent copy count as her
//!   acts towards a contact (CM18), so the hundredth address of a field counts and the
//!   hundred-and-first does not; a `References` id joins a reply to the message it names (CM16), so the
//!   hundredth joins and the hundred-and-first does not. « 100 addresses read from each of `To`, `Cc`
//!   and `Bcc` »: each field has its own hundred.
//! - **A file's name in pieces** is RFC 2231's (`filename*0=`, `filename*1=`, … and their extended
//!   form `filename*0*=utf-8''…`), read in the disposition, its pieces joined in their order; « ten
//!   pieces or fewer » counts the pieces written, numbered from 0.
//! - **The first occurrence of each needed parameter**: in one value, two `charset`, two `boundary`,
//!   two `filename`: the first written is the one used.
//! - **« Costs nothing », « costs its bound at most »**, in steps (`reading_steps`, below), never a
//!   clock: a mebibyte against a kibibyte of an unlisted field, the steps of the readings differ by at
//!   most `SKIP_ALLOWANCE`; a mebibyte against four kibibytes of a parameter list in a part's field,
//!   at most `LIST_ALLOWANCE`, and no more than `GROWTH` times the field's bound over a message whose
//!   field is ordinary. The readings counted for an unlisted field: the walk (`message_text`), the
//!   links (`links`), the subject (`message_subject`), the sender's name and address (`sender_name`,
//!   `sender_address`); for a parameter list, the walk.
//!
//! **The seam this file reads, made precise** (module `sovereign_comms::mail`, mail feature; no new
//! function):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `reading_steps` | `pub fn reading_steps() -> u64`, as `mail_reading_cost.rs` names it | as there, and: **a field skipped (one not listed, at the top or in a part's header) counts no step**, whatever its length; the steps of a listed field are those of reading its value up to its bound |
//!
//! and, as they are: `message_text`, `links`, `message_subject`, `sender_name`, `sender_address`,
//! `verdict`, `Verdict`, `Body`, `StoredBody`, `MailStore::{messages, subject, attachment_names,
//! contacts, inbox, conversations}`,
//! `StoredMessage::{sender, unsafe_to_read}`, `MailSource for MailStore`, `EmailChannel::with_mail_ingest`.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use chrono::Utc;
use sovereign_comms::mail::{
    links, message_subject, message_text, reading_steps, sender_address, sender_name, verdict, Body, MessageText, Sender, StoredBody, Verdict,
};
use sovereign_comms::mail_for_model::{MailBody, MailSource};

use crate::cm16_threads::{conversation_of, members_of};
use crate::ingest_hook::*;
use crate::l4b_support::*;
use crate::support::*;

// ---------------------------------------------------------------------------------------------
// The bounds, as the contract writes them
// ---------------------------------------------------------------------------------------------

/// Each of a part's three fields.
const PART_FIELD_BOUND: usize = 2_048;
/// A listed top field.
const TOP_FIELD_BOUND: usize = 4_096;
/// The `Date`.
const DATE_BOUND: usize = 256;
/// Addresses read from each of `To`, `Cc` and `Bcc`.
const ADDRESS_BOUND: usize = 100;
/// Ids read from `References`.
const REFERENCES_BOUND: usize = 100;

// ---------------------------------------------------------------------------------------------
// Counting
// ---------------------------------------------------------------------------------------------

/// How far the steps for a mebibyte of an unlisted field may stand above those for a kibibyte.
const SKIP_ALLOWANCE: u64 = 4_096;
/// How far the steps for a mebibyte of a parameter list may stand above those for four kibibytes.
const LIST_ALLOWANCE: u64 = 2_048;
/// How many times a part's field's bound its reading may cost over an ordinary field's.
const GROWTH: u64 = 6;

const KIB: usize = 1024;
const MIB: usize = 1024 * 1024;

/// `f`'s result and the steps it took on this thread.
fn counted<T>(f: impl FnOnce() -> T) -> (T, u64) {
    let before = reading_steps();
    let t = f();
    let after = reading_steps();
    assert!(after >= before, "reading_steps never decreases: {before} then {after}");
    (t, after - before)
}

/// What every reading of a message gives, and the steps they took together.
#[derive(Debug, PartialEq)]
struct Readings {
    body: Body,
    attachments: Vec<(Option<String>, String, u64)>,
    links: Vec<(String, String)>,
    subject: Option<String>,
    sender_name: Option<String>,
    sender_address: Option<String>,
}

fn all_readings(raw: &[u8]) -> (Readings, u64) {
    counted(|| {
        let MessageText { body, attachments } = message_text(raw);
        Readings {
            body,
            attachments: attachments.into_iter().map(|a| (a.name, a.content_type, a.size)).collect(),
            links: links(raw),
            subject: message_subject(raw),
            sender_name: sender_name(raw),
            sender_address: sender_address(raw),
        }
    })
}

/// Every text the readings gave, joined, to look for what must not be in it.
fn shown(r: &Readings) -> String {
    let mut out = format!("{:?}\n", r.body);
    for (name, ty, _) in &r.attachments {
        out.push_str(&format!("{name:?} {ty}\n"));
    }
    for (t, a) in &r.links {
        out.push_str(&format!("{t} {a}\n"));
    }
    out.push_str(&format!("{:?} {:?} {:?}", r.subject, r.sender_name, r.sender_address));
    out
}

fn unsafe_body(t: &MessageText) -> bool {
    matches!(t.body, Body::BoundReached(_))
}

// ---------------------------------------------------------------------------------------------
// Messages
// ---------------------------------------------------------------------------------------------

const HEAD: &str = "From: A Sender <sender@example.test>\r\nTo: person@one.test\r\nSubject: An ordinary subject\r\n\
                    Date: Mon, 23 Nov 2026 10:00:00 +0000\r\nMIME-Version: 1.0\r\nMessage-ID: <header@example.test>\r\n";

const HTML_BODY: &str = "<p>The listed text.</p><a href=\"https://listed.example/\">Listed link</a>";

/// What a sender writes in an unlisted field, about `n` bytes: words, encoded words, markup and
/// things that look like listed fields, each marked so that a reading that shows any of it is seen.
fn unlisted_value(n: usize) -> String {
    let unit = "UNLISTEDMARK =?utf-8?Q?UNLISTEDWORD?= <a href=\"https://unlisted.example/\">UNLISTEDLINK</a> \
                Subject: UNLISTEDSUBJECT From: Unlisted <unlisted@unlisted.example> boundary=\"unlisted\" filename=\"unlisted.txt\" ";
    let mut v = unit.repeat(n / unit.len() + 1);
    v.truncate(n);
    v.trim_end().to_string()
}

/// The same, folded into lines of about seventy bytes.
fn folded(v: &str) -> String {
    let mut out = String::with_capacity(v.len() + v.len() / 30);
    let mut col = 0;
    for ch in v.chars() {
        if col >= 70 && ch == ' ' {
            out.push_str("\r\n");
            col = 0;
        }
        out.push(ch);
        col += 1;
    }
    out
}

fn unlisted_marks() -> [&'static str; 3] {
    ["UNLISTED", "unlisted.example", "unlisted.txt"]
}

/// Messages carrying about `n` bytes of unlisted fields, each in another place.
fn unlisted_messages(n: usize) -> Vec<(&'static str, Vec<u8>)> {
    let v = unlisted_value(n);
    let html = format!("Content-Type: text/html; charset=UTF-8\r\n\r\n{HTML_BODY}\r\n");
    let many: String = {
        // Received fields of about a hundred bytes each, as servers prepend them.
        let one = unlisted_value(100);
        (0..(n / 110).max(1)).map(|i| format!("Received: from relay{i}.example.test {one}\r\n")).collect()
    };
    let out = vec![
        ("one unlisted field at the top, on one line", format!("{HEAD}X-Unlisted: {v}\r\n{html}")),
        ("one unlisted field at the top, folded", format!("{HEAD}X-Unlisted: {}\r\n{html}", folded(&v))),
        ("many unlisted fields at the top", format!("{many}{HEAD}{html}")),
        ("an unlisted field named like a listed one", format!("{HEAD}Subjects: {v}\r\nContent-Typed: {v}\r\nX-Subject: {v}\r\n{html}")),
        (
            "an unlisted field in a part's header, one level down",
            format!(
                "{HEAD}Content-Type: multipart/mixed; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: text/html; charset=UTF-8\r\n\
                 X-Part-Note: {v}\r\n\r\n{HTML_BODY}\r\n--b\r\nContent-Type: application/pdf\r\n\
                 Content-Description: {}\r\nContent-Disposition: attachment; filename=\"report.pdf\"\r\n\
                 Content-Transfer-Encoding: base64\r\n\r\nJVBERi0xLjQK\r\n--b--\r\n",
                folded(&v)
            ),
        ),
    ];
    out.into_iter().map(|(w, s)| (w, s.into_bytes())).collect()
}

/// A field `name` whose whole line, its final CR LF included, is `total` bytes: `prefix` then
/// `fill` repeated, then `suffix`.
fn field_whole(name: &str, prefix: &str, fill: char, suffix: &str, total: usize) -> String {
    let fixed = name.len() + 2 + prefix.len() + suffix.len() + 2;
    assert!(total > fixed, "setup: the field fits its length");
    let f = format!("{name}: {prefix}{}{suffix}\r\n", fill.to_string().repeat(total - fixed));
    assert_eq!(f.len(), total, "setup: the field's whole line is {total} bytes");
    f
}

/// A field `name` whose value alone, without the white space around it, is `value_len` bytes.
fn field_value(name: &str, prefix: &str, fill: char, suffix: &str, value_len: usize) -> String {
    let fixed = prefix.len() + suffix.len();
    assert!(value_len > fixed, "setup: the value fits its length");
    let v = format!("{prefix}{}{suffix}", fill.to_string().repeat(value_len - fixed));
    assert_eq!(v.trim().len(), value_len, "setup: the value is {value_len} bytes");
    format!("{name}: {v}\r\n")
}

/// The two sides of a bound for one field: the field at it, and one byte past it.
fn both_sides(name: &str, prefix: &str, fill: char, suffix: &str, bound: usize) -> (String, String) {
    (field_whole(name, prefix, fill, suffix, bound), field_value(name, prefix, fill, suffix, bound + 1))
}

/// A part's three fields, each with its two sides: (what, at the bound, past it), as `field`s to
/// put in a part's header whose other fields `others` complete.
fn part_fields() -> Vec<(&'static str, String, String, &'static str)> {
    let (ct_at, ct_past) = both_sides("Content-Type", "text/plain; charset=UTF-8; x=\"", 'a', "\"", PART_FIELD_BOUND);
    let (te_at, te_past) = both_sides("Content-Transfer-Encoding", "7bit (", 'a', ")", PART_FIELD_BOUND);
    let (cd_at, cd_past) = both_sides("Content-Disposition", "attachment; filename=\"report.pdf\"; x=\"", 'a', "\"", PART_FIELD_BOUND);
    vec![
        ("the type", ct_at, ct_past, ""),
        ("the transfer encoding", te_at, te_past, "Content-Type: text/plain; charset=UTF-8\r\n"),
        ("the disposition", cd_at, cd_past, "Content-Type: application/pdf\r\n"),
    ]
}

/// A message whose top part's header is `fields`, its body `PARTMARK`.
fn at_the_top(fields: &str) -> Vec<u8> {
    format!("{HEAD}{fields}\r\nPARTMARK past the header\r\n").into_bytes()
}

/// A message whose second part's header is `fields`, its first part plain text.
fn one_level_down(fields: &str) -> Vec<u8> {
    format!(
        "{HEAD}Content-Type: multipart/mixed; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\n\
         The first part.\r\n--b\r\n{fields}\r\nPARTMARK past the header\r\n--b--\r\n"
    )
    .into_bytes()
}

// ---------------------------------------------------------------------------------------------
// An unlisted field
// ---------------------------------------------------------------------------------------------

/// CM8: « a field not listed is never decoded nor handed to any reader: it is skipped to its end,
/// whatever its size ».
#[test]
fn cm8_an_unlisted_field_of_any_size_costs_nothing_and_reaches_no_reading() {
    let small = unlisted_messages(KIB);
    let large = unlisted_messages(MIB);
    for ((what, s), (_, l)) in small.iter().zip(large.iter()) {
        assert!(l.len() > s.len() + MIB / 2, "setup: {what}: the larger message holds a mebibyte more");
        let (rs, ss) = all_readings(s);
        let (rl, sl) = all_readings(l);
        assert!(
            sl <= ss + SKIP_ALLOWANCE,
            "{what}: the readings took {ss} steps with a kibibyte of unlisted fields and {sl} with a mebibyte (at most {}): \
             an unlisted field is skipped whatever its size (CM8)",
            ss + SKIP_ALLOWANCE
        );
        assert_eq!(rl, rs, "{what}: the readings differ with the unlisted field's size: it was read");
        for r in [&rs, &rl] {
            let text = shown(r);
            for mark in unlisted_marks() {
                assert!(!text.contains(mark), "{what}: a reading shows {mark:?}, written in an unlisted field: {text}");
            }
            assert!(matches!(&r.body, Body::Text(t) if t.contains("The listed text.")), "{what}: the body is still read: {:?}", r.body);
            assert_eq!(r.links, vec![("Listed link".to_string(), "https://listed.example/".to_string())], "{what}: the links are still read");
            assert_eq!(r.subject.as_deref(), Some("An ordinary subject"), "{what}: the subject is still read");
            assert_eq!(r.sender_name.as_deref(), Some("A Sender"), "{what}: the sender's name is still read");
            assert_eq!(r.sender_address.as_deref(), Some("sender@example.test"), "{what}: the sender's address is still read");
        }
    }
}

/// CM8, through the fetch: nothing of an unlisted field reaches the ingest, the stored subject or
/// sender, or what the assistant is given.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8_nothing_of_an_unlisted_field_reaches_the_ingest_the_store_or_the_assistant() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let mut delivered = Vec::new();
    for (i, (what, raw)) in unlisted_messages(64 * KIB).into_iter().enumerate() {
        // Each message findable by a marker of its own, written in its body only.
        let raw = String::from_utf8(raw).unwrap().replace("The listed text.", &format!("The listed text, cm8u {i}."));
        one.deliver(USER_ONE, "INBOX", raw.as_bytes(), ago(3));
        delivered.push((what, format!("cm8u {i}")));
    }
    let device = Device::new("cm8-unlisted", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let hook = FakeIngest::new(&[EMAIL_VALUE]);
    ingested(persona.account(one, USER_ONE), hook.clone()).sync().await;

    for c in hook.calls() {
        for mark in unlisted_marks() {
            assert!(!c.text.contains(mark), "the ingest was given {mark:?}, written in an unlisted field: {:?}", c.text);
        }
    }
    for (what, marker) in &delivered {
        let m = the_stored(&persona.store, marker);
        assert!(!m.unsafe_to_read, "{what}: an unlisted field made the message one that cannot be read safely");
        assert_eq!(m.sender, Sender::NotVerified { address: Some("sender@example.test".into()) }, "{what}: the stored sender");
        match persona.store.subject(&m.identity) {
            Some(StoredBody::Tokenised(s)) => {
                assert_eq!(s, "An ordinary subject", "{what}: the stored subject");
            }
            other => panic!("{what}: the stored subject is not the subject, tokenised: {other:?}"),
        }
        for n in persona.store.attachment_names(&m.identity).unwrap_or_default() {
            if let StoredBody::Tokenised(t) = n {
                for mark in unlisted_marks() {
                    assert!(!t.contains(mark), "{what}: a stored attachment's name holds {mark:?}: {t:?}");
                }
            }
        }
    }
    for m in persona.store.search_mail("") {
        let text = match &m.body {
            MailBody::Tokenised(s) | MailBody::NotScanned(s) | MailBody::InPlace(s) => s.clone(),
        };
        for mark in unlisted_marks() {
            assert!(!text.contains(mark), "what the assistant is given holds {mark:?}, written in an unlisted field: {text:?}");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// A parameter list
// ---------------------------------------------------------------------------------------------

/// A part's field whose value runs to about `n` bytes of parameters, in four ways: pieces of a file's
/// name, a needed parameter repeated, parameters not needed, and both kinds mixed. (what, fields)
fn listed_with_parameters(n: usize) -> Vec<(&'static str, String)> {
    let run = |unit: &dyn Fn(usize) -> String| {
        let mut s = String::new();
        let mut i = 1;
        while s.len() < n {
            s.push_str(&unit(i));
            i += 1;
        }
        s
    };
    vec![
        (
            "a disposition holding a file's name in many pieces",
            format!(
                "Content-Type: application/pdf\r\nContent-Disposition: attachment; filename*0*=utf-8''first{}\r\n",
                run(&|i| format!("; filename*{i}*=piece%20{i}"))
            ),
        ),
        (
            "a disposition repeating the file's name",
            format!("Content-Type: application/pdf\r\nContent-Disposition: attachment; filename=\"first.pdf\"{}\r\n", run(&|i| format!("; filename=\"again{i}.pdf\""))),
        ),
        ("a type repeating its charset", format!("Content-Type: text/plain; charset=UTF-8{}\r\n", run(&|i| format!("; charset=x-{i}")))),
        ("a type with parameters not needed", format!("Content-Type: text/plain; charset=UTF-8{}\r\n", run(&|i| format!("; p{i}=\"v{i}\"")))),
        (
            "a type mixing needed and not needed parameters",
            format!("Content-Type: text/plain; charset=UTF-8{}\r\n", run(&|i| format!("; name*{i}=n{i}; boundary=\"b{i}\"; q{i}=w"))),
        ),
    ]
}

/// CM8: « in a value, only the needed parameters are read, the first occurrence of each, in one
/// pass »; « 2,048 bytes for each of a part's three fields ».
#[test]
fn cm8_a_parameter_list_of_any_length_costs_a_part_s_field_its_bound_at_most() {
    let ordinary = |what: &str| -> String {
        if what.contains("disposition") {
            "Content-Type: application/pdf\r\nContent-Disposition: attachment; filename=\"first.pdf\"\r\n".into()
        } else {
            "Content-Type: text/plain; charset=UTF-8\r\n".into()
        }
    };
    let short = listed_with_parameters(4 * KIB);
    let long = listed_with_parameters(MIB);
    let within = listed_with_parameters(PART_FIELD_BOUND - 600);
    for (place, make) in [("at the top", at_the_top as fn(&str) -> Vec<u8>), ("one level down", one_level_down)] {
        for (((what, s), (_, l)), (_, w)) in short.iter().zip(long.iter()).zip(within.iter()) {
            let (_, base) = counted(|| message_text(&make(&ordinary(what))));
            let (ts, ss) = counted(|| message_text(&make(s)));
            let (tl, sl) = counted(|| message_text(&make(l)));
            assert!(unsafe_body(&ts) && unsafe_body(&tl), "{what}, {place}: a part's field past its bound, the message cannot be read safely: {:?}, {:?}", ts.body, tl.body);
            assert!(
                sl <= ss + LIST_ALLOWANCE,
                "{what}, {place}: the walk took {ss} steps over four kibibytes of parameters and {sl} over a mebibyte (at most {}): \
                 a part's field costs its bound at most (CM8)",
                ss + LIST_ALLOWANCE
            );
            assert!(
                sl <= base + GROWTH * PART_FIELD_BOUND as u64,
                "{what}, {place}: a mebibyte of parameters took {sl} steps of the walk, an ordinary field {base} (at most {} more)",
                GROWTH * PART_FIELD_BOUND as u64
            );
            // Within the bound, the list is read, in one pass.
            let (tw, sw) = counted(|| message_text(&make(w)));
            assert!(!matches!(tw.body, Body::BoundReached(_)), "{what}, {place}: a field within its bound is read: {:?}", tw.body);
            assert!(
                sw <= base + GROWTH * PART_FIELD_BOUND as u64,
                "{what}, {place}: a list within the bound took {sw} steps of the walk, an ordinary field {base} (at most {} more): \
                 one pass",
                GROWTH * PART_FIELD_BOUND as u64
            );
        }
    }
}

/// CM8: « the first occurrence of each » needed parameter.
#[test]
fn cm8_the_first_occurrence_of_each_needed_parameter_is_the_one_used() {
    // The charset: the body's bytes are « café » in ISO-8859-1, not UTF-8.
    let raw = at_the_top("Content-Type: text/plain; charset=ISO-8859-1; charset=UTF-8\r\nContent-Transfer-Encoding: 8bit\r\n");
    let raw = [&raw[..raw.len() - "PARTMARK past the header\r\n".len()], b"un caf\xe9\r\n"].concat();
    match message_text(&raw).body {
        Body::Text(t) => assert!(t.contains("un café"), "the first charset (ISO-8859-1) is not the one used: {t:?}"),
        other => panic!("the body is not read: {other:?}"),
    }

    // The boundary: the parts are delimited by the first one written.
    let raw = format!(
        "{HEAD}Content-Type: multipart/mixed; boundary=\"first\"; boundary=\"second\"\r\n\r\n--first\r\n\
         Content-Type: text/plain; charset=UTF-8\r\n\r\nFIRSTBOUNDARYTEXT\r\n--first--\r\n"
    );
    assert_eq!(message_text(raw.as_bytes()).body, Body::Text("FIRSTBOUNDARYTEXT".into()), "the first boundary is not the one used");

    // The file's name.
    let raw = one_level_down("Content-Type: application/pdf\r\nContent-Disposition: attachment; filename=\"first.pdf\"; filename=\"second.pdf\"\r\n");
    let t = message_text(&raw);
    assert_eq!(t.attachments.len(), 1, "the attachment is listed: {:?}", t.attachments);
    assert_eq!(t.attachments[0].name.as_deref(), Some("first.pdf"), "the first file name is not the one used");
}

// ---------------------------------------------------------------------------------------------
// A file's name in pieces
// ---------------------------------------------------------------------------------------------

/// CM8: « A file's name written in pieces is read when its pieces are ten or fewer, in that one pass;
/// otherwise the attachment is listed with no name ».
#[test]
fn cm8_a_file_name_in_ten_pieces_is_read_and_in_eleven_the_attachment_has_no_name() {
    let plain = |k: usize| -> String { (0..k).map(|i| format!("; filename*{i}=\"p{i}-\"")).collect() };
    let extended = |k: usize| -> String {
        (0..k).map(|i| if i == 0 { "; filename*0*=utf-8''caf%C3%A9-".to_string() } else { format!("; filename*{i}*=p{i}-") }).collect()
    };
    let named = |k: usize, first: &str| -> String { std::iter::once(first.to_string()).chain((1..k).map(|i| format!("p{i}-"))).collect() };
    for (how, pieces, first) in [("plain", plain as fn(usize) -> String, "p0-"), ("extended", extended, "café-")] {
        for (k, expected) in [(10usize, Some(named(10, first))), (11, None)] {
            let raw = one_level_down(&format!(
                "Content-Type: application/octet-stream\r\nContent-Disposition: attachment{}\r\n",
                pieces(k)
            ));
            let t = message_text(&raw);
            assert_eq!(t.body, Body::Text("The first part.".into()), "{how}, {k} pieces: the message is read as any other: {:?}", t.body);
            assert_eq!(t.attachments.len(), 1, "{how}, {k} pieces: the attachment is listed: {:?}", t.attachments);
            assert_eq!(t.attachments[0].name, expected, "{how}, {k} pieces: the file's name");
            assert_eq!(t.attachments[0].size, "PARTMARK past the header".len() as u64, "{how}, {k} pieces: the attachment's size");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Each bound's two sides
// ---------------------------------------------------------------------------------------------

/// CM8: « 2,048 bytes for each of a part's three fields »; « One of a part's three fields past its
/// bound makes the message one that cannot be read safely ».
#[test]
fn cm8_a_part_s_field_at_its_bound_is_read_and_past_it_the_message_cannot_be_read_safely() {
    for (what, at, past, others) in part_fields() {
        for (place, make) in [("at the top", at_the_top as fn(&str) -> Vec<u8>), ("one level down", one_level_down)] {
            if what == "the disposition" && place == "at the top" {
                // A disposition at the top is held one level down, where attachments are.
                continue;
            }
            let t = message_text(&make(&format!("{others}{at}")));
            assert!(!unsafe_body(&t), "{what}, {place}: a field at its bound ({PART_FIELD_BOUND} bytes) is read: {:?}", t.body);
            if what == "the disposition" {
                assert_eq!(t.attachments.len(), 1, "{what}, {place}: the attachment is listed: {:?}", t.attachments);
                assert_eq!(t.attachments[0].name.as_deref(), Some("report.pdf"), "{what}, {place}: its file's name is read");
            }
            if what == "the type" && place == "at the top" {
                assert!(matches!(&t.body, Body::Text(s) if s.contains("PARTMARK")), "{what}, {place}: the part is read: {:?}", t.body);
            }

            let t = message_text(&make(&format!("{others}{past}")));
            assert!(unsafe_body(&t), "{what}, {place}: a field one byte past its bound makes the message one that cannot be read safely: {:?}", t.body);
            let text = format!("{:?} {:?}", t.body, t.attachments);
            assert!(!text.contains("PARTMARK"), "{what}, {place}: the part past the field is read: {text}");
            for l in links(&make(&format!("{others}{past}"))) {
                assert!(!l.0.contains("PARTMARK"), "{what}, {place}: a link of the part past the field: {l:?}");
            }
        }
    }
}

/// CM8: « 4,096 bytes for a listed top field »; corrected: a text only shown (`Subject`) past its
/// bound is cut at the bound, on a character, with nothing said.
#[test]
fn cm8_a_subject_past_its_bound_is_cut_at_it_on_a_character_with_nothing_said() {
    let (at, past) = both_sides("Subject", "S", 'S', "Z", TOP_FIELD_BOUND);
    let message = |subject: &str| -> Vec<u8> {
        format!(
            "From: A Sender <sender@example.test>\r\nTo: person@one.test\r\n{subject}Date: Mon, 23 Nov 2026 10:00:00 +0000\r\n\
             Message-ID: <subject@example.test>\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nThe body.\r\n"
        )
        .into_bytes()
    };
    let whole = at.trim_start_matches("Subject: ").trim_end().to_string();
    assert_eq!(message_subject(&message(&at)).as_deref(), Some(whole.as_str()), "a subject at its bound is read whole");
    let raw = message(&past);
    let s = message_subject(&raw).expect("a subject past its bound is still read");
    assert!(!s.contains('Z'), "a subject one byte past its bound shows its last byte: it was read past the bound ({} bytes)", s.len());
    assert!(s.bytes().all(|b| b == b'S'), "a subject past its bound shows its first bytes: {:?}…", &s[..s.len().min(40)]);
    assert!(
        s.len() <= TOP_FIELD_BOUND && s.len() >= TOP_FIELD_BOUND - 16,
        "a subject past its bound is read up to it: {} bytes shown, the bound {TOP_FIELD_BOUND}",
        s.len()
    );
    let t = message_text(&raw);
    assert_eq!(t.body, Body::Text("The body.\r\n".into()), "a subject past its bound says nothing: the message is read as any other");
    assert_eq!(sender_address(&raw).as_deref(), Some("sender@example.test"), "a subject past its bound: the fields after it are read");

    // The bound inside a character: « SS » then three-byte characters, so that the bound falls
    // inside one whether the value is counted with the space after the colon, without it, or as the
    // whole line from the field's name.
    let written = format!("SS{}", "€".repeat(TOP_FIELD_BOUND / 3 + 8));
    for offset in [0, 1, "Subject: ".len()] {
        assert!(!written.is_char_boundary(TOP_FIELD_BOUND - offset), "setup: the bound falls inside a character ({offset})");
    }
    let s = message_subject(&message(&format!("Subject: {written}\r\n"))).expect("a subject past its bound is still read");
    assert!(!s.contains('\u{FFFD}'), "a subject cut at its bound is cut inside a character: {:?}…", &s[s.len().saturating_sub(12)..]);
    assert!(written.starts_with(&s), "a subject cut at its bound shows other than the start of what was written");
    assert!(
        s.len() <= TOP_FIELD_BOUND && s.len() >= TOP_FIELD_BOUND - 16,
        "a subject past its bound is cut at it: {} bytes shown, the bound {TOP_FIELD_BOUND}",
        s.len()
    );
}

/// The value of a field `name` whose meaning is `meaning`, written first, then a comment of `fill`
/// so that the field's whole line is `total` bytes (at the bound) or its value alone `value_len`
/// bytes (past it).
fn with_comment_at(name: &str, meaning: &str, total: usize) -> String {
    field_whole(name, &format!("{meaning} ("), 'c', ")", total)
}

fn with_comment_past(name: &str, meaning: &str, value_len: usize) -> String {
    field_value(name, &format!("{meaning} ("), 'c', ")", value_len)
}

/// A received mail from Bank's address, with the header fields `fields` (whole lines) above the rest.
fn bank_mail(from_field: &str, ar_field: &str) -> Vec<u8> {
    format!(
        "{ar_field}{from_field}To: person@one.test\r\nSubject: Your account\r\nDate: Mon, 23 Nov 2026 10:00:00 +0000\r\n\
         Message-ID: <bank@bank.example>\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nThe body.\r\n"
    )
    .into_bytes()
}

const BANK_PASS: &str = "mx.one.test; dkim=pass header.d=bank.example header.s=s1; spf=pass smtp.mailfrom=bounces@bank.example; dmarc=pass (p=REJECT) header.from=bank.example";

/// CM8, corrected (a): a field that says who sent a message or gives its verdict, or an id, longer
/// than its bound is not read at all, as if absent; at its bound it is read.
#[test]
fn cm8_a_sender_s_field_or_a_provider_s_line_past_its_bound_is_read_as_absent() {
    let at_from = with_comment_at("From", "ceo@bank.example", TOP_FIELD_BOUND);
    let past_from = with_comment_past("From", "ceo@bank.example", TOP_FIELD_BOUND + 1);
    let at_ar = with_comment_at("Authentication-Results", BANK_PASS, TOP_FIELD_BOUND);
    let past_ar = with_comment_past("Authentication-Results", BANK_PASS, TOP_FIELD_BOUND + 1);
    let ok_ar = format!("Authentication-Results: {BANK_PASS}\r\n");
    let ok_from = "From: Bank <ceo@bank.example>\r\n";

    let raw = bank_mail(&at_from, &ok_ar);
    assert_eq!(sender_address(&raw).as_deref(), Some("ceo@bank.example"), "a From at its bound is read");
    assert_eq!(verdict(&raw, Some(PROVIDER_ONE)), Verdict::Verified, "a From at its bound, the provider's pass: verified");
    let raw = bank_mail(ok_from, &at_ar);
    assert_eq!(verdict(&raw, Some(PROVIDER_ONE)), Verdict::Verified, "a provider's line at its bound is read");

    let raw = bank_mail(&past_from, &ok_ar);
    assert_eq!(sender_address(&raw), None, "a From one byte past its bound is read: it is as if absent");
    assert_eq!(sender_name(&raw), None, "a From one byte past its bound gives a name");
    assert_eq!(verdict(&raw, Some(PROVIDER_ONE)), Verdict::NotVerified, "a From past its bound: the sender is not verified");
    assert_eq!(message_text(&raw).body, Body::Text("The body.\r\n".into()), "a From past its bound says nothing: the message is read");
    let raw = bank_mail(ok_from, &past_ar);
    assert_eq!(verdict(&raw, Some(PROVIDER_ONE)), Verdict::NotVerified, "a provider's line one byte past its bound is read");
    assert_eq!(sender_address(&raw).as_deref(), Some("ceo@bank.example"), "a provider's line past its bound: the From is still read");
}

/// CM8, corrected (a): a provider's line and a `From` cut by their bounds never give a verified
/// sender, whatever the bound would leave of a domain.
#[test]
fn cm8_a_provider_s_line_and_a_from_cut_by_their_bounds_never_give_a_verified_sender() {
    let (ar_cut, from_cut) = bank_cut_fields();
    let ok_ar = format!("Authentication-Results: {BANK_PASS}\r\n");
    let ok_from = "From: Bank <ceo@bank.example>\r\n";
    // The control: both whole and within their bounds, Bank is verified.
    assert_eq!(verdict(&bank_mail(ok_from, &ok_ar), Some(PROVIDER_ONE)), Verdict::Verified, "setup: Bank's own mail is verified");
    for (what, from_field, ar_field) in
        [("both cut", from_cut.as_str(), ar_cut.as_str()), ("the provider's line cut", ok_from, ar_cut.as_str()), ("the From cut", from_cut.as_str(), ok_ar.as_str())]
    {
        let raw = bank_mail(from_field, ar_field);
        assert_eq!(verdict(&raw, Some(PROVIDER_ONE)), Verdict::NotVerified, "{what}: a sender is verified from a field its bound cut");
        if from_field != ok_from {
            assert_eq!(sender_address(&raw), None, "{what}: a From cut by its bound is read (the bound would leave ceo@bank.example)");
        }
    }
}

/// A provider's line passing `bank.example.attacker.example` and a `From` at
/// `ceo@bank.example.attacker.example`, each placed so that the value's 4,096th byte is the last of
/// `bank.example`.
fn bank_cut_fields() -> (String, String) {
    let tail = ".attacker.example";
    let ar_head = "mx.one.test; dkim=pass header.d=bank.example.attacker.example header.s=s1; dmarc=pass (p=REJECT ";
    let ar_end = ") header.from=bank.example";
    let ar = format!("{ar_head}{}{ar_end}", "c".repeat(TOP_FIELD_BOUND - ar_head.len() - ar_end.len()));
    assert_eq!(ar.len(), TOP_FIELD_BOUND, "setup");
    let from_head = "(";
    let from_end = ") ceo@bank.example";
    let from = format!("{from_head}{}{from_end}", "c".repeat(TOP_FIELD_BOUND - from_head.len() - from_end.len()));
    assert_eq!(from.len(), TOP_FIELD_BOUND, "setup");
    (format!("Authentication-Results: {ar}{tail}\r\n"), format!("From: {from}{tail}\r\n"))
}

/// The same, through the fetch: the stored sender is not verified, with no address, and no contact
/// is made for Bank.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8_through_the_fetch_a_sender_cut_by_its_bound_is_stored_not_verified_and_makes_no_contact() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let (ar_cut, from_cut) = bank_cut_fields();
    let ok_ar = format!("Authentication-Results: {BANK_PASS}\r\n");
    let raw = |from: &str, ar: &str, marker: &str| String::from_utf8(bank_mail(from, ar)).unwrap().replace("The body.", &format!("The body, {marker}."));
    one.deliver(USER_ONE, "INBOX", raw(&from_cut, &ar_cut, "cm8s both cut").as_bytes(), ago(3));
    one.deliver(USER_ONE, "INBOX", raw("From: Bank <ceo@bank.example>\r\n", &ar_cut, "cm8s line cut").as_bytes(), ago(3));
    one.deliver(USER_ONE, "INBOX", raw(&from_cut, &ok_ar, "cm8s from cut").as_bytes(), ago(3));
    let device = Device::new("cm8-sender-cut", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    for marker in ["cm8s both cut", "cm8s from cut"] {
        assert_eq!(the_stored(&persona.store, marker).sender, Sender::NotVerified { address: None }, "{marker}: the stored sender");
    }
    assert_eq!(
        the_stored(&persona.store, "cm8s line cut").sender,
        Sender::NotVerified { address: Some("ceo@bank.example".into()) },
        "a provider's line cut by its bound verified the sender"
    );
    let contacts: Vec<String> = persona.store.contacts().into_iter().map(|c| c.address).collect();
    assert!(!contacts.iter().any(|a| a.contains("bank.example")), "a contact was made from fields cut by their bounds: {contacts:?}");
}

/// CM8, through the fetch: the part's fields past their bound make messages the store keeps as ones
/// that cannot be read safely, their fields at the bound do not; a subject past its bound is stored
/// read up to it, the message read.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8_through_the_fetch_a_part_s_field_past_its_bound_is_kept_as_unsafe_and_a_long_subject_is_cut() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let mut cases = Vec::new();
    for (i, (what, at, past, others)) in part_fields().into_iter().enumerate() {
        let at_marker = format!("cm8b at {i}");
        let past_marker = format!("cm8b past {i}");
        let with = |marker: &str, field: &str| -> Vec<u8> {
            String::from_utf8(one_level_down(&format!("{others}{field}"))).unwrap().replace("The first part.", &format!("The first part, {marker}.")).into_bytes()
        };
        one.deliver(USER_ONE, "INBOX", &with(&at_marker, &at), ago(3));
        one.deliver(USER_ONE, "INBOX", &with(&past_marker, &past), ago(3));
        cases.push((what, at_marker, past_marker));
    }
    let (_, past) = both_sides("Subject", "S", 'S', "Z", TOP_FIELD_BOUND);
    let long = format!(
        "From: A Sender <sender@example.test>\r\nTo: person@one.test\r\n{past}Date: {}\r\nMessage-ID: <cm8b-subject@example.test>\r\n\
         Content-Type: text/plain; charset=UTF-8\r\n\r\nThe body, cm8b long subject.\r\n",
        ago(3).to_rfc2822()
    );
    one.deliver(USER_ONE, "INBOX", long.as_bytes(), ago(3));

    let device = Device::new("cm8-bounds-fetch", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let hook = FakeIngest::new(&[EMAIL_VALUE]);
    ingested(persona.account(one, USER_ONE), hook.clone()).sync().await;

    for (what, at_marker, past_marker) in &cases {
        assert!(!the_stored(&persona.store, at_marker).unsafe_to_read, "{what} at its bound: the stored message can be read");
        assert!(the_stored(&persona.store, past_marker).unsafe_to_read, "{what} one byte past its bound: the stored message is not one that cannot be read safely");
    }
    for c in hook.calls() {
        assert!(!c.text.contains("PARTMARK"), "the ingest was given a part past a field beyond its bound: {:?}", c.text);
    }
    let m = the_stored(&persona.store, "cm8b long subject");
    assert!(!m.unsafe_to_read, "a subject past its bound says nothing: the message can be read");
    match persona.store.subject(&m.identity) {
        Some(StoredBody::Tokenised(s)) => {
            assert!(!s.contains('Z') && s.starts_with("SSSS"), "the stored subject is not read up to its bound: {} bytes, ends {:?}", s.len(), &s[s.len().saturating_sub(8)..]);
            assert!(s.len() <= TOP_FIELD_BOUND && s.len() >= TOP_FIELD_BOUND - 16, "the stored subject: {} bytes", s.len());
        }
        other => panic!("the stored subject is not the subject, tokenised: {other:?}"),
    }
}

/// Correspondents of these tests, each verified by her provider when they write to her.
const FAY: (&str, &str, &str) = ("Fay <fay@fay.test>", "fay.test", "fay@fay.test");
const GUS: (&str, &str, &str) = ("Gus <gus@gus.test>", "gus.test", "gus@gus.test");
const HAL: (&str, &str, &str) = ("Hal <hal@hal.test>", "hal.test", "hal@hal.test");
const IDA: (&str, &str, &str) = ("Ida <ida@ida.test>", "ida.test", "ida@ida.test");
const JO: (&str, &str, &str) = ("Jo <jo@jo.test>", "jo.test", "jo@jo.test");
const KIM: (&str, &str, &str) = ("Kim <kim@kim.test>", "kim.test", "kim@kim.test");
const LEO: (&str, &str, &str) = ("Leo <leo@leo.test>", "leo.test", "leo@leo.test");
const MAX: (&str, &str, &str) = ("Max <max@max.test>", "max.test", "max@max.test");

/// Her Sent copy with the header fields `fields` (each a whole line with its CR LF) after `From`.
fn her_sent(marker: &str, fields: &str) -> Vec<u8> {
    format!(
        "From: The Person <person@one.test>\r\n{fields}Subject: {marker}\r\nMessage-ID: <{}@one.test>\r\nMIME-Version: 1.0\r\n\
         Content-Type: text/plain; charset=UTF-8\r\n\r\nThe body of {marker}.\r\n",
        marker.replace(' ', "-")
    )
    .into_bytes()
}

/// `k` addresses that are no contact of hers, then `then`, joined as a field writes them.
fn addresses_then(k: usize, then: &[&str]) -> String {
    (0..k).map(|i| format!("n{i}@fill.test")).chain(then.iter().map(|s| s.to_string())).collect::<Vec<_>>().join(", ")
}

/// CM8: « 100 addresses read from each of `To`, `Cc` and `Bcc` », seen where they are used: her Sent
/// copy counts as an act towards the contacts it addresses (CM18).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8_the_hundredth_address_of_to_cc_and_bcc_is_read_and_the_hundred_and_first_is_not_and_a_to_past_its_bound_is_absent() {
    let servers = Servers::start().await;
    let one = &servers.one;
    for who in [FAY, GUS, HAL, IDA, JO, KIM, LEO, MAX] {
        one.deliver(USER_ONE, "INBOX", &from(who, &format!("cm8a {} wrote", who.2), "Hello", ago(20)), ago(20));
    }
    // In each field, ninety-nine others, then the hundredth, then the hundred-and-first.
    let fields = [
        ("To", format!("To: {}\r\n", addresses_then(ADDRESS_BOUND - 1, &[FAY.2, GUS.2])), FAY, GUS),
        ("Cc", format!("To: n@fill.test\r\nCc: {}\r\n", addresses_then(ADDRESS_BOUND - 1, &[HAL.2, IDA.2])), HAL, IDA),
        ("Bcc", format!("To: n@fill.test\r\nBcc: {}\r\n", addresses_then(ADDRESS_BOUND - 1, &[JO.2, KIM.2])), JO, KIM),
    ];
    for (name, f, _, _) in &fields {
        assert!(f.len() < TOP_FIELD_BOUND, "setup: the {name} field is within its length bound");
        one.deliver_with_flags(USER_ONE, "Sent", &her_sent(&format!("cm8a sent {name}"), f), ago(2), &["\\Seen"]);
    }
    // A To at its length bound is read; one byte past it is read as absent (corrected rule, a).
    let to_at = with_comment_at("To", LEO.2, TOP_FIELD_BOUND);
    let to_past = with_comment_past("To", MAX.2, TOP_FIELD_BOUND + 1);
    one.deliver_with_flags(USER_ONE, "Sent", &her_sent("cm8a sent To at its length bound", &to_at), ago(2), &["\\Seen"]);
    one.deliver_with_flags(USER_ONE, "Sent", &her_sent("cm8a sent To past its length bound", &to_past), ago(2), &["\\Seen"]);
    let device = Device::new("cm8-addresses", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    let additions = additions_over(persona.db.clone());
    let inbox = persona.store.inbox(&read(&additions).await, Utc::now());
    for (name, _, hundredth, past) in &fields {
        let acts = |who: (&str, &str, &str)| entry(&inbox, &contact(&persona.store, who.2)).map(|e| e.acts).unwrap_or(0);
        assert_eq!(acts(*hundredth), 1, "the hundredth address of {name} is not read: {:?}", addresses(&inbox));
        assert_eq!(acts(*past), 0, "the hundred-and-first address of {name} is read: {:?}", addresses(&inbox));
    }
    let acts = |who: (&str, &str, &str)| entry(&inbox, &contact(&persona.store, who.2)).map(|e| e.acts).unwrap_or(0);
    assert_eq!(acts(LEO), 1, "a To at its length bound is not read: {:?}", addresses(&inbox));
    assert_eq!(acts(MAX), 0, "a To one byte past its length bound is read: {:?}", addresses(&inbox));
}

/// Words the date's reading passes over, `len` bytes, ending with a space.
fn pass_over(len: usize) -> String {
    assert!(len >= 2, "setup");
    let mut s = "x ".repeat(len / 2);
    if len % 2 == 1 {
        s.insert(0, 'x');
    }
    assert_eq!(s.len(), len);
    s
}

/// CM8: « the date's 256 », seen where the date is used: her Sent copy whose server gave no date is
/// placed by its `Date` (CM18).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8_a_date_within_its_bound_places_her_sent_copy_and_one_byte_past_it_is_not_read() {
    let servers = Servers::start().await;
    let one = &servers.one;
    for who in [FAY, GUS, HAL] {
        one.deliver(USER_ONE, "INBOX", &from(who, &format!("cm8d {} wrote", who.2), "Hello", ago(20)), ago(20));
    }
    let date = ago(4).format("%d %b %Y").to_string();
    // At the bound: the whole line, CR LF included, 256 bytes.
    let at = format!("Date: {}{date}\r\n", pass_over(DATE_BOUND - "Date: ".len() - date.len() - 2));
    assert_eq!(at.len(), DATE_BOUND, "setup");
    // Past it: the value alone 257 bytes, its last the year's last digit.
    let past = format!("Date: {}{date}\r\n", pass_over(DATE_BOUND + 1 - date.len()));
    assert_eq!(past.trim_start_matches("Date: ").trim_end().len(), DATE_BOUND + 1, "setup");
    // Past it too, the whole date first and a comment after it, so that a reading up to the bound
    // would still find the date: only « not read » holds.
    let dated = ago(4).to_rfc2822();
    let past_commented = with_comment_past("Date", &dated, DATE_BOUND + 1);
    let within = one.deliver_with_flags(USER_ONE, "Sent", &her_sent("cm8d at the bound", &format!("To: {}\r\n{at}", FAY.2)), ago(1), &["\\Seen"]);
    let beyond = one.deliver_with_flags(USER_ONE, "Sent", &her_sent("cm8d past the bound", &format!("To: {}\r\n{past}", GUS.2)), ago(1), &["\\Seen"]);
    one.withhold_internal_date(USER_ONE, "Sent", within);
    one.withhold_internal_date(USER_ONE, "Sent", beyond);
    let commented = one.deliver_with_flags(USER_ONE, "Sent", &her_sent("cm8d commented past", &format!("To: {}\r\n{past_commented}", HAL.2)), ago(1), &["\\Seen"]);
    one.withhold_internal_date(USER_ONE, "Sent", commented);

    let device = Device::new("cm8-date", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    assert_eq!(the_stored(&persona.store, "cm8d at the bound").received_at, None, "precondition: no server date");
    assert_eq!(the_stored(&persona.store, "cm8d past the bound").received_at, None, "precondition: no server date");
    assert!(!the_stored(&persona.store, "cm8d past the bound").unsafe_to_read, "a date past its bound says nothing");
    let additions = additions_over(persona.db.clone());
    let inbox = persona.store.inbox(&read(&additions).await, Utc::now());
    let acts = |who: (&str, &str, &str)| entry(&inbox, &contact(&persona.store, who.2)).map(|e| e.acts).unwrap_or(0);
    assert_eq!(acts(FAY), 1, "a Date at its bound ({DATE_BOUND} bytes) does not place her Sent copy: {:?}", addresses(&inbox));
    assert_eq!(acts(GUS), 0, "a Date one byte past its bound is read: {:?}", addresses(&inbox));
    assert_eq!(acts(HAL), 0, "a Date one byte past its bound, its date first, is read: {:?}", addresses(&inbox));
}

/// A mail from Carol, whom her provider verified, with the header fields `fields` (whole lines).
fn carol_mail(marker: &str, subject: &str, fields: &str) -> Vec<u8> {
    format!(
        "{}\r\nFrom: Carol <carol@carol.test>\r\nTo: person@one.test\r\nSubject: {subject}\r\nDate: {}\r\n{fields}\
         MIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nThe body of {marker}.\r\n",
        dmarc_pass("carol.test"),
        ago(4).to_rfc2822()
    )
    .into_bytes()
}

/// A `References` field naming `ids`, on one line.
fn references(ids: &[String]) -> String {
    format!("References: {}\r\n", ids.iter().map(|i| format!("<{i}>")).collect::<Vec<_>>().join(" "))
}

/// CM8: « 100 message ids read from `References` », seen where they are used: an id of a reply's
/// `References` joins it to the message it names (CM16); « so that an honest long thread stays
/// readable ». Corrected: an id the bound cuts is dropped (b); a `Message-ID` or an `In-Reply-To`
/// past its bound is read as absent (a).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8_the_hundredth_reference_threads_a_reply_and_the_hundred_and_first_does_not_and_a_cut_id_joins_nothing() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let fill: Vec<String> = (0..300).map(|i| format!("f{i}@fill.test")).collect();
    let refs = |before: usize, id: &str, after: usize| -> Vec<String> {
        fill[..before].iter().cloned().chain(std::iter::once(id.to_string())).chain(fill[100..100 + after].iter().cloned()).collect()
    };
    let root_id = |i: usize| format!("cm8r-{i}@carol.test");
    let plain_root = |i: usize| format!("Message-ID: <{}>\r\n", root_id(i));
    let reply_id = |i: usize| format!("Message-ID: <cm8r-reply-{i}@carol.test>\r\n");

    // Long ids, so that a References of fewer than a hundred is longer than its length bound.
    let long: Vec<String> = (0..90).map(|i| format!("l{i}-{}@fill.test", "l".repeat(40))).collect();
    let mut long_first = vec![root_id(4)];
    long_first.extend(long.iter().cloned());
    // The parent's id as the item the bound cuts: the value's first 4,096 bytes end with the parent's
    // id, written « <cm8r-5@carol.test.example> »; long fillers keep the items under a hundred.
    let cut_value = {
        let target = TOP_FIELD_BOUND - format!("<{}", root_id(5)).len();
        let mut v = String::new();
        let mut i = 0;
        while target - v.len() >= 2 * 80 {
            v.push_str(&format!("<c{i:02}-{}@fill.test> ", "c".repeat(60)));
            i += 1;
        }
        let rem = target - v.len();
        v.push_str(&format!("<{}@fill.test> ", "d".repeat(rem - 13)));
        assert_eq!(v.len(), target, "setup");
        format!("{v}<{}.example>", root_id(5))
    };
    assert!(cut_value[..TOP_FIELD_BOUND].ends_with(&format!("<{}", root_id(5))), "setup: the bound falls just after the parent's id");
    assert!(cut_value.matches('<').count() < REFERENCES_BOUND, "setup: fewer items than the item bound");

    let r = |ids: Vec<String>| references(&ids);
    let cases: Vec<(&str, String, String, bool)> = vec![
        ("its References naming its parent as the hundredth id", plain_root(1), r(refs(REFERENCES_BOUND - 1, &root_id(1), 0)), true),
        ("its References naming its parent as the hundred-and-first id", plain_root(2), r(refs(REFERENCES_BOUND, &root_id(2), 0)), false),
        ("its References naming its parent first of a hundred and fifty", plain_root(3), r(refs(0, &root_id(3), 149)), true),
        ("its References, longer than its length bound, naming its parent first", plain_root(4), r(long_first), true),
        ("its References naming its parent in the item the length bound cuts", plain_root(5), format!("References: {cut_value}\r\n"), false),
        (
            "its In-Reply-To naming a parent whose Message-ID is at its bound",
            with_comment_at("Message-ID", &format!("<{}>", root_id(6)), TOP_FIELD_BOUND),
            format!("In-Reply-To: <{}>\r\n", root_id(6)),
            true,
        ),
        (
            "its In-Reply-To naming a parent whose Message-ID is one byte past its bound",
            with_comment_past("Message-ID", &format!("<{}>", root_id(7)), TOP_FIELD_BOUND + 1),
            format!("In-Reply-To: <{}>\r\n", root_id(7)),
            false,
        ),
        ("its In-Reply-To at its bound", plain_root(8), with_comment_at("In-Reply-To", &format!("<{}>", root_id(8)), TOP_FIELD_BOUND), true),
        (
            "its In-Reply-To one byte past its bound",
            plain_root(9),
            with_comment_past("In-Reply-To", &format!("<{}>", root_id(9)), TOP_FIELD_BOUND + 1),
            false,
        ),
    ];
    for (i, (_, root_fields, reply_fields, _)) in cases.iter().enumerate() {
        let n = i + 1;
        one.deliver(USER_ONE, "INBOX", &carol_mail(&format!("cm8r {n} root"), "Plans", root_fields), ago(5));
        one.deliver(USER_ONE, "INBOX", &carol_mail(&format!("cm8r {n} reply"), "Re: Plans", &format!("{}{reply_fields}", reply_id(n))), ago(4));
    }
    let device = Device::new("cm8-references", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    for (i, (what, _, _, joins)) in cases.iter().enumerate() {
        let n = i + 1;
        let root = format!("cm8r {n} root");
        let reply = format!("cm8r {n} reply");
        let (_, members) = conversation_of(&persona.store, &root);
        let both = members_of(&persona.store, &[&root, &reply]);
        if *joins {
            assert_eq!(members, both, "a reply with {what} is not threaded with its parent");
        } else {
            assert!(!members.contains(&the_stored(&persona.store, &reply).identity), "a reply with {what} is threaded with its parent");
        }
    }
}
