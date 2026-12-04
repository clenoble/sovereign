//! **CM9 — A fetch saves its keys once.**
//!
//! « The keys a fetch mints for its new messages, contacts and conversations are saved together,
//! once, before any row is stored. Through v0.0.13 each new message rewrote the whole key file with
//! a flush, so a first sync of a thousand messages wrote about 170 MB. The rule that no row is
//! stored under a key not yet saved holds (ch. 07). » (spec ch. 13, C-COMMS)
//!
//! **What L1's store mints at a fetch, read before writing these tests (2026-11-27):** nothing. The
//! persona's mail store holds no key file: it seals its index and each original under one key
//! derived from the persona's key when the store is opened, and a message's identity and a
//! contact's are keyed hashes under keys derived the same way. A fetch mints no per-message,
//! per-contact or per-conversation key, and it writes no row to the persona's graph store, whose
//! key databases (ch. 07) mint and save a key at each row's first write. Conversations are not
//! built. So the tests hold the fault CM9 names, whatever file a later lot puts keys in:
//! - between two messages ingested in one fetch, no file the device already holds is written
//!   again: a file rewritten per message (a key file, or any other) is the fault of v0.0.13. Files
//!   that appear (each message's original, once) are allowed; a file written once per fetch is
//!   allowed;
//! - a fetch writes no message, contact or conversation row to the persona's graph store, where
//!   each would mint its key and save its key database by itself (ch. 07, as built);
//! - after the fetch, the store opened again opens every message it lists: no row was stored under
//!   a key that was not saved.
//!
//! **How the files are read:** every file under the device's data directory, read whole at each
//! call of the personal-data ingest (the engine asks it once per new message, CM10), before the
//! fetch and after it. A write between two reads that leaves the bytes as they were is not seen;
//! a sealed file written again holds a new nonce, so each save of one is seen.
//!
//! **Its limits:** keys saved in a new file per message would appear as new files, which are
//! allowed here; « before any row is stored » is held only as « every row opens after a reopening »,
//! since L1's store names no key file to compare the order of writes against.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use sovereign_comms::mail::{MailStore, StoredBody};
use sovereign_db::GraphDB;

use crate::gate_support::all_files;
use crate::ingest_hook::*;
use crate::support::*;

type Snapshot = BTreeMap<PathBuf, Vec<u8>>;

fn snapshot(base: &std::path::Path) -> Snapshot {
    all_files(base).into_iter().collect()
}

/// The files held at `before` whose bytes differ, or which are gone, at `after`.
fn rewritten(before: &Snapshot, after: &Snapshot) -> Vec<PathBuf> {
    before.iter().filter(|(p, b)| after.get(*p) != Some(*b)).map(|(p, _)| p.clone()).collect()
}

const MESSAGES: usize = 16;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm9_between_two_messages_ingested_in_one_fetch_no_file_already_written_is_written_again() {
    let servers = Servers::start().await;
    let one = &servers.one;
    // New messages from as many verified senders: each makes a contact stub too.
    for i in 0..MESSAGES {
        let domain = format!("sender{i}.example.test");
        let m = received(&format!("cm9 message {i}"), &format!("Sender {i} <s{i}@{domain}>"), &[&dmarc_pass(&domain)], ago(3));
        one.deliver(USER_ONE, "INBOX", &m, ago(3));
    }
    let device = Device::new("cm9-once", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let hook = FakeIngest::new(&[EMAIL_VALUE]);
    let reads: Arc<Mutex<Vec<Snapshot>>> = Arc::new(Mutex::new(Vec::new()));
    {
        let reads = reads.clone();
        let base = device.base();
        hook.set_probe(move || reads.lock().unwrap().push(snapshot(&base)));
    }
    let mut account = ingested(persona.account_verified_by(one, USER_ONE, PROVIDER_ONE), hook.clone());

    let before = snapshot(&device.base());
    account.sync().await;
    let after = snapshot(&device.base());

    assert_eq!(hook.calls().len(), MESSAGES, "precondition: each new message is ingested once (CM10)");
    assert_eq!(persona.store.contacts().len(), MESSAGES, "precondition: each verified sender made its contact stub (CM14)");
    let reads = reads.lock().unwrap();
    let mut found = Vec::new();
    for (i, pair) in reads.windows(2).enumerate() {
        for p in rewritten(&pair[0], &pair[1]) {
            found.push(format!("between the ingest of message {} and {}: {}", i + 1, i + 2, p.display()));
        }
    }
    assert!(
        found.is_empty(),
        "a file already written was written again between two messages of one fetch ({} times):\n{}",
        found.len(),
        found.join("\n")
    );
    assert!(after.len() > before.len(), "the control: the fetch wrote files the reads could see");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm9_a_fetch_writes_no_message_contact_or_conversation_row_to_the_graph_store() {
    let servers = Servers::start().await;
    let one = &servers.one;
    for i in 0..4 {
        let domain = format!("row{i}.example.test");
        let m = received(&format!("cm9 row {i}"), &format!("<r{i}@{domain}>"), &[&dmarc_pass(&domain)], ago(2));
        one.deliver(USER_ONE, "INBOX", &m, ago(2));
    }
    let device = Device::new("cm9-rows", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = ingested(persona.account_verified_by(one, USER_ONE, PROVIDER_ONE), FakeIngest::new(&[EMAIL_VALUE]));
    account.sync().await;
    assert_eq!(persona.store.messages().len(), 4, "precondition: the fetch stored its messages");

    let db = persona.db.clone();
    assert!(db.list_all_messages().await.unwrap().is_empty(), "a fetch wrote message rows to the graph store, each minting its own key");
    assert!(db.list_contacts().await.unwrap().is_empty(), "a fetch wrote contact rows to the graph store, each minting its own key");
    assert!(db.list_conversations(None).await.unwrap().is_empty(), "a fetch wrote conversation rows to the graph store, each minting its own key");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm9_after_a_fetch_the_store_opened_again_opens_every_message_it_lists() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let mut sent = Vec::new();
    for i in 0..6 {
        let m = crate::cm10_original_and_body::mail_with_body(&format!("cm9 reopen {i}"), &format!("Write to {EMAIL_VALUE}, note {i}."), 2);
        one.deliver(USER_ONE, if i % 2 == 0 { "INBOX" } else { "Archive" }, &m, ago(2));
        sent.push(m);
    }
    let device = Device::new("cm9-reopen", &servers);
    {
        let persona = device.persona(A, MAIL_KEY_A);
        let mut account = ingested(persona.account(one, USER_ONE), FakeIngest::new(&[EMAIL_VALUE]));
        account.sync().await;
    }
    let store = MailStore::open(&device.base(), A, MAIL_KEY_A).expect("the store opens again");
    let listed = store.messages();
    assert_eq!(listed.len(), sent.len(), "the store opened again does not list every message fetched");
    for m in &listed {
        let o = store.original(&m.identity).unwrap_or_else(|e| panic!("a message listed after the fetch does not open: {e:?}"));
        assert!(sent.contains(&o), "a message's original is not one the server served");
        match store.body(&m.identity) {
            Some(StoredBody::Tokenised(b)) => assert!(!b.contains(EMAIL_VALUE), "a stored body holds the value: {b:?}"),
            other => panic!("a message scanned at the fetch does not open its body after a reopening: {other:?}"),
        }
    }
}
