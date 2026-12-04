//! **CM17 — Filing into a thread is the person's choice.**
//!
//! « Filing into a thread is the person's choice (the project owner, 2026-11-13: « le classement du
//! courrier dans les fils n'est pas systématique. Au choix de l'utilisateur, il peut se faire pour un
//! contact / provenance, ou pour un seul message »). Never automatic, never by a thread's name. A
//! filing rule for a contact applies to that contact's later messages too, and the person can undo
//! it. […] In v0.0.14 filing is by contact, or for one message (the project owner, 2026-11-26). »
//! CM24: a message from a sender not verified is « not filed by a rule (CM17) ». CM18: « The order,
//! the count and the filing are computed in the crate the shell links ». (spec ch. 13, C-COMMS)
//!
//! **How the tests read it:**
//! - « filing into a thread »: a thread of hers, named by its id; where a message is filed is
//!   `MailStore::filed(additions, message)`, computed in the crate from her choices, none when she
//!   made none that reaches it;
//! - « never automatic »: with no choice of hers, no message is filed, whatever it says;
//! - « never by a thread's name »: a subject (or a body) that is a thread's name files nothing, and a
//!   message filed by her rule is filed in the rule's thread, not in a thread its subject names;
//! - « a filing rule for a contact applies to that contact's later messages too »: the rule files the
//!   contact's messages the store holds when she makes it (« too »), and those fetched after it; it
//!   files no other contact's;
//! - « for one message »: that message only, not its sender's others;
//! - « the person can undo it »: once a rule is undone, none of that contact's messages, earlier or
//!   later, is filed by it; a message she filed alone stays filed. Once a one-message filing is undone
//!   (with no rule for its sender), the message is filed nowhere;
//! - a rule for a contact never files a message whose sender was not verified, even one claiming the
//!   contact's address (CM24).
//!
//! Which of a rule and a one-message filing wins when both reach one message is not read: the
//! contract does not say. Nor is whether a rule for a contact files her own mail to that contact.

use chrono::Utc;

