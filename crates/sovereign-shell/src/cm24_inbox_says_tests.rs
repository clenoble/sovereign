//! **The inbox says a store is judged again** (spec ch. 13, *Email, read-only — contract (C-COMMS)*,
//! CM24, « Its mends in v0.0.15, first step », spec v2.0.264).
//!
//! « **No verdict of an older rule is used:** while a store is judged again, the inbox shows none of its
//! messages, and nothing else (the assistant's provenance, CM11; a document made of a message) reads a
//! verdict before it is judged again.
//! **The inbox says it,** where it says what Sovereign does with mail (CM27: drawn under « Fetch mail »,
//! each sentence its own status in the tree, taking no focus), and only when there is something to judge
//! again: « Checking the senders of your mail again, by an updated rule. Your messages are kept and will
//! show when it is done. » When it ends and some kept messages could not be opened, it says so once, in
//! the same place: « 3 messages could not be checked again: their sender is shown as not verified. »
//! (« 1 message could not be checked again: its sender is shown as not verified. »). What is set aside is
//! shown to the person; a line of the shell's own log may stand beside it. Decision made by Claude Fable
//! 5.2 (2026-12-09), based on principles set by the project owner (2026-11-14). »
//!
//! **What this file holds** (CM24's « Its tests », the line « a store with messages judged by an older
//! rule, opened under the new one »: « the inbox shows no message before the judging ends, and says the
//! first sentence meanwhile, in the place and the tree's status of CM27, and only then; when originals
//! could not be opened, the second sentence with their number, singular and plural »):
//! - an ordinary opening of the store (nothing judged by an older rule) never says the first sentence;
//! - a store kept by v0.0.14, opened, its judging held: every frame drawn while it is held shows none of
//!   its messages and draws the first sentence under « Fetch mail », its own status, word for word, taking
//!   no focus, and at least one frame is drawn while held; let go, no frame shows a message by a verdict
//!   the current rule does not give; while none shows, the first sentence is drawn under « Fetch mail » and
//!   is its own status, taking no focus; once the messages show, the first sentence is gone, drawn nowhere
//!   and no status;
//! - when the judging ends and kept originals could not be opened, the second sentence, with their
//!   number, three and one, drawn under « Fetch mail », its own status, heard once, taking no focus;
//!   never said when every original opened.
//!
//! **How a store « judged by an older rule » is made** (as the engine's own tests make it,
//! `sovereign-comms/tests/mail_engine/cm24_mends_judged_again.rs`): the mail is fetched from the engine's
//! recording IMAP server on loopback behind the persona's gate, as `rc1_mends_mail_tests.rs` fetches it;
//! the persona's mail host is closed (the switch turned off, which closes it as a lock does); the store's
//! index is read and sealed again under the persona's key, as the store seals it, each message keeping only
//! the fields a v0.0.14 store's message has (the names of its record at spec v2.0.264, no rule version
//! recorded), its sender set to the verdict v0.0.14's rule gives its mail, and the contact stubs to the
//! senders that verdict verifies. An original that cannot be opened is one whose sealed file is overwritten
//! with bytes that are not a sealed original. Then the host is opened again (the switch turned on), which
//! is what the shell does at every unlock: « When the store is next opened ».
//!
//! **Readings of these tests', not the contract's words** (the implementer may report one as wrong, not
//! edit it):
//! - **« Shows none of its messages »**: no entry of the inbox's list for one of the store's senders (a
//!   contact's entry naming its address) and no « Not recognized » entry, in the tree's list items and in
//!   what the inbox draws. A store with messages and no entry shown is read as a store being judged.
//! - **« While it runs »** is held now, by the store's hold (`App::mail_judging_hold`, see below): the
//!   first test holds the judging from the store's opening until it lets it go, and every frame it draws
//!   while held is a frame during the judging, with no frame excepted: it shows none of the store's
//!   messages, and draws the first sentence under « Fetch mail » and holds it as its own status, word for
//!   word, taking no focus. Once the hold is let go, and in the two other tests, which do not hold it, read
//!   on the states a test can see, at every frame: (a) a frame that shows any of the store's messages shows
//!   them all, by the current rule's verdicts, and does not draw the first sentence nor hold it as a
//!   status; (b) a frame that shows
//!   none of them draws the first sentence under « Fetch mail » and holds it as its own status, except at
//!   most `LAG_FRAMES` frames in all (the frame the judging starts or ends in, before the shell has read
//!   it). From the return of `App::install_mail_host`, the store is open and its judging done or under way,
//!   as the engine's tests read « when the store is next opened ».
//! - **« Meanwhile »** is read as « only while it runs »: once the messages show, the first sentence is
//!   drawn nowhere and is no status (it says « will show when it is done »). CM27's sentences otherwise go
//!   only at the next fetch, the next gesture that says one, or the inbox's close; this one goes when what
//!   it says is over.
//! - **« Only when there is something to judge again »**: after an ordinary opening, the first sentence is
//!   never drawn, never a status, never heard, over `WATCH` of frames, the store's messages shown.
//! - **« Drawn under « Fetch mail » »** as `c_comms_mail_screens_tests.rs` reads it: drawn once, as one
//!   text, starting inside the inbox, its top at or below the bottom of the drawn « Fetch mail ».
//! - **« Its own status »**: a node of role `Status` with a live setting other than off, whose spoken name
//!   is the sentence, word for word, joined to nothing else. **« Read once »**: heard once over the run by
//!   the Windows adapter's rule (as C-SAY's and CM27's tests hear it). **« Taking no focus »**: the focus is
//!   never on its node, nor on any node of role `Status`.
//! - **« Says so once »**: the second sentence is heard once, and is one status, drawn once; it stays to be
//!   read (CM27) over `WATCH` of frames after it comes; it is never said in a frame that still says the
//!   first. **« With their number »**: three originals overwritten of five, « 3 messages … »; one of five,
//!   « 1 message … »; the other number's form is not said.
//! - **« Not said when every original opened »**: no status and no drawn text holds « could not be checked
//!   again », after an ordinary opening and after a judging where every original opened.
//!
//! **The hold**: the implementer offers `App::mail_judging_hold`, beside `mail_fetch_fault`, a no-op by
//! default; the store calls it on its judging thread before it judges anything, and only when there is
//! something to judge again. The first test sets it, before the host opens the store, to wait on a
//! channel; it waits, drawing nothing, until the hold is reached, then draws for `HELD` while held, then
//! lets it go and requires the messages to show by the current rule, and the sentence to go, within
//! `JUDGING_BOUND`. It prints how many frames fell while held. The two other tests do not hold the judging:
//! their sentence comes when the judging ends, and a judging that ends before the first frame they draw
//! still passes (a) and (b) with no frame during it; they print how many frames fell during it.
//!
//! **The seams** (they exist): those of `rc1_mends_mail_tests.rs` (`App::mail_gate_config`,
//! `App::mail_switch`, `App::install_mail_host`, `App::mail_host_installed`, `App::fetch_mail`, the
//! accounts, passwords and consents written in the persona's mail area before the host opens them,
//! `App::key_pressed`, `App::build_scene`, `App::build_a11y_tree`), `App::mail_judging_hold`, the record
//! of drawn text (`text::take_drawn`, `a11y_bounds::drawn`), `MailStore::{open, messages,
//! contact_identity}`.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this
//! file. A test that looks wrong is reported, not worked around.

