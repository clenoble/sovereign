//! The devices and rows the counter-bound tests stand on (`counter_bound_new_rows.rs`,
//! `counter_bound_refused_said.rs`): see the header of `counter_bound_new_rows.rs`.
#![allow(dead_code)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Once};

use chrono::Utc;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::{
    ChannelType, Contact, Conversation, Entity, EntityKind, MailAddition, Message, MessageDirection, Milestone,
    PiiKind, PiiRecord, RelationType, ReviewState, ShareChannel, ShareRecord, SuggestionSource,
};
use sovereign_db::GraphDB;
use sovereign_docs::DocumentService;
use sovereign_p2p::libp2p::identity::Keypair;
use sovereign_p2p::libp2p::PeerId;
use sovereign_p2p::protocol::sync::{EncryptedRow, SyncTable};
use sovereign_p2p::sync_service::RowApplyReport;
use sovereign_p2p::{SyncService, VersionStore};

pub const PAIR_KEY: [u8; 32] = [0x5a; 32];
pub const TRANSPORT_KEY: [u8; 32] = [7u8; 32];

/// Her device's clock before anything arrives: it has seen a little.
pub const HER_CLOCK: u64 = 5;

/// Counters implausibly far beyond what her device has seen.
pub const FAR: [u64; 2] = [u64::MAX, u64::MAX / 2];

/// Every table the row sync carries. The match fails to compile when a table is added.
pub fn every_table() -> Vec<SyncTable> {
    fn listed(t: SyncTable) {
        match t {
            SyncTable::Thread
            | SyncTable::Entity
            | SyncTable::PiiRecord
            | SyncTable::ShareRecord
            | SyncTable::Contact
            | SyncTable::Message
            | SyncTable::Conversation
            | SyncTable::Milestone
            | SyncTable::Relationship
            | SyncTable::SuggestedLink
            | SyncTable::MailAddition => {}
        }
    }
    let all = vec![
        SyncTable::Thread,
        SyncTable::Entity,
        SyncTable::PiiRecord,
        SyncTable::ShareRecord,
        SyncTable::Contact,
        SyncTable::Message,
        SyncTable::Conversation,
        SyncTable::Milestone,
        SyncTable::Relationship,
        SyncTable::SuggestedLink,
        SyncTable::MailAddition,
    ];
    all.iter().for_each(|t| listed(*t));
    all
}

// ----------------------------------------------------------------- devices --

/// Points `SOVEREIGN_DATA_DIR` at a fresh temporary directory when the run did not set one.
pub fn guard_data_dir() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        if std::env::var_os("SOVEREIGN_DATA_DIR").is_none() {
            let p = std::env::temp_dir().join(format!("sov-counter-bound-tests-{}", std::process::id()));
            std::fs::create_dir_all(&p).expect("a temporary data directory");
            std::env::set_var("SOVEREIGN_DATA_DIR", &p);
        }
    });
}

pub fn fresh_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let d = std::env::temp_dir().join(format!("sov-counter-bound-{}-{n}-{nanos}-{tag}", std::process::id()));
    std::fs::create_dir_all(&d).expect("a temporary directory");
    d
}

pub struct Dev {
    pub db: Arc<EncryptedGraphDB>,
    pub docs: Arc<DocumentService>,
    pub sync: Arc<SyncService>,
    pub peer: PeerId,
    pub seed: u8,
    pub versions: PathBuf,
}

/// The device's version store's file, its clock at `clock`.
pub fn write_clock(path: &PathBuf, clock: u64) {
    std::fs::write(path, format!("{{\"own_counter\":{clock},\"rows\":{{}}}}")).expect("setup: the version store's file");
}

pub async fn device(tag: &str, seed: u8, clock: u64) -> Dev {
    guard_data_dir();
    let versions = fresh_dir(tag).join("sync_versions.json");
    write_clock(&versions, clock);
    let (db, docs) = crate::doc_harness::encrypted_store(tag).await;
    let sync = service(&db, &docs, seed, &versions);
    assert_eq!(clock_on_disk(&versions), clock, "setup: the device starts with its clock as written");
    let peer = Keypair::ed25519_from_bytes([seed; 32]).unwrap().public().to_peer_id();
    Dev { db, docs, sync, peer, seed, versions }
}

