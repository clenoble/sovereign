//! **C-PHONE in the redactor skill** (spec ch. 09, *Phone numbers as they are written*, read at v2.0.285, and the
//! decision that followed it: decision made by Claude Fable 5.2 (2026-12-10), based on principles set by the project
//! owner (2026-11-14)). The redactor skill (`skills/redactor.rs`) calls the patterns directly (`detect_extended`), not
//! the regex stage of `sovereign-ai`. v2.0.285 says it « finds phone numbers as the patterns alone do, a known
//! limit »; the decision lifts that limit: the phone reading moves to where the patterns live, in this crate, so one
//! detection serves the regex stage and the redactor alike, and the redactor finds phone numbers as every other
//! detection does (PH6). PH3's written forms are redacted; PH8's negatives are not redacted as phone numbers.
//!
//! The redaction is asked as a user's is: the skill's `redact` action on a document, with the capabilities it
//! declares granted, its answer the document's new body (`SkillOutput::ContentUpdate`). No seam.
//!
//! **What the redactor does today** (read on 2026-12-10 at `5b728d14`): it redacts « 555-123-4567 », the tests' IBAN
//! and the AVS number; it redacts none of PH3's written forms, so the first test fails today, and the others pass.
//!
//! **Readings of this file's, not the contract's words** (the implementer may report one as wrong, not edit it):
//! - « Each number is redacted »: its line reads « Call me at [REDACTED] after five. », the number replaced whole by
//!   one token and nothing else of the line touched. v2.0.285 says a candidate starts with a digit, a « + » or a
//!   bracket and ends with a digit, so the token stands exactly where the number was.
//! - « The negatives of PH8 are not »: a date, an amount, an order number and « 12345 » are left as written. The
//!   tests' IBAN and the AVS number are PH8's negatives too, but the redactor redacts them today as their own kinds
//!   (PH1: a value another pattern finds first keeps that kind); they are held redacted once, whole, as today, not
//!   left as written. The redactor's token does not say a kind, so « not as a phone number » cannot be read here; it
//!   is read through the regex stage in `sovereign-ai`'s `tests/c_phone_written_forms.rs`.
//! - The redaction is asked once, on one text holding every case, a line each, as a user's document would.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A test
//! that looks wrong is reported, not worked around.

use std::collections::HashSet;

use sovereign_core::content::ContentFields;
use sovereign_skills::manifest::Capability;
use sovereign_skills::skills::redactor::RedactorSkill;
use sovereign_skills::traits::{CoreSkill, SkillContext, SkillDocument, SkillOutput};

const TOKEN: &str = "[REDACTED]";

/// PH3's written forms (PH8's list).
const WRITTEN_FORMS: [&str; 9] = [
    "079 555 01 23",
    "+41 79 555 01 23",
    "0041 79 555 01 23",
    "079/555 01 23",
    "079.555.01.23",
    "+41 (0)79 555 01 23",
    "044 668 18 00",
    "+33 6 12 34 56 78",
    "+39 02 3661 8300",
];

/// PH8's negatives that no pattern finds: each line left as written.
const LEFT_AS_WRITTEN: [&str; 6] = [
    "Due on 2026-12-10 at noon.",
    "Due on 10.12.2026 at noon.",
    "The price is CHF 1 250 000.00 in all.",
    "Your order no. 2026-004518 has shipped.",
    "The code is 12345 today.",
    // The known limit of PH3: a German number in its national form.
    "Berlin office 030 12345678 on weekdays.",
];

/// A redaction asked as a user's is: the `redact` action on a document, the skill's declared capabilities granted.
fn redacted(body: &str) -> String {
    let skill = RedactorSkill;
    let doc = SkillDocument {
        id: "document:c-phone-redactor".into(),
        title: "Where to reach me".into(),
        content: ContentFields { body: body.into(), ..Default::default() },
    };
    let ctx = SkillContext { granted: skill.required_capabilities().into_iter().collect::<HashSet<Capability>>(), db: None, llm: None };
    match skill.execute("redact", &doc, "", &ctx).expect("the redaction runs") {
        SkillOutput::ContentUpdate(cf) => cf.body,
        other => panic!("the redaction answers the document's new body, not {other:?}"),
    }
}

fn line_of(v: &str) -> String {
    format!("Call me at {v} after five.")
}

/// The decision lifting v2.0.285's limit: each written form of PH3 redacted, whole, in a user's redaction.
#[test]
fn the_redactor_redacts_each_written_form_of_a_phone_number() {
    let body: String = WRITTEN_FORMS.iter().map(|v| line_of(v) + "\n").collect();
    let out = redacted(&body);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), WRITTEN_FORMS.len(), "the redaction keeps the lines: {out:?}");
    let expected = line_of(TOKEN);
    let missed: Vec<String> = WRITTEN_FORMS
        .iter()
        .zip(&lines)
        .filter(|(_, l)| **l != expected)
        .map(|(v, l)| format!("« {v} »: {l:?}"))
        .collect();
    assert!(missed.is_empty(), "each number redacted, whole, as « {expected} »; not so:\n{}", missed.join("\n"));
}

/// PH8's negatives that no pattern finds, left as written, in the same redaction as the written forms.
#[test]
fn the_redactor_leaves_a_date_an_amount_an_order_number_and_12345_as_written() {
    let mut body: String = LEFT_AS_WRITTEN.iter().map(|l| format!("{l}\n")).collect();
    body.push_str(&line_of("079 555 01 23"));
    body.push('\n');
    let out = redacted(&body);
    let lines: Vec<&str> = out.lines().collect();
    for (i, l) in LEFT_AS_WRITTEN.iter().enumerate() {
        assert_eq!(lines.get(i).copied(), Some(*l), "left as written: {out:?}");
    }
}

/// PH8's IBAN and AVS number, and PH1's form of today: each redacted once, whole, as today.
#[test]
fn the_redactor_still_redacts_an_iban_an_avs_number_and_todays_phone_form_once_whole() {
    let cases = [
        ("Pay to CH93 0076 2011 6238 5295 7 by Friday.", "Pay to [REDACTED] by Friday."),
        ("AVS 756.1234.5678.97 on file.", "AVS [REDACTED] on file."),
        ("Office 555-123-4567 on weekdays.", "Office [REDACTED] on weekdays."),
    ];
    let body: String = cases.iter().map(|(l, _)| format!("{l}\n")).collect();
    let out = redacted(&body);
    let lines: Vec<&str> = out.lines().collect();
    for (i, (_, want)) in cases.iter().enumerate() {
        assert_eq!(lines.get(i).copied(), Some(*want), "redacted once, whole: {out:?}");
    }
}
