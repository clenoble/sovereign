//! **CM7 — A message's identity is computed from what it is, never chosen by its sender.**
//!
//! « A message is identified by a keyed hash of its raw bytes as fetched, within its account, under
//! a key of the persona that her devices share. A plain hash would be the same in every persona and
//! for anyone who holds the mail, and would link two personas' stores. The Message-ID, which the
//! sender chooses, decides nothing: not identity, not deduplication, not filing. One message found
//! in several folders […] is stored once, with the folders it is in. […] Two devices compute the
//! same identity for the same message […]. One message received on both accounts is two messages,
//! each shown with its account named (the project owner, 2026-11-26). »
//!
//! Not here: « that the two providers return the same bytes for one message in two folders is held
//! by a test on samples of both ». It needs the person's real mail, and her permission first.
//! Filing into threads (CM17) is not built yet: here « not filing » is held for folders only.

use std::collections::BTreeSet;

use sha2::{Digest, Sha256};
use sovereign_comms::mail::AccountId;
use sovereign_comms::EmailAccountConfig;

use crate::support::*;

/// Three messages in INBOX within the month, and the same bytes as one of them in Archive.
fn a_month_of_mail(servers: &Servers) {
    let one = &servers.one;
    one.deliver(USER_ONE, "INBOX", &mail("cm7 first", "cm7-first@example.test", ago(12)), ago(12));
    one.deliver(USER_ONE, "INBOX", &mail("cm7 second", "cm7-second@example.test", ago(7)), ago(7));
    let third = mail("cm7 third", "cm7-third@example.test", ago(3));
    one.deliver(USER_ONE, "INBOX", &third, ago(3));
    one.deliver(USER_ONE, "Archive", &third, ago(3));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm7_two_devices_of_one_persona_compute_the_same_identity() {
    let servers = Servers::start().await;
    a_month_of_mail(&servers);
    let laptop = Device::new("cm7-laptop", &servers);
    let desktop = Device::new("cm7-desktop", &servers);
    let on_laptop = laptop.persona(A, MAIL_KEY_A);
    let on_desktop = desktop.persona(A, MAIL_KEY_A);
    on_laptop.account(&servers.one, USER_ONE).sync().await;
    on_desktop.account(&servers.one, USER_ONE).sync().await;

    let l = identities_by_original(&on_laptop.store);
    let d = identities_by_original(&on_desktop.store);
    assert_eq!(l.len(), 3, "the laptop did not store the month's three messages");
    assert_eq!(l, d, "two devices of one persona computed different identities for the same messages");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm7_another_persona_computes_another_identity() {
    let servers = Servers::start().await;
    a_month_of_mail(&servers);
    let device = Device::new("cm7-personas", &servers);
    let pa = device.persona(A, MAIL_KEY_A);
    let pb = device.persona(B, MAIL_KEY_B);
    pa.account(&servers.one, USER_ONE).sync().await;
    pb.account(&servers.one, USER_ONE).sync().await;

    let a = identities_by_original(&pa.store);
    let b = identities_by_original(&pb.store);
    assert_eq!(a.len(), 3);
    assert_eq!(b.len(), 3, "persona B did not store the month's three messages");
    for (orig, id_a) in &a {
        let id_b = b.get(orig).expect("the same message in persona B's store");
        assert_ne!(id_a, id_b, "two personas computed the same identity for one message: it would link their stores");
    }
    let ids_a: BTreeSet<_> = a.values().collect();
    assert!(b.values().all(|id| !ids_a.contains(id)), "an identity of persona B's is one of persona A's");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm7_anyone_without_the_persona_key_computes_another_identity() {
    // The same kind of persona, on another device, under a key that is not hers: someone else who
    // holds the same mail.
    let servers = Servers::start().await;
    a_month_of_mail(&servers);
    let hers = Device::new("cm7-hers", &servers);
    let theirs = Device::new("cm7-theirs", &servers);
    let her = hers.persona(A, MAIL_KEY_A);
    let them = theirs.persona(A, OTHER_KEY);
    her.account(&servers.one, USER_ONE).sync().await;
    them.account(&servers.one, USER_ONE).sync().await;

    let h = identities_by_original(&her.store);
    let t = identities_by_original(&them.store);
    assert_eq!(h.len(), 3);
    assert_eq!(t.len(), 3);
    for (orig, id) in &h {
        assert_ne!(Some(id), t.get(orig), "an identity is the same without the persona's key: it is not keyed by it");
    }
}

fn hex(b: &[u8], upper: bool) -> String {
    b.iter().map(|x| if upper { format!("{x:02X}") } else { format!("{x:02x}") }).collect()
}

fn holds(hay: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && hay.len() >= needle.len() && hay.windows(needle.len()).any(|w| w == needle)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm7_the_identity_is_not_a_plain_hash_nor_the_message_id() {
    let servers = Servers::start().await;
    a_month_of_mail(&servers);
    let device = Device::new("cm7-plain", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account(&servers.one, USER_ONE).sync().await;
    let stored = persona.store.messages();
    assert_eq!(stored.len(), 3);
    for m in stored {
        let id = m.identity.as_bytes();
        assert!(!id.is_empty(), "an empty identity");
        let raw = original(&persona.store, &m);
        let plain = Sha256::digest(&raw);
        for form in [plain.to_vec(), hex(&plain, false).into_bytes(), hex(&plain, true).into_bytes()] {
            assert!(!holds(id, &form), "the identity holds a plain SHA-256 of the message's bytes");
        }
        let mid = String::from_utf8_lossy(&raw)
            .lines()
            .find_map(|l| l.strip_prefix("Message-ID: ").map(|v| v.trim().to_string()))
            .expect("the test's mails carry a Message-ID");
        let bare = mid.trim_start_matches('<').trim_end_matches('>').to_string();
        assert!(!holds(id, mid.as_bytes()) && !holds(id, bare.as_bytes()), "the identity holds the Message-ID");
        for v in [&mid, &bare] {
            let h = Sha256::digest(v.as_bytes());
            for form in [h.to_vec(), hex(&h, false).into_bytes(), hex(&h, true).into_bytes()] {
                assert!(!holds(id, &form), "the identity is a hash of the Message-ID");
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm7_two_messages_sharing_a_message_id_are_two_messages() {
    let servers = Servers::start().await;
    let one = &servers.one;
    one.deliver(USER_ONE, "INBOX", &mail("cm7 the genuine one", "shared@example.test", ago(5)), ago(5));
    let device = Device::new("cm7-shared-id", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);
    account.sync().await;

    // Later, another sender reuses that Message-ID, in INBOX and in Archive.
    one.deliver(USER_ONE, "INBOX", &mail("cm7 the impostor", "shared@example.test", ago(0)), ago(0));
    one.deliver(USER_ONE, "Archive", &mail("cm7 the archived one", "shared@example.test", ago(0)), ago(0));
    account.sync().await;

    let genuine = the_stored(&persona.store, "cm7 the genuine one");
    let impostor = the_stored(&persona.store, "cm7 the impostor");
    let archived = the_stored(&persona.store, "cm7 the archived one");
    assert_ne!(genuine.identity, impostor.identity, "two messages sharing a Message-ID have one identity");
    assert_ne!(genuine.identity, archived.identity);
    assert_ne!(impostor.identity, archived.identity);
    // Nor does the Message-ID file one where another is.
    assert_eq!(genuine.folders, BTreeSet::from(["INBOX".to_string()]), "the genuine message's folders");
    assert_eq!(impostor.folders, BTreeSet::from(["INBOX".to_string()]), "the impostor's folders");
    assert_eq!(archived.folders, BTreeSet::from(["Archive".to_string()]), "the archived message's folders");
    assert_eq!(persona.store.messages().len(), 3);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm7_one_message_in_several_folders_is_stored_once_with_its_folders() {
    let servers = Servers::start().await;
    let one = &servers.one;
    one.add_mailbox(USER_ONE, "Work", None, 6000);
    // The same bytes under three labels, as Gmail shows one message.
    let labelled = mail("cm7 under three labels", "cm7-labels@example.test", ago(4));
    for f in ["INBOX", "Archive", "Work"] {
        one.deliver(USER_ONE, f, &labelled, ago(4));
    }
    let device = Device::new("cm7-folders", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);
    account.sync().await;
    let m = the_stored(&persona.store, "cm7 under three labels");
    assert_eq!(
        m.folders,
        BTreeSet::from(["INBOX".to_string(), "Archive".to_string(), "Work".to_string()]),
        "the message is not stored with the folders it is in"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm7_a_message_found_later_in_another_folder_stays_one_message() {
    let servers = Servers::start().await;
    let one = &servers.one;
    one.add_mailbox(USER_ONE, "Work", None, 6000);
    let m = mail("cm7 labelled later", "cm7-later@example.test", ago(4));
    one.deliver(USER_ONE, "INBOX", &m, ago(4));
    let device = Device::new("cm7-later-folder", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);
    account.sync().await;
    let first = the_stored(&persona.store, "cm7 labelled later");

    one.deliver(USER_ONE, "Work", &m, ago(4));
    account.sync().await;
    let now = the_stored(&persona.store, "cm7 labelled later");
    assert_eq!(now.identity, first.identity, "the message changed identity when found in another folder");
    assert_eq!(now.folders, BTreeSet::from(["INBOX".to_string(), "Work".to_string()]));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm7_one_message_received_on_both_accounts_is_two_messages() {
    let servers = Servers::start().await;
    let both = mail("cm7 to both accounts", "cm7-both@example.test", ago(2));
    servers.one.deliver(USER_ONE, "INBOX", &both, ago(2));
    servers.two.deliver(USER_TWO, "INBOX", &both, ago(2));
    let device = Device::new("cm7-accounts", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut one = persona.account(&servers.one, USER_ONE);
    let mut two = persona.account(&servers.two, USER_TWO);
    one.sync().await;
    two.sync().await;

    let found = stored_with(&persona.store, "cm7 to both accounts");
    assert_eq!(found.len(), 2, "one message received on both accounts is not two messages");
    let accounts: Vec<_> = found.iter().map(|m| m.account.clone()).collect();
    assert!(
        accounts.contains(&one.id) && accounts.contains(&two.id),
        "the two messages do not each name their account: {accounts:?}"
    );
    assert_ne!(found[0].identity, found[1].identity, "the two accounts' messages have one identity");
}

// ---------------------------------------------------------------------------------------------
// What an account is (v2.0.182): « An account is its IMAP server's name, in the one form the gate
// reads it (ch. 02, LG4), and its login in lower case, nothing else folded (dots and a `+` suffix
// stay as written): not its display name, its port, or anything about sending. » (v2.0.184; unlike
// a contact's address, CM14, a login's case is folded.) LG4's one form: in lower case, without a
// final dot.
// ---------------------------------------------------------------------------------------------

#[test]
fn cm7_an_account_is_its_imap_server_and_its_login() {
    // No server is reached: the configurations only name the account.
    let base = EmailAccountConfig {
        imap_host: HOST_ONE.to_string(),
        imap_port: 993,
        smtp_host: HOST_ONE.to_string(),
        smtp_port: 465,
        username: USER_ONE.to_string(),
        display_name: None,
    };
    let id = AccountId::of(&base);
    let with = |f: &dyn Fn(&mut EmailAccountConfig)| {
        let mut c = base.clone();
        f(&mut c);
        c
    };

    let same: Vec<(&str, EmailAccountConfig)> = vec![
        ("a display name", with(&|c| c.display_name = Some("A Person at home".into()))),
        ("another IMAP port", with(&|c| c.imap_port = 1993)),
        ("another sending server", with(&|c| c.smtp_host = "smtp.elsewhere.test".into())),
        ("another sending port", with(&|c| c.smtp_port = 587)),
        ("the IMAP host in capitals", with(&|c| c.imap_host = "IMAP.ONE.TEST".into())),
        ("the IMAP host with a final dot", with(&|c| c.imap_host = "imap.one.test.".into())),
        ("the IMAP host in mixed case with a final dot", with(&|c| c.imap_host = "Imap.One.Test.".into())),
        ("the login's domain in capitals", with(&|c| c.username = "person@ONE.TEST".into())),
        ("the login's local part in another case", with(&|c| c.username = "Person@one.test".into())),
        ("the whole login in capitals", with(&|c| c.username = "PERSON@ONE.TEST".into())),
    ];
    for (what, c) in &same {
        assert_eq!(AccountId::of(c), id, "{what} names another account; it is the same account");
    }

    let other: Vec<(&str, EmailAccountConfig)> = vec![
        ("another IMAP host", with(&|c| c.imap_host = HOST_TWO.into())),
        ("another login", with(&|c| c.username = USER_TWO.into())),
        ("a dot in the login's local part", with(&|c| c.username = "per.son@one.test".into())),
        ("a + suffix in the login's local part", with(&|c| c.username = "person+mail@one.test".into())),
    ];
    for (what, c) in &other {
        assert_ne!(AccountId::of(c), id, "{what} names the same account; it is another");
    }

    // A login that is not an address is folded to lower case whole.
    let bare = with(&|c| c.username = "person".into());
    assert_eq!(
        AccountId::of(&with(&|c| c.username = "PERSON".into())),
        AccountId::of(&bare),
        "a login that is not an address, in capitals, names another account"
    );
    assert_ne!(AccountId::of(&with(&|c| c.username = "per.son".into())), AccountId::of(&bare));
    assert_ne!(AccountId::of(&bare), id, "a login without its domain names the same account");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm7_one_account_written_differently_stores_one_message_under_one_identity() {
    // Through the engine: the same account added with a display name, another sending server and
    // port, or reached on another IMAP port. (The host in capitals or with a final dot is held
    // above, by the account's name only: reaching the server under that name is the gate's.)
    let servers = Servers::start().await;
    let one = &servers.one;
    one.deliver(USER_ONE, "INBOX", &mail("cm7 one account", "cm7-one-account@example.test", ago(3)), ago(3));
    let second_port = one.another_port().await;
    let base = account_config(one, USER_ONE);
    let variants: Vec<(&str, EmailAccountConfig)> = vec![
        ("as first added", base.clone()),
        (
            "with a display name and another sending server",
            EmailAccountConfig {
                display_name: Some("A Person at home".into()),
                smtp_host: "smtp.elsewhere.test".into(),
                smtp_port: 587,
                ..base.clone()
            },
        ),
        ("on another IMAP port", EmailAccountConfig { imap_port: second_port, ..base.clone() }),
        ("with its login typed in another case", EmailAccountConfig { username: "Person@One.Test".into(), ..base.clone() }),
    ];

    // One store: each written form syncs in turn, and the message is stored once, in that account.
    let device = Device::new("cm7-one-account", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    for (what, c) in &variants {
        let mut acc = persona.account_from(c.clone());
        if let Err(e) = acc.try_sync().await {
            panic!("the account {what}: {e}");
        }
        let found = stored_with(&persona.store, "cm7 one account");
        assert_eq!(found.len(), 1, "after the account {what} synced, the message is stored {} times", found.len());
        assert_eq!(found[0].account, AccountId::of(&base), "the account {what} is stored as another account");
    }

    // Each written form on a device of its own: one identity.
    let mut identities = Vec::new();
    for (k, (what, c)) in variants.iter().enumerate() {
        let device = Device::new(&format!("cm7-one-account-{k}"), &servers);
        let persona = device.persona(A, MAIL_KEY_A);
        let mut acc = persona.account_from(c.clone());
        if let Err(e) = acc.try_sync().await {
            panic!("the account {what}: {e}");
        }
        identities.push((what, the_stored(&persona.store, "cm7 one account").identity));
    }
    for (what, id) in &identities[1..] {
        assert_eq!(id, &identities[0].1, "the account {what} gives the message another identity");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm7_another_login_or_another_imap_server_is_another_account() {
    let servers = Servers::start().await;
    let same_bytes = mail("cm7 three accounts", "cm7-three@example.test", ago(2));
    // The same login on another server; another login on the same server.
    servers.two.add_user(USER_ONE, PASSWORD);
    servers.one.add_user("someone.else@one.test", PASSWORD);
    servers.one.deliver(USER_ONE, "INBOX", &same_bytes, ago(2));
    servers.two.deliver(USER_ONE, "INBOX", &same_bytes, ago(2));
    servers.one.deliver("someone.else@one.test", "INBOX", &same_bytes, ago(2));

    let device = Device::new("cm7-three-accounts", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut accounts = vec![
        persona.account(&servers.one, USER_ONE),
        persona.account(&servers.two, USER_ONE),
        persona.account(&servers.one, "someone.else@one.test"),
    ];
    for a in accounts.iter_mut() {
        a.sync().await;
    }
    let found = stored_with(&persona.store, "cm7 three accounts");
    assert_eq!(found.len(), 3, "one message on three accounts is not three messages");
    let named: BTreeSet<_> = found.iter().map(|m| format!("{:?}", m.account)).collect();
    assert_eq!(named.len(), 3, "the three messages do not name three accounts");
    for a in &accounts {
        assert!(found.iter().any(|m| m.account == a.id), "no message names the account {:?}", a.id);
    }
    let ids: BTreeSet<_> = found.iter().map(|m| m.identity.as_bytes().to_vec()).collect();
    assert_eq!(ids.len(), 3, "the three accounts' messages do not have three identities");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm7_the_login_is_sent_to_the_server_as_typed() {
    // « Only the account's name is folded: the login is sent to the server as she typed it. »
    // (v2.0.185)
    let servers = Servers::start().await;
    let typed = "Someone.Else@two.test";
    servers.two.add_user(typed, PASSWORD);
    servers.two.deliver(typed, "INBOX", &mail("cm7 login as typed", "cm7-typed@example.test", ago(1)), ago(1));
    let device = Device::new("cm7-login-typed", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.two, typed);
    account.sync().await;

    let logins: Vec<String> = servers
        .two
        .commands()
        .iter()
        .filter(|c| c.name == "LOGIN")
        .map(|c| c.args.first().and_then(|t| t.text()).unwrap_or("").to_string())
        .collect();
    assert!(!logins.is_empty(), "the engine never logged in");
    for l in &logins {
        assert_eq!(l, typed, "the login was not sent to the server as she typed it");
    }
    assert_eq!(stored_with(&persona.store, "cm7 login as typed").len(), 1);
}
