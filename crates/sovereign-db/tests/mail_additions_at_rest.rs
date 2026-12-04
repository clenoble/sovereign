//! The person's mail additions at rest (spec ch. 13, C-COMMS, CM15; the table decided by
//! delegation, 2026-11-28): through the encrypted layer, an addition's value is sealed in the plain
//! store under it, read back whole through the layer, written whole again by a later put, and an
//! undone one keeps nothing of its value. Over a real in-memory `SurrealGraphDB`, as
//! `fc3_choices_at_rest.rs` builds it.
//!
//! Written by the implementer, beside the step's tests (which hold the additions' behaviour and
//! their travel by device sync); not a contract test.
//!
//! Runs with `cargo test -p sovereign-db --features encryption --test mail_additions_at_rest`.

#![cfg(feature = "encryption")]

use std::sync::Arc;

use tokio::sync::RwLock;

use sovereign_crypto::device_key::DeviceKey;
use sovereign_crypto::index_key::IndexKey;
use sovereign_crypto::kek::Kek;
use sovereign_crypto::key_db::KeyDatabase;
use sovereign_crypto::master_key::MasterKey;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::MailAddition;
use sovereign_db::surreal::{StorageMode, SurrealGraphDB};
use sovereign_db::traits::GraphDB;

/// A value nothing else in the store holds, so its absence at rest means something.
const VALUE: &str = "{\"Favourite\":{\"contact\":\"Zanzibar Quokka\"}}";
const ID: &str = "mail_addition:0f0e0d0c0b0a09080706050403020100";

fn uniq() -> String {
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    format!("{}-{n}-{nanos}", std::process::id())
}

async fn layered() -> (Arc<SurrealGraphDB>, EncryptedGraphDB) {
    let raw = Arc::new(SurrealGraphDB::new(StorageMode::Memory).await.unwrap());
    raw.connect().await.unwrap();
    raw.init_schema().await.unwrap();
    let u = uniq();
    let kdb = |s: &str| Arc::new(RwLock::new(KeyDatabase::new(std::env::temp_dir().join(format!("sovereign-mail-additions-{u}-{s}-keys.db")))));
    let mk = MasterKey::from_passphrase(b"a passphrase", b"salt").unwrap();
    let edb = EncryptedGraphDB::new(
        raw.clone() as Arc<dyn GraphDB>,
        kdb("doc"),
        kdb("msg"),
        kdb("thr"),
        kdb("conv"),
        kdb("con"),
        kdb("shr"),
        Arc::new(Kek::generate()),
        Arc::new(IndexKey::generate()),
        Arc::new(DeviceKey::derive(&mk, "mail-additions-device").unwrap()),
    );
    (raw, edb)
}

fn row(value: &str, deleted: bool) -> MailAddition {
    MailAddition {
        id: None,
        value: value.to_string(),
        value_nonce: None,
        modified_at: chrono::Utc::now(),
        deleted_at: deleted.then(|| chrono::Utc::now().to_rfc3339()),
    }
}

#[tokio::test]
async fn a_mail_addition_is_sealed_at_rest_and_read_back_whole() {
    let (raw, edb) = layered().await;
    edb.put_mail_addition(ID, row(VALUE, false)).await.unwrap();

    let at_rest = raw.get_mail_addition(ID).await.unwrap();
    assert!(!at_rest.value.contains("Zanzibar"), "the value is in clear at rest: {}", at_rest.value);
    assert!(at_rest.value_nonce.is_some(), "the value at rest has no nonce: it was not sealed");

    let back = edb.get_mail_addition(ID).await.unwrap();
    assert_eq!(back.value, VALUE);
    assert_eq!(back.id_string().as_deref(), Some(ID));
    let listed = edb.list_mail_additions_including_deleted().await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].value, VALUE);

    // Written again, whole: a later value replaces the earlier.
    edb.put_mail_addition(ID, row("{\"later\":true}", false)).await.unwrap();
    assert_eq!(edb.get_mail_addition(ID).await.unwrap().value, "{\"later\":true}");
    assert_eq!(edb.list_mail_additions_including_deleted().await.unwrap().len(), 1, "a put replaces its row, it adds none");
}

#[tokio::test]
async fn an_undone_mail_addition_keeps_nothing_of_its_value() {
    let (raw, edb) = layered().await;
    edb.put_mail_addition(ID, row(VALUE, false)).await.unwrap();
    edb.put_mail_addition(ID, row("", true)).await.unwrap();

    let at_rest = raw.get_mail_addition(ID).await.unwrap();
    assert!(at_rest.value.is_empty() && at_rest.value_nonce.is_none(), "the tombstone keeps a value at rest");
    let back = edb.get_mail_addition(ID).await.unwrap();
    assert!(back.deleted_at.is_some(), "the tombstone is not said undone");
    assert!(back.value.is_empty());
}

#[tokio::test]
async fn a_value_in_clear_below_the_layer_is_not_trusted() {
    let (raw, edb) = layered().await;
    raw.put_mail_addition(ID, row(VALUE, false)).await.unwrap();
    assert!(edb.get_mail_addition(ID).await.unwrap().value.is_empty(), "a value written below the layer is read as hers");
}
