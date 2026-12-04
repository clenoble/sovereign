//! **C-SWEEP, the message half** (spec ch. 09, *Idle sweep*, SW1 to SW10, as of v2.0.204; ch. 13,
//! C-COMMS, CM10), the part held in the shared crate: the state of a value found in a message, the
//! dismissals ingest reads, and her review of a value found in a message.
//!
//! The contract's lines held here:
//! - SW1: « A value replaced on any other path is suspected, shown in words on each row as « PII
//!   suspected - TBC » […] and waits in the review queue: she did not see it. » A message is fetched,
//!   never written in her editor: a value its ingest replaces is suspected.
//! - SW1: « A state is never lowered by another device's ingest. On the sync path, a record that
//!   already exists, received or local, keeps its state. »
//! - SW5: « A dismissal holds for as long as that value stands in that content […]. Ingest reads the
//!   dismissals at every save, on every device, and does not replace that value again. » For a
//!   message, ingest is its scan (at its fetch, or by the sweep).
//! - SW5, the message half: « A value found in a message […] is a row of the same window, in the
//!   same form as a document's: its label, its state in words, its line of details, its sources
//!   counting the message as a document is counted […]. **Dismissing it** restores the value as
//!   written in the message's stored body, from the encrypted original, which is never changed
//!   (ch. 13, CM10); a message has no versions, so the stored body is rewritten once. **Taking the
//!   dismissal back** puts its token back, confirmed; **confirming** keeps the token. »
//! - SW5: « Taking back a confirmation […] makes the value suspected again, and its token stays. »
//! - SW10, with « SW10's outcome counts messages with documents »: a message whose body cannot be
//!   rewritten does not stop the others, the outcome lists it as left, and the gesture done again
//!   completes it; a message already in the target form is not touched.
//!
//! **How the tests read it** (each a reading, the implementer may report one as wrong):
//! - « its sources counting the message as a document is counted » and « SW10's outcome counts
//!   messages with documents »: the message is listed in the same lists a document is, once, by the
//!   record's own source id for it (`ReviewRow::documents`, `ReviewOutcome::rewritten`,
//!   `ReviewOutcome::left`). Those lists are built and read by the hosts' protected tests, which
//!   build these structs whole, so no field is added to them.
//! - « rewritten once »: one dismissal writes the message's stored body once; pressed again on a
//!   body already as written, it writes nothing (SW10's « not touched »).
//! - the message's stored body is reached through a seam the store implements (`MailBodies`, below);
//!   here it is a fake the test steers, which counts its writes and can be made to refuse one. That
//!   the store's implementation keeps the body across a reopening and never changes the original is
//!   held in `sovereign-comms`, `tests/mail_engine/lsb_message_sweep.rs`.
//! - the messages' records are made by the real mail ingest (`RegexMailIngest`, lot L2), as a fetch
//!   or the sweep makes them.
//!
//! **The seams** (the smallest the tests need):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `sovereign_comms::pii_hook::MailBodies` | `pub trait MailBodies: Send + Sync { fn tokenised_body(&self, identity: &[u8]) -> Option<String>; fn rewrite_body(&self, identity: &[u8], body: &str) -> Result<(), String>; }`, not behind the mail feature (as `MailIngestHook` and `MailSource`) | the stored bodies of a persona's messages on this device, by the message's identity (CM7's bytes, as the ingest was given them): `tokenised_body` the body the store keeps when it is the tokenised form (none for a message it does not list, or not scanned, or with no text); `rewrite_body` replaces that body, an error when it cannot, nothing changed then |
//! | `PiiReview::with_mail` | `pub fn with_mail(self, mail: Arc<dyn MailBodies>) -> Self` | the review reaches the persona's message bodies: a record found in a message is confirmed, dismissed or taken back as SW5 says, its message rewritten through `mail` |
//! | `ReviewRow::documents` | as it is | also lists each message the record is found in, once, by the record's source id for it (`SourceKind::Message`) |
//! | `ReviewOutcome::rewritten`, `::left` | as they are | also list the messages rewritten, or that could not be rewritten now, by the same id |
//! | `RegexMailIngest` (`MailIngestHook::tokenise`) | as it is | a value it replaces gets a record « unreviewed » (suspected), unless its record already exists, which keeps its state; a value whose record exists dismissed is left as written |
//!
//! **Not here, and why:** when the sweep runs and what it analyses (the engine's,
//! `sovereign-comms`); what the shell draws and when it runs the sweep (`sovereign-shell`,
//! `c_sweep_messages_shell_tests.rs`); the subject and attachments' names (CM19b): the store keeps
//! no form of them that the contract names.
//!
//! Written before the code by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use sovereign_comms::pii_hook::{MailBodies, MailIngestHook};
use sovereign_crypto::account_key::AccountKey;
use sovereign_crypto::vault::EncryptedBlob;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::{PiiKind, PiiRecord, ReviewState, SourceKind};
use sovereign_db::traits::GraphDB;
use sovereign_docs::DocumentService;

