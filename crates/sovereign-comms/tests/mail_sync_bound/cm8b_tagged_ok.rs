//! **An answer the fetch decides on counts only when its tagged OK was read** (CM6 and CM8b; decision made by
//! Claude Fable 5.2 (2026-12-11), based on principles set by the project owner (2026-11-14); the project
//! owner's word to mend it in v0.0.15, 2026-12-11).
//!
//! The rule: « an answer the fetch decides on counts only when its tagged OK was read. A search, or a sizes'
//! answer, cut by the end of the stream, or answered NO or BAD, is a failed fetch of that folder: said as CM8b
//! says a bound reached, the folder's cursor and its first sync's month unchanged, so the next fetch asks
//! again. » CM6 and CM8b already promise that none is skipped.
//!
//! **Why** (the pre-release audit of v0.0.15, its area on a hostile server, a finding re-read as real): at a
//! folder's first sync, when the stream ended before the answers to the month's `UID SEARCH`, the library gave
//! an empty set with no error, and the first sync was held as over: its month cleared, its cursor moved to
//! `UIDNEXT - 1`. The month's mail was never asked again, and nothing was said. An ordinary drop does it.
//!
//! **What this file holds**, against the engine's scripted IMAP server, on the folder `INBOX`:
//! - at a first sync, the month's `UID SEARCH` closed before any answer, answered `NO`, answered `BAD`, or cut
//!   after its untagged answer before its tagged status: the fetch fails (said: `Err`), no message of the
//!   folder is kept, the folder has no cursor yet, and the next fetch brings the month's messages;
//! - at a first sync, the sizes' answer (`UID FETCH … RFC822.SIZE …`) closed or cut before its tagged status:
//!   the same;
//! - at a later sync (the folder has a cursor), the search closed or cut: the fetch fails, the cursor is the
//!   one it had, and the next fetch brings the new message.
//!
//! **Readings of these tests', not the rule's words** (the implementer may report one as wrong, not edit it):
//! - **« Said as CM8b says a bound reached »** is held here as the engine's sync returning an error, as CM8b's
//!   own engine tests hold it; the sentence on the account's line and in the inbox is the shell's, read by
//!   the second run in the hosts.
//! - **« Unchanged »** for a first sync is « no cursor for that folder », as before the fetch.
//! - **The sizes' answer** is the `UID FETCH` that asks `RFC822.SIZE` and no body.
//! - The month's messages are dated a day and two days ago; the server's other folders are left honest.
//!
//! **The seams** (none new): `EmailChannel::sync` through the support's `Account`, `MailStore::cursor`.
//! The scripted server gains two interferences, `Interfere::Instead` and `Interfere::Truncated`, test code.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file.
//! A test that looks wrong is reported, not worked around.

use crate::bound_support::*;
use crate::imap_server::{Command, Interfere};
use crate::support::*;

const MONTH: [&str; 2] = ["cm8b tagged ok, a day ago", "cm8b tagged ok, two days ago"];
const LATER: &str = "cm8b tagged ok, new after the first sync";

/// Whether the command is asked with `INBOX` open.
fn in_inbox(c: &Command) -> bool {
    c.open.as_ref().is_some_and(|(m, _)| m == "INBOX")
}

fn is_search(c: &Command) -> bool {
    c.name == "UID SEARCH" && in_inbox(c)
}

/// The sizes' answer: a `UID FETCH` that asks `RFC822.SIZE` and no body.
fn is_sizes(c: &Command) -> bool {
    c.name == "UID FETCH" && in_inbox(c) && c.raw.to_ascii_uppercase().contains("RFC822.SIZE") && !asks_bodies(c)
}

/// How the answer is spoiled.
#[derive(Clone, Copy, Debug)]
enum Spoil {
    /// The connection closed before any answer.
    Closed,
    /// A tagged `NO` in place of the answer.
    No,
    /// A tagged `BAD` in place of the answer.
    Bad,
    /// The untagged answers, then the connection closed before the tagged status.
    Cut,
}

/// From now on, the first command `when` matches gets `spoil`. Once only.
fn spoil_first(servers: &Servers, when: fn(&Command) -> bool, spoil: Spoil) {
    let mut armed = true;
    servers.one.interfere(move |c, _| {
        if !armed || !when(c) {
            return None;
        }
        armed = false;
        Some(match spoil {
            Spoil::Closed => Interfere::Close,
            Spoil::No => Interfere::Instead(format!("{} NO [UNAVAILABLE] Try again later\r\n", c.tag).into_bytes()),
            Spoil::Bad => Interfere::Instead(format!("{} BAD Command not understood\r\n", c.tag).into_bytes()),
            Spoil::Cut => Interfere::Truncated,
        })
    });
}

