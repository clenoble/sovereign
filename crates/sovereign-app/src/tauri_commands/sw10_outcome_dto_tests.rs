//! SW10 on the phone (spec ch. 09, v2.0.161): the review's outcome as the
//! frontend receives it carries the documents left, so that the frontend says
//! how many, naming the button pressed (its own tests), and keeps their rows
//! selected.
//!
//! Written before the code by the test author of lot F; whoever implements
//! does not edit this file.

use sovereign_ai::pii::review::ReviewOutcome;

use super::pii::ReviewOutcomeDto;

fn outcome(rewritten: &[&str], left: &[&str]) -> ReviewOutcome {
    ReviewOutcome {
        rewritten: rewritten.iter().map(|s| s.to_string()).collect(),
        left: left.iter().map(|s| s.to_string()).collect(),
    }
}

#[test]
fn sw10_the_outcome_carries_what_was_left() {
    let dto = ReviewOutcomeDto::of(&outcome(&["document:a"], &["document:b", "document:c"]));
    assert_eq!(dto.rewritten, vec!["document:a".to_string()]);
    assert_eq!(dto.left, vec!["document:b".to_string(), "document:c".to_string()]);
}

#[test]
fn sw10_nothing_left_carries_nothing() {
    let dto = ReviewOutcomeDto::of(&outcome(&["document:a"], &[]));
    assert!(dto.left.is_empty());
}

#[test]
fn sw10_the_outcome_is_sent_with_its_left_field() {
    let dto = ReviewOutcomeDto::of(&outcome(&[], &["document:b"]));
    let json = serde_json::to_value(&dto).unwrap();
    assert_eq!(json["left"], serde_json::json!(["document:b"]), "{json}");
}
