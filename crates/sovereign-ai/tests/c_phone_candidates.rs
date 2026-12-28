//! **C-PHONE PH2, read through the seam that lists the candidates** (spec ch. 09, *Phone numbers as they are
//! written*, written at v2.0.284, read again at v2.0.285): « Only a candidate of our own pattern reaches the library.
//! A candidate is a run of ASCII digits with the separators of a written number (spaces, dots, slashes, dashes,
//! brackets, « (0) »), starting with a digit, a « + » or a bracket and ending with a digit, holding 7 to 15 digits,
//! at most 30 characters long, and not inside a longer word or number. A run is never cut to fit: two numbers
//! written one after the other with only a space between are one run, read whole or not at all, a known limit. A
//! number written with no separator (« 0795550123 ») is a candidate. Nothing else of the text, no letter, no « ; »
//! and nothing outside ASCII, is given to the library. » PH8: « what reaches the library is only candidates as
//! defined, read through a seam that lists them; a candidate of 6 and of 16 digits not given ».
//!
//! PH2 by what is and is not found is in `c_phone_written_forms.rs`; this file holds what is given to the library.
//!
//! **The seam** (the code gives it; nothing else is assumed of it):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `sovereign_ai::pii::regex::phone_candidates` | `pub fn phone_candidates(text: &str) -> Vec<(usize, usize)>` (may be `#[doc(hidden)]`, or a re-export of the function that lives where the library is called) | the byte spans of `text` whose text the detection gives to the phone library, in the order given, each once per time it is given; it is the same function the regex stage calls to cut them, so that what it lists is what reaches the library, and `&text[start..end]` is exactly what is given |
//!
//! Until the code gives it, this file does not compile: that is its only failure today, and the crate's other test
//! targets build and run as before.
//!
//! **Readings of this file's, not the contract's words** (the implementer may report one as wrong, not edit it):
//! - « Spaces » are read here on texts whose only spaces are ASCII spaces; a candidate's characters are held to ASCII
//!   digits, the space, « . », « / », « - », « ( », « ) » and « + ».
//! - « Not inside a longer word or number »: the character before a candidate and the one after it, in the text,
//!   are not letters or digits of any script (`char::is_alphanumeric`).
//! - The refused regions were written when v2.0.284 left a candidate's edges open, so each is refused whatever way
//!   it is cut: digits glued to a letter, digits cut by a « ; », a non-ASCII letter, non-breaking spaces, full-width
//!   digits, 6 digits, 16 digits in one run, and seven digits spread over 31 characters. No span may lie in any part
//!   of them. v2.0.285 settles it the same way: a run is never cut to fit, so none of them gives a part.
//! - The positive cases (the spans that must be given) are each a written number between a space or a line's start
//!   and a space, a « , » or a « ; »: a span must cover it whole, with only separators beyond it. Since v2.0.285 a
//!   candidate ends with a digit (and starts with a digit, a « + » or a bracket), so for these numbers the span is
//!   the number exactly; the tolerance for a separator beyond it is kept and is now wider than the contract. The
//!   per-span checks hold the start; the end on a digit is not asserted span by span (no assertion changed).
//! - No case here sets two numbers one after the other with only a space between (one run, read whole or not at
//!   all, v2.0.285's known limit).
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A test
//! that looks wrong is reported, not worked around.

use sovereign_ai::pii::regex::phone_candidates;

/// A character a candidate may hold (PH2).
fn allowed(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, ' ' | '.' | '/' | '-' | '(' | ')' | '+')
}

fn is_separator(c: char) -> bool {
    matches!(c, ' ' | '.' | '/' | '-' | '(' | ')')
}

/// Every span given for `text`, checked against PH2's definition; the spans' texts, for the messages.
fn checked_candidates(text: &str) -> Vec<(usize, usize)> {
    let spans = phone_candidates(text);
    for &(s, e) in &spans {
        assert!(s < e && e <= text.len() && text.is_char_boundary(s) && text.is_char_boundary(e), "PH2: a span of the text: ({s}, {e}) in {text:?}");
        let c = &text[s..e];
        assert!(c.is_ascii(), "PH2: nothing outside ASCII is given: {c:?}");
        assert!(c.chars().all(allowed), "PH2: only digits and a written number's separators are given (no letter, no « ; »): {c:?}");
        let first = c.chars().next().unwrap();
        assert!(first.is_ascii_digit() || first == '+' || first == '(', "PH2: a candidate starts with a digit, a « + » or a bracket: {c:?}");
        let digits = c.chars().filter(|x| x.is_ascii_digit()).count();
        assert!((7..=15).contains(&digits), "PH2: a candidate holds 7 to 15 digits, this one {digits}: {c:?}");
        assert!(c.len() <= 30, "PH2: a candidate is at most 30 characters long, this one {}: {c:?}", c.len());
        let before = text[..s].chars().next_back();
        let after = text[e..].chars().next();
        assert!(!before.is_some_and(char::is_alphanumeric), "PH2: a candidate is not inside a longer word or number (before it: {before:?}): {c:?} in {text:?}");
        assert!(!after.is_some_and(char::is_alphanumeric), "PH2: a candidate is not inside a longer word or number (after it: {after:?}): {c:?} in {text:?}");
    }
    spans
}

fn texts(text: &str, spans: &[(usize, usize)]) -> Vec<String> {
    spans.iter().map(|&(s, e)| text[s..e].to_string()).collect()
}

/// The byte span of the first occurrence of `part` in `text`.
fn region(text: &str, part: &str) -> (usize, usize) {
    let at = text.find(part).unwrap_or_else(|| panic!("test setup: {part:?} is in {text:?}"));
    (at, at + part.len())
}