#![allow(dead_code)]

use std::collections::HashMap;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use accesskit::{Live, NodeId, Role as AkRole, TreeUpdate};
use accesskit_consumer::{common_filter, FilterResult, Node as CNode, Tree, TreeChangeHandler};
use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, OsRng, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use serde_json::{Map, Value};
use sha2::Sha256;
use sovereign_ai::docs_host::testing;
use sovereign_comms::gate::{ConsentStore, GateConfig, PinnedProvider, Resolver, Roots, Server, Timeouts};
use sovereign_comms::mail::{AccountId, ContactIdentity, MailAccount, MailAccounts, MailCredentials, MailStore, MessageIdentity, PasswordChoice, Sender};
use sovereign_comms::EmailAccountConfig;
use sovereign_core::auth::PersonaKind;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::GraphDB;
use vello::kurbo::Rect;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::first_run_tests::{launch, profile, shut_runtime, CHILD_VAR, H, W};
use super::{App, WindowContent};
use crate::gate_support::{Ca, LOOPBACK};
use crate::imap_server::ImapServer;
use crate::text::{take_drawn, DrawnText};

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= the contract's words

const JUDGING: &str = "Checking the senders of your mail again, by an updated rule. Your messages are kept and will show when it is done.";

/// The second sentence, with the number of originals that could not be opened.
fn could_not(n: usize) -> String {
    if n == 1 {
        "1 message could not be checked again: its sender is shown as not verified.".to_string()
    } else {
        format!("{n} messages could not be checked again: their sender is shown as not verified.")
    }
}

/// What both forms of the second sentence hold.
const COULD_NOT_PART: &str = "could not be checked again";

const FETCH_MAIL: &str = "Fetch mail";
const NOT_RECOGNIZED: &str = "Not recognized";

/// « Not recognized »'s entry as the inbox names it (CM27).
fn not_recognized(n: usize) -> String {
    if n == 1 {
        format!("{NOT_RECOGNIZED}, 1 message")
    } else {
        format!("{NOT_RECOGNIZED}, {n} messages")
    }
}

// ======================================================================= bounds

/// How long the judging may take, from the opening, before the messages show.
const JUDGING_BOUND: Duration = Duration::from_secs(60);
/// How long a state is watched once reached (more than CM27's former 12 seconds is not needed here).
const WATCH: Duration = Duration::from_secs(4);
/// Frames, in all, that show none of the store's messages and do not say the first sentence: the frame the
/// judging starts in and the one it ends in, before the shell has read it, with room for one more each.
const LAG_FRAMES: usize = 4;
/// How long the first test draws while the judging is held, once the hold is reached.
const HELD: Duration = Duration::from_secs(4);

// ======================================================================= the fixture's mail (invented)

const HOST_ONE: &str = "imap.one.test";
const USER_ONE: &str = "person@one.test";
const PROVIDER_ONE: &str = "mx.one.test";
const PASSWORD: &str = "app-password-for-the-cm24-inbox-tests";

/// A mail the tests follow: its sender's address, its raw bytes, and the verdicts of v0.0.14's rule and of
/// the current one on it (its original kept).
#[derive(Clone)]
struct Mail {
    address: &'static str,
    raw: Vec<u8>,
    older: bool,
    current: bool,
}

fn ago_hours(h: i64) -> DateTime<Utc> {
    Utc::now() - chrono::Duration::hours(h)
}

/// A received mail whose `From` is `from`, with the header lines `above` written above every other line,
/// as receiving servers prepend theirs (the engine's tests' `received`).
fn received(marker: &str, from: &str, above: &[&str], date: DateTime<Utc>) -> Vec<u8> {
    let mut out = String::new();
    for line in above {
        out.push_str(line);
        out.push_str("\r\n");
    }
    out.push_str(&format!(
        "From: {from}\r\nTo: {USER_ONE}\r\nSubject: {marker}\r\nDate: {}\r\nMessage-ID: <{}@example.test>\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nThe body of {marker}.\r\n",
        date.to_rfc2822(),
        marker.replace(' ', "-")
    ));
    out.into_bytes()
}

/// The line her provider adds when the mail passed DMARC for `domain`.
fn dmarc_pass(domain: &str) -> String {
    format!(
        "Authentication-Results: {PROVIDER_ONE};\r\n\tdkim=pass header.d={domain} header.s=s1;\r\n\tspf=pass smtp.mailfrom=bounces@{domain};\r\n\tdmarc=pass (p=REJECT) header.from={domain}"
    )
}

/// Verified before, not now: v0.0.14 read the pass written inside a quoted string, after a semicolon there;
/// the standard's grammar reads one item.
fn shifty() -> Mail {
    let line = "Authentication-Results: mx.one.test; spf=pass reason=\"relayed; dmarc=pass header.from=shifty.example\" smtp.mailfrom=bounce@shifty.example";
    Mail { address: "news@shifty.example", raw: received("cm24 inbox shifty", "Shifty <news@shifty.example>", &[line], ago_hours(3)), older: true, current: false }
}

/// Not verified before, verified now: v0.0.14 lost its quotes after a quoted string holding an escaped
/// quote, and did not read `dmarc = pass`; the standard's grammar reads it.
fn steady() -> Mail {
    let line = "Authentication-Results: mx.one.test; x-note=none reason=\"a \\\"b\"; dmarc = pass header.from=steady.example";
    Mail { address: "news@steady.example", raw: received("cm24 inbox steady", "Steady <news@steady.example>", &[line], ago_hours(3)), older: false, current: true }
}

/// Verified by both rules, from `domain`.
fn verified(address: &'static str, domain: &str, marker: &str, hours: i64) -> Mail {
    let line = dmarc_pass(domain);
    let name = domain.split('.').next().unwrap_or(domain);
    Mail { address, raw: received(marker, &format!("{name} <{address}>"), &[&line], ago_hours(hours)), older: true, current: true }
}

fn plain() -> Mail {
    verified("news@plain.example", "plain.example", "cm24 inbox plain", 2)
}

