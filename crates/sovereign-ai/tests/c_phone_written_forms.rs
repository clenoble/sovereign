//! **Phone numbers as they are written — contract C-PHONE** (spec ch. 09, *Detection pipeline*, written at
//! v2.0.284, read again at v2.0.285): PH1, PH2 by what is and is not found, PH3, PH4 and PH6 in this crate. PH2 read through the seam that
//! lists the candidates is in `c_phone_candidates.rs`; PH7 in `c_phone_release_check.rs`; PH5 and SN6's question
//! (PH6) in the desktop shell, `crates/sovereign-shell/src/c_phone_shell_tests.rs`.
//!
//! Everything here goes through the public detection: the regex stage (`pii::regex::regex_stage`), a document's
//! creation and save through the document service with the personal-data hook (`docs_host`), the mail ingest
//! (`pii::mail::RegexMailIngest`, the hook the mail engine calls on each message it fetches), the sweep
//! (`pii::sweep::run_sweep_pass`) and the mask toward the assistant (`pii::read_mask::ReadMask`). No seam.
//!
//! **What the regex stage finds today** (read on 2026-12-10 at `0ffdd65d`, each value in a sentence, both locales):
//! - found as a phone number, the value whole: « 555-123-4567 », « (555) 123-4567 », « 555.123.4567 »,
//!   « +1 555-123-4567 », « +1 555 123 4567 », « +44 555 123 4567 »;
//! - found as another kind: the tests' IBAN (IBAN), « 4111 1111 1111 1111 » (card), « 078-05-1120 » (SSN), and
//!   « 756.1234.5678.97 » (AVS, Swiss locale only);
//! - not found: every written form of PH3 (« 079 555 01 23 », « +41 79 555 01 23 », « 0041 79 555 01 23 »,
//!   « 079/555 01 23 », « 079.555.01.23 », « +41 (0)79 555 01 23 », « 044 668 18 00 », « +33 6 12 34 56 78 »,
//!   « +39 02 3661 8300 », « 0795550123 »), the negatives (« 2026-12-10 », « 10.12.2026 », « CHF 1 250 000.00 »,
//!   « 2026-004518 », « 12345 »), the known limit « 030 12345678 », and every glued or non-ASCII form of PH2 here.
//!
//! So PH1's tests and the negatives pass today, and must keep passing; PH3's and PH6's fail until the written forms
//! are found.
//!
//! **Readings of this file's, not the contract's words** (the implementer may report one as wrong, not edit it):
//! - « Found as a phone number »: one finding of kind `Phone` covers the value whole; what the finding holds beyond
//!   the value, if anything, is only a written number's separators (spaces, dots, slashes, dashes, brackets). Since
//!   v2.0.285 a candidate starts with a digit, a « + » or a bracket and ends with a digit, so a finding of these
//!   values, each starting with a digit or a « + » and ending with a digit, covers exactly the value; the tolerance
//!   for a separator at its edges, written when v2.0.284 left the edges open, is kept and is now wider than the
//!   contract.
//! - « Not a phone number »: no finding of kind `Phone` overlaps the value. For an IBAN, an AVS number, a card number
//!   and an SSN, « keeps that kind »: a finding of that kind covers the value exactly, as today.
//! - PH3 is read in the Swiss locale, the one every place uses (`docs_host::SAVE_LOCALE`, the mail ingest, the mask,
//!   and SN6 with both). Whether the library also runs in the generic locale is not read: the contract does not say.
//!   PH1's phone forms are read in both locales, as they are found in both today.
//! - « A national form of another country without « + » not found, a known limit »: « 030 12345678 » (a Berlin
//!   number in its German form: as a Swiss number its national part would be ten digits, where Switzerland's are
//!   nine) is not found. This holds a limit, not a promise: if the default country changes one day (BACKLOG), this
//!   test changes with the contract.
//! - « 0795550123 », a Swiss mobile written without separators, is a candidate and so found: a reading of v2.0.284,
//!   which v2.0.285 settles (« A number written with no separator (« 0795550123 ») is a candidate »). It is not in
//!   PH8's list; it is the contrast that shows PH2's glued forms are refused by their glue, not by their digits.
//! - « A run is never cut to fit » (v2.0.285): the 16-digit run and the seven digits spread over 31 characters are
//!   held as not found in any part, which is what a run never cut gives. No test here sets two numbers one after the
//!   other with only a space between (one run, read whole or not at all: the known limit of v2.0.285).
//! - SN6 and the save read the same stage; PH6 here holds the places in this crate. A « message fetched » is read
//!   as the mail ingest the engine calls on a fetched message (`MailIngestHook::tokenise`), not as a fetch from a
//!   server: the engine's half of a fetch is held in `sovereign-comms`.
//!
//! **Guessed, reported not settled:** « 078-05-1120 » is chosen because its digits, read with Switzerland as the
//! default, would make a Swiss mobile number (078 051 11 20); that the library says so is a guess of this author's,
//! not read in the library. « +39 02 3661 8300 » « found with its zero » is read as: the finding covers the « 0 »
//! after « +39 ».
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A test
//! that looks wrong is reported, not worked around.

