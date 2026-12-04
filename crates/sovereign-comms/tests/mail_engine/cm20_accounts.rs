//! **CM20 — Two accounts.**
//!
//! « The configuration holds a list of accounts, each with its own credential, cursors and folders,
//! under its persona. » (spec ch. 13, C-COMMS)
//!
//! With CM22 for the store this lot creates: « the accounts' configuration, which no longer holds an
//! address in clear in the shared directory (through v0.0.13 `comms.toml` held the address in clear,
//! read by any persona) ».
//!
//! **How the tests read it:**
//! - the configuration is the persona's list of accounts: each account's server and login (as
//!   `EmailAccountConfig` holds them), the provider's identifier its form names (CM24) and the
//!   password choice she made (CM21), never the password itself. Opened again, it holds the same
//!   list;
//! - « under its persona »: the other persona on the device opens a configuration of its own, which
//!   does not list hers, and adding to it changes nothing of hers;
//! - « no address in clear »: after she adds her accounts, no file under the device's data directory
//!   holds a login in clear (as written, in UTF-16, in hexadecimal or in base64);
//! - « each with its own credential, cursors and folders »: two accounts taken from the
//!   configuration each log in with the password kept for it (CM21), and only with it; each keeps a
//!   cursor of its own for a folder both name alike, under the same `UIDVALIDITY`; each message names
//!   its account and its account's folders; and each account's provider identifier, as the
//!   configuration holds it, decides that account's verdicts only.
//!
//! What builds the engine for each account from the configuration is the application's; here the
//! test does it, from the seams.
//!
//! **Not here:** the deletion rule of the accounts' configuration (CM22 asks each store to name one,
//! and the contract does not say what it is); the account form (the UI lot); the switch that turns
//! fetching on (CM23, a later lot).

use std::collections::BTreeSet;
use std::sync::Arc;

use sovereign_comms::channels::email::EmailChannel;
use sovereign_comms::gate::Server;
use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailCredentials, PasswordChoice, Sender};
use sovereign_db::mock::MockGraphDB;

use crate::cm21_password::files_holding;
use crate::gate_support::TestDir;
use crate::support::*;

const SECOND_USER: &str = "second.login@two.test";
const SECOND_PASSWORD: &str = "the-second-account-s-own-password";

fn config(host: &str, port: u16, user: &str, display: Option<&str>) -> sovereign_comms::EmailAccountConfig {
    sovereign_comms::EmailAccountConfig {
        imap_host: host.to_string(),
        imap_port: port,
        smtp_host: format!("smtp.{host}"),
        smtp_port: 587,
        username: user.to_string(),
        display_name: display.map(String::from),
    }
}

fn first() -> MailAccount {
    MailAccount {
        config: config(HOST_ONE, 993, USER_ONE, Some("The Person")),
        provider_identifier: Some(PROVIDER_ONE.to_string()),
        password: PasswordChoice::PerDevice,
    }
}

fn second() -> MailAccount {
    MailAccount { config: config(HOST_TWO, 1993, SECOND_USER, None), provider_identifier: None, password: PasswordChoice::AccountWide }
}

/// What the configuration says of an account, in a form the test compares.
fn shown(a: &MailAccount) -> (String, u16, String, u16, String, Option<String>, Option<String>, PasswordChoice) {
    (
        a.config.imap_host.clone(),
        a.config.imap_port,
        a.config.smtp_host.clone(),
        a.config.smtp_port,
        a.config.username.clone(),
        a.config.display_name.clone(),
        a.provider_identifier.clone(),
        a.password,
    )
}

fn listed(accounts: &MailAccounts) -> BTreeSet<String> {
    accounts.accounts().iter().map(|a| format!("{:?}", shown(a))).collect()
}

fn want(list: &[MailAccount]) -> BTreeSet<String> {
    list.iter().map(|a| format!("{:?}", shown(a))).collect()
}

