//! **SW10** (spec ch. 09, *A review that stops half-way can be done again*,
//! v2.0.161): the guarantee held in the shared crate, over the real document
//! service, the regex hook and an encrypted in-memory store.
//!
//! - A document that cannot be rewritten does not stop the others.
//! - The outcome says what was left (`ReviewOutcome::left`).
//! - Done again, the gesture completes what was left; a document already in
//!   the target form gets no new version.
//!
//! Two documents hold the same value: a document and its copy, which keep the
//! same record. The source changes between the review's read and its save,
//! through the test seam `PiiReview::with_between_read_and_save`, as another
//! window or device would change it. That change is written without the
//! account key, so the change itself never runs ingest and never puts the
//! document in the target form by its own means.
//!
//! What the hosts say of the outcome is held in the hosts' tests.
//!
//! Written before the code by the test author of lot F; whoever implements does
//! not edit this file. A test that looks wrong is reported.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use sovereign_crypto::account_key::AccountKey;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::{PiiKind, PiiRecord, ReviewState, SourceKind};
use sovereign_db::traits::GraphDB;
use sovereign_docformat::{BlockId, DocumentV2};
use sovereign_docs::{DocumentService, Edit, EditContent, NewContent, Origin, TokenStatus};

use crate::docs_host::testing::{account_key, encrypted_memory_store};
use crate::docs_host::{build_document_service, create, new_edit_session, new_user_document};
use crate::pii::review::{left_words, BetweenReadAndSave, PiiReview};

/// A Swiss IBAN the regex stage finds (`pii/regex.rs`, its own test).
const IBAN: &str = "CH93 0076 2011 6238 5295 7";

struct Device {
    store: Arc<EncryptedGraphDB>,
    docs: Arc<DocumentService>,
    /// The same store without the account key: what it writes runs no ingest.
    unkeyed: Arc<DocumentService>,
    key: Arc<AccountKey>,
}

async fn her_device(tag: &str) -> Device {
    let key = account_key();
    let store = encrypted_memory_store(tag).await;
    let docs = Arc::new(build_document_service(store.clone(), Some(key.clone()), "a".into()));
    let unkeyed = Arc::new(build_document_service(store.clone(), None, "a".into()));
    Device { store, docs, unkeyed, key }
}

/// The one IBAN record found in `doc`.
async fn the_iban(store: &EncryptedGraphDB, doc: &str) -> PiiRecord {
    let r: Vec<PiiRecord> = store
        .list_pii_records(None, None, Some(false))
        .await
        .unwrap()
        .into_iter()
        .filter(|r| r.deleted_at.is_none() && r.kind == PiiKind::Iban)
        .filter(|r| r.sources.iter().any(|s| s.source_kind == SourceKind::Document && s.source_id == doc))
        .collect();
    assert_eq!(r.len(), 1, "one IBAN record for the document, found {}", r.len());
    r.into_iter().next().unwrap()
}

async fn versions(d: &Device, id: &str) -> usize {
    d.docs.versions(id).await.unwrap().len()
}

/// The value stands as written in `id`, and no token of the record is left.
async fn as_written(d: &Device, id: &str, rid: &str) {
    let v = d.docs.read(id).await.unwrap();
    assert!(v.plain_text().contains(IBAN), "the value as written in {id}");
    assert!(
        !v.tokens.iter().any(|t| t.record_id == rid && matches!(t.status, TokenStatus::Token { .. })),
        "no token of the record left in {id}: {:?}",
        v.tokens
    );
}

/// The record's token stands in `id`, and the value is not written there.
async fn tokenised(d: &Device, id: &str, rid: &str) {
    let v = d.docs.read(id).await.unwrap();
    assert!(!v.plain_text().contains(IBAN), "the value replaced by its token in {id}");
    assert!(
        v.tokens.iter().any(|t| t.record_id == rid && matches!(t.status, TokenStatus::Token { .. })),
        "the record's token in {id}: {:?}",
        v.tokens
    );
}

