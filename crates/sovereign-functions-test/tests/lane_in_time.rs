//! A lane in time order (spec ch. 03, C-DOC, G32; v0.0.14): the document service gives a thread's live documents in
//! one total order, their last edit at full precision, then their creation, then their id, each with its shown time,
//! the last edit held to the thread's end date. Decided by the project owner (2026-11-25), as part of the first
//! journey. Written before the code, by another author than the contract's and the code's: whoever implements it
//! makes these pass **without editing this file**; a test that looks wrong is reported on the channel.
//!
//! **What it calls:** the document service over a profile set up and logged into from a password, as
//! `first_journey` does. The hosts' halves of G32 (the desktop's front card, the phone's order and place, and the
//! narrow scan of their canvases) are held in the shell's tests and the phone's, which can reach the hosts.
//!
//! **Seams, signatures by the test author; the bodies are the implementer's:**
//! - `sovereign_docs::InTime { summary: DocumentSummary, shown_at: DateTime<Utc> }`: a document of a lane, with
//!   its shown time.
//! - `DocumentService::in_time(&self, thread_id: &str) -> Result<Vec<InTime>, DocError>`: a thread's live documents
//!   in time order, earliest first.
//! - `DocumentService::in_unfiled(&self) -> Result<Vec<InTime>, DocError>`: the Unfiled lane, in the same order.
//! - `DocumentService::earlier(&self, id: &str) -> Result<Option<DocId>, DocError>` and `later(..)`: the neighbour in
//!   the order of the lane the document is drawn in; `None` at either end.
//! - `sovereign_docs::time_key(&DocumentSummary) -> sovereign_docs::TimeKey`, with `TimeKey: Ord + Debug`: the key
//!   the order sorts by.
//!
//! **Readings chosen** (reported with the tests): « within the same second » is made by creating the documents a few
//! milliseconds apart and trying again, in a fresh thread, until two of them share their second; « a missing thread »
//! is a thread deleted (soft) while its documents stay; the shown time of a document of a live thread is its last
//! edit, unchanged.

use std::path::Path;
use std::time::Duration;

use chrono::{DateTime, Duration as Span, Utc};
use sovereign_db::traits::GraphDB;
use sovereign_docs::{time_key, DocumentService, DocumentSummary, Edit, EditContent, InTime, Origin, Trust};
use sovereign_functions_test::Profile;

const PRIMARY: &[u8] = b"a primary passphrase for the lanes";
const DURESS: &[u8] = b"another passphrase, the duress one";

async fn service(dir: &Path) -> std::sync::Arc<DocumentService> {
    let profile = Profile::set_up(dir, PRIMARY, DURESS).expect("an account is set up");
    profile.log_in(PRIMARY).await.expect("the primary password opens it").docs
}

async fn create(docs: &DocumentService, title: &str, thread: &str) -> String {
    docs.create(sovereign_ai::docs_host::new_user_document(title, thread, "Text."))
        .await
        .expect("a document is created")
        .id
}

/// A save of new text, from the editor, on the document's current revision.
async fn edit(docs: &DocumentService, id: &str, text: &str) {
    let view = docs.read(id).await.expect("the document opens");
    let session = sovereign_ai::docs_host::new_edit_session();
    docs.save(
        id,
        Edit {
            base: view.revision.clone(),
            title: None,
            content: Some(EditContent::PlainText(text.to_string())),
            origin: Origin::Editor { session },
            explicit: false,
            pasted_tokens: Vec::new(),
        },
    )
    .await
    .expect("the edit is saved");
}

fn ids(lane: &[InTime]) -> Vec<String> {
    lane.iter().map(|d| d.summary.id.clone()).collect()
}

fn titles(docs: &[InTime]) -> Vec<String> {
    docs.iter().map(|d| d.summary.title.clone()).collect()
}

