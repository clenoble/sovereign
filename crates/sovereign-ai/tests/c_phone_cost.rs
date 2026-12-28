//! **A long text's detection follows the number of its candidates — contract C-PHONE, PH5** (spec ch. 09,
//! *Detection pipeline*): « A long text's detection follows the number of its candidates. » With PH4, « No text can
//! stop the shell through it. »
//!
//! Written for v0.0.15's security audit (2026-12-18): a run of separators after a digit or a « + » must cost what its
//! length costs, once, not once per character it holds. These tests hold the guarantee, not the audit's scenario: a
//! text that holds one candidate costs about what a text of the same length with none costs.
//!
//! **Readings of this file's, not the contract's words** (the implementer may report one as wrong, not edit it):
//! - « Follows the number of its candidates » is read as: two texts of the same length, each with at most one
//!   candidate, cost the same order of time. Measured in this test against a text of the same length made of
//!   letters, in the same build, so that the bound follows the machine: the text under test must finish within twenty
//!   times that time, plus five seconds. Its detection runs on a thread of its own and the test waits that long, so a
//!   cost that grows with the square of the length fails instead of hanging.
//! - The length, 2,000,000 characters, is that of a received message of about 2 MB. At that length a cost that grows
//!   with the square of the length takes minutes, and one that grows with the length takes about what the letters
//!   take.
//! - **A text where the other patterns take many spans** (added for the targeted audit, 2026-12-19): every phone
//!   candidate is also inside an address another pattern found (« 1234567@b.cc », repeated). Its candidates and the
//!   other patterns' spans grow with its length, together; a detection that follows its candidates does not test each
//!   candidate against every span. Measured against the same length of letters, as above.
//! - Both the public detection (`pii::regex::regex_stage`, every place's stage, in both locales) and the seam that
//!   lists the candidates (`pii::regex::phone_candidates`, PH2) are read.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A test
//! that looks wrong is reported, not worked around.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use sovereign_ai::pii::regex::{phone_candidates, regex_stage};
use sovereign_ai::pii::Locale;

const LENGTH: usize = 2_000_000;

/// A digit, then `LENGTH - 1` closing brackets: one run, nothing in it a number.
fn digit_then_brackets() -> String {
    let mut s = String::with_capacity(LENGTH);
    s.push('1');
    s.extend(std::iter::repeat(')').take(LENGTH - 1));
    s
}

/// A « + », then `LENGTH - 1` closing brackets.
fn plus_then_brackets() -> String {
    let mut s = String::with_capacity(LENGTH);
    s.push('+');
    s.extend(std::iter::repeat(')').take(LENGTH - 1));
    s
}

/// « 1234567@b.cc » repeated to `LENGTH`: each address found by the address pattern, each holding a phone candidate.
fn addresses_holding_candidates() -> String {
    let unit = "1234567@b.cc ";
    unit.repeat(LENGTH / unit.len())
}

/// The same length of letters: no candidate at all.
fn letters() -> String {
    "x".repeat(LENGTH)
}

/// How long `f` takes on `text`, the slowest of two passes (the first warms the library's tables).
fn time_of(text: &str, f: fn(&str)) -> Duration {
    let mut worst = Duration::ZERO;
    for _ in 0..2 {
        let t = Instant::now();
        f(text);
        worst = worst.max(t.elapsed());
    }
    worst
}

/// `f` on `text`, on a thread of its own, within twenty times the letters' time plus five seconds.
fn within_the_letters_cost(what: &str, text: String, f: fn(&str)) {
    let baseline = time_of(&letters(), f);
    let bound = baseline * 20 + Duration::from_secs(5);
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let t = Instant::now();
        let held = std::panic::catch_unwind(|| f(&text));
        let _ = tx.send((t.elapsed(), held.is_ok()));
    });
    match rx.recv_timeout(bound) {
        Ok((took, ok)) => {
            eprintln!("PH5: {what}: {took:?}; the letters of the same length: {baseline:?}");
            assert!(ok, "PH4: no text can stop the shell through the detection, yet {what} stopped it");
        }
        Err(_) => panic!(
            "PH5: a long text's detection follows the number of its candidates: {what} ({LENGTH} characters, one candidate) \
             did not end within {bound:?}, where the same length of letters takes {baseline:?}"
        ),
    }
}

fn stage_swiss(text: &str) {
    let _ = regex_stage(text, Locale::Swiss);
}

fn stage_generic(text: &str) {
    let _ = regex_stage(text, Locale::Generic);
}

fn candidates(text: &str) {
    let _ = phone_candidates(text);
}

#[test]
fn ph5_a_digit_followed_by_two_million_closing_brackets_is_detected_in_the_time_of_its_length_swiss() {
    within_the_letters_cost("a digit then closing brackets, Swiss locale", digit_then_brackets(), stage_swiss);
}

#[test]
fn ph5_a_digit_followed_by_two_million_closing_brackets_is_detected_in_the_time_of_its_length_generic() {
    within_the_letters_cost("a digit then closing brackets, generic locale", digit_then_brackets(), stage_generic);
}

#[test]
fn ph5_a_plus_followed_by_two_million_closing_brackets_is_detected_in_the_time_of_its_length() {
    within_the_letters_cost("a « + » then closing brackets, Swiss locale", plus_then_brackets(), stage_swiss);
}

#[test]
fn ph5_the_candidates_of_a_digit_followed_by_two_million_closing_brackets_are_listed_in_the_time_of_its_length() {
    within_the_letters_cost("the candidates of a digit then closing brackets", digit_then_brackets(), candidates);
}

#[test]
fn ph5_a_long_run_of_brackets_holds_no_phone_number() {
    // What the run gives is unchanged by its cost: a run of brackets after one digit is no number.
    let text = format!("1{}", ")".repeat(10_000));
    let found = phone_candidates(&text);
    assert!(
        found.iter().all(|(s, e)| text[*s..*e].chars().filter(|c| c.is_ascii_digit()).count() >= 7),
        "PH2: a candidate holds 7 to 15 digits; one digit and brackets gave {found:?}"
    );
}

#[test]
fn ph5_a_text_whose_candidates_lie_in_addresses_found_is_detected_in_the_time_of_its_length_swiss() {
    within_the_letters_cost("candidates inside addresses found, Swiss locale", addresses_holding_candidates(), stage_swiss);
}

#[test]
fn ph5_a_text_whose_candidates_lie_in_addresses_found_is_detected_in_the_time_of_its_length_generic() {
    within_the_letters_cost("candidates inside addresses found, generic locale", addresses_holding_candidates(), stage_generic);
}
