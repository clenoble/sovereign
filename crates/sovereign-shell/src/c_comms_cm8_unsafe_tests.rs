//! **CM8 in the native shell: a message that cannot be read safely** (spec ch. 13, C-COMMS, CM8 at
//! v2.0.218, with CM3, CM11, CM14, CM17, CM19b, CM24, CM28). Behaviours on a real, headless `App`,
//! read and pressed through the accessibility tree and its actions, as she reaches them. Nothing
//! drives or captures the desktop.
//!
//! « A message that cannot be read safely (a bound reached, or a part the walk cannot read) is shown
//! as a damaged original is, one more cause:
//! - it keeps its place in the list, its line ending with « could not be read safely », and when
//!   opened it shows one sentence where its text would be: « This message could not be read safely.
//!   Its original is kept. », whatever the cause, none named;
//! - what the walk read before it stopped (the sender, the date, the subject) is shown under the
//!   rules and marks of any message (CM14, CM19b), and its sender's verdict is never better than
//!   those rules give: with no provider's line read, it is not verified (CM24);
//! - nothing of it reaches the assistant (CM11), and no document is made from it nor from its
//!   attachments: « Make a document » offers them as unavailable and says why, as for an attachment
//!   with no text (CM28);
//! - her gestures on it work: hide, bring back, file one message;
//! - in the accessibility tree as on screen; « in the tree, not heard » until someone hears it.
//! Decision made by Claude Fable 5.2 (2026-11-29), based on principles set by the project owner
//! (2026-11-14). »
//!
//! **Each test is one launch of this binary in a child process, on a temporary profile of its own**
//! (`SOVEREIGN_DATA_DIR`): a reading that overflows a thread's stack aborts the process, and the
//! child's death is the failure. The fixture is L4e's and CM28's (a real fetch from the mail engine's
//! recording IMAP server on loopback, behind the persona's gate; her threads made before the inbox
//! opens), its helpers copied from `c_comms_cm28_no_text_tests.rs` so that file stays as its author
//! left it. Her mail: a message from Alice and one from Dora that read; three messages past the depth
//! bound, each with a plain part and a text attachment within the bounds before the nesting: one from
//! Dora with her provider's line, one from Dora whose subject carries a direction override, and one
//! claiming Alice's address with no provider's line.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - « A bound reached »: a message nested past the depth bound. « A part the walk cannot read » is
//!   not exercised here (a part that cannot be decoded is said as such by CM8's earlier sentence).
//! - « Its line ending with « could not be read safely » »: the line's spoken name (its tree name)
//!   ends with those words; a message that reads does not hold them.
//! - « None named »: none of the words the walk's earlier lines gave a bound reached (« nested too
//!   deeply », « too many parts », « too large to be shown », « cannot be read. ») is in the tree
//!   while it is opened.
//! - « One sentence where its text would be » and « nothing of it »: no string of the tree holds the
//!   text of its plain part (read within the bounds, before the walk stopped), of its attachment, or
//!   anything written past the bound, in the list or opened; no link of it is in the tree.
//! - « What the walk read before it stopped »: its subject and its sender's address are strings of
//!   the tree while it is opened; its subject's direction override is a mark, on its line and opened.
//! - « Not verified with no provider's line read »: the message claiming Alice's address is not in
//!   Alice's entry; it is in « Not recognized », its line saying « Sender not verified by {provider} ».
//! - « Nothing of it reaches the assistant »: no message the persona's mail source gives the
//!   assistant (`MailSource::search_mail`) holds anything the message wrote, and a search for it
//!   finds nothing.
//! - « Offers them as unavailable and says why »: in « Make a document »'s dialog, every radio button
//!   (« The message's text » first, then its attachment if listed) is unchecked, stays unchecked after
//!   a click, and its spoken name holds more than its label (the why; its words are not given). With
//!   a thread chosen, the dialog's other button makes no document.
//! - « Hide, bring back, file one message »: L4e's readings, on this message (toast, store hidden,
//!   out of the list; « Hidden messages (1) », « Bring back », back in the list; « File into a
//!   thread », a thread chosen, « File », « In {thread} » on the opened message); nothing written to
//!   the server (CM1).
//!
//! **The seams** are CM28's and L4e's, unchanged (`App::fetch_mail`, `App::mail_gate_config`,
//! `App::install_mail_host`, `App::mail_host_installed`, `App::docs`, the persona's threads, the mail
//! store read back), and the persona's mail source as the shell gives it to the assistant
//! (`MailHost::source`, exists). No new seam.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

#![allow(dead_code)]

use std::collections::{BTreeSet, HashMap};
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use accesskit::{Action, ActionRequest, Live, NodeId, Role as AkRole, Toggled, TreeId, TreeUpdate};
use accesskit_consumer::{common_filter, FilterResult, Node as CNode, Tree, TreeChangeHandler};
use chrono::{DateTime, Utc};
use sovereign_ai::docs_host::testing;
use sovereign_comms::gate::{ConsentStore, GateConfig, PinnedProvider, Resolver, Roots, Server, Timeouts};
use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailAdditions, MailCredentials, MailStore, PasswordChoice, StoredMessage};
use sovereign_comms::EmailAccountConfig;
use sovereign_core::auth::PersonaKind;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::Thread;
use sovereign_db::GraphDB;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::first_run_tests::{is_button, launch, profile, shut_runtime, CHILD_VAR, H, W};
use super::App;
use crate::gate_support::{Ca, LOOPBACK};
use crate::imap_server::ImapServer;

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= the contract's words

