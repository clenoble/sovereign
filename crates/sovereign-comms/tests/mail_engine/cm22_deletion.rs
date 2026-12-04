//! **CM22 — Deleting an account on a device**, for the stores lot L3 creates and the mail store.
//!
//! « Deleting an account on a device removes, on that device, what its fetch derived and what is
//! that device's own:
//! - its entry in the accounts' configuration, and its per-device password (CM21);
//! - its messages, their originals, its folders' cursors and the local hides of those messages;
//! - the contact stubs and conversations that only its messages name; one another account's message
//!   still names stays. » (spec ch. 13, C-COMMS, as of v2.0.196)
//!
//! **How the tests read it:** each store deletes its own part, by its own seam
//! (`MailAccounts::remove`, `MailCredentials::forget_on_device`, `MailStore::delete_account`); the
//! test calls the three, as the account form will. Then:
//! - the configuration no longer lists the account; the device finds no per-device password for it;
//!   the other account's entry and password stay;
//! - no stored message names the account; every file that appeared under the device's directory when
//!   its mail was fetched (the other account fetched first: one per message, its original, and
//!   anything kept for it alone) is gone; its cursors are gone; the other account's messages and cursors
//!   stay;
//! - a hide of one of its messages is gone: the account added again and fetched again shows that
//!   message, not hidden (a first sync, its cursors gone);
//! - a contact stub only its messages named is gone; one the other account's message names stays; a
//!   conversation only its messages were in is gone; one the other account's message is in stays,
//!   holding that message alone.
//!
//! **Its account-wide password** (v2.0.199): « Its account-wide password (CM21) is removed on every
//! device of the persona: a secret she removes is removed. A device that still has the account keeps it
//! and its mail, and says, in Sovereign's own words, that the password is no longer kept and asks for
//! it again; it does not fail a fetch in silence. Decided by the project owner (2026-11-27). » The
//! account-wide part is removed by its own seam, `MailCredentials::forget_everywhere`, since it
//! touches the store that travels and `forget_on_device` does not. On the other device (the store
//! that travels shared between the two): the password is not found; the account's entry and its mail
//! stay; another account's per-device password there stays.
//!
//! **Not here:** the words the other device says, and its asking for the password again (the UI lot);
//! « it does not fail a fetch in silence » at the engine (no seam reports « no password kept » yet:
//! the application asks `password` before it builds the engine); the person's additions,
//! which stay until the persona goes, are not built yet (CM12, CM17, CM18); deleting the persona,
//! which is the application's; the sweep's review queue (lot L2's store).

use std::collections::{BTreeSet, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailCredentials, PasswordChoice};
use sovereign_db::mock::MockGraphDB;

use crate::cm16_threads::{conversation_of, hers, partition, threaded, CAROL, CAROL_DOMAIN};
use crate::gate_support::all_files;
use crate::support::*;

const DAN: &str = "Dan <dan@dan.test>";

