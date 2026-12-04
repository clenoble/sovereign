//! **C-SWEEP, the message half, the engine's part** (spec ch. 09, *Idle sweep*, SW1, SW2, SW5, as of
//! v2.0.204; ch. 13, C-COMMS, CM10).
//!
//! - SW1: « The sweep runs, on content not yet analysed, the ingest a save runs: each detected value
//!   is replaced by its token, the raw original is kept encrypted, […] and it is marked analysed. »
//!   « When it runs: after a login, once the session is open, and after a sync round that brought
//!   content not yet analysed, in bounded batches. »
//! - SW2: « Two devices that scan the same version produce the same record, and sync converges
//!   instead of duplicating. »
//! - CM10: « A message's raw original is kept encrypted under its persona and never changed. […]
//!   That body is written once at ingest […], or after the person's confirmation for what the sweep
//!   finds. » « A message that could not be scanned […] is stored as « not scanned » and retried at
//!   each fetch. »
//! - SW5: « Dismissing it restores the value as written in the message's stored body, from the
//!   encrypted original, which is never changed (ch. 13, CM10); a message has no versions, so the
//!   stored body is rewritten once. »
//!
//! **How the tests read it:**
//! - a message « not yet analysed » is one stored « not scanned » (CM10): the sweep is the same scan
//!   as the fetch's, given the same identity and the text the walk shows, run without a fetch, over
//!   every account of the persona's store, at most a batch at a time;
//! - « marked analysed »: its body is no longer « not scanned »; it is not given to the ingest again;
//! - a message whose scan fails stays « not scanned », is said failed, and a later pass tries it
//!   again;
//! - the store's half of a dismissal: its stored body is replaced through `MailBodies::rewrite_body`
//!   (the review's half is in `sovereign-ai`, `src/pii/c_sweep_messages_tests.rs`), kept across a
//!   reopening, and the original is never changed; only a tokenised body is rewritten.
//!
//! **Added by step LS(b)** (none of the seams above changed):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `MailStore::sweep_unanalysed` | `pub async fn sweep_unanalysed(&self, hook: &dyn MailIngestHook, batch: usize) -> MailSweepReport` (mail feature) | one bounded pass: at most `batch` messages still « not scanned », of any account of the store, each read from its original, walked (CM8) and given to `hook` with its identity, as a fetch does; the body it answers kept, so that the message is analysed; a message whose original cannot be read or whose scan fails stays « not scanned » and is named in `failed`; `batch` 0 does nothing |
//! | `MailSweepReport` | `#[derive(Clone, Debug, Default, PartialEq, Eq)] pub struct MailSweepReport { pub analysed: Vec<MessageIdentity>, pub failed: Vec<MessageIdentity>, pub remaining: bool }` in `mail` | `remaining`: more messages than the batch were « not scanned » when the pass began |
//! | `impl pii_hook::MailBodies for MailStore` | the trait as `sovereign-ai`'s tests name it: `fn tokenised_body(&self, identity: &[u8]) -> Option<String>; fn rewrite_body(&self, identity: &[u8], body: &str) -> Result<(), String>;` (mail feature) | `tokenised_body`: the body the store keeps when it is `StoredBody::Tokenised`, none otherwise (not listed, « not scanned », no text); `rewrite_body`: replaces a tokenised body, kept across a reopening, the original never changed; an error for a message not listed or whose body is not tokenised, nothing changed |
//!
//! **Not here:** the state of what the sweep finds, its records and the dismissals ingest reads
//! (the real ingest's, `sovereign-ai`); when the shell runs it (`sovereign-shell`).

use sovereign_comms::mail::{MailStore, StoredBody};
use sovereign_comms::pii_hook::MailBodies;

use crate::cm10_original_and_body::mail_with_body;
use crate::ingest_hook::*;
use crate::support::*;

const BODY: &str = "Please write to alice.private@example.test, and pay to CH93 0076 2011 6238 5295 7 by Friday.";

