//! The first journey, through the functions under every interface (v0.0.14's cut, decided by the
//! project owner on 2026-11-25): move between lanes, move in a lane's time, create a document, open
//! it, edit it, save it; then the store is closed and opened again, and all of it is found.
//!
//! **What it asserts:** only what the specification guarantees, each assertion naming its guarantee
//! in words. Where a step has no guarantee of its own, it says so and asserts nothing about it.
//!
//! **What it calls:** the libraries the two hosts call, over a profile set up and logged into from a
//! password (`sovereign_functions_test::Profile`), with a real encrypted store on disk. No window.
//!
//! **The close and the reopen:** each half runs in its own child process of this test binary, one
//! after the other, the profile folder passed by an environment variable, as a person quits and
//! comes back. The desktop's engine keeps its lock until its process ends, even after the store is
//! dropped, so the first half cannot run in the process that waits for the second. The second half
//! logs in again with the password.
//!
//! **Not reached, and named:** the lanes' order a person sets (not specified: the lanes keep their
//! creation order, the project owner's decision of 2026-11-25); what the hosts do between the
//! functions (their own login steps, their sort of a lane's documents by time, the canvas). Moving
//! between lanes and in time are, under the interfaces, reading the lanes and a lane's documents:
//! nothing more is a function today.

use std::path::Path;
use std::time::Duration;

use serde_json::{json, Value};
use sovereign_crypto::auth::PersonaKind;
use sovereign_db::traits::GraphDB;
use sovereign_docs::{
    DocumentService, Edit, EditContent, MacState, Origin, Provenance, Revision, Trust, Writable,
};
use sovereign_functions_test::{Profile, Session};

const PRIMARY: &[u8] = b"a primary passphrase for the journey";
const DURESS: &[u8] = b"another passphrase, the duress one";
const HALF: &str = "SOVEREIGN_FUNCTIONS_TEST_HALF";
const PROFILE: &str = "SOVEREIGN_FUNCTIONS_TEST_PROFILE";
const THIS_TEST: &str = "the_first_journey_is_found_again_after_the_store_is_closed_and_opened";

const LANES: [&str; 3] = ["Work", "Home", "Reading"];

#[tokio::test(flavor = "multi_thread")]
async fn the_first_journey_is_found_again_after_the_store_is_closed_and_opened() {
    if let (Ok(half), Ok(dir)) = (std::env::var(HALF), std::env::var(PROFILE)) {
        let dir = Path::new(&dir);
        match half.as_str() {
            "first" => {
                let record = first_half(dir).await;
                std::fs::write(dir.join("first-half.json"), serde_json::to_vec_pretty(&record).unwrap()).unwrap();
            }
            "second" => second_half(dir).await,
            other => panic!("no half named {other}"),
        }
        return;
    }

    let tmp = tempfile::tempdir().unwrap();
    run_half("first", tmp.path(), "the journey, before the close");
    run_half("second", tmp.path(), "the journey, after the reopen");
}

/// Runs one half in a child process of this binary, with the profile as its data folder, and
/// fails with the child's output unless its one test passed.
fn run_half(half: &str, dir: &Path, what: &str) {
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", THIS_TEST, "--nocapture", "--test-threads=1"])
        .env(HALF, half)
        .env(PROFILE, dir)
        // A host reads its data folder from here; nothing this test calls should, but no call may
        // reach a real profile either way.
        .env("SOVEREIGN_DATA_DIR", dir)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success() && stdout.contains("1 passed"),
        "{what} failed:\n{stdout}\n{stderr}"
    );
}