/// Two documents created in `thread` a few milliseconds apart and in the same second: (first, second).
async fn two_in_one_second(docs: &DocumentService, thread: &str) -> (String, String) {
    for attempt in 0..20 {
        let a = create(docs, &format!("A{attempt}"), thread).await;
        tokio::time::sleep(Duration::from_millis(3)).await;
        let b = create(docs, &format!("B{attempt}"), thread).await;
        let (ra, rb) = (docs.read(&a).await.unwrap(), docs.read(&b).await.unwrap());
        if ra.modified_at.timestamp() == rb.modified_at.timestamp() && ra.modified_at < rb.modified_at {
            return (a, b);
        }
        docs.trash(&a).await.unwrap();
        docs.trash(&b).await.unwrap();
    }
    panic!("no two documents were created within one second in twenty tries");
}

/// G32: three documents in one thread, two of them saved within the same second, come back in the order of their
/// last edit at full precision; `earlier` and `later` walk them, with nothing at either end.
#[tokio::test(flavor = "multi_thread")]
async fn g32_a_lane_is_in_time_order_and_walked_with_nothing_at_either_end() {
    let tmp = tempfile::tempdir().unwrap();
    let docs = service(tmp.path()).await;
    let lane = docs.thread_create("Work", "").await.unwrap();

    let oldest = create(&docs, "Oldest", &lane).await;
    tokio::time::sleep(Duration::from_millis(1100)).await;
    let (first, second) = two_in_one_second(&docs, &lane).await;

    let order = docs.in_time(&lane).await.expect("a lane in time order");
    assert_eq!(ids(&order), vec![oldest.clone(), first.clone(), second.clone()], "G32: last edit, at full precision");

    assert_eq!(docs.earlier(&oldest).await.unwrap(), None, "G32: nothing before the first; no wrap");
    assert_eq!(docs.later(&oldest).await.unwrap(), Some(first.clone()));
    assert_eq!(docs.later(&first).await.unwrap(), Some(second.clone()), "G32: the same second, apart by milliseconds");
    assert_eq!(docs.earlier(&second).await.unwrap(), Some(first.clone()));
    assert_eq!(docs.later(&second).await.unwrap(), None, "G32: nothing after the last; no wrap");

    // An edit moves a document to the end; the order follows the last edit.
    edit(&docs, &oldest, "Edited last.").await;
    let order = docs.in_time(&lane).await.unwrap();
    assert_eq!(ids(&order), vec![first.clone(), second.clone(), oldest.clone()], "G32: an edit moves it to the end");
    // A live thread: each shown time is the last edit.
    for d in &order {
        assert_eq!(d.shown_at, d.summary.modified_at, "G32: in a live thread the shown time is the last edit");
    }

    // A document in the trash is not in the lane.
    docs.trash(&first).await.unwrap();
    assert_eq!(ids(&docs.in_time(&lane).await.unwrap()), vec![second.clone(), oldest.clone()], "G32: live documents only");
}

/// G32 (MG2): in an ended thread, a document edited after the merge is shown at the end date, and its place in the
/// order is that of its edit.
#[tokio::test(flavor = "multi_thread")]
async fn g32_in_an_ended_lane_an_edit_after_the_merge_is_shown_at_the_end_and_ordered_by_its_edit() {
    let tmp = tempfile::tempdir().unwrap();
    let docs = service(tmp.path()).await;
    let target = docs.thread_create("Target", "").await.unwrap();
    let source = docs.thread_create("Source", "").await.unwrap();

    let early = create(&docs, "Early", &source).await;
    tokio::time::sleep(Duration::from_millis(20)).await;
    let late = create(&docs, "Late", &source).await;
    tokio::time::sleep(Duration::from_millis(20)).await;
    docs.thread_merge(&target, &source).await.expect("the source is merged into the target");
    let end: DateTime<Utc> = docs
        .store()
        .list_threads()
        .await
        .unwrap()
        .into_iter()
        .find(|t| t.id_string().as_deref() == Some(source.as_str()))
        .and_then(|t| t.ended_at)
        .expect("the source has its end date");

    tokio::time::sleep(Duration::from_millis(1100)).await;
    edit(&docs, &early, "Edited after the merge.").await;

    let order = docs.in_time(&source).await.expect("an ended lane in time order");
    assert_eq!(ids(&order), vec![late.clone(), early.clone()], "G32: the order is the edits', the shown time apart");
    let shown = |id: &str| order.iter().find(|d| d.summary.id == id).unwrap().shown_at;
    assert!(order.iter().find(|d| d.summary.id == early).unwrap().summary.modified_at > end, "the edit is after the end");
    assert_eq!(shown(&early), end, "G32 (MG2): edited after the merge, it is shown at the end date");
    assert_eq!(shown(&late), docs.read(&late).await.unwrap().modified_at, "G32: before the end, shown at its edit");
    assert_eq!(docs.later(&late).await.unwrap(), Some(early.clone()));
}