/// The text the walk shows for `raw`.
fn shown(raw: &[u8]) -> String {
    match sovereign_comms::mail::message_text(raw).body {
        sovereign_comms::mail::Body::Text(t) => t,
        other => panic!("precondition: the test's mail has a text body, the walk says {other:?}"),
    }
}

/// SW1, CM10: a message fetched « not scanned » is analysed by the sweep: its stored body is what
/// the ingest answers for its identity and its text, kept across a reopening; its original is not
/// changed; a second pass does not give it to the ingest again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sw1_the_sweep_analyses_a_message_not_scanned() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let m = mail_with_body("lsb sweep one", BODY, 3);
    one.deliver(USER_ONE, "INBOX", &m, ago(3));
    let device = Device::new("lsb-sweep-one", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    // Fetched without the ingest (the persona's key absent): « not scanned ».
    persona.account(one, USER_ONE).sync().await;
    let s = the_stored(&persona.store, "lsb sweep one");
    assert_eq!(persona.store.body(&s.identity), Some(StoredBody::NotScanned), "precondition: not scanned");

    let hook = FakeIngest::new(&[EMAIL_VALUE, IBAN_VALUE]);
    let report = persona.store.sweep_unanalysed(&*hook, 10).await;
    assert_eq!(report.analysed, vec![s.identity.clone()], "the message is not said analysed: {report:?}");
    assert!(report.failed.is_empty() && !report.remaining, "{report:?}");
    let calls = hook.calls();
    assert_eq!(calls.len(), 1, "the sweep gave the ingest {} messages", calls.len());
    assert_eq!(calls[0].identity, s.identity.as_bytes(), "the sweep did not give the message's identity (CM7)");
    assert_eq!(calls[0].text, shown(&m), "the sweep did not give the text the walk shows");
    let expected = StoredBody::Tokenised(hook.tokenised(s.identity.as_bytes(), &shown(&m)));
    assert_eq!(persona.store.body(&s.identity), Some(expected.clone()), "the body kept is not the ingest's answer");
    assert_eq!(original(&persona.store, &s), m, "the sweep changed the original");

    let again = persona.store.sweep_unanalysed(&*hook, 10).await;
    assert!(again.analysed.is_empty() && again.failed.is_empty() && !again.remaining, "{again:?}");
    assert_eq!(hook.calls().len(), 1, "a message analysed was given to the ingest again");

    let reopened = MailStore::open(&device.base(), A, MAIL_KEY_A).expect("the store opens again");
    assert_eq!(reopened.body(&s.identity), Some(expected), "the analysed body is not kept across a reopening");
}

/// SW1: bounded batches. Three messages « not scanned », a batch of two: two analysed and more
/// said remaining; the next pass analyses the third and says none remains; a batch of none does
/// nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sw1_the_sweep_runs_in_bounded_batches() {
    let servers = Servers::start().await;
    let one = &servers.one;
    for i in 0..3 {
        one.deliver(USER_ONE, "INBOX", &mail_with_body(&format!("lsb batch {i}"), BODY, 5 - i), ago(5 - i));
    }
    let device = Device::new("lsb-batches", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account(one, USER_ONE).sync().await;
    let hook = FakeIngest::new(&[EMAIL_VALUE, IBAN_VALUE]);

    let none = persona.store.sweep_unanalysed(&*hook, 0).await;
    assert!(none.analysed.is_empty() && none.failed.is_empty(), "a batch of none analysed something: {none:?}");
    assert!(hook.calls().is_empty(), "a batch of none called the ingest");

    let first = persona.store.sweep_unanalysed(&*hook, 2).await;
    assert_eq!(first.analysed.len(), 2, "the first pass is not bounded by its batch: {first:?}");
    assert!(first.remaining, "the first pass does not say more remain: {first:?}");
    assert_eq!(hook.calls().len(), 2);

    let second = persona.store.sweep_unanalysed(&*hook, 2).await;
    assert_eq!(second.analysed.len(), 1, "{second:?}");
    assert!(!second.remaining, "{second:?}");
    for a in &first.analysed {
        assert!(!second.analysed.contains(a), "a message analysed by the first pass was analysed again");
    }
    for m in persona.store.messages() {
        assert!(matches!(persona.store.body(&m.identity), Some(StoredBody::Tokenised(_))), "a message is left not analysed");
    }
}