/// A source with the value in its first paragraph and a note in its second,
/// saved through the editor (confirmed, tokenised), and its copy, which keeps
/// the same record. Returns (source, copy, record id, the note's block).
async fn source_and_copy(d: &Device) -> (String, String, String, BlockId) {
    let mut doc = DocumentV2::from_text(&format!("pay to {IBAN}"), "sw10-two");
    let note = BlockId::derived("sw10-two-second", 1);
    doc.insert_text_block(1, note, "a note").unwrap();
    let mut new = new_user_document("Bank", "thread:t", "");
    new.content = NewContent::V2(doc.to_json_string());
    let src = create(&d.docs, new).await.unwrap().id;
    let editor = Origin::Editor { session: new_edit_session() };
    let copy = crate::docs_host::duplicate(&d.docs, &src, "Copy".into(), "thread:t".into(), editor).await.unwrap().id;
    let rid = the_iban(&d.store, &src).await.id_string().unwrap();
    assert_eq!(the_iban(&d.store, &copy).await.id_string().unwrap(), rid, "test setup: the copy keeps the record");
    (src, copy, rid, note)
}

/// The seam: the first time the review is about to save `target`, the note of
/// `target` is changed and saved without the account key, once.
fn change_once_before_save(d: &Device, target: &str, note: BlockId) -> BetweenReadAndSave {
    let unkeyed = d.unkeyed.clone();
    let target = target.to_string();
    let done = Arc::new(AtomicBool::new(false));
    Arc::new(move |id: String| {
        let unkeyed = unkeyed.clone();
        let target = target.clone();
        let done = done.clone();
        Box::pin(async move {
            if id != target || done.swap(true, Ordering::SeqCst) {
                return;
            }
            let base = unkeyed.read(&id).await.unwrap().revision;
            let edit = Edit {
                base,
                title: None,
                content: Some(EditContent::TextBlocks(vec![(note, "a note changed elsewhere".into())])),
                origin: Origin::Editor { session: new_edit_session() },
                explicit: false,
                pasted_tokens: vec![],
            };
            unkeyed.save(&id, edit).await.unwrap();
        })
    })
}

/// SW10, dismissing: the source changes between the review's read and its
/// save. The copy is rewritten all the same and the outcome says one was left;
/// dismissing again rewrites the source; the value is back as written in both,
/// each with one new version for each rewrite.
#[tokio::test]
async fn sw10_a_dismissal_stopped_half_way_is_completed_by_doing_it_again() {
    let d = her_device("sw10-dismiss").await;
    let (src, copy, rid, note) = source_and_copy(&d).await;
    let (vs, vc) = (versions(&d, &src).await, versions(&d, &copy).await);

    let review = PiiReview::new(d.docs.clone(), d.key.clone())
        .with_between_read_and_save(change_once_before_save(&d, &src, note));
    let out = review.dismiss(&[rid.clone()]).await.expect("a document left does not fail the gesture");
    assert_eq!(out.rewritten, vec![copy.clone()], "the other document is rewritten all the same");
    assert_eq!(out.left, vec![src.clone()], "the outcome says which was left");
    as_written(&d, &copy, &rid).await;
    assert_eq!(versions(&d, &copy).await, vc + 1, "one version for the copy's rewrite");
    // The change made elsewhere is a small editor save: by the commit policy it becomes a version
    // only at the next save of another origin, so the source has no new version yet, and the
    // review wrote none.
    assert_eq!(versions(&d, &src).await, vs, "the review wrote no version on the source it left");
    assert!(
        d.docs.read(&src).await.unwrap().plain_text().contains("a note changed elsewhere"),
        "test setup: the change made elsewhere stands"
    );
    assert_eq!(the_iban(&d.store, &src).await.review_state, ReviewState::Dismissed, "the state is set first");

    let again = PiiReview::new(d.docs.clone(), d.key.clone()).dismiss(&[rid.clone()]).await.unwrap();
    assert_eq!(again.rewritten, vec![src.clone()], "doing it again completes what was left");
    assert!(again.left.is_empty(), "nothing left: {:?}", again.left);
    as_written(&d, &src, &rid).await;
    as_written(&d, &copy, &rid).await;
    assert!(d.docs.read(&src).await.unwrap().plain_text().contains("a note changed elsewhere"));
    assert_eq!(versions(&d, &src).await, vs + 2, "the change made elsewhere, then the source's rewrite");
    assert_eq!(versions(&d, &copy).await, vc + 1, "the copy, already as written, gets no new version");
}