/// A row sync service over the device's store and version file (built at each unlock: a session).
pub fn service(db: &Arc<EncryptedGraphDB>, docs: &Arc<DocumentService>, seed: u8, versions: &PathBuf) -> Arc<SyncService> {
    let kp = Keypair::ed25519_from_bytes([seed; 32]).unwrap();
    let peer = kp.public().to_peer_id();
    let vs = VersionStore::load_or_default(versions.clone());
    Arc::new(
        SyncService::new(db.clone() as Arc<dyn GraphDB>, peer.to_string(), TRANSPORT_KEY, kp, vs).with_documents(docs.clone()),
    )
}

pub fn pair(a: &Dev, b: &Dev) {
    a.sync.add_pair_key(b.peer.to_string(), PAIR_KEY);
    b.sync.add_pair_key(a.peer.to_string(), PAIR_KEY);
}

/// The clock as it persists (what a restart would start from).
pub fn clock_on_disk(path: &PathBuf) -> u64 {
    VersionStore::load_or_default(path.clone()).own_counter()
}

pub static SEEDS: AtomicU64 = AtomicU64::new(0);

pub fn next_seed() -> u8 {
    // Never one of the named devices' seeds (0xA1, 0xB2, 0xC3, 0xD4).
    (SEEDS.fetch_add(1, Ordering::SeqCst) % 0x70 + 0x20) as u8
}

// --------------------------------------------------------------- the rows --

/// A row of `table` written on `d`, new to every other device; its id.
pub async fn make_row(d: &Dev, table: SyncTable, tag: &str) -> String {
    let now = Utc::now();
    match table {
        SyncTable::Thread => d.docs.thread_create(&format!("Thread {tag}"), "").await.expect("setup: a thread"),
        SyncTable::Entity => {
            d.db.create_entity(Entity::new(format!("Entity {tag}"), EntityKind::Org)).await.unwrap().id_string().unwrap()
        }
        SyncTable::PiiRecord => d
            .db
            .create_pii_record(PiiRecord {
                id: None,
                kind: PiiKind::Iban,
                value_encrypted: "c2VhbGVkLXZhbHVl".into(),
                value_nonce: "bm9uY2U=".into(),
                label: Some(format!("record {tag}")),
                entity_id: None,
                stored_secret: false,
                confidence: 0.9,
                sources: vec![],
                discovered_at: now,
                last_revealed_at: None,
                use_count: 0,
                review_state: ReviewState::Confirmed,
                review_stamp: None,
                deleted_at: None,
            })
            .await
            .unwrap()
            .id_string()
            .unwrap(),
        SyncTable::ShareRecord => d
            .db
            .create_share_record(ShareRecord {
                id: None,
                pii_record_id: format!("pii_record:{tag}"),
                to_entity_id: format!("entity:{tag}"),
                via_message_id: None,
                via_url: None,
                shared_at: now,
                channel: ShareChannel::Email,
                via_url_nonce: None,
                to_address: None,
                to_address_nonce: None,
                not_confirmed: false,
            })
            .await
            .unwrap()
            .id_string()
            .unwrap(),
        SyncTable::Contact => d.db.create_contact(Contact::new(format!("Contact {tag}"), false)).await.unwrap().id_string().unwrap(),
        SyncTable::Conversation => d
            .db
            .create_conversation(Conversation::new(format!("Conversation {tag}"), ChannelType::Email, vec![]))
            .await
            .unwrap()
            .id_string()
            .unwrap(),
        SyncTable::Message => {
            let conv = d
                .db
                .create_conversation(Conversation::new(format!("Conversation of {tag}"), ChannelType::Email, vec![]))
                .await
                .unwrap()
                .id_string()
                .unwrap();
            d.db
                .create_message(Message::new(conv, ChannelType::Email, MessageDirection::Inbound, "contact:x".into(), vec![], format!("message {tag}")))
                .await
                .unwrap()
                .id_string()
                .unwrap()
        }
        SyncTable::Milestone => {
            d.db.create_milestone(Milestone::new(format!("Milestone {tag}"), "thread:t".into(), String::new())).await.unwrap().id_string().unwrap()
        }
        SyncTable::Relationship => d
            .db
            .create_relationship(&format!("document:a{tag}"), &format!("document:b{tag}"), RelationType::References, 0.5)
            .await
            .unwrap()
            .id_string()
            .unwrap(),
        SyncTable::SuggestedLink => d
            .db
            .create_suggested_link(
                &format!("document:a{tag}"),
                &format!("document:b{tag}"),
                RelationType::Supports,
                0.7,
                "related",
                SuggestionSource::Consolidation,
            )
            .await
            .unwrap()
            .id_string()
            .unwrap(),
        SyncTable::MailAddition => {
            let id = format!("mail_addition:{}", tag.replace(|c: char| !c.is_ascii_alphanumeric(), ""));
            d.db
                .put_mail_addition(&id, MailAddition { id: None, value: format!("note {tag}"), value_nonce: None, modified_at: now, deleted_at: None })
                .await
                .unwrap();
            id
        }
    }
}

