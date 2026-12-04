//! **A secret she removes keeps nothing on any device** (spec ch. 05, *Previous values*, v2.0.214;
//! decided by the project owner, 2026-11-28: « Un seul geste pour tous les appareils »):
//!
//! « When the copy that arrives is a PII record removed on another device, Previous values keeps the
//! line, which device and when, without the value it replaced, and offers no « Restore » for it; and
//! a restore of a PII record never writes a value into a record marked deleted. »
//!
//! And ch. 09, *redact*: « removing a record, a secret she stored or a value found in her content,
//! empties its value and its nonce before the removal travels, so no device keeps it ».
//!
//! **How it is read here** (the implementer may report a reading as wrong, not edit it):
//! - Two of her devices, each a mock store and its row sync service, as in
//!   `c_sweep_review_stamp_bound.rs`; one round of row sync runs both ways, every table.
//! - « She removes » a record on a device: `GraphDB::soft_delete_pii_record`, the one gesture both
//!   hosts call for every record (the shell's « Delete » of a personal-data row, the app's
//!   `redact_pii_record`).
//! - « Without the value »: no pending previous value of that record, unsealed under the device's
//!   transport key as `SyncService::restore_row_recovery` unseals it, holds the sealed value or its
//!   nonce as they were before the removal (their strings are absent from it). A previous value
//!   that does not unseal at all holds nothing either. This holds for every pending previous value
//!   of the record, also one kept from an earlier change, before the removal arrived.
//! - « Keeps the line, which device and when »: a pending previous value of that record is still
//!   listed (`list_pending_row_recoveries`), naming the device the removal came from; its time is
//!   in the type (`overwritten_at`).
//! - « No device keeps it »: the record on the device the removal reached holds neither the sealed
//!   value nor its nonce.
//! - « Never writes a value into a record marked deleted »: a restore of any previous value of a
//!   removed record changes nothing in the record (its value, its nonce, still marked deleted), on
//!   the device the removal reached as on the device where she removed it; it is said as not done
//!   (`restore_previous_value` answers `NotRestored`, `restore_row_recovery` an error).
//! - « Offers no Restore »: the seam below says no for such a line, yes for the lines that are
//!   restorable today (a live record's, a thread's).
//!
//! **The seams:**
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `GraphDB::soft_delete_pii_record` (every store, the mock included) | as today | marks the record deleted and empties its `value_encrypted` and its `value_nonce` in the same write, before anything can carry the record to another device |
//! | `sovereign_p2p::sync_service::previous_value_offers_restore` | `pub async fn previous_value_offers_restore(db: &dyn sovereign_db::GraphDB, recovery_id: &str) -> bool` | whether the line of Previous values offers « Restore »: false for a PII record marked deleted, and for a table restore is not wired for; true for a thread, a contact and a live PII record, as both hosts offer it today. Both hosts take their `can_restore` from it. |
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::sync::Arc;

use base64::Engine;
use chrono::Utc;
use sovereign_db::mock::MockGraphDB;
use sovereign_db::schema::{PiiKind, PiiRecord, ReviewState, Thread};
use sovereign_db::GraphDB;
use sovereign_p2p::libp2p::identity::Keypair;
use sovereign_p2p::libp2p::PeerId;
use sovereign_p2p::sync_service::{previous_value_offers_restore, RestoreOutcome};
use sovereign_p2p::{SyncService, VersionStore};

const PAIR_KEY: [u8; 32] = [0x5a; 32];
/// The key each device seals its previous values under (`SyncService::new`'s transport key).
const TRANSPORT_KEY: [u8; 32] = [7u8; 32];

/// A secret as the vault stores it: sealed, with its nonce (any opaque strings).
const SEALED: &str = "c2VhbGVkLXNlY3JldC1vbmUtZm9yLXRoZS12YXVsdA==";
const NONCE: &str = "bm9uY2Utb2YtdGhlLWZpcnN0LXNlY3JldA==";
/// The same record's value after an earlier change on another device.
const SEALED_2: &str = "c2VhbGVkLXNlY3JldC10d28tYWZ0ZXItYS1jaGFuZ2U=";
const NONCE_2: &str = "bm9uY2Utb2YtdGhlLXNlY29uZC1zZWNyZXQ=";

struct Device {
    db: Arc<MockGraphDB>,
    sync: SyncService,
    peer: PeerId,
}

fn device(seed: u8) -> Device {
    let db = Arc::new(MockGraphDB::new());
    let keypair = Keypair::ed25519_from_bytes([seed; 32]).unwrap();
    let peer = keypair.public().to_peer_id();
    let sync = SyncService::new(db.clone() as Arc<dyn GraphDB>, peer.to_string(), TRANSPORT_KEY, keypair, VersionStore::ephemeral());
    Device { db, sync, peer }
}

