//! **An answer the fetch decides on counts only when its tagged OK was read: the folder listing and the flags of
//! the messages already known** (CM8b; the rule decided by the project owner, 2026-12-11; its widening to these two
//! answers: decision made by Claude Fable 5.2 (2026-12-19), based on principles set by the project owner
//! (2026-11-14); spec v2.0.298).
//!
//! « So are the folder listing and the flags of the messages already known: a listing or a flags' answer cut, or
//! answered `NO` or `BAD`, is a failed fetch; no folder is taken as gone and no message as removed for it. »
//!
//! **Why** (v0.0.15's targeted audit, 2026-12-19, two findings re-read as real): the library ends a listing's and a
//! fetch's stream at the command's tagged line whatever its status. A listing answered `NO` after part of the names
//! was taken as whole, and every message held only in the folders it did not name lost its place; a flags' fetch
//! answered `NO` after part of the answers dropped the unanswered messages from their folder. Nothing was said.
//!
//! **What this file holds**, against the engine's scripted IMAP server: an earlier fetch kept a message in `INBOX`
//! and one in `Archive`. Then:
//! - the listing (`LIST` with a pattern) answered `NO` or `BAD` after naming `INBOX` only, answered `NO` with no
//!   name, or cut before its tagged status: the fetch fails (said: `Err`), the message in `Archive` is still in
//!   `Archive`, and the next fetch, honest, leaves it there;
//! - the flags' fetch of `INBOX`'s known messages (`UID FETCH … (FLAGS)`) answered `NO` or `BAD` after one of its
//!   two answers, or cut before its tagged status: the fetch fails, both messages are still in `INBOX`, and the next
//!   fetch leaves them there.
//!
//! **Readings of these tests', not the rule's words** (the implementer may report one as wrong, not edit it):
//! - **« No folder taken as gone, no message as removed »** is read on the store: each message's `folders` still
//!   names the folder it was kept in.
//! - **The listing** is the `LIST` whose arguments hold a pattern other than the empty one (the empty one asks only
//!   the hierarchy's delimiter).
//! - The partial answers are written by the test in the server's own form.
//!
//! **The seams** (none new): `EmailChannel::sync` through the support's `Account`, `MailStore::messages`.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A test
//! that looks wrong is reported, not worked around.

use crate::bound_support::*;
use crate::imap_server::{Command, Interfere};
use crate::support::*;

const IN_INBOX: [&str; 2] = ["cm8b listing flags, inbox one", "cm8b listing flags, inbox two"];
const IN_ARCHIVE: &str = "cm8b listing flags, archive";

fn is_listing(c: &Command) -> bool {
    c.name == "LIST" && !c.raw.trim_end().ends_with("\"\"")
}

fn is_inbox_flags(c: &Command) -> bool {
    c.name == "UID FETCH"
        && c.open.as_ref().is_some_and(|(m, _)| m == "INBOX")
        && c.raw.to_ascii_uppercase().contains("(FLAGS)")
}

#[derive(Clone, Copy, Debug)]
enum Spoil {
    /// A part of the answer, then a tagged `NO`.
    PartThenNo,
    /// A part of the answer, then a tagged `BAD`.
    PartThenBad,
    /// No answer, a tagged `NO`.
    No,
    /// The honest untagged answers, then the connection closed before the tagged status.
    Cut,
}