/// Whether `d` holds the row `id` of `table`.
pub async fn holds(d: &Dev, table: SyncTable, id: &str) -> bool {
    match table {
        SyncTable::Thread => d.db.get_thread(id).await.is_ok(),
        SyncTable::Entity => d.db.get_entity(id).await.is_ok(),
        SyncTable::PiiRecord => d.db.get_pii_record(id).await.is_ok(),
        SyncTable::ShareRecord => d.db.get_share_record(id).await.is_ok(),
        SyncTable::Contact => d.db.get_contact(id).await.is_ok(),
        SyncTable::Message => d.db.get_message(id).await.is_ok(),
        SyncTable::Conversation => d.db.get_conversation(id).await.is_ok(),
        SyncTable::Milestone => d.db.get_milestone(id).await.is_ok(),
        SyncTable::Relationship => d.db.get_relationship(id).await.is_ok(),
        SyncTable::SuggestedLink => d.db.get_suggested_link(id).await.is_ok(),
        SyncTable::MailAddition => d.db.get_mail_addition(id).await.is_ok(),
    }
}

/// The rows `from` sends `to` for `ids`, stamped and signed by `from`.
pub async fn rows(from: &Dev, to: &Dev, table: SyncTable, ids: &[String]) -> Vec<EncryptedRow> {
    from.sync.get_rows(table, ids, &to.peer).await.expect("setup: the sender packages its rows")
}

pub async fn apply(to: &Dev, from: &Dev, table: SyncTable, rows: Vec<EncryptedRow>) -> RowApplyReport {
    to.sync.apply_rows(table, rows, &from.peer).await.expect("apply_rows answers")
}

/// A device far ahead, paired with `her`, sends her one row of `table` new to her; the row as sent.
pub async fn far_row(her: &Dev, table: SyncTable, counter: u64, tag: &str) -> (Dev, String, Vec<EncryptedRow>) {
    let far = device(&format!("far-{tag}"), next_seed(), counter - 1).await;
    pair(her, &far);
    let id = make_row(&far, table, tag).await;
    let sent = rows(&far, her, table, &[id.clone()]).await;
    assert_eq!(sent.len(), 1, "setup: the far device sends its {table:?} row");
    assert_eq!(sent[0].version_counter, counter, "setup: the far device stamped its {table:?} row with its own counter");
    assert_eq!(sent[0].version_device, far.peer.to_string(), "setup: the row is the far device's own, under its real peer id");
    (far, id, sent)
}

/// Her next local stamp: a row she writes now, as it would leave her device.
pub async fn next_stamp(her: &Dev, to: &Dev, tag: &str) -> u64 {
    let id = make_row(her, SyncTable::Entity, &format!("next-{tag}")).await;
    let r = rows(her, to, SyncTable::Entity, &[id]).await;
    assert_eq!(r.len(), 1, "her new row is sent");
    r[0].version_counter
}

