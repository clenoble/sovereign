//! **CM25 — The mail commands' report: newest first, by the date her server received each message.**
//! Its order, at the store and in what the store gives the assistant's tools, from which the report
//! is built.
//!
//! « Newest first, by the date her server received each message (`INTERNALDATE`, which CM1 allows;
//! the earliest of its folders' where it is in several), never by its `Date` header, which its sender
//! writes. The store keeps that date with the message. A message whose date is not known comes after
//! the dated ones. » Its test: « a message whose `Date` header is later than every other's but which
//! the server received first is listed last ». (spec ch. 13, C-COMMS)
//!
//! **How the tests read it:**
//! - « the date her server received each message » is the `INTERNALDATE` the server answers, to the
//!   second (IMAP's grain); the store keeps it with the message, and keeps it across a reopening;
//! - « the earliest of its folders' »: one message (the same bytes in one account, so one stored
//!   message, CM7) in two folders with two internal dates takes the earlier, whichever folder is
//!   synced first;
//! - « a message whose date is not known »: the server answers no `INTERNALDATE` for it, though
//!   asked. The store keeps no date for it, and invents none (not its `Date` header, not the time of
//!   the fetch);
//! - the report is built from what the assistant's tools read (CM11), `MailSource::search_mail`; the
//!   order is computed in the crate (D16), so `search_mail` gives the messages in CM25's order, and
//!   the report keeps the order it is given (held in `sovereign-ai`,
//!   `src/orchestrator_c_comms_l4b_tests.rs`). The order among undated messages is not read.

use std::collections::BTreeMap;

use chrono::{DateTime, Duration, Utc};
use sovereign_comms::mail::MailStore;
use sovereign_comms::mail_for_model::{MailBody, MailSource};

use crate::support::*;

/// A time to the second, as the server writes `INTERNALDATE`.
fn to_second(t: DateTime<Utc>) -> DateTime<Utc> {
    DateTime::from_timestamp(t.timestamp(), 0).unwrap()
}