/// SW10, taking back a dismissal: the same shape in the other direction. The
/// copy gets the token back, the source is left, and taking back again
/// tokenises the source.
#[tokio::test]
async fn sw10_a_take_back_stopped_half_way_is_completed_by_doing_it_again() {
    let d = her_device("sw10-take-back").await;
    let (src, copy, rid, note) = source_and_copy(&d).await;
    let first = PiiReview::new(d.docs.clone(), d.key.clone()).dismiss(&[rid.clone()]).await.unwrap();
    let mut both = first.rewritten.clone();
    both.sort();
    let mut want = vec![src.clone(), copy.clone()];
    want.sort();
    assert_eq!(both, want, "test setup: dismissed in both");
    let (vs, vc) = (versions(&d, &src).await, versions(&d, &copy).await);

    let review = PiiReview::new(d.docs.clone(), d.key.clone())
        .with_between_read_and_save(change_once_before_save(&d, &src, note));
    let out = review.take_back_dismissal(&[rid.clone()]).await.expect("a document left does not fail the gesture");
    assert_eq!(out.rewritten, vec![copy.clone()], "the other document is rewritten all the same");
    assert_eq!(out.left, vec![src.clone()], "the outcome says which was left");
    tokenised(&d, &copy, &rid).await;
    assert_eq!(versions(&d, &copy).await, vc + 1);
    // The change made elsewhere is a small editor save: by the commit policy it becomes a version
    // only at the next save of another origin, so the source has no new version yet, and the
    // review wrote none.
    assert_eq!(versions(&d, &src).await, vs, "the review wrote no version on the source it left");
    assert_eq!(the_iban(&d.store, &src).await.review_state, ReviewState::Confirmed, "the state is set first");

    let again = PiiReview::new(d.docs.clone(), d.key.clone()).take_back_dismissal(&[rid.clone()]).await.unwrap();
    assert_eq!(again.rewritten, vec![src.clone()], "doing it again completes what was left");
    assert!(again.left.is_empty(), "nothing left: {:?}", again.left);
    tokenised(&d, &src, &rid).await;
    tokenised(&d, &copy, &rid).await;
    assert_eq!(versions(&d, &src).await, vs + 2);
    assert_eq!(versions(&d, &copy).await, vc + 1, "the copy, already tokenised, gets no new version");
}

/// SW10: a gesture over records whose documents are all already in the target
/// form changes nothing and writes no version, for each gesture.
#[tokio::test]
async fn sw10_a_gesture_with_nothing_left_writes_nothing() {
    let d = her_device("sw10-nothing-left").await;
    let (src, copy, rid, _) = source_and_copy(&d).await;
    let review = PiiReview::new(d.docs.clone(), d.key.clone());

    review.dismiss(&[rid.clone()]).await.unwrap();
    let (vs, vc) = (versions(&d, &src).await, versions(&d, &copy).await);
    let out = review.dismiss(&[rid.clone()]).await.unwrap();
    assert!(out.rewritten.is_empty() && out.left.is_empty(), "dismissed again: {out:?}");
    assert_eq!((versions(&d, &src).await, versions(&d, &copy).await), (vs, vc), "no version");

    review.take_back_dismissal(&[rid.clone()]).await.unwrap();
    let (vs, vc) = (versions(&d, &src).await, versions(&d, &copy).await);
    let out = review.take_back_dismissal(&[rid.clone()]).await.unwrap();
    assert!(out.rewritten.is_empty() && out.left.is_empty(), "taken back again: {out:?}");
    assert_eq!((versions(&d, &src).await, versions(&d, &copy).await), (vs, vc), "no version");
}

/// SW10, the sentence a host says: none when nothing was left; the singular
/// for one; the count otherwise; the button pressed, by its word on that host.
/// No title, no value.
#[test]
fn sw10_the_words_for_what_was_left_name_the_button() {
    assert_eq!(left_words(0, "Dismiss"), None, "nothing to say when nothing was left");
    assert_eq!(
        left_words(1, "Dismiss").as_deref(),
        Some("1 document could not be changed. Press \u{ab} Dismiss \u{bb} again to try it again.")
    );
    assert_eq!(
        left_words(3, "Take back dismissal").as_deref(),
        Some("3 documents could not be changed. Press \u{ab} Take back dismissal \u{bb} again to try them again.")
    );
}