/// Whether a span covers `value` whole, with only separators beyond it.
fn given_whole(text: &str, spans: &[(usize, usize)], value: &str) -> bool {
    covers_whole(text, spans, region(text, value))
}

/// As [`given_whole`], for the occurrence of `value` that follows `after`: the same digits can also stand earlier
/// in the text, glued to a word, where they must not be given.
fn given_whole_after(text: &str, spans: &[(usize, usize)], after: &str, value: &str) -> bool {
    let from = text.find(after).unwrap_or_else(|| panic!("test setup: {after:?} is in {text:?}")) + after.len();
    let at = from + text[from..].find(value).unwrap_or_else(|| panic!("test setup: {value:?} follows {after:?} in {text:?}"));
    covers_whole(text, spans, (at, at + value.len()))
}

fn covers_whole(text: &str, spans: &[(usize, usize)], (vs, ve): (usize, usize)) -> bool {
    spans.iter().any(|&(s, e)| s <= vs && e >= ve && text[s..vs].chars().all(is_separator) && text[ve..e].chars().all(is_separator))
}

/// Whether a span touches `part`.
fn touches(text: &str, spans: &[(usize, usize)], part: &str) -> bool {
    let (ps, pe) = region(text, part);
    spans.iter().any(|&(s, e)| s < pe && e > ps)
}

/// PH8: a text with letters, « ; » and characters outside ASCII around and inside numbers: only candidates as
/// defined are given; the written numbers among them are given; nothing of the glued, cut or non-ASCII ones is.
#[test]
fn ph2_only_candidates_as_defined_are_given_to_the_library() {
    let text = "T\u{e9}l. 079 555 01 23; fax +41 (0)44 668 18 00, \u{e0} midi. \
                Ref A0795550123, ref 0795550123B, ref 0795\u{e9}550123, \
                code 079;555;01;23, nbsp 079\u{a0}555\u{a0}01\u{a0}23, \
                wide \u{ff10}\u{ff17}\u{ff19}\u{ff15}\u{ff15}\u{ff15}\u{ff10}\u{ff11}\u{ff12}\u{ff13}, \
                seven 5550123 end";
    let spans = checked_candidates(text);
    let given = texts(text, &spans);
    for value in ["079 555 01 23", "+41 (0)44 668 18 00"] {
        assert!(given_whole(text, &spans, value), "PH2: « {value} » is given whole: {given:?}");
    }
    // « 5550123 » also stands inside « A0795550123 », earlier, glued to a letter: the one given is the one that
    // follows « seven ».
    assert!(given_whole_after(text, &spans, "seven ", "5550123"), "PH2: « 5550123 » after « seven » is given whole: {given:?}");
    for refused in [
        "A0795550123",
        "0795550123B",
        "0795\u{e9}550123",
        "079;555;01;23",
        "079\u{a0}555\u{a0}01\u{a0}23",
        "\u{ff10}\u{ff17}\u{ff19}\u{ff15}\u{ff15}\u{ff15}\u{ff10}\u{ff11}\u{ff12}\u{ff13}",
    ] {
        assert!(!touches(text, &spans, refused), "PH2: nothing of {refused:?} is given: {given:?}");
    }
}

/// PH8: « a candidate of 6 and of 16 digits not given »; 7 and 15 digits are (the edges).
#[test]
fn ph2_six_and_sixteen_digits_are_not_given_seven_and_fifteen_are() {
    let text = "six 079555, seven 0795550, fifteen +417955501234567, sixteen +4179555012345678, sixteen 0795550123456789 end";
    let spans = checked_candidates(text);
    let given = texts(text, &spans);
    for refused in ["079555", "+4179555012345678", "0795550123456789"] {
        assert!(!touches(text, &spans, refused), "PH2: nothing of {refused:?} is given: {given:?}");
    }
    for value in ["0795550", "+417955501234567"] {
        assert!(given_whole(text, &spans, value), "PH2: « {value} » is given: {given:?}");
    }
}

/// PH2: at most 30 characters: seven digits spread over 31 characters give nothing, whatever part is read; the same
/// seven digits over 19 characters are given.
#[test]
fn ph2_more_than_thirty_characters_are_not_given() {
    let spread = "0 -- 7 -- 9 -- 5 -- 5 -- 5 -- 0";
    let close = "0 - 7 - 9 - 5 - 5 - 5 - 0";
    assert!(spread.len() == 31 && close.len() <= 30, "test setup");
    let text = format!("wide {spread} end, close {close} end");
    let spans = checked_candidates(&text);
    let given = texts(&text, &spans);
    assert!(!touches(&text, &spans, spread), "PH2: nothing of {spread:?} is given: {given:?}");
    assert!(given_whole(&text, &spans, close), "PH2: « {close} » is given: {given:?}");
}

/// PH2: each written form of PH3 is given to the library, whole.
#[test]
fn ph2_the_written_forms_are_given() {
    for value in [
        "079 555 01 23",
        "+41 79 555 01 23",
        "0041 79 555 01 23",
        "079/555 01 23",
        "079.555.01.23",
        "+41 (0)79 555 01 23",
        "044 668 18 00",
        "+33 6 12 34 56 78",
        "+39 02 3661 8300",
    ] {
        let text = format!("Call me at {value} after five");
        let spans = checked_candidates(&text);
        assert!(given_whole(&text, &spans, value), "PH2: « {value} » is given: {:?}", texts(&text, &spans));
    }
}

/// PH2: a text with no candidate gives the library nothing.
#[test]
fn ph2_a_text_without_digits_gives_nothing() {
    assert!(phone_candidates("Nothing here; not one number, \u{e9}t\u{e9} \u{2014} none.").is_empty());
    assert!(phone_candidates("").is_empty());
}
