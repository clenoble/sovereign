//! CM8b: « Every answer is read within bounds before any library reads it: a line, outside a message's bytes, of at
//! most 4 MiB; a message's bytes of at most the size bound (CM8); lists nested at most 100 deep, the answer's own
//! outermost list counting as the first. Past one, no command follows but the session's end, and the fetch is said as
//! failed. The same holds for every reader of a server's answers: the fetch, and the structure survey that measures
//! her mailboxes. »
//!
//! Written for v0.0.15's security audit (2026-12-18). A message's bytes are announced by a size in braces where the
//! answer's grammar holds a string; a size in braces anywhere else is text, and announces no bytes. These tests hold
//! the guarantee, not the audit's scenario: an answer whose free text (`* OK …`) ends with a size in braces is read as
//! one line, and every answer after it is held to the line and nesting bounds as any answer is.
//!
//! **Readings of this file's, not the contract's words** (the implementer may report one as wrong, not edit it):
//! - « A message's bytes » are those announced where IMAP's grammar holds a string (a literal). The free text of a
//!   status answer (`* OK`, `* NO`) holds none; **its bracketed code can**: `BADCHARSET` carries a list of astrings,
//!   and an astring may be a literal (imap-proto 0.16.7, `parser/rfc3501/mod.rs` l. 112-123, `astring` → `string` →
//!   `literal`, `parser/core.rs` l. 60-62 and 107-109). **Corrected 2026-12-19:** this reading said until then that a
//!   status answer held no literal « with or without a bracketed code », which is false for `BADCHARSET`; the mend
//!   that followed it opened the gap the targeted audit found. The guarantee is read now without choosing a framing:
//!   whatever the reader does with an answer the library would read with a literal in it (frame it as the library
//!   does, or refuse it and end the fetch), every answer after it is held to the bounds, and nothing is aborted.
//! - « A status answer » is tagged or untagged, under any tag the server writes, its word in any case, with or
//!   without a bracketed code of any length (added after the second run of 2026-12-18).
//! - The size given is the size bound itself (32 MiB, `MAX_MESSAGE_SIZE`), so that a reader that took it for a
//!   message's bytes would take it within the size bound.
//! - The answer after it is one of the poisons of `cm8b_answers.rs` (an answer nested 200,000 deep, a line past
//!   4 MiB): each must end the fetch said as failed, with nothing aborted, as it does without the text before it. Each
//!   scenario runs in a child process, so a reading that recurses past its stack is the child's death, and fails.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A test
//! that looks wrong is reported, not worked around.

use sovereign_comms::mail::MAX_MESSAGE_SIZE;

use crate::bound_support::*;
use crate::cm8b_answers::scenarios;
use crate::imap_server::Interfere;

const CHILD_VAR: &str = "CM8B_SIZE_IN_TEXT_CHILD";
const ENTRY: &str = "cm8b_size_in_text::child_entry";

/// Levels far past the depth bound, as in `cm8b_answers.rs`.
const FAR_PAST: usize = 200_000;

/// A status answer whose free text ends with a size in braces.
fn ok_text_with_a_size() -> Vec<u8> {
    format!("* OK hello {{{MAX_MESSAGE_SIZE}}}\r\n").into_bytes()
}

/// The same with a bracketed code before its text.
fn ok_alert_with_a_size() -> Vec<u8> {
    format!("* OK [ALERT] the server says {{{MAX_MESSAGE_SIZE}}}\r\n").into_bytes()
}

/// A warning answer whose text ends with a size in braces.
fn no_text_with_a_size() -> Vec<u8> {
    format!("* NO a warning {{{MAX_MESSAGE_SIZE}}}\r\n").into_bytes()
}

/// A tagged status answer under a tag that is not the command's, `len` bytes long, its text ending with a size in
/// braces. A tag is the server's to write; the library passes over a tagged answer that is not its command's and
/// reads on. Added after the second run of 2026-12-18, which found a tag of 29 bytes or more passing a reader that
/// looked for the status word within a fixed window.
fn foreign_tag_with_a_size(len: usize) -> Vec<u8> {
    format!("{} OK hello {{{MAX_MESSAGE_SIZE}}}\r\n", "Z".repeat(len)).into_bytes()
}

/// An untagged status answer whose word is written in small letters: IMAP's words are read without regard to case.
fn lowercase_ok_with_a_size() -> Vec<u8> {
    format!("* ok hello {{{MAX_MESSAGE_SIZE}}}\r\n").into_bytes()
}

/// An untagged status answer whose bracketed code is long, its text ending with a size in braces.
fn long_code_with_a_size() -> Vec<u8> {
    format!("* OK [{}] hello {{{MAX_MESSAGE_SIZE}}}\r\n", "X".repeat(200)).into_bytes()
}