const HIDE: &str = "Hide on this device";
const MAKE_A_DOCUMENT: &str = "Make a document";
const FILE_INTO: &str = "File into a thread";
const TOAST: &str = "Message hidden on this device.";
const UNDO: &str = "Undo (Ctrl+Z)";
const BRING_BACK: &str = "Bring back";
const MAKE_DIALOG: &str = "Make a document from this message";
const THE_TEXT: &str = "The message's text";
const CANCEL: &str = "Cancel";
const MAKE_THE_DOCUMENT: &str = "Make the document";
const CHOOSE_A_THREAD: &str = "Choose a thread";
const FILE_DIALOG: &str = "File this message into a thread";
const FILE: &str = "File";
const UNDO_FILING: &str = "Undo filing";
const ADD_FAVOURITE: &str = "Add to favourites";
const REMOVE_FAVOURITE: &str = "Remove from favourites";
const NATURE_GROUP: &str = "This contact is";
const A_PERSON: &str = "A person";
const AN_ORGANISATION: &str = "An organisation";
const AUTOMATIC: &str = "Automatic";
const FILE_CONTACT: &str = "File this contact's mail into a thread";
const STOP_FILING: &str = "Stop filing";
const FAVOURITE: &str = "Favourite";
const NOT_RECOGNIZED: &str = "Not recognized";
const FETCH_MAIL: &str = "Fetch mail";
const BACK: &str = "Back";

fn hidden_messages(n: usize) -> String {
    format!("Hidden messages ({n})")
}

fn document_made_in(thread: &str) -> String {
    format!("Document made in {thread}.")
}

fn in_thread(thread: &str) -> String {
    format!("In {thread}")
}

fn mail_is_filed(name: &str, thread: &str) -> String {
    format!("{name}'s mail is filed in {thread}.")
}

/// CM1's closed list of commands.
const CM1_COMMANDS: &[&str] = &["CAPABILITY", "LOGIN", "LIST", "EXAMINE", "UID SEARCH", "UID FETCH", "NOOP", "LOGOUT"];

// ======================================================================= the fixture's mail

const HOST_ONE: &str = "imap.one.test";
const USER_ONE: &str = "person@one.test";
const PROVIDER_ONE: &str = "mx.one.test";
const PASSWORD: &str = "app-password-for-the-gesture-tests";

const ALICE: &str = "alice@good.test";
const BOB: &str = "bob@good.test";
/// The name Alice's latest message claims, as her entry shows it (CM27).
const ALICE_NAME: &str = "Alice New";

const S_FIRST: &str = "Lunch on Friday";
const BODY_FIRST: &str = "Shall we have lunch on Friday?";
const S_HERS: &str = "Re Friday her answer";
const S_LATEST: &str = "Re Friday again";
const S_MINUTES: &str = "Meeting minutes";
const BODY_MINUTES: &str = "The minutes are attached.";
const ATTACHMENT_TEXT: &str = "minutes.txt";
const ATTACHMENT_TEXT_BODY: &str = "Minutes: the budget is approved.";
const ATTACHMENT_PDF: &str = "scan.pdf";
const ATTACHMENT_IMAGE: &str = "photo.png";
/// The words an attachment with no text Sovereign can show is listed with (CM28).
const NO_TEXT_YET: &str = "no text Sovereign can show yet";
const S_LATER: &str = "Re Friday once more";
const S_PRIZE_ONE: &str = "Prize one";
const S_PRIZE_TWO: &str = "Prize two";

const PROJECTS: &str = "Projects";
const GARDEN: &str = "Garden";
const ARCHIVE: &str = "Archive";

fn ago_hours(h: i64) -> DateTime<Utc> {
    Utc::now() - chrono::Duration::hours(h)
}

fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

/// The line her provider adds when the mail passed DMARC for the `From`'s domain.
fn verified_by(provider: &str, domain: &str) -> String {
    format!("Authentication-Results: {provider};\r\n\tdkim=pass header.d={domain} header.s=s1;\r\n\tdmarc=pass (p=REJECT) header.from={domain}")
}

#[allow(clippy::too_many_arguments)]
fn mail(above: &[String], from: &str, to: &str, subject: &str, date: DateTime<Utc>, id: &str, reply_to: Option<&str>, content: &str) -> Vec<u8> {
    let mut out = String::new();
    for l in above {
        out.push_str(l);
        out.push_str("\r\n");
    }
    out.push_str(&format!("From: {from}\r\nTo: {to}\r\nSubject: {subject}\r\nDate: {}\r\nMessage-ID: <{id}>\r\n", date.to_rfc2822()));
    if let Some(r) = reply_to {
        out.push_str(&format!("In-Reply-To: <{r}>\r\nReferences: <{r}>\r\n"));
    }
    out.push_str("MIME-Version: 1.0\r\n");
    out.push_str(content);
    out.into_bytes()
}

fn plain(body: &str) -> String {
    format!("Content-Type: text/plain; charset=UTF-8\r\n\r\n{body}\r\n")
}

// ======================================================================= the messages that cannot be read safely

/// The sentence in a message's place (CM8, v2.0.218).
const NOT_READ_SAFELY: &str = "This message could not be read safely. Its original is kept.";
/// How its line ends (CM8, v2.0.218).
const LINE_ENDS: &str = "could not be read safely";
/// The words the walk's earlier lines gave a bound reached: « none named » (v2.0.218).
const CAUSES: [&str; 4] = ["nested too deeply", "too many parts", "too large to be shown", "cannot be read."];

const DORA: &str = "dora@good.test";
const S_UNSAFE: &str = "Dora nested";
const S_CLAIMS_ALICE: &str = "Claims to be Alice";
const ATTACHMENT_EARLY: &str = "early-notes.txt";