use crate::docs_host::testing::{account_key, encrypted_memory_store};
use crate::docs_host::{build_document_service, create, new_web_document};
use crate::pii::mail::RegexMailIngest;
use crate::pii::review::{state_words, PiiReview, ReviewOutcome};

/// A Swiss IBAN the regex stage finds (`pii/regex.rs`, its own test).
const IBAN: &str = "CH93 0076 2011 6238 5295 7";
/// A message's text that holds the IBAN, twice.
const TEXT: &str = "Hello, please pay to CH93 0076 2011 6238 5295 7 by Friday. Again: CH93 0076 2011 6238 5295 7.";
/// A message's identity, as the engine gives it (CM7's keyed hash: 32 bytes).
const IDENTITY: [u8; 32] = [0x3C; 32];

// ------------------------------------------------------------------------------- the fake store

/// The persona's message bodies as the test steers them: it counts each write, and refuses a write
/// for a message while told to.
#[derive(Default)]
struct FakeBodies {
    bodies: Mutex<HashMap<Vec<u8>, String>>,
    writes: Mutex<Vec<Vec<u8>>>,
    refusing: Mutex<HashSet<Vec<u8>>>,
}

impl FakeBodies {
    fn with(identity: &[u8], body: &str) -> Arc<FakeBodies> {
        let f = FakeBodies::default();
        f.bodies.lock().unwrap().insert(identity.to_vec(), body.to_string());
        Arc::new(f)
    }
    fn body(&self, identity: &[u8]) -> String {
        self.bodies.lock().unwrap().get(identity).cloned().expect("the fake holds the message")
    }
    fn writes(&self, identity: &[u8]) -> usize {
        self.writes.lock().unwrap().iter().filter(|w| w.as_slice() == identity).count()
    }
    fn refuse(&self, identity: &[u8], on: bool) {
        let mut r = self.refusing.lock().unwrap();
        if on {
            r.insert(identity.to_vec());
        } else {
            r.remove(identity);
        }
    }
}

impl MailBodies for FakeBodies {
    fn tokenised_body(&self, identity: &[u8]) -> Option<String> {
        self.bodies.lock().unwrap().get(identity).cloned()
    }
    fn rewrite_body(&self, identity: &[u8], body: &str) -> Result<(), String> {
        if self.refusing.lock().unwrap().contains(identity) {
            return Err("the test's store refuses this write, as a store that cannot be written".into());
        }
        let mut bodies = self.bodies.lock().unwrap();
        if !bodies.contains_key(identity) {
            return Err("no such message".into());
        }
        bodies.insert(identity.to_vec(), body.to_string());
        self.writes.lock().unwrap().push(identity.to_vec());
        Ok(())
    }
}

// ------------------------------------------------------------------------------- helpers

struct Device {
    store: Arc<EncryptedGraphDB>,
    docs: Arc<DocumentService>,
    key: Arc<AccountKey>,
}