use std::sync::Arc;
use std::time::{Duration, Instant};

use sovereign_ai::docs_host::{build_document_service, create, new_edit_session, new_user_document, testing};
use sovereign_ai::pii::mail::RegexMailIngest;
use sovereign_ai::pii::read_mask::ReadMask;
use sovereign_ai::pii::regex::regex_stage;
use sovereign_ai::pii::sweep::run_sweep_pass;
use sovereign_ai::pii::{Finding, Locale, PiiKind};
use sovereign_comms::pii_hook::MailIngestHook;
use sovereign_crypto::vault::EncryptedBlob;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::{PiiRecord, SourceKind};
use sovereign_db::traits::GraphDB;
use sovereign_docs::{Edit, EditContent, Origin};

// ======================================================================= the values

/// PH3: the written forms found as phone numbers (PH8's list).
const WRITTEN_FORMS: [&str; 9] = [
    "079 555 01 23",
    "+41 79 555 01 23",
    "0041 79 555 01 23",
    "079/555 01 23",
    "079.555.01.23",
    "+41 (0)79 555 01 23",
    // A landline (Zurich).
    "044 668 18 00",
    "+33 6 12 34 56 78",
    "+39 02 3661 8300",
];

/// PH1: the forms the phone pattern found before the library, each found whole today in both locales.
const TODAYS_FORMS: [&str; 6] = ["555-123-4567", "(555) 123-4567", "555.123.4567", "+1 555-123-4567", "+1 555 123 4567", "+44 555 123 4567"];

/// The tests' IBAN (the one ch. 09's and ch. 13's tests use).
const IBAN: &str = "CH93 0076 2011 6238 5295 7";
const AVS: &str = "756.1234.5678.97";
const CARD: &str = "4111 1111 1111 1111";
/// An SSN whose digits would also make a Swiss mobile number with Switzerland as the default.
const SSN: &str = "078-05-1120";

/// The Swiss mobile number the places of PH6 are given.
const SWISS: &str = "079 555 01 23";

/// The separators of a written number (PH2), the only characters a finding may hold beyond the value.
fn is_separator(c: char) -> bool {
    matches!(c, ' ' | '.' | '/' | '-' | '(' | ')')
}

fn sentence(value: &str) -> String {
    format!("Call me at {value} after five")
}

/// The byte span of the first occurrence of `value` in `text`.
fn span_of(text: &str, value: &str) -> (usize, usize) {
    let at = text.find(value).unwrap_or_else(|| panic!("test setup: {value:?} is in {text:?}"));
    (at, at + value.len())
}

fn kinds(findings: &[Finding]) -> Vec<(PiiKind, String)> {
    findings.iter().map(|f| (f.kind.clone(), f.sample.clone())).collect()
}

