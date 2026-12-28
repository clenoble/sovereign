//! **CM24's mends in v0.0.15, first step: a verdict is judged again when the rule changes** (spec ch. 13,
//! *Email, read-only — contract (C-COMMS)*, CM24, « Its mends in v0.0.15, first step », spec v2.0.264).
//!
//! « **A verdict is judged again when the rule changes.** Each kept message records the version of the
//! rule that judged its sender. When the store is next opened under a newer rule, every message judged
//! by an older one is judged again from the message as kept (its original is kept sealed, CM8), nothing
//! fetched again, and it moves where its new verdict puts it: into its contact's messages, or into « Not
//! recognized », with the contact stub, the order (CM18) and the rules' filing (CM17) following. A
//! message whose original cannot be opened is not verified, and counted in the log: after the opening,
//! every kept message is judged by the current rule or is not verified (decision made by Claude Fable
//! 5.2 (2026-12-09), based on principles set by the project owner (2026-11-14)).
//! - **No verdict of an older rule is used:** the inbox shows the store's messages once they are judged
//!   again, and says the wait meanwhile, as a wait is said (C-WAIT); nothing else (the assistant's
//!   provenance, CM11; a document made of a message) reads a verdict before it is.
//! - **An opening cut short resumes:** the version is kept per message, so a store closed half judged
//!   judges the rest at its next opening, and none twice.
//! Through v0.0.14 a verdict was judged once, at the fetch. »
//!
//! **What this file holds** (CM24's « Its tests », the line « a store with messages judged by an older
//! rule, opened under the new one »):
//! - each message judged by an older rule is judged again from its kept original: a sender verified
//!   before and not now leaves its contact for « not verified », its address kept; one not verified
//!   before and verified now becomes its contact's; the contact stubs, the inbox's entries and order
//!   (CM18), the rules' filing (CM17) and the assistant's provenance (CM11) follow; nothing is fetched
//!   again; the new verdicts are kept across a later opening;
//! - an original that cannot be opened leaves its message not verified, and its stub goes;
//! - from the opening on, no reader of the store (its messages, its contact stubs, the inbox, the
//!   filing, the assistant's provenance) gives a verdict of the older rule, before the judging ends as
//!   after;
//! - a message judged by the current rule is not judged again; a store half judged judges the rest at
//!   its next opening; a message judged again once is not judged again at the opening after;
//! - **the second step** (spec v2.0.296, decided by the project owner, 2026-12-11): a message the first
//!   step's rule verified through a provider's line under a foreign topmost `Authentication-Results` line,
//!   its record carrying the first step's version, is judged again at the next opening and is not verified
//!   (`cm24_second_step_a_message_judged_under_the_first_steps_rule_is_judged_again`; the position itself is
//!   held in `cm24_second_step_position.rs`).
//!
//! **How a store « judged by an older rule » is made.** The engine fetches the mails (today's code), the
//! store is closed, and its index is read and written again under the persona's key, as the store seals
//! it (`MailStore::open`'s derivation and associated data, read in `src/mail/mod.rs`): each message
//! meant as judged by the older rule keeps only the fields a v0.0.14 store's message has (the names of
//! `KeptRecord` at spec v2.0.264, the version then recorded nowhere), and its sender is set to the
//! verdict v0.0.14's rule gives its mail. A store kept by v0.0.14 is exactly such a store: through
//! v0.0.14 no message recorded a rule version. A message meant as judged by the current rule keeps every
//! field the code wrote, whatever its name, and only its verdict is changed, so that a judging again
//! would show.
//!
//! **Readings of these tests', not the contract's words** (the implementer may report one as wrong, not
//! edit it):
//! - **« When the store is next opened »** is `MailStore::open`: from its return on, the judging is done
//!   or under way without any other call, and the tests wait for it, within a bound, by reading the
//!   store. The account's provider is the one the store kept for it at its last fetch (its index's
//!   `providers`, the identifier a configuration names here).
//! - **What the older rule gave** is v0.0.14's verdict on each mail: a pass written inside a quoted
//!   string after a semicolon there was read as a result (« verified before and not now »); a result
//!   spelled `dmarc = pass` after a quoted string holding an escaped quote was not read (« not verified
//!   before and verified now »). The tests write these verdicts into the index themselves, so they hold
//!   with today's code as with tomorrow's.
//! - **« Not verified » while the judging runs.** « After the opening, every kept message is judged by
//!   the current rule or is not verified »: a reader may give a message not yet judged again as not
//!   verified, or not give it, but never give a verdict that says verified unless the current rule says
//!   so. A verdict that says not verified where the current rule verifies is allowed only until the
//!   judging ends.
//! - **« The order following »** is read on `MailStore::inbox`: its entries are the contact stubs (CM18),
//!   so a contact that only an older verdict made is not listed, and one the new verdict makes is, in
//!   CM18's order (favourites first).
//! - **The index is changed only while the store is closed**, and only after the judging the tests wait
//!   for is seen on disk, so that nothing the store still writes overwrites the change.
//!
//! **Not held here, and why:**
//! - « **counted in the log** »: the mail store has no log of its own and no seam reports such a count;
//!   the count is the host's to write, and no test here reads it.
//! - « **the inbox […] says the wait** »: the wait is drawn by the desktop shell, and nothing lets a test
//!   hold the judging while the inbox is drawn; the words of the wait are not in the contract. This file
//!   holds the store's side: no older verdict reaches any of its readers.
//! - « **a document made of a message** »: a document is made of a message by the shell; the store's side
//!   is held here (its readers give no older verdict).
//!
//! **The seams** (none new): `MailStore::{open, messages, contacts, inbox, filed, contact_identity}`,
//! `MailAdditions`, `mail_for_model::MailSource::search_mail`, `Sender`.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this
//! file. A test that looks wrong is reported, not worked around.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, OsRng, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use hmac::{Hmac, Mac};
use serde_json::{Map, Value};
use sha2::Sha256;
use sovereign_comms::mail::{Additions, ContactIdentity, MailStore, MessageIdentity, Sender};
use sovereign_comms::mail_for_model::{MailBody, MailProvenance, MailSource};

