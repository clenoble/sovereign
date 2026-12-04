//! **The mend placed after step L4e: an attachment with no text Sovereign can show, in « Make a
//! document »** (spec ch. 13, C-COMMS, CM28 at v2.0.213, with CM12). Behaviours on a real, headless
//! `App`, read and pressed through the accessibility tree, its actions and the keys, as she reaches
//! them. Nothing drives or captures the desktop.
//!
//! **Each test is one launch of this binary in a child process, on a temporary profile of its own**
//! (`SOVEREIGN_DATA_DIR`), as the L4c, L4d and L4e tests are. The fixture is L4e's
//! (`c_comms_l4e_tests.rs`), copied here so that L4e's file stays as its author left it: a real
//! fetch from the mail engine's recording IMAP server on loopback, behind the persona's gate, her
//! three threads made before the inbox opens. One change to it: Bob's message, which carries a text
//! attachment and a PDF in L4e, also carries an image (`photo.png`), the contract's second example.
//!
//! **The contract's words** (CM28): « « Make a document » (CM12) opens a dialog of the kind of SQ1
//! named « Make a document from this message »: what to make it from, as radio buttons (« The
//! message's text », then each attachment by its name), the first chosen; […] **An attachment with
//! no text Sovereign can show** (a PDF, an image) is listed by its name with « no text Sovereign can
//! show yet », and cannot be chosen: nothing is made from it in v0.0.14, so no empty document lands
//! in her thread and travels. Decision made by Claude Fable 5.2 (2026-11-28), based on principles
//! set by the project owner (2026-11-14). » And, of the dialog's keys: « the arrow keys move in a
//! radio group or the thread list, Space chooses ». The changelog of v2.0.213: « an attachment with
//! no text Sovereign can show is listed with « no text Sovereign can show yet » and cannot be chosen
//! in « Make a document ». »
//!
//! As built at L4e, every attachment can be chosen, and one with no text makes a document that says
//! so in a sentence.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - « An attachment with no text Sovereign can show (a PDF, an image) »: in this fixture, the PDF
//!   (`application/pdf`) and the image (`image/png`) have none; the attachment of type `text/plain`
//!   has text. Nothing else about which types have text is read.
//! - « Listed by its name with « no text Sovereign can show yet » »: its radio button is still in the
//!   « from what » group, in its place among the attachments, and its spoken name holds both the
//!   attachment's file name and « no text Sovereign can show yet ». A radio button of an attachment
//!   with text, and « The message's text », hold no such words.
//! - « Cannot be chosen »: a Click on its radio button, through the tree's actions, leaves it
//!   unchecked and leaves checked the button that was checked before; Space, pressed while the focus
//!   is on it, does the same; and no arrow press ever leaves it checked. Whether the arrows stop on
//!   it, whether it takes the focus, and whether it is marked disabled in the tree are not read: the
//!   contract says none of them. Enter on a radio button is not pressed (the contract gives it no
//!   meaning there).
//! - « Nothing is made from it »: after a Click on it, a thread chosen and « Make the document »
//!   pressed, no new document has a provenance that says it came from an attachment
//!   (`Provenance::Mail` with `MailPart::Attachment`), and any new document holds the message's text
//!   (the choice that stayed). Whether a document is made at all then is not read.
//! - « An attachment with text » stays choosable: a Click on its radio button checks it, and it
//!   alone; a later Click on an attachment with no text leaves it checked.
//!
//! **The seams** are L4e's, unchanged (`App::fetch_mail`, `App::mail_gate_config`,
//! `App::install_mail_host`, `App::mail_host_installed`, `App::docs`, the persona's threads, the mail
//! store read back), and the provenance L4e built: `sovereign_docs::Provenance::Mail { part, .. }`
//! with `sovereign_docs::MailPart::{Text, Attachment(u32)}` (exists), read to say a document was not
//! made from an attachment. No new seam.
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
use sovereign_docs::{MailPart, Provenance};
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