/// Whether `findings` hold one finding of `kind` that covers `value` (at its first occurrence in `text`) whole, with
/// only separators beyond it.
fn covered_as(text: &str, findings: &[Finding], value: &str, kind: &PiiKind) -> bool {
    let (vs, ve) = span_of(text, value);
    findings.iter().any(|f| {
        f.kind == *kind
            && f.start <= vs
            && f.end >= ve
            && f.end <= text.len()
            && text.get(f.start..vs).is_some_and(|s| s.chars().all(is_separator))
            && text.get(ve..f.end).is_some_and(|s| s.chars().all(is_separator))
    })
}

/// Whether a finding of kind `Phone` overlaps `value` (at its first occurrence in `text`).
fn phone_overlaps(text: &str, findings: &[Finding], value: &str) -> bool {
    let (vs, ve) = span_of(text, value);
    findings.iter().any(|f| f.kind == PiiKind::Phone && f.start < ve && f.end > vs)
}

fn assert_found_as_phone(text: &str, value: &str, locale: Locale, what: &str) {
    let f = regex_stage(text, locale);
    assert!(covered_as(text, &f, value, &PiiKind::Phone), "{what}: « {value} » found as a phone number ({locale:?}) in {text:?}: {:?}", kinds(&f));
}

fn assert_not_phone(text: &str, value: &str, locale: Locale, what: &str) {
    let f = regex_stage(text, locale);
    assert!(!phone_overlaps(text, &f, value), "{what}: « {value} » is not a phone number ({locale:?}) in {text:?}: {:?}", kinds(&f));
}

// ======================================================================= PH1

/// PH1: « The regex stage's phone pattern stays »: what it found before is still found, whole, as a phone number, in
/// both locales.
#[test]
fn ph1_what_the_phone_pattern_found_is_still_found_as_a_phone_number() {
    for v in TODAYS_FORMS {
        for locale in [Locale::Generic, Locale::Swiss] {
            assert_found_as_phone(&sentence(v), v, locale, "PH1");
        }
    }
}

/// PH1: two of today's forms in one text, both still found, each its own finding.
#[test]
fn ph1_two_of_todays_forms_in_one_text_both_found() {
    let text = "Office 555-123-4567, home (555) 987-6543.";
    for locale in [Locale::Generic, Locale::Swiss] {
        let f = regex_stage(text, locale);
        assert!(covered_as(text, &f, "555-123-4567", &PiiKind::Phone), "PH1 ({locale:?}): {:?}", kinds(&f));
        assert!(covered_as(text, &f, "(555) 987-6543", &PiiKind::Phone), "PH1 ({locale:?}): {:?}", kinds(&f));
    }
}

/// PH1: « A value another pattern finds first (an IBAN, an AVS number, a card number) keeps that kind. »
fn assert_keeps_kind(value: &str, kind: PiiKind, locale: Locale) {
    let text = format!("Here is {value} for you");
    let f = regex_stage(&text, locale);
    assert!(
        f.iter().any(|x| x.kind == kind && x.sample == value),
        "PH1: « {value} » keeps its kind {kind:?} ({locale:?}): {:?}",
        kinds(&f)
    );
    assert!(!phone_overlaps(&text, &f, value), "PH1: « {value} » is not also a phone number ({locale:?}): {:?}", kinds(&f));
}

#[test]
fn ph1_an_iban_keeps_its_kind() {
    for locale in [Locale::Generic, Locale::Swiss] {
        assert_keeps_kind(IBAN, PiiKind::Iban, locale);
    }
}

#[test]
fn ph1_an_avs_number_keeps_its_kind() {
    assert_keeps_kind(AVS, PiiKind::Avs, Locale::Swiss);
}

#[test]
fn ph1_a_card_number_keeps_its_kind() {
    for locale in [Locale::Generic, Locale::Swiss] {
        assert_keeps_kind(CARD, PiiKind::CreditCard, locale);
    }
}