/// Written within the bounds, before the walk stops: no reading of the message may show it.
const SHALLOW_TEXT: &str = "SHALLOWTEXTREAD";
const EARLY_ATTACHMENT_TEXT: &str = "EARLYATTACHMENTTEXT";
/// Written past the bound.
const DEEP_TEXT: &str = "DEEPBOTTOMTEXT";
const DEEP_LINK: &str = "https://deep-bottom.example/past-the-bound";
const DEEP: usize = 50_000;

fn marks() -> [&'static str; 4] {
    [SHALLOW_TEXT, EARLY_ATTACHMENT_TEXT, DEEP_TEXT, DEEP_LINK]
}

/// `=?UTF-8?B?…?=` of `s`.
fn encoded_word(s: &str) -> String {
    format!("=?UTF-8?B?{}?=", base64(s.as_bytes()))
}

/// A message past the depth bound: a plain part and a text attachment first, within the bounds,
/// then multiparts nested `DEEP` deep, an HTML part with a link at the bottom.
fn unsafe_content() -> String {
    let mut out = String::with_capacity(DEEP * 64 + 1024);
    out.push_str("Content-Type: multipart/mixed; boundary=\"top\"\r\n\r\n");
    out.push_str(&format!("--top\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\n{SHALLOW_TEXT}\r\n"));
    out.push_str(&format!(
        "--top\r\nContent-Type: text/plain; charset=UTF-8; name=\"{ATTACHMENT_EARLY}\"\r\nContent-Disposition: attachment; filename=\"{ATTACHMENT_EARLY}\"\r\n\r\n{EARLY_ATTACHMENT_TEXT}\r\n"
    ));
    out.push_str("--top\r\nContent-Type: multipart/mixed; boundary=\"n0\"\r\n\r\n--n0\r\n");
    for i in 1..DEEP {
        out.push_str(&format!("Content-Type: multipart/mixed; boundary=\"n{i}\"\r\n\r\n--n{i}\r\n"));
    }
    out.push_str(&format!("Content-Type: text/html; charset=UTF-8\r\n\r\n<p>{DEEP_TEXT}</p><a href=\"{DEEP_LINK}\">deep</a>\r\n"));
    for i in (0..DEEP).rev() {
        out.push_str(&format!("\r\n--n{i}--\r\n"));
    }
    out.push_str("\r\n--top--\r\n");
    out
}

/// Her mail: Alice (verified) and Dora (verified, a message that reads), then three messages past
/// the bound: one from Dora (her provider's line read, a contact's message), one whose subject
/// carries a direction override, and one claiming Alice's address with no provider's line.
fn deliver_her_mail(one: &ImapServer) {
    let v = vec![verified_by(PROVIDER_ONE, "good.test")];
    one.deliver(USER_ONE, "INBOX", &mail(&v, "Alice <alice@good.test>", USER_ONE, S_FIRST, ago_hours(50), "first@good.test", None, &plain(BODY_FIRST)), ago_hours(50));
    one.deliver(USER_ONE, "INBOX", &mail(&v, "Dora <dora@good.test>", USER_ONE, "Hello from Dora", ago_hours(40), "hello@good.test", None, &plain("Hello.")), ago_hours(40));
    one.deliver(USER_ONE, "INBOX", &mail(&v, "Dora <dora@good.test>", USER_ONE, S_UNSAFE, ago_hours(30), "unsafe@good.test", None, &unsafe_content()), ago_hours(30));
    one.deliver(
        USER_ONE,
        "INBOX",
        &mail(&v, "Dora <dora@good.test>", USER_ONE, &encoded_word("Nested left\u{202E}right"), ago_hours(20), "marked@good.test", None, &unsafe_content()),
        ago_hours(20),
    );
    one.deliver(USER_ONE, "INBOX", &mail(&[], "Alice <alice@good.test>", USER_ONE, S_CLAIMS_ALICE, ago_hours(10), "claims@nowhere.test", None, &unsafe_content()), ago_hours(10));
}

/// No control character (but a line break or a tab) and no direction override in any string of the
/// tree; `left` and `right` are, with something between them, in one string.
fn marked(t: &T, left: &str, right: &str, what: &str) {
    for s in t.strings() {
        for c in s.chars() {
            let control = c.is_control() && c != '\n' && c != '\t';
            let direction = matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}');
            assert!(!control && !direction, "CM8, CM19b: U+{:04X} in {what} is shown as a mark, never as itself: {s:?}", c as u32);
        }
    }
    let found = t.strings().into_iter().any(|s| matches!((s.find(left), s.find(right)), (Some(l), Some(r)) if l + left.len() < r));
    assert!(found, "CM8, CM19b: {what}: « {left} », a mark, then « {right} », in one string:\n{}", t.dump());
}

/// No string of the tree holds anything the message wrote in its body or its attachments.
fn shows_nothing_of_it(t: &T, what: &str) {
    for m in marks() {
        assert!(!t.says(m), "CM8: {what} shows {m:?}, which the message wrote: nothing of it is shown:\n{}", t.dump());
    }
}

// ======================================================================= the gate, the server

#[derive(Clone, Default)]
struct Asked(Arc<Mutex<Vec<String>>>);

struct Names {
    on_loopback: HashMap<String, Vec<IpAddr>>,
    asked: Asked,
}

#[async_trait::async_trait]
impl Resolver for Names {
    async fn resolve(&self, host: &str) -> std::io::Result<Vec<IpAddr>> {
        self.asked.0.lock().unwrap().push(host.to_string());
        self.on_loopback
            .get(&host.to_ascii_lowercase())
            .cloned()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, format!("no test address for {host}")))
    }
}

