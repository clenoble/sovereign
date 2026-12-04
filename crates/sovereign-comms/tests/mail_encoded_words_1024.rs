//! **CM8 — an encoded word up to 1,024 bytes is decoded; a longer one stays as written** (spec ch.
//! 13, *Email, read-only — contract (C-COMMS)*, CM8, at v2.0.247):
//!
//! « **An encoded word** (RFC 2047, in a name or a subject) is decoded when it is at most 1,024 bytes
//! long; a longer one stays as written. The standard's limit is 75, and some senders write longer
//! ones: until 2026-12-02 the reader stopped at 75 and such a name was shown encoded (the project
//! owner's second check on real mail). The bound only limits how far the end of a word is looked
//! for, so the reading stays linear. » And its tests: « an encoded word of 76 bytes decoded, one of
//! 1,025 bytes left as written. » Decision made by Claude Fable 5.2 (2026-12-02), based on principles
//! set by the project owner (2026-11-14).
//!
//! **The seams** (they exist, exported from `sovereign_comms::mail`; the reading-cost tests use them):
//! `message_subject(raw)`, the subject as the inbox shows it and the fetch stores it; `sender_name(raw)`,
//! the name before the `From`'s address, as the inbox shows it.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - « An encoded word's length » is the whole word's, in bytes, from its `=?` to its `?=` included
//!   (`=?UTF-8?Q?…?=`), as RFC 2047 counts its 75.
//! - « Stays as written »: the value shown is the word's bytes, unchanged; a shorter encoded word
//!   after it, separated by a space, is still decoded, and the space between them stays (they are not
//!   two adjacent encoded words, since the first is not one).
//! - « The reading stays linear » is held by `mail_reading_cost.rs`, unchanged (its runs of
//!   encoded-word starts and ends, within the fields' bounds, now lie within a 1,024-byte window);
//!   this file does not weaken or repeat it.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

#![cfg(feature = "email")]

use sovereign_comms::mail::{message_subject, sender_name};

/// The bound, as the contract writes it.
const BOUND: usize = 1024;

/// An encoded word (Q, UTF-8) exactly `len` bytes long, and what it decodes to. Its text starts with
/// « Renée » (an encoded é) and is filled with « x ».
fn q_word(len: usize) -> (String, String) {
    let head = "=?UTF-8?Q?Ren=C3=A9e_";
    let tail = "?=";
    assert!(len >= head.len() + tail.len(), "setup: a word of {len} bytes is long enough");
    let fill = len - head.len() - tail.len();
    let word = format!("{head}{}{tail}", "x".repeat(fill));
    assert_eq!(word.len(), len, "setup: the word is {len} bytes long");
    (word, format!("Renée {}", "x".repeat(fill)))
}

fn message(from: &str, subject: &str) -> Vec<u8> {
    format!(
        "From: {from}\r\nTo: person@example.org\r\nSubject: {subject}\r\nDate: Mon, 30 Nov 2026 10:00:00 +0000\r\n\
         Message-ID: <words@example.org>\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nHello.\r\n"
    )
    .into_bytes()
}

fn subject_of(word: &str) -> Option<String> {
    message_subject(&message("Alice <alice@example.org>", word))
}

fn name_of(word: &str) -> Option<String> {
    sender_name(&message(&format!("{word} <alice@example.org>"), "Hello"))
}

#[test]
fn cm8_an_encoded_word_of_76_bytes_is_decoded_in_a_subject_and_in_a_name() {
    let (word, decoded) = q_word(76);
    assert_eq!(subject_of(&word).as_deref(), Some(decoded.as_str()), "CM8: a subject of one encoded word of 76 bytes is decoded");
    assert_eq!(name_of(&word).as_deref(), Some(decoded.as_str()), "CM8: a sender's name of one encoded word of 76 bytes is decoded");
}

#[test]
fn cm8_an_encoded_word_of_exactly_1024_bytes_is_decoded_in_a_subject_and_in_a_name() {
    let (word, decoded) = q_word(BOUND);
    assert_eq!(subject_of(&word).as_deref(), Some(decoded.as_str()), "CM8: an encoded word of exactly 1,024 bytes is decoded (subject)");
    assert_eq!(name_of(&word).as_deref(), Some(decoded.as_str()), "CM8: an encoded word of exactly 1,024 bytes is decoded (name)");
}

#[test]
fn cm8_an_encoded_word_of_1025_bytes_stays_as_written_in_a_subject_and_in_a_name() {
    let (word, _) = q_word(BOUND + 1);
    assert_eq!(subject_of(&word).as_deref(), Some(word.as_str()), "CM8: an encoded word of 1,025 bytes stays as written (subject)");
    assert_eq!(name_of(&word).as_deref(), Some(word.as_str()), "CM8: an encoded word of 1,025 bytes stays as written (name)");
}

#[test]
fn cm8_lengths_between_the_standards_75_and_the_bound_are_decoded_and_past_it_are_not() {
    for len in [75usize, 76, 77, 120, 500, 1000, 1023, 1024] {
        let (word, decoded) = q_word(len);
        assert_eq!(subject_of(&word).as_deref(), Some(decoded.as_str()), "CM8: an encoded word of {len} bytes is decoded");
    }
    for len in [1025usize, 1026, 2000] {
        let (word, _) = q_word(len);
        assert_eq!(subject_of(&word).as_deref(), Some(word.as_str()), "CM8: an encoded word of {len} bytes stays as written");
    }
}

#[test]
fn cm8_a_word_left_as_written_does_not_swallow_the_short_word_after_it() {
    let (long, _) = q_word(BOUND + 1);
    let subject = format!("{long} =?UTF-8?Q?caf=C3=A9?=");
    assert_eq!(
        subject_of(&subject).as_deref(),
        Some(format!("{long} café").as_str()),
        "CM8: the word past the bound stays as written, the short one after it is decoded, the space kept"
    );
    let (word, decoded) = q_word(300);
    let subject = format!("{word} =?UTF-8?Q?caf=C3=A9?=");
    assert_eq!(
        subject_of(&subject).as_deref(),
        Some(format!("{decoded}café").as_str()),
        "CM8: two adjacent encoded words within the bound are joined across the space, as before"
    );
}
