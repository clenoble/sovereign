//! **CM3 — Deleting a message in Sovereign hides it on that device**, held against CM2.
//!
//! « Nothing is deleted on the server or on another device; the hide is local, and it can be undone
//! from the device. A message she hid stays hidden when the server moves it back into a fetched
//! folder, until she brings it back; CM2's « shown again by itself » is for what the server hid. »
//! (spec v2.0.192)
//!
//! The engine's part: her hide kept by the store, and what a sync does to it. The gesture that hides
//! is the inbox's. That nothing reaches the server is CM1's (no command outside its list, no flag
//! change), held here again.

use sovereign_comms::mail::MailStore;

use crate::support::*;

fn no_flag_change(server: &crate::imap_server::ImapServer) {
    let by_engine: Vec<_> =
        server.flag_changes().into_iter().filter(|c| c.by != crate::imap_server::ELSEWHERE).collect();
    assert!(by_engine.is_empty(), "the engine changed flags on the server: {by_engine:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm3_her_hide_holds_through_syncs_and_a_reopening_and_changes_nothing_on_the_server() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let m = mail("cm3 hidden by her", "cm3-hidden@example.test", ago(4));
    one.deliver(USER_ONE, "INBOX", &m, ago(4));
    let before = one.contents_snapshot();
    let device = Device::new("cm3-hold", &servers);
    {
        let persona = device.persona(A, MAIL_KEY_A);
        let mut account = persona.account(one, USER_ONE);
        account.sync().await;
        let s = the_stored(&persona.store, "cm3 hidden by her");
        persona.store.hide(&s.identity).expect("she hides a message");
        assert!(the_stored(&persona.store, "cm3 hidden by her").hidden, "a message she hid is not hidden");
        account.sync().await;
        let s = the_stored(&persona.store, "cm3 hidden by her");
        assert!(s.hidden, "a sync showed a message she hid while the server still holds it in INBOX");
        assert_eq!(original(&persona.store, &s), m, "a hidden message's original is not kept");
    }
    let store = MailStore::open(&device.base(), A, MAIL_KEY_A).expect("the store opens again");
    assert!(the_stored(&store, "cm3 hidden by her").hidden, "her hide was not kept on the device");
    assert_eq!(one.contents_snapshot(), before, "hiding a message changed the server");
    no_flag_change(one);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm3_a_message_she_hid_stays_hidden_when_the_server_moves_it_back_until_she_brings_it_back() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let m = mail("cm3 moved after her hide", "cm3-moved@example.test", ago(4));
    let uid = one.deliver(USER_ONE, "INBOX", &m, ago(4));
    let device = Device::new("cm3-moved", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);
    account.sync().await;
    let id = the_stored(&persona.store, "cm3 moved after her hide").identity;
    persona.store.hide(&id).expect("she hides a message");

    // The server moves it out of every fetched folder, then back into one.
    let in_trash = one.move_elsewhere(USER_ONE, "INBOX", uid, "Trash");
    account.sync().await;
    assert!(the_stored(&persona.store, "cm3 moved after her hide").hidden);
    let in_archive = one.move_elsewhere(USER_ONE, "Trash", in_trash, "Archive");
    account.sync().await;
    let s = the_stored(&persona.store, "cm3 moved after her hide");
    assert!(s.hidden, "a message she hid was shown again when the server moved it back into a fetched folder");
    assert_eq!(s.identity, id);

    // Moved between fetched folders too: still hidden.
    one.move_elsewhere(USER_ONE, "Archive", in_archive, "INBOX");
    account.sync().await;
    assert!(the_stored(&persona.store, "cm3 moved after her hide").hidden, "a move between fetched folders undid her hide");

    // She brings it back: shown.
    persona.store.bring_back(&id).expect("she brings it back");
    account.sync().await;
    let s = the_stored(&persona.store, "cm3 moved after her hide");
    assert!(!s.hidden, "a message she hid and brought back is still hidden");
    assert_eq!(persona.store.messages().len(), 1, "a message moved after her hide was stored twice");
    no_flag_change(one);
}
