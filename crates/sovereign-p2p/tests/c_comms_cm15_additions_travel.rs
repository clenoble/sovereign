//! **C-COMMS CM15, step L4b: her mail additions travel by device sync** (spec ch. 13, *Email,
//! read-only — contract (C-COMMS)*).
//!
//! « Favourites, a contact's nature, the filing choices and the promotions are the person's additions.
//! They travel by device sync, keyed by a message's identity (CM7) or a contact's (CM14), never by a
//! local record id. Messages, conversations and contact stubs derived from a fetch are not synced:
//! each device derives them from its own fetch. »
//!
//! The mail engine's tests stand device sync in with one graph store given to two devices
//! (`crates/sovereign-comms/tests/mail_engine/cm15_additions.rs`). Here the same additions go through
//! real device sync: two devices from `wire_common` (each its own encrypted store and sync service),
//! paired; rows move as `node.rs` moves them for the initiator of a round, every table of the manifest
//! (`compute_all_row_diffs`, then `get_rows` / `apply_rows`), each device initiating in turn, then the
//! documents (`settle`), as `fc3_choices_not_synced.rs` runs it. A store of the graph that the sync
//! does not carry (as a remembered thread choice is not) would not pass.
//!
//! **How the tests read it:** each device opens its own mail store, in its own directory, under the
//! persona's key her devices share; each computes a contact's and a message's identity itself (it
//! fetches nothing here: `MailStore::contact_identity` and `MailStore::message_identity`). What she
//! adds on one device (`MailAdditions` over that device's encrypted store) is not on the other before
//! a sync, and is there after one, found by the identities the other computed. What she undoes on one
//! device is undone on the other after the next sync. A later choice of nature replaces the earlier.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

mod wire_common;

use std::sync::Arc;

use sovereign_comms::mail::{AccountId, Additions, MailAdditions, MailStore, Nature};
use sovereign_comms::EmailAccountConfig;
use sovereign_core::auth::PersonaKind;
use sovereign_db::GraphDB;
use sovereign_p2p::sync_engine::compute_all_row_diffs;
use wire_common::*;

/// The persona's key for her mail store, the one her devices share.
const MAIL_KEY: [u8; 32] = [0x5A; 32];

/// Every table's rows, `a` initiating, as `node.rs` runs a round.
async fn rows(a: &Device, b: &Device) {
    let (ma, mb) = (manifest(a).await, manifest(b).await);
    for (table, diff) in compute_all_row_diffs(&ma, &mb) {
        if !diff.need_from_remote.is_empty() {
            let rows = b.sync.get_rows(table, &diff.need_from_remote, &a.peer).await.expect("rows from b");
            a.sync.apply_rows(table, rows, &b.peer).await.expect("rows on a");
        }
        if !diff.push_to_remote.is_empty() {
            let rows = a.sync.get_rows(table, &diff.push_to_remote, &b.peer).await.expect("rows from a");
            b.sync.apply_rows(table, rows, &a.peer).await.expect("rows on b");
        }
    }
}

async fn full_sync(a: &Device, b: &Device) {
    for _ in 0..3 {
        rows(a, b).await;
        rows(b, a).await;
        settle(a, b, 4).await;
    }
}