use crate::l4b_support::*;
use crate::support::*;

/// How long the tests wait for the judging again to end after an opening.
const JUDGING_BOUND: Duration = Duration::from_secs(30);
/// How long a verdict of the current rule is watched, after the judging ended, for a judging again.
const WATCH: Duration = Duration::from_secs(3);

// ---------------------------------------------------------------------------------------------
// The mails
// ---------------------------------------------------------------------------------------------

/// A mail the tests follow: its marker, its sender's address, and the verdicts of the older rule and of
/// the current one.
#[derive(Clone)]
struct Mail {
    marker: &'static str,
    address: &'static str,
    raw: Vec<u8>,
    /// v0.0.14's verdict on it: verified or not.
    older: bool,
    /// The current rule's verdict on it (CM24, the first step's mends), its original kept.
    current: bool,
}

/// Verified before, not now: v0.0.14 read the pass written inside a quoted string, after a semicolon
/// there; the standard's grammar reads one item.
fn shifty(marker: &'static str) -> Mail {
    let line = "Authentication-Results: mx.one.test; spf=pass reason=\"relayed; dmarc=pass header.from=shifty.example\" smtp.mailfrom=bounce@shifty.example";
    Mail { marker, address: "news@shifty.example", raw: received(marker, "Shifty <news@shifty.example>", &[line], ago(3)), older: true, current: false }
}

/// Not verified before, verified now: v0.0.14 lost its quotes after a quoted string holding an escaped
/// quote, and did not read `dmarc = pass`; the standard's grammar reads it.
fn steady(marker: &'static str) -> Mail {
    let line = "Authentication-Results: mx.one.test; x-note=none reason=\"a \\\"b\"; dmarc = pass header.from=steady.example";
    Mail { marker, address: "news@steady.example", raw: received(marker, "Steady <news@steady.example>", &[line], ago(3)), older: false, current: true }
}

/// Verified by both rules.
fn plain(marker: &'static str) -> Mail {
    let line = dmarc_pass("plain.example");
    Mail { marker, address: "news@plain.example", raw: received(marker, "Plain <news@plain.example>", &[&line], ago(2)), older: true, current: true }
}