/// PH1: a value found first by another pattern keeps its kind even when its digits could read as a Swiss number.
#[test]
fn ph1_an_ssn_whose_digits_could_read_as_a_swiss_number_keeps_its_kind() {
    for locale in [Locale::Generic, Locale::Swiss] {
        assert_keeps_kind(SSN, PiiKind::Ssn, locale);
    }
}

// ======================================================================= PH3

/// PH3: each written form of PH8's list, found as a phone number.
#[test]
fn ph3_the_written_forms_are_found_as_phone_numbers() {
    let mut missed = Vec::new();
    for v in WRITTEN_FORMS {
        let text = sentence(v);
        let f = regex_stage(&text, Locale::Swiss);
        if !covered_as(&text, &f, v, &PiiKind::Phone) {
            missed.push(format!("« {v} »: {:?}", kinds(&f)));
        }
    }
    assert!(missed.is_empty(), "PH3: not found as phone numbers (Swiss locale):\n{}", missed.join("\n"));
}

#[test]
fn ph3_a_swiss_mobile_number() {
    assert_found_as_phone(&sentence("079 555 01 23"), "079 555 01 23", Locale::Swiss, "PH3");
}

/// PH3: « +41 » read with no default country.
#[test]
fn ph3_a_swiss_number_with_plus_41() {
    assert_found_as_phone(&sentence("+41 79 555 01 23"), "+41 79 555 01 23", Locale::Swiss, "PH3");
}

/// PH3: Switzerland as the default reads « 0041 ».
#[test]
fn ph3_a_swiss_number_with_0041() {
    assert_found_as_phone(&sentence("0041 79 555 01 23"), "0041 79 555 01 23", Locale::Swiss, "PH3");
}

/// PH3: a slash and dots, separators of a written number.
#[test]
fn ph3_a_swiss_number_with_a_slash_and_with_dots() {
    assert_found_as_phone(&sentence("079/555 01 23"), "079/555 01 23", Locale::Swiss, "PH3");
    assert_found_as_phone(&sentence("079.555.01.23"), "079.555.01.23", Locale::Swiss, "PH3");
}

/// PH3: « +41 (0)79 ».
#[test]
fn ph3_a_swiss_number_with_plus_41_and_bracketed_zero() {
    assert_found_as_phone(&sentence("+41 (0)79 555 01 23"), "+41 (0)79 555 01 23", Locale::Swiss, "PH3");
}

#[test]
fn ph3_a_swiss_landline() {
    assert_found_as_phone(&sentence("044 668 18 00"), "044 668 18 00", Locale::Swiss, "PH3");
}

/// PH3: another country, written with « + ».
#[test]
fn ph3_a_french_number_with_plus_33() {
    assert_found_as_phone(&sentence("+33 6 12 34 56 78"), "+33 6 12 34 56 78", Locale::Swiss, "PH3");
}

/// PH3: the Italian number found with its zero (the finding covers the « 0 » after « +39 »).
#[test]
fn ph3_an_italian_number_found_with_its_zero() {
    assert_found_as_phone(&sentence("+39 02 3661 8300"), "+39 02 3661 8300", Locale::Swiss, "PH3");
}

/// PH3, its known limit: a number of another country in its national form, not a valid Swiss number, is not found.
#[test]
fn ph3_known_limit_a_german_number_in_its_national_form_is_not_found() {
    assert_not_phone(&sentence("030 12345678"), "030 12345678", Locale::Swiss, "PH3, the known limit");
}