async fn device(tag: &str) -> Device {
    let key = account_key();
    let store = encrypted_memory_store(tag).await;
    let docs = Arc::new(build_document_service(store.clone(), Some(key.clone()), "a".into()));
    Device { store, docs, key }
}

/// The message's scan, as a fetch or the sweep runs it: its tokenised text.
async fn scan(d: &Device, identity: &[u8], text: &str) -> String {
    RegexMailIngest::new(d.store.clone(), d.key.clone()).tokenise(identity, text).await.expect("the ingest runs")
}

fn value_of(r: &PiiRecord, key: &AccountKey) -> String {
    EncryptedBlob::from_pair(r.value_encrypted.clone(), r.value_nonce.clone())
        .decrypt_to_string(key)
        .expect("a record's value opens under the account key")
}

/// The records found in messages, live.
async fn message_records(store: &EncryptedGraphDB) -> Vec<PiiRecord> {
    store
        .list_pii_records(None, None, Some(false))
        .await
        .unwrap()
        .into_iter()
        .filter(|r| r.deleted_at.is_none() && r.sources.iter().any(|s| s.source_kind == SourceKind::Message))
        .collect()
}

/// The one IBAN record found in the message.
async fn the_iban(store: &EncryptedGraphDB) -> PiiRecord {
    let r: Vec<PiiRecord> = message_records(store).await.into_iter().filter(|r| r.kind == PiiKind::Iban).collect();
    assert_eq!(r.len(), 1, "precondition: one IBAN record for the message, found {}", r.len());
    r.into_iter().next().unwrap()
}

/// The record's source id for the message it is found in (the id the review lists it by).
fn message_source(r: &PiiRecord) -> String {
    let ids: HashSet<&str> =
        r.sources.iter().filter(|s| s.source_kind == SourceKind::Message).map(|s| s.source_id.as_str()).collect();
    assert_eq!(ids.len(), 1, "precondition: the record is found in one message: {:?}", r.sources);
    ids.into_iter().next().unwrap().to_string()
}

async fn state(store: &EncryptedGraphDB, id: &str) -> ReviewState {
    store.get_pii_record(id).await.expect("the record is there").review_state
}

/// A device that scanned the message, with its body in the fake store, and the review over both.
async fn scanned(tag: &str) -> (Device, Arc<FakeBodies>, PiiReview, String, String) {
    let d = device(tag).await;
    let tokenised = scan(&d, &IDENTITY, TEXT).await;
    assert!(!tokenised.contains(IBAN), "precondition: the scan replaced the IBAN: {tokenised}");
    let mail = FakeBodies::with(&IDENTITY, &tokenised);
    let review = PiiReview::new(d.docs.clone(), d.key.clone()).with_mail(mail.clone());
    let rid = the_iban(&d.store).await.id_string().unwrap();
    (d, mail, review, tokenised, rid)
}

fn names(outcome: &ReviewOutcome, id: &str) -> (bool, bool) {
    (outcome.rewritten.iter().any(|x| x == id), outcome.left.iter().any(|x| x == id))
}

// ------------------------------------------------------------------------------- SW1

/// SW1: a message is not written in her editor, so a value its scan replaces is suspected, said
/// « PII suspected - TBC », and waits for her.
#[tokio::test]
async fn sw1_a_value_found_in_a_message_is_suspected() {
    let d = device("lsb-suspected").await;
    let out = scan(&d, &IDENTITY, TEXT).await;
    assert!(!out.contains(IBAN), "precondition: the value is replaced: {out}");
    let records = message_records(&d.store).await;
    assert!(!records.is_empty(), "precondition: the scan wrote records");
    for r in &records {
        assert_eq!(r.review_state, ReviewState::Unreviewed, "a value found in a message is not suspected: {:?}", r.kind);
        assert_eq!(state_words(&r.review_state), "PII suspected - TBC");
    }
    assert!(crate::pii::signal::waiting(d.store.as_ref()).await.unwrap() >= 1, "nothing waits for her review");
}