/// SW1, CM10: a message whose scan fails stays « not scanned » and is said failed; a later pass
/// tries it again, and then it is analysed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sw1_a_message_the_sweep_could_not_scan_is_tried_again() {
    let servers = Servers::start().await;
    let one = &servers.one;
    one.deliver(USER_ONE, "INBOX", &mail_with_body("lsb retry", BODY, 3), ago(3));
    let device = Device::new("lsb-retry", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account(one, USER_ONE).sync().await;
    let s = the_stored(&persona.store, "lsb retry");

    let hook = FakeIngest::failing(&[EMAIL_VALUE, IBAN_VALUE]);
    let failed = persona.store.sweep_unanalysed(&*hook, 10).await;
    assert_eq!(failed.failed, vec![s.identity.clone()], "the message whose scan failed is not said failed: {failed:?}");
    assert!(failed.analysed.is_empty(), "{failed:?}");
    assert_eq!(persona.store.body(&s.identity), Some(StoredBody::NotScanned), "a failed scan did not leave the message « not scanned »");

    hook.set_failing(false);
    let then = persona.store.sweep_unanalysed(&*hook, 10).await;
    assert_eq!(then.analysed, vec![s.identity.clone()], "a later pass did not try it again: {then:?}");
    assert!(matches!(persona.store.body(&s.identity), Some(StoredBody::Tokenised(_))));
}

/// SW1: a message the fetch scanned is not analysed again by the sweep.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sw1_a_message_scanned_at_its_fetch_is_not_swept() {
    let servers = Servers::start().await;
    let one = &servers.one;
    one.deliver(USER_ONE, "INBOX", &mail_with_body("lsb scanned at fetch", BODY, 3), ago(3));
    let device = Device::new("lsb-scanned", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let hook = FakeIngest::new(&[EMAIL_VALUE, IBAN_VALUE]);
    ingested(persona.account(one, USER_ONE), hook.clone()).sync().await;
    let s = the_stored(&persona.store, "lsb scanned at fetch");
    let body = persona.store.body(&s.identity);
    let calls = hook.calls().len();

    let report = persona.store.sweep_unanalysed(&*hook, 10).await;
    assert!(report.analysed.is_empty() && report.failed.is_empty() && !report.remaining, "{report:?}");
    assert_eq!(hook.calls().len(), calls, "the sweep gave a scanned message to the ingest again");
    assert_eq!(persona.store.body(&s.identity), body, "the sweep wrote a stored body again");
}

/// SW1: the sweep reaches every account of the persona's store.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sw1_the_sweep_reaches_every_account() {
    let servers = Servers::start().await;
    servers.one.deliver(USER_ONE, "INBOX", &mail_with_body("lsb account one", BODY, 3), ago(3));
    servers.two.deliver(USER_TWO, "INBOX", &mail_with_body("lsb account two", BODY, 3), ago(3));
    let device = Device::new("lsb-accounts", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account(&servers.one, USER_ONE).sync().await;
    persona.account(&servers.two, USER_TWO).sync().await;
    let hook = FakeIngest::new(&[EMAIL_VALUE, IBAN_VALUE]);
    let report = persona.store.sweep_unanalysed(&*hook, 10).await;
    for marker in ["lsb account one", "lsb account two"] {
        let s = the_stored(&persona.store, marker);
        assert!(report.analysed.contains(&s.identity), "{marker}: not swept: {report:?}");
    }
}

