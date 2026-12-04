//! **C-COMMS CM25, step L4b: the mail commands' report keeps the order the mail source gives.**
//!
//! « Newest first, by the date her server received each message (`INTERNALDATE` […]), never by its
//! `Date` header, which its sender writes. The store keeps that date with the message. A message
//! whose date is not known comes after the dated ones. » (spec ch. 13, C-COMMS) CM18: the order is
//! computed in the crate the shell links (D16).
//!
//! **How it is held, in two halves:** the persona's mail store gives the assistant's tools its
//! messages in that order (`MailSource::search_mail`; `crates/sovereign-comms/tests/mail_engine/
//! cm25_order.rs`, through the engine and a recording server); here, the report she sees for
//! `view_messages` lists the messages in the order the source gives them, from its first, so that the
//! messages it shows are the newest. The report is the outcome's summary, which the shell draws in
//! her chat (step L4a): a first line that says what is listed, then one line per message.
//!
//! **What this half holds today:** the report, as built at step L4a, already keeps the source's order;
//! this test guards it, since the source's order is now the contract's (it was seen to fail over a
//! report that sorted or reversed its lines).
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use sovereign_comms::mail_for_model::{MailBody, MailContact, MailForModel, MailProvenance, MailSource};

use super::assistant_harness::*;
use super::*;

/// A mail source that gives its messages in the order it holds them, as the store gives them in
/// CM25's order.
struct InOrder(Vec<MailForModel>);

impl MailSource for InOrder {
    fn search_mail(&self, _query: &str) -> Vec<MailForModel> {
        self.0.clone()
    }
    fn mail_contacts(&self) -> Vec<MailContact> {
        vec![]
    }
}

/// The words each message's text carries, newest first. Neither alphabetical nor its reverse, so
/// that a report sorting its lines either way is told from one keeping the source's order.
const NEWEST_FIRST: [&str; 7] = ["walrus", "anchovy", "tangerine", "marble", "quokka", "beetroot", "zephyr"];

fn the_report(events: &[OrchestratorEvent]) -> String {
    let reported: Vec<String> = events
        .iter()
        .filter_map(|e| match e {
            OrchestratorEvent::ActionExecuted { outcome: ActionOutcome::Reported { summary }, .. } => Some(summary.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(reported.len(), 1, "precondition: one reported outcome for view_messages: {events:?}");
    reported.into_iter().next().unwrap()
}

#[tokio::test]
async fn cm25_the_messages_report_lists_them_in_the_order_the_mail_source_gives_newest_first() {
    let w = world("c-comms-l4b-cm25", 4096, answer("All set.")).await;
    let found: Vec<MailForModel> = NEWEST_FIRST
        .iter()
        .map(|word| MailForModel {
            body: MailBody::Tokenised(format!("A note about the {word} delivery.")),
            provenance: MailProvenance::Verified,
        })
        .collect();
    w.orch.set_mail_source(std::sync::Arc::new(InOrder(found)));

    let report = the_report(&w.act("view_messages", None).await);
    let items: Vec<&str> = report.lines().skip(1).collect();
    assert!(!items.is_empty(), "precondition: the report lists messages: {report:?}");
    let words: Vec<&str> = items
        .iter()
        .map(|line| {
            let found: Vec<&&str> = NEWEST_FIRST.iter().filter(|w| line.contains(**w)).collect();
            assert_eq!(found.len(), 1, "a line of the report is not one message: {line:?}");
            *found[0]
        })
        .collect();
    assert_eq!(
        words,
        NEWEST_FIRST[..words.len()].to_vec(),
        "the report does not list the messages in the order the source gives them, from its first (newest): {report:?}"
    );
}
