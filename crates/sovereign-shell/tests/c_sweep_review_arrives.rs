//! **C-SWEEP SW5, a review received by sync reaches this device's message bodies** (spec ch. 09,
//! SW5, the message half, v2.0.205), between her devices, in-process, with no node listening. Each
//! device is an encrypted in-memory store, its document service, its row sync service
//! (`SyncService`), and the stored bodies of the messages it holds (a fake of the store's
//! `MailBodies`, which counts its writes). A sync round exchanges every non-document table both
//! ways, as the node does (`compute_all_row_diffs`, `get_rows`, `apply_rows`), as
//! `c_sweep_two_devices.rs` does.
//!
//! The contract's lines:
//! - « **Her review reaches every device that holds the message.** Messages do not travel (ch. 13,
//!   CM4), so each device keeps its own stored body. The review state travels with the record, as
//!   above; a device that holds the message applies it to its stored body when the state arrives: a
//!   dismissal restores the value as written, a dismissal taken back puts the token back. So a value
//!   she dismissed reaches the model as written on every device. »
//! - « **A device that does not hold the message** (the phone, where mail is out of v0.0.14) changes
//!   the record's state only, and counts the message neither rewritten nor left: nothing there could
//!   be rewritten, and an outcome that could never clear would be false. »
//! - « **confirming** keeps the token. »
//!
//! **The seams** (the smallest the tests need):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `sovereign_p2p::PiiReviewArrived` | `#[async_trait] pub trait PiiReviewArrived: Send + Sync { async fn review_arrived(&self, record_ids: Vec<String>); }`, exported at the crate's root as `SyncService` is | what a device does when reviews arrive by sync |
//! | `SyncService::on_pii_review_arrived` | `pub fn on_pii_review_arrived(&self, hook: Arc<dyn PiiReviewArrived>)` | after a sync applies rows of the personal-data records' table, the hook is called with the ids of the records whose review state a received row changed on this device (it may be called with more; never with fewer) |
//! | `PiiReview::apply_received_review` | `pub async fn apply_received_review(&self, record_ids: &[String]) -> anyhow::Result<ReviewOutcome>` (`sovereign-ai`) | brings this device's stored message bodies in line with each record's state as it stands now: dismissed, the value as written; confirmed or suspected, its token. It writes a body only when it changes it, and touches no document (a document's review travels as its own version). A message this device does not hold, or a review with no mail, is counted neither rewritten nor left |
//!
//! The shell's own wiring (its sync service given a hook that calls `apply_received_review` over the
//! persona's message bodies) is read in the source, in `src/l4c_mends_shell_tests.rs`.
//!
//! **Readings** (the implementer may report one as wrong):
//! - « When the state arrives »: within the seconds after the sync round that brings it; the tests
//!   wait up to five seconds, in case the hook's work is spawned.
//! - « The value as written »: the body holds the value, and no token of its record. « The token
//!   back »: the body is the one its ingest wrote.
//! - Both devices ingest the same message, so they hold the same records and tokens (ch. 13, CM10:
//!   « two devices that ingest the same message make the same records and tokens »): a precondition,
//!   checked.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sovereign_ai::docs_host::build_document_service;
use sovereign_ai::docs_host::testing::{account_key, encrypted_memory_store};
use sovereign_ai::pii::mail::RegexMailIngest;
use sovereign_ai::pii::review::{PiiReview, ReviewOutcome};
use sovereign_comms::pii_hook::{MailBodies, MailIngestHook};
use sovereign_crypto::account_key::AccountKey;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::{PiiKind, ReviewState, SourceKind};
use sovereign_db::traits::GraphDB;
use sovereign_docs::DocumentService;
use sovereign_p2p::libp2p::identity::Keypair;
use sovereign_p2p::libp2p::PeerId;
use sovereign_p2p::{PiiReviewArrived, SyncService, VersionStore};

const IBAN: &str = "CH93 0076 2011 6238 5295 7";
const TEXT: &str = "Hello, please pay to CH93 0076 2011 6238 5295 7 by Friday.";
/// The message's identity, as the engine gives it (CM7's keyed hash: 32 bytes).
const IDENTITY: [u8; 32] = [0x5E; 32];
const PAIR_KEY: [u8; 32] = [0x6b; 32];

/// The stored bodies of the messages a device holds, by identity; each write counted.
#[derive(Default)]
struct Bodies {
    map: Mutex<HashMap<Vec<u8>, String>>,
    writes: AtomicUsize,
}

