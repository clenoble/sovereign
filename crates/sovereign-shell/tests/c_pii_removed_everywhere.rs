//! **A secret she removes keeps nothing on any device** (spec ch. 09, *redact*, and ch. 05, *Previous
//! values*, v2.0.214; decided by the project owner, 2026-11-28: « Un seul geste pour tous les
//! appareils »), across two of her devices, in-process, as `c_sweep_two_devices.rs` builds them:
//! each an encrypted in-memory store with its document service under her account key (which paired
//! devices share) and its row sync service; a round exchanges every non-document table both ways.
//!
//! - Ch. 09: « removing a record, a secret she stored or a value found in her content, empties its
//!   value and its nonce before the removal travels, so no device keeps it, and Previous values on
//!   the others keeps the line without the value ». « Dismissing a finding is another gesture: it
//!   keeps the record and its sealed value, which later saves are matched against (C-SWEEP SW5). »
//!
//! **How it is read here** (the implementer may report a reading as wrong, not edit it):
//! - « She removes »: `GraphDB::soft_delete_pii_record` on her device's store, the one gesture both
//!   hosts call for every record (the shell's « Delete » of a personal-data row, the app's
//!   `redact_pii_record`); the same for a stored secret and for a value found in her content.
//! - « No device keeps it », read as « gone, not hidden » (as `cm21_password.rs`'s `brought_back`
//!   reads it): every record of the store, the deleted ones included, brought back unmarked into a
//!   new store; none of them opens, under her account key, to the secret. On the device where she
//!   removed it and on the one the removal reached.
//! - « Previous values on the others keeps the line without the value »: no pending previous value
//!   of the record on the other device, unsealed under that device's transport key, holds the sealed
//!   value it replaced, or a record that opens to the secret.
//! - « Dismissing keeps the sealed value »: after `PiiReview::dismiss`, the record is not deleted and
//!   opens to the value, on both devices.
//!
//! **The seams:** `GraphDB::soft_delete_pii_record` (every store): marks the record deleted and
//! empties its `value_encrypted` and its `value_nonce` in the same write, before anything can carry
//! it to another device. The Previous values half is `sovereign-p2p`'s
//! (`tests/removed_secret_previous_values.rs`). Nothing else new.
//!
//! Here because the shell links `sovereign-ai`'s document service and review with `sovereign-p2p`,
//! which do not link each other in their own tests.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::sync::Arc;

use sovereign_ai::docs_host::testing::{account_key, encrypted_memory_store};
use sovereign_ai::docs_host::{build_document_service, create, new_user_document};
use sovereign_ai::pii::review::PiiReview;
use sovereign_crypto::account_key::AccountKey;
use sovereign_crypto::vault::EncryptedBlob;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::{PiiKind, PiiRecord, ReviewState, SourceKind};
use sovereign_db::traits::GraphDB;
use sovereign_docs::DocumentService;
use sovereign_p2p::libp2p::identity::Keypair;
use sovereign_p2p::libp2p::PeerId;
use sovereign_p2p::{SyncService, VersionStore};

const IBAN: &str = "CH93 0076 2011 6238 5295 7";
const SECRET: &str = "correct horse battery staple 7";
const PAIR_KEY: [u8; 32] = [0x5a; 32];
/// The key each device seals its previous values under (`SyncService::new`'s transport key).
const TRANSPORT_KEY: [u8; 32] = [7u8; 32];

struct Device {
    store: Arc<EncryptedGraphDB>,
    docs: Arc<DocumentService>,
    key: Arc<AccountKey>,
    sync: SyncService,
    peer: PeerId,
}

async fn device(tag: &str, seed: u8) -> Device {
    std::env::set_var("SOVEREIGN_DATA_DIR", std::env::temp_dir().join(format!("sov-pii-removed-{}", std::process::id())));
    let store = encrypted_memory_store(tag).await;
    let key = account_key();
    let keypair = Keypair::ed25519_from_bytes([seed; 32]).unwrap();
    let peer = keypair.public().to_peer_id();
    let sync = SyncService::new(store.clone() as Arc<dyn GraphDB>, peer.to_string(), TRANSPORT_KEY, keypair, VersionStore::ephemeral());
    Device { docs: Arc::new(build_document_service(store.clone(), Some(key.clone()), peer.to_string())), store, key, sync, peer }
}