/// SW1: a record her review set on another device, received before this device scans the message,
/// keeps its state: the scan never lowers it.
#[tokio::test]
async fn sw1_a_scan_never_lowers_the_state_her_review_set() {
    let first = device("lsb-never-lowered-one").await;
    scan(&first, &IDENTITY, TEXT).await;
    let mut r = the_iban(&first.store).await;
    let rid = r.id_string().unwrap();
    r.review_state = ReviewState::Confirmed;
    r.review_stamp = Some(crate::pii::review::review_stamp_now());

    let second = device("lsb-never-lowered-two").await;
    second.store.create_pii_record_with_id(r).await.expect("the record arrives by sync");
    let out = scan(&second, &IDENTITY, TEXT).await;
    assert!(!out.contains(IBAN), "a value she confirmed is not replaced by its token: {out}");
    assert_eq!(state(&second.store, &rid).await, ReviewState::Confirmed, "the scan lowered the state her review set");
}

// ------------------------------------------------------------------------------- SW5, ingest

/// SW5: a value she dismissed on another device, received before this device scans the message,
/// is left as written there, and stays dismissed.
#[tokio::test]
async fn sw5_a_scan_leaves_as_written_a_value_she_dismissed() {
    let first = device("lsb-dismissed-one").await;
    scan(&first, &IDENTITY, TEXT).await;
    let mut r = the_iban(&first.store).await;
    let rid = r.id_string().unwrap();
    r.review_state = ReviewState::Dismissed;
    r.review_stamp = Some(crate::pii::review::review_stamp_now());

    let second = device("lsb-dismissed-two").await;
    second.store.create_pii_record_with_id(r).await.expect("the dismissal arrives by sync");
    let out = scan(&second, &IDENTITY, TEXT).await;
    assert!(out.contains(IBAN), "a value she dismissed was replaced again: {out}");
    assert!(!out.contains(&format!("[pii:{rid}]")), "the dismissed record's token is in the text: {out}");
    assert_eq!(state(&second.store, &rid).await, ReviewState::Dismissed, "the dismissal did not stand");
}

// ------------------------------------------------------------------------------- SW5, the row

/// SW5: a value found in a message is a row of the window, under its type, its state in words, its
/// message listed once among its sources, as a document is (the value stands twice in the message).
#[tokio::test]
async fn sw5_a_value_found_in_a_message_is_a_row_of_the_window() {
    let (d, _mail, review, _tokenised, rid) = scanned("lsb-row").await;
    let r = d.store.get_pii_record(&rid).await.unwrap();
    let source = message_source(&r);
    let groups = review.groups().await.expect("the window is read");
    let group = groups.iter().find(|g| g.kind == PiiKind::Iban).expect("an IBAN group");
    let row = group.rows.iter().find(|row| row.record_id == rid).expect("the message's value is a row of its type");
    assert_eq!(row.state, ReviewState::Unreviewed);
    assert_eq!(row.state_words, "PII suspected - TBC");
    assert_eq!(row.documents, vec![source], "the row's sources do not count the message once, as a document is counted");
}

// ------------------------------------------------------------------------------- SW5, gestures

/// SW5: confirming a suspected value found in a message keeps its token: confirmed, the body not
/// written.
#[tokio::test]
async fn sw5_confirming_keeps_the_token_and_writes_nothing() {
    let (d, mail, review, tokenised, rid) = scanned("lsb-confirm").await;
    let out = review.confirm(&[rid.clone()]).await.expect("she confirms");
    assert_eq!(state(&d.store, &rid).await, ReviewState::Confirmed);
    assert_eq!(mail.body(&IDENTITY), tokenised, "confirming changed the message's body");
    assert_eq!(mail.writes(&IDENTITY), 0, "confirming wrote the message's body");
    assert!(out.rewritten.is_empty() && out.left.is_empty(), "{out:?}");
}