/// Verified by both rules, its original to be made unreadable.
fn lost(marker: &'static str) -> Mail {
    let line = dmarc_pass("lost.example");
    Mail { marker, address: "news@lost.example", raw: received(marker, "Lost <news@lost.example>", &[&line], ago(2)), older: true, current: true }
}

/// Verified by neither: no line of the provider's.
fn stranger(marker: &'static str) -> Mail {
    Mail { marker, address: "x@stranger.example", raw: received(marker, "Stranger <x@stranger.example>", &[], ago(1)), older: false, current: false }
}

// ---------------------------------------------------------------------------------------------
// The store's index, read and written as the store seals it (src/mail/mod.rs)
// ---------------------------------------------------------------------------------------------

/// The fields of a message's record in a store kept by v0.0.14 (`KeptRecord` at spec v2.0.264).
const V0014_RECORD: [&str; 21] = [
    "identity",
    "account",
    "folders",
    "read_on_server",
    "hidden",
    "brought_back",
    "hidden_by_her",
    "claimed",
    "received",
    "sender",
    "body",
    "message_id",
    "answers",
    "received_at",
    "written_at",
    "recipients",
    "sent_by_her",
    "read_here",
    "subject",
    "attachment_names",
    "unsafe_to_read",
];

/// The fields of a v0.0.14 store's index.
const V0014_INDEX: [&str; 6] = ["cursors", "messages", "places", "too_large", "contacts", "providers"];

fn derive(key: &[u8; 32], label: &str) -> [u8; 32] {
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(key).expect("HMAC takes any key length");
    mac.update(label.as_bytes());
    mac.finalize().into_bytes().into()
}

fn store_dir(base: &Path) -> PathBuf {
    base.join("mail_store")
}

fn associated(file: &str) -> Vec<u8> {
    format!("sovereign mail store v1, primary, {file}").into_bytes()
}

fn seal_key() -> [u8; 32] {
    derive(&MAIL_KEY_A, "sovereign mail store sealing key v1")
}

/// The persona's index, opened with her key.
fn read_index(base: &Path) -> Value {
    let bytes = std::fs::read(store_dir(base).join("index.sealed")).expect("setup: the store's index is on disk");
    let (nonce, sealed) = bytes.split_at(24);
    let clear = XChaCha20Poly1305::new(&seal_key().into())
        .decrypt(XNonce::from_slice(nonce), Payload { msg: sealed, aad: &associated("index.sealed") })
        .expect("setup: the index opens with the persona's key, as the store seals it");
    serde_json::from_slice(&clear).expect("setup: the index is JSON")
}

/// The persona's index, sealed again with her key.
fn write_index(base: &Path, index: &Value) {
    let clear = serde_json::to_vec(index).unwrap();
    let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
    let sealed = XChaCha20Poly1305::new(&seal_key().into())
        .encrypt(&nonce, Payload { msg: &clear, aad: &associated("index.sealed") })
        .unwrap();
    let mut out = nonce.to_vec();
    out.extend_from_slice(&sealed);
    std::fs::write(store_dir(base).join("index.sealed"), out).expect("setup: the index is written again");
}

fn record_of<'a>(index: &'a mut Value, id: &MessageIdentity) -> &'a mut Map<String, Value> {
    let want = serde_json::to_value(id).unwrap();
    index["messages"]
        .as_array_mut()
        .expect("setup: the index lists its messages")
        .iter_mut()
        .find(|r| r["identity"] == want)
        .and_then(Value::as_object_mut)
        .expect("setup: the index holds the message's record")
}

/// The message's record as a v0.0.14 store kept it: the fields v0.0.14 wrote, no other.
fn as_kept_by_v0014(index: &mut Value, id: &MessageIdentity) {
    record_of(index, id).retain(|k, _| V0014_RECORD.contains(&k.as_str()));
}

/// The index's own fields as a v0.0.14 store kept them.
fn index_as_v0014(index: &mut Value) {
    index.as_object_mut().expect("setup: the index is an object").retain(|k, _| V0014_INDEX.contains(&k.as_str()));
}