/// Two of her paired devices.
async fn pair(tag: &str) -> (Device, Device) {
    let a = device(&format!("{tag}-a"), 0xA1).await;
    let b = device(&format!("{tag}-b"), 0xB2).await;
    a.sync.add_pair_key(b.peer.to_string(), PAIR_KEY);
    b.sync.add_pair_key(a.peer.to_string(), PAIR_KEY);
    (a, b)
}

/// One round of row sync between `a` and `b`, both ways, every table.
async fn round(a: &Device, b: &Device) {
    let ma = a.sync.build_manifest().await.unwrap();
    let mb = b.sync.build_manifest().await.unwrap();
    for (table, diff) in sovereign_p2p::sync_engine::compute_all_row_diffs(&ma, &mb) {
        if !diff.need_from_remote.is_empty() {
            let rows = b.sync.get_rows(table, &diff.need_from_remote, &a.peer).await.unwrap();
            a.sync.apply_rows(table, rows, &b.peer).await.unwrap();
        }
        if !diff.push_to_remote.is_empty() {
            let rows = a.sync.get_rows(table, &diff.push_to_remote, &b.peer).await.unwrap();
            b.sync.apply_rows(table, rows, &a.peer).await.unwrap();
        }
    }
}

/// The document `id` as `from` stores it, applied on `to`.
async fn send_doc(from: &DocumentService, to: &DocumentService, id: &str) {
    let st = from.stored_state(id).await.unwrap();
    to.apply_wire(st.document, st.meta).await.unwrap();
}

/// Whether a record's sealed value opens, under `key`, to `secret`.
fn opens_to(r: &PiiRecord, key: &AccountKey, secret: &str) -> bool {
    EncryptedBlob::from_pair(r.value_encrypted.clone(), r.value_nonce.clone()).decrypt_to_string(key).is_ok_and(|v| v == secret)
}

/// Every record of `store`, the deleted ones included, brought back unmarked into a new store:
/// whether one of them opens to `secret`.
async fn brought_back_opens(store: &EncryptedGraphDB, key: &AccountKey, secret: &str, tag: &str) -> bool {
    let restored = encrypted_memory_store(tag).await;
    for mut r in store.list_pii_records_including_deleted().await.expect("the store lists its records") {
        r.id = None;
        r.deleted_at = None;
        restored.create_pii_record(r).await.expect("a record is brought back");
    }
    restored.list_pii_records(None, None, None).await.expect("the new store lists its records").iter().any(|r| opens_to(r, key, secret))
}

/// Whether a pending previous value of `record` on `d` still holds the secret: its sealed prior,
/// unsealed under the device's transport key, carries `sealed` (the value it replaced), or reads as
/// a record that opens to `secret`.
async fn previous_values_hold(d: &Device, record: &str, sealed: &str, secret: &str) -> bool {
    for r in d.store.list_pending_row_recoveries().await.unwrap().into_iter().filter(|r| r.row_id == record) {
        let (Some(ct), Some(nonce)) = (from_base64(&r.prior_ciphertext), from_base64(&r.prior_nonce)) else { continue };
        let Ok(nonce) = <[u8; 24]>::try_from(nonce) else { continue };
        let Ok(plain) = sovereign_crypto::aead::decrypt(&ct, &nonce, &TRANSPORT_KEY) else { continue };
        if !sealed.is_empty() && plain.windows(sealed.len()).any(|w| w == sealed.as_bytes()) {
            return true;
        }
        if serde_json::from_slice::<PiiRecord>(&plain).is_ok_and(|p| opens_to(&p, &d.key, secret)) {
            return true;
        }
    }
    false
}