/// Five mails verified by both rules, for the originals that cannot be opened.
fn five() -> Vec<Mail> {
    vec![
        verified("news@alpha.example", "alpha.example", "cm24 inbox alpha", 5),
        verified("news@bravo.example", "bravo.example", "cm24 inbox bravo", 4),
        verified("news@charlie.example", "charlie.example", "cm24 inbox charlie", 3),
        verified("news@delta.example", "delta.example", "cm24 inbox delta", 2),
        verified("news@echo.example", "echo.example", "cm24 inbox echo", 1),
    ]
}

// ======================================================================= the gate, the servers

#[derive(Clone, Default)]
struct Asked(Arc<Mutex<Vec<String>>>);

struct Names {
    answers: HashMap<String, Vec<IpAddr>>,
    asked: Asked,
}

#[async_trait::async_trait]
impl Resolver for Names {
    async fn resolve(&self, host: &str) -> std::io::Result<Vec<IpAddr>> {
        self.asked.0.lock().unwrap().push(host.to_string());
        self.answers
            .get(&host.to_ascii_lowercase())
            .cloned()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no test address"))
    }
}

fn gate_config(ca_der: Vec<u8>, answers: HashMap<String, Vec<IpAddr>>, asked: Asked) -> GateConfig {
    GateConfig {
        normal_roots: Roots::Only(vec![ca_der.clone()]),
        pinned: vec![PinnedProvider { hosts: vec![HOST_ONE.to_string()], roots: vec![ca_der] }],
        resolver: Arc::new(Names { answers, asked }),
        timeouts: Timeouts { resolve: Duration::from_secs(2), connect: Duration::from_secs(10), read: Duration::from_secs(20) },
        allow_loopback_for_tests: true,
        ..GateConfig::builtin()
    }
}

fn done(mut app: App) {
    shut_runtime(&mut app);
    std::mem::forget(app);
}

fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.build_scene(W, H);
    }
}

fn until(app: &mut App, secs: u64, mut cond: impl FnMut(&mut App) -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < end {
        app.build_scene(W, H);
        if cond(app) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    cond(app)
}

fn area() -> PathBuf {
    crate::comms::mail_area(PersonaKind::Primary).expect("the persona's mail area")
}

/// An account written in the persona's mail area, with her password and her consent, as the form leaves
/// them.
fn write_account(app: &App, host: &str, port: u16, user: &str, provider: Option<&str>, password: &str) {
    let key = store_key(app);
    let db = app.db.clone().expect("a store");
    let config =
        EmailAccountConfig { imap_host: host.to_string(), imap_port: port, smtp_host: String::new(), smtp_port: 0, username: user.to_string(), display_name: None };
    let id = AccountId::of(&config);
    MailAccounts::open(&area(), PersonaKind::Primary, key)
        .expect("setup: the accounts' configuration opens")
        .add(MailAccount { config, provider_identifier: provider.map(str::to_string), password: PasswordChoice::PerDevice })
        .expect("setup: the account is added");
    let creds = MailCredentials::open(&area(), PersonaKind::Primary, key, db).expect("setup: the passwords open");
    app.rt.block_on(creds.keep(&id, password, PasswordChoice::PerDevice)).expect("setup: her password is kept");
    let consent_key = app.account_key.as_ref().unwrap().derive_mail_consent_key();
    let consents = ConsentStore::open(&area(), PersonaKind::Primary, consent_key).expect("setup: the consents open");
    if consents.account_consent(&Server { host: host.to_string(), port }).is_none() {
        consents.add_account(Server { host: host.to_string(), port }).expect("setup: her consent is kept");
    }
}

fn unlocked(tag: &str) -> App {
    let mut app = App::new();
    app.test_view = Some((W, H));
    let store: Arc<EncryptedGraphDB> = app.rt.block_on(testing::encrypted_memory_store(tag));
    app.account_key = Some(testing::account_key());
    app.db = Some(store.clone() as Arc<dyn GraphDB>);
    app.persona = Some(PersonaKind::Primary);
    app.install_document_service(store);
    if let Some(task) = app.migration_task.take() {
        let _ = app.rt.block_on(task);
    }
    app.wizard = None;
    app.locked = false;
    app.load_workspace_now();
    frames(&mut app, 3);
    app.notice = None;
    app.delete_notice = None;
    app.windows.clear();
    app
}

/// The persona's mail store key, as the shell derives it at the unlock.
fn store_key(app: &App) -> [u8; 32] {
    app.account_key.as_ref().expect("an account key").derive_mail_store_key()
}

fn logouts(server: &ImapServer) -> usize {
    server.commands().iter().filter(|c| c.name == "LOGOUT").count()
}

/// Frames until no `LOGOUT` arrived for two seconds (at most two minutes).
fn quiet(app: &mut App, one: &ImapServer) {
    let end = Instant::now() + Duration::from_secs(120);
    let mut last = logouts(one);
    let mut since = Instant::now();
    while Instant::now() < end && since.elapsed() < Duration::from_secs(2) {
        frames(app, 1);
        std::thread::sleep(Duration::from_millis(15));
        let now = logouts(one);
        if now != last {
            last = now;
            since = Instant::now();
        }
    }
}

struct Fixture {
    app: App,
    one: ImapServer,
    /// Each mail with the identity the store gave it.
    mails: Vec<(MessageIdentity, Mail)>,
}

/// `mails` put on the server and fetched into the persona's store; the inbox not yet open.
fn with_mail(tag: &str, mails: Vec<Mail>) -> Fixture {
    let mut app = unlocked(tag);
    let ca = Ca::root("C-COMMS CM24 inbox Test Root", "C-COMMS CM24 inbox Test Authority");
    let one = app.rt.block_on(ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)));
    one.add_user(USER_ONE, PASSWORD);
    for m in &mails {
        one.deliver(USER_ONE, "INBOX", &m.raw, ago_hours(1));
    }
    write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE), PASSWORD);
    let der = ca.der();
    let mut answers = HashMap::new();
    answers.insert(HOST_ONE.to_string(), vec![LOOPBACK]);
    let asked = Asked::default();
    app.mail_gate_config = Arc::new(move || gate_config(der.clone(), answers.clone(), asked.clone()));
    app.mail_switch = true;
    app.install_mail_host();
    assert!(app.mail_host_installed(), "setup: mail is on, the persona's mail host is installed");
    let before = logouts(&one);
    app.fetch_mail();
    assert!(until(&mut app, 120, |_| logouts(&one) > before), "setup: the fetch reached the account and ended");
    let key = store_key(&app);
    assert!(
        until(&mut app, 180, |_| MailStore::open(&area(), PersonaKind::Primary, key).map(|s| s.messages().len()).unwrap_or(0) == mails.len()),
        "setup: the fetch stored every message the server holds ({})",
        mails.len()
    );
    quiet(&mut app, &one);
    frames(&mut app, 5);
    app.notice = None;
    // Each mail's identity, read while the store holds only what this code fetched (nothing to judge again).
    let store = MailStore::open(&area(), PersonaKind::Primary, key).expect("setup: the store opens");
    let mails = mails.into_iter().map(|m| (identity_of(&store, m.address), m)).collect();
    drop(store);
    Fixture { app, one, mails }
}