/// SW2, CM10: a device that sweeps a message gives the ingest the same identity and text as a
/// device that scanned it at its fetch, so both keep the same body (and the real ingest, keyed by
/// them, the same records).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sw2_a_message_swept_on_one_device_is_scanned_as_at_the_fetch_on_another() {
    let servers = Servers::start().await;
    let one = &servers.one;
    one.deliver(USER_ONE, "INBOX", &mail_with_body("lsb two devices", BODY, 3), ago(3));
    let hook = FakeIngest::new(&[EMAIL_VALUE, IBAN_VALUE]);

    let first_device = Device::new("lsb-two-first", &servers);
    let at_fetch = first_device.persona(A, MAIL_KEY_A);
    ingested(at_fetch.account(one, USER_ONE), hook.clone()).sync().await;
    let a = the_stored(&at_fetch.store, "lsb two devices");

    let second_device = Device::new("lsb-two-second", &servers);
    let swept = second_device.persona(A, MAIL_KEY_A);
    swept.account(one, USER_ONE).sync().await;
    swept.store.sweep_unanalysed(&*hook, 10).await;
    let b = the_stored(&swept.store, "lsb two devices");

    assert_eq!(a.identity, b.identity, "precondition: one identity on two devices (CM7)");
    assert_eq!(swept.store.body(&b.identity), at_fetch.store.body(&a.identity), "the swept body is not the body scanned at the fetch");
}

/// SW5, CM10: the store's half of a dismissal. A tokenised body is read and replaced, kept across
/// a reopening; the original is never changed. A body that is not tokenised, or a message the
/// store does not list, is neither read nor replaced.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sw5_the_stored_body_is_rewritten_and_the_original_never_changes() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let m = mail_with_body("lsb rewrite scanned", BODY, 3);
    one.deliver(USER_ONE, "INBOX", &m, ago(3));
    let device = Device::new("lsb-rewrite", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let hook = FakeIngest::new(&[EMAIL_VALUE, IBAN_VALUE]);
    let mut account = ingested(persona.account(one, USER_ONE), hook.clone());
    account.sync().await;
    let s = the_stored(&persona.store, "lsb rewrite scanned");
    let tokenised = hook.tokenised(s.identity.as_bytes(), &shown(&m));

    assert_eq!(MailBodies::tokenised_body(&persona.store, s.identity.as_bytes()), Some(tokenised.clone()));
    let restored = shown(&m);
    MailBodies::rewrite_body(&persona.store, s.identity.as_bytes(), &restored).expect("a tokenised body is rewritten");
    assert_eq!(persona.store.body(&s.identity), Some(StoredBody::Tokenised(restored.clone())), "the body was not replaced");
    assert_eq!(MailBodies::tokenised_body(&persona.store, s.identity.as_bytes()), Some(restored.clone()));
    assert_eq!(original(&persona.store, &s), m, "rewriting the body changed the original");
    let reopened = MailStore::open(&device.base(), A, MAIL_KEY_A).expect("the store opens again");
    assert_eq!(reopened.body(&s.identity), Some(StoredBody::Tokenised(restored)), "the rewritten body is not kept");
    assert_eq!(original(&reopened, &s), m);

    // A message « not scanned », and one the store does not list.
    let failing = FakeIngest::failing(&[EMAIL_VALUE, IBAN_VALUE]);
    one.deliver(USER_ONE, "INBOX", &mail_with_body("lsb rewrite not scanned", BODY, 2), ago(2));
    let mut account = ingested(persona.account(one, USER_ONE), failing);
    account.sync().await;
    let n = the_stored(&persona.store, "lsb rewrite not scanned");
    assert_eq!(persona.store.body(&n.identity), Some(StoredBody::NotScanned), "precondition: not scanned");
    assert_eq!(MailBodies::tokenised_body(&persona.store, n.identity.as_bytes()), None, "a body « not scanned » is given as tokenised");
    assert!(MailBodies::rewrite_body(&persona.store, n.identity.as_bytes(), "anything").is_err(), "a body « not scanned » was rewritten");
    assert_eq!(persona.store.body(&n.identity), Some(StoredBody::NotScanned));
    let unknown = [0x11u8; 32];
    assert_eq!(MailBodies::tokenised_body(&persona.store, &unknown), None);
    assert!(MailBodies::rewrite_body(&persona.store, &unknown, "anything").is_err(), "a message the store does not list was written");
}
