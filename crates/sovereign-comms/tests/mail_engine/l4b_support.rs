//! What the tests of step L4b stand on (CM15 to CM18, the person's additions, the inbox's order and
//! filing): correspondents her provider verified, her own mail to one of them, the threads she files
//! into, and readers of the store's contacts and of the inbox.

#![allow(dead_code)]

use std::sync::Arc;

use chrono::{DateTime, Utc};
use sovereign_comms::mail::{Additions, ContactIdentity, Inbox, InboxEntry, MailAdditions, MailStore, MessageIdentity};
use sovereign_db::schema::Thread;
use sovereign_db::GraphDB;

use crate::cm16_threads::threaded;
use crate::support::*;

/// Correspondents her first provider verified (CM24), each with its domain.
pub const CAROL: (&str, &str, &str) = ("Carol <carol@carol.test>", "carol.test", "carol@carol.test");
pub const DAVE: (&str, &str, &str) = ("Dave <dave@dave.test>", "dave.test", "dave@dave.test");
pub const ERIN: (&str, &str, &str) = ("Erin <erin@erin.test>", "erin.test", "erin@erin.test");

/// A mail from a verified correspondent (`who`: its `From`, its domain, its address), with its own
/// `Message-ID` made from `marker`, answering nothing. `marker` is in its body.
pub fn from(who: (&str, &str, &str), marker: &str, subject: &str, date: DateTime<Utc>) -> Vec<u8> {
    threaded(marker, who.0, who.1, &format!("{}@{}", marker.replace(' ', "-"), who.1), None, &[], subject, date)
}

/// Her own mail, as her mail client files it in the folder the server marks `\Sent`, its `To` field
/// written as given. `marker` is in its body; its `Date` header is `date`.
pub fn sent_to(marker: &str, to: &str, in_reply_to: Option<&str>, date: DateTime<Utc>) -> Vec<u8> {
    let mut out = format!(
        "From: The Person <person@one.test>\r\nTo: {to}\r\nSubject: {marker}\r\nDate: {}\r\nMessage-ID: <{}@one.test>\r\n",
        date.to_rfc2822(),
        marker.replace(' ', "-")
    );
    if let Some(p) = in_reply_to {
        out.push_str(&format!("In-Reply-To: <{p}>\r\nReferences: <{p}>\r\n"));
    }
    out.push_str(&format!("MIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nThe body of {marker}.\r\n"));
    out.into_bytes()
}

/// The contact stub the store derived for `address` (normalised); the test fails if there is none.
pub fn contact(store: &MailStore, address: &str) -> ContactIdentity {
    store
        .contacts()
        .into_iter()
        .find(|c| c.address == address)
        .unwrap_or_else(|| panic!("precondition: the store holds a contact stub for {address}"))
        .identity
}

/// The identity of the one stored message holding `marker`.
pub fn message(store: &MailStore, marker: &str) -> MessageIdentity {
    the_stored(store, marker).identity
}

/// What her additions are on this device now; the test fails if they cannot be read.
pub async fn read(additions: &MailAdditions) -> Additions {
    additions.read().await.unwrap_or_else(|e| panic!("her additions cannot be read: {e:?}"))
}

/// Her additions over `synced`, the persona's graph store that device sync carries.
pub fn additions_over(synced: Arc<dyn GraphDB>) -> MailAdditions {
    MailAdditions::new(synced)
}

/// A thread of hers, named `name`, in the persona's graph store; its id.
pub async fn thread(db: &dyn GraphDB, name: &str) -> String {
    db.create_thread(Thread::new(name.to_string(), String::new()))
        .await
        .expect("the thread is created")
        .id_string()
        .expect("a created thread has an id")
}

/// The inbox's entry for `contact`, if the inbox lists it.
pub fn entry<'a>(inbox: &'a Inbox, contact: &ContactIdentity) -> Option<&'a InboxEntry> {
    inbox.entries.iter().find(|e| &e.contact == contact)
}

/// The place of `contact` among the inbox's entries; the test fails if it is not listed.
pub fn place(inbox: &Inbox, contact: &ContactIdentity, who: &str) -> usize {
    inbox.entries.iter().position(|e| &e.contact == contact).unwrap_or_else(|| panic!("{who} is not among the inbox's entries: {:?}", addresses(inbox)))
}

pub fn addresses(inbox: &Inbox) -> Vec<String> {
    inbox.entries.iter().map(|e| format!("{} ({} acts{})", e.address, e.acts, if e.favourite { ", favourite" } else { "" })).collect()
}