impl Bodies {
    fn holding(identity: &[u8], body: &str) -> Arc<Bodies> {
        let b = Bodies::default();
        b.map.lock().unwrap().insert(identity.to_vec(), body.to_string());
        Arc::new(b)
    }
    fn body(&self) -> String {
        self.map.lock().unwrap().get(IDENTITY.as_slice()).cloned().unwrap_or_default()
    }
    fn writes(&self) -> usize {
        self.writes.load(Ordering::SeqCst)
    }
}

impl MailBodies for Bodies {
    fn tokenised_body(&self, identity: &[u8]) -> Option<String> {
        self.map.lock().unwrap().get(identity).cloned()
    }
    fn rewrite_body(&self, identity: &[u8], body: &str) -> Result<(), String> {
        let mut m = self.map.lock().unwrap();
        match m.get_mut(identity) {
            Some(b) => {
                *b = body.to_string();
                self.writes.fetch_add(1, Ordering::SeqCst);
                Ok(())
            }
            None => Err("not a message this device holds".into()),
        }
    }
}

struct Device {
    store: Arc<EncryptedGraphDB>,
    docs: Arc<DocumentService>,
    key: Arc<AccountKey>,
    sync: SyncService,
    peer: PeerId,
}

async fn device(tag: &str, seed: u8) -> Device {
    std::env::set_var("SOVEREIGN_DATA_DIR", std::env::temp_dir().join(format!("sov-sw5-arrives-{}", std::process::id())));
    let store = encrypted_memory_store(tag).await;
    let key = account_key();
    let keypair = Keypair::ed25519_from_bytes([seed; 32]).unwrap();
    let peer = keypair.public().to_peer_id();
    let sync = SyncService::new(store.clone() as Arc<dyn GraphDB>, peer.to_string(), [9u8; 32], keypair, VersionStore::ephemeral());
    Device { docs: Arc::new(build_document_service(store.clone(), Some(key.clone()), peer.to_string())), store, key, sync, peer }
}