fn gate_config(ca_der: Vec<u8>, hosts: &[&str], asked: Asked) -> GateConfig {
    let mut on_loopback = HashMap::new();
    for h in hosts {
        on_loopback.insert(h.to_string(), vec![LOOPBACK]);
    }
    GateConfig {
        normal_roots: Roots::Only(vec![ca_der.clone()]),
        pinned: vec![PinnedProvider { hosts: hosts.iter().map(|h| h.to_string()).collect(), roots: vec![ca_der] }],
        resolver: Arc::new(Names { on_loopback, asked }),
        timeouts: Timeouts { resolve: Duration::from_secs(5), connect: Duration::from_secs(10), read: Duration::from_secs(20) },
        allow_loopback_for_tests: true,
        ..GateConfig::builtin()
    }
}

struct Fixture {
    app: App,
    one: ImapServer,
    /// Every mailbox's contents on the server, as the fixture left it before any gesture.
    contents: std::collections::BTreeMap<(String, String), (u32, Vec<(u32, Vec<u8>)>)>,
    /// How many documents she had before mail was fetched.
    documents_before_fetch: usize,
    threads: HashMap<&'static str, String>,
}

fn done(mut f: Fixture) {
    shut_runtime(&mut f.app);
    std::mem::forget(f);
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

fn mail_key(app: &App) -> [u8; 32] {
    app.account_key.as_ref().expect("an account key").derive_mail_store_key()
}

fn area() -> std::path::PathBuf {
    crate::comms::mail_area(PersonaKind::Primary).expect("the persona's mail area")
}

fn write_account(app: &App, host: &str, port: u16, user: &str, provider: Option<&str>) {
    let key = mail_key(app);
    let db = app.db.clone().expect("a store");
    let config =
        EmailAccountConfig { imap_host: host.to_string(), imap_port: port, smtp_host: String::new(), smtp_port: 0, username: user.to_string(), display_name: None };
    let id = AccountId::of(&config);
    MailAccounts::open(&area(), PersonaKind::Primary, key)
        .expect("setup: the accounts' configuration opens")
        .add(MailAccount { config, provider_identifier: provider.map(str::to_string), password: PasswordChoice::PerDevice })
        .expect("setup: the account is added");
    let creds = MailCredentials::open(&area(), PersonaKind::Primary, key, db).expect("setup: the passwords open");
    app.rt.block_on(creds.keep(&id, PASSWORD, PasswordChoice::PerDevice)).expect("setup: her password is kept");
    let consent_key = app.account_key.as_ref().unwrap().derive_mail_consent_key();
    ConsentStore::open(&area(), PersonaKind::Primary, consent_key)
        .expect("setup: the consents open")
        .add_account(Server { host: host.to_string(), port })
        .expect("setup: her consent is kept");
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

fn logouts(server: &ImapServer) -> usize {
    server.commands().iter().filter(|c| c.name == "LOGOUT").count()
}

/// Frames until no `LOGOUT` arrived for two seconds (at most a minute).
fn quiet(f: &mut Fixture) {
    let end = Instant::now() + Duration::from_secs(60);
    let mut last = logouts(&f.one);
    let mut since = Instant::now();
    while Instant::now() < end && since.elapsed() < Duration::from_secs(2) {
        frames(&mut f.app, 1);
        std::thread::sleep(Duration::from_millis(15));
        let now = logouts(&f.one);
        if now != last {
            last = now;
            since = Instant::now();
        }
    }
}

/// One fetch, as « Fetch mail » runs it, waited for.
fn fetch(f: &mut Fixture) {
    quiet(f);
    let before = logouts(&f.one);
    f.app.fetch_mail();
    let one = &f.one;
    let ok = until(&mut f.app, 60, |_| logouts(one) > before);
    assert!(ok, "setup: the fetch reached the account and ended");
    // The store holds every message the server holds, the fetch's end taken by the shell.
    let held: usize = f.one.contents_snapshot().values().map(|(_, m)| m.len()).sum();
    let ok = until(&mut f.app, 60, |a| store(a).messages().len() == held);
    assert!(ok, "setup: the fetch stored every message the server holds ({held})");
    frames(&mut f.app, 10);
    quiet(f);
}

fn documents(app: &App) -> Vec<sovereign_docs::DocumentSummary> {
    let docs = app.docs.clone().expect("setup: the document service");
    app.rt.block_on(docs.list(None)).expect("the documents list")
}

fn make_thread(app: &App, name: &str) -> String {
    let db = app.db.clone().unwrap();
    app.rt
        .block_on(db.create_thread(Thread::new(name.to_string(), String::new())))
        .expect("setup: a thread is made")
        .id_string()
        .expect("setup: the thread has an id")
}

/// Her live threads' names, as a chooser offers them.
fn her_threads(app: &App) -> BTreeSet<String> {
    let db = app.db.clone().unwrap();
    app.rt
        .block_on(db.list_threads())
        .unwrap_or_default()
        .into_iter()
        .filter(|t| t.deleted_at.is_none() && !t.is_ended())
        .map(|t| t.name)
        .collect()
}

/// Her mail fetched into the persona's store, her three threads made, the inbox not yet open.
fn with_mail(tag: &str) -> Fixture {
    let mut app = unlocked(tag);
    let mut threads = HashMap::new();
    for name in [PROJECTS, GARDEN] {
        threads.insert(name, make_thread(&app, name));
    }
    app.load_workspace_now();
    let ca = Ca::root("C-COMMS CM8 Unsafe Test Root", "C-COMMS CM8 Unsafe Test Authority");
    let one = app.rt.block_on(ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)));
    one.add_user(USER_ONE, PASSWORD);
    deliver_her_mail(&one);
    write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE));
    let asked = Asked::default();
    let der = ca.der();
    app.mail_gate_config = Arc::new(move || gate_config(der.clone(), &[HOST_ONE], asked.clone()));
    app.mail_switch = true;
    let documents_before_fetch = documents(&app).len();
    app.install_mail_host();
    assert!(app.mail_host_installed(), "setup: mail is on, the persona's mail host is installed");
    let contents = one.contents_snapshot();
    let mut f = Fixture { app, one, contents, documents_before_fetch, threads };
    fetch(&mut f);
    f.app.notice = None;
    f
}