fn paths(base: &std::path::Path) -> BTreeSet<PathBuf> {
    all_files(base).into_iter().map(|(p, _)| p).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm22_deleting_an_account_on_a_device_removes_what_its_fetch_derived_and_what_is_that_devices_own() {
    let servers = Servers::start().await;
    let (one, two) = (&servers.one, &servers.two);
    let r = "cm22-carol-root@carol.test";
    // Carol writes to the first account; her reply from the second account answers it: one
    // conversation, named by both accounts' messages. Carol also writes to the second account.
    one.deliver(USER_ONE, "INBOX", &threaded("cm22 carol root", CAROL, CAROL_DOMAIN, r, None, &[], "Dinner", ago(6)), ago(6));
    two.deliver(USER_TWO, "Sent", &hers("cm22 from two", "cm22-mine@two.test", Some(r), &[r], ago(5)), ago(5));
    two.deliver(USER_TWO, "INBOX", &threaded("cm22 carol to two", CAROL, CAROL_DOMAIN, "cm22-carol-two@carol.test", None, &[], "Hello", ago(5)), ago(5));
    // Dan writes to the first account only: his stub and his conversation are named by it alone.
    let d = "cm22-dan-root@dan.test";
    one.deliver(USER_ONE, "INBOX", &threaded("cm22 dan root", DAN, "dan.test", d, None, &[], "Bike", ago(4)), ago(4));
    one.deliver(USER_ONE, "Archive", &threaded("cm22 dan reply", DAN, "dan.test", "cm22-dan-reply@dan.test", Some(d), &[d], "Re: Bike", ago(3)), ago(3));

    let device = Device::new("cm22-delete", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let store = &persona.store;
    let vault = Arc::new(MockGraphDB::new());
    let configuration = MailAccounts::open(&device.base(), A, MAIL_KEY_A).unwrap();
    let credentials = MailCredentials::open(&device.base(), A, MAIL_KEY_A, vault.clone()).unwrap();
    let id_one = AccountId::of(&account_config(one, USER_ONE));
    let id_two = AccountId::of(&account_config(two, USER_TWO));
    for (server, user, id) in [(one, USER_ONE, &id_one), (two, USER_TWO, &id_two)] {
        configuration
            .add(MailAccount { config: account_config(server, user), provider_identifier: Some(PROVIDER_ONE.into()), password: PasswordChoice::PerDevice })
            .unwrap();
        credentials.keep(id, PASSWORD, PasswordChoice::PerDevice).await.unwrap();
    }

    persona.account_verified_by(two, USER_TWO, PROVIDER_ONE).sync().await;
    let before_one = paths(&device.base());
    let mut first = persona.account_verified_by(one, USER_ONE, PROVIDER_ONE);
    first.sync().await;
    let of_one: BTreeSet<PathBuf> = paths(&device.base()).difference(&before_one).cloned().collect();
    assert!(of_one.len() >= 3, "precondition: the first account's fetch wrote a file per message ({} new files)", of_one.len());
    assert_eq!(store.contacts().len(), 2, "precondition: two contact stubs, Carol's and Dan's");
    assert_eq!(conversation_of(store, "cm22 carol root").1.len(), 2, "precondition: the conversation spans both accounts");
    let hidden = the_stored(store, "cm22 dan reply");
    store.hide(&hidden.identity).expect("she hides one of the first account's messages");
    let cursor_two = store.cursor(&id_two, "INBOX").expect("precondition: the second account's cursor");
    let carol_to_two = the_stored(store, "cm22 carol to two").identity;
    let from_two = the_stored(store, "cm22 from two").identity;

    // She deletes the first account on this device.
    configuration.remove(&id_one).expect("the account's entry is removed");
    credentials.forget_on_device(&id_one).expect("its per-device password is removed");
    store.delete_account(&id_one).expect("what its fetch derived is removed");

    // Its entry and its per-device password; the other account's stay.
    let listed: Vec<AccountId> = configuration.accounts().iter().map(|a| AccountId::of(&a.config)).collect();
    assert_eq!(listed, vec![id_two.clone()], "the configuration still lists the deleted account, or lost the other");
    let reopened = MailAccounts::open(&device.base(), A, MAIL_KEY_A).unwrap();
    assert_eq!(reopened.accounts().len(), 1, "the deleted account's entry came back when the configuration was opened again");
    assert!(credentials.password(&id_one).await.is_none(), "the deleted account's per-device password is still found");
    assert_eq!(credentials.password(&id_two).await.map(|p| p.as_str().to_string()).as_deref(), Some(PASSWORD), "the other account's password went");

    // Its messages, their originals, its cursors; the other account's stay.
    assert!(store.messages().iter().all(|m| m.account != id_one), "a message of the deleted account is still stored");
    let left: HashSet<_> = store.messages().into_iter().map(|m| m.identity).collect();
    assert_eq!(left, HashSet::from([carol_to_two.clone(), from_two.clone()]), "the other account's messages did not all stay");
    let now = paths(&device.base());
    // The other account was fetched first, so every file that appeared at this account's fetch is
    // what its fetch derived (its originals, and anything kept for it alone).
    let originals_left: Vec<_> = of_one.iter().filter(|p| now.contains(*p)).collect();
    assert!(originals_left.is_empty(), "files written when the deleted account's mail was fetched are still on the device: {originals_left:?}");
    assert_eq!(store.cursor(&id_one, "INBOX"), None, "the deleted account's cursor is kept");
    assert_eq!(store.cursor(&id_one, "Archive"), None, "the deleted account's cursor is kept");
    assert_eq!(store.cursor(&id_two, "INBOX"), Some(cursor_two), "the other account's cursor changed");

    // Stubs and conversations: what only its messages named goes; what another account's names stays.
    let stubs: Vec<_> = store.contacts().into_iter().map(|c| c.address).collect();
    assert_eq!(stubs, vec!["carol@carol.test".to_string()], "Dan's stub, named by the deleted account alone, stayed, or Carol's went");
    let conversations = partition(store);
    assert_eq!(conversations.len(), 2, "conversations of the deleted account alone stayed, or one of the other's went");
    assert_eq!(
        conversation_of(store, "cm22 from two").1,
        HashSet::from([from_two]),
        "the conversation another account's message names did not stay, holding that message alone"
    );

    // Its local hides: added again and fetched again, the message she hid is shown.
    let mut again = persona.account_verified_by(one, USER_ONE, PROVIDER_ONE);
    again.sync().await;
    let back = the_stored(store, "cm22 dan reply");
    assert!(!back.hidden, "a hide of the deleted account's message outlived the account");
    let _ = first;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm22_deleting_an_account_removes_its_account_wide_password_on_every_device() {
    let servers = Servers::start().await;
    servers.one.deliver(USER_ONE, "INBOX", &mail("cm22 wide mail", "cm22-wide@example.test", ago(2)), ago(2));
    // The store device sync carries, given to both devices.
    let synced = Arc::new(MockGraphDB::new());
    let laptop = Device::new("cm22-wide-laptop", &servers);
    let desktop = Device::new("cm22-wide-desktop", &servers);
    let wide = MailAccount { config: account_config(&servers.one, USER_ONE), provider_identifier: None, password: PasswordChoice::AccountWide };
    let local = MailAccount { config: account_config(&servers.two, USER_TWO), provider_identifier: None, password: PasswordChoice::PerDevice };
    let id_wide = AccountId::of(&wide.config);
    let id_local = AccountId::of(&local.config);

    // The laptop keeps the first account's password account-wide.
    let on_laptop = laptop.persona(A, MAIL_KEY_A);
    let laptop_accounts = MailAccounts::open(&laptop.base(), A, MAIL_KEY_A).unwrap();
    let laptop_creds = MailCredentials::open(&laptop.base(), A, MAIL_KEY_A, synced.clone()).unwrap();
    laptop_accounts.add(wide.clone()).unwrap();
    laptop_creds.keep(&id_wide, PASSWORD, PasswordChoice::AccountWide).await.unwrap();

    // The desktop has the same account, finds its password through the store that travels and
    // fetches its mail; it has a second account of its own, with an app password for itself.
    let on_desktop = desktop.persona(A, MAIL_KEY_A);
    let desktop_accounts = MailAccounts::open(&desktop.base(), A, MAIL_KEY_A).unwrap();
    let desktop_creds = MailCredentials::open(&desktop.base(), A, MAIL_KEY_A, synced.clone()).unwrap();
    desktop_accounts.add(wide.clone()).unwrap();
    desktop_accounts.add(local.clone()).unwrap();
    desktop_creds.keep(&id_local, PASSWORD, PasswordChoice::PerDevice).await.unwrap();
    assert_eq!(
        desktop_creds.password(&id_wide).await.map(|p| p.as_str().to_string()).as_deref(),
        Some(PASSWORD),
        "precondition: the account-wide password reached the desktop"
    );
    on_desktop.account(&servers.one, USER_ONE).sync().await;
    assert_eq!(stored_with(&on_desktop.store, "cm22 wide mail").len(), 1, "precondition: the desktop fetched the account's mail");

    // She deletes the account on the laptop.
    laptop_accounts.remove(&id_wide).unwrap();
    laptop_creds.forget_on_device(&id_wide).unwrap();
    laptop_creds.forget_everywhere(&id_wide).await.expect("its account-wide password is removed");
    on_laptop.store.delete_account(&id_wide).unwrap();

    // On the desktop: the password is no longer found; the account and its mail stay; the other
    // account's app password stays.
    let desktop_creds = MailCredentials::open(&desktop.base(), A, MAIL_KEY_A, synced.clone()).unwrap();
    assert!(
        desktop_creds.password(&id_wide).await.is_none(),
        "the account-wide password of an account she deleted is still found on another device"
    );
    let listed: BTreeSet<String> = desktop_accounts.accounts().iter().map(|a| format!("{:?}", AccountId::of(&a.config))).collect();
    assert!(listed.contains(&format!("{id_wide:?}")), "the other device lost the account's entry");
    assert_eq!(stored_with(&on_desktop.store, "cm22 wide mail").len(), 1, "the other device lost the account's mail");
    assert_eq!(
        desktop_creds.password(&id_local).await.map(|p| p.as_str().to_string()).as_deref(),
        Some(PASSWORD),
        "the other device's app password for another account went"
    );
}