#[test]
fn cm20_the_configuration_holds_a_list_of_accounts_kept_across_a_reopening() {
    guard_data_dir();
    let device = TestDir::new("cm20-list");
    {
        let accounts = MailAccounts::open(device.path(), A, MAIL_KEY_A).expect("the accounts' configuration opens");
        assert!(accounts.accounts().is_empty(), "a new configuration lists accounts");
        accounts.add(first()).expect("the first account is added");
        accounts.add(second()).expect("the second account is added");
        assert_eq!(listed(&accounts), want(&[first(), second()]), "the configuration does not list the two accounts as added");
    }
    let accounts = MailAccounts::open(device.path(), A, MAIL_KEY_A).expect("the accounts' configuration opens again");
    assert_eq!(listed(&accounts), want(&[first(), second()]), "the configuration opened again does not hold the two accounts as added");
    let ids: BTreeSet<_> = accounts.accounts().iter().map(|a| format!("{:?}", AccountId::of(&a.config))).collect();
    assert_eq!(ids.len(), 2, "two accounts of the configuration are one account");
}

#[test]
fn cm20_the_accounts_configuration_is_its_personas() {
    guard_data_dir();
    let device = TestDir::new("cm20-persona");
    let hers = MailAccounts::open(device.path(), A, MAIL_KEY_A).unwrap();
    hers.add(first()).unwrap();
    hers.add(second()).unwrap();

    let other = MailAccounts::open(device.path(), B, MAIL_KEY_B).expect("the other persona's configuration opens");
    assert!(other.accounts().is_empty(), "the other persona's configuration lists her accounts");
    let its_own = MailAccount {
        config: config("imap.elsewhere.test", 993, "decoy@elsewhere.test", None),
        provider_identifier: None,
        password: PasswordChoice::PerDevice,
    };
    other.add(its_own.clone()).unwrap();
    assert_eq!(listed(&other), want(&[its_own]), "the other persona's configuration does not hold its own account alone");

    let hers_again = MailAccounts::open(device.path(), A, MAIL_KEY_A).unwrap();
    assert_eq!(listed(&hers_again), want(&[first(), second()]), "the other persona's account reached her configuration, or hers changed");
}

#[test]
fn cm20_the_accounts_configuration_holds_no_address_in_clear() {
    guard_data_dir();
    let device = TestDir::new("cm20-clear");
    let accounts = MailAccounts::open(device.path(), A, MAIL_KEY_A).unwrap();
    accounts.add(first()).unwrap();
    accounts.add(second()).unwrap();
    drop(accounts);
    assert!(
        !crate::gate_support::all_files(device.path()).is_empty(),
        "the control: the configuration wrote nothing under the device's directory"
    );
    for login in [USER_ONE, SECOND_USER] {
        let files = files_holding(device.path(), login);
        assert!(files.is_empty(), "files under the device's directory hold the login {login:?} in clear: {files:?}");
    }
}

/// The engine for an account of the configuration, logging in with the password the device finds for
/// it, and naming the provider's identifier the configuration holds.
async fn engine_for(persona: &Persona, account: &MailAccount, credentials: &MailCredentials) -> Account {
    let id = AccountId::of(&account.config);
    let password = credentials.password(&id).await.expect("the device finds the account's password");
    let consent = persona
        .consents
        .add_account(Server { host: account.config.imap_host.clone(), port: account.config.imap_port })
        .expect("the account's consent is kept");
    let mut channel = EmailChannel::new(account.config.clone(), persona.db.clone(), password.as_str().to_string())
        .with_gate(persona.gate.clone(), persona.persona, consent)
        .with_mail_store(persona.store.clone());
    if let Some(p) = &account.provider_identifier {
        channel = channel.with_provider_identifier(p);
    }
    Account { id, channel }
}