use crate::l4b_support::*;
use crate::support::*;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm17_nothing_is_filed_without_her_choice_not_even_by_a_threads_name() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm17-not-automatic", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let report = thread(persona.db.as_ref(), "Quarterly report").await;
    let _garden = thread(persona.db.as_ref(), "Garden").await;
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm17 auto quarterly report", "Quarterly report", ago(3)), ago(3));
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm17 auto garden", "Garden", ago(2)), ago(2));
    one.deliver(USER_ONE, "INBOX", &received("cm17 auto not verified", "Mallory <mallory@mallory.test>", &[], ago(1)), ago(1));
    one.deliver(USER_ONE, "Sent", &sent_to("cm17 auto Quarterly report", "carol@carol.test", None, ago(1)), ago(1));

    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    let mine = read(&additions_over(persona.db.clone())).await;
    let all = persona.store.messages();
    assert_eq!(all.len(), 4, "precondition: the four messages are stored");
    for m in all {
        assert_eq!(persona.store.filed(&mine, &m.identity), None, "a message is filed with no choice of hers (the thread {report} is named in its subject)");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm17_a_rule_for_a_contact_files_its_messages_held_and_its_later_ones_and_no_others() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm17-rule", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let letters = thread(persona.db.as_ref(), "Letters").await;
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm17 rule carol one", "Hello", ago(5)), ago(5));
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm17 rule carol two", "Hello again", ago(4)), ago(4));
    one.deliver(USER_ONE, "INBOX", &from(DAVE, "cm17 rule dave", "Hello", ago(3)), ago(3));
    let mut account = persona.account_verified_by(one, USER_ONE, PROVIDER_ONE);
    account.sync().await;

    let additions = additions_over(persona.db.clone());
    let carol = contact(&persona.store, CAROL.2);
    additions.file_contact(&carol, &letters).await.expect("she files Carol's mail into Letters");

    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm17 rule carol later", "Later", ago(0)), Utc::now());
    account.sync().await;

    let mine = read(&additions).await;
    let store = &persona.store;
    for marker in ["cm17 rule carol one", "cm17 rule carol two"] {
        assert_eq!(store.filed(&mine, &message(store, marker)), Some(letters.clone()), "{marker}: a message the store held when she made the rule is not filed by it");
    }
    assert_eq!(store.filed(&mine, &message(store, "cm17 rule carol later")), Some(letters.clone()), "a message of Carol's fetched after the rule is not filed by it");
    assert_eq!(store.filed(&mine, &message(store, "cm17 rule dave")), None, "Carol's rule files another contact's message");

    // The store opened again: the rule still files, since it is hers, not the store's.
    drop(persona);
    let reopened = device.persona(A, MAIL_KEY_A);
    let mine = read(&additions).await;
    assert_eq!(reopened.store.filed(&mine, &message(&reopened.store, "cm17 rule carol later")), Some(letters), "the store opened again, the rule no longer files");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm17_a_message_filed_by_a_rule_goes_to_the_rules_thread_never_to_one_its_subject_names() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm17-rule-name", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let garden = thread(persona.db.as_ref(), "Garden").await;
    let kitchen = thread(persona.db.as_ref(), "Kitchen").await;
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm17 name Kitchen", "Kitchen", ago(2)), ago(2));
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;

    let additions = additions_over(persona.db.clone());
    additions.file_contact(&contact(&persona.store, CAROL.2), &garden).await.expect("she files Carol's mail into Garden");
    let mine = read(&additions).await;
    let filed = persona.store.filed(&mine, &message(&persona.store, "cm17 name Kitchen"));
    assert_ne!(filed.as_deref(), Some(kitchen.as_str()), "a message is filed into the thread its subject names");
    assert_eq!(filed, Some(garden), "the message is not filed into the thread of her rule");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm17_one_message_filed_alone_files_that_message_only() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm17-one", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let invoices = thread(persona.db.as_ref(), "Invoices").await;
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm17 one the invoice", "Invoice", ago(3)), ago(3));
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm17 one a note", "Note", ago(2)), ago(2));
    let mut account = persona.account_verified_by(one, USER_ONE, PROVIDER_ONE);
    account.sync().await;

    let additions = additions_over(persona.db.clone());
    additions.file_message(&message(&persona.store, "cm17 one the invoice"), &invoices).await.expect("she files one message");
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm17 one a later one", "Invoice", ago(0)), Utc::now());
    account.sync().await;

    let mine = read(&additions).await;
    let store = &persona.store;
    assert_eq!(store.filed(&mine, &message(store, "cm17 one the invoice")), Some(invoices), "the message she filed is not filed");
    assert_eq!(store.filed(&mine, &message(store, "cm17 one a note")), None, "filing one message filed another of its sender's");
    assert_eq!(store.filed(&mine, &message(store, "cm17 one a later one")), None, "filing one message filed a later one of its sender's");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm17_she_can_undo_a_rule_and_what_she_filed_alone_stays() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm17-undo-rule", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let letters = thread(persona.db.as_ref(), "Letters").await;
    let keep = thread(persona.db.as_ref(), "Keep").await;
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm17 undo carol one", "Hello", ago(5)), ago(5));
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm17 undo carol two", "Hello", ago(4)), ago(4));
    let mut account = persona.account_verified_by(one, USER_ONE, PROVIDER_ONE);
    account.sync().await;

    let additions = additions_over(persona.db.clone());
    let carol = contact(&persona.store, CAROL.2);
    additions.file_message(&message(&persona.store, "cm17 undo carol one"), &keep).await.expect("she files one message");
    additions.file_contact(&carol, &letters).await.expect("she files Carol's mail");
    let mine = read(&additions).await;
    assert_eq!(persona.store.filed(&mine, &message(&persona.store, "cm17 undo carol two")), Some(letters), "precondition: the rule files");

    additions.unfile_contact(&carol).await.expect("she undoes the rule");
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm17 undo carol later", "Hello", ago(0)), Utc::now());
    account.sync().await;

    let mine = read(&additions).await;
    let store = &persona.store;
    assert_eq!(store.filed(&mine, &message(store, "cm17 undo carol two")), None, "undone, the rule still files a message it had filed");
    assert_eq!(store.filed(&mine, &message(store, "cm17 undo carol later")), None, "undone, the rule files a later message");
    assert_eq!(store.filed(&mine, &message(store, "cm17 undo carol one")), Some(keep), "undoing the rule undid a message she had filed alone");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm17_she_can_undo_a_one_message_filing() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm17-undo-one", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let keep = thread(persona.db.as_ref(), "Keep").await;
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm17 undo one alone", "Hello", ago(5)), ago(5));
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;

    let additions = additions_over(persona.db.clone());
    let m = message(&persona.store, "cm17 undo one alone");
    additions.file_message(&m, &keep).await.expect("she files one message");
    assert_eq!(persona.store.filed(&read(&additions).await, &m), Some(keep), "precondition: the message is filed");
    additions.unfile_message(&m).await.expect("she undoes it");
    assert_eq!(persona.store.filed(&read(&additions).await, &m), None, "undone, the message is still filed");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_a_rule_for_a_contact_never_files_a_sender_not_verified_claiming_its_address() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm17-not-verified", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let letters = thread(persona.db.as_ref(), "Letters").await;
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm17 nv carol herself", "Hello", ago(5)), ago(5));
    let mut account = persona.account_verified_by(one, USER_ONE, PROVIDER_ONE);
    account.sync().await;

    let additions = additions_over(persona.db.clone());
    additions.file_contact(&contact(&persona.store, CAROL.2), &letters).await.expect("she files Carol's mail");
    // Later, mail claiming Carol's address that her provider did not verify.
    one.deliver(USER_ONE, "INBOX", &received("cm17 nv claims carol", "Carol <carol@carol.test>", &[], ago(0)), Utc::now());
    account.sync().await;

    let mine = read(&additions).await;
    let store = &persona.store;
    assert!(
        matches!(the_stored(store, "cm17 nv claims carol").sender, sovereign_comms::mail::Sender::NotVerified { .. }),
        "precondition: the claim is not verified"
    );
    assert_eq!(store.filed(&mine, &message(store, "cm17 nv carol herself")), Some(letters), "precondition: the rule files Carol's own mail");
    assert_eq!(store.filed(&mine, &message(store, "cm17 nv claims carol")), None, "a rule for a contact filed a sender not verified that claims its address");
}
