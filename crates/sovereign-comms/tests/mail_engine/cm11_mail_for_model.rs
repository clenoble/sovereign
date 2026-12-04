//! **CM11 — Mail reaches the model only when the person asks about mail, masked and fenced**, the
//! mail store's part.
//!
//! « The paths: the assistant's tools that read mail, a closed list in v0.0.14 (`search_messages`,
//! `list_contacts`), called when the person's request is about mail […]. Each path returns the
//! tokenised body, masks what is not yet scanned, and fences the text as external content, so the
//! injection defences apply (ch. 08, Injection detection and surfacing). A message's provenance
//! says when its sender was not verified (CM24). » (spec ch. 13, C-COMMS; and CM24: « its
//! provenance says « sender not verified by {provider} » (CM11) »)
//!
//! The assistant's tools read mail through one surface, `MailSource`, which the persona's mail
//! store gives (the tools themselves live in `sovereign-ai`, where the masking, the fence and the
//! closed list are held). Here, what the store gives that surface:
//! - a message the ingest scanned, as its tokenised body, never its original's text;
//! - a message not yet scanned, marked so, with the text the MIME walk shows: the tools mask it at
//!   read;
//! - each message's provenance: her own mail, a verified sender, or a sender not verified, with the
//!   provider of the account where the account's configuration names one;
//! - the contact stubs, by their address;
//! - a message whose walk yields no text, as the line CM8 shows in its place (`line_in_place`),
//!   never anything of its bytes (spec v2.0.193);
//! - what the inbox shows on the device only: a message hidden there, by her (CM3) or by its place
//!   on the server (CM2), is not found, until it is shown again (spec v2.0.194: « Each path reads
//!   what the inbox shows on that device »). For `list_contacts`, « the contacts the inbox lists »
//!   is held where the store already says it (its stubs); whether a contact whose every message is
//!   hidden is listed is the inbox's lot, and is not asserted here.

use sovereign_comms::mail::{line_in_place, message_text, Body, Bound};
use sovereign_comms::mail_for_model::{MailBody, MailProvenance, MailSource};

use crate::cm10_original_and_body::{mail_with_body, no_text_mails};
use crate::ingest_hook::*;
use crate::support::*;

fn shown_text(raw: &[u8]) -> String {
    match message_text(raw).body {
        Body::Text(t) => t,
        other => panic!("precondition: the test's mail has a text body, the walk says {other:?}"),
    }
}

