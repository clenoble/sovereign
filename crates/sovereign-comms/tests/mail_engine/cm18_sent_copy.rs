//! **CM18, a message she sent** (spec ch. 13, C-COMMS, as of v2.0.203):
//!
//! « A message sent counts once for each contact it addresses, in `To`, `Cc` or `Bcc` as her Sent
//! copy holds them, by the address normalised as CM14 does: addressing someone in copy is a
//! deliberate act too. Her drafts count for nothing. It is placed in the window by the date her
//! server stored her Sent copy (`INTERNALDATE`), failing that by the `Date` her own client wrote,
//! which is hers and not a sender's claim. »
//!
//! A mend of step L4b, whose tests read « messages sent » through `To` only and gave the `Date`
//! header the server's date (`cm18_inbox_order.rs`, its header). Beside them, in a file of its own,
//! on the same seams (`MailStore::inbox`, `InboxEntry::acts`) and the step's helpers
//! (`l4b_support.rs`, unchanged).
//!
//! **How the tests read it:**
//! - « once for each contact it addresses »: one message naming a contact in two of its fields, or
//!   twice in one, counts one for that contact; each contact it names counts one;
//! - her Sent copy holds a `Bcc` field as her client wrote it; the contacts there count as the
//!   others do;
//! - « placed in the window by the date her server stored her Sent copy »: a Sent copy the server
//!   dates inside the window counts whatever its `Date` header says, and one it dates before the
//!   window counts for nothing whatever its `Date` header says; when the server gives no date
//!   (`withhold_internal_date`), the `Date` header places it.
//!
//! Written before the code by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use chrono::{DateTime, Utc};

use crate::l4b_support::*;
use crate::support::*;

/// Her own mail as her client files it in the folder the server marks `\Sent`, with its `To`, `Cc`
/// and `Bcc` fields written as given (a field left out when `None`); its `Date` header is `date`.
fn sent_with(marker: &str, to: &str, cc: Option<&str>, bcc: Option<&str>, date: DateTime<Utc>) -> Vec<u8> {
    let mut out = format!("From: The Person <person@one.test>\r\nTo: {to}\r\n");
    if let Some(c) = cc {
        out.push_str(&format!("Cc: {c}\r\n"));
    }
    if let Some(b) = bcc {
        out.push_str(&format!("Bcc: {b}\r\n"));
    }
    out.push_str(&format!(
        "Subject: {marker}\r\nDate: {}\r\nMessage-ID: <{}@one.test>\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nThe body of {marker}.\r\n",
        date.to_rfc2822(),
        marker.replace(' ', "-")
    ));
    out.into_bytes()
}

/// Carol, Dave and Erin each wrote to her (which makes their stubs), long enough ago to be in the
/// first sync's month.
fn three_correspondents(one: &crate::imap_server::ImapServer, tag: &str) {
    one.deliver(USER_ONE, "INBOX", &from(CAROL, &format!("{tag} carol wrote"), "Hello", ago(20)), ago(20));
    one.deliver(USER_ONE, "INBOX", &from(DAVE, &format!("{tag} dave wrote"), "Hello", ago(20)), ago(20));
    one.deliver(USER_ONE, "INBOX", &from(ERIN, &format!("{tag} erin wrote"), "Hello", ago(20)), ago(20));
}

fn acts(inbox: &sovereign_comms::mail::Inbox, c: &sovereign_comms::mail::ContactIdentity) -> u32 {
    entry(inbox, c).map(|e| e.acts).unwrap_or(0)
}

/// CM18: a contact in `Cc`, or in `Bcc`, counts as one in `To` does: each contact the message
/// addresses counts once.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm18_a_message_sent_counts_for_each_contact_in_to_cc_or_bcc() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm18-cc-bcc", &servers);
    three_correspondents(one, "cm18 cc");
    one.deliver_with_flags(
        USER_ONE,
        "Sent",
        &sent_with("cm18 cc one message", "Carol <carol@carol.test>", Some("Dave <dave@DAVE.test>"), Some("erin@erin.test"), ago(3)),
        ago(3),
        &["\\Seen"],
    );
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    let additions = additions_over(persona.db.clone());
    let (carol, dave, erin) = (contact(&persona.store, CAROL.2), contact(&persona.store, DAVE.2), contact(&persona.store, ERIN.2));
    let inbox = persona.store.inbox(&read(&additions).await, Utc::now());
    assert_eq!(acts(&inbox, &carol), 1, "the contact in To: {:?}", addresses(&inbox));
    assert_eq!(acts(&inbox, &dave), 1, "the contact in Cc does not count: {:?}", addresses(&inbox));
    assert_eq!(acts(&inbox, &erin), 1, "the contact in Bcc does not count: {:?}", addresses(&inbox));
}