/// CM1: every command the server received is in the closed list, no flag changed, no mailbox's
/// contents changed.
fn nothing_written_to_the_server(f: &Fixture, what: &str) {
    for c in f.one.commands() {
        assert!(CM1_COMMANDS.contains(&c.name.as_str()), "CM28, CM1: {what} writes nothing to the server, yet it received {}", c.shown());
    }
    assert!(f.one.flag_changes().is_empty(), "CM28, CM1: {what} changed a flag on the server: {:?}", f.one.flag_changes());
    assert_eq!(f.one.contents_snapshot(), f.contents, "CM28, CM1: {what} changed a mailbox's contents on the server");
}

// ======================================================================= the store, read back

fn store(app: &App) -> MailStore {
    MailStore::open(&area(), PersonaKind::Primary, mail_key(app)).expect("the store opens again, read back")
}

fn additions(app: &App) -> sovereign_comms::mail::Additions {
    app.rt.block_on(MailAdditions::new(app.db.clone().unwrap()).read()).expect("her additions read")
}

/// How many rows of her additions the persona's graph store holds, undone ones included.
fn addition_rows(app: &App) -> usize {
    let db = app.db.clone().unwrap();
    app.rt.block_on(db.list_mail_additions_including_deleted()).expect("the additions' rows").len()
}

fn message_by_subject(app: &App, subject: &str) -> StoredMessage {
    let s = store(app);
    let header = format!("\r\nSubject: {subject}\r\n");
    s.messages()
        .into_iter()
        .find(|m| s.original(&m.identity).is_ok_and(|raw| String::from_utf8_lossy(&raw).contains(&header)))
        .unwrap_or_else(|| panic!("setup: the store holds « {subject} »"))
}

fn hidden(app: &App, subject: &str) -> bool {
    message_by_subject(app, subject).hidden
}

fn acts(app: &App, address: &str) -> u32 {
    let s = store(app);
    s.inbox(&additions(app), Utc::now()).entries.into_iter().find(|e| e.address == address).map(|e| e.acts).expect("the contact is in the crate's inbox")
}

// ======================================================================= the tree, as read

struct T {
    up: TreeUpdate,
}