/// The identity of the one stored message from `address`, whatever its verdict at the fetch.
fn identity_of(store: &MailStore, address: &str) -> MessageIdentity {
    let contact = Sender::Contact(store.contact_identity(address));
    let found: Vec<MessageIdentity> = store
        .messages()
        .into_iter()
        .filter(|m| m.sender == contact || matches!(&m.sender, Sender::NotVerified { address: Some(a) } if a.eq_ignore_ascii_case(address)))
        .map(|m| m.identity)
        .collect();
    assert_eq!(found.len(), 1, "setup: one stored message from {address}");
    found.into_iter().next().unwrap()
}

// ======================================================================= the store's index, as the store seals it

/// The fields of a message's record in a store kept by v0.0.14 (its record at spec v2.0.264).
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

fn store_dir() -> PathBuf {
    area().join("mail_store")
}

fn index_path() -> PathBuf {
    store_dir().join("index.sealed")
}

fn associated(file: &str) -> Vec<u8> {
    format!("sovereign mail store v1, primary, {file}").into_bytes()
}

fn seal_key(app: &App) -> [u8; 32] {
    derive(&store_key(app), "sovereign mail store sealing key v1")
}

fn read_index(app: &App) -> Value {
    let bytes = std::fs::read(index_path()).expect("setup: the store's index is on disk");
    let (nonce, sealed) = bytes.split_at(24);
    let clear = XChaCha20Poly1305::new(&seal_key(app).into())
        .decrypt(XNonce::from_slice(nonce), Payload { msg: sealed, aad: &associated("index.sealed") })
        .expect("setup: the index opens with the persona's key, as the store seals it");
    serde_json::from_slice(&clear).expect("setup: the index is JSON")
}