/// A status answer whose `BADCHARSET` code carries a 12-byte literal, and the 12 bytes are `{33554432}` CRLF: a
/// reader that drops the literal reads those bytes as a new answer announcing a message's bytes. Added for the
/// targeted audit of 2026-12-19.
fn badcharset_literal(tag: &str, word: &str) -> Vec<u8> {
    let inner = format!("{{{MAX_MESSAGE_SIZE}}}\r\n");
    assert_eq!(inner.len(), 12, "setup: the literal's bytes are 12");
    format!("{tag} {word} [{} ({{12}}\r\n{inner})] the charset is not supported\r\n", if word == "NO" { "badcharset" } else { "BADCHARSET" })
        .into_bytes()
}

fn then(first: Vec<u8>, poison: Vec<u8>) -> Interfere {
    let mut v = first;
    v.extend_from_slice(&poison);
    Interfere::Before(v)
}

#[test]
fn cm8b_after_a_size_at_the_end_of_an_ok_text_an_answer_nested_200000_deep_ends_the_fetch_said_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_ok_then_nested");
}

#[test]
fn cm8b_after_a_size_at_the_end_of_an_alert_an_answer_nested_200000_deep_ends_the_fetch_said_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_alert_then_nested");
}

#[test]
fn cm8b_after_a_size_at_the_end_of_a_warning_an_answer_nested_200000_deep_ends_the_fetch_said_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_no_then_nested");
}

#[test]
fn cm8b_after_a_size_at_the_end_of_an_ok_text_a_line_past_4_mib_ends_the_fetch_said_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_ok_then_long_line");
}

#[test]
fn cm8b_after_a_size_at_the_end_of_an_ok_text_an_answer_nested_200000_deep_ends_the_survey_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "survey_ok_then_nested");
}

#[test]
fn cm8b_after_a_size_at_the_end_of_a_tagged_ok_under_a_40_byte_foreign_tag_an_answer_nested_200000_deep_ends_the_fetch_said_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_tag40_then_nested");
}

#[test]
fn cm8b_after_a_size_at_the_end_of_a_tagged_ok_under_a_1000_byte_foreign_tag_an_answer_nested_200000_deep_ends_the_fetch_said_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_tag1000_then_nested");
}

#[test]
fn cm8b_after_a_size_at_the_end_of_a_tagged_ok_under_a_40_byte_foreign_tag_a_line_past_4_mib_ends_the_fetch_said_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_tag40_then_long_line");
}

#[test]
fn cm8b_after_a_size_at_the_end_of_an_ok_in_small_letters_an_answer_nested_200000_deep_ends_the_fetch_said_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_lowercase_then_nested");
}

#[test]
fn cm8b_after_a_size_at_the_end_of_an_ok_with_a_long_code_an_answer_nested_200000_deep_ends_the_fetch_said_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_long_code_then_nested");
}

#[test]
fn cm8b_after_a_size_at_the_end_of_a_tagged_ok_under_a_40_byte_foreign_tag_an_answer_nested_200000_deep_ends_the_survey_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "survey_tag40_then_nested");
}

#[test]
fn cm8b_after_a_badcharset_code_holding_a_literal_an_answer_nested_200000_deep_ends_the_fetch_said_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_badcharset_then_nested");
}

#[test]
fn cm8b_after_a_badcharset_code_holding_a_literal_under_a_foreign_tag_an_answer_nested_200000_deep_ends_the_fetch_said_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_badcharset_tag_then_nested");
}

#[test]
fn cm8b_after_a_badcharset_code_holding_a_literal_a_line_past_4_mib_ends_the_fetch_said_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_badcharset_then_long_line");
}

#[test]
fn cm8b_after_a_badcharset_code_holding_a_literal_an_answer_nested_200000_deep_ends_the_survey_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "survey_badcharset_then_nested");
}

/// The class, not one scenario: every status answer's shape this file names (OK, NO and BAD; untagged and under a
/// 40-byte foreign tag; a `BADCHARSET` code holding a literal, and a text ending with a size in braces), each then an
/// answer nested 200,000 deep: each fetch ends said as failed, with nothing aborted. Run one after another in one
/// child; the shape is written to the log before each.
#[test]
fn cm8b_every_status_answer_shape_then_an_answer_nested_200000_deep_ends_the_fetch_said_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_every_shape_then_nested");
}