/// PH3 and PH8: a date, an amount, an order number, « 12345 », the tests' IBAN and an AVS number are not phone
/// numbers, in either locale.
#[test]
fn ph8_a_date_an_amount_an_order_number_12345_an_iban_and_an_avs_number_are_not_phone_numbers() {
    let cases: [(&str, &str); 8] = [
        ("Due on 2026-12-10 at noon", "2026-12-10"),
        ("Due on 10.12.2026 at noon", "10.12.2026"),
        ("The price is CHF 1 250 000.00 in all", "1 250 000.00"),
        ("Your order no. 2026-004518 has shipped", "2026-004518"),
        ("The code is 12345 today", "12345"),
        ("Pay to CH93 0076 2011 6238 5295 7 by Friday", IBAN),
        ("AVS 756.1234.5678.97 on file", AVS),
        ("Card 4111 1111 1111 1111 on file", CARD),
    ];
    for (text, value) in cases {
        for locale in [Locale::Generic, Locale::Swiss] {
            assert_not_phone(text, value, locale, "PH8");
        }
    }
}

// ======================================================================= PH2, by what is found

/// PH2: « not inside a longer word or number », « no letter, no « ; » and nothing outside ASCII »: a Swiss number
/// glued to letters, cut by a « ; », a non-ASCII letter, non-breaking spaces or full-width digits, is not found; the
/// same digits alone are (the contrast, which fails until the written forms are found).
#[test]
fn ph2_a_number_glued_to_a_word_cut_by_a_semicolon_or_outside_ascii_is_not_found() {
    let refused: [(&str, &str); 7] = [
        ("Ref A0795550123 is closed", "A0795550123"),
        ("Ref 0795550123B is closed", "0795550123B"),
        ("Ref 0795\u{e9}550123 is closed", "0795\u{e9}550123"),
        ("Call 079;555;01;23 now", "079;555;01;23"),
        ("Call 079\u{a0}555\u{a0}01\u{a0}23 now", "079\u{a0}555\u{a0}01\u{a0}23"),
        ("Call \u{ff10}\u{ff17}\u{ff19} \u{ff15}\u{ff15}\u{ff15} \u{ff10}\u{ff11} \u{ff12}\u{ff13} now", "\u{ff10}\u{ff17}\u{ff19} \u{ff15}\u{ff15}\u{ff15} \u{ff10}\u{ff11} \u{ff12}\u{ff13}"),
        ("Call 0\u{2009}79 555 01 23x now", "0\u{2009}79 555 01 23x"),
    ];
    for (text, region) in refused {
        let f = regex_stage(text, Locale::Swiss);
        assert!(!phone_overlaps(text, &f, region), "PH2: nothing of {region:?} is found as a phone number in {text:?}: {:?}", kinds(&f));
    }
    assert_found_as_phone("Ref 0795550123 is closed", "0795550123", Locale::Swiss, "PH2, the contrast: the same digits alone");
}

/// PH2: a run of 16 digits holds no candidate: no part of it is found as a phone number, though its first ten digits
/// alone would be a Swiss number.
#[test]
fn ph2_a_run_of_sixteen_digits_is_not_found_as_a_phone_number() {
    let text = "Ref 0795550123456789 is closed";
    let f = regex_stage(text, Locale::Swiss);
    assert!(!phone_overlaps(text, &f, "0795550123456789"), "PH2: no phone number inside 16 digits: {:?}", kinds(&f));
}

/// PH2: a run of 6 digits is no candidate.
#[test]
fn ph2_six_digits_are_not_a_phone_number() {
    let text = "Code 079 555 today";
    let f = regex_stage(text, Locale::Swiss);
    assert!(!phone_overlaps(text, &f, "079 555"), "PH2: six digits are no candidate: {:?}", kinds(&f));
}

/// PH2: a candidate is at most 30 characters long: seven digits spread over 31 characters are not a phone number,
/// whatever part of them is read.
#[test]
fn ph2_digits_spread_over_more_than_thirty_characters_are_not_a_phone_number() {
    let spread = "0 -- 7 -- 9 -- 5 -- 5 -- 5 -- 0 -- 1";
    assert!(spread.len() > 30, "test setup");
    let text = format!("Ref {spread} is closed");
    let f = regex_stage(&text, Locale::Swiss);
    assert!(!phone_overlaps(&text, &f, spread), "PH2: no candidate over more than 30 characters: {:?}", kinds(&f));
}