/// A first sync of `INBOX` whose `what` answer is spoiled: it fails, keeps nothing of the folder, leaves it
/// with no cursor, and the next fetch brings the month.
async fn first_sync_spoiled(tag: &str, when: fn(&Command) -> bool, spoil: Spoil, what: &str) {
    let servers = Servers::start().await;
    for (i, m) in MONTH.iter().enumerate() {
        servers.one.deliver(USER_ONE, "INBOX", &small(m, ago(i as i64 + 1)), ago(i as i64 + 1));
    }
    let device = Device::new(tag, &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    let at = servers.one.command_count();
    spoil_first(&servers, when, spoil);
    let r = account.try_sync().await;
    servers.one.stop_interfering();
    assert!(
        servers.one.commands_from(at).iter().any(when),
        "setup: the first sync asked {what} in INBOX, so the spoiled answer was given"
    );
    assert!(
        r.is_err(),
        "an answer counts only with its tagged OK: {what} {spoil:?} at a first sync is a failed fetch of the folder, said; the sync returned Ok"
    );
    for m in MONTH {
        assert!(
            stored_with(&persona.store, m).is_empty(),
            "{what} {spoil:?}: {m:?} was kept from an answer whose tagged OK was never read"
        );
    }
    assert_eq!(
        persona.store.cursor(&account.id, "INBOX"),
        None,
        "{what} {spoil:?} at a first sync: the folder's cursor and its first sync's month are unchanged (none yet), so the next fetch asks again"
    );
    account.sync().await;
    for m in MONTH {
        assert_eq!(
            stored_with(&persona.store, m).len(),
            1,
            "{what} {spoil:?}: the next fetch brings the month's messages, yet {m:?} is not stored once"
        );
    }
}

/// A later sync of `INBOX` (a cursor exists) whose search is spoiled: it fails, the cursor is the one it had,
/// and the next fetch brings the new message.
async fn later_sync_spoiled(tag: &str, spoil: Spoil) {
    let servers = Servers::start().await;
    servers.one.deliver(USER_ONE, "INBOX", &small(MONTH[0], ago(2)), ago(2));
    let device = Device::new(tag, &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;
    the_stored(&persona.store, MONTH[0]);
    let before = persona.store.cursor(&account.id, "INBOX").expect("setup: after a first sync, INBOX has a cursor");
    servers.one.deliver(USER_ONE, "INBOX", &small(LATER, ago(0)), ago(0));
    let at = servers.one.command_count();
    spoil_first(&servers, is_search, spoil);
    let r = account.try_sync().await;
    servers.one.stop_interfering();
    assert!(servers.one.commands_from(at).iter().any(is_search), "setup: the later sync searched INBOX");
    assert!(r.is_err(), "the search {spoil:?} at a later sync is a failed fetch of the folder, said; the sync returned Ok");
    assert!(stored_with(&persona.store, LATER).is_empty(), "the search {spoil:?}: the new message was kept without the search's tagged OK");
    assert_eq!(
        persona.store.cursor(&account.id, "INBOX"),
        Some(before),
        "the search {spoil:?} at a later sync: the folder's cursor is unchanged"
    );
    account.sync().await;
    assert_eq!(stored_with(&persona.store, LATER).len(), 1, "the search {spoil:?}: the next fetch brings the new message");
}

// ---------------------------------------------------------------------------------------------
// A first sync: the month's search
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_first_syncs_search_closed_before_its_answer_fails_the_fetch_and_the_next_brings_the_month() {
    first_sync_spoiled("cm8b-ok-search-closed", is_search, Spoil::Closed, "the month's search").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_first_syncs_search_answered_no_fails_the_fetch_and_the_next_brings_the_month() {
    first_sync_spoiled("cm8b-ok-search-no", is_search, Spoil::No, "the month's search").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_first_syncs_search_answered_bad_fails_the_fetch_and_the_next_brings_the_month() {
    first_sync_spoiled("cm8b-ok-search-bad", is_search, Spoil::Bad, "the month's search").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_first_syncs_search_cut_before_its_tagged_ok_fails_the_fetch_and_the_next_brings_the_month() {
    first_sync_spoiled("cm8b-ok-search-cut", is_search, Spoil::Cut, "the month's search").await;
}

// ---------------------------------------------------------------------------------------------
// A first sync: the sizes' answer
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_first_syncs_sizes_answer_closed_fails_the_fetch_and_the_next_brings_the_month() {
    first_sync_spoiled("cm8b-ok-sizes-closed", is_sizes, Spoil::Closed, "the sizes' answer").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_first_syncs_sizes_answer_cut_before_its_tagged_ok_fails_the_fetch_and_the_next_brings_the_month() {
    first_sync_spoiled("cm8b-ok-sizes-cut", is_sizes, Spoil::Cut, "the sizes' answer").await;
}

// ---------------------------------------------------------------------------------------------
// A later sync keeps its cursor
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_later_syncs_search_closed_fails_the_fetch_and_keeps_the_cursor() {
    later_sync_spoiled("cm8b-ok-later-closed", Spoil::Closed).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_later_syncs_search_cut_before_its_tagged_ok_fails_the_fetch_and_keeps_the_cursor() {
    later_sync_spoiled("cm8b-ok-later-cut", Spoil::Cut).await;
}