/// Standard base64 (with padding), as the previous values are stored; `None` when it is not.
fn from_base64(s: &str) -> Option<Vec<u8>> {
    const ABC: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let s = s.trim_end_matches('=');
    let (mut out, mut acc, mut bits) = (Vec::new(), 0u32, 0u32);
    for c in s.bytes() {
        let v = ABC.iter().position(|&x| x == c)? as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// A secret she stored on `a`, as the vault stores it (under her account key), travelled to `b`.
async fn stored_secret_on_both(a: &Device, b: &Device) -> (String, String) {
    let blob = EncryptedBlob::encrypt_str(SECRET, &a.key).unwrap();
    let rec = a
        .store
        .create_pii_record(PiiRecord {
            id: None,
            kind: PiiKind::Password,
            value_encrypted: blob.ciphertext_b64.clone(),
            value_nonce: blob.nonce_b64,
            label: Some("bank login".into()),
            entity_id: None,
            stored_secret: true,
            confidence: 1.0,
            sources: vec![],
            discovered_at: chrono::Utc::now(),
            last_revealed_at: None,
            use_count: 0,
            review_state: ReviewState::Confirmed,
            review_stamp: None,
            deleted_at: None,
        })
        .await
        .unwrap();
    round(a, b).await;
    (rec.id_string().unwrap(), blob.ciphertext_b64)
}

/// A value found in her content on `a` (a document holding an IBAN, analysed under her key), the
/// document and its record travelled to `b`. Returns the record's id and its sealed value.
async fn found_value_on_both(a: &Device, b: &Device) -> (String, String) {
    let id = create(&a.docs, new_user_document("Bank", "thread:t", format!("pay to {IBAN}"))).await.unwrap().id;
    send_doc(&a.docs, &b.docs, &id).await;
    round(a, b).await;
    let r = a
        .store
        .list_pii_records(None, None, Some(false))
        .await
        .unwrap()
        .into_iter()
        .find(|r| r.kind == PiiKind::Iban && r.sources.iter().any(|s| s.source_kind == SourceKind::Document && s.source_id == id))
        .expect("setup: the value found in the document has its record");
    (r.id_string().unwrap(), r.value_encrypted)
}

/// She removes `record` on `a`; a round; on both devices nothing opens to `secret`, and Previous
/// values on `b` holds nothing of it.
async fn removed_everywhere(a: &Device, b: &Device, record: &str, sealed: &str, secret: &str, what: &str, tag: &str) {
    for (d, name) in [(a, "a"), (b, "b")] {
        assert!(brought_back_opens(&d.store, &d.key, secret, &format!("{tag}-before-{name}")).await, "setup ({what}): {name} holds the secret");
    }
    a.store.soft_delete_pii_record(record).await.unwrap();
    round(a, b).await;
    assert!(b.store.get_pii_record(record).await.unwrap().deleted_at.is_some(), "setup ({what}): the removal reached b");
    for (d, name) in [(a, "a"), (b, "b")] {
        assert!(
            !brought_back_opens(&d.store, &d.key, secret, &format!("{tag}-after-{name}")).await,
            "{what}: a record of {name}'s store, brought back unmarked, still opens to the secret she removed"
        );
    }
    assert!(!previous_values_hold(b, record, sealed, secret).await, "{what}: Previous values on b still holds the secret she removed");
}

// ======================================================================= removing

/// A secret she stored, removed on one device: nothing opens to it on either device.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stored_secret_she_removes_opens_on_no_device() {
    let (a, b) = pair("removed-stored").await;
    let (id, sealed) = stored_secret_on_both(&a, &b).await;
    removed_everywhere(&a, &b, &id, &sealed, SECRET, "a stored secret", "removed-stored").await;
}

/// A value found in her content, removed on one device by the same gesture: nothing opens to it on
/// either device.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_value_found_in_her_content_she_removes_opens_on_no_device() {
    let (a, b) = pair("removed-found").await;
    let (id, sealed) = found_value_on_both(&a, &b).await;
    removed_everywhere(&a, &b, &id, &sealed, IBAN, "a value found in her content", "removed-found").await;
}

// ======================================================================= dismissing

/// Dismissing a finding is another gesture: the record stays, its sealed value opens, on the device
/// where she dismissed it and on the one the dismissal reached.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_finding_she_dismisses_keeps_its_sealed_value_on_both_devices() {
    let (a, b) = pair("dismissed").await;
    let (id, _) = found_value_on_both(&a, &b).await;
    PiiReview::new(a.docs.clone(), a.key.clone()).dismiss(&[id.clone()]).await.unwrap();
    round(&a, &b).await;
    for (d, name) in [(&a, "a"), (&b, "b")] {
        let r = d.store.get_pii_record(&id).await.unwrap();
        assert_eq!(r.review_state, ReviewState::Dismissed, "setup: the dismissal is on {name}");
        assert!(r.deleted_at.is_none(), "a dismissal removes nothing on {name}");
        assert!(opens_to(&r, &d.key, IBAN), "a dismissed finding keeps its sealed value on {name}, for later saves to match");
    }
}