fn passwords_sent(server: &crate::imap_server::ImapServer) -> Vec<(String, String)> {
    server
        .commands()
        .iter()
        .filter(|c| c.name == "LOGIN")
        .map(|c| {
            let at = |i: usize| c.args.get(i).and_then(|t| t.text()).unwrap_or("").to_string();
            (at(0), at(1))
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm20_two_accounts_from_the_configuration_each_sync_with_its_own_credential_cursors_and_folders() {
    let servers = Servers::start().await;
    servers.two.add_user(SECOND_USER, SECOND_PASSWORD);
    // The same INBOX name and UIDVALIDITY on both, and different highest UIDs.
    assert_eq!(servers.one.uid_validity(USER_ONE, "INBOX"), servers.two.uid_validity(SECOND_USER, "INBOX"));
    servers.one.set_uid_next(USER_ONE, "INBOX", 40);
    servers.two.set_uid_next(SECOND_USER, "INBOX", 7);
    // One sender the first provider verified writes to both accounts.
    let from_carol = |marker: &str| received(marker, "Carol <carol@carol.test>", &[&dmarc_pass("carol.test")], ago(2));
    servers.one.deliver(USER_ONE, "INBOX", &from_carol("cm20 to the first"), ago(2));
    servers.two.deliver(SECOND_USER, "INBOX", &from_carol("cm20 to the second"), ago(2));
    servers.two.deliver(SECOND_USER, "Archive", &mail("cm20 filed on the second", "cm20-filed@example.test", ago(3)), ago(3));

    let device = Device::new("cm20-two", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let vault = Arc::new(MockGraphDB::new());
    let configuration = MailAccounts::open(&device.base(), A, MAIL_KEY_A).unwrap();
    let credentials = MailCredentials::open(&device.base(), A, MAIL_KEY_A, vault).unwrap();
    let one = MailAccount {
        config: account_config(&servers.one, USER_ONE),
        provider_identifier: Some(PROVIDER_ONE.to_string()),
        password: PasswordChoice::PerDevice,
    };
    let two = MailAccount { config: account_config(&servers.two, SECOND_USER), provider_identifier: None, password: PasswordChoice::AccountWide };
    for (a, p) in [(&one, PASSWORD), (&two, SECOND_PASSWORD)] {
        credentials.keep(&AccountId::of(&a.config), p, a.password).await.unwrap();
        configuration.add(a.clone()).unwrap();
    }

    let listed = configuration.accounts();
    assert_eq!(listed.len(), 2, "precondition: the configuration lists the two accounts");
    let mut ids = Vec::new();
    for a in &listed {
        let mut engine = engine_for(&persona, a, &credentials).await;
        if let Err(e) = engine.try_sync().await {
            panic!("an account of the configuration did not sync with its own credential ({}): {e}", a.config.username);
        }
        ids.push(engine.id);
    }
    let id_one = AccountId::of(&one.config);
    let id_two = AccountId::of(&two.config);

    // Its own credential, and only it.
    assert_eq!(passwords_sent(&servers.one), vec![(USER_ONE.to_string(), PASSWORD.to_string())], "the first account did not log in with its own password alone");
    assert_eq!(
        passwords_sent(&servers.two),
        vec![(SECOND_USER.to_string(), SECOND_PASSWORD.to_string())],
        "the second account did not log in with its own password alone"
    );

    // Its own cursors.
    let c_one = persona.store.cursor(&id_one, "INBOX").expect("the first account's INBOX cursor");
    let c_two = persona.store.cursor(&id_two, "INBOX").expect("the second account's INBOX cursor");
    assert_eq!(c_one.last_uid, 40, "the first account's cursor is not its own");
    assert_eq!(c_two.last_uid, 7, "the second account's cursor is not its own");
    assert!(persona.store.cursor(&id_one, "Archive").is_some() && persona.store.cursor(&id_two, "Archive").is_some());

    // Its own folders.
    let to_first = the_stored(&persona.store, "cm20 to the first");
    let to_second = the_stored(&persona.store, "cm20 to the second");
    let filed = the_stored(&persona.store, "cm20 filed on the second");
    assert_eq!((to_first.account.clone(), to_first.folders.clone()), (id_one.clone(), BTreeSet::from(["INBOX".to_string()])));
    assert_eq!((to_second.account.clone(), to_second.folders.clone()), (id_two.clone(), BTreeSet::from(["INBOX".to_string()])));
    assert_eq!((filed.account.clone(), filed.folders.clone()), (id_two.clone(), BTreeSet::from(["Archive".to_string()])));

    // Its own provider identifier, as the configuration holds it.
    assert!(matches!(to_first.sender, Sender::Contact(_)), "the first account's provider identifier, from the configuration, did not verify its sender");
    assert!(
        matches!(to_second.sender, Sender::NotVerified { .. }),
        "the second account, whose configuration names no provider, verified a sender by the first account's identifier"
    );
}