/// Her mail: Alice (two received, one of hers sent in between), Bob (a message with a text
/// attachment, a PDF and an image), and a stranger her provider did not verify (two messages).
fn deliver_her_mail(one: &ImapServer) {
    let v = vec![verified_by(PROVIDER_ONE, "good.test")];
    one.deliver_with_flags(
        USER_ONE,
        "INBOX",
        &mail(&v, "Alice Old <alice@good.test>", USER_ONE, S_FIRST, ago_hours(144), "first@good.test", None, &plain(BODY_FIRST)),
        ago_hours(144),
        &["\\Seen"],
    );
    one.deliver_with_flags(
        USER_ONE,
        "Sent",
        &mail(&[], USER_ONE, "Alice <alice@good.test>", S_HERS, ago_hours(120), "hers@one.test", Some("first@good.test"), &plain("Yes, gladly.")),
        ago_hours(120),
        &["\\Seen"],
    );
    one.deliver(
        USER_ONE,
        "INBOX",
        &mail(&v, "Alice New <alice@good.test>", USER_ONE, S_LATEST, ago_hours(30), "latest@good.test", Some("hers@one.test"), &plain("See you there at noon.")),
        ago_hours(24),
    );
    let multipart = format!(
        "Content-Type: multipart/mixed; boundary=\"b1\"\r\n\r\n--b1\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\n{BODY_MINUTES}\r\n\
         --b1\r\nContent-Type: text/plain; charset=UTF-8; name=\"{ATTACHMENT_TEXT}\"\r\nContent-Disposition: attachment; filename=\"{ATTACHMENT_TEXT}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n\
         --b1\r\nContent-Type: application/pdf; name=\"{ATTACHMENT_PDF}\"\r\nContent-Disposition: attachment; filename=\"{ATTACHMENT_PDF}\"\r\nContent-Transfer-Encoding: base64\r\n\r\nJVBERi0xLjQK\r\n\
         --b1\r\nContent-Type: image/png; name=\"{ATTACHMENT_IMAGE}\"\r\nContent-Disposition: attachment; filename=\"{ATTACHMENT_IMAGE}\"\r\nContent-Transfer-Encoding: base64\r\n\r\niVBORw0KGgo=\r\n--b1--\r\n",
        base64(ATTACHMENT_TEXT_BODY.as_bytes())
    );
    one.deliver(USER_ONE, "INBOX", &mail(&v, "Bob <bob@good.test>", USER_ONE, S_MINUTES, ago_hours(72), "minutes@good.test", None, &multipart), ago_hours(72));
    for (subject, h, id) in [(S_PRIZE_ONE, 20, "prize1@nowhere.test"), (S_PRIZE_TWO, 40, "prize2@nowhere.test")] {
        one.deliver(USER_ONE, "INBOX", &mail(&[], "Stranger <stranger@nowhere.test>", USER_ONE, subject, ago_hours(h), id, None, &plain("You won.")), ago_hours(h));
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
    for name in [PROJECTS, GARDEN, ARCHIVE] {
        threads.insert(name, make_thread(&app, name));
    }
    app.load_workspace_now();
    let ca = Ca::root("C-COMMS CM28 Mend Test Root", "C-COMMS CM28 Mend Test Authority");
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

    /// The « from what » group of the dialog shown: its radio buttons, with their spoken names.
    fn sources(t: &T) -> Vec<(NodeId, String)> {
        let d = t.dialog().unwrap_or_else(|| panic!("the dialog is shown:\n{}", t.dump()));
        let group = t.radio_group_in(d).unwrap_or_else(|| panic!("CM28: what to make it from, a radio group:\n{}", t.dump()));
        t.radios(group).into_iter().map(|id| (id, t.spoken(id))).collect()
    }

    fn source(t: &T, part: &str) -> NodeId {
        sources(t).into_iter().find(|(_, n)| n.contains(part)).map(|(id, _)| id).unwrap_or_else(|| panic!("the radio button of « {part} »:\n{}", t.dump()))
    }

    /// The spoken names of the radio buttons checked.
    fn checked_names(t: &T) -> Vec<String> {
        sources(t).into_iter().filter(|(id, _)| t.checked(*id)).map(|(_, n)| n).collect()
    }

    fn has_no_text(name: &str) -> bool {
        name.contains(ATTACHMENT_PDF) || name.contains(ATTACHMENT_IMAGE)
    }

    fn make_dialog_on_bobs_message(f: &mut Fixture) -> T {
        open_inbox(&mut f.app);
        message(&mut f.app, "Bob", S_MINUTES);
        let t = click_button(&mut f.app, MAKE_A_DOCUMENT);
        let d = t.dialog().unwrap_or_else(|| panic!("CM28, SQ1: a modal dialog:\n{}", t.dump()));
        assert_eq!(t.spoken(d), MAKE_DIALOG, "setup: the dialog is « {MAKE_DIALOG} »");
        t
    }

    /// CM28: an attachment with no text Sovereign can show is listed in the « from what » group, by
    /// its name with « no text Sovereign can show yet », and a click does not choose it; an attachment
    /// with text is listed without those words and a click chooses it.
    pub(super) fn cm28_an_attachment_with_no_text_is_listed_and_a_click_does_not_choose_it() {
        let mut f = with_mail("mend-no-text-click");
        let t = make_dialog_on_bobs_message(&mut f);
        let names: Vec<String> = sources(&t).into_iter().map(|(_, n)| n).collect();
        assert_eq!(names.len(), 4, "CM28: the message's text, then each attachment, those with no text included: {names:?}");
        assert_eq!(names[0], THE_TEXT, "CM28: « {THE_TEXT} » first");
        assert!(names[1].contains(ATTACHMENT_TEXT), "CM28: then each attachment by its name, in order: {names:?}");
        assert!(names[2].contains(ATTACHMENT_PDF), "CM28: the PDF listed by its name, in its place: {names:?}");
        assert!(names[3].contains(ATTACHMENT_IMAGE), "CM28: the image listed by its name, in its place: {names:?}");
        for n in &names[2..] {
            assert!(n.contains(NO_TEXT_YET), "CM28: an attachment with no text is listed with « {NO_TEXT_YET} »: {n:?}");
        }
        for n in &names[..2] {
            assert!(!n.contains(NO_TEXT_YET), "CM28: « {NO_TEXT_YET} » only on an attachment with no text: {n:?}");
        }
        assert_eq!(checked_names(&t), vec![THE_TEXT.to_string()], "CM28: the first chosen:\n{}", t.dump());

        // A click on either attachment with no text chooses nothing; the text stays chosen.
        for part in [ATTACHMENT_PDF, ATTACHMENT_IMAGE] {
            let id = source(&T::of(&mut f.app), part);
            click(&mut f.app, id);
            let t = T::of(&mut f.app);
            assert!(t.dialog().is_some(), "the dialog stays:\n{}", t.dump());
            assert!(!t.checked(source(&t, part)), "CM28: « {part} », with no text, cannot be chosen by a click:\n{}", t.dump());
            assert_eq!(checked_names(&t), vec![THE_TEXT.to_string()], "CM28: the choice before the click stays, and only it:\n{}", t.dump());
        }

        // The attachment with text stays choosable, and a click on one with no text does not undo it.
        let id = source(&T::of(&mut f.app), ATTACHMENT_TEXT);
        click(&mut f.app, id);
        let t = T::of(&mut f.app);
        let checked = checked_names(&t);
        assert!(checked.len() == 1 && checked[0].contains(ATTACHMENT_TEXT), "CM28: an attachment with text is chosen by a click, and only it: {checked:?}");
        let id = source(&t, ATTACHMENT_PDF);
        click(&mut f.app, id);
        let t = T::of(&mut f.app);
        let checked = checked_names(&t);
        assert!(checked.len() == 1 && checked[0].contains(ATTACHMENT_TEXT), "CM28: a click on the PDF leaves the attachment with text chosen: {checked:?}");
        done(f);
    }

    /// CM28: through the keys, the arrows and Space never leave an attachment with no text chosen.
    pub(super) fn cm28_an_attachment_with_no_text_cannot_be_chosen_by_the_keys() {
        let mut f = with_mail("mend-no-text-keys");
        make_dialog_on_bobs_message(&mut f);
        for _ in 0..12 {
            if focus_role(&mut f.app) == AkRole::RadioButton {
                break;
            }
            press(&mut f.app, NamedKey::Tab);
        }
        let t = T::of(&mut f.app);
        assert_eq!(t.role(t.up.focus), AkRole::RadioButton, "setup: Tab reaches the radio group:\n{}", t.dump());

        // Down through the group, twice round; Space on every button the focus stops on.
        let mut met_no_text = 0;
        let mut met_with_text = false;
        for _ in 0..8 {
            press(&mut f.app, NamedKey::ArrowDown);
            let t = T::of(&mut f.app);
            for n in checked_names(&t) {
                assert!(!has_no_text(&n), "CM28: an arrow left « {n} », with no text, chosen:\n{}", t.dump());
            }
            if t.role(t.up.focus) != AkRole::RadioButton {
                continue;
            }
            let at = t.up.focus;
            let name = t.spoken(at);
            let before = checked_names(&t);
            press(&mut f.app, NamedKey::Space);
            let t = T::of(&mut f.app);
            assert!(t.dialog().is_some(), "Space on a radio button leaves the dialog shown:\n{}", t.dump());
            if has_no_text(&name) {
                met_no_text += 1;
                assert!(!t.checked(at), "CM28: Space does not choose « {name} », with no text:\n{}", t.dump());
                assert_eq!(checked_names(&t), before, "CM28: Space on « {name} » leaves the choice as it was:\n{}", t.dump());
            } else if name.contains(ATTACHMENT_TEXT) {
                met_with_text = true;
                assert!(t.checked(at), "CM28: Space chooses « {name} », an attachment with text:\n{}", t.dump());
            }
        }
        assert!(met_with_text, "setup: the arrows reach the attachment with text");
        eprintln!("the arrows stopped {met_no_text} times on an attachment with no text");
        done(f);
    }

    /// CM28: after a click on an attachment with no text, a thread chosen and « Make the document »
    /// pressed, nothing is made from an attachment; what is made, if anything, holds the message's
    /// text, which stayed chosen.
    pub(super) fn cm28_nothing_is_made_from_an_attachment_with_no_text() {
        let mut f = with_mail("mend-no-text-make");
        let t = make_dialog_on_bobs_message(&mut f);
        let before: BTreeSet<String> = documents(&f.app).into_iter().map(|d| d.id).collect();
        click(&mut f.app, source(&t, ATTACHMENT_PDF));
        let t = choose_thread(&mut f.app, GARDEN);
        let d = t.dialog().unwrap_or_else(|| panic!("the dialog:\n{}", t.dump()));
        click(&mut f.app, other_button(&t, d));
        until(&mut f.app, 10, |a| documents(a).len() > before.len());
        frames(&mut f.app, 10);
        let docs = f.app.docs.clone().unwrap();
        for made in documents(&f.app).into_iter().filter(|d| !before.contains(&d.id)) {
            let view = f.app.rt.block_on(docs.read(&made.id)).expect("the document reads");
            assert!(
                !matches!(view.provenance, Provenance::Mail { part: MailPart::Attachment(_), .. }),
                "CM28: nothing is made from an attachment with no text, yet « {} » says it came from an attachment: {:?}\n{:?}",
                made.title,
                view.provenance,
                view.plain_text()
            );
            assert!(view.plain_text().contains(BODY_MINUTES), "CM28: what is made holds the message's text, which stayed chosen: {:?}", view.plain_text());
        }
        nothing_written_to_the_server(&f, "making a document");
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
    cm28_an_attachment_with_no_text_is_listed_and_a_click_does_not_choose_it,
    cm28_an_attachment_with_no_text_cannot_be_chosen_by_the_keys,
    cm28_nothing_is_made_from_an_attachment_with_no_text,
);

/// One launch, run by its parent test in a child process on a profile of its own.
#[test]
#[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    match scenario.as_str() {
        "cm28_an_attachment_with_no_text_is_listed_and_a_click_does_not_choose_it" => {
            scenarios::cm28_an_attachment_with_no_text_is_listed_and_a_click_does_not_choose_it()
        }
        "cm28_an_attachment_with_no_text_cannot_be_chosen_by_the_keys" => scenarios::cm28_an_attachment_with_no_text_cannot_be_chosen_by_the_keys(),
        "cm28_nothing_is_made_from_an_attachment_with_no_text" => scenarios::cm28_nothing_is_made_from_an_attachment_with_no_text(),
        other => panic!("unknown scenario {other}"),
    }
}