impl T {
    fn of(app: &mut App) -> T {
        frames(app, 1);
        T { up: app.build_a11y_tree() }
    }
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
    fn strings_of(&self, id: NodeId) -> Vec<String> {
        let mut v = Vec::new();
        for i in self.under(id) {
            v.push(self.spoken(i));
            if let Some(n) = self.node(i) {
                v.extend(n.label().map(str::to_string));
                v.extend(n.value().map(str::to_string));
                v.extend(n.description().map(str::to_string));
            }
        }
        v
    }
    fn strings(&self) -> Vec<String> {
        self.strings_of(self.root())
    }
    fn says(&self, text: &str) -> bool {
        self.strings().iter().any(|s| s.contains(text))
    }
    fn says_in(&self, scope: NodeId, text: &str) -> bool {
        self.strings_of(scope).iter().any(|s| s.contains(text))
    }
    fn items_in(&self, scope: NodeId) -> Vec<NodeId> {
        self.under(scope).into_iter().filter(|id| self.role(*id) == AkRole::ListItem).collect()
    }
    fn items(&self) -> Vec<NodeId> {
        self.items_in(self.root())
    }
    fn item_starting(&self, prefix: &str) -> Option<NodeId> {
        self.items().into_iter().find(|id| self.spoken(*id).starts_with(prefix))
    }
    fn item_holding(&self, part: &str) -> Option<NodeId> {
        self.items().into_iter().find(|id| self.spoken(*id).contains(part))
    }
    fn button_in(&self, scope: NodeId, name: &str) -> Option<NodeId> {
        self.under(scope).into_iter().find(|id| is_button(self.role(*id)) && self.spoken(*id) == name)
    }
    fn button(&self, name: &str) -> Option<NodeId> {
        self.button_in(self.root(), name)
    }
    fn buttons_in(&self, scope: NodeId) -> Vec<NodeId> {
        self.under(scope).into_iter().filter(|id| is_button(self.role(*id))).collect()
    }
    fn exactly(&self, text: &str) -> Option<NodeId> {
        self.reachable().into_iter().find(|id| self.spoken(*id) == text)
    }
    fn index_of(&self, id: NodeId) -> usize {
        self.reachable().iter().position(|i| *i == id).unwrap_or(usize::MAX)
    }
    fn dialogs(&self) -> Vec<NodeId> {
        self.reachable()
            .into_iter()
            .filter(|id| matches!(self.role(*id), AkRole::Dialog | AkRole::AlertDialog) && self.node(*id).is_some_and(|n| n.is_modal()))
            .collect()
    }
    fn dialog(&self) -> Option<NodeId> {
        self.dialogs().into_iter().next()
    }
    fn radio_group_in(&self, scope: NodeId) -> Option<NodeId> {
        self.under(scope).into_iter().find(|id| self.role(*id) == AkRole::RadioGroup)
    }
    fn group_named(&self, name: &str) -> Option<NodeId> {
        self.reachable().into_iter().find(|id| self.role(*id) == AkRole::RadioGroup && self.spoken(*id) == name)
    }
    fn radios(&self, scope: NodeId) -> Vec<NodeId> {
        self.under(scope).into_iter().filter(|id| self.role(*id) == AkRole::RadioButton).collect()
    }
    fn checked(&self, id: NodeId) -> bool {
        self.node(id).and_then(|n| n.toggled()) == Some(Toggled::True)
    }
    fn selected(&self, id: NodeId) -> bool {
        self.node(id).and_then(|n| n.is_selected()) == Some(true)
    }
    fn takes(&self, id: NodeId, a: Action) -> bool {
        self.node(id).is_some_and(|n| n.supports_action(a))
    }
    fn dump(&self) -> String {
        self.reachable()
            .iter()
            .map(|id| {
                let n = self.node(*id).unwrap();
                format!(
                    "{id:?} {:?} {:?} value={:?} toggled={:?} selected={:?} modal={} live={:?}",
                    n.role(),
                    self.spoken(*id),
                    n.value(),
                    n.toggled(),
                    n.is_selected(),
                    n.is_modal(),
                    n.live()
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

// ======================================================================= pressing, as she does

fn act(app: &mut App, id: NodeId, action: Action) {
    app.a11y_action(ActionRequest { action, target_tree: TreeId::ROOT, target_node: id, data: None });
    frames(app, 3);
}

fn click(app: &mut App, id: NodeId) {
    act(app, id, Action::Click);
}

fn press(app: &mut App, k: NamedKey) {
    let text = match k {
        NamedKey::Space => Some(" "),
        NamedKey::Enter => Some("\r"),
        _ => None,
    };
    app.key_pressed(&Key::Named(k), text, ModifiersState::empty());
    frames(app, 2);
}

fn shift_tab(app: &mut App) {
    app.key_pressed(&Key::Named(NamedKey::Tab), None, ModifiersState::SHIFT);
    frames(app, 2);
}

fn focus_role(app: &mut App) -> AkRole {
    let t = T::of(app);
    t.role(t.up.focus)
}

fn ctrl_z(app: &mut App) {
    app.key_pressed(&Key::Character("z".into()), None, ModifiersState::CONTROL);
    frames(app, 2);
}

fn type_char(app: &mut App, c: &str) {
    app.key_pressed(&Key::Character(c.into()), Some(c), ModifiersState::empty());
    frames(app, 2);
}

fn inbox_open(app: &App) -> bool {
    app.windows.iter().any(|w| matches!(w.content, super::WindowContent::Inbox(_)))
}

fn open_inbox(app: &mut App) -> T {
    type_char(app, "i");
    assert!(inbox_open(app), "`i` opens the inbox");
    let t = T::of(app);
    assert!(!t.items().is_empty(), "setup: the inbox lists her mail:\n{}", t.dump());
    t
}

fn click_button(app: &mut App, name: &str) -> T {
    let t = T::of(app);
    let id = t.button(name).unwrap_or_else(|| panic!("a button « {name} »:\n{}", t.dump()));
    assert!(t.takes(id, Action::Click) && t.takes(id, Action::Focus), "CM28: « {name} » takes Click and Focus");
    click(app, id);
    T::of(app)
}

/// Goes up (Backspace) until the list of her entries is shown, then opens the entry `prefix`.
fn entry(app: &mut App, prefix: &str) -> T {
    for _ in 0..4 {
        let t = T::of(app);
        if t.dialog().is_none() && t.button(BACK).is_none() {
            break;
        }
        press(app, NamedKey::Backspace);
    }
    let t = T::of(app);
    let id = t.item_starting(prefix).unwrap_or_else(|| panic!("the entry « {prefix}… »:\n{}", t.dump()));
    click(app, id);
    T::of(app)
}

/// Opens the message `subject` from the entry `prefix`.
fn message(app: &mut App, prefix: &str, subject: &str) -> T {
    let t = entry(app, prefix);
    let id = t.item_holding(subject).unwrap_or_else(|| panic!("the line of « {subject} »:\n{}", t.dump()));
    click(app, id);
    let t = T::of(app);
    assert!(t.button(HIDE).is_some(), "setup: « {subject} » opened:\n{}", t.dump());
    t
}

/// The thread list's item named `thread` in the dialog shown, clicked.
fn choose_thread(app: &mut App, thread: &str) -> T {
    let t = T::of(app);
    let d = t.dialog().unwrap_or_else(|| panic!("a dialog is shown:\n{}", t.dump()));
    let item = t.items_in(d).into_iter().find(|id| t.spoken(*id) == thread).unwrap_or_else(|| panic!("the thread « {thread} » in the list:\n{}", t.dump()));
    click(app, item);
    T::of(app)
}

/// The dialog's button that is not « Cancel ».
fn other_button(t: &T, d: NodeId) -> NodeId {
    let others: Vec<NodeId> = t.buttons_in(d).into_iter().filter(|id| t.spoken(*id) != CANCEL).collect();
    assert_eq!(others.len(), 1, "the dialog has « {CANCEL} » and one other button:\n{}", t.dump());
    others[0]
}

// ======================================================================= hearing, by the adapter's rule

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

struct Ear {
    tree: Tree,
    said: Vec<String>,
}

impl Ear {
    fn on(app: &mut App) -> Ear {
        app.build_scene(W, H);
        Ear { tree: Tree::new(app.build_a11y_tree(), true), said: Vec::new() }
    }
    fn frame(&mut self, app: &mut App) {
        app.build_scene(W, H);
        let up = app.build_a11y_tree();
        let mut ev = Events::default();
        self.tree.update_and_process_changes(up, &mut ev);
        self.said.extend(ev.said);
    }
    fn heard(&self, text: &str) -> usize {
        self.said.iter().filter(|s| s.contains(text)).count()
    }
}

// ======================================================================= the scenarios

mod scenarios {
    use super::*;

    /// The line of `subject` in the view shown.
    fn line_of(t: &T, subject: &str) -> String {
        t.item_holding(subject).map(|id| t.spoken(id)).unwrap_or_else(|| panic!("the line of « {subject} »:\n{}", t.dump()))
    }

    fn links(t: &T) -> Vec<String> {
        t.reachable().into_iter().filter(|id| t.role(*id) == AkRole::Link).map(|id| t.spoken(id)).collect()
    }

    /// CM8: a message that cannot be read safely keeps its place, its line ending « could not be
    /// read safely »; opened, the one sentence where its text would be, no cause named, nothing it
    /// wrote shown; its sender and subject under the usual rules and marks; with no provider's line
    /// read it is not verified; nothing of it reaches the assistant.
    pub(super) fn cm8_a_message_that_cannot_be_read_safely_is_listed_and_opened_as_that() {
        let mut f = with_mail("cm8-unsafe-shown");
        open_inbox(&mut f.app);

        // Dora's entry: her message that reads, and the two that cannot be read safely.
        let t = entry(&mut f.app, "Dora");
        let line = line_of(&t, S_UNSAFE);
        assert!(line.ends_with(LINE_ENDS), "CM8: its line ends with « {LINE_ENDS} » (its tree name carries the words): {line:?}");
        let fine = line_of(&t, "Hello from Dora");
        assert!(!fine.contains(LINE_ENDS), "CM8: only a message that cannot be read safely says so: {fine:?}");
        let marked_line = line_of(&t, "Nested left");
        assert!(marked_line.ends_with(LINE_ENDS), "CM8: {marked_line:?}");
        marked(&t, "Nested left", "right", "the subject of a message that cannot be read safely, on its line");
        shows_nothing_of_it(&t, "Dora's list");

        // Opened.
        let id = t.item_holding(S_UNSAFE).unwrap();
        click(&mut f.app, id);
        frames(&mut f.app, 10);
        let t = T::of(&mut f.app);
        assert!(t.says(NOT_READ_SAFELY), "CM8: opened, « {NOT_READ_SAFELY} » where its text would be:\n{}", t.dump());
        for cause in CAUSES {
            assert!(!t.says(cause), "CM8: whatever the cause, none named ({cause:?}):\n{}", t.dump());
        }
        shows_nothing_of_it(&t, "the opened message");
        assert!(t.says(S_UNSAFE), "CM8: what the walk read before it stopped: its subject:\n{}", t.dump());
        assert!(t.says(DORA), "CM8: what the walk read before it stopped: its sender:\n{}", t.dump());
        assert!(links(&t).is_empty(), "CM8: no link of it in the tree: {:?}", links(&t));

        // The marked one, opened.
        let t = entry(&mut f.app, "Dora");
        let id = t.item_holding("Nested left").unwrap();
        click(&mut f.app, id);
        frames(&mut f.app, 10);
        let t = T::of(&mut f.app);
        assert!(t.says(NOT_READ_SAFELY), "CM8: the marked message opened says the sentence:\n{}", t.dump());
        marked(&t, "Nested left", "right", "the opened subject of a message that cannot be read safely");

        // A message claiming Alice's address with no provider's line: never better than not verified.
        let t = entry(&mut f.app, "Alice");
        assert!(t.item_holding(S_CLAIMS_ALICE).is_none(), "CM8, CM24: with no provider's line read, it is not Alice's message:\n{}", t.dump());
        let t = entry(&mut f.app, NOT_RECOGNIZED);
        let line = line_of(&t, S_CLAIMS_ALICE);
        assert!(line.ends_with(LINE_ENDS), "CM8: {line:?}");
        let id = t.item_holding(S_CLAIMS_ALICE).unwrap();
        assert!(
            t.strings_of(id).iter().any(|s| s.contains(&format!("Sender not verified by {PROVIDER_ONE}"))),
            "CM8, CM24: its line says it is not verified: {:?}",
            t.strings_of(id)
        );

        // Nothing of it reaches the assistant.
        let source = f.app.mail_host.as_ref().expect("the mail host").source();
        for m in source.search_mail("") {
            let text = match &m.body {
                sovereign_comms::mail_for_model::MailBody::Tokenised(s)
                | sovereign_comms::mail_for_model::MailBody::NotScanned(s)
                | sovereign_comms::mail_for_model::MailBody::InPlace(s) => s.clone(),
            };
            for mark in marks() {
                assert!(!text.contains(mark), "CM8, CM11: the assistant is given {mark:?}, which a message that cannot be read safely wrote");
            }
        }
        for mark in marks() {
            assert!(source.search_mail(mark).is_empty(), "CM8, CM11: a search of the assistant finds {mark:?}");
        }
        done(f);
    }

    /// CM8, CM28: no document is made from a message that cannot be read safely nor from its
    /// attachments: « Make a document » offers them as unavailable and says why.
    pub(super) fn cm8_no_document_is_made_from_a_message_that_cannot_be_read_safely() {
        let mut f = with_mail("cm8-unsafe-document");
        open_inbox(&mut f.app);
        message(&mut f.app, "Dora", S_UNSAFE);
        let t = click_button(&mut f.app, MAKE_A_DOCUMENT);
        let d = t.dialog().unwrap_or_else(|| panic!("CM28: « {MAKE_A_DOCUMENT} » opens its dialog:\n{}", t.dump()));
        assert_eq!(t.spoken(d), MAKE_DIALOG, "CM28: the dialog's name");
        let group = t.radio_group_in(d).unwrap_or_else(|| panic!("CM28: what to make it from:\n{}", t.dump()));
        let radios: Vec<(NodeId, String)> = t.radios(group).into_iter().map(|id| (id, t.spoken(id))).collect();
        assert!(!radios.is_empty(), "CM8: the message's text is offered, as unavailable:\n{}", t.dump());
        assert!(radios[0].1.starts_with(THE_TEXT), "CM28: « {THE_TEXT} » first: {:?}", radios[0].1);
        for (id, name) in &radios {
            let label = if name.starts_with(THE_TEXT) {
                THE_TEXT
            } else if name.contains(ATTACHMENT_EARLY) {
                ATTACHMENT_EARLY
            } else {
                ""
            };
            assert!(name.trim().len() > label.len(), "CM8: « {name} » is offered as unavailable and says why: its name holds more than its label");
            assert!(!t.checked(*id), "CM8: « {name} » is not chosen, being unavailable:\n{}", t.dump());
        }
        for (id, name) in radios.clone() {
            click(&mut f.app, id);
            let t = T::of(&mut f.app);
            assert!(!t.checked(id), "CM8: « {name} » cannot be chosen by a click:\n{}", t.dump());
        }
        let before: BTreeSet<String> = documents(&f.app).into_iter().map(|d| d.id).collect();
        let t = choose_thread(&mut f.app, GARDEN);
        let d = t.dialog().unwrap_or_else(|| panic!("the dialog stays:\n{}", t.dump()));
        click(&mut f.app, other_button(&t, d));
        until(&mut f.app, 5, |a| documents(a).len() > before.len());
        frames(&mut f.app, 10);
        let made: Vec<String> = documents(&f.app).into_iter().filter(|d| !before.contains(&d.id)).map(|d| d.title).collect();
        assert!(made.is_empty(), "CM8: no document is made from a message that cannot be read safely, nor from its attachments: {made:?}");
        nothing_written_to_the_server(&f, "« Make a document » on a message that cannot be read safely");
        done(f);
    }

    /// CM8: her gestures work on a message that cannot be read safely: hide, bring back, file.
    pub(super) fn cm8_her_gestures_work_on_a_message_that_cannot_be_read_safely() {
        let mut f = with_mail("cm8-unsafe-gestures");
        open_inbox(&mut f.app);

        // Hide.
        message(&mut f.app, "Dora", S_UNSAFE);
        let t = click_button(&mut f.app, HIDE);
        assert!(t.says(TOAST), "CM8, CM28: hiding it shows the toast:\n{}", t.dump());
        assert!(hidden(&f.app, S_UNSAFE), "CM8, CM3: the store says it hidden on this device");
        let t = entry(&mut f.app, "Dora");
        assert!(t.item_holding(S_UNSAFE).is_none(), "CM8, CM3: hidden, it leaves Dora's list:\n{}", t.dump());

        // Bring back.
        let hm = t.exactly(&hidden_messages(1)).unwrap_or_else(|| panic!("CM28: « {} » ends the view:\n{}", hidden_messages(1), t.dump()));
        click(&mut f.app, hm);
        let t = T::of(&mut f.app);
        let bb = t.button(BRING_BACK).unwrap_or_else(|| panic!("CM28: « {BRING_BACK} » for the hidden message:\n{}", t.dump()));
        click(&mut f.app, bb);
        frames(&mut f.app, 5);
        assert!(!hidden(&f.app, S_UNSAFE), "CM8, CM28: brought back, the store no longer says it hidden");
        let t = entry(&mut f.app, "Dora");
        assert!(t.item_holding(S_UNSAFE).is_some(), "CM8, CM28: brought back, it is in Dora's list again:\n{}", t.dump());

        // File one message.
        message(&mut f.app, "Dora", S_UNSAFE);
        let t = click_button(&mut f.app, FILE_INTO);
        let d = t.dialog().unwrap_or_else(|| panic!("CM28: « {FILE_INTO} » opens its dialog:\n{}", t.dump()));
        assert_eq!(t.spoken(d), FILE_DIALOG);
        let t = choose_thread(&mut f.app, PROJECTS);
        let d = t.dialog().unwrap();
        let file = t.button_in(d, FILE).unwrap_or_else(|| panic!("« {FILE} »:\n{}", t.dump()));
        click(&mut f.app, file);
        frames(&mut f.app, 5);
        let t = T::of(&mut f.app);
        assert!(t.says(&in_thread(PROJECTS)), "CM8, CM17: filed, the opened message says « {} »:\n{}", in_thread(PROJECTS), t.dump());
        nothing_written_to_the_server(&f, "her gestures on a message that cannot be read safely");
        done(f);
    }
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
    };
}

launched!(
    cm8_a_message_that_cannot_be_read_safely_is_listed_and_opened_as_that,
    cm8_no_document_is_made_from_a_message_that_cannot_be_read_safely,
    cm8_her_gestures_work_on_a_message_that_cannot_be_read_safely,
);

/// One launch, run by its parent test in a child process on a profile of its own.
#[test]
#[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    match scenario.as_str() {
        "cm8_a_message_that_cannot_be_read_safely_is_listed_and_opened_as_that" => {
            scenarios::cm8_a_message_that_cannot_be_read_safely_is_listed_and_opened_as_that()
        }
        "cm8_no_document_is_made_from_a_message_that_cannot_be_read_safely" => {
            scenarios::cm8_no_document_is_made_from_a_message_that_cannot_be_read_safely()
        }
        "cm8_her_gestures_work_on_a_message_that_cannot_be_read_safely" => scenarios::cm8_her_gestures_work_on_a_message_that_cannot_be_read_safely(),
        other => panic!("unknown scenario {other}"),
    }
}