// ======================================================================= PH4

/// A small, seeded generator (xorshift), so a failure names a candidate that can be found again.
struct Gen(u64);

impl Gen {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    /// A candidate as PH2 defines it, or close to its edges: a start (a digit, « + », « 00 » or a bracket), then
    /// digits and separators, « (0) » among them, 1 to 40 characters.
    fn candidate(&mut self) -> String {
        let mut s = String::new();
        match self.below(6) {
            0 | 1 => s.push('+'),
            2 => s.push_str("00"),
            3 => s.push('('),
            _ => {}
        }
        let len = 1 + self.below(40) as usize;
        while s.len() < len {
            match self.below(16) {
                0 => s.push(' '),
                1 => s.push('.'),
                2 => s.push('/'),
                3 => s.push('-'),
                4 => s.push('('),
                5 => s.push(')'),
                6 => s.push_str("(0)"),
                7 => s.push('0'),
                8 => s.push('+'),
                _ => s.push(char::from(b'0' + self.below(10) as u8)),
            }
        }
        s
    }
}

/// Inputs written by hand at the library's edges: country codes alone, long zeros, brackets, « + » repeated, and the
/// RFC 3966 forms its past advisories were about (with letters and « ; », which PH2 keeps from it).
const CRAFTED: [&str; 24] = [
    "+",
    "++41 79 555 01 23",
    "+0",
    "+00000000000000",
    "+999 999 999 999",
    "+800 1234 5678",
    "+41 (0)(0)(0)79 555 01 23",
    "(((((0)))))1234567",
    "0000000",
    "000000000000000",
    "00 00 00 00 00 00 00 0",
    "+1 (((((((((((",
    "+41-------------------------7",
    "+3 9 0 2 3 6 6 1 8 3 0 0",
    "1234567",
    "999999999999999",
    "+39 0000000000000",
    "+7 (000) 000-00-00",
    "tel:+41-79-555-01-23;ext=12",
    "tel:+1-;phone-context=+;isub=",
    "+0;phone-context=+0;ext=0",
    ";phone-context=+41 79 555 01 23",
    "+41 79 555 01 23;isub=;ext=;phone-context=",
    "tel:0;phone-context=00000000000000000000",
];

/// One detection of `text` in `locale`; a panic is reported with the input that caused it.
fn detect_without_stopping(text: &str, locale: Locale) -> Vec<Finding> {
    match std::panic::catch_unwind(|| regex_stage(text, locale)) {
        Ok(f) => f,
        Err(_) => panic!("PH4: the detection stopped on {text:?} ({locale:?})"),
    }
}

/// PH4: « Each reading by the library is held so that a failure inside it reads as « not a number », and the
/// detection goes on. » Generated candidates, with « + » (no default country) and without (Switzerland), and inputs
/// written by hand, each in a text with an e-mail address after it: the detection returns, and the address after
/// it is still found. Bounded: at most 4,000 generated candidates or 60 seconds, whichever comes first.
#[test]
fn ph4_arbitrary_candidates_with_and_without_the_default_country_never_stop_the_detection() {
    const AFTER: &str = "alice.private@example.test";
    let check = |cand: &str| {
        let text = format!("Note {cand} then {AFTER}");
        for locale in [Locale::Swiss, Locale::Generic] {
            let f = detect_without_stopping(&text, locale);
            assert!(
                f.iter().any(|x| x.kind == PiiKind::Email && x.sample == AFTER),
                "PH4: the detection went on after {cand:?} ({locale:?}): {:?}",
                kinds(&f)
            );
            detect_without_stopping(cand, locale);
        }
    };
    for c in CRAFTED {
        check(c);
    }
    let mut g = Gen(0x5EED_C0FF_EE15_2026);
    let started = Instant::now();
    let (mut with_plus, mut without) = (0usize, 0usize);
    while with_plus + without < 4_000 && started.elapsed() < Duration::from_secs(60) {
        let c = g.candidate();
        if c.starts_with('+') {
            with_plus += 1;
        } else {
            without += 1;
        }
        check(&c);
    }
    eprintln!("PH4: {with_plus} candidates with « + » and {without} without, in {:?}", started.elapsed());
    assert!(with_plus >= 100 && without >= 100, "PH4: both kinds of candidates were read ({with_plus} with « + », {without} without)");
}