/// CM18: one message naming a contact in two fields, or twice in one, counts once for that contact.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm18_a_contact_named_twice_in_one_message_counts_once() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm18-twice", &servers);
    three_correspondents(one, "cm18 twice");
    one.deliver_with_flags(
        USER_ONE,
        "Sent",
        &sent_with("cm18 twice to and cc", "carol@carol.test", Some("Carol <carol@carol.test>, dave@dave.test"), Some("carol@CAROL.test"), ago(3)),
        ago(3),
        &["\\Seen"],
    );
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    let additions = additions_over(persona.db.clone());
    let (carol, dave) = (contact(&persona.store, CAROL.2), contact(&persona.store, DAVE.2));
    let inbox = persona.store.inbox(&read(&additions).await, Utc::now());
    assert_eq!(acts(&inbox, &carol), 1, "Carol, in To, Cc and Bcc of one message, does not count once: {:?}", addresses(&inbox));
    assert_eq!(acts(&inbox, &dave), 1, "Dave, in Cc beside Carol: {:?}", addresses(&inbox));
}

/// CM18: the server's date of her Sent copy places it, not its `Date` header: dated by the server
/// inside the window it counts, though its header is older than the window; dated by the server
/// before the window it counts for nothing, though its header is recent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm18_the_servers_date_of_her_sent_copy_places_it_in_the_window() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm18-server-date", &servers);
    three_correspondents(one, "cm18 server date");
    // Stored by her server three days ago, its header written 45 days ago.
    one.deliver_with_flags(USER_ONE, "Sent", &sent_with("cm18 server date to carol", "carol@carol.test", None, None, ago(45)), ago(3), &["\\Seen"]);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account_verified_by(one, USER_ONE, PROVIDER_ONE);
    account.sync().await;
    // Stored by her server 45 days ago, its header written two days ago; fetched by a later sync,
    // above the cursor whatever its date (CM6).
    one.deliver_with_flags(USER_ONE, "Sent", &sent_with("cm18 server date to dave", "dave@dave.test", None, None, ago(2)), ago(45), &["\\Seen"]);
    account.sync().await;
    assert_eq!(the_stored(&persona.store, "cm18 server date to dave").folders.len(), 1, "precondition: the message is fetched");

    let additions = additions_over(persona.db.clone());
    let (carol, dave) = (contact(&persona.store, CAROL.2), contact(&persona.store, DAVE.2));
    let inbox = persona.store.inbox(&read(&additions).await, Utc::now());
    assert_eq!(acts(&inbox, &carol), 1, "a Sent copy the server dates in the window does not count: {:?}", addresses(&inbox));
    assert_eq!(acts(&inbox, &dave), 0, "a Sent copy the server dates before the window counts: {:?}", addresses(&inbox));
}

/// CM18: when her server gives no date for her Sent copy, the `Date` her client wrote places it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm18_failing_the_servers_date_the_date_her_client_wrote_places_it() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm18-written-date", &servers);
    three_correspondents(one, "cm18 written date");
    let recent = one.deliver_with_flags(USER_ONE, "Sent", &sent_with("cm18 written date to carol", "carol@carol.test", None, None, ago(4)), ago(1), &["\\Seen"]);
    let old = one.deliver_with_flags(USER_ONE, "Sent", &sent_with("cm18 written date to dave", "dave@dave.test", None, None, ago(50)), ago(1), &["\\Seen"]);
    one.withhold_internal_date(USER_ONE, "Sent", recent);
    one.withhold_internal_date(USER_ONE, "Sent", old);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    assert_eq!(the_stored(&persona.store, "cm18 written date to carol").received_at, None, "precondition: no server date");
    assert_eq!(the_stored(&persona.store, "cm18 written date to dave").received_at, None, "precondition: no server date");

    let additions = additions_over(persona.db.clone());
    let (carol, dave) = (contact(&persona.store, CAROL.2), contact(&persona.store, DAVE.2));
    let inbox = persona.store.inbox(&read(&additions).await, Utc::now());
    assert_eq!(acts(&inbox, &carol), 1, "her client's date in the window does not place it there: {:?}", addresses(&inbox));
    assert_eq!(acts(&inbox, &dave), 0, "her client's date before the window counts: {:?}", addresses(&inbox));
}