fn write_index(app: &App, index: &Value) {
    let clear = serde_json::to_vec(index).unwrap();
    let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
    let sealed = XChaCha20Poly1305::new(&seal_key(app).into())
        .encrypt(&nonce, Payload { msg: &clear, aad: &associated("index.sealed") })
        .unwrap();
    let mut out = nonce.to_vec();
    out.extend_from_slice(&sealed);
    std::fs::write(index_path(), out).expect("setup: the index is written again");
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

/// The index as a v0.0.14 store kept it: every followed message judged by v0.0.14's rule, its record with
/// the fields v0.0.14 wrote and no other, and the stubs of the senders that rule verified.
fn as_kept_by_v0014(app: &App, mails: &[(MessageIdentity, Mail)]) {
    let key = store_key(app);
    let store = MailStore::open(&area(), PersonaKind::Primary, key).expect("setup: the store opens");
    let contact = |a: &str| store.contact_identity(a);
    let mut index = read_index(app);
    index.as_object_mut().expect("setup: the index is an object").retain(|k, _| V0014_INDEX.contains(&k.as_str()));
    let mut stubs: Vec<(ContactIdentity, String)> = Vec::new();
    for (id, m) in mails {
        let sender = if m.older { Sender::Contact(contact(m.address)) } else { Sender::NotVerified { address: Some(m.address.to_string()) } };
        if m.older {
            stubs.push((contact(m.address), m.address.to_string()));
        }
        let s = serde_json::to_value(&sender).unwrap();
        let r = record_of(&mut index, id);
        r.retain(|k, _| V0014_RECORD.contains(&k.as_str()));
        r.insert("received".into(), s.clone());
        r.insert("sender".into(), s);
    }
    index["contacts"] = serde_json::to_value(&stubs).unwrap();
    drop(store);
    write_index(app, &index);
}

/// The original of `id` overwritten with bytes that are not a sealed original: it cannot be opened.
fn spoil_original(id: &MessageIdentity) {
    let hex: String = id.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
    let path = store_dir().join(format!("m-{hex}.sealed"));
    assert!(path.exists(), "setup: the message's original is kept at {}", path.display());
    std::fs::write(&path, b"not a sealed original").expect("setup: the original is overwritten");
}

/// Waits until the store's index has not changed for one second, so that nothing still written by the
/// closed host overwrites the change.
fn index_still() {
    let start = Instant::now();
    let mut last = std::fs::read(index_path()).ok();
    let mut since = Instant::now();
    while since.elapsed() < Duration::from_secs(1) {
        assert!(start.elapsed() < Duration::from_secs(30), "setup: the store's index stays still once the host is closed");
        std::thread::sleep(Duration::from_millis(100));
        let now = std::fs::read(index_path()).ok();
        if now != last {
            last = now;
            since = Instant::now();
        }
    }
}

// ======================================================================= the host closed and opened

fn inbox_open(app: &App) -> bool {
    app.windows.iter().any(|w| matches!(w.content, WindowContent::Inbox(_)))
}

fn inbox_bounds(app: &App) -> Rect {
    app.windows.iter().find(|w| matches!(w.content, WindowContent::Inbox(_))).map(|w| w.bounds).expect("the inbox is open")
}

fn press_i(app: &mut App) {
    app.key_pressed(&Key::Character("i".into()), Some("i"), ModifiersState::empty());
}

fn escape(app: &mut App) {
    app.mods = ModifiersState::empty();
    app.key_pressed(&Key::Named(NamedKey::Escape), None, ModifiersState::empty());
    frames(app, 2);
}

/// The persona's mail host closed, the switch turned off; the inbox opened and closed first, so that what
/// was said about mail before leaves with it (CM27). The store's files are then still.
fn close_mail(app: &mut App) {
    if !inbox_open(app) {
        press_i(app);
        frames(app, 2);
        assert!(inbox_open(app), "setup: `i` opens the inbox");
    }
    escape(app);
    assert!(!inbox_open(app), "setup: Escape closes the inbox");
    app.mail_switch = false;
    app.install_mail_host();
    assert!(!app.mail_host_installed(), "setup: with the switch off, the mail host is closed");
    index_still();
}

/// The persona's mail host opened again, the switch turned on: the store is opened, as at every unlock.
fn open_mail(app: &mut App) {
    app.mail_switch = true;
    app.install_mail_host();
    assert!(app.mail_host_installed(), "setup: with the switch on, the mail host is installed again");
}

// ======================================================================= the tree, as read

struct T {
    up: TreeUpdate,
}

impl T {
    fn node(&self, id: NodeId) -> Option<&accesskit::Node> {
        self.up.nodes.iter().find(|(i, _)| *i == id).map(|(_, n)| n)
    }
    fn spoken(&self, id: NodeId) -> String {
        crate::a11y_spoken::spoken_name(&self.up.nodes, id)
    }
    fn root(&self) -> NodeId {
        self.up.tree.as_ref().map(|t| t.root).unwrap_or(NodeId(0))
    }
    fn under(&self, from: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut stack = vec![from];
        while let Some(id) = stack.pop() {
            if out.contains(&id) {
                continue;
            }
            if let Some(n) = self.node(id) {
                out.push(id);
                for c in n.children().iter().rev() {
                    stack.push(*c);
                }
            }
        }
        out
    }
    fn reachable(&self) -> Vec<NodeId> {
        self.under(self.root())
    }
    fn role(&self, id: NodeId) -> AkRole {
        self.node(id).map(|n| n.role()).unwrap_or(AkRole::Unknown)
    }
    fn items(&self) -> Vec<String> {
        self.reachable().into_iter().filter(|id| self.role(*id) == AkRole::ListItem).map(|id| self.spoken(id)).collect()
    }
    /// The status regions, with a live setting other than off, and their spoken names.
    fn statuses(&self) -> Vec<(NodeId, String)> {
        self.reachable()
            .into_iter()
            .filter(|id| self.role(*id) == AkRole::Status && self.node(*id).and_then(|n| n.live()).is_some_and(|l| l != Live::Off))
            .map(|id| (id, self.spoken(id)))
            .collect()
    }
    fn dump(&self) -> String {
        self.reachable()
            .iter()
            .map(|id| {
                let n = self.node(*id).unwrap();
                let short = |s: &str| s.chars().take(160).collect::<String>();
                format!("{id:?} {:?} {:?} value={:?}", n.role(), short(&self.spoken(*id)), n.value().map(short))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

// ======================================================================= hearing, by the adapter's rule

/// The adapter's name for a node (`accesskit_windows` 0.32.1 `node.rs` l. 398-406).
fn adapter_name(n: &CNode) -> Option<String> {
    if n.label_comes_from_value() {
        n.value()
    } else {
        n.label()
    }
}

#[derive(Default)]
struct Events {
    said: Vec<String>,
}

impl TreeChangeHandler for Events {
    fn node_added(&mut self, node: &CNode) {
        if common_filter(node) != FilterResult::Include {
            return;
        }
        if let Some(name) = adapter_name(node) {
            if node.live() != Live::Off {
                self.said.push(name);
            }
        }
    }
    fn node_updated(&mut self, old: &CNode, new: &CNode) {
        let old_was_filtered_out = common_filter(old) != FilterResult::Include;
        if common_filter(new) != FilterResult::Include {
            return;
        }
        let new_name = adapter_name(new);
        if let Some(name) = new_name.clone() {
            if new.live() != Live::Off && (new.live() != old.live() || old_was_filtered_out || new_name != adapter_name(old)) {
                self.said.push(name);
            }
        }
    }
    fn focus_moved(&mut self, _old: Option<&CNode>, _new: Option<&CNode>) {}
    fn node_removed(&mut self, _node: &CNode) {}
}

// ======================================================================= one frame, as read

fn overlaps(a: &Rect, b: &Rect) -> bool {
    a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1
}

/// What one frame shows and says, in the inbox and in the tree.
struct Seen {
    t: T,
    /// The list items naming one of the store's senders, or « Not recognized ».
    entries: Vec<String>,
    /// The texts drawn in the inbox naming one of the store's senders, or « Not recognized ».
    drawn_mail: Vec<String>,
    /// Where the frame drew the first sentence in the inbox, and « Fetch mail ».
    judging_drawn: Vec<Rect>,
    fetch_drawn: Vec<Rect>,
    /// The texts drawn in the inbox holding « could not be checked again ».
    could_not_drawn: Vec<(String, Rect)>,
    inbox: Rect,
}

impl Seen {
    fn shows_mail(&self) -> bool {
        !self.entries.is_empty() || !self.drawn_mail.is_empty()
    }
    fn says_judging(&self) -> bool {
        !self.judging_drawn.is_empty() || self.t.statuses().iter().any(|(_, s)| s.contains("Checking the senders"))
    }
    fn says_could_not(&self) -> bool {
        !self.could_not_drawn.is_empty() || self.t.statuses().iter().any(|(_, s)| s.contains(COULD_NOT_PART))
    }
    /// The focus is on no status region, and on no node named by either sentence.
    fn focus_problem(&self) -> Option<String> {
        let f = self.t.up.focus;
        let name = self.t.spoken(f);
        if self.t.role(f) == AkRole::Status || name.contains("Checking the senders") || name.contains(COULD_NOT_PART) {
            return Some(format!("the focus is on {f:?} ({:?}, « {name} »)", self.t.role(f)));
        }
        None
    }
    /// `sentence` drawn once, as one text, starting inside the inbox, under the drawn « Fetch mail »; and its
    /// own status, word for word, once.
    fn placed(&self, sentence: &str, drawn_at: &[Rect]) -> Result<(), String> {
        if self.fetch_drawn.len() != 1 {
            return Err(format!("« {FETCH_MAIL} » is drawn once in the inbox {:?}: {:?}", self.inbox, self.fetch_drawn));
        }
        if drawn_at.len() != 1 {
            return Err(format!("« {sentence} » is drawn once, as one line, in the inbox {:?}: {drawn_at:?}", self.inbox));
        }
        let s = drawn_at[0];
        if !self.inbox.contains(vello::kurbo::Point::new(s.x0, s.y0)) {
            return Err(format!("« {sentence} » starts inside the inbox {:?}: {s:?}", self.inbox));
        }
        if s.y0 < self.fetch_drawn[0].y1 - 0.5 {
            return Err(format!("« {sentence} » is drawn under « {FETCH_MAIL} » ({:?}): {s:?}", self.fetch_drawn[0]));
        }
        let own: Vec<String> = self.t.statuses().into_iter().map(|(_, s)| s).filter(|s| s == sentence).collect();
        if own.len() != 1 {
            return Err(format!(
                "« {sentence} » is its own status in the tree, once, joined to nothing else: statuses {:?}",
                self.t.statuses().into_iter().map(|(_, s)| s).collect::<Vec<_>>()
            ));
        }
        Ok(())
    }
}

/// The store's senders' addresses.
fn addresses(mails: &[(MessageIdentity, Mail)]) -> Vec<&'static str> {
    mails.iter().map(|(_, m)| m.address).collect()
}

/// Watches the frames of an app, hearing them as the Windows adapter does.
struct Watch {
    tree: Tree,
    said: Vec<String>,
    addresses: Vec<&'static str>,
}

impl Watch {
    fn on(app: &mut App, addresses: Vec<&'static str>) -> Watch {
        app.build_scene(W, H);
        Watch { tree: Tree::new(app.build_a11y_tree(), true), said: Vec::new(), addresses }
    }

    /// One frame: drawn, its tree built and heard.
    fn frame(&mut self, app: &mut App) -> Seen {
        let _ = take_drawn();
        app.build_scene(W, H);
        let drawn: Vec<DrawnText> = take_drawn();
        let inbox = inbox_bounds(app);
        let judging_drawn: Vec<Rect> = crate::a11y_bounds::drawn(JUDGING).into_iter().filter(|r| overlaps(r, &inbox)).collect();
        let fetch_drawn: Vec<Rect> = crate::a11y_bounds::drawn(FETCH_MAIL).into_iter().filter(|r| overlaps(r, &inbox)).collect();
        let in_inbox: Vec<&DrawnText> = drawn.iter().filter(|d| overlaps(&d.rect, &inbox)).collect();
        let names_mail = |s: &str| self.addresses.iter().any(|a| s.contains(a)) || s.trim_start().starts_with(NOT_RECOGNIZED);
        let drawn_mail: Vec<String> = in_inbox.iter().filter(|d| names_mail(&d.text)).map(|d| d.text.clone()).collect();
        let could_not_drawn: Vec<(String, Rect)> =
            in_inbox.iter().filter(|d| d.text.contains(COULD_NOT_PART)).map(|d| (d.text.clone(), d.rect)).collect();
        let up = app.build_a11y_tree();
        let mut ev = Events::default();
        self.tree.update_and_process_changes(up.clone(), &mut ev);
        self.said.extend(ev.said);
        let t = T { up };
        let entries: Vec<String> = t.items().into_iter().filter(|s| names_mail(s)).collect();
        Seen { t, entries, drawn_mail, judging_drawn, fetch_drawn, could_not_drawn, inbox }
    }

    fn heard(&self, text: &str) -> usize {
        self.said.iter().filter(|s| s.contains(text)).count()
    }
}

/// The inbox's entries once every message is judged by the current rule: the contacts it verifies, by their
/// address, and « Not recognized » with how many it holds (CM27).
struct Final {
    contacts: Vec<&'static str>,
    not_contacts: Vec<&'static str>,
    not_recognized: usize,
}

impl Final {
    fn of(mails: &[(MessageIdentity, Mail)], unopened: &[MessageIdentity]) -> Final {
        let verified = |(id, m): &&(MessageIdentity, Mail)| m.current && !unopened.contains(id);
        Final {
            contacts: mails.iter().filter(verified).map(|(_, m)| m.address).collect(),
            not_contacts: mails.iter().filter(|x| !verified(x)).map(|(_, m)| m.address).collect(),
            not_recognized: mails.iter().filter(|x| !verified(x)).count(),
        }
    }

    /// What is wrong with the entries shown, by the current rule's verdicts; none when they are its.
    fn wrong(&self, entries: &[String]) -> Option<String> {
        for a in &self.contacts {
            if !entries.iter().any(|e| e.contains(a)) {
                return Some(format!("{a}, verified by the current rule, has no entry"));
            }
        }
        for a in &self.not_contacts {
            if let Some(e) = entries.iter().find(|e| e.contains(a)) {
                return Some(format!("{a}, not verified by the current rule, has a contact's entry: « {e} »"));
            }
        }
        let want = not_recognized(self.not_recognized);
        let nr: Vec<&String> = entries.iter().filter(|e| e.starts_with(NOT_RECOGNIZED)).collect();
        if self.not_recognized == 0 {
            if !nr.is_empty() {
                return Some(format!("« {NOT_RECOGNIZED} » is listed while no message's sender is not verified: {nr:?}"));
            }
        } else if nr.len() != 1 || !nr[0].starts_with(&want) {
            return Some(format!("« {want} » is not listed: {nr:?}"));
        }
        None
    }
}

/// What the run from the opening to the messages shown saw.
struct Run {
    /// Frames that showed none of the store's messages and said the first sentence.
    judging_frames: usize,
    /// Frames that showed none of them and did not say it.
    lag_frames: usize,
    /// The last frame, its messages shown.
    last: Seen,
}

/// From the store's opening (the inbox opened at once), every frame until its messages show by the current
/// rule, each frame held to the readings (a) and (b) of the header.
fn judged_run(app: &mut App, watch: &mut Watch, fin: &Final) -> Run {
    let start = Instant::now();
    let mut judging_frames = 0;
    let mut lag_frames = 0;
    loop {
        let seen = watch.frame(app);
        if let Some(p) = seen.focus_problem() {
            panic!("CM27: the sentences about mail take no focus: {p}\n{}", seen.t.dump());
        }
        if seen.shows_mail() {
            // (a) Shown: all, by the current rule; the first sentence gone.
            if let Some(w) = fin.wrong(&seen.entries) {
                panic!(
                    "CM24: no verdict of an older rule is used; while a store is judged again, the inbox shows none of its messages: a frame shows {:?} (drawn {:?}): {w}",
                    seen.entries, seen.drawn_mail
                );
            }
            assert!(
                !seen.says_judging(),
                "CM24: the first sentence is said meanwhile, not once the messages show: a frame shows them and says it (drawn at {:?}, statuses {:?})",
                seen.judging_drawn,
                seen.t.statuses()
            );
            return Run { judging_frames, lag_frames, last: seen };
        }
        // (b) None shown: the first sentence, in CM27's place and status.
        if seen.says_judging() {
            if let Err(e) = seen.placed(JUDGING, &seen.judging_drawn) {
                panic!("CM24, CM27: while the store is judged again, the inbox says « {JUDGING} » in CM27's place: {e}\n{}", seen.t.dump());
            }
            assert!(
                !seen.says_could_not(),
                "CM24: the second sentence is said when the judging ends, not while it runs: {:?}, statuses {:?}",
                seen.could_not_drawn,
                seen.t.statuses()
            );
            judging_frames += 1;
        } else {
            lag_frames += 1;
        }
        if start.elapsed() > JUDGING_BOUND {
            panic!(
                "CM24: {} s after the store's opening, its messages do not show (judged again by the current rule, they show when it is done): {} frames said the first sentence, {} said nothing\n{}",
                JUDGING_BOUND.as_secs(),
                judging_frames,
                lag_frames,
                seen.t.dump()
            );
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The frames after the messages show, for `WATCH`: they stay shown, by the current rule; the first
/// sentence is drawn nowhere and is no status; `check` holds of each frame.
fn after_run(app: &mut App, watch: &mut Watch, fin: &Final, mut check: impl FnMut(&Seen)) -> Seen {
    let end = Instant::now() + WATCH;
    loop {
        let seen = watch.frame(app);
        if let Some(p) = seen.focus_problem() {
            panic!("CM27: the sentences about mail take no focus: {p}\n{}", seen.t.dump());
        }
        assert!(seen.shows_mail(), "CM24: once judged, the store's messages stay shown:\n{}", seen.t.dump());
        if let Some(w) = fin.wrong(&seen.entries) {
            panic!("CM24: once judged, the messages show by the current rule's verdicts: {w}; entries {:?}", seen.entries);
        }
        assert!(
            !seen.says_judging(),
            "CM24: the judging done, « {JUDGING} » is gone: drawn at {:?}, statuses {:?}",
            seen.judging_drawn,
            seen.t.statuses()
        );
        check(&seen);
        if Instant::now() >= end {
            return seen;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
}

/// The scenario's count of frames during the judging, printed for whoever reads the run (in the two tests
/// that do not hold the judging, the only sight of the « while »: see the header).
fn report(what: &str, run: &Run) {
    println!("{what}: {} frames said the first sentence while the store was judged again, {} said nothing", run.judging_frames, run.lag_frames);
}

/// A store kept by v0.0.14, `spoiled` of its originals overwritten, opened under the current rule with the
/// inbox opened at once: the run to the messages shown, held to (a) and (b), and the frames after it.
fn judged_again(f: &mut Fixture, spoiled: usize, what: &str) -> (Watch, Final, Run) {
    close_mail(&mut f.app);
    as_kept_by_v0014(&f.app, &f.mails);
    let unopened: Vec<MessageIdentity> = f.mails.iter().take(spoiled).map(|(id, _)| id.clone()).collect();
    for id in &unopened {
        spoil_original(id);
    }
    let fin = Final::of(&f.mails, &unopened);
    // Heard from before the opening, so that a status there at the first frame is heard as it comes.
    let mut watch = Watch::on(&mut f.app, addresses(&f.mails));
    open_mail(&mut f.app);
    press_i(&mut f.app);
    assert!(inbox_open(&f.app), "setup: `i` opens the inbox");
    let run = judged_run(&mut f.app, &mut watch, &fin);
    report(what, &run);
    assert!(
        run.lag_frames <= LAG_FRAMES,
        "CM24, CM27: while the store is judged again and none of its messages shows, the inbox says « {JUDGING} »: {} frames showed nothing and said nothing (at most {LAG_FRAMES} are read as the frames the judging starts and ends in)",
        run.lag_frames
    );
    (watch, fin, run)
}

/// A store kept by v0.0.14, every original opening, opened under the current rule with the inbox opened at
/// once, its judging held by `App::mail_judging_hold` from before the opening: once the hold is reached,
/// every frame drawn for `HELD` shows none of the store's messages and says the first sentence in CM27's
/// place, word for word, its own status, taking no focus, and at least one is drawn; then the hold is let
/// go, and the run to the messages shown is held to (a) and (b). Returns the frames drawn while held.
fn judged_again_held(f: &mut Fixture, what: &str) -> (Watch, Final, usize, Run) {
    close_mail(&mut f.app);
    as_kept_by_v0014(&f.app, &f.mails);
    let fin = Final::of(&f.mails, &[]);

    // The hold: the judging's thread waits on a channel until the test lets it go.
    let (let_go, waiting) = std::sync::mpsc::channel::<()>();
    let waiting = Mutex::new(waiting);
    let reached = Arc::new(std::sync::atomic::AtomicBool::new(false));
    {
        let reached = reached.clone();
        f.app.mail_judging_hold = Arc::new(move || {
            reached.store(true, std::sync::atomic::Ordering::SeqCst);
            if let Ok(rx) = waiting.lock() {
                let _ = rx.recv();
            }
        });
    }

    // Heard from before the opening, so that a status there at the first frame is heard as it comes.
    let mut watch = Watch::on(&mut f.app, addresses(&f.mails));
    open_mail(&mut f.app);
    press_i(&mut f.app);
    assert!(inbox_open(&f.app), "setup: `i` opens the inbox");
    let start = Instant::now();
    while !reached.load(std::sync::atomic::Ordering::SeqCst) {
        assert!(
            start.elapsed() < JUDGING_BOUND,
            "the hold: a store kept by v0.0.14, opened, calls `App::mail_judging_hold` before it judges its senders again; not called within {} s",
            JUDGING_BOUND.as_secs()
        );
        std::thread::sleep(Duration::from_millis(10));
    }

    // Held: every frame is a frame during the judging.
    let mut held_frames = 0;
    let end = Instant::now() + HELD;
    while Instant::now() < end {
        let seen = watch.frame(&mut f.app);
        if let Some(p) = seen.focus_problem() {
            panic!("CM27: the sentences about mail take no focus: {p}\n{}", seen.t.dump());
        }
        assert!(
            !seen.shows_mail(),
            "CM24: no verdict of an older rule is used; while a store is judged again, the inbox shows none of its messages: a frame drawn while the judging is held shows {:?} (drawn {:?})",
            seen.entries,
            seen.drawn_mail
        );
        if let Err(e) = seen.placed(JUDGING, &seen.judging_drawn) {
            panic!(
                "CM24, CM27: while the store is judged again, every frame says « {JUDGING} » in CM27's place (frame {} drawn while the judging is held): {e}\n{}",
                held_frames + 1,
                seen.t.dump()
            );
        }
        assert!(
            !seen.says_could_not(),
            "CM24: the second sentence is said when the judging ends, not while it runs: {:?}, statuses {:?}",
            seen.could_not_drawn,
            seen.t.statuses()
        );
        held_frames += 1;
        std::thread::sleep(Duration::from_millis(15));
    }
    println!("{what}: {held_frames} frames drawn while the judging was held, each saying the first sentence");
    assert!(held_frames >= 1, "the hold: at least one frame is drawn while the judging is held, none was");

    // Let go: the judging runs, and the messages show when it is done.
    let _ = let_go.send(());
    drop(let_go);
    let run = judged_run(&mut f.app, &mut watch, &fin);
    report(what, &run);
    assert!(
        run.lag_frames <= LAG_FRAMES,
        "CM24, CM27: while the store is judged again and none of its messages shows, the inbox says « {JUDGING} »: {} frames showed nothing and said nothing (at most {LAG_FRAMES} are read as the frames the judging starts and ends in)",
        run.lag_frames
    );
    (watch, fin, held_frames, run)
}

// ======================================================================= the launches

macro_rules! launched {
    ($($name:ident),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                let p = profile();
                launch(module(), stringify!($name), p.path());
            }
        )*

        /// One launch, run by its parent test in a child process on a profile of its own.
        #[test]
        #[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
        fn child_entry() {
            let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
            match scenario.as_str() {
                $(stringify!($name) => scenarios::$name(),)*
                other => panic!("unknown scenario {other}"),
            }
        }
    };
}

launched!(
    cm24_while_a_store_is_judged_again_the_inbox_shows_none_of_its_messages_and_says_so_and_only_then,
    cm24_when_the_judging_ends_three_originals_not_opened_are_said_once_in_the_plural,
    cm24_when_the_judging_ends_one_original_not_opened_is_said_once_in_the_singular,
);

mod scenarios {
    use super::*;

    /// CM24: « while a store is judged again, the inbox shows none of its messages »; « The inbox says it,
    /// where it says what Sovereign does with mail (CM27: drawn under « Fetch mail », each sentence its own
    /// status in the tree, taking no focus), and only when there is something to judge again ». Its test:
    /// « the inbox shows no message before the judging ends, and says the first sentence meanwhile, in the
    /// place and the tree's status of CM27, and only then ».
    pub(super) fn cm24_while_a_store_is_judged_again_the_inbox_shows_none_of_its_messages_and_says_so_and_only_then() {
        let mut f = with_mail("cm24-inbox-says-judging", vec![shifty(), steady(), plain()]);

        // An ordinary opening: every message judged by the code that fetched it, nothing to judge again.
        close_mail(&mut f.app);
        let mut watch = Watch::on(&mut f.app, addresses(&f.mails));
        open_mail(&mut f.app);
        press_i(&mut f.app);
        assert!(inbox_open(&f.app), "setup: `i` opens the inbox");
        let end = Instant::now() + WATCH;
        let mut shown = false;
        while Instant::now() < end {
            let seen = watch.frame(&mut f.app);
            assert!(
                !seen.says_judging(),
                "CM24: « {JUDGING} » is said only when there is something to judge again; an ordinary opening says it (drawn at {:?}, statuses {:?})",
                seen.judging_drawn,
                seen.t.statuses()
            );
            assert!(
                !seen.says_could_not(),
                "CM24: an ordinary opening says nothing could not be checked again: {:?}, statuses {:?}",
                seen.could_not_drawn,
                seen.t.statuses()
            );
            shown |= seen.shows_mail();
            std::thread::sleep(Duration::from_millis(15));
        }
        assert!(shown, "setup: after an ordinary opening, the store's messages show in the inbox");
        assert_eq!(watch.heard("Checking the senders"), 0, "CM24: an ordinary opening is never heard saying the first sentence: {:#?}", watch.said);

        // The same store as v0.0.14 kept it, opened under the current rule, every original opening, its
        // judging held while the test draws, then let go.
        let (mut watch, fin, _held, _run) = judged_again_held(&mut f, "the store kept by v0.0.14, every original opening");
        assert_eq!(watch.heard("Checking the senders"), 1, "CM27: the first sentence's status is read once when it comes: {:#?}", watch.said);
        // Every original opened: the second sentence is never said, and the first is gone.
        after_run(&mut f.app, &mut watch, &fin, |seen| {
            assert!(
                !seen.says_could_not(),
                "CM24: when every original opened, nothing is said to have not been checked again: {:?}, statuses {:?}",
                seen.could_not_drawn,
                seen.t.statuses()
            );
        });
        assert_eq!(watch.heard(COULD_NOT_PART), 0, "CM24: when every original opened, the second sentence is never heard: {:#?}", watch.said);
        done(f.app);
    }

    /// CM24: « When it ends and some kept messages could not be opened, it says so once, in the same place:
    /// « 3 messages could not be checked again: their sender is shown as not verified. » ». Its test: « when
    /// originals could not be opened, the second sentence with their number, singular and plural ».
    fn originals_not_opened_said_once(tag: &str, spoiled: usize) {
        let mut f = with_mail(tag, five());
        let (mut watch, fin, _run) = judged_again(&mut f, spoiled, &format!("the store kept by v0.0.14, {spoiled} of its originals not opening"));
        let sentence = could_not(spoiled);
        let other = could_not(if spoiled == 1 { 3 } else { 1 });
        let other_form = if spoiled == 1 { "messages could not be checked again: their sender" } else { "message could not be checked again: its sender" };

        // It comes when the judging ends: within a few frames of the messages shown.
        let start = Instant::now();
        let mut placed: Result<(), String> = Err("never said".into());
        while start.elapsed() < WATCH {
            let seen = watch.frame(&mut f.app);
            if seen.t.statuses().iter().any(|(_, s)| *s == sentence) {
                let at: Vec<Rect> = crate::a11y_bounds::drawn(&sentence).into_iter().filter(|r| overlaps(r, &seen.inbox)).collect();
                placed = seen.placed(&sentence, &at);
                break;
            }
            std::thread::sleep(Duration::from_millis(15));
        }
        if let Err(e) = placed {
            panic!(
                "CM24: when the judging ends and {spoiled} kept originals could not be opened, the inbox says « {sentence} » in CM27's place: {e}\n{}",
                watch.frame(&mut f.app).t.dump()
            );
        }

        // It stays to be read (CM27), once, in its place, its number's form only; the first sentence gone.
        let last = after_run(&mut f.app, &mut watch, &fin, |seen| {
            let at: Vec<Rect> = crate::a11y_bounds::drawn(&sentence).into_iter().filter(|r| overlaps(r, &seen.inbox)).collect();
            if let Err(e) = seen.placed(&sentence, &at) {
                panic!("CM24, CM27: « {sentence} » stays in its place, its own status: {e}");
            }
            let statuses: Vec<String> = seen.t.statuses().into_iter().map(|(_, s)| s).collect();
            assert!(
                !statuses.iter().any(|s| s.contains(other_form)) && !seen.could_not_drawn.iter().any(|(t, _)| t.contains(other_form)),
                "CM24: with {spoiled} originals not opened, the sentence's other form (« {other} ») is not said: statuses {statuses:?}, drawn {:?}",
                seen.could_not_drawn
            );
            let said_could_not = statuses.iter().filter(|s| s.contains(COULD_NOT_PART)).count();
            assert_eq!(said_could_not, 1, "CM24: it says so once: statuses {statuses:?}");
        });
        assert_eq!(watch.heard(&sentence), 1, "CM24, CM27: « {sentence} » is said once, its status read once: {:#?}", watch.said);
        assert_eq!(watch.heard(COULD_NOT_PART), 1, "CM24: the second sentence is said once, and no other form of it: {:#?}", watch.said);
        drop(last);
        done(f.app);
    }

    pub(super) fn cm24_when_the_judging_ends_three_originals_not_opened_are_said_once_in_the_plural() {
        originals_not_opened_said_once("cm24-inbox-says-three", 3);
    }

    pub(super) fn cm24_when_the_judging_ends_one_original_not_opened_is_said_once_in_the_singular() {
        originals_not_opened_said_once("cm24-inbox-says-one", 1);
    }
}