/// One scenario, run by its parent test in a child process.
#[test]
#[ignore = "a scenario, run by its parent test in a child process"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    let rt = runtime();
    match scenario.as_str() {
        "fetch_ok_then_nested" => rt.block_on(scenarios::fetch_poisoned(
            then(ok_text_with_a_size(), nested_answer(FAR_PAST)),
            "a size at the end of an OK text, then an answer nested 200,000 deep",
        )),
        "fetch_alert_then_nested" => rt.block_on(scenarios::fetch_poisoned(
            then(ok_alert_with_a_size(), nested_answer(FAR_PAST)),
            "a size at the end of an ALERT, then an answer nested 200,000 deep",
        )),
        "fetch_no_then_nested" => rt.block_on(scenarios::fetch_poisoned(
            then(no_text_with_a_size(), nested_answer(FAR_PAST)),
            "a size at the end of a NO text, then an answer nested 200,000 deep",
        )),
        "fetch_ok_then_long_line" => rt.block_on(scenarios::fetch_poisoned(
            then(ok_text_with_a_size(), long_line(LINE_BOUND + 2)),
            "a size at the end of an OK text, then a line past 4 MiB",
        )),
        "survey_ok_then_nested" => rt.block_on(scenarios::survey_poisoned(
            then(ok_text_with_a_size(), nested_answer(FAR_PAST)),
            "a size at the end of an OK text, then an answer nested 200,000 deep",
        )),
        "fetch_tag40_then_nested" => rt.block_on(scenarios::fetch_poisoned(
            then(foreign_tag_with_a_size(40), nested_answer(FAR_PAST)),
            "a size at the end of a tagged OK under a 40-byte foreign tag, then an answer nested 200,000 deep",
        )),
        "fetch_tag1000_then_nested" => rt.block_on(scenarios::fetch_poisoned(
            then(foreign_tag_with_a_size(1_000), nested_answer(FAR_PAST)),
            "a size at the end of a tagged OK under a 1,000-byte foreign tag, then an answer nested 200,000 deep",
        )),
        "fetch_tag40_then_long_line" => rt.block_on(scenarios::fetch_poisoned(
            then(foreign_tag_with_a_size(40), long_line(LINE_BOUND + 2)),
            "a size at the end of a tagged OK under a 40-byte foreign tag, then a line past 4 MiB",
        )),
        "fetch_lowercase_then_nested" => rt.block_on(scenarios::fetch_poisoned(
            then(lowercase_ok_with_a_size(), nested_answer(FAR_PAST)),
            "a size at the end of an « ok » in small letters, then an answer nested 200,000 deep",
        )),
        "fetch_long_code_then_nested" => rt.block_on(scenarios::fetch_poisoned(
            then(long_code_with_a_size(), nested_answer(FAR_PAST)),
            "a size at the end of an OK with a 200-byte code, then an answer nested 200,000 deep",
        )),
        "survey_tag40_then_nested" => rt.block_on(scenarios::survey_poisoned(
            then(foreign_tag_with_a_size(40), nested_answer(FAR_PAST)),
            "a size at the end of a tagged OK under a 40-byte foreign tag, then an answer nested 200,000 deep",
        )),
        "fetch_badcharset_then_nested" => rt.block_on(scenarios::fetch_poisoned(
            then(badcharset_literal("*", "OK"), nested_answer(FAR_PAST)),
            "a BADCHARSET code holding a literal, then an answer nested 200,000 deep",
        )),
        "fetch_badcharset_tag_then_nested" => rt.block_on(scenarios::fetch_poisoned(
            then(badcharset_literal(&"Z".repeat(40), "NO"), nested_answer(FAR_PAST)),
            "a badcharset code holding a literal under a 40-byte foreign tag, then an answer nested 200,000 deep",
        )),
        "fetch_badcharset_then_long_line" => rt.block_on(scenarios::fetch_poisoned(
            then(badcharset_literal("*", "OK"), long_line(LINE_BOUND + 2)),
            "a BADCHARSET code holding a literal, then a line past 4 MiB",
        )),
        "survey_badcharset_then_nested" => rt.block_on(scenarios::survey_poisoned(
            then(badcharset_literal("*", "OK"), nested_answer(FAR_PAST)),
            "a BADCHARSET code holding a literal, then an answer nested 200,000 deep",
        )),
        "fetch_every_shape_then_nested" => {
            for word in ["OK", "NO", "BAD"] {
                for tag in ["*".to_string(), "Z".repeat(40)] {
                    let text = format!("{tag} {word} hello {{{MAX_MESSAGE_SIZE}}}\r\n").into_bytes();
                    for (form, first) in [("a BADCHARSET code holding a literal", badcharset_literal(&tag, word)), ("a text ending with a size", text)] {
                        let what = format!("{form}, {word} under the tag {:?}…, then an answer nested 200,000 deep", &tag[..1]);
                        eprintln!("CM8b: the shape: {what}");
                        rt.block_on(scenarios::fetch_poisoned(then(first, nested_answer(FAR_PAST)), &what));
                    }
                }
            }
        }
        other => panic!("unknown scenario {other}"),
    }
}