// ======================================================================= PH6

/// The values of the discovered records of `store` whose sources name `source` (`kind` of source), decrypted, by kind.
async fn records_naming(store: &EncryptedGraphDB, source_kind: SourceKind, source: &str) -> Vec<(PiiKind, String)> {
    let key = testing::account_key();
    store
        .list_pii_records(None, None, None)
        .await
        .unwrap()
        .into_iter()
        .filter(|r: &PiiRecord| r.deleted_at.is_none())
        .filter(|r| r.sources.iter().any(|s| s.source_kind == source_kind && s.source_id == source))
        .filter_map(|r| {
            let v = EncryptedBlob::from_pair(r.value_encrypted.clone(), r.value_nonce.clone()).decrypt_to_string(&key).ok()?;
            Some((r.kind.clone(), v))
        })
        .collect()
}

/// Every discovered record of `store`, decrypted, by kind.
async fn all_records(store: &EncryptedGraphDB) -> Vec<(PiiKind, String)> {
    let key = testing::account_key();
    store
        .list_pii_records(None, None, None)
        .await
        .unwrap()
        .into_iter()
        .filter(|r| r.deleted_at.is_none())
        .filter_map(|r| {
            let v = EncryptedBlob::from_pair(r.value_encrypted.clone(), r.value_nonce.clone()).decrypt_to_string(&key).ok()?;
            Some((r.kind.clone(), v))
        })
        .collect()
}

/// Whether one of `records` is a phone record of `value` (separators at its edges aside, as for a finding).
fn holds_phone(records: &[(PiiKind, String)], value: &str) -> bool {
    records.iter().any(|(k, v)| *k == PiiKind::Phone && v.trim_matches(is_separator) == value.trim_matches(is_separator))
}

const BOUND: Duration = Duration::from_secs(30);

/// PH6: a Swiss number in a document created through her editor: replaced by its token, its record a phone number.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ph6_a_swiss_number_in_a_document_created_is_found() {
    let store = testing::encrypted_memory_store("c-phone-create").await;
    let docs = build_document_service(store.clone(), Some(testing::account_key()), "desktop".into());
    let text = format!("Call me at {SWISS} after five");
    let id = tokio::time::timeout(BOUND, create(&docs, new_user_document("Note", "thread:t", text.as_str())))
        .await
        .expect("the creation returns")
        .expect("the document is created")
        .id;
    let records = records_naming(&store, SourceKind::Document, &id).await;
    assert!(holds_phone(&records, SWISS), "PH6: the creation found « {SWISS} » as a phone number: {records:?}");
    let shown = docs.read(&id).await.unwrap().plain_text();
    assert!(!shown.contains(SWISS), "PH6: the document holds the number's token, not the number: {shown:?}");
}

/// PH6: a Swiss number written into a document by a save from her editor.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ph6_a_swiss_number_in_a_document_saved_is_found() {
    let store = testing::encrypted_memory_store("c-phone-save").await;
    let docs = build_document_service(store.clone(), Some(testing::account_key()), "desktop".into());
    let id = create(&docs, new_user_document("Note", "thread:t", "Nothing personal yet")).await.expect("the document is created").id;
    let base = docs.read(&id).await.unwrap().revision;
    let text = format!("Call me at {SWISS} after five");
    let edit = Edit {
        base,
        title: None,
        content: Some(EditContent::PlainText(text)),
        origin: Origin::Editor { session: new_edit_session() },
        explicit: false,
        pasted_tokens: vec![],
    };
    tokio::time::timeout(BOUND, docs.save(&id, edit)).await.expect("the save returns").expect("the save is taken");
    let records = records_naming(&store, SourceKind::Document, &id).await;
    assert!(holds_phone(&records, SWISS), "PH6: the save found « {SWISS} » as a phone number: {records:?}");
    let shown = docs.read(&id).await.unwrap().plain_text();
    assert!(!shown.contains(SWISS), "PH6: the document holds the number's token, not the number: {shown:?}");
}