/// An earlier fetch kept two messages in `INBOX` and one in `Archive`.
async fn kept_earlier(tag: &str) -> (Servers, Device, Persona, Account) {
    let servers = Servers::start().await;
    for (i, m) in IN_INBOX.iter().enumerate() {
        servers.one.deliver(USER_ONE, "INBOX", &small(m, ago(i as i64 + 2)), ago(i as i64 + 2));
    }
    servers.one.deliver(USER_ONE, "Archive", &small(IN_ARCHIVE, ago(3)), ago(3));
    let device = Device::new(tag, &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;
    assert!(in_folder(&persona, IN_ARCHIVE, "Archive"), "setup: the earlier fetch kept {IN_ARCHIVE:?} in Archive");
    for m in IN_INBOX {
        assert!(in_folder(&persona, m, "INBOX"), "setup: the earlier fetch kept {m:?} in INBOX");
    }
    (servers, device, persona, account)
}

fn in_folder(persona: &Persona, marker: &str, folder: &str) -> bool {
    stored_with(&persona.store, marker).iter().any(|m| m.folders.contains(folder))
}

/// From now on, the first command `when` matches gets `spoil`, its part written by `part`. Once only.
fn spoil_first(servers: &Servers, when: fn(&Command) -> bool, spoil: Spoil, part: String) {
    let mut armed = true;
    servers.one.interfere(move |c, _| {
        if !armed || !when(c) {
            return None;
        }
        armed = false;
        Some(match spoil {
            Spoil::PartThenNo => Interfere::Instead(format!("{part}{} NO [UNAVAILABLE] Try again later\r\n", c.tag).into_bytes()),
            Spoil::PartThenBad => Interfere::Instead(format!("{part}{} BAD Command not understood\r\n", c.tag).into_bytes()),
            Spoil::No => Interfere::Instead(format!("{} NO [UNAVAILABLE] Try again later\r\n", c.tag).into_bytes()),
            Spoil::Cut => Interfere::Truncated,
        })
    });
}

async fn listing_spoiled(tag: &str, spoil: Spoil) {
    let (servers, _device, persona, mut account) = kept_earlier(tag).await;
    let at = servers.one.command_count();
    spoil_first(&servers, is_listing, spoil, "* LIST (\\HasNoChildren) \"/\" \"INBOX\"\r\n".to_string());
    let r = account.try_sync().await;
    servers.one.stop_interfering();
    assert!(servers.one.commands_from(at).iter().any(is_listing), "setup: the fetch asked the folder listing");
    assert!(r.is_err(), "CM8b: the folder listing {spoil:?} is a failed fetch, said; the fetch returned Ok");
    assert!(
        in_folder(&persona, IN_ARCHIVE, "Archive"),
        "CM8b: the folder listing {spoil:?}: no folder is taken as gone for it, yet {IN_ARCHIVE:?} is no longer in Archive"
    );
    account.sync().await;
    assert!(in_folder(&persona, IN_ARCHIVE, "Archive"), "CM8b: the listing {spoil:?}: the next fetch leaves {IN_ARCHIVE:?} in Archive");
}

async fn flags_spoiled(tag: &str, spoil: Spoil) {
    let (servers, _device, persona, mut account) = kept_earlier(tag).await;
    let first_uid = IN_INBOX
        .iter()
        .filter_map(|m| servers.one.uid_of(USER_ONE, "INBOX", &stored_original(&persona, m)))
        .min()
        .expect("setup: INBOX's messages have UIDs");
    let at = servers.one.command_count();
    spoil_first(&servers, is_inbox_flags, spoil, format!("* 1 FETCH (UID {first_uid} FLAGS ())\r\n"));
    let r = account.try_sync().await;
    servers.one.stop_interfering();
    assert!(servers.one.commands_from(at).iter().any(is_inbox_flags), "setup: the fetch asked the flags of INBOX's known messages");
    assert!(r.is_err(), "CM8b: the flags' answer {spoil:?} is a failed fetch, said; the fetch returned Ok");
    for m in IN_INBOX {
        assert!(
            in_folder(&persona, m, "INBOX"),
            "CM8b: the flags' answer {spoil:?}: no message is taken as removed for it, yet {m:?} is no longer in INBOX"
        );
    }
    account.sync().await;
    for m in IN_INBOX {
        assert!(in_folder(&persona, m, "INBOX"), "CM8b: the flags' answer {spoil:?}: the next fetch leaves {m:?} in INBOX");
    }
}

/// The original the store keeps for the message holding `marker`, to find its UID on the server.
fn stored_original(persona: &Persona, marker: &str) -> Vec<u8> {
    let m = the_stored(&persona.store, marker);
    original(&persona.store, &m)
}

// ---------------------------------------------------------------------------------------------
// The folder listing
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_the_listing_answered_no_after_naming_the_inbox_only_fails_the_fetch_and_keeps_the_archive() {
    listing_spoiled("cm8b-list-part-no", Spoil::PartThenNo).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_the_listing_answered_bad_after_naming_the_inbox_only_fails_the_fetch_and_keeps_the_archive() {
    listing_spoiled("cm8b-list-part-bad", Spoil::PartThenBad).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_the_listing_answered_no_with_no_name_fails_the_fetch_and_keeps_the_archive() {
    listing_spoiled("cm8b-list-no", Spoil::No).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_the_listing_cut_before_its_tagged_ok_fails_the_fetch_and_keeps_the_archive() {
    listing_spoiled("cm8b-list-cut", Spoil::Cut).await;
}

// ---------------------------------------------------------------------------------------------
// The flags of the messages already known
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_the_flags_answered_no_after_one_of_two_answers_fails_the_fetch_and_keeps_both() {
    flags_spoiled("cm8b-flags-part-no", Spoil::PartThenNo).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_the_flags_answered_bad_after_one_of_two_answers_fails_the_fetch_and_keeps_both() {
    flags_spoiled("cm8b-flags-part-bad", Spoil::PartThenBad).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_the_flags_cut_before_their_tagged_ok_fail_the_fetch_and_keep_both() {
    flags_spoiled("cm8b-flags-cut", Spoil::Cut).await;
}
