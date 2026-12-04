//! **CM10 — The original is immutable** (P1: « L'original reçu »), the engine's part.
//!
//! « A message's raw original is kept encrypted under its persona and never changed. The body
//! Sovereign stores is its tokenised form, and the inbox shows each token by its label, never the
//! raw token […]. That body is written once at ingest (ch. 09, the ingest invariant), or after the
//! person's confirmation for what the sweep finds.
//! - Ingest on every device converges: a personal-data record found in a message is keyed by the
//!   message's identity (CM7) and the span, so two devices that ingest the same message make the
//!   same record and the same token.
//! - A message that could not be scanned (its persona's key absent, or the hook failed) is stored
//!   as « not scanned » and retried at each fetch; until then it reaches the model masked at read
//!   (CM11). » (spec ch. 13, C-COMMS)
//!
//! What the engine holds, with the ingest given to it as a hook (`ingest_hook.rs`):
//! - each new message is given to the ingest once, with its identity and the text the MIME walk
//!   shows (CM8's body), and the body stored is what the ingest returned;
//! - the original stays as the server served it, the personal-data values in it included, whatever
//!   the ingest did, at the first fetch and at every later one;
//! - a body stored is not written again by a later fetch: the ingest is not asked again;
//! - without the ingest (the persona's key absent) or when it fails, the message is stored « not
//!   scanned », its original whole; each later fetch asks the ingest again, until it answers; then
//!   the body is the tokenised form and the ingest is not asked again;
//! - two devices give the ingest the same identity for the same message, so the records it keys by
//!   that identity and the span are the same (the same records and tokens are the real ingest's,
//!   held in `sovereign-ai`).
//!
//! **For other tests, with the clause:** « the inbox shows each token by its label » (the function
//! giving a stored body's form for display is in `sovereign-ai`, beside the ingest, tested there
//! without a window; drawing it is the inbox's lot); « or after the person's confirmation for what
//! the sweep finds » (the sweep on messages, lot LS(b)); « reaches the model masked at read »
//! (CM11, in `sovereign-ai` and `cm11_mail_for_model.rs`); « Detection is by patterns only […]. The
//! notes say so » (the release notes). That the original is kept encrypted under its persona is
//! L1's (`cm7_identity.rs`, `cm8_damaged_original.rs`).

use sovereign_comms::mail::{message_text, Body, StoredBody};

use crate::ingest_hook::*;
use crate::support::*;

/// A plain mail whose body is `body`, with `marker` in its subject.
pub fn mail_with_body(marker: &str, body: &str, days_ago: i64) -> Vec<u8> {
    format!(
        "From: A Sender <sender@example.test>\r\n\
         To: person@one.test\r\n\
         Subject: {marker}\r\n\
         Date: {}\r\n\
         Message-ID: <{}@example.test>\r\n\
         MIME-Version: 1.0\r\n\
         Content-Type: text/plain; charset=UTF-8\r\n\
         \r\n\
         {body}\r\n",
        ago(days_ago).to_rfc2822(),
        marker.replace(' ', "-")
    )
    .into_bytes()
}

/// The text the MIME walk shows for `raw`; the test fails if it shows none.
fn shown_text(raw: &[u8]) -> String {
    match message_text(raw).body {
        Body::Text(t) => t,
        other => panic!("precondition: the test's mail has a text body, the walk says {other:?}"),
    }
}