/// The markers of the messages `search_mail("")` gives, in the order it gives them. Each message's
/// text holds exactly one of `markers`.
fn listed(store: &MailStore, markers: &[&str]) -> Vec<String> {
    store
        .search_mail("")
        .into_iter()
        .map(|m| {
            let text = match &m.body {
                MailBody::Tokenised(t) | MailBody::NotScanned(t) | MailBody::InPlace(t) => t.clone(),
            };
            let found: Vec<&&str> = markers.iter().filter(|k| text.contains(&format!("The body of {k}."))).collect();
            assert_eq!(found.len(), 1, "a listed message holds {} of the test's markers, not one: {text:?}", found.len());
            found[0].to_string()
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm25_the_store_keeps_the_date_the_server_received_each_message_across_a_reopening() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm25-kept", &servers);
    let received_a = to_second(ago(6)) + Duration::seconds(17);
    let received_b = to_second(ago(2)) + Duration::seconds(41);
    // Each Date header says another time than the server's: the sender wrote it.
    one.deliver(USER_ONE, "INBOX", &mail("cm25 kept alpha", "cm25-kept-alpha@example.test", ago(1)), received_a);
    one.deliver(USER_ONE, "INBOX", &mail("cm25 kept beta", "cm25-kept-beta@example.test", ago(20)), received_b);

    let persona = device.persona(A, MAIL_KEY_A);
    persona.account(one, USER_ONE).sync().await;
    assert_eq!(the_stored(&persona.store, "cm25 kept alpha").received_at, Some(received_a), "the store keeps the date the server received it, not its Date header");
    assert_eq!(the_stored(&persona.store, "cm25 kept beta").received_at, Some(received_b), "the store keeps the date the server received it, not its Date header");

    drop(persona);
    let reopened = device.persona(A, MAIL_KEY_A);
    assert_eq!(the_stored(&reopened.store, "cm25 kept alpha").received_at, Some(received_a), "opened again, the store has lost the date");
    assert_eq!(the_stored(&reopened.store, "cm25 kept beta").received_at, Some(received_b), "opened again, the store has lost the date");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm25_a_message_in_several_folders_takes_the_earliest_of_its_folders_dates() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm25-folders", &servers);
    // One message whose earlier date is in the folder synced first, one whose earlier date is in
    // the folder synced after it: the folders' order is the server's, either may come first.
    let early_in_inbox = mail("cm25 folders inbox first", "cm25-folders-1@example.test", ago(1));
    let early_in_archive = mail("cm25 folders archive first", "cm25-folders-2@example.test", ago(1));
    let (d_old_1, d_new_1) = (to_second(ago(9)), to_second(ago(3)));
    let (d_old_2, d_new_2) = (to_second(ago(8)), to_second(ago(2)));
    one.deliver(USER_ONE, "INBOX", &early_in_inbox, d_old_1);
    one.deliver(USER_ONE, "Archive", &early_in_inbox, d_new_1);
    one.deliver(USER_ONE, "INBOX", &early_in_archive, d_new_2);
    one.deliver(USER_ONE, "Archive", &early_in_archive, d_old_2);

    let persona = device.persona(A, MAIL_KEY_A);
    persona.account(one, USER_ONE).sync().await;
    let first = the_stored(&persona.store, "cm25 folders inbox first");
    let second = the_stored(&persona.store, "cm25 folders archive first");
    assert_eq!(first.folders.len(), 2, "precondition: the message is stored once, in both folders");
    assert_eq!(second.folders.len(), 2, "precondition: the message is stored once, in both folders");
    assert_eq!(first.received_at, Some(d_old_1), "not the earliest of its folders' dates");
    assert_eq!(second.received_at, Some(d_old_2), "not the earliest of its folders' dates");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm25_a_message_whose_date_header_is_later_than_every_others_but_received_first_is_listed_last() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm25-order", &servers);
    // Received first, its Date header the latest of all.
    one.deliver(USER_ONE, "INBOX", &mail("cm25 first received", "cm25-o-0@example.test", Utc::now() - Duration::minutes(5)), ago(20));
    // The others: received after it, in an order that is not the order of delivery nor of UIDs,
    // their Date headers older than its, and in the reverse order of their receipt.
    let others = [
        ("cm25 received fourth", ago(4), ago(29)),
        ("cm25 received second", ago(12), ago(27)),
        ("cm25 received sixth", ago(1), ago(30)),
        ("cm25 received third", ago(7), ago(28)),
        ("cm25 received fifth", ago(3), ago(29) - Duration::hours(3)),
    ];
    for (i, (marker, received, written)) in others.iter().enumerate() {
        one.deliver(USER_ONE, "INBOX", &mail(marker, &format!("cm25-o-{}@example.test", i + 1), *written), *received);
    }
    // One more, in another folder, to show the order is over all folders.
    one.deliver(USER_ONE, "Archive", &mail("cm25 received seventh", "cm25-o-9@example.test", ago(31)), Utc::now() - Duration::hours(2));

    let persona = device.persona(A, MAIL_KEY_A);
    persona.account(one, USER_ONE).sync().await;
    let markers = [
        "cm25 first received",
        "cm25 received second",
        "cm25 received third",
        "cm25 received fourth",
        "cm25 received fifth",
        "cm25 received sixth",
        "cm25 received seventh",
    ];
    let got = listed(&persona.store, &markers);
    let want: Vec<String> = markers.iter().rev().map(|s| s.to_string()).collect();
    assert_eq!(got, want, "the messages are not listed newest first by the date the server received them");
    assert_eq!(got.last().map(String::as_str), Some("cm25 first received"), "the message whose Date header is the latest but which the server received first is not listed last");

    // The same order with a query that finds a part of them.
    let some: Vec<String> = persona
        .store
        .search_mail("received s")
        .into_iter()
        .filter_map(|m| match m.body {
            MailBody::Tokenised(t) | MailBody::NotScanned(t) | MailBody::InPlace(t) => markers.iter().find(|k| t.contains(&format!("The body of {k}."))).map(|k| k.to_string()),
        })
        .collect();
    let want_some: Vec<String> = want.iter().filter(|m| m.contains("received s")).cloned().collect();
    assert_eq!(some, want_some, "a search does not keep the order newest first");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm25_a_message_whose_date_is_not_known_comes_after_the_dated_ones() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm25-undated", &servers);
    // The undated: their Date headers newer than anything, one delivered first and one last.
    let u1 = one.deliver(USER_ONE, "INBOX", &mail("cm25 undated one", "cm25-u-1@example.test", Utc::now() - Duration::minutes(1)), ago(1));
    one.deliver(USER_ONE, "INBOX", &mail("cm25 dated old", "cm25-d-1@example.test", ago(25)), ago(15));
    one.deliver(USER_ONE, "INBOX", &mail("cm25 dated new", "cm25-d-2@example.test", ago(26)), ago(2));
    one.deliver(USER_ONE, "INBOX", &mail("cm25 dated middle", "cm25-d-3@example.test", ago(27)), ago(6));
    let u2 = one.deliver(USER_ONE, "INBOX", &mail("cm25 undated two", "cm25-u-2@example.test", Utc::now() - Duration::minutes(2)), ago(1));
    one.withhold_internal_date(USER_ONE, "INBOX", u1);
    one.withhold_internal_date(USER_ONE, "INBOX", u2);

    let persona = device.persona(A, MAIL_KEY_A);
    persona.account(one, USER_ONE).sync().await;
    for undated in ["cm25 undated one", "cm25 undated two"] {
        assert_eq!(the_stored(&persona.store, undated).received_at, None, "{undated}: the server gave no date, and the store invented one");
    }
    let markers = ["cm25 undated one", "cm25 undated two", "cm25 dated old", "cm25 dated new", "cm25 dated middle"];
    let got = listed(&persona.store, &markers);
    assert_eq!(got.len(), 5, "precondition: the five messages are listed: {got:?}");
    assert_eq!(&got[..3], &["cm25 dated new", "cm25 dated middle", "cm25 dated old"], "the dated messages do not come first, newest first: {got:?}");
    let mut tail: Vec<&str> = got[3..].iter().map(String::as_str).collect();
    tail.sort();
    assert_eq!(tail, ["cm25 undated one", "cm25 undated two"], "the undated messages do not come after the dated ones: {got:?}");

    // The dated messages' dates, as kept, agree with the order.
    let dates: BTreeMap<String, Option<DateTime<Utc>>> =
        ["cm25 dated old", "cm25 dated new", "cm25 dated middle"].iter().map(|m| (m.to_string(), the_stored(&persona.store, m).received_at)).collect();
    assert!(dates.values().all(Option::is_some), "a dated message kept no date: {dates:?}");
}