/// Two of her paired devices.
fn pair() -> (Device, Device) {
    let a = device(0xA1);
    let b = device(0xB2);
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

/// A record on `a`, a stored secret or a value found in her content, travelled to `b`.
async fn record_on_both(a: &Device, b: &Device, stored_secret: bool) -> String {
    let rec = a
        .db
        .create_pii_record(PiiRecord {
            id: None,
            kind: if stored_secret { PiiKind::Password } else { PiiKind::Iban },
            value_encrypted: SEALED.into(),
            value_nonce: NONCE.into(),
            label: Some(if stored_secret { "bank login" } else { "an account number" }.into()),
            entity_id: None,
            stored_secret,
            confidence: if stored_secret { 1.0 } else { 0.9 },
            sources: vec![],
            discovered_at: Utc::now(),
            last_revealed_at: None,
            use_count: 0,
            review_state: ReviewState::Confirmed,
            review_stamp: None,
            deleted_at: None,
        })
        .await
        .unwrap();
    let id = rec.id_string().unwrap();
    round(a, b).await;
    assert_eq!(b.db.get_pii_record(&id).await.unwrap().value_encrypted, SEALED, "setup: the record travelled to b");
    id
}

/// What a pending previous value holds once unsealed under the device's transport key; `None` when
/// it does not unseal (it then holds nothing that opens).
fn unsealed(prior_ciphertext: &str, prior_nonce: &str) -> Option<Vec<u8>> {
    let b64 = base64::engine::general_purpose::STANDARD;
    let ct = b64.decode(prior_ciphertext).ok()?;
    let nonce_v = b64.decode(prior_nonce).ok()?;
    let nonce: [u8; 24] = nonce_v.try_into().ok()?;
    sovereign_crypto::aead::decrypt(&ct, &nonce, &TRANSPORT_KEY).ok()
}

fn contains(hay: &[u8], needle: &str) -> bool {
    hay.windows(needle.len()).any(|w| w == needle.as_bytes())
}

/// The device's pending previous values of `record`.
async fn previous_values_of(d: &Device, record: &str) -> Vec<sovereign_db::schema::RowRecovery> {
    d.db.list_pending_row_recoveries().await.unwrap().into_iter().filter(|r| r.row_id == record).collect()
}

/// No pending previous value of `record` on `d` holds any of `values` (sealed values or nonces).
async fn no_previous_value_holds(d: &Device, record: &str, values: &[&str], what: &str) {
    for r in previous_values_of(d, record).await {
        for v in values {
            assert!(
                !r.prior_ciphertext.contains(v) && !r.prior_nonce.contains(v),
                "{what}: a previous value of the removed record carries {v:?} in the clear"
            );
        }
        if let Some(plain) = unsealed(&r.prior_ciphertext, &r.prior_nonce) {
            for v in values {
                assert!(
                    !contains(&plain, v),
                    "{what}: Previous values still holds the removed secret ({v:?}) for the line of {} at {}",
                    r.peer,
                    r.overwritten_at
                );
            }
        }
    }
}

/// The record's value, nonce and deletion mark, as `d` holds it.
async fn held(d: &Device, record: &str) -> (String, String, bool) {
    let r = d.db.get_pii_record(record).await.unwrap();
    (r.value_encrypted, r.value_nonce, r.deleted_at.is_some())
}

/// Every pending previous value of `record` on `d`: its restore is said as not done and changes
/// nothing in the record, which stays marked deleted.
async fn every_restore_refused(d: &Device, record: &str, what: &str) {
    let lines = previous_values_of(d, record).await;
    for r in lines {
        let id = r.id_string().unwrap();
        let before = held(d, record).await;
        assert!(before.2, "setup ({what}): the record is marked deleted");
        let outcome = d.sync.restore_previous_value(&id).await;
        assert!(
            matches!(outcome, RestoreOutcome::NotRestored { .. }),
            "{what}: a restore of a removed secret's previous value is not said as not done: {outcome:?}"
        );
        assert_eq!(held(d, record).await, before, "{what}: a restore wrote into a record marked deleted");
        assert!(d.sync.restore_row_recovery(&id).await.is_err(), "{what}: the restore of a removed secret's previous value succeeded");
        assert_eq!(held(d, record).await, before, "{what}: a restore wrote into a record marked deleted");
    }
}

// ======================================================================= a removal that arrives

/// The removal of a stored secret, and of a value found in her content, reaches the other device:
/// no previous value there holds the value it replaced, the line stays listed with the device it
/// came from, the record there holds no value, and its line offers no « Restore ».
#[tokio::test]
async fn a_removal_that_arrives_keeps_the_line_without_the_value() {
    for stored_secret in [true, false] {
        let what = if stored_secret { "a stored secret" } else { "a value found in her content" };
        let (a, b) = pair();
        let id = record_on_both(&a, &b, stored_secret).await;

        a.db.soft_delete_pii_record(&id).await.unwrap();
        round(&a, &b).await;
        assert!(held(&b, &id).await.2, "setup ({what}): the removal reached b");

        let lines = previous_values_of(&b, &id).await;
        assert!(
            lines.iter().any(|r| r.peer == a.peer.to_string() && r.table == "pii_record"),
            "{what}: Previous values on b keeps the line of the removal, naming the device it came from: {:?}",
            lines.iter().map(|r| (&r.table, &r.peer, r.overwritten_at)).collect::<Vec<_>>()
        );
        no_previous_value_holds(&b, &id, &[SEALED, NONCE], what).await;

        let (value, nonce, _) = held(&b, &id).await;
        assert!(value != SEALED && nonce != NONCE, "{what}: the device the removal reached keeps the sealed value or its nonce");
        assert!(value.is_empty() && nonce.is_empty(), "{what}: the removed record keeps a value on b: {value:?} / {nonce:?}");

        for r in &lines {
            assert!(
                !previous_value_offers_restore(b.db.as_ref(), &r.id_string().unwrap()).await,
                "{what}: the line of a removed secret offers « Restore »"
            );
        }
        every_restore_refused(&b, &id, what).await;
    }
}

/// On the device where she removes it, the record itself keeps neither its value nor its nonce:
/// what travels carries nothing.
#[tokio::test]
async fn removing_a_record_empties_its_value_before_it_travels() {
    for stored_secret in [true, false] {
        let what = if stored_secret { "a stored secret" } else { "a value found in her content" };
        let (a, b) = pair();
        let id = record_on_both(&a, &b, stored_secret).await;
        a.db.soft_delete_pii_record(&id).await.unwrap();
        let (value, nonce, deleted) = held(&a, &id).await;
        assert!(deleted, "{what}: the record is marked deleted");
        assert!(value.is_empty() && nonce.is_empty(), "{what}: the record she removed keeps its value: {value:?} / {nonce:?}");
        // What the other device receives carries nothing either.
        let rows = a.sync.get_rows(sovereign_p2p::protocol::sync::SyncTable::PiiRecord, &[id.clone()], &b.peer).await.unwrap();
        b.sync.apply_rows(sovereign_p2p::protocol::sync::SyncTable::PiiRecord, rows, &a.peer).await.unwrap();
        let (value, nonce, deleted) = held(&b, &id).await;
        assert!(deleted && value.is_empty() && nonce.is_empty(), "{what}: the removal arrived with a value: {value:?} / {nonce:?}");
    }
}

/// A previous value kept from an earlier change of the record, before the removal arrived, holds
/// no value either once the removal is there, and no restore of it writes into the removed record.
#[tokio::test]
async fn an_earlier_previous_value_of_the_record_holds_no_value_once_it_is_removed() {
    let (a, b) = pair();
    let id = record_on_both(&a, &b, true).await;

    // She changes the secret on a: b keeps the value it replaced, as Previous values does.
    a.db.update_pii_record_value(&id, SEALED_2, NONCE_2).await.unwrap();
    round(&a, &b).await;
    assert_eq!(held(&b, &id).await.0, SEALED_2, "setup: the change reached b");
    let earlier = previous_values_of(&b, &id).await;
    assert!(
        earlier.iter().any(|r| unsealed(&r.prior_ciphertext, &r.prior_nonce).is_some_and(|p| contains(&p, SEALED))),
        "setup: b keeps the value the change replaced, sealed"
    );

    // Then she removes it.
    a.db.soft_delete_pii_record(&id).await.unwrap();
    round(&a, &b).await;
    assert!(held(&b, &id).await.2, "setup: the removal reached b");
    no_previous_value_holds(&b, &id, &[SEALED, NONCE, SEALED_2, NONCE_2], "an earlier previous value").await;
    every_restore_refused(&b, &id, "an earlier previous value").await;
}

/// On the device where she removes it, a previous value of the record kept there before (another
/// device had changed it) holds no value either once she has removed it, and offers no « Restore »:
/// a secret she removes leaves no value on any device, the device of her gesture included (decision
/// made by Claude Fable 5.2 (2026-11-28), based on principles set by the project owner (2026-11-14),
/// on her decision of the same day, « Un seul geste pour tous les appareils »). Its line stays listed.
#[tokio::test]
async fn on_the_device_of_her_gesture_an_earlier_previous_value_holds_no_value_once_she_removes_it() {
    let (a, b) = pair();
    let id = record_on_both(&a, &b, true).await;

    // b changes the secret; a keeps the value it replaced, sealed.
    b.db.update_pii_record_value(&id, SEALED_2, NONCE_2).await.unwrap();
    round(&a, &b).await;
    assert_eq!(held(&a, &id).await.0, SEALED_2, "setup: the change reached a");
    assert!(
        previous_values_of(&a, &id)
            .await
            .iter()
            .any(|r| unsealed(&r.prior_ciphertext, &r.prior_nonce).is_some_and(|p| contains(&p, SEALED))),
        "setup: a keeps the value the change replaced, sealed"
    );

    // She removes it on a; one round of sync follows, as it would.
    a.db.soft_delete_pii_record(&id).await.unwrap();
    round(&a, &b).await;
    let lines = previous_values_of(&a, &id).await;
    assert!(!lines.is_empty(), "on the device of her gesture, the line of the earlier change is no longer listed");
    no_previous_value_holds(&a, &id, &[SEALED, NONCE, SEALED_2, NONCE_2], "on the device of her gesture").await;
    for r in &lines {
        assert!(
            !previous_value_offers_restore(a.db.as_ref(), &r.id_string().unwrap()).await,
            "on the device of her gesture, a previous value of the removed secret still offers « Restore »"
        );
    }
}

/// On the device where she removes it: a previous value kept there before (another device had
/// changed the record) is never restored into the record marked deleted.
#[tokio::test]
async fn a_restore_never_writes_a_value_into_a_record_she_removed_here() {
    let (a, b) = pair();
    let id = record_on_both(&a, &b, true).await;

    // b changes the secret; a keeps the value it replaced.
    b.db.update_pii_record_value(&id, SEALED_2, NONCE_2).await.unwrap();
    round(&a, &b).await;
    assert_eq!(held(&a, &id).await.0, SEALED_2, "setup: the change reached a");
    assert!(!previous_values_of(&a, &id).await.is_empty(), "setup: a keeps a previous value of the record");

    // She removes it on a.
    a.db.soft_delete_pii_record(&id).await.unwrap();
    every_restore_refused(&a, &id, "on the device where she removed it").await;
}

// ======================================================================= what stays as it was

/// The control: a previous value of a live record is still restorable, offered and done, as
/// before; and a thread's line still offers « Restore ».
#[tokio::test]
async fn a_live_records_previous_value_is_still_restored() {
    let (a, b) = pair();
    let id = record_on_both(&a, &b, true).await;
    a.db.update_pii_record_value(&id, SEALED_2, NONCE_2).await.unwrap();
    round(&a, &b).await;
    let lines = previous_values_of(&b, &id).await;
    assert_eq!(lines.len(), 1, "setup: one previous value of the live record on b");
    let line = lines[0].id_string().unwrap();
    assert!(previous_value_offers_restore(b.db.as_ref(), &line).await, "a live record's previous value offers « Restore »");
    assert!(matches!(b.sync.restore_previous_value(&line).await, RestoreOutcome::Restored), "a live record's previous value is restored");
    assert_eq!(held(&b, &id).await, (SEALED.to_string(), NONCE.to_string(), false), "the restore put the earlier value back");

    // A thread's line, as both hosts offer it today.
    let t = b.db.create_thread(Thread::new("Work".into(), String::new())).await.unwrap();
    let tid = t.id_string().unwrap();
    let sealed = sovereign_crypto::aead::encrypt(&serde_json::to_vec(&t).unwrap(), &TRANSPORT_KEY).unwrap();
    let b64 = base64::engine::general_purpose::STANDARD;
    let rec = b.db.stash_row_recovery(&tid, "thread", &b64.encode(&sealed.0), &b64.encode(sealed.1), &a.peer.to_string()).await.unwrap();
    assert!(previous_value_offers_restore(b.db.as_ref(), &rec).await, "a thread's previous value offers « Restore »");
}

/// Dismissing is another gesture (ch. 09): a dismissed finding keeps its sealed value on both
/// devices.
#[tokio::test]
async fn a_dismissal_that_arrives_keeps_the_sealed_value() {
    let (a, b) = pair();
    let id = record_on_both(&a, &b, false).await;
    let stamp = Utc::now().format("%Y-%m-%dT%H:%M:%S%.6fZ").to_string();
    a.db.update_pii_record_review(&id, ReviewState::Dismissed, Some(&stamp)).await.unwrap();
    round(&a, &b).await;
    for (d, name) in [(&a, "a"), (&b, "b")] {
        let r = d.db.get_pii_record(&id).await.unwrap();
        assert_eq!(r.review_state, ReviewState::Dismissed, "setup: the dismissal is on {name}");
        assert_eq!((r.value_encrypted.as_str(), r.value_nonce.as_str()), (SEALED, NONCE), "a dismissed finding keeps its sealed value on {name}");
        assert!(r.deleted_at.is_none(), "a dismissal removes nothing on {name}");
    }
}
