//! **CM2 — Read state and place are the server's, read only.**
//!
//! « Sovereign shows as read what the server marks `\Seen`, read elsewhere, and never sets it. What
//! the person reads in Sovereign is read on that device only (a known limit of v0.0.14, for the
//! notes).
//! - Sovereign follows where a message is (the project owner, 2026-11-26). At each sync, for the
//!   messages already known, the flags and the folders they are in are read again (`UID SEARCH` and
//!   `UID FETCH FLAGS` per folder, within CM1's list): a cursor on new UIDs alone would never see a
//!   change. A message moved between fetched folders keeps its identity (CM7) and changes its
//!   folders. A message no longer in any fetched folder (deleted, or now only in spam or trash) is
//!   hidden on the device as CM3 hides it: undoable, its original kept.
//! - Her undo outlasts the server's place: a message she brings back stays shown, even while the
//!   server still holds it only in spam or trash, until it moves again on the server. A message
//!   that comes back into a fetched folder by itself is shown again by itself. »
//!
//! The engine's part is held here: what the store says of each message after each sync (read on
//! the server, its folders, hidden), and her undo kept by the store. « Shows » is the inbox's: what
//! it draws from these is for the inbox's tests, and so is « what the person reads in Sovereign is
//! read on that device only » (the gesture of reading is the inbox's; that it writes nothing to the
//! server is CM1's, and that it does not travel is CM15's list, which does not name it).
//!
//! Another mail client of hers changes the server between syncs (`imap_server.rs`, « elsewhere »).
//! « Moves again on the server », for a message she brought back while the server holds it only in
//! spam or trash, is read here as: it comes back into a fetched folder, then leaves it again (the
//! engine does not open spam or trash, CM5, so a move between them is not seen).

use std::collections::BTreeSet;

use sovereign_comms::mail::{MailStore, StoredMessage};

use crate::imap_server::{ImapServer, ELSEWHERE};
use crate::support::*;

fn folders(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|s| s.to_string()).collect()
}

/// Every flag change on the server was made by another client of hers, none by the engine.
fn assert_engine_set_no_flag(server: &ImapServer) {
    let by_engine: Vec<_> = server.flag_changes().into_iter().filter(|c| c.by != ELSEWHERE).collect();
    assert!(by_engine.is_empty(), "the engine changed flags on the server: {by_engine:?}");
}