/// The message's verdict, as received and as shown (her own mail is not among these).
fn set_sender(index: &mut Value, id: &MessageIdentity, sender: &Sender) {
    let s = serde_json::to_value(sender).unwrap();
    let r = record_of(index, id);
    r.insert("received".into(), s.clone());
    r.insert("sender".into(), s);
}

fn set_stubs(index: &mut Value, stubs: &[(ContactIdentity, String)]) {
    index["contacts"] = serde_json::to_value(stubs).unwrap();
}

fn sender_on_disk(base: &Path, id: &MessageIdentity) -> Option<Value> {
    let mut index = read_index(base);
    let want = serde_json::to_value(id).unwrap();
    let found = index["messages"].as_array_mut()?.iter().find(|r| r["identity"] == want)?.get("sender").cloned();
    found
}

/// The verdict a mail's sender has, verified or not, as the store's `Sender` writes it.
fn verdict_as_sender(store: &MailStore, m: &Mail, verified: bool) -> Sender {
    if verified {
        Sender::Contact(store.contact_identity(m.address))
    } else {
        Sender::NotVerified { address: Some(m.address.to_string()) }
    }
}

/// Every message's original file, named by its identity as the store names it.
fn original_file(base: &Path, id: &MessageIdentity) -> PathBuf {
    let hex: String = id.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
    store_dir(base).join(format!("m-{hex}.sealed"))
}

// ---------------------------------------------------------------------------------------------
// What the store's readers give
// ---------------------------------------------------------------------------------------------

/// One reading of every reader of the store.
struct Seen {
    senders: BTreeMap<MessageIdentity, Sender>,
    stubs: BTreeSet<String>,
    /// The inbox's entries, in its order.
    inbox: Vec<String>,
    /// The thread each followed message is filed in.
    filed: BTreeMap<MessageIdentity, Option<String>>,
    /// The assistant's provenance of each message it is given, by marker.
    provenance: BTreeMap<String, MailProvenance>,
}

fn look(store: &MailStore, additions: &Additions, mails: &[(MessageIdentity, Mail)]) -> Seen {
    let senders = store.messages().into_iter().map(|m| (m.identity, m.sender)).collect();
    let stubs = store.contacts().into_iter().map(|c| c.address).collect();
    let inbox = store.inbox(additions, chrono::Utc::now()).entries.into_iter().map(|e| e.address).collect();
    let filed = mails.iter().map(|(id, _)| (id.clone(), store.filed(additions, id))).collect();
    let mut provenance = BTreeMap::new();
    for found in store.search_mail("") {
        let text = match &found.body {
            MailBody::Tokenised(t) | MailBody::NotScanned(t) | MailBody::InPlace(t) => t.clone(),
        };
        for (_, m) in mails {
            if text.contains(m.marker) {
                provenance.insert(m.marker.to_string(), found.provenance.clone());
            }
        }
    }
    Seen { senders, stubs, inbox, filed, provenance }
}

/// Whether a reading gives `m` a verdict that says verified.
fn says_verified(seen: &Seen, id: &MessageIdentity, m: &Mail) -> bool {
    matches!(seen.senders.get(id), Some(Sender::Contact(_)))
        || seen.stubs.contains(m.address)
        || seen.inbox.iter().any(|a| a == m.address)
        || matches!(seen.provenance.get(m.marker), Some(MailProvenance::Verified))
}

/// From the opening on, at every reading: no message is said verified unless the current rule verifies
/// it (`unreadable`: its original cannot be opened, so it is not verified).
fn assert_no_older_verdict(seen: &Seen, mails: &[(MessageIdentity, Mail)], unreadable: &[MessageIdentity], when: &str) {
    for (id, m) in mails {
        let may_be_verified = m.current && !unreadable.contains(id);
        if !may_be_verified {
            assert!(
                !says_verified(seen, id, m),
                "{when}: {} is said verified, a verdict the current rule does not give (sender {:?}, stubs {:?}, inbox {:?}, provenance {:?})",
                m.marker,
                seen.senders.get(id),
                seen.stubs,
                seen.inbox,
                seen.provenance.get(m.marker)
            );
        }
    }
}

