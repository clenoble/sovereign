//! **CM15 — What the person adds travels**, keyed by a message's identity or a contact's.
//!
//! « Favourites, a contact's nature, the filing choices and the promotions are the person's additions.
//! They travel by device sync, keyed by a message's identity (CM7) or a contact's (CM14), never by a
//! local record id. Messages, conversations and contact stubs derived from a fetch are not synced:
//! each device derives them from its own fetch. » (spec ch. 13, C-COMMS) CM14: « A contact has a
//! nature, chosen by the person: a person, an organisation, or automatic (P3). »
//!
//! **What is already held, and not repeated here:** that two devices fetching the same new mail end
//! with one contact and one conversation each (`cm15_convergence`, lot L3), and that a fetch writes
//! no message, contact or conversation row to the graph store (`cm9_keys_once`, lot L2).
//!
//! **How device sync is stood for here:** as in `cm15_convergence`, both devices are given one graph
//! store, the persona's database device sync carries; what a device writes there is what travels, and
//! its data directory does not. That the store's rows really travel by device sync, between two
//! paired devices running sync rounds, is held in `sovereign-p2p`
//! (`tests/c_comms_cm15_additions_travel.rs`).
//!
//! **How the tests read it:** each device fetches the mail itself, so its messages and contact stubs
//! are its own records; what she adds on one device is found on the other by the identities that
//! device computed from its own fetch, and computes the same there: the same favourite, the same
//! nature, the same filing for the same messages, the same count. What she undoes on the second device
//! is undone on the first. A later choice of nature replaces the earlier one. Promotions (CM12) are
//! built in a later step, with her gestures.

use std::sync::Arc;

use chrono::Utc;
use sovereign_comms::channels::email::EmailChannel;
use sovereign_comms::gate::Server;
use sovereign_comms::mail::{AccountId, Nature};
use sovereign_db::mock::MockGraphDB;

use crate::l4b_support::*;
use crate::support::*;

/// Her account on the first server, on `persona`'s device, with `synced` as the graph store device
/// sync carries.
fn account_on(persona: &Persona, servers: &Servers, synced: &Arc<MockGraphDB>) -> Account {
    let config = account_config(&servers.one, USER_ONE);
    let consent = persona
        .consents
        .add_account(Server { host: config.imap_host.clone(), port: config.imap_port })
        .expect("the account's consent is kept");
    let id = AccountId::of(&config);
    let channel = EmailChannel::new(config, synced.clone(), PASSWORD.to_string())
        .with_gate(persona.gate.clone(), persona.persona, consent)
        .with_mail_store(persona.store.clone())
        .with_provider_identifier(PROVIDER_ONE);
    Account { id, channel }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm15_her_additions_on_one_device_are_found_on_the_other_by_the_identities_it_computed_itself() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let synced = Arc::new(MockGraphDB::new());
    let laptop = Device::new("cm15-additions-laptop", &servers);
    let desktop = Device::new("cm15-additions-desktop", &servers);
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm15 add carol one", "Hello", ago(6)), ago(6));
    one.deliver(USER_ONE, "INBOX", &from(DAVE, "cm15 add dave one", "Invoice", ago(5)), ago(5));
    one.deliver(USER_ONE, "INBOX", &from(DAVE, "cm15 add dave two", "News", ago(4)), ago(4));
    one.deliver_with_flags(USER_ONE, "Sent", &sent_to("cm15 add to carol", "carol@carol.test", None, ago(3)), ago(3), &["\\Seen"]);

    let on_laptop = laptop.persona(A, MAIL_KEY_A);
    let on_desktop = desktop.persona(A, MAIL_KEY_A);
    let mut laptop_account = account_on(&on_laptop, &servers, &synced);
    laptop_account.sync().await;
    let letters = thread(synced.as_ref(), "Letters").await;
    let invoices = thread(synced.as_ref(), "Invoices").await;

    // On the laptop, she adds.
    let on_l = additions_over(synced.clone());
    let (carol_l, dave_l) = (contact(&on_laptop.store, CAROL.2), contact(&on_laptop.store, DAVE.2));
    on_l.set_favourite(&carol_l, true).await.expect("a favourite");
    on_l.set_nature(&carol_l, Nature::Person).await.expect("a nature");
    on_l.set_nature(&dave_l, Nature::Person).await.expect("a nature");
    on_l.set_nature(&dave_l, Nature::Organisation).await.expect("a nature, chosen again");
    on_l.file_contact(&carol_l, &letters).await.expect("a rule");
    on_l.file_message(&message(&on_laptop.store, "cm15 add dave one"), &invoices).await.expect("one message filed");
    on_l.link_document(&carol_l, "document-for-carol", Utc::now()).await.expect("a document linked");

    // Then a message arrives, and the desktop fetches it all for itself.
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm15 add carol later", "Hello", ago(0)), Utc::now());
    laptop_account.sync().await;
    account_on(&on_desktop, &servers, &synced).sync().await;

    let on_d = additions_over(synced.clone());
    let (carol_d, dave_d) = (contact(&on_desktop.store, CAROL.2), contact(&on_desktop.store, DAVE.2));
    let (mine_l, mine_d) = (read(&on_l).await, read(&on_d).await);
    assert!(mine_d.is_favourite(&carol_d), "the favourite made on the laptop is not found on the desktop");
    assert_eq!(mine_d.nature(&carol_d), Some(Nature::Person), "Carol's nature chosen on the laptop is not found on the desktop");
    assert_eq!(mine_d.nature(&dave_d), Some(Nature::Organisation), "Dave's nature, chosen again on the laptop, is not the later choice on the desktop");
    for (marker, want) in [
        ("cm15 add carol one", Some(letters.clone())),
        ("cm15 add carol later", Some(letters.clone())),
        ("cm15 add dave one", Some(invoices.clone())),
        ("cm15 add dave two", None),
    ] {
        assert_eq!(on_desktop.store.filed(&mine_d, &message(&on_desktop.store, marker)), want, "{marker}: the desktop does not file it as she chose on the laptop");
        assert_eq!(
            on_desktop.store.filed(&mine_d, &message(&on_desktop.store, marker)),
            on_laptop.store.filed(&mine_l, &message(&on_laptop.store, marker)),
            "{marker}: the two devices file it differently"
        );
    }
    let now = Utc::now();
    let (inbox_l, inbox_d) = (on_laptop.store.inbox(&mine_l, now), on_desktop.store.inbox(&mine_d, now));
    let shown = |i: &sovereign_comms::mail::Inbox| -> Vec<(String, u32, bool)> { i.entries.iter().map(|e| (e.address.clone(), e.acts, e.favourite)).collect() };
    assert_eq!(shown(&inbox_d), shown(&inbox_l), "the two devices order and count the inbox differently");
    assert_eq!(inbox_d.window_start, inbox_l.window_start, "the two devices' windows start differently");

    // On the desktop, she undoes; the laptop finds it undone.
    on_d.set_favourite(&carol_d, false).await.expect("no longer a favourite");
    on_d.unfile_contact(&carol_d).await.expect("the rule undone");
    on_d.unfile_message(&message(&on_desktop.store, "cm15 add dave one")).await.expect("the filing undone");
    let mine_l = read(&on_l).await;
    assert!(!mine_l.is_favourite(&carol_l), "the favourite taken back on the desktop is still a favourite on the laptop");
    for marker in ["cm15 add carol one", "cm15 add carol later", "cm15 add dave one"] {
        assert_eq!(on_laptop.store.filed(&mine_l, &message(&on_laptop.store, marker)), None, "{marker}: undone on the desktop, still filed on the laptop");
    }
}