const BODY: &str = "Please write to alice.private@example.test, and pay to CH93 0076 2011 6238 5295 7 by Friday.";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm10_each_new_message_is_ingested_once_and_its_stored_body_is_the_tokenised_form() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let m = mail_with_body("cm10 tokenised", BODY, 3);
    one.deliver(USER_ONE, "INBOX", &m, ago(3));
    let device = Device::new("cm10-body", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let hook = FakeIngest::new(&[EMAIL_VALUE, IBAN_VALUE]);
    let mut account = ingested(persona.account(one, USER_ONE), hook.clone());
    account.sync().await;

    let s = the_stored(&persona.store, "cm10 tokenised");
    let text = shown_text(&m);
    assert!(text.contains(EMAIL_VALUE) && text.contains(IBAN_VALUE), "precondition: the body holds both values");
    let calls = hook.calls();
    assert_eq!(calls.len(), 1, "one new message, ingested {} times", calls.len());
    assert_eq!(calls[0].identity, s.identity.as_bytes(), "the ingest was not given the message's identity (CM7)");
    assert_eq!(calls[0].text, text, "the ingest was not given the text the MIME walk shows");

    let expected = hook.tokenised(s.identity.as_bytes(), &text);
    match persona.store.body(&s.identity) {
        Some(StoredBody::Tokenised(b)) => {
            assert_eq!(b, expected, "the body stored is not the ingest's tokenised form");
            assert!(!b.contains(EMAIL_VALUE) && !b.contains(IBAN_VALUE), "a personal-data value is stored in the body: {b:?}");
        }
        other => panic!("a message the ingest scanned is stored as {other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm10_the_original_stays_as_served_whatever_the_ingest_did() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let m = mail_with_body("cm10 original kept", BODY, 3);
    one.deliver(USER_ONE, "INBOX", &m, ago(3));
    let device = Device::new("cm10-original", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let hook = FakeIngest::new(&[EMAIL_VALUE, IBAN_VALUE]);
    let mut account = ingested(persona.account(one, USER_ONE), hook.clone());
    account.sync().await;
    let s = the_stored(&persona.store, "cm10 original kept");
    let kept = original(&persona.store, &s);
    assert_eq!(kept, m, "the original is not the message as the server served it");
    assert!(contains(&kept, EMAIL_VALUE) && contains(&kept, IBAN_VALUE), "the ingest changed the original");

    // Later fetches, one with new mail: the original is still the message as served.
    account.sync().await;
    one.deliver(USER_ONE, "INBOX", &mail_with_body("cm10 later mail", "Nothing personal here.", 1), ago(1));
    account.sync().await;
    assert_eq!(original(&persona.store, &s), m, "a later fetch changed the original");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm10_a_body_stored_is_not_written_again_by_a_later_fetch() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let m = mail_with_body("cm10 written once", BODY, 3);
    one.deliver(USER_ONE, "INBOX", &m, ago(3));
    let device = Device::new("cm10-once", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let hook = FakeIngest::new(&[EMAIL_VALUE, IBAN_VALUE]);
    let mut account = ingested(persona.account(one, USER_ONE), hook.clone());
    account.sync().await;
    let s = the_stored(&persona.store, "cm10 written once");
    let first = persona.store.body(&s.identity);
    assert!(matches!(first, Some(StoredBody::Tokenised(_))), "precondition: the body is stored tokenised, got {first:?}");

    // The message moves on the server and comes back; new mail arrives; the hook would now answer
    // otherwise. Its body is not asked for again, nor written again.
    let uid = one.uid_of(USER_ONE, "INBOX", &m).expect("the message is in INBOX");
    let moved = one.move_elsewhere(USER_ONE, "INBOX", uid, "Archive");
    account.sync().await;
    one.move_elsewhere(USER_ONE, "Archive", moved, "INBOX");
    one.deliver(USER_ONE, "INBOX", &mail_with_body("cm10 another", "Nothing personal here.", 1), ago(1));
    let other_hook = FakeIngest::new(&["Friday"]);
    let mut account = ingested(persona.account(one, USER_ONE), other_hook.clone());
    account.sync().await;

    assert_eq!(hook.calls_for(s.identity.as_bytes()), 1, "the first fetch's ingest was asked again for a scanned message");
    assert_eq!(other_hook.calls_for(s.identity.as_bytes()), 0, "a later fetch ingested a message already scanned");
    assert_eq!(persona.store.body(&s.identity), first, "a later fetch wrote the body of a scanned message again");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm10_without_the_persona_key_a_message_is_stored_not_scanned_and_retried_at_each_fetch() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let m = mail_with_body("cm10 no key yet", BODY, 3);
    one.deliver(USER_ONE, "INBOX", &m, ago(3));
    let device = Device::new("cm10-nokey", &servers);
    let persona = device.persona(A, MAIL_KEY_A);

    // The persona's key absent: no ingest is given to the engine.
    let mut account = persona.account(one, USER_ONE);
    account.sync().await;
    let s = the_stored(&persona.store, "cm10 no key yet");
    assert_eq!(persona.store.body(&s.identity), Some(StoredBody::NotScanned), "a message no ingest scanned is not stored « not scanned »");
    assert_eq!(original(&persona.store, &s), m, "the original of a message not scanned is not whole");

    // The key is there at the next fetch: the message is scanned then, with nothing new on the
    // server.
    let hook = FakeIngest::new(&[EMAIL_VALUE, IBAN_VALUE]);
    let mut account = ingested(persona.account(one, USER_ONE), hook.clone());
    account.sync().await;
    assert_eq!(hook.calls_for(s.identity.as_bytes()), 1, "a message not scanned was not retried at the next fetch");
    let expected = hook.tokenised(s.identity.as_bytes(), &shown_text(&m));
    assert_eq!(persona.store.body(&s.identity), Some(StoredBody::Tokenised(expected)), "the retry's tokenised form is not the body stored");
    assert_eq!(original(&persona.store, &s), m, "the retry changed the original");

    // Scanned now: the next fetch leaves it.
    account.sync().await;
    assert_eq!(hook.calls_for(s.identity.as_bytes()), 1, "a message scanned at the retry was ingested again");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm10_when_the_ingest_fails_the_message_is_stored_not_scanned_and_retried_at_each_fetch() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let m = mail_with_body("cm10 hook fails", BODY, 3);
    one.deliver(USER_ONE, "INBOX", &m, ago(3));
    let device = Device::new("cm10-fails", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let hook = FakeIngest::failing(&[EMAIL_VALUE, IBAN_VALUE]);
    let mut account = ingested(persona.account(one, USER_ONE), hook.clone());

    account.sync().await;
    let s = the_stored(&persona.store, "cm10 hook fails");
    assert_eq!(persona.store.body(&s.identity), Some(StoredBody::NotScanned), "a message whose ingest failed is not stored « not scanned »");
    assert_eq!(original(&persona.store, &s), m, "the original of a message whose ingest failed is not whole");

    account.sync().await;
    assert_eq!(hook.calls_for(s.identity.as_bytes()), 2, "a message whose ingest failed was not retried at the next fetch");
    assert_eq!(persona.store.body(&s.identity), Some(StoredBody::NotScanned));

    hook.set_failing(false);
    account.sync().await;
    assert_eq!(hook.calls_for(s.identity.as_bytes()), 3, "a message whose ingest failed was not retried at the third fetch");
    let expected = hook.tokenised(s.identity.as_bytes(), &shown_text(&m));
    assert_eq!(persona.store.body(&s.identity), Some(StoredBody::Tokenised(expected)), "the retry's tokenised form is not the body stored");
    assert_eq!(original(&persona.store, &s), m, "a retry changed the original");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm10_the_stored_body_and_its_state_are_kept_on_the_device() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let scanned = mail_with_body("cm10 kept scanned", BODY, 3);
    one.deliver(USER_ONE, "INBOX", &scanned, ago(3));
    let device = Device::new("cm10-kept", &servers);
    let (id_scanned, body) = {
        let persona = device.persona(A, MAIL_KEY_A);
        let hook = FakeIngest::new(&[EMAIL_VALUE, IBAN_VALUE]);
        let mut account = ingested(persona.account(one, USER_ONE), hook.clone());
        account.sync().await;
        let s = the_stored(&persona.store, "cm10 kept scanned");
        (s.identity.clone(), persona.store.body(&s.identity))
    };
    assert!(matches!(body, Some(StoredBody::Tokenised(_))), "precondition: scanned, got {body:?}");
    let reopened = sovereign_comms::mail::MailStore::open(&device.base(), A, MAIL_KEY_A).expect("the store opens again");
    assert_eq!(reopened.body(&id_scanned), body, "the stored body was not kept on the device");

    // A message not scanned stays « not scanned » across a reopening, and is retried after it.
    let pending = mail_with_body("cm10 kept pending", BODY, 2);
    one.deliver(USER_ONE, "INBOX", &pending, ago(2));
    {
        let persona = device.persona(A, MAIL_KEY_A);
        let mut account = persona.account(one, USER_ONE);
        account.sync().await;
    }
    let persona = device.persona(A, MAIL_KEY_A);
    let s = the_stored(&persona.store, "cm10 kept pending");
    assert_eq!(persona.store.body(&s.identity), Some(StoredBody::NotScanned), "« not scanned » was not kept on the device");
    let hook = FakeIngest::new(&[EMAIL_VALUE, IBAN_VALUE]);
    let mut account = ingested(persona.account(one, USER_ONE), hook.clone());
    account.sync().await;
    assert_eq!(hook.calls_for(s.identity.as_bytes()), 1, "a message left « not scanned » before a reopening was not retried after it");
    assert_eq!(hook.calls_for(id_scanned.as_bytes()), 0, "a message scanned before a reopening was ingested again");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm10_two_devices_give_the_ingest_the_same_identity_for_the_same_message() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let m = mail_with_body("cm10 two devices", BODY, 3);
    one.deliver(USER_ONE, "INBOX", &m, ago(3));
    let mut given = Vec::new();
    let mut stored = Vec::new();
    for tag in ["cm10-dev1", "cm10-dev2"] {
        let device = Device::new(tag, &servers);
        let persona = device.persona(A, MAIL_KEY_A);
        let hook = FakeIngest::new(&[EMAIL_VALUE, IBAN_VALUE]);
        let mut account = ingested(persona.account(one, USER_ONE), hook.clone());
        account.sync().await;
        let calls = hook.calls();
        assert_eq!(calls.len(), 1, "{tag}: one new message, ingested {} times", calls.len());
        given.push((calls[0].identity.clone(), calls[0].text.clone()));
        let s = the_stored(&persona.store, "cm10 two devices");
        stored.push(persona.store.body(&s.identity));
    }
    assert_eq!(given[0], given[1], "two devices gave the ingest another identity or another text for the same message");
    assert_eq!(stored[0], stored[1], "two devices stored another body for the same message, given the same ingest");
}

// ------------------------------------------------- a message whose walk yields no text --
//
// « A message whose walk yields no text (undecodable, no text part, a bound reached) is ingested
// with nothing and stored as scanned. What reaches the model in its place is the line shown in its
// place (CM8), which Sovereign wrote. » (spec v2.0.193)

/// A mail with `marker` in its subject, and the content headers and body given.
pub fn mail_with_content(marker: &str, content_headers: &str, body: &str) -> Vec<u8> {
    format!(
        "From: A Sender <sender@example.test>\r\nTo: person@one.test\r\nSubject: {marker}\r\n\
         Date: {}\r\nMessage-ID: <{}@example.test>\r\nMIME-Version: 1.0\r\n{content_headers}\r\n\r\n{body}",
        ago(3).to_rfc2822(),
        marker.replace(' ', "-")
    )
    .into_bytes()
}

/// Three mails whose walk yields no text, each with a personal-data value somewhere in its bytes:
/// a body that cannot be decoded, a message with no text part, and one nested past the depth bound
/// with its text (and the value) at the bottom.
pub fn no_text_mails() -> Vec<(&'static str, Vec<u8>)> {
    let undecodable = mail_with_content(
        "cm10 undecodable",
        "Content-Type: text/plain; charset=UTF-8\r\nContent-Transfer-Encoding: base64",
        &format!("@@@@ ### not base64 {EMAIL_VALUE} !!! ***\r\n"),
    );
    let no_text_part = mail_with_content(
        "cm10 no text part",
        "Content-Type: multipart/mixed; boundary=\"b\"",
        &format!(
            "--b\r\nContent-Type: image/png; name=\"{EMAIL_VALUE}.png\"\r\nContent-Disposition: attachment; filename=\"scan.png\"\r\n\
             Content-Transfer-Encoding: base64\r\n\r\niVBORw0KGgo=\r\n--b--\r\n"
        ),
    );
    let mut nested = String::new();
    let depth = sovereign_comms::mail::MAX_DEPTH + 5;
    for i in 0..depth {
        nested.push_str(&format!("--n{i}\r\nContent-Type: multipart/mixed; boundary=\"n{}\"\r\n\r\n", i + 1));
    }
    nested.push_str(&format!("--n{depth}\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nwrite to {EMAIL_VALUE}\r\n"));
    for i in (0..=depth).rev() {
        nested.push_str(&format!("--n{i}--\r\n"));
    }
    let too_deep = mail_with_content("cm10 too deep", "Content-Type: multipart/mixed; boundary=\"n0\"", &nested);
    vec![("cm10 undecodable", undecodable), ("cm10 no text part", no_text_part), ("cm10 too deep", too_deep)]
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm10_a_message_whose_walk_yields_no_text_is_ingested_with_nothing_and_stored_as_scanned() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let mails = no_text_mails();
    for (_, m) in &mails {
        assert!(!matches!(message_text(m).body, Body::Text(_)), "precondition: the walk yields no text, it says {:?}", message_text(m).body);
        one.deliver(USER_ONE, "INBOX", m, ago(3));
    }
    let device = Device::new("cm10-no-text", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let hook = FakeIngest::new(&[EMAIL_VALUE]);
    let mut account = ingested(persona.account(one, USER_ONE), hook.clone());
    account.sync().await;
    account.sync().await;

    for (marker, m) in &mails {
        let s = the_stored(&persona.store, marker);
        let given: Vec<String> =
            hook.calls().into_iter().filter(|c| c.identity == s.identity.as_bytes()).map(|c| c.text).collect();
        assert!(given.iter().all(|t| t.is_empty()), "{marker}: the ingest was given text for a message whose walk yields none: {given:?}");
        assert_eq!(persona.store.body(&s.identity), Some(StoredBody::NoText), "{marker}: not stored as scanned, with no text");
        assert_eq!(&original(&persona.store, &s), m, "{marker}: the original is not whole");
    }
}