/// G32: two documents of two missing threads are neighbours in the Unfiled lane, which `earlier` and `later` walk.
#[tokio::test(flavor = "multi_thread")]
async fn g32_two_missing_threads_documents_are_neighbours_in_the_unfiled_lane() {
    let tmp = tempfile::tempdir().unwrap();
    let docs = service(tmp.path()).await;
    let kept = docs.thread_create("Kept", "").await.unwrap();
    let gone_a = docs.thread_create("Gone A", "").await.unwrap();
    let gone_b = docs.thread_create("Gone B", "").await.unwrap();

    let a = create(&docs, "Of A", &gone_a).await;
    tokio::time::sleep(Duration::from_millis(20)).await;
    let live = create(&docs, "Of the kept lane", &kept).await;
    tokio::time::sleep(Duration::from_millis(20)).await;
    let b = create(&docs, "Of B", &gone_b).await;

    docs.store().soft_delete_thread(&gone_a).await.expect("thread A is deleted, its documents stay");
    docs.store().soft_delete_thread(&gone_b).await.expect("thread B is deleted, its documents stay");

    let unfiled = docs.in_unfiled().await.expect("the Unfiled lane");
    assert_eq!(ids(&unfiled), vec![a.clone(), b.clone()], "G32: one Unfiled lane, in the same order: {:?}", titles(&unfiled));
    assert_eq!(docs.later(&a).await.unwrap(), Some(b.clone()), "G32: « next » in Unfiled does not skip the other thread");
    assert_eq!(docs.earlier(&b).await.unwrap(), Some(a.clone()));
    assert_eq!(docs.earlier(&a).await.unwrap(), None);
    assert_eq!(docs.later(&b).await.unwrap(), None);
    assert_eq!(ids(&docs.in_time(&kept).await.unwrap()), vec![live], "the kept lane keeps its own");
}

fn summary(id: &str, created: DateTime<Utc>, modified: DateTime<Utc>) -> DocumentSummary {
    DocumentSummary {
        id: id.into(),
        title: id.into(),
        thread_id: "thread:t".into(),
        trust: Trust::Owned,
        created_at: created,
        modified_at: modified,
    }
}

/// G32: the comparison is one key, `time_key`: the last edit at full precision, then the creation, then the id.
#[test]
fn g32_time_key_orders_by_edit_then_creation_then_id() {
    let t0: DateTime<Utc> = "2026-11-26T10:00:00.000Z".parse().unwrap();
    let ms = |n: i64| t0 + Span::milliseconds(n);

    // The last edit, at full precision: a millisecond within one second decides.
    assert!(time_key(&summary("z", t0, ms(2))) < time_key(&summary("a", t0, ms(3))), "the edit, by the millisecond");
    // Equal edits: the creation decides, the earlier created first.
    assert!(time_key(&summary("z", ms(-5), ms(3))) < time_key(&summary("a", ms(-1), ms(3))), "then the creation");
    // Equal edits and creations: the id decides, and only equal ids tie.
    assert!(time_key(&summary("a", t0, ms(3))) < time_key(&summary("b", t0, ms(3))), "then the id");
    assert_eq!(time_key(&summary("a", t0, ms(3))), time_key(&summary("a", t0, ms(3))));
    // Below the millisecond too: the key keeps the stored precision.
    let us = |n: i64| t0 + Span::microseconds(n);
    assert!(time_key(&summary("z", t0, us(1500))) < time_key(&summary("a", t0, us(1501))), "full precision, not ms");
}
