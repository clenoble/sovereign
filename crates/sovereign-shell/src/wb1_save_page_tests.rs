//! v0.0.14 lot F — **WB1, a saved page goes into a live thread** (spec ch. 10, *Save as external*):
//! « Since v0.0.13 a merged thread takes no new document (ch. 03, C-MERGE, MG3), and the first thread may
//! be one: then every « Save page » on the desktop fails, though live threads exist. The page goes into the
//! first thread's live end, as a drop does. Where the save's notice names the thread, it carries the
//! redirect's clause … « ('{name}' was merged into it) ». If no live end can be found, the save says why and
//! stores nothing, as today. **The test:** the first thread was merged into another: the page is saved, into
//! that other thread, and a notice that names it carries the clause. »
//!
//! « The first thread » is the first that the store lists (`list_threads`), the one « Save page » takes
//! today. The store does not promise an order, so these tests read which thread it lists first and merge
//! that one, then check the store still lists it first (a precondition, said if it fails).
//!
//! Fixtures: `lanes_tests.rs` (a shell unlocked on an encrypted in-memory store, threads `Thread 000`…).
//! The merge is the document service's (`thread_merge(target, source)`), as the assistant runs it.
//! « Save page » is the shell's `browser_save` on a Browser window whose page has been captured (title,
//! address, text), as the page's script reports them.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this
//! file. A test that looks wrong is reported, not worked around.

use sovereign_db::traits::GraphDB;

use super::lanes_tests::{lanes, tname, L};
use super::{WindowContent, WindowKind};

const TITLE: &str = "A page worth keeping";
const URL: &str = "https://example.org/a-page";
const TEXT: &str = "The page's own text.";

/// The thread the store lists first, as « Save page » reads it.
fn first_listed(l: &L) -> String {
    l.app
        .rt
        .block_on(l.store.list_threads())
        .expect("the threads")
        .first()
        .and_then(|t| t.id_string())
        .expect("a first thread")
}

/// Merges the thread the store lists first into the next of the fixture's threads (or a chain of
/// targets, when `into` has more than one: each into the next), and returns the index of the first
/// listed thread in `l.threads`.
fn merge_first_listed(l: &mut L, into: &[usize]) -> usize {
    let first = first_listed(l);
    let i = l.threads.iter().position(|t| *t == first).expect("the first listed thread is one of the fixture's");
    let docs = l.docs();
    let mut source = i;
    for &step in into {
        let target = (i + step) % l.threads.len();
        l.app.rt.block_on(docs.thread_merge(&l.threads[target], &l.threads[source])).expect("merged");
        source = target;
    }
    l.app.load_workspace_now();
    assert_eq!(first_listed(l), first, "precondition: the merged thread is still the first the store lists");
    i
}

/// Opens the Browser window and sets its captured page; returns its index.
fn page_captured(l: &mut L) -> usize {
    l.app.focus_or_toggle(WindowKind::Browser);
    let wi = l
        .app
        .windows
        .iter()
        .position(|w| matches!(w.content, WindowContent::Browser(_)))
        .expect("a Browser window");
    if let WindowContent::Browser(b) = &mut l.app.windows[wi].content {
        b.title = TITLE.to_string();
        b.loaded_url = URL.to_string();
        b.page_text = TEXT.to_string();
    }
    wi
}

/// The titles of the documents in `thread`.
fn titles_in(l: &L, thread: &str) -> Vec<String> {
    l.app
        .rt
        .block_on(l.store.list_documents(Some(thread)))
        .expect("the thread's documents")
        .into_iter()
        .map(|d| d.title)
        .collect()
}

fn notice(l: &L) -> Option<(String, String)> {
    l.app.notice.as_ref().map(|n| n.said.clone())
}

/// WB1: « the first thread was merged into another: the page is saved, into that other thread. »
///
/// Red today: « Save page » takes the first thread listed, which takes no new document, and says « Page not
/// saved ».
#[test]
fn wb1_a_page_saved_while_the_first_thread_is_merged_goes_into_its_live_end() {
    let mut l = lanes("wb1-live-end", 3);
    let i = merge_first_listed(&mut l, &[1]);
    let target = l.threads[(i + 1) % 3].clone();
    let wi = page_captured(&mut l);

    l.app.browser_save(wi);

    assert!(
        titles_in(&l, &target).iter().any(|t| t == TITLE),
        "WB1: the page is in the thread the first one was merged into; the notice: {:?}",
        notice(&l)
    );
    assert!(
        !titles_in(&l, &l.threads[i]).iter().any(|t| t == TITLE),
        "nothing new in the merged thread"
    );
    assert!(
        notice(&l).map_or(true, |(title, _)| title != "Page not saved"),
        "the save is not refused: {:?}",
        notice(&l)
    );
    // « Where the save's notice names the thread, it carries the redirect's clause … « ('{name}' was merged
    // into it) ». »
    if let Some((_, said)) = notice(&l) {
        if said.contains(&tname((i + 1) % 3)) {
            let clause = format!("('{}' was merged into it)", tname(i));
            assert!(said.contains(&clause), "WB1: a notice that names the thread carries « {clause} »: {said:?}");
        }
    }
}

/// WB1, « as a drop does »: when the thread it was merged into has ended too, the page goes to the live
/// end of the chain (ch. 03, MG3).
///
/// Red today, as above.
#[test]
fn wb1_a_page_saved_through_a_chain_of_merges_goes_into_the_live_end() {
    let mut l = lanes("wb1-chain", 3);
    let i = merge_first_listed(&mut l, &[1, 2]);
    let live_end = l.threads[(i + 2) % 3].clone();
    let wi = page_captured(&mut l);

    l.app.browser_save(wi);

    assert!(
        titles_in(&l, &live_end).iter().any(|t| t == TITLE),
        "WB1: the page is in the chain's live end; the notice: {:?}",
        notice(&l)
    );
}

/// WB1 keeps today's way when nothing was merged: with the first thread live, the page goes into it.
/// (« If no live end can be found » is not built here: it needs a chain whose end was deleted, and the
/// merge rule's own tests hold its sentence, ch. 03, MG3.)
///
/// Green today, and must stay so.
#[test]
fn wb1_with_the_first_thread_live_the_page_goes_into_it_as_today() {
    let mut l = lanes("wb1-live", 2);
    let first = first_listed(&l);
    let wi = page_captured(&mut l);

    l.app.browser_save(wi);

    assert!(
        titles_in(&l, &first).iter().any(|t| t == TITLE),
        "the page is in the first thread, which is live; the notice: {:?}",
        notice(&l)
    );
}