/// Whether the readers give every message the current rule's verdict.
fn all_judged(store: &MailStore, seen: &Seen, mails: &[(MessageIdentity, Mail)], unreadable: &[MessageIdentity]) -> bool {
    mails.iter().all(|(id, m)| {
        if unreadable.contains(id) {
            // Its original cannot be opened: not verified, whatever address the store still shows.
            return matches!(seen.senders.get(id), Some(Sender::NotVerified { .. }));
        }
        seen.senders.get(id) == Some(&verdict_as_sender(store, m, m.current))
    })
}

/// Reads the store until every followed message has the current rule's verdict, checking at every
/// reading that no older verdict is given; fails at the bound.
async fn until_judged(store: &MailStore, additions: &Additions, mails: &[(MessageIdentity, Mail)], unreadable: &[MessageIdentity]) -> Seen {
    let start = Instant::now();
    loop {
        let seen = look(store, additions, mails);
        assert_no_older_verdict(&seen, mails, unreadable, "after the opening");
        if all_judged(store, &seen, mails, unreadable) {
            return seen;
        }
        if start.elapsed() > JUDGING_BOUND {
            let got: Vec<String> = mails.iter().map(|(id, m)| format!("  {}: {:?}", m.marker, seen.senders.get(id))).collect();
            panic!(
                "{} s after the store was opened under the current rule, its messages judged by the older rule are not judged again:\n{}",
                JUDGING_BOUND.as_secs(),
                got.join("\n")
            );
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Waits until the index on disk holds, for `id`, the verdict `sender`, so that the store is closed only
/// once what it judged is kept.
async fn until_kept(base: &Path, id: &MessageIdentity, sender: &Sender, what: &str) {
    let want = serde_json::to_value(sender).unwrap();
    let start = Instant::now();
    while sender_on_disk(base, id).as_ref() != Some(&want) {
        assert!(start.elapsed() < JUDGING_BOUND, "{what}: its new verdict is not kept in the store's index");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    // A moment more, for anything the store still writes after its last verdict.
    tokio::time::sleep(Duration::from_millis(300)).await;
}

/// The fetched mails' identities, in the order given.
fn fetched(store: &MailStore, mails: Vec<Mail>) -> Vec<(MessageIdentity, Mail)> {
    mails.into_iter().map(|m| (the_stored(store, m.marker).identity, m)).collect()
}

// ---------------------------------------------------------------------------------------------
// The tests
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_mends_a_store_judged_by_an_older_rule_is_judged_again_at_its_opening() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm24-judged-again", &servers);
    let base = device.base();
    let mails = vec![
        shifty("cm24 again shifty"),
        steady("cm24 again steady"),
        plain("cm24 again plain"),
        lost("cm24 again lost"),
        stranger("cm24 again stranger"),
    ];
    for m in &mails {
        one.deliver(USER_ONE, "INBOX", &m.raw, ago(1));
    }
    let persona = device.persona(A, MAIL_KEY_A);
    let db = persona.db.clone();
    {
        let mut account = persona.account_verified_by(one, USER_ONE, PROVIDER_ONE);
        account.sync().await;
    }
    let mails = fetched(&persona.store, mails);
    let [shifty, steady, plain, lost, _stranger] = [0, 1, 2, 3, 4].map(|i| mails[i].clone());
    let unreadable = vec![lost.0.clone()];

    // Her additions: a rule for Shifty's contact and one for Steady's (CM17); Shifty and Plain her
    // favourites (CM18). They are hers, in the graph store, and outlive the mail store's closing.
    let additions = additions_over(db.clone());
    let shifty_thread = thread(db.as_ref(), "Shifty's letters").await;
    let steady_thread = thread(db.as_ref(), "Steady's letters").await;
    let shifty_contact = persona.store.contact_identity(shifty.1.address);
    let steady_contact = persona.store.contact_identity(steady.1.address);
    let plain_contact = persona.store.contact_identity(plain.1.address);
    additions.file_contact(&shifty_contact, &shifty_thread).await.unwrap();
    additions.file_contact(&steady_contact, &steady_thread).await.unwrap();
    additions.set_favourite(&shifty_contact, true).await.unwrap();
    additions.set_favourite(&plain_contact, true).await.unwrap();
    let mine = read(&additions).await;

    // The store as v0.0.14 kept it: every message judged by v0.0.14's rule, nothing recording a version.
    let older: Vec<(ContactIdentity, String)> = mails
        .iter()
        .filter(|(_, m)| m.older)
        .map(|(_, m)| (persona.store.contact_identity(m.address), m.address.to_string()))
        .collect();
    let senders_before: Vec<(MessageIdentity, Sender)> =
        mails.iter().map(|(id, m)| (id.clone(), verdict_as_sender(&persona.store, m, m.older))).collect();
    drop(persona);
    let mut index = read_index(&base);
    index_as_v0014(&mut index);
    for (id, sender) in &senders_before {
        as_kept_by_v0014(&mut index, id);
        set_sender(&mut index, id, sender);
    }
    set_stubs(&mut index, &older);
    write_index(&base, &index);
    // Lost's original no longer opens with her key.
    std::fs::write(original_file(&base, &lost.0), b"not a sealed original").expect("setup: the original is overwritten");
    let commands_before = one.commands().len();

    // Opened under the current rule.
    let store = MailStore::open(&base, A, MAIL_KEY_A).expect("the store kept by v0.0.14 opens");
    let seen = until_judged(&store, &mine, &mails, &unreadable).await;

    // Shifty, verified before and not now: not verified, its address kept; its stub, its inbox entry, its
    // rule's filing and the assistant's « verified » gone.
    assert_eq!(seen.senders[&shifty.0], Sender::NotVerified { address: Some(shifty.1.address.into()) }, "Shifty's verdict");
    assert!(!seen.stubs.contains(shifty.1.address), "Shifty's contact stub stayed: {:?}", seen.stubs);
    assert_eq!(seen.filed[&shifty.0], None, "the rule for Shifty's contact still files a sender no longer verified (CM17)");
    assert!(
        matches!(seen.provenance.get(shifty.1.marker), Some(MailProvenance::NotVerified { .. })),
        "the assistant is not told Shifty's sender is not verified (CM11): {:?}",
        seen.provenance.get(shifty.1.marker)
    );
    // Steady, not verified before and verified now: its contact's, with its stub, its entry, its rule.
    assert_eq!(seen.senders[&steady.0], Sender::Contact(steady_contact.clone()), "Steady's verdict");
    assert!(seen.stubs.contains(steady.1.address), "Steady's contact stub is not made: {:?}", seen.stubs);
    assert_eq!(seen.filed[&steady.0], Some(steady_thread.clone()), "the rule for Steady's contact does not file its message (CM17)");
    assert_eq!(seen.provenance.get(steady.1.marker), Some(&MailProvenance::Verified), "the assistant is not told Steady's sender is verified (CM11)");
    // Plain, verified by both; Lost, whose original cannot be opened: not verified, its stub gone.
    assert_eq!(seen.senders[&plain.0], Sender::Contact(plain_contact.clone()), "Plain's verdict");
    assert!(matches!(seen.senders[&lost.0], Sender::NotVerified { .. }), "a message whose original cannot be opened is not « not verified »: {:?}", seen.senders[&lost.0]);
    assert!(!seen.stubs.contains(lost.1.address), "the stub of a message whose original cannot be opened stayed: {:?}", seen.stubs);
    // The order (CM18): the contacts the new verdicts make, her favourite first; nothing else.
    assert_eq!(
        seen.inbox,
        vec![plain.1.address.to_string(), steady.1.address.to_string()],
        "the inbox's entries do not follow the new verdicts in CM18's order"
    );
    assert_eq!(seen.stubs, BTreeSet::from([plain.1.address.to_string(), steady.1.address.to_string()]), "the contact stubs");
    // Nothing fetched again: the server heard nothing since the store was opened.
    assert_eq!(one.commands().len(), commands_before, "the server was asked something while the store was judged again");

    // Kept: at the next opening, the same verdicts, from the first reading on.
    until_kept(&base, &steady.0, &Sender::Contact(steady_contact.clone()), "Steady").await;
    drop(store);
    let again = MailStore::open(&base, A, MAIL_KEY_A).expect("the store opens again");
    let first = look(&again, &mine, &mails);
    assert!(
        all_judged(&again, &first, &mails, &unreadable),
        "the verdicts judged again are not kept across an opening: {:?}",
        mails.iter().map(|(id, m)| (m.marker, first.senders.get(id).cloned())).collect::<Vec<_>>()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_mends_a_store_half_judged_judges_the_rest_and_none_twice() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm24-half-judged", &servers);
    let base = device.base();
    let mails = vec![
        shifty("cm24 half shifty"),
        steady("cm24 half steady"),
        plain("cm24 half plain, judged by the current rule"),
        stranger("cm24 half stranger, judged by the current rule"),
    ];
    for m in &mails {
        one.deliver(USER_ONE, "INBOX", &m.raw, ago(1));
    }
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    let mails = fetched(&persona.store, mails);
    let [shifty, steady, plain, stranger] = [0, 1, 2, 3].map(|i| mails[i].clone());
    let mine = Additions::default();

    // Half judged: Shifty and Steady as v0.0.14 kept them, with v0.0.14's verdicts; Plain and Stranger as
    // the current code kept them, every field it wrote kept, their verdicts changed to ones the current
    // rule does not give, so that a judging again would show.
    let shifty_older = verdict_as_sender(&persona.store, &shifty.1, true);
    let steady_older = verdict_as_sender(&persona.store, &steady.1, false);
    let plain_kept = Sender::NotVerified { address: Some(plain.1.address.into()) };
    let stranger_kept = Sender::Contact(persona.store.contact_identity(stranger.1.address));
    let stubs = vec![
        (persona.store.contact_identity(shifty.1.address), shifty.1.address.to_string()),
        (persona.store.contact_identity(stranger.1.address), stranger.1.address.to_string()),
    ];
    drop(persona);
    let mut index = read_index(&base);
    for (id, sender) in [(&shifty.0, &shifty_older), (&steady.0, &steady_older)] {
        as_kept_by_v0014(&mut index, id);
        set_sender(&mut index, id, sender);
    }
    set_sender(&mut index, &plain.0, &plain_kept);
    set_sender(&mut index, &stranger.0, &stranger_kept);
    set_stubs(&mut index, &stubs);
    write_index(&base, &index);

    // The next opening judges the rest (Shifty and Steady) and not the two judged by the current rule.
    let store = MailStore::open(&base, A, MAIL_KEY_A).expect("the store half judged opens");
    let rest = vec![shifty.clone(), steady.clone()];
    until_judged(&store, &mine, &rest, &[]).await;
    let start = Instant::now();
    while start.elapsed() < WATCH {
        let seen = look(&store, &mine, &mails);
        assert_eq!(seen.senders.get(&plain.0), Some(&plain_kept), "a message judged by the current rule was judged again (Plain)");
        assert_eq!(seen.senders.get(&stranger.0), Some(&stranger_kept), "a message judged by the current rule was judged again (Stranger)");
        assert!(seen.stubs.contains(stranger.1.address), "the stub of a message judged by the current rule went: {:?}", seen.stubs);
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    // None twice: Shifty and Steady, judged again at that opening, are not judged again at the next one.
    // Their verdicts are changed once more, every field the store wrote kept, so that a third judging
    // would show.
    let shifty_new = verdict_as_sender(&store, &shifty.1, false);
    let steady_new = verdict_as_sender(&store, &steady.1, true);
    until_kept(&base, &shifty.0, &shifty_new, "Shifty").await;
    until_kept(&base, &steady.0, &steady_new, "Steady").await;
    drop(store);
    let mut index = read_index(&base);
    set_sender(&mut index, &shifty.0, &shifty_older);
    set_sender(&mut index, &steady.0, &steady_older);
    write_index(&base, &index);
    let store = MailStore::open(&base, A, MAIL_KEY_A).expect("the store opens once more");
    let start = Instant::now();
    while start.elapsed() < WATCH {
        let senders: BTreeMap<MessageIdentity, Sender> = store.messages().into_iter().map(|m| (m.identity, m.sender)).collect();
        assert_eq!(senders.get(&shifty.0), Some(&shifty_older), "a message judged again at one opening was judged again at the next (Shifty)");
        assert_eq!(senders.get(&steady.0), Some(&steady_older), "a message judged again at one opening was judged again at the next (Steady)");
        assert_eq!(senders.get(&plain.0), Some(&plain_kept), "a message judged by the current rule was judged again (Plain)");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

// ---------------------------------------------------------------------------------------------
// The second step (spec v2.0.296): a message judged under the first step's rule is judged again
// ---------------------------------------------------------------------------------------------

/// The version the first step's rule recorded on each kept message (`VERDICT_RULE` at spec v2.0.264 to
/// v2.0.295). The second step moves it; a message that records this one was judged by the first step.
const FIRST_STEPS_RULE: u64 = 2;

/// Verified under the first step's rule, not under the second's: the provider's line, with a DMARC pass,
/// stands under a topmost `Authentication-Results` line of another identifier. The first step read the
/// topmost line bearing the provider's identifier wherever it stood; the second reads only the topmost
/// `Authentication-Results` field (CM24, decided by the project owner, 2026-12-11).
fn lowered(marker: &'static str) -> Mail {
    let foreign = "Authentication-Results: mx.example.test;\r\n\tdmarc=none header.from=lowered.example";
    let provider = dmarc_pass("lowered.example");
    Mail {
        marker,
        address: "news@lowered.example",
        raw: received(marker, "Lowered <news@lowered.example>", &[foreign, provider.as_str()], ago(3)),
        older: true,
        current: false,
    }
}

/// CM24's tests, the second step's position: « a message judged under the first step's rule is judged
/// again ». The store as the first step kept it: every field the code wrote, the rule's version set to the
/// first step's, and the verdict that rule gave (Lowered verified, its contact's stub made). At the next
/// opening under the second step's rule, Lowered is judged again from its kept original: not verified,
/// its address kept, its stub gone. Plain, judged by the current rule, keeps its verdict.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_second_step_a_message_judged_under_the_first_steps_rule_is_judged_again() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm24-second-step-again", &servers);
    let base = device.base();
    let mails = vec![lowered("cm24 second step lowered"), plain("cm24 second step plain")];
    for m in &mails {
        one.deliver(USER_ONE, "INBOX", &m.raw, ago(1));
    }
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    let mails = fetched(&persona.store, mails);
    let [lowered, plain] = [0, 1].map(|i| mails[i].clone());
    let mine = Additions::default();

    // Lowered as the first step kept it: its verdict, verified, and the first step's version; its stub made.
    let lowered_first = verdict_as_sender(&persona.store, &lowered.1, true);
    let plain_kept = verdict_as_sender(&persona.store, &plain.1, true);
    let stubs = vec![
        (persona.store.contact_identity(lowered.1.address), lowered.1.address.to_string()),
        (persona.store.contact_identity(plain.1.address), plain.1.address.to_string()),
    ];
    drop(persona);
    let mut index = read_index(&base);
    set_sender(&mut index, &lowered.0, &lowered_first);
    record_of(&mut index, &lowered.0).insert("rule".into(), Value::from(FIRST_STEPS_RULE));
    set_sender(&mut index, &plain.0, &plain_kept);
    set_stubs(&mut index, &stubs);
    write_index(&base, &index);

    // Opened under the second step's rule: Lowered is judged again, Plain is not.
    let store = MailStore::open(&base, A, MAIL_KEY_A).expect("the store kept by the first step opens");
    let seen = until_judged(&store, &mine, std::slice::from_ref(&lowered), &[]).await;
    assert_eq!(
        seen.senders[&lowered.0],
        Sender::NotVerified { address: Some(lowered.1.address.into()) },
        "CM24 (second step): a message the first step's rule verified through a provider's line under a foreign topmost \
         line is not judged again as not verified"
    );
    assert!(!seen.stubs.contains(lowered.1.address), "Lowered's contact stub stayed: {:?}", seen.stubs);
    assert_eq!(seen.senders.get(&plain.0), Some(&plain_kept), "Plain, verified by both rules, lost its verdict");
}
