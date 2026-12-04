//! **CM15 — What the person adds travels; what the server holds does not.** Its convergence.
//!
//! « Favourites, a contact's nature, the filing choices and the promotions are the person's additions.
//! They travel by device sync, keyed by a message's identity (CM7) or a contact's (CM14), never by a
//! local record id. Messages, conversations and contact stubs derived from a fetch are not synced:
//! each device derives them from its own fetch. **Its test is a behaviour:** two devices fetch the
//! same new mail and end with one contact and one conversation each. Through v0.0.13 contacts and
//! conversations were created at fetch with local ids and synced, so two fetching devices would have
//! made one correspondent into two contacts. » (spec ch. 13, C-COMMS)
//!
//! **How device sync is stood for:** both devices are given one graph store, the persona's database
//! that device sync carries between them (ch. 05). Whatever a fetch writes there is what travels. So
//! the behaviour is held twice: each device's own store ends with one contact and one conversation,
//! and the store the two devices share holds at most one contact and at most one conversation of the
//! correspondent, whatever either fetch wrote there.
//!
//! **The fetches differ on purpose:** one device syncs as the mail arrives (a reply first, then the
//! message it answers and her own reply), the other once, at the end; one of them syncs again after
//! its store is opened again. The end is the same: one contact, one conversation.
//!
//! **Not here (the lots that build them):** the person's additions travelling, keyed by a message's
//! or a contact's identity (favourites, CM18; a contact's nature, CM14 and P3; filing, CM17;
//! promotions, CM12).

use std::collections::HashSet;
use std::sync::Arc;

use sovereign_comms::channels::email::EmailChannel;
use sovereign_comms::gate::Server;
use sovereign_comms::mail::{AccountId, MailStore, MessageIdentity};
use sovereign_db::mock::MockGraphDB;
use sovereign_db::GraphDB;

use crate::cm16_threads::{conversation_of, hers, partition, threaded, CAROL, CAROL_DOMAIN};
use crate::support::*;

/// Her account on the first server, built on `persona`'s device with `synced` as the graph store
/// device sync carries.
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

fn ends_with_one_contact_and_one_conversation(store: &MailStore, device: &str) -> HashSet<MessageIdentity> {
    let contacts = store.contacts();
    assert_eq!(contacts.len(), 1, "the {device} ends with {} contacts for one correspondent, not one", contacts.len());
    assert_eq!(contacts[0].address, "carol@carol.test", "the {device}'s one contact is not the correspondent's");
    let conversations = partition(store);
    assert_eq!(conversations.len(), 1, "the {device} ends with {} conversations for one exchange, not one", conversations.len());
    let (_, members) = conversation_of(store, "cm15 root");
    assert_eq!(members.len(), 3, "the {device}'s one conversation does not hold the three messages");
    members
}

async fn the_shared_store_holds_at_most_one_of_each(synced: &Arc<MockGraphDB>) {
    let contacts = synced.list_contacts_including_deleted().await.expect("the shared store lists its contacts");
    assert!(
        contacts.len() <= 1,
        "the store device sync carries holds {} contacts for one correspondent after two devices fetched",
        contacts.len()
    );
    let conversations = synced.list_conversations_including_deleted().await.expect("the shared store lists its conversations");
    assert!(
        conversations.len() <= 1,
        "the store device sync carries holds {} conversations for one exchange after two devices fetched",
        conversations.len()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm15_two_devices_fetching_the_same_new_mail_end_with_one_contact_and_one_conversation_each() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let root = "cm15-root@carol.test";
    let mine = "cm15-mine@one.test";
    let synced = Arc::new(MockGraphDB::new());
    let laptop = Device::new("cm15-laptop", &servers);
    let desktop = Device::new("cm15-desktop", &servers);
    let on_laptop = laptop.persona(A, MAIL_KEY_A);
    let on_desktop = desktop.persona(A, MAIL_KEY_A);

    // Carol's second message arrives first; the laptop syncs as it arrives.
    one.deliver(
        USER_ONE,
        "INBOX",
        &threaded("cm15 again", CAROL, CAROL_DOMAIN, "cm15-again@carol.test", Some(mine), &[root, mine], "Re: Meeting", ago(2)),
        ago(2),
    );
    let mut laptop_account = account_on(&on_laptop, &servers, &synced);
    laptop_account.sync().await;

    // Then the message it answers, and her own reply, held in the Sent folder.
    one.deliver(USER_ONE, "INBOX", &threaded("cm15 root", CAROL, CAROL_DOMAIN, root, None, &[], "Meeting", ago(4)), ago(1));
    one.deliver(USER_ONE, "Sent", &hers("cm15 mine", mine, Some(root), &[root], ago(3)), ago(1));
    laptop_account.sync().await;

    // The desktop syncs once, at the end.
    account_on(&on_desktop, &servers, &synced).sync().await;

    let on_l = ends_with_one_contact_and_one_conversation(&on_laptop.store, "laptop");
    let on_d = ends_with_one_contact_and_one_conversation(&on_desktop.store, "desktop");
    assert_eq!(on_l, on_d, "the two devices' conversations do not hold the same messages");
    the_shared_store_holds_at_most_one_of_each(&synced).await;

    // The desktop's store opened again, and a sync after it: still one of each.
    drop(on_desktop);
    let reopened = desktop.persona(A, MAIL_KEY_A);
    account_on(&reopened, &servers, &synced).sync().await;
    ends_with_one_contact_and_one_conversation(&reopened.store, "desktop, its store opened again");
    the_shared_store_holds_at_most_one_of_each(&synced).await;
}