/// PH6: the sweep, over a document written while the ingest could not run, finds the Swiss number.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ph6_a_swiss_number_in_a_document_swept_is_found() {
    let store = testing::encrypted_memory_store("c-phone-sweep").await;
    let docs = build_document_service(store.clone(), Some(testing::account_key()), "desktop".into());
    let unkeyed = build_document_service(store.clone(), None, "desktop".into());
    let id = create(&unkeyed, new_user_document("Note", "thread:t", format!("Call me at {SWISS} after five")))
        .await
        .expect("the document is created")
        .id;
    assert!(!docs.read(&id).await.unwrap().pii_scanned, "test setup: the document is not analysed");
    let report = tokio::time::timeout(BOUND, run_sweep_pass(&docs, 10)).await.expect("the sweep returns");
    assert!(report.analysed.contains(&id), "test setup: the sweep analysed the document: {report:?}");
    let records = records_naming(&store, SourceKind::Document, &id).await;
    assert!(holds_phone(&records, SWISS), "PH6: the sweep found « {SWISS} » as a phone number: {records:?}");
}

/// PH6: a fetched message's text, through the mail ingest the engine calls: the number replaced by its token, its
/// record a phone number.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ph6_a_swiss_number_in_a_message_fetched_is_found() {
    let store = testing::encrypted_memory_store("c-phone-mail").await;
    let ingest = RegexMailIngest::new(store.clone() as Arc<dyn GraphDB>, testing::account_key());
    let identity = [0x3Cu8; 32];
    let text = format!("Hello, call me at {SWISS} after five. Bob");
    let body = tokio::time::timeout(BOUND, ingest.tokenise(&identity, &text)).await.expect("the ingest returns").expect("the ingest runs");
    assert!(!body.contains(SWISS), "PH6: the stored body holds the number's token, not the number: {body:?}");
    assert!(body.contains("[pii:"), "PH6: the stored body holds a token: {body:?}");
    let records = all_records(&store).await;
    assert!(holds_phone(&records, SWISS), "PH6: the mail ingest found « {SWISS} » as a phone number: {records:?}");
}

/// PH6: the mask toward the assistant: the number shown to the model as its type's label.
#[test]
fn ph6_a_swiss_number_in_a_text_masked_for_the_assistant_is_found() {
    let mask = ReadMask::default();
    let text = format!("Call me at {SWISS} after five");
    let masked = mask.mask("document:any", &text);
    assert!(!masked.contains(SWISS), "PH6: the assistant is not shown the number: {masked:?}");
    assert!(masked.contains(PiiKind::Phone.label()), "PH6: the assistant is shown the phone number's label: {masked:?}");
    let unattributed = mask.mask_unattributed(&text);
    assert!(!unattributed.contains(SWISS), "PH6: nor in text that belongs to no content: {unattributed:?}");
}

/// PH6: every written form of PH3, masked for the assistant (the same detection as the regex stage).
#[test]
fn ph6_every_written_form_is_masked_for_the_assistant() {
    let mask = ReadMask::default();
    let mut shown = Vec::new();
    for v in WRITTEN_FORMS {
        let masked = mask.mask("document:any", &sentence(v));
        if masked.contains(v) {
            shown.push(masked);
        }
    }
    assert!(shown.is_empty(), "PH6: the assistant was shown these numbers:\n{}", shown.join("\n"));
}