fn pair_up(a: &Device, b: &Device) {
    a.sync.add_pair_key(b.peer.to_string(), PAIR_KEY);
    b.sync.add_pair_key(a.peer.to_string(), PAIR_KEY);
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

/// The message ingested on `d`, as a fetch does: its tokenised body.
async fn ingest(d: &Device) -> String {
    RegexMailIngest::new(d.store.clone(), d.key.clone()).tokenise(&IDENTITY, TEXT).await.expect("the message is scanned")
}

/// The IBAN's record found in the message, on `d`.
async fn message_record(d: &Device) -> Option<String> {
    d.store
        .list_pii_records(None, None, Some(false))
        .await
        .unwrap()
        .into_iter()
        .filter(|r| r.deleted_at.is_none() && r.kind == PiiKind::Iban)
        .find(|r| r.sources.iter().any(|s| s.source_kind == SourceKind::Message))
        .and_then(|r| r.id_string())
}

async fn state_on(d: &Device, record: &str) -> ReviewState {
    d.store.get_pii_record(record).await.unwrap().review_state
}

/// What a device does when reviews arrive: its review, over the bodies it holds (or none),
/// applied; each outcome kept.
struct Applies {
    review: PiiReview,
    outcomes: Mutex<Vec<ReviewOutcome>>,
}

#[async_trait::async_trait]
impl PiiReviewArrived for Applies {
    async fn review_arrived(&self, record_ids: Vec<String>) {
        let outcome = self.review.apply_received_review(&record_ids).await.expect("the received review is applied");
        self.outcomes.lock().unwrap().push(outcome);
    }
}

fn hook(d: &Device, mail: Option<Arc<Bodies>>) -> Arc<Applies> {
    let mut review = PiiReview::new(d.docs.clone(), d.key.clone());
    if let Some(m) = mail {
        review = review.with_mail(m as Arc<dyn MailBodies>);
    }
    let h = Arc::new(Applies { review, outcomes: Mutex::new(Vec::new()) });
    d.sync.on_pii_review_arrived(h.clone() as Arc<dyn PiiReviewArrived>);
    h
}

fn review(d: &Device, mail: &Arc<Bodies>) -> PiiReview {
    PiiReview::new(d.docs.clone(), d.key.clone()).with_mail(mail.clone() as Arc<dyn MailBodies>)
}

/// Waits up to five seconds for `cond`.
async fn within(mut cond: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(5);
    while Instant::now() < end {
        if cond() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    cond()
}

/// Two devices holding the same message, each having ingested it; the record id they share.
async fn two_holding(tag: &str) -> (Device, Arc<Bodies>, Device, Arc<Bodies>, String, String) {
    let a = device(&format!("{tag}-a"), 0xA3).await;
    let b = device(&format!("{tag}-b"), 0xB4).await;
    pair_up(&a, &b);
    let (body_a, body_b) = (ingest(&a).await, ingest(&b).await);
    assert!(!body_a.contains(IBAN) && body_a.contains("[pii:"), "precondition: the ingest tokenised the IBAN: {body_a:?}");
    assert_eq!(body_a, body_b, "precondition (CM10): two devices that ingest the same message make the same tokens");
    let rid = message_record(&a).await.expect("precondition: the record on the first device");
    assert_eq!(message_record(&b).await.as_deref(), Some(rid.as_str()), "precondition (CM10): the same record on both");
    round(&a, &b).await;
    (a, Bodies::holding(&IDENTITY, &body_a), b, Bodies::holding(&IDENTITY, &body_b), rid, body_b)
}

/// SW5: a dismissal on one device restores the value as written in the stored body of the other
/// device that holds the message, once; taking it back there puts the token back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sw5_a_dismissal_received_by_sync_rewrites_the_body_of_a_device_holding_the_message() {
    let (a, mail_a, b, mail_b, rid, tokenised) = two_holding("dismiss").await;
    let _on_b = hook(&b, Some(mail_b.clone()));

    review(&a, &mail_a).dismiss(&[rid.clone()]).await.unwrap();
    assert!(mail_a.body().contains(IBAN), "precondition: the dismissal restored the value on the device where she made it");
    round(&a, &b).await;
    assert_eq!(state_on(&b, &rid).await, ReviewState::Dismissed, "precondition: the review state travelled");
    let restored = within(|| mail_b.body().contains(IBAN)).await;
    assert!(restored, "a dismissal received restores the value as written in this device's stored body: {:?}", mail_b.body());
    assert!(!mail_b.body().contains(&format!("[pii:{rid}]")), "no token of the record is left there: {:?}", mail_b.body());
    assert_eq!(mail_b.writes(), 1, "the stored body is rewritten once");

    review(&a, &mail_a).take_back_dismissal(&[rid.clone()]).await.unwrap();
    round(&a, &b).await;
    assert_eq!(state_on(&b, &rid).await, ReviewState::Confirmed, "precondition: the taking back travelled");
    let back = within(|| mail_b.body() == tokenised).await;
    assert!(back, "a dismissal taken back puts the token back in this device's stored body: {:?}", mail_b.body());
}

/// SW5: « confirming keeps the token »: a confirmation received writes nothing to the body.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sw5_a_confirmation_received_keeps_the_token_and_writes_nothing() {
    let (a, mail_a, b, mail_b, rid, tokenised) = two_holding("confirm").await;
    let on_b = hook(&b, Some(mail_b.clone()));
    review(&a, &mail_a).confirm(&[rid.clone()]).await.unwrap();
    round(&a, &b).await;
    assert_eq!(state_on(&b, &rid).await, ReviewState::Confirmed, "precondition: the confirmation travelled");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(mail_b.body(), tokenised, "the token stays");
    assert_eq!(mail_b.writes(), 0, "nothing is written");
    for o in on_b.outcomes.lock().unwrap().iter() {
        assert!(o.left.is_empty(), "nothing is left: {o:?}");
    }
}

/// SW5: « A device that does not hold the message […] changes the record's state only, and counts
/// the message neither rewritten nor left ». Two of them: one with no mail at all (the phone), one
/// whose store does not hold this message.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sw5_a_device_without_the_message_changes_only_the_records_state() {
    let (a, mail_a, b, mail_b, rid, _) = two_holding("without").await;
    let _on_b = hook(&b, Some(mail_b.clone()));
    let phone = device("without-phone", 0xC5).await;
    pair_up(&a, &phone);
    let on_phone = hook(&phone, None);
    let other = device("without-other", 0xD6).await;
    pair_up(&a, &other);
    let other_mail = Arc::new(Bodies::default());
    let on_other = hook(&other, Some(other_mail.clone()));
    round(&a, &phone).await;
    round(&a, &other).await;

    review(&a, &mail_a).dismiss(&[rid.clone()]).await.unwrap();
    round(&a, &phone).await;
    round(&a, &other).await;
    assert_eq!(state_on(&phone, &rid).await, ReviewState::Dismissed, "the record's state changes on the phone");
    assert_eq!(state_on(&other, &rid).await, ReviewState::Dismissed, "and on a device that does not hold the message");
    tokio::time::sleep(Duration::from_millis(500)).await;
    for (who, h) in [("the phone", &on_phone), ("the other device", &on_other)] {
        for o in h.outcomes.lock().unwrap().iter() {
            assert!(o.rewritten.is_empty(), "{who}: nothing is counted rewritten: {o:?}");
            assert!(o.left.is_empty(), "{who}: nothing is counted left, an outcome that could never clear: {o:?}");
        }
    }
    assert_eq!(other_mail.writes(), 0, "nothing is written where the message is not held");
}