/// The one message `search_mail(query)` gives holding `marker` in its body, the test failing if
/// there is not exactly one.
fn the_found(store: &dyn MailSource, query: &str, marker: &str) -> sovereign_comms::mail_for_model::MailForModel {
    let found: Vec<_> = store
        .search_mail(query)
        .into_iter()
        .filter(|m| match &m.body {
            MailBody::Tokenised(t) | MailBody::NotScanned(t) | MailBody::InPlace(t) => t.contains(marker),
        })
        .collect();
    assert_eq!(found.len(), 1, "expected one message holding {marker:?} for the query {query:?}, found {found:?}");
    found.into_iter().next().unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm11_a_scanned_message_reaches_the_tools_as_its_tokenised_body() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let m = mail_with_body("cm11 scanned", &format!("Zeppelin invoice: write to {EMAIL_VALUE} today."), 2);
    one.deliver(USER_ONE, "INBOX", &m, ago(2));
    let device = Device::new("cm11-scanned", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let hook = FakeIngest::new(&[EMAIL_VALUE]);
    let mut account = ingested(persona.account(one, USER_ONE), hook.clone());
    account.sync().await;
    let s = the_stored(&persona.store, "cm11 scanned");

    let found = the_found(&persona.store, "Zeppelin", "Zeppelin invoice");
    let expected = hook.tokenised(s.identity.as_bytes(), &shown_text(&m));
    assert_eq!(found.body, MailBody::Tokenised(expected), "the tools are not given the tokenised body");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm11_a_message_not_yet_scanned_reaches_the_tools_marked_so() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let m = mail_with_body("cm11 pending", &format!("Zeppelin reminder: write to {EMAIL_VALUE} today."), 2);
    one.deliver(USER_ONE, "INBOX", &m, ago(2));
    let device = Device::new("cm11-pending", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);
    account.sync().await;

    let found = the_found(&persona.store, "Zeppelin", "Zeppelin reminder");
    assert_eq!(
        found.body,
        MailBody::NotScanned(shown_text(&m)),
        "a message not yet scanned is not given as « not scanned » with the text the walk shows"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm11_each_message_reaches_the_tools_with_its_provenance() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let verified = received("cm11 verified Zeppelin", "Ann <ann@verified.example.test>", &[&dmarc_pass("verified.example.test")], ago(2));
    let not_verified = received("cm11 claimed Zeppelin", "Bank <alerts@bank.example.test>", &[], ago(2));
    let hers = mail_with_body("cm11 hers", "Zeppelin draft of hers, sent.", 2);
    one.deliver(USER_ONE, "INBOX", &verified, ago(2));
    one.deliver(USER_ONE, "INBOX", &not_verified, ago(2));
    one.deliver(USER_ONE, "Sent", &hers, ago(2));
    let device = Device::new("cm11-provenance", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = ingested(persona.account_verified_by(one, USER_ONE, PROVIDER_ONE), FakeIngest::new(&[]));
    account.sync().await;

    assert_eq!(the_found(&persona.store, "Zeppelin", "body of cm11 verified").provenance, MailProvenance::Verified);
    assert_eq!(
        the_found(&persona.store, "Zeppelin", "body of cm11 claimed").provenance,
        MailProvenance::NotVerified { provider: Some(PROVIDER_ONE.to_string()) },
        "a sender not verified is not given as « not verified by » the account's provider"
    );
    assert_eq!(the_found(&persona.store, "Zeppelin", "draft of hers").provenance, MailProvenance::Hers);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm11_an_account_whose_provider_is_not_known_gives_every_sender_not_verified_by_no_one() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let m = received("cm11 unknown provider Zeppelin", "Ann <ann@verified.example.test>", &[&dmarc_pass("verified.example.test")], ago(2));
    one.deliver(USER_ONE, "INBOX", &m, ago(2));
    let device = Device::new("cm11-unknown", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = ingested(persona.account(one, USER_ONE), FakeIngest::new(&[]));
    account.sync().await;
    assert_eq!(
        the_found(&persona.store, "Zeppelin", "body of cm11 unknown provider").provenance,
        MailProvenance::NotVerified { provider: None }
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm11_the_contacts_reach_the_tools_by_their_address() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let m = received("cm11 contact", "Ann Example <Ann.Example@Verified.Example.Test>", &[&dmarc_pass("verified.example.test")], ago(2));
    one.deliver(USER_ONE, "INBOX", &m, ago(2));
    let device = Device::new("cm11-contacts", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = ingested(persona.account_verified_by(one, USER_ONE, PROVIDER_ONE), FakeIngest::new(&[]));
    account.sync().await;
    let stubs: Vec<String> = persona.store.contacts().into_iter().map(|c| c.address).collect();
    assert_eq!(stubs, vec!["Ann.Example@verified.example.test".to_string()], "precondition: one stub, normalised (CM14)");
    let given: Vec<String> = persona.store.mail_contacts().into_iter().map(|c| c.address).collect();
    assert_eq!(given, stubs, "the tools are not given the contact stubs by their address");
}

#[test]
fn cm11_the_line_in_place_is_sovereigns_for_each_body_with_no_text() {
    assert_eq!(line_in_place(&Body::Text("a text".into())), None, "a body with text has a line in its place");
    for b in [Body::Undecodable, Body::NoText, Body::BoundReached(Bound::Depth), Body::BoundReached(Bound::Parts), Body::BoundReached(Bound::DecodedSize)] {
        let line = line_in_place(&b);
        assert!(line.as_deref().is_some_and(|l| !l.trim().is_empty()), "no line in the place of {b:?}: {line:?}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm11_a_message_whose_walk_yields_no_text_reaches_the_tools_as_the_line_in_its_place() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let mails = no_text_mails();
    for (_, m) in &mails {
        one.deliver(USER_ONE, "INBOX", m, ago(3));
    }
    let device = Device::new("cm11-no-text", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = ingested(persona.account(one, USER_ONE), FakeIngest::new(&[EMAIL_VALUE]));
    account.sync().await;

    let found = persona.store.search_mail("");
    let mut lines: Vec<MailBody> = mails
        .iter()
        .map(|(_, m)| MailBody::InPlace(line_in_place(&message_text(m).body).expect("precondition: no text, so a line")))
        .collect();
    for f in &found {
        let text = match &f.body {
            MailBody::Tokenised(t) | MailBody::NotScanned(t) | MailBody::InPlace(t) => t,
        };
        assert!(!text.contains(EMAIL_VALUE), "something of a message with no text reached the tools: {f:?}");
        if let Some(at) = lines.iter().position(|l| *l == f.body) {
            lines.remove(at);
        }
    }
    assert!(lines.is_empty(), "a message with no text did not reach the tools as its line in place: missing {lines:?} in {found:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm11_a_message_hidden_on_the_device_is_not_found_until_it_is_shown_again() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let by_her = mail_with_body("cm11 hidden by her", "Zeppelin minutes, hidden by her.", 3);
    let by_server = mail_with_body("cm11 hidden by the server", "Zeppelin minutes, moved to the trash.", 3);
    one.deliver(USER_ONE, "INBOX", &by_her, ago(3));
    let uid = one.deliver(USER_ONE, "INBOX", &by_server, ago(3));
    let device = Device::new("cm11-hidden", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = ingested(persona.account(one, USER_ONE), FakeIngest::new(&[]));
    account.sync().await;
    let found = |words: &str| persona.store.search_mail("Zeppelin").into_iter().any(|m| match &m.body {
        MailBody::Tokenised(t) | MailBody::NotScanned(t) | MailBody::InPlace(t) => t.contains(words),
    });
    assert!(found("hidden by her") && found("moved to the trash"), "precondition: both shown are found");

    let her = the_stored(&persona.store, "cm11 hidden by her").identity;
    persona.store.hide(&her).expect("she hides it");
    let in_trash = one.move_elsewhere(USER_ONE, "INBOX", uid, "Trash");
    account.sync().await;
    assert!(the_stored(&persona.store, "cm11 hidden by the server").hidden, "precondition: the server's move hid it (CM2)");
    assert!(!found("hidden by her"), "a message she hid is found by the tools");
    assert!(!found("moved to the trash"), "a message hidden by its place on the server is found by the tools");

    // Shown again: she brings hers back; the server moves the other back into a fetched folder.
    persona.store.bring_back(&her).expect("she brings it back");
    one.move_elsewhere(USER_ONE, "Trash", in_trash, "INBOX");
    account.sync().await;
    assert!(found("hidden by her"), "a message she brought back is not found again");
    assert!(found("moved to the trash"), "a message the server shows again is not found again");
}