/// SW5: dismissing restores the value as written in the message's body, every place its token
/// stood, written once; the record is dismissed and the message counted as rewritten. Pressed
/// again, nothing is written (SW10).
#[tokio::test]
async fn sw5_dismissing_restores_the_value_as_written_in_the_body_written_once() {
    let (d, mail, review, _tokenised, rid) = scanned("lsb-dismiss").await;
    let source = message_source(&d.store.get_pii_record(&rid).await.unwrap());
    let out = review.dismiss(&[rid.clone()]).await.expect("she dismisses");
    assert_eq!(state(&d.store, &rid).await, ReviewState::Dismissed);
    let body = mail.body(&IDENTITY);
    assert!(!body.contains(&format!("[pii:{rid}]")), "the dismissed record's token is left in the body: {body}");
    assert_eq!(body, TEXT, "the body is not the message's text with the value as written");
    assert_eq!(mail.writes(&IDENTITY), 1, "the body was not written once");
    assert_eq!(names(&out, &source), (true, false), "the message is not counted as rewritten: {out:?}");

    let again = review.dismiss(&[rid.clone()]).await.expect("she presses again");
    assert_eq!(mail.writes(&IDENTITY), 1, "a body already as written was written again");
    assert_eq!(names(&again, &source), (false, false), "a body already as written is counted: {again:?}");
    assert_eq!(mail.body(&IDENTITY), TEXT);
}

/// SW5: taking the dismissal back puts the token back where the value stands, confirmed, the body
/// written once; pressed again, nothing is written. Through « Take back dismissal ».
#[tokio::test]
async fn sw5_taking_the_dismissal_back_puts_the_token_back_confirmed() {
    let (d, mail, review, tokenised, rid) = scanned("lsb-take-back").await;
    let source = message_source(&d.store.get_pii_record(&rid).await.unwrap());
    review.dismiss(&[rid.clone()]).await.expect("she dismisses");
    assert_eq!(mail.body(&IDENTITY), TEXT, "precondition: the value is back as written");

    let out = review.take_back_dismissal(&[rid.clone()]).await.expect("she takes it back");
    assert_eq!(state(&d.store, &rid).await, ReviewState::Confirmed, "a dismissal taken back is not confirmed");
    assert_eq!(mail.body(&IDENTITY), tokenised, "the token is not back where the value stands");
    assert_eq!(mail.writes(&IDENTITY), 2, "taking back did not write the body once");
    assert_eq!(names(&out, &source), (true, false), "{out:?}");

    let again = review.take_back_dismissal(&[rid.clone()]).await.expect("she presses again");
    assert_eq!(mail.writes(&IDENTITY), 2, "a body already tokenised was written again");
    assert_eq!(names(&again, &source), (false, false), "{again:?}");
}

/// SW5: the same through « Keep » on a dismissed row (the shell's button, which confirms).
#[tokio::test]
async fn sw5_keep_on_a_dismissed_value_puts_the_token_back() {
    let (d, mail, review, tokenised, rid) = scanned("lsb-keep").await;
    review.dismiss(&[rid.clone()]).await.expect("she dismisses");
    review.confirm(&[rid.clone()]).await.expect("she keeps it");
    assert_eq!(state(&d.store, &rid).await, ReviewState::Confirmed);
    assert_eq!(mail.body(&IDENTITY), tokenised, "the token is not back where the value stands");
    assert_eq!(mail.writes(&IDENTITY), 2);
}

/// SW5: taking back a confirmation makes the value suspected again; its token stays, the body is
/// not written.
#[tokio::test]
async fn sw5_taking_back_a_confirmation_leaves_the_token() {
    let (d, mail, review, tokenised, rid) = scanned("lsb-unconfirm").await;
    review.confirm(&[rid.clone()]).await.expect("she confirms");
    review.take_back_confirmation(&[rid.clone()]).await.expect("she takes it back");
    assert_eq!(state(&d.store, &rid).await, ReviewState::Unreviewed);
    assert_eq!(mail.body(&IDENTITY), tokenised);
    assert_eq!(mail.writes(&IDENTITY), 0);
}