/// Everything before the close. Returns what the second half must find.
async fn first_half(dir: &Path) -> Value {
    let profile = Profile::set_up(dir, PRIMARY, DURESS).expect("an account is set up with two passwords");
    let session = profile.log_in(PRIMARY).await.expect("the primary password opens the account");
    assert_eq!(session.persona, PersonaKind::Primary, "the primary password opens the primary persona");
    let docs = &session.docs;

    // --- Move between lanes: one lane per live thread, in creation order (ch. 12, « Y — thread
    // lanes »). Created a few milliseconds apart, as a person does.
    let mut lane_ids = Vec::new();
    for name in LANES {
        lane_ids.push(docs.thread_create(name, "").await.expect("a thread is created"));
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(lane_names(docs).await, LANES, "the lanes are the live threads, in creation order");
    let work = lane_ids[0].clone();

    // --- Create a document (C-DOC).
    let notes = docs
        .create(sovereign_ai::docs_host::new_user_document("Notes", &work, "First line."))
        .await
        .expect("a document is created");
    tokio::time::sleep(Duration::from_millis(5)).await;
    let plan = docs
        .create(sovereign_ai::docs_host::new_user_document("Plan", &work, "Steps."))
        .await
        .expect("a second document is created");
    let home_doc = docs
        .create(sovereign_ai::docs_host::new_user_document("Groceries", &lane_ids[1], "Bread."))
        .await
        .expect("a document is created in another lane");

    let versions = docs.versions(&notes.id).await.unwrap();
    assert_eq!(versions.len(), 1, "create makes exactly one version (C-DOC 5)");
    assert_eq!(versions[0].commit_id, notes.version, "that version is the one create reported (C-DOC 5)");
    assert_every_version_verifies(docs, &notes.id).await;

    // --- Move in a lane's time: the lane's documents, each with the time that places it
    // (ch. 12, « Canvas axes »: a card's time position comes from `modified_at`).
    let in_work = docs.list(Some(&work)).await.unwrap();
    let mut ids: Vec<&str> = in_work.iter().map(|d| d.id.as_str()).collect();
    ids.sort();
    let mut expected = vec![notes.id.as_str(), plan.id.as_str()];
    expected.sort();
    assert_eq!(ids, expected, "a lane lists its own documents and no other lane's");
    assert!(
        !docs.list(Some(&lane_ids[1])).await.unwrap().iter().any(|d| d.id == notes.id),
        "a document is listed in its own lane only"
    );
    assert!(docs.list(Some(&lane_ids[1])).await.unwrap().iter().any(|d| d.id == home_doc.id));

    // --- Open it (C-DOC 17: readers get a typed view).
    let opened = docs.read(&notes.id).await.expect("the document opens");
    assert_eq!(opened.plain_text(), "First line.", "the opened document has the text it was created with");
    assert_eq!(opened.title, "Notes");
    assert_eq!(opened.thread_id, work);
    assert_eq!(opened.writable, Writable::Yes);
    assert_eq!(opened.trust, Trust::Owned, "a document written here is owned from its creation (C-DOC 12)");
    assert_eq!(opened.provenance, Provenance::Written, "its provenance is « written here » (C-DOC 12)");
    let listed = in_work.iter().find(|d| d.id == notes.id).unwrap();
    assert_eq!(listed.modified_at, opened.modified_at, "the lane and the open document place it at the same time");

    // --- Edit and save, from one editing session (the editor's saves, C-DOC 4, 6 and 11).
    let session_id = sovereign_ai::docs_host::new_edit_session();
    let edited = "First line.\n\nA second line, typed in the editor.";
    let first = sovereign_ai::docs_host::editor_save(
        docs,
        &notes.id,
        session_id,
        None,
        editor_edit(&opened.revision, None, edited, session_id, false),
    )
    .await
    .expect("the editor's save is stored");
    assert!(first.changed, "a save that changes the text is stored");
    assert_eq!(docs.read(&notes.id).await.unwrap().plain_text(), edited);

    // A save from the revision it was opened at, which is no longer current, writes nothing (C-DOC 11).
    let stale = docs
        .save(&notes.id, editor_edit(&opened.revision, None, "An older screen's text.", session_id, false))
        .await;
    assert!(stale.is_err(), "a save based on a revision that is no longer current is refused (C-DOC 11)");
    assert_eq!(docs.read(&notes.id).await.unwrap().plain_text(), edited, "and it writes nothing (C-DOC 11)");

    // The same text saved again writes nothing, makes no version and changes no time (C-DOC 11).
    let before = docs.read(&notes.id).await.unwrap();
    let versions_before = docs.versions(&notes.id).await.unwrap().len();
    let same = sovereign_ai::docs_host::editor_save(
        docs,
        &notes.id,
        session_id,
        Some(&first.revision),
        editor_edit(&first.revision, None, edited, session_id, false),
    )
    .await
    .unwrap();
    assert!(!same.changed, "a save identical to the stored state writes nothing (C-DOC 11)");
    assert!(same.version.is_none(), "and makes no version (C-DOC 11)");
    assert_eq!(docs.versions(&notes.id).await.unwrap().len(), versions_before);
    assert_eq!(docs.read(&notes.id).await.unwrap().modified_at, before.modified_at, "and changes no time (C-DOC 11)");

    // An explicit save (the person asks for a version) makes one (C-DOC 6).
    let final_text = "First line.\n\nA second line, typed in the editor.\n\nSaved on purpose.";
    let explicit = sovereign_ai::docs_host::editor_save(
        docs,
        &notes.id,
        session_id,
        Some(&same.revision),
        editor_edit(&same.revision, Some("Notes for the week"), final_text, session_id, true),
    )
    .await
    .unwrap();
    assert!(explicit.changed);
    let version = explicit.version.clone().expect("a save the person asked to keep becomes a version (C-DOC 6)");
    let versions = docs.versions(&notes.id).await.unwrap();
    assert!(versions.iter().any(|v| v.commit_id == version), "that version is in the document's history (C-DOC 6)");
    assert_every_version_verifies(docs, &notes.id).await;

    let saved = docs.read(&notes.id).await.unwrap();
    assert_eq!(saved.title, "Notes for the week", "a save carries its title with its text (C-DOC 4)");
    assert_eq!(saved.plain_text(), final_text);

    let lanes_documents: Vec<Value> = docs
        .list(None)
        .await
        .unwrap()
        .iter()
        .map(|d| json!({ "id": d.id, "thread": d.thread_id, "modified_at": d.modified_at.to_rfc3339() }))
        .collect();
    json!({
        "lanes": LANES,
        "work": work,
        "notes": notes.id,
        "title": saved.title,
        "text": final_text,
        "revision": saved.revision.0,
        "versions": versions.iter().map(|v| v.commit_id.clone()).collect::<Vec<_>>(),
        "documents": lanes_documents,
    })
    // The session, its service and its store are dropped here: the close.
}

/// Everything after the reopen, in a new process.
async fn second_half(dir: &Path) {
    let record: Value = serde_json::from_slice(&std::fs::read(dir.join("first-half.json")).unwrap()).unwrap();
    let Session { persona, docs } =
        Profile::at(dir).log_in(PRIMARY).await.expect("the same password opens the account again");
    assert_eq!(persona, PersonaKind::Primary);
    let docs = &docs;

    // The lanes, in the same order (ch. 12, « Y — thread lanes »: creation order).
    assert_eq!(lane_names(docs).await, LANES, "after the reopen, the lanes are the same, in creation order");

    // Every document in its lane, at the same time.
    let mut found: Vec<Value> = docs
        .list(None)
        .await
        .unwrap()
        .iter()
        .map(|d| json!({ "id": d.id, "thread": d.thread_id, "modified_at": d.modified_at.to_rfc3339() }))
        .collect();
    let mut expected = record["documents"].as_array().unwrap().clone();
    let key = |v: &Value| v["id"].as_str().unwrap().to_string();
    found.sort_by_key(key);
    expected.sort_by_key(key);
    assert_eq!(found, expected, "after the reopen, every document is in its lane, at its time");

    // The saved document, as it was saved.
    let notes = record["notes"].as_str().unwrap();
    let view = docs.read(notes).await.expect("the saved document opens after the reopen");
    assert_eq!(view.title, record["title"].as_str().unwrap());
    assert_eq!(view.plain_text(), record["text"].as_str().unwrap(), "after the reopen, the text is the one saved");
    assert_eq!(view.revision.0, record["revision"].as_str().unwrap());
    let versions: Vec<String> = docs.versions(notes).await.unwrap().into_iter().map(|v| v.commit_id).collect();
    let recorded: Vec<String> = serde_json::from_value(record["versions"].clone()).unwrap();
    assert_eq!(versions, recorded, "after the reopen, the history is the same");
    assert_every_version_verifies(docs, notes).await;

    // And the journey goes on: an editing session after the reopen saves on the revision it opened.
    let session_id = sovereign_ai::docs_host::new_edit_session();
    let more = format!("{}\n\nWritten after coming back.", view.plain_text());
    let out = sovereign_ai::docs_host::editor_save(
        docs,
        notes,
        session_id,
        None,
        editor_edit(&view.revision, None, &more, session_id, false),
    )
    .await
    .expect("a save after the reopen is stored");
    assert!(out.changed);
    assert_eq!(docs.read(notes).await.unwrap().plain_text(), more);
}

fn editor_edit(
    base: &Revision,
    title: Option<&str>,
    text: &str,
    session: sovereign_docs::EditSession,
    explicit: bool,
) -> Edit {
    Edit {
        base: base.clone(),
        title: title.map(str::to_string),
        content: Some(EditContent::PlainText(text.to_string())),
        origin: Origin::Editor { session },
        explicit,
        pasted_tokens: Vec::new(),
    }
}

/// The lanes as a host draws them: the store's live threads, in its order.
async fn lane_names(docs: &DocumentService) -> Vec<String> {
    docs.store()
        .list_threads()
        .await
        .unwrap()
        .into_iter()
        .filter(|t| t.deleted_at.is_none())
        .map(|t| t.name)
        .collect()
}

/// Every commit the service makes carries a MAC that verifies (C-DOC 8).
async fn assert_every_version_verifies(docs: &DocumentService, id: &str) {
    for v in docs.versions(id).await.unwrap() {
        assert_eq!(v.mac, MacState::Verified, "every version of a document made here verifies (C-DOC 8)");
    }
}