fn find(store: &MailStore, marker: &str) -> StoredMessage {
    the_stored(store, marker)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm2_read_state_is_the_servers_seen_flag_at_the_first_fetch() {
    let servers = Servers::start().await;
    let one = &servers.one;
    one.deliver_with_flags(USER_ONE, "INBOX", &mail("cm2 seen one", "cm2-read@example.test", ago(5)), ago(5), &["\\Seen"]);
    one.deliver(USER_ONE, "INBOX", &mail("cm2 not seen one", "cm2-unread@example.test", ago(4)), ago(4));
    one.deliver_with_flags(
        USER_ONE,
        "Archive",
        &mail("cm2 read flagged archived", "cm2-raf@example.test", ago(3)),
        ago(3),
        &["\\Seen", "\\Flagged"],
    );
    one.deliver_with_flags(USER_ONE, "Archive", &mail("cm2 flagged only", "cm2-fo@example.test", ago(2)), ago(2), &["\\Flagged"]);
    let device = Device::new("cm2-first", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account(one, USER_ONE).sync().await;

    assert!(find(&persona.store, "cm2 seen one").read_on_server, "a message the server marks \\Seen is not read");
    assert!(!find(&persona.store, "cm2 not seen one").read_on_server, "a message without \\Seen is read");
    assert!(find(&persona.store, "cm2 read flagged archived").read_on_server, "\\Seen among other flags is not read");
    assert!(!find(&persona.store, "cm2 flagged only").read_on_server, "another flag than \\Seen was taken for read");
    assert_engine_set_no_flag(one);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm2_read_elsewhere_is_read_at_the_next_sync_and_fetches_no_message() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let a = one.deliver(USER_ONE, "INBOX", &mail("cm2 read later", "cm2-rl@example.test", ago(6)), ago(6));
    let b = one.deliver_with_flags(USER_ONE, "INBOX", &mail("cm2 unread later", "cm2-ul@example.test", ago(5)), ago(5), &["\\Seen"]);
    let c = one.deliver(USER_ONE, "Archive", &mail("cm2 archived read later", "cm2-arl@example.test", ago(4)), ago(4));
    let device = Device::new("cm2-elsewhere", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);
    account.sync().await;
    assert!(!find(&persona.store, "cm2 read later").read_on_server);
    assert!(find(&persona.store, "cm2 unread later").read_on_server);

    // She reads one in another client, marks another unread there, and reads one in Archive.
    one.set_flags_elsewhere(USER_ONE, "INBOX", a, &["\\Seen"]);
    one.set_flags_elsewhere(USER_ONE, "INBOX", b, &[]);
    one.set_flags_elsewhere(USER_ONE, "Archive", c, &["\\Seen", "\\Answered"]);
    let mark = one.mark();
    account.sync().await;

    assert!(find(&persona.store, "cm2 read later").read_on_server, "a message read elsewhere is not read after the next sync");
    assert!(!find(&persona.store, "cm2 unread later").read_on_server, "a message marked unread elsewhere stays read");
    assert!(find(&persona.store, "cm2 archived read later").read_on_server, "flags are not read again in every folder");
    let served = one.served_since(mark);
    assert!(
        served.is_empty(),
        "reading the flags again fetched messages (CM6: « re-reading the flags and folders of messages already known fetches no message »): {:?}",
        served.iter().map(|s| (&s.mailbox, s.uid, &s.section)).collect::<Vec<_>>()
    );

    // And again, the other way: the state follows the server at every sync, not once.
    one.set_flags_elsewhere(USER_ONE, "INBOX", a, &[]);
    account.sync().await;
    assert!(!find(&persona.store, "cm2 read later").read_on_server, "the read state followed the server only once");
    assert_engine_set_no_flag(one);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm2_a_message_moved_between_fetched_folders_keeps_its_identity_and_changes_its_folders() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let moved = mail("cm2 moved", "cm2-moved@example.test", ago(5));
    let uid = one.deliver(USER_ONE, "INBOX", &moved, ago(5));
    let both = mail("cm2 in both", "cm2-both@example.test", ago(4));
    let both_uid = one.deliver(USER_ONE, "INBOX", &both, ago(4));
    one.deliver(USER_ONE, "Archive", &both, ago(4));
    let device = Device::new("cm2-moved", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);
    account.sync().await;
    let before = find(&persona.store, "cm2 moved");
    assert_eq!(before.folders, folders(&["INBOX"]));
    assert_eq!(find(&persona.store, "cm2 in both").folders, folders(&["Archive", "INBOX"]));

    one.move_elsewhere(USER_ONE, "INBOX", uid, "Archive");
    one.expunge_elsewhere(USER_ONE, "INBOX", both_uid);
    account.sync().await;

    let after = find(&persona.store, "cm2 moved");
    assert_eq!(after.identity, before.identity, "a message moved between fetched folders changed its identity");
    assert_eq!(after.folders, folders(&["Archive"]), "a moved message's folders do not follow the server");
    assert!(!after.hidden, "a message moved into a fetched folder was hidden");
    assert_eq!(original(&persona.store, &after), moved);
    let in_both = find(&persona.store, "cm2 in both");
    assert_eq!(in_both.folders, folders(&["Archive"]), "a message left in one of its two folders still names the other");
    assert!(!in_both.hidden, "a message still in a fetched folder was hidden");
    assert_eq!(persona.store.messages().len(), 2, "a moved message was stored twice");

    // Moved once more, to a folder made since: it follows there too.
    one.add_mailbox(USER_ONE, "Projects", None, 7100);
    let in_archive = one.uid_of(USER_ONE, "Archive", &moved).expect("the moved message in Archive");
    one.move_elsewhere(USER_ONE, "Archive", in_archive, "Projects");
    account.sync().await;
    let last = find(&persona.store, "cm2 moved");
    assert_eq!(last.identity, before.identity);
    assert_eq!(last.folders, folders(&["Projects"]), "a message moved to a new folder does not follow");
    assert_engine_set_no_flag(one);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm2_a_message_no_longer_in_any_fetched_folder_is_hidden_its_original_kept() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let to_trash = mail("cm2 to trash", "cm2-trash@example.test", ago(6));
    let to_junk = mail("cm2 to junk", "cm2-junk@example.test", ago(5));
    let deleted = mail("cm2 deleted", "cm2-deleted@example.test", ago(4));
    let stays = mail("cm2 stays", "cm2-stays@example.test", ago(3));
    let t = one.deliver(USER_ONE, "INBOX", &to_trash, ago(6));
    let j = one.deliver(USER_ONE, "Archive", &to_junk, ago(5));
    let d = one.deliver(USER_ONE, "INBOX", &deleted, ago(4));
    one.deliver(USER_ONE, "INBOX", &stays, ago(3));
    let device = Device::new("cm2-hidden", &servers);
    {
        let persona = device.persona(A, MAIL_KEY_A);
        let mut account = persona.account(one, USER_ONE);
        account.sync().await;
        for m in ["cm2 to trash", "cm2 to junk", "cm2 deleted", "cm2 stays"] {
            assert!(!find(&persona.store, m).hidden, "{m:?} is hidden though the server holds it in a fetched folder");
        }

        one.move_elsewhere(USER_ONE, "INBOX", t, "Trash");
        one.move_elsewhere(USER_ONE, "Archive", j, "Junk");
        one.expunge_elsewhere(USER_ONE, "INBOX", d);
        account.sync().await;

        for (m, bytes, was) in [("cm2 to trash", &to_trash, "INBOX"), ("cm2 to junk", &to_junk, "Archive"), ("cm2 deleted", &deleted, "INBOX")] {
            let s = find(&persona.store, m);
            assert!(s.hidden, "{m:?}, no longer in any fetched folder, is not hidden");
            assert!(!s.folders.contains(was), "{m:?} still names {was}, which no longer holds it");
            assert_eq!(&original(&persona.store, &s), bytes, "{m:?}'s original is not kept whole");
        }
        assert!(!find(&persona.store, "cm2 stays").hidden, "a message still in INBOX was hidden");
        assert_eq!(persona.store.messages().len(), 4, "a message no longer on the server left the store");
    }

    // On the device: the store opened again still holds them hidden, with their originals.
    let store = MailStore::open(&device.base(), A, MAIL_KEY_A).expect("the store opens again");
    for (m, bytes) in [("cm2 to trash", &to_trash), ("cm2 to junk", &to_junk), ("cm2 deleted", &deleted)] {
        let s = find(&store, m);
        assert!(s.hidden, "{m:?}'s hide was not kept on the device");
        assert_eq!(&original(&store, &s), bytes);
    }
    assert!(!find(&store, "cm2 stays").hidden);
    assert_engine_set_no_flag(one);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm2_a_hidden_message_is_undoable() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let gone = mail("cm2 undo deleted", "cm2-undo-del@example.test", ago(4));
    let d = one.deliver(USER_ONE, "INBOX", &gone, ago(4));
    let device = Device::new("cm2-undoable", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);
    account.sync().await;
    one.expunge_elsewhere(USER_ONE, "INBOX", d);
    account.sync().await;
    let s = find(&persona.store, "cm2 undo deleted");
    assert!(s.hidden);

    persona.store.bring_back(&s.identity).expect("a hidden message is brought back");
    let back = find(&persona.store, "cm2 undo deleted");
    assert!(!back.hidden, "a message brought back is still hidden");
    assert_eq!(original(&persona.store, &back), gone);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm2_her_undo_outlasts_the_servers_place_until_it_moves_again() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let m = mail("cm2 brought back", "cm2-back@example.test", ago(4));
    let uid = one.deliver(USER_ONE, "INBOX", &m, ago(4));
    let device = Device::new("cm2-undo", &servers);
    let identity;
    {
        let persona = device.persona(A, MAIL_KEY_A);
        let mut account = persona.account(one, USER_ONE);
        account.sync().await;
        one.move_elsewhere(USER_ONE, "INBOX", uid, "Trash");
        account.sync().await;
        let s = find(&persona.store, "cm2 brought back");
        assert!(s.hidden, "a message now only in the trash is not hidden");
        identity = s.identity.clone();

        // She brings it back; the server still holds it only in the trash.
        persona.store.bring_back(&identity).expect("brought back");
        account.sync().await;
        assert!(!find(&persona.store, "cm2 brought back").hidden, "her undo did not outlast one sync");
        account.sync().await;
        assert!(!find(&persona.store, "cm2 brought back").hidden, "her undo did not outlast a second sync");
    }

    // Her undo is kept on the device: a new engine and the store opened again still show it.
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);
    account.sync().await;
    let s = find(&persona.store, "cm2 brought back");
    assert_eq!(s.identity, identity);
    assert!(!s.hidden, "her undo was not kept across the store's reopening");

    // It moves again on the server: back into INBOX, then out to the trash again. It follows.
    let trash_uid = one.uid_of(USER_ONE, "Trash", &m).expect("the message in the trash");
    let in_inbox = one.move_elsewhere(USER_ONE, "Trash", trash_uid, "INBOX");
    account.sync().await;
    let s = find(&persona.store, "cm2 brought back");
    assert!(!s.hidden);
    assert_eq!(s.folders, folders(&["INBOX"]));
    one.move_elsewhere(USER_ONE, "INBOX", in_inbox, "Trash");
    account.sync().await;
    assert!(
        find(&persona.store, "cm2 brought back").hidden,
        "her undo outlasted the message's next move on the server: it left INBOX for the trash again and stays shown"
    );
    assert_engine_set_no_flag(one);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm2_a_message_that_comes_back_into_a_fetched_folder_is_shown_again_by_itself() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let m = mail("cm2 comes back", "cm2-comes@example.test", ago(4));
    let uid = one.deliver(USER_ONE, "INBOX", &m, ago(4));
    let device = Device::new("cm2-comes-back", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);
    account.sync().await;
    let first = find(&persona.store, "cm2 comes back");

    let in_junk = one.move_elsewhere(USER_ONE, "INBOX", uid, "Junk");
    account.sync().await;
    assert!(find(&persona.store, "cm2 comes back").hidden);

    one.move_elsewhere(USER_ONE, "Junk", in_junk, "Archive");
    account.sync().await;
    let back = find(&persona.store, "cm2 comes back");
    assert!(!back.hidden, "a message back in a fetched folder by itself is not shown again");
    assert_eq!(back.identity, first.identity, "a message that came back changed its identity");
    assert_eq!(back.folders, folders(&["Archive"]));
    assert_eq!(persona.store.messages().len(), 1, "a message that came back was stored twice");
    assert_engine_set_no_flag(one);
}