/// A fresh directory for a device's mail store: its own data directory, which does not travel.
fn data_dir(tag: &str) -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let d = std::env::temp_dir().join(format!("sov-cm15-travel-{tag}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn account() -> AccountId {
    AccountId::of(&EmailAccountConfig {
        imap_host: "imap.one.test".into(),
        imap_port: 993,
        smtp_host: "imap.one.test".into(),
        smtp_port: 465,
        username: "person@one.test".into(),
        display_name: None,
    })
}

const RAW: &[u8] = b"From: Dave <dave@dave.test>\r\nTo: person@one.test\r\nSubject: Invoice\r\nMessage-ID: <cm15-travel@dave.test>\r\n\r\nThe invoice.\r\n";

async fn mine(a: &MailAdditions, on: &str) -> Additions {
    a.read().await.unwrap_or_else(|e| panic!("her additions cannot be read on {on}: {e:?}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm15_her_mail_additions_travel_by_device_sync_keyed_by_identity_and_so_does_their_undoing() {
    let a = device("cm15-mail-a", 81).await;
    let b = device("cm15-mail-b", 82).await;
    pair(&a, &b);
    let store_a = MailStore::open(&data_dir("a"), PersonaKind::Primary, MAIL_KEY).expect("a's mail store opens");
    let store_b = MailStore::open(&data_dir("b"), PersonaKind::Primary, MAIL_KEY).expect("b's mail store opens");
    let (carol_a, carol_b) = (store_a.contact_identity("carol@carol.test"), store_b.contact_identity("carol@carol.test"));
    let (dave_a, dave_b) = (store_a.contact_identity("dave@dave.test"), store_b.contact_identity("dave@dave.test"));
    let (m_a, m_b) = (store_a.message_identity(&account(), RAW), store_b.message_identity(&account(), RAW));
    assert_eq!(carol_a, carol_b, "precondition: both devices compute one contact identity");
    assert_eq!(m_a, m_b, "precondition: both devices compute one message identity");

    let on_a = MailAdditions::new(a.edb.clone() as Arc<dyn GraphDB>);
    let on_b = MailAdditions::new(b.edb.clone() as Arc<dyn GraphDB>);
    on_a.set_favourite(&carol_a, true).await.expect("a favourite, on a");
    on_a.set_nature(&carol_a, Nature::Person).await.expect("a nature, on a");
    on_a.set_nature(&dave_a, Nature::Person).await.expect("a nature, on a");
    on_a.set_nature(&dave_a, Nature::Automatic).await.expect("a nature chosen again, on a");
    on_a.file_contact(&carol_a, "thread-letters").await.expect("a rule, on a");
    on_a.file_message(&m_a, "thread-invoices").await.expect("one message filed, on a");
    on_a.link_document(&carol_a, "document-for-carol", now()).await.expect("a document linked, on a");

    let before = mine(&on_b, "b").await;
    assert!(
        !before.is_favourite(&carol_b) && before.contact_filing(&carol_b).is_none() && before.message_filing(&m_b).is_none(),
        "precondition: before a sync, b holds none of what she added on a"
    );

    full_sync(&a, &b).await;
    let after = mine(&on_b, "b").await;
    assert!(after.is_favourite(&carol_b), "the favourite made on a did not travel to b");
    assert_eq!(after.nature(&carol_b), Some(Nature::Person), "Carol's nature did not travel to b");
    assert_eq!(after.nature(&dave_b), Some(Nature::Automatic), "Dave's nature on b is not her later choice");
    assert_eq!(after.contact_filing(&carol_b).as_deref(), Some("thread-letters"), "the rule for Carol did not travel to b");
    assert_eq!(after.message_filing(&m_b).as_deref(), Some("thread-invoices"), "the message's filing did not travel to b");
    assert_eq!(after.linked_documents(&carol_b), vec!["document-for-carol".to_string()], "the document linked to Carol did not travel to b");

    // On b, she undoes two of them; after the next sync, a finds them undone, and the rest kept.
    on_b.set_favourite(&carol_b, false).await.expect("no longer a favourite, on b");
    on_b.unfile_contact(&carol_b).await.expect("the rule undone, on b");
    full_sync(&b, &a).await;
    let on_a_now = mine(&on_a, "a").await;
    assert!(!on_a_now.is_favourite(&carol_a), "the favourite taken back on b is still a favourite on a");
    assert_eq!(on_a_now.contact_filing(&carol_a), None, "the rule undone on b still files on a");
    assert_eq!(on_a_now.message_filing(&m_a).as_deref(), Some("thread-invoices"), "a filing she did not undo is lost on a");
    assert_eq!(on_a_now.nature(&dave_a), Some(Nature::Automatic), "a nature she did not change is lost on a");
}