// ------------------------------------------------------------------------------- SW10

/// A document imported with the IBAN (suspected, tokenised); its record's id.
async fn a_document_with_the_value(d: &Device) -> (String, String) {
    let new = new_web_document("A page", "thread:t", "https://bank.example/page", format!("Pay to {IBAN}."));
    let id = create(&d.docs, new).await.expect("the document is created").id;
    let r = d
        .store
        .list_pii_records(None, None, Some(false))
        .await
        .unwrap()
        .into_iter()
        .find(|r| r.kind == PiiKind::Iban && r.sources.iter().any(|s| s.source_kind == SourceKind::Document && s.source_id == id))
        .expect("precondition: the document's IBAN has its record");
    (id, r.id_string().unwrap())
}

/// SW10: dismissing a document's value and a message's together, the message's body refusing the
/// write now: the document is rewritten all the same, the message is said left; pressed again, the
/// message is rewritten and the document, already as written, is not touched.
#[tokio::test]
async fn sw10_a_message_that_cannot_be_rewritten_is_left_and_done_again() {
    let (d, mail, review, tokenised, rid) = scanned("lsb-sw10-dismiss").await;
    let source = message_source(&d.store.get_pii_record(&rid).await.unwrap());
    let (doc, doc_rid) = a_document_with_the_value(&d).await;
    let both = [doc_rid.clone(), rid.clone()];

    mail.refuse(&IDENTITY, true);
    let first = review.dismiss(&both).await.expect("she dismisses both");
    assert_eq!(names(&first, &doc), (true, false), "the document was not rewritten beside the message: {first:?}");
    assert_eq!(names(&first, &source), (false, true), "the message is not said left: {first:?}");
    assert_eq!(state(&d.store, &rid).await, ReviewState::Dismissed);
    assert_eq!(mail.body(&IDENTITY), tokenised, "a refused write changed the body");

    mail.refuse(&IDENTITY, false);
    let second = review.dismiss(&both).await.expect("she presses again");
    assert_eq!(names(&second, &source), (true, false), "pressed again, the message is not rewritten: {second:?}");
    assert_eq!(names(&second, &doc), (false, false), "a document already as written was touched: {second:?}");
    assert_eq!(mail.body(&IDENTITY), TEXT);
    assert_eq!(mail.writes(&IDENTITY), 1);
}

/// SW10, the same for taking back.
#[tokio::test]
async fn sw10_a_take_back_left_on_a_message_is_done_again() {
    let (d, mail, review, tokenised, rid) = scanned("lsb-sw10-take-back").await;
    let source = message_source(&d.store.get_pii_record(&rid).await.unwrap());
    review.dismiss(&[rid.clone()]).await.expect("she dismisses");

    mail.refuse(&IDENTITY, true);
    let first = review.take_back_dismissal(&[rid.clone()]).await.expect("she takes it back");
    assert_eq!(names(&first, &source), (false, true), "the message is not said left: {first:?}");
    assert_eq!(state(&d.store, &rid).await, ReviewState::Confirmed);
    assert_eq!(mail.body(&IDENTITY), TEXT, "a refused write changed the body");

    mail.refuse(&IDENTITY, false);
    let second = review.take_back_dismissal(&[rid.clone()]).await.expect("she presses again");
    assert_eq!(names(&second, &source), (true, false), "pressed again, the message is not rewritten: {second:?}");
    assert_eq!(mail.body(&IDENTITY), tokenised);
}

/// The record's value is what the message held: a check of the fixture the tests stand on.
#[tokio::test]
async fn the_fixture_the_records_value_is_in_the_message() {
    let (d, _mail, _review, _tokenised, rid) = scanned("lsb-fixture").await;
    let r = d.store.get_pii_record(&rid).await.unwrap();
    let v = value_of(&r, &d.key);
    assert!(TEXT.contains(&v), "the record's value is not in the message: {v:?}");
}
