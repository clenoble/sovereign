//! **C-COMMS in the native shell, step L4e: her gestures in the inbox** (spec ch. 13, *Email,
//! read-only — contract (C-COMMS)*, CM28 at v2.0.211, with CM1, CM3, CM12, CM14, CM16, CM17, CM18,
//! CM24 and CM27; ch. 12, SQ1 to SQ7; plan `v0.0.14-scope.md`, « L4 in steps, for the chain », step
//! 6). Behaviours on a real, headless `App`, read and pressed through the accessibility tree, its
//! actions and the keys, as she reaches them. Nothing drives or captures the desktop.
//!
//! **Each test is one launch of this binary in a child process, on a temporary profile of its own**
//! (`SOVEREIGN_DATA_DIR`), as the L4c and L4d tests are.
//!
//! **The fixture store is a real fetch,** as in L4d: the mail engine's recording IMAP server
//! (`sovereign-comms/tests/mail_engine/imap_server.rs`, read by path) on loopback, behind the
//! persona's gate (a test authority, loopback let through, through `App::mail_gate_config`); her
//! account written as the form writes it; `App::fetch_mail` fetches. Her threads are made in the
//! persona's store (`GraphDB::create_thread`) before the inbox opens.
//!
//! **What is held here, with the contract's words** (CM28):
//! - « Each is hers, done by a button, and each can be undone; none is done by the assistant without
//!   the action gate (CM11), and none writes to the server (CM1). »
//! - « On an opened message, three buttons: « Hide on this device », « Make a document » and « File
//!   into a thread ». »
//! - « Hiding (CM3) takes the message out of the lists on this device and shows a toast « Message
//!   hidden on this device. » with « Undo (Ctrl+Z) », as the trash's toast does (ch. 12, SQ7). A
//!   contact's view, and « Not recognized », end with « Hidden messages ({n}) » while it holds any;
//!   it lists them, each with « Bring back ». »
//! - « « Make a document » (CM12) opens a dialog of the kind of SQ1 named « Make a document from this
//!   message »: what to make it from, as radio buttons (« The message's text », then each attachment
//!   by its name), the first chosen; the thread, as a list of her threads, none chosen; and the
//!   buttons « Cancel » and « Make the document », which says « Choose a thread » until one is
//!   chosen. The document is external content with the message's provenance (ch. 04), titled by the
//!   message's subject as the inbox shows it; afterwards a notice says « Document made in {thread}.
//!   ». It counts as a document linked to the contact, at its time (CM18). »
//! - « « File into a thread » (CM17) opens the same thread list in a dialog named « File this
//!   message into a thread », with « Cancel » and « File ». A filed message's line and the opened
//!   message say « In {thread} », with « Undo filing » on the opened message. »
//! - « On a contact's view, above its messages: « Add to favourites » or « Remove from favourites »;
//!   its nature as three radio buttons in a group named « This contact is », « A person », « An
//!   organisation », « Automatic », none chosen until she chooses (P3); and « File this contact's
//!   mail into a thread », the same dialog, after which the view says « {name}'s mail is filed in
//!   {thread}. » with « Stop filing ». « Not recognized » has none of the three: its senders are not
//!   contacts (CM24). »
//! - « In the accessibility tree: each button named as drawn, taking Click and Focus; the two radio
//!   groups named as drawn, the chosen button checked; the dialogs as SQ1 asks, on top and alone
//!   (SQ2), the focus starting on « Cancel »; the thread list's items as list items named by the
//!   thread's name, the chosen one selected; the toast as SQ7's (a status, its button a button, no
//!   focus taken); the notices as CM19's (said once, no focus). »
//! - « The keys: Tab and Shift+Tab move through a view's buttons and groups and stay inside a
//!   dialog; the arrow keys move in a radio group or the thread list, Space chooses; Enter presses
//!   the focused button; Escape closes a dialog without doing anything; Ctrl+Z presses the toast's
//!   « Undo » only when a click on it would (SQ7). A line of each dialog says its keys (SQ4); each
//!   key does what a click does (SQ5). »
//! - CM17: « A filing rule for a contact applies to that contact's later messages too, and the person
//!   can undo it. When both reach a message, her filing of that message wins over her rule for its
//!   contact […]. A rule files the mail its contact sent, never her own ».
//! - CM12: « nothing is promoted by itself ».
//!
//! **Tests that carry the contract's exact words** (a word changed in the contract changes them): the
//! constants under « The contract's words ».
//!
//! **Not held here, and why:**
//! - Where a filing shows beyond the inbox (the thread's lane on the canvas, the assistant's tools):
//!   nothing is asserted about the canvas, either way, nor about the tools.
//! - What the three buttons of an opened message do on a message of « Not recognized »: the contract's
//!   « « Not recognized » has none of the three » closes the paragraph of a contact's view, so it is
//!   read as the contact's three; « Hide on this device » on a message of « Not recognized » is used
//!   to reach its « Hidden messages ({n}) » (reported as a line to make precise). The other two are
//!   not pressed there.
//! - The name of the « from what » radio group: the contract gives none; it is held named, not by
//!   its words. The name of the dialog that « File this contact's mail into a thread » opens (« the
//!   same dialog »): held a modal dialog with the thread list, « Cancel » and a second button, not by
//!   its name.
//! - Where the inbox goes after a hide, and how long the toast stays: not given. The tests press
//!   Ctrl+Z within a few seconds of the hide.
//! - Whether an arrow alone checks a radio button: the tests press Space after it.
//! - The additions travelling (CM15) and the crate's filing rule (CM17): held in `sovereign-comms`,
//!   `tests/mail_engine/cm15_*.rs` and `cm17_filing.rs`; here, the gestures reaching them.
//!
//! **The seams** (the code supplies them; nothing else is assumed of it):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `App::fetch_mail`, `App::mail_gate_config`, `App::install_mail_host`, `App::mail_host_installed` | as L4a and L4c named them | the fixture's fetch |
//! | `App::docs` | `pub(crate) docs: Option<Arc<sovereign_docs::DocumentService>>` (exists) | the documents she has, read back with `list` and `read` |
//! | the mail store, read back | `MailStore::open`, `messages`, `filed`, `inbox`, `contact_identity`; `MailAdditions::{new, read}` and `Additions::{is_favourite, nature, contact_filing, linked_documents}` (L3, L4b) over the persona's mail area and `AccountKey::derive_mail_store_key` | what her gestures wrote, in the crate the shell links (D16) |
//! | a promoted document's provenance | `sovereign_docs::Provenance`: a document made from a message carries a provenance that says it came from that message; it is none of `Written`, `Assistant`, `Unrecorded`, `Peer`, `Copy` and `Web`, which say otherwise (a new variant is the implementer's, with its wire field, ch. 05) | « with the message's provenance (ch. 04) » |
//! | the persona's threads | `GraphDB::create_thread`, `list_threads` (exist) | « a list of her threads »: her live threads, an ended one excluded (C-MERGE MG3, as every chooser of the shell) |
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - « A dialog of the kind of SQ1 »: a node of role `Dialog` or `AlertDialog`, modal, spoken by the
//!   name given. « On top and alone (SQ2) »: while it is shown, « Fetch mail », « Back » and the
//!   opened message's three buttons are not in the tree. « The focus starting on « Cancel » »: the
//!   tree's focus is the dialog's button spoken « Cancel » when it opens.
//! - « The first chosen » / « none chosen »: `Toggled::True` on the first radio button and on no
//!   other; no list item of the dialog `is_selected`. « The chosen one selected »: after a click on
//!   an item, that item is selected and no other.
//! - « Each attachment by its name »: the radio button's spoken name holds the attachment's file
//!   name.
//! - « « Make the document », which says « Choose a thread » until one is chosen »: while no thread
//!   is chosen, a string of the dialog holds « Choose a thread » and a press of the dialog's button
//!   that is not « Cancel » makes nothing and leaves the dialog shown; once a thread is chosen, no
//!   string of the dialog holds it, and a button spoken « Make the document » is there. « File » with
//!   no thread chosen files nothing (no thread is chosen for her).
//! - « The document is external content »: `Trust::External`. « In the chosen thread »: its
//!   `thread_id` is the chosen thread's id. « Titled by the message's subject as the inbox shows it
//!   »: its title is the subject, on subjects with no personal data in them. « From the text »: its
//!   text holds the message's body as shown; « from an attachment »: it holds the attachment's
//!   decoded text and not the message's body.
//! - « Counts as a document linked to the contact, at its time »: after the gesture, the contact's
//!   `linked_documents` holds the new document's id, and its acts in the crate's inbox
//!   (`MailStore::inbox`, now) are one more than before.
//! - « Nothing is promoted by itself »: the fetch and opening a message make no document.
//! - « Takes the message out of the lists on this device »: its line is no longer among the contact's
//!   list items; the store says it hidden; her additions (the rows that travel, CM15) are not
//!   changed by a hide or its undo: the hide is the device's (CM3). « Nothing sent to the server »:
//!   every command the server received is in CM1's closed list, no flag changed, and no mailbox's
//!   contents changed.
//! - « The toast as SQ7's »: a node of role `Status` whose spoken name holds « Message hidden on this
//!   device. » and a button spoken « Undo (Ctrl+Z) » that takes Click; the focus is on neither, and
//!   is where it was before the hide or on a node that is not the toast's.
//! - « End with « Hidden messages ({n}) » »: a node spoken exactly so, after every list item of the
//!   view in tree order. « It lists them, each with « Bring back » »: once it is pressed (if the
//!   buttons are not already shown), a button spoken « Bring back » is in the tree for each hidden
//!   message, and the hidden message's subject is a string of the tree.
//! - « A filed message's line and the opened message say « In {thread} » »: a string of the line (its
//!   name, value, description, or a node under it) holds « In {thread} »; a string of the tree holds
//!   it while the message is opened.
//! - « {name}'s mail is filed in {thread}. »: `{name}` is the contact's name as its entry shows it
//!   (CM27: its latest message's claim).
//! - « The notices as CM19's (said once, no focus) »: a node with a live setting other than off whose
//!   name holds « Document made in {thread}. » is announced once over the frames that follow (by the
//!   Windows adapter's rule), and the focus is not on it.
//! - « A line of each dialog says its keys »: one string of the dialog names « Tab », « Space », «
//!   Enter » and « Esc ».
//! - « Tab and Shift+Tab […] stay inside a dialog »: over twelve presses of each, the focus is always
//!   a node under the dialog. « The arrow keys move in […] the thread list »: Down from a focused
//!   item focuses another item of the list.
//! - « Ctrl+Z presses the toast's « Undo » only when a click on it would »: while a dialog is shown
//!   on the inbox, Ctrl+Z brings nothing back and the dialog stays; once it is closed, Ctrl+Z brings
//!   the message back. Ctrl+Z is pressed with the inbox open, where she is when she hides.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::collections::{BTreeSet, HashMap};
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use accesskit::{Action, ActionRequest, Live, NodeId, Role as AkRole, Toggled, TreeId, TreeUpdate};
use accesskit_consumer::{common_filter, FilterResult, Node as CNode, Tree, TreeChangeHandler};
use chrono::{DateTime, Utc};
use sovereign_ai::docs_host::testing;
use sovereign_comms::gate::{ConsentStore, GateConfig, PinnedProvider, Resolver, Roots, Server, Timeouts};
use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailAdditions, MailCredentials, MailStore, Nature, PasswordChoice, StoredMessage};
use sovereign_comms::EmailAccountConfig;
use sovereign_core::auth::PersonaKind;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::Thread;
use sovereign_db::GraphDB;
use sovereign_docs::{Provenance, Trust};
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
/// attachment and a PDF), and a stranger her provider did not verify (two messages).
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
         --b1\r\nContent-Type: application/pdf; name=\"{ATTACHMENT_PDF}\"\r\nContent-Disposition: attachment; filename=\"{ATTACHMENT_PDF}\"\r\nContent-Transfer-Encoding: base64\r\n\r\nJVBERi0xLjQK\r\n--b1--\r\n",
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
    let ca = Ca::root("C-COMMS L4e Test Root", "C-COMMS L4e Test Authority");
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

    /// CM28: an opened message's three buttons; a contact's view's three controls above its
    /// messages, its nature group none chosen; none of the three on « Not recognized ».
    pub(super) fn cm28_the_buttons_on_a_message_and_a_contacts_view_and_none_on_not_recognized() {
        let mut f = with_mail("l4e-buttons");
        open_inbox(&mut f.app);
        let t = message(&mut f.app, ALICE_NAME, S_LATEST);
        for name in [HIDE, MAKE_A_DOCUMENT, FILE_INTO] {
            let id = t.button(name).unwrap_or_else(|| panic!("CM28: on an opened message, the button « {name} »:\n{}", t.dump()));
            assert!(t.takes(id, Action::Click) && t.takes(id, Action::Focus), "CM28: « {name} » takes Click and Focus");
        }

        let t = entry(&mut f.app, ALICE_NAME);
        let first_line = t.items().into_iter().next().unwrap_or_else(|| panic!("Alice's messages:\n{}", t.dump()));
        let fav = t.button(ADD_FAVOURITE).unwrap_or_else(|| panic!("CM28: on a contact's view, « {ADD_FAVOURITE} »:\n{}", t.dump()));
        let file = t.button(FILE_CONTACT).unwrap_or_else(|| panic!("CM28: on a contact's view, « {FILE_CONTACT} »:\n{}", t.dump()));
        assert!(t.button(REMOVE_FAVOURITE).is_none(), "CM28: « {REMOVE_FAVOURITE} » only on a favourite:\n{}", t.dump());
        let group = t.group_named(NATURE_GROUP).unwrap_or_else(|| panic!("CM28: the nature, a radio group named « {NATURE_GROUP} »:\n{}", t.dump()));
        let radios: Vec<String> = t.radios(group).iter().map(|id| t.spoken(*id)).collect();
        assert_eq!(radios, vec![A_PERSON.to_string(), AN_ORGANISATION.into(), AUTOMATIC.into()], "CM28: three radio buttons inside the group, named as drawn");
        for id in t.radios(group) {
            assert!(!t.checked(id), "CM28, P3: none chosen until she chooses: « {} »\n{}", t.spoken(id), t.dump());
            assert!(t.takes(id, Action::Click) && t.takes(id, Action::Focus), "CM28: a radio button takes Click and Focus");
        }
        for (what, id) in [("the favourite's button", fav), ("the nature", group), ("the filing button", file)] {
            assert!(t.index_of(id) < t.index_of(first_line), "CM28: {what} is above the contact's messages:\n{}", t.dump());
        }
        for id in [fav, file] {
            assert!(t.takes(id, Action::Click) && t.takes(id, Action::Focus), "CM28: each button takes Click and Focus");
        }

        let t = entry(&mut f.app, NOT_RECOGNIZED);
        assert!(!t.items().is_empty(), "setup: « {NOT_RECOGNIZED} » lists its messages:\n{}", t.dump());
        assert!(t.button(ADD_FAVOURITE).is_none() && t.button(REMOVE_FAVOURITE).is_none(), "CM28, CM24: no favourite on « {NOT_RECOGNIZED} »:\n{}", t.dump());
        assert!(!t.reachable().iter().any(|id| t.role(*id) == AkRole::RadioGroup), "CM28, CM24: no nature on « {NOT_RECOGNIZED} »:\n{}", t.dump());
        assert!(t.button(FILE_CONTACT).is_none(), "CM28, CM24: no filing rule on « {NOT_RECOGNIZED} »:\n{}", t.dump());
        assert!(!t.says(NATURE_GROUP), "CM28: « {NOT_RECOGNIZED} » has none of the three:\n{}", t.dump());
        done(f);
    }

    /// CM28, CM3: « Hide on this device » takes the message out of the lists on this device, shows
    /// the toast as SQ7's; its « Undo (Ctrl+Z) », by a screen reader's Click and by Ctrl+Z, brings it
    /// back; nothing is sent to the server, and her additions that travel are not touched.
    pub(super) fn cm28_a_hide_and_its_undo_by_the_toast_with_nothing_sent() {
        let mut f = with_mail("l4e-hide");
        let rows = addition_rows(&f.app);
        open_inbox(&mut f.app);
        message(&mut f.app, ALICE_NAME, S_LATEST);
        let t = T::of(&mut f.app);
        let hide = t.button(HIDE).unwrap();
        act(&mut f.app, hide, Action::Focus);
        let focus_before = T::of(&mut f.app).up.focus;
        click(&mut f.app, hide);
        let t = T::of(&mut f.app);
        assert!(hidden(&f.app, S_LATEST), "CM3: the message is hidden on this device");
        let status = t
            .reachable()
            .into_iter()
            .find(|id| t.role(*id) == AkRole::Status && t.spoken(*id).contains(TOAST))
            .unwrap_or_else(|| panic!("CM28, SQ7: the toast « {TOAST} » is a status:\n{}", t.dump()));
        let undo = t.button(UNDO).unwrap_or_else(|| panic!("CM28, SQ7: the toast's « {UNDO} » is a button:\n{}", t.dump()));
        assert!(t.takes(undo, Action::Click), "SQ7: « {UNDO} » takes a screen reader's Click");
        assert!(t.up.focus != status && t.up.focus != undo, "SQ7: the toast takes no focus:\n{}", t.dump());
        assert!(t.up.focus == focus_before || !t.under(status).contains(&t.up.focus), "SQ7: the toast takes no focus");
        let t = entry(&mut f.app, "Alice");
        assert!(t.item_holding(S_LATEST).is_none(), "CM28: a hidden message is out of the contact's list:\n{}", t.dump());
        assert!(t.item_holding(S_FIRST).is_some(), "the others stay:\n{}", t.dump());
        assert_eq!(addition_rows(&f.app), rows, "CM3, CM15: a hide is the device's; nothing is added to what travels");

        // Undo, by a screen reader's Click on the toast's button.
        let t = T::of(&mut f.app);
        let undo = t.button(UNDO).unwrap_or_else(|| panic!("SQ7: the toast is still shown:\n{}", t.dump()));
        click(&mut f.app, undo);
        assert!(!hidden(&f.app, S_LATEST), "CM28: « {UNDO} » brings the message back");
        let t = entry(&mut f.app, ALICE_NAME);
        assert!(t.item_holding(S_LATEST).is_some(), "CM28: brought back, it is in the contact's list again:\n{}", t.dump());

        // Undo, by Ctrl+Z.
        message(&mut f.app, ALICE_NAME, S_LATEST);
        click_button(&mut f.app, HIDE);
        assert!(hidden(&f.app, S_LATEST), "setup: hidden again");
        ctrl_z(&mut f.app);
        assert!(!hidden(&f.app, S_LATEST), "CM28, SQ7: Ctrl+Z presses the toast's « {UNDO} »");
        let t = T::of(&mut f.app);
        assert!(t.button(UNDO).is_none(), "SQ7: undone, the toast is gone:\n{}", t.dump());
        assert_eq!(addition_rows(&f.app), rows, "CM3: an undo is the device's too");
        nothing_written_to_the_server(&f, "a hide and its undo");
        done(f);
    }

    /// CM28: a contact's view, and « Not recognized », end with « Hidden messages ({n}) » while they
    /// hold any; it lists them, each with « Bring back ».
    pub(super) fn cm28_hidden_messages_at_the_end_of_a_view_and_brought_back() {
        let mut f = with_mail("l4e-hidden");
        open_inbox(&mut f.app);
        let t = entry(&mut f.app, ALICE_NAME);
        assert!(t.exactly(&hidden_messages(0)).is_none() && !t.says("Hidden messages"), "CM28: no « Hidden messages » while none is:\n{}", t.dump());
        message(&mut f.app, ALICE_NAME, S_LATEST);
        click_button(&mut f.app, HIDE);
        let t = entry(&mut f.app, "Alice");
        let heading = t.exactly(&hidden_messages(1)).unwrap_or_else(|| panic!("CM28: the view ends with « {} »:\n{}", hidden_messages(1), t.dump()));
        for id in t.items() {
            assert!(t.index_of(id) < t.index_of(heading), "CM28: « {} » comes after every message of the view:\n{}", hidden_messages(1), t.dump());
        }
        let t = if t.button(BRING_BACK).is_none() {
            click(&mut f.app, heading);
            T::of(&mut f.app)
        } else {
            t
        };
        let bring = t.button(BRING_BACK).unwrap_or_else(|| panic!("CM28: each hidden message with « {BRING_BACK} »:\n{}", t.dump()));
        assert_eq!(t.buttons_in(t.root()).iter().filter(|id| t.spoken(**id) == BRING_BACK).count(), 1, "one « {BRING_BACK} » per hidden message");
        assert!(t.says(S_LATEST), "CM28: it lists the hidden message:\n{}", t.dump());
        assert!(t.takes(bring, Action::Click) && t.takes(bring, Action::Focus), "CM28: « {BRING_BACK} » takes Click and Focus");
        click(&mut f.app, bring);
        assert!(!hidden(&f.app, S_LATEST), "CM28: « {BRING_BACK} » brings it back");
        let t = entry(&mut f.app, ALICE_NAME);
        assert!(t.item_holding(S_LATEST).is_some(), "CM28: back among the contact's messages:\n{}", t.dump());
        assert!(!t.says("Hidden messages"), "CM28: « Hidden messages » only while it holds any:\n{}", t.dump());

        // « Not recognized » too.
        message(&mut f.app, NOT_RECOGNIZED, S_PRIZE_ONE);
        click_button(&mut f.app, HIDE);
        assert!(hidden(&f.app, S_PRIZE_ONE), "setup: the stranger's message is hidden");
        let t = entry(&mut f.app, NOT_RECOGNIZED);
        assert!(t.item_holding(S_PRIZE_ONE).is_none() && t.item_holding(S_PRIZE_TWO).is_some(), "CM28: out of « {NOT_RECOGNIZED} »'s list:\n{}", t.dump());
        let heading = t.exactly(&hidden_messages(1)).unwrap_or_else(|| panic!("CM28: « {NOT_RECOGNIZED} » ends with « {} »:\n{}", hidden_messages(1), t.dump()));
        for id in t.items() {
            assert!(t.index_of(id) < t.index_of(heading), "CM28: after every message of the view:\n{}", t.dump());
        }
        nothing_written_to_the_server(&f, "hiding and bringing back");
        done(f);
    }

    /// CM28, SQ7: Ctrl+Z presses the toast's « Undo » only when a click on it would: not while a
    /// dialog is on top of it.
    pub(super) fn cm28_ctrl_z_undoes_only_when_a_click_would() {
        let mut f = with_mail("l4e-ctrl-z");
        open_inbox(&mut f.app);
        message(&mut f.app, ALICE_NAME, S_LATEST);
        click_button(&mut f.app, HIDE);
        assert!(hidden(&f.app, S_LATEST), "setup: hidden");
        message(&mut f.app, "Alice", S_FIRST);
        let t = click_button(&mut f.app, MAKE_A_DOCUMENT);
        assert!(t.dialog().is_some(), "setup: the dialog is shown:\n{}", t.dump());
        ctrl_z(&mut f.app);
        assert!(hidden(&f.app, S_LATEST), "SQ7: under a dialog, Ctrl+Z brings nothing back");
        assert!(T::of(&mut f.app).dialog().is_some(), "and the dialog stays");
        press(&mut f.app, NamedKey::Escape);
        let t = T::of(&mut f.app);
        assert!(t.dialog().is_none() && inbox_open(&f.app), "setup: Escape closed the dialog only:\n{}", t.dump());
        ctrl_z(&mut f.app);
        assert!(!hidden(&f.app, S_LATEST), "SQ7: once nothing covers the toast, Ctrl+Z presses its « {UNDO} »");
        done(f);
    }

    /// CM28: « Make a document » opens its dialog: named, modal, on top and alone, the focus on «
    /// Cancel »; what to make it from, the message's text first and chosen, then each attachment; the
    /// thread list, her threads, none chosen; « Cancel » and « Make the document », which says «
    /// Choose a thread »; a line that says its keys.
    pub(super) fn cm28_the_make_a_document_dialog_in_the_tree() {
        let mut f = with_mail("l4e-make-tree");
        open_inbox(&mut f.app);
        message(&mut f.app, "Bob", S_MINUTES);
        let t = click_button(&mut f.app, MAKE_A_DOCUMENT);
        let d = t.dialog().unwrap_or_else(|| panic!("CM28, SQ1: a modal dialog:\n{}", t.dump()));
        assert_eq!(t.spoken(d), MAKE_DIALOG, "CM28: the dialog is named « {MAKE_DIALOG} »");
        assert_eq!(t.dialogs().len(), 1, "SQ2: one dialog on top");
        for name in [FETCH_MAIL, BACK, HIDE, MAKE_A_DOCUMENT, FILE_INTO] {
            assert!(t.button(name).is_none(), "SQ2: the dialog is alone in the tree, « {name} » is not:\n{}", t.dump());
        }
        let cancel = t.button_in(d, CANCEL).unwrap_or_else(|| panic!("CM28: « {CANCEL} »:\n{}", t.dump()));
        assert_eq!(t.up.focus, cancel, "CM28: the focus starts on « {CANCEL} »:\n{}", t.dump());

        let group = t.radio_group_in(d).unwrap_or_else(|| panic!("CM28: what to make it from, a radio group:\n{}", t.dump()));
        assert!(!t.spoken(group).trim().is_empty(), "CM28: the group is named as drawn:\n{}", t.dump());
        let radios = t.radios(group);
        let names: Vec<String> = radios.iter().map(|id| t.spoken(*id)).collect();
        assert_eq!(names.len(), 3, "CM28: the message's text, then each attachment: {names:?}");
        assert_eq!(names[0], THE_TEXT, "CM28: « {THE_TEXT} » first");
        assert!(names[1].contains(ATTACHMENT_TEXT) && names[2].contains(ATTACHMENT_PDF), "CM28: then each attachment by its name, in order: {names:?}");
        assert!(t.checked(radios[0]) && !t.checked(radios[1]) && !t.checked(radios[2]), "CM28: the first chosen:\n{}", t.dump());

        let items: Vec<NodeId> = t.items_in(d);
        let shown: BTreeSet<String> = items.iter().map(|id| t.spoken(*id)).collect();
        assert_eq!(shown, her_threads(&f.app), "CM28: the thread list is her threads, named by the thread's name:\n{}", t.dump());
        assert_eq!(items.len(), shown.len(), "each thread once");
        for id in &items {
            assert!(!t.selected(*id), "CM28: no thread chosen: « {} »", t.spoken(*id));
        }
        let other = other_button(&t, d);
        assert!(t.says_in(d, CHOOSE_A_THREAD), "CM28: « {MAKE_THE_DOCUMENT} » says « {CHOOSE_A_THREAD} » until one is chosen:\n{}", t.dump());
        for id in [cancel, other] {
            assert!(t.takes(id, Action::Click) && t.takes(id, Action::Focus), "CM28: each button takes Click and Focus");
        }
        let keys = t.strings_of(d).into_iter().find(|s| ["Tab", "Space", "Enter", "Esc"].iter().all(|k| s.contains(k)));
        assert!(keys.is_some(), "CM28, SQ4: a line of the dialog says its keys:\n{}", t.dump());

        let t = choose_thread(&mut f.app, GARDEN);
        let d = t.dialog().unwrap();
        let chosen: Vec<String> = t.items_in(d).into_iter().filter(|id| t.selected(*id)).map(|id| t.spoken(id)).collect();
        assert_eq!(chosen, vec![GARDEN.to_string()], "CM28: the chosen one selected, and only it:\n{}", t.dump());
        assert!(!t.says_in(d, CHOOSE_A_THREAD), "CM28: once a thread is chosen, no « {CHOOSE_A_THREAD} »:\n{}", t.dump());
        assert!(t.button_in(d, MAKE_THE_DOCUMENT).is_some(), "CM28: « {MAKE_THE_DOCUMENT} », named as drawn:\n{}", t.dump());
        done(f);
    }

    /// CM28, CM12, CM18: nothing is made without a thread, nor by itself; made from the text, the
    /// document is external content with the message's provenance, titled by its subject, in the
    /// thread chosen; the notice said once without the focus; it counts as a document linked to the
    /// contact, at its time.
    pub(super) fn cm28_a_document_from_the_text_in_the_thread_chosen_and_nothing_without_one() {
        let mut f = with_mail("l4e-make-text");
        open_inbox(&mut f.app);
        message(&mut f.app, ALICE_NAME, S_FIRST);
        assert_eq!(documents(&f.app).len(), f.documents_before_fetch, "CM12: nothing is promoted by itself, by a fetch or an opening");
        let before = documents(&f.app).len();
        let acts_before = acts(&f.app, ALICE);

        let t = click_button(&mut f.app, MAKE_A_DOCUMENT);
        let d = t.dialog().unwrap_or_else(|| panic!("the dialog:\n{}", t.dump()));
        click(&mut f.app, other_button(&t, d));
        frames(&mut f.app, 10);
        assert_eq!(documents(&f.app).len(), before, "CM28: nothing is made without a thread chosen");
        assert!(T::of(&mut f.app).dialog().is_some(), "CM28: the dialog stays, saying why");

        let t = choose_thread(&mut f.app, GARDEN);
        let make = t.button_in(t.dialog().unwrap(), MAKE_THE_DOCUMENT).unwrap_or_else(|| panic!("« {MAKE_THE_DOCUMENT} »:\n{}", t.dump()));
        let mut ear = Ear::on(&mut f.app);
        f.app.a11y_action(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: make, data: None });
        let end = Instant::now() + Duration::from_secs(20);
        while Instant::now() < end && documents(&f.app).len() == before {
            ear.frame(&mut f.app);
            std::thread::sleep(Duration::from_millis(15));
        }
        for _ in 0..40 {
            ear.frame(&mut f.app);
        }
        let all = documents(&f.app);
        assert_eq!(all.len(), before + 1, "CM28: one document made");
        let made = all.iter().find(|d| d.created_at > Utc::now() - chrono::Duration::minutes(5) && d.title == S_FIRST).unwrap_or_else(|| {
            panic!("CM28: the document is titled by the message's subject: {:?}", all.iter().map(|d| d.title.clone()).collect::<Vec<_>>())
        });
        let docs = f.app.docs.clone().unwrap();
        let view = f.app.rt.block_on(docs.read(&made.id)).expect("the document reads");
        assert_eq!(view.thread_id, f.threads[GARDEN], "CM28: in the thread chosen");
        assert_eq!(view.trust, Trust::External, "CM28, CM12: the document is external content");
        assert!(
            !matches!(
                view.provenance,
                Provenance::Written | Provenance::Assistant | Provenance::Unrecorded | Provenance::Peer { .. } | Provenance::Copy { .. } | Provenance::Web { .. }
            ),
            "CM28: with the message's provenance, not {:?}",
            view.provenance
        );
        assert!(view.plain_text().contains(BODY_FIRST), "CM28: made from the message's text: {:?}", view.plain_text());

        let t = T::of(&mut f.app);
        assert!(t.dialog().is_none(), "the dialog closed:\n{}", t.dump());
        assert_eq!(ear.heard(&document_made_in(GARDEN)), 1, "CM28, CM19: « {} » said once: {:#?}", document_made_in(GARDEN), ear.said);
        let notice = t.reachable().into_iter().find(|id| t.spoken(*id).contains(&document_made_in(GARDEN)));
        if let Some(n) = notice {
            assert!(t.up.focus != n && !t.under(n).contains(&t.up.focus), "CM28, CM19: the notice takes no focus:\n{}", t.dump());
        }

        let store = store(&f.app);
        let linked = additions(&f.app).linked_documents(&store.contact_identity(ALICE));
        assert!(linked.contains(&made.id), "CM28, CM18: a document linked to the contact: {linked:?}");
        assert_eq!(acts(&f.app, ALICE), acts_before + 1, "CM28, CM18: it counts at its time, in the window");
        nothing_written_to_the_server(&f, "making a document");
        done(f);
    }

    /// CM28, CM12: a document from an attachment, in the thread chosen.
    pub(super) fn cm28_a_document_from_an_attachment() {
        let mut f = with_mail("l4e-make-attachment");
        open_inbox(&mut f.app);
        message(&mut f.app, "Bob", S_MINUTES);
        let before = documents(&f.app).len();
        let acts_before = acts(&f.app, BOB);
        let t = click_button(&mut f.app, MAKE_A_DOCUMENT);
        let d = t.dialog().unwrap_or_else(|| panic!("the dialog:\n{}", t.dump()));
        let group = t.radio_group_in(d).unwrap_or_else(|| panic!("the radio group:\n{}", t.dump()));
        let attachment = t.radios(group).into_iter().find(|id| t.spoken(*id).contains(ATTACHMENT_TEXT)).expect("the text attachment's radio button");
        click(&mut f.app, attachment);
        let t = T::of(&mut f.app);
        let group = t.radio_group_in(t.dialog().unwrap()).unwrap();
        let checked: Vec<String> = t.radios(group).into_iter().filter(|id| t.checked(*id)).map(|id| t.spoken(id)).collect();
        assert!(checked.len() == 1 && checked[0].contains(ATTACHMENT_TEXT), "CM28: the chosen button checked, and only it: {checked:?}");
        choose_thread(&mut f.app, PROJECTS);
        click_button(&mut f.app, MAKE_THE_DOCUMENT);
        assert!(until(&mut f.app, 20, |a| documents(a).len() == before + 1), "CM28: one document made from the attachment");
        let all = documents(&f.app);
        let made = all.iter().find(|d| d.title == S_MINUTES).unwrap_or_else(|| panic!("titled by the subject: {:?}", all.iter().map(|d| d.title.clone()).collect::<Vec<_>>()));
        let view = f.app.rt.block_on(f.app.docs.clone().unwrap().read(&made.id)).expect("the document reads");
        assert_eq!(view.thread_id, f.threads[PROJECTS], "CM28: in the thread chosen");
        assert_eq!(view.trust, Trust::External, "CM28: external content");
        assert!(view.plain_text().contains(ATTACHMENT_TEXT_BODY), "CM28: made from the attachment: {:?}", view.plain_text());
        assert!(!view.plain_text().contains(BODY_MINUTES), "CM28: from the attachment, not the message's text: {:?}", view.plain_text());
        assert!(
            !matches!(view.provenance, Provenance::Written | Provenance::Assistant | Provenance::Unrecorded | Provenance::Peer { .. } | Provenance::Copy { .. } | Provenance::Web { .. }),
            "CM28: with the message's provenance, not {:?}",
            view.provenance
        );
        assert_eq!(acts(&f.app, BOB), acts_before + 1, "CM18: a promotion of an attachment counts too");
        done(f);
    }

    /// CM28, CM17: « File into a thread »: its dialog; « File » with none chosen files nothing; filed,
    /// the line and the opened message say « In {thread} », with « Undo filing », which unfiles.
    pub(super) fn cm28_a_message_filed_and_unfiled() {
        let mut f = with_mail("l4e-file");
        open_inbox(&mut f.app);
        message(&mut f.app, ALICE_NAME, S_LATEST);
        let id = message_by_subject(&f.app, S_LATEST).identity;
        let t = click_button(&mut f.app, FILE_INTO);
        let d = t.dialog().unwrap_or_else(|| panic!("CM28, SQ1: a modal dialog:\n{}", t.dump()));
        assert_eq!(t.spoken(d), FILE_DIALOG, "CM28: named « {FILE_DIALOG} »");
        let cancel = t.button_in(d, CANCEL).unwrap_or_else(|| panic!("« {CANCEL} »:\n{}", t.dump()));
        let file = t.button_in(d, FILE).unwrap_or_else(|| panic!("CM28: « {FILE} »:\n{}", t.dump()));
        assert_eq!(t.up.focus, cancel, "CM28: the focus starts on « {CANCEL} »");
        for name in [FETCH_MAIL, HIDE, MAKE_A_DOCUMENT, FILE_INTO] {
            assert!(t.button(name).is_none(), "SQ2: the dialog is alone in the tree, « {name} » is not:\n{}", t.dump());
        }
        let shown: BTreeSet<String> = t.items_in(d).iter().map(|id| t.spoken(*id)).collect();
        assert_eq!(shown, her_threads(&f.app), "CM28: the same thread list:\n{}", t.dump());
        assert!(!t.items_in(d).iter().any(|id| t.selected(*id)), "CM28: none chosen");
        assert!(t.strings_of(d).iter().any(|s| ["Tab", "Space", "Enter", "Esc"].iter().all(|k| s.contains(k))), "SQ4: a line says its keys:\n{}", t.dump());
        click(&mut f.app, file);
        assert_eq!(store(&f.app).filed(&additions(&f.app), &id), None, "CM17: « {FILE} » with no thread chosen files nothing");

        choose_thread(&mut f.app, PROJECTS);
        let t = click_button(&mut f.app, FILE);
        assert!(t.dialog().is_none(), "the dialog closed:\n{}", t.dump());
        assert_eq!(store(&f.app).filed(&additions(&f.app), &id), Some(f.threads[PROJECTS].clone()), "CM17: filed into the thread chosen");
        let t = T::of(&mut f.app);
        assert!(t.says(&in_thread(PROJECTS)), "CM28: the opened message says « {} »:\n{}", in_thread(PROJECTS), t.dump());
        assert!(t.button(UNDO_FILING).is_some(), "CM28: « {UNDO_FILING} » on the opened message:\n{}", t.dump());
        let t = entry(&mut f.app, ALICE_NAME);
        let line = t.item_holding(S_LATEST).unwrap();
        assert!(t.strings_of(line).iter().any(|s| s.contains(&in_thread(PROJECTS))), "CM28: the filed message's line says « {} »: {:?}", in_thread(PROJECTS), t.strings_of(line));
        let first = t.item_holding(S_FIRST).unwrap();
        assert!(!t.strings_of(first).iter().any(|s| s.starts_with("In ") || s.contains(", In ")), "CM16, CM17: nothing else is filed: {:?}", t.strings_of(first));

        message(&mut f.app, ALICE_NAME, S_LATEST);
        let t = click_button(&mut f.app, UNDO_FILING);
        assert!(!t.says(&in_thread(PROJECTS)), "CM28: unfiled, the message no longer says it:\n{}", t.dump());
        assert_eq!(store(&f.app).filed(&additions(&f.app), &id), None, "CM17: « {UNDO_FILING} » unfiles");
        let t = entry(&mut f.app, ALICE_NAME);
        let line = t.item_holding(S_LATEST).unwrap();
        assert!(!t.strings_of(line).iter().any(|s| s.contains(&in_thread(PROJECTS))), "CM28: nor its line: {:?}", t.strings_of(line));
        nothing_written_to_the_server(&f, "filing");
        done(f);
    }

    /// CM28, CM17: « File this contact's mail into a thread »: the view says « {name}'s mail is filed
    /// in {thread}. » with « Stop filing »; the rule files the contact's mail, later messages too,
    /// never her own; her filing of one message wins; « Stop filing » undoes it.
    pub(super) fn cm28_a_contacts_rule_set_applying_to_later_mail_and_stopped() {
        let mut f = with_mail("l4e-rule");
        open_inbox(&mut f.app);
        let t = entry(&mut f.app, ALICE_NAME);
        let file = t.button(FILE_CONTACT).unwrap_or_else(|| panic!("« {FILE_CONTACT} »:\n{}", t.dump()));
        click(&mut f.app, file);
        let t = T::of(&mut f.app);
        let d = t.dialog().unwrap_or_else(|| panic!("CM28: the same dialog, modal:\n{}", t.dump()));
        let cancel = t.button_in(d, CANCEL).unwrap_or_else(|| panic!("« {CANCEL} »:\n{}", t.dump()));
        assert_eq!(t.up.focus, cancel, "CM28: the focus starts on « {CANCEL} »");
        let shown: BTreeSet<String> = t.items_in(d).iter().map(|id| t.spoken(*id)).collect();
        assert_eq!(shown, her_threads(&f.app), "CM28: the same thread list:\n{}", t.dump());
        let t = choose_thread(&mut f.app, GARDEN);
        let d = t.dialog().unwrap();
        click(&mut f.app, other_button(&t, d));
        let t = T::of(&mut f.app);
        assert!(t.dialog().is_none(), "the dialog closed:\n{}", t.dump());
        assert!(t.says(&mail_is_filed(ALICE_NAME, GARDEN)), "CM28: the view says « {} »:\n{}", mail_is_filed(ALICE_NAME, GARDEN), t.dump());
        assert!(t.button(STOP_FILING).is_some(), "CM28: with « {STOP_FILING} »:\n{}", t.dump());
        let alice = store(&f.app).contact_identity(ALICE);
        assert_eq!(additions(&f.app).contact_filing(&alice), Some(f.threads[GARDEN].clone()), "CM17: the rule is hers, kept");

        let line_says = |t: &T, subject: &str, thread: &str| -> bool {
            let line = t.item_holding(subject).unwrap_or_else(|| panic!("the line of « {subject} »:\n{}", t.dump()));
            t.strings_of(line).iter().any(|s| s.contains(&in_thread(thread)))
        };
        let t = entry(&mut f.app, ALICE_NAME);
        assert!(line_says(&t, S_LATEST, GARDEN) && line_says(&t, S_FIRST, GARDEN), "CM17, CM28: the contact's mail is filed:\n{}", t.dump());
        assert!(!line_says(&t, S_HERS, GARDEN), "CM17: a rule never files her own mail:\n{}", t.dump());

        // A later message of the contact's.
        f.one.deliver(
            USER_ONE,
            "INBOX",
            &mail(&[verified_by(PROVIDER_ONE, "good.test")], "Alice New <alice@good.test>", USER_ONE, S_LATER, ago_hours(1), "later@good.test", None, &plain("And again.")),
            ago_hours(1),
        );
        f.contents = f.one.contents_snapshot();
        fetch(&mut f);
        let later = message_by_subject(&f.app, S_LATER).identity;
        assert_eq!(store(&f.app).filed(&additions(&f.app), &later), Some(f.threads[GARDEN].clone()), "CM17: the rule applies to the contact's later messages");
        let t = entry(&mut f.app, "Alice");
        assert!(line_says(&t, S_LATER, GARDEN), "CM28: the later message's line says it:\n{}", t.dump());

        // Her filing of one message wins over the rule.
        message(&mut f.app, "Alice", S_FIRST);
        click_button(&mut f.app, FILE_INTO);
        choose_thread(&mut f.app, PROJECTS);
        click_button(&mut f.app, FILE);
        let t = entry(&mut f.app, "Alice");
        assert!(line_says(&t, S_FIRST, PROJECTS) && !line_says(&t, S_FIRST, GARDEN), "CM17: her filing of the message wins over her rule:\n{}", t.dump());

        // Stop filing.
        let t = click_button(&mut f.app, STOP_FILING);
        assert!(!t.says(&mail_is_filed(ALICE_NAME, GARDEN)) && !t.says("'s mail is filed in"), "CM28: stopped, the view no longer says it:\n{}", t.dump());
        assert!(t.button(FILE_CONTACT).is_some(), "CM28: « {FILE_CONTACT} » again:\n{}", t.dump());
        assert_eq!(additions(&f.app).contact_filing(&alice), None, "CM17: the rule is undone");
        let t = entry(&mut f.app, "Alice");
        assert!(!line_says(&t, S_LATEST, GARDEN) && !line_says(&t, S_LATER, GARDEN), "CM17: no longer filed by the rule:\n{}", t.dump());
        assert!(line_says(&t, S_FIRST, PROJECTS), "CM17: her filing of one message stays:\n{}", t.dump());
        assert_eq!(store(&f.app).filed(&additions(&f.app), &later), None, "CM17: undone, the rule files nothing");
        nothing_written_to_the_server(&f, "a contact's rule");
        done(f);
    }

    /// CM28: a favourite added and removed; a nature chosen, none before.
    pub(super) fn cm28_a_favourite_added_and_removed_and_a_nature_chosen_none_before() {
        let mut f = with_mail("l4e-favourite");
        let alice = store(&f.app).contact_identity(ALICE);
        open_inbox(&mut f.app);
        entry(&mut f.app, ALICE_NAME);
        let t = click_button(&mut f.app, ADD_FAVOURITE);
        assert!(additions(&f.app).is_favourite(&alice), "CM28: « {ADD_FAVOURITE} » makes her a favourite");
        assert!(t.button(REMOVE_FAVOURITE).is_some() && t.button(ADD_FAVOURITE).is_none(), "CM28: then « {REMOVE_FAVOURITE} »:\n{}", t.dump());
        press(&mut f.app, NamedKey::Backspace);
        let t = T::of(&mut f.app);
        let name = t.item_holding(ALICE).map(|id| t.spoken(id)).unwrap_or_else(|| panic!("the list:\n{}", t.dump()));
        assert!(name.split(", ").any(|p| p == FAVOURITE), "CM27, CM28: the entry says « {FAVOURITE} »: {name:?}");
        let t = entry(&mut f.app, ALICE_NAME);
        let remove = t.button(REMOVE_FAVOURITE).unwrap();
        click(&mut f.app, remove);
        assert!(!additions(&f.app).is_favourite(&alice), "CM28: « {REMOVE_FAVOURITE} » takes it back");
        let t = T::of(&mut f.app);
        assert!(t.button(ADD_FAVOURITE).is_some(), "CM28: « {ADD_FAVOURITE} » again:\n{}", t.dump());

        assert_eq!(additions(&f.app).nature(&alice), None, "P3: no nature before she chooses");
        let group = t.group_named(NATURE_GROUP).unwrap();
        for id in t.radios(group) {
            assert!(!t.checked(id), "P3: none chosen:\n{}", t.dump());
        }
        let org = t.radios(group).into_iter().find(|id| t.spoken(*id) == AN_ORGANISATION).unwrap();
        click(&mut f.app, org);
        assert_eq!(additions(&f.app).nature(&alice), Some(Nature::Organisation), "CM28, CM14: the nature she chose");
        let t = T::of(&mut f.app);
        let group = t.group_named(NATURE_GROUP).unwrap();
        let checked: Vec<String> = t.radios(group).into_iter().filter(|id| t.checked(*id)).map(|id| t.spoken(id)).collect();
        assert_eq!(checked, vec![AN_ORGANISATION.to_string()], "CM28: the chosen button checked, and only it");
        let person = t.radios(group).into_iter().find(|id| t.spoken(*id) == A_PERSON).unwrap();
        click(&mut f.app, person);
        assert_eq!(additions(&f.app).nature(&alice), Some(Nature::Person), "CM14: a later choice replaces the earlier");
        nothing_written_to_the_server(&f, "a favourite and a nature");
        done(f);
    }

    /// CM28's keys in a dialog: the focus on « Cancel » (Enter there does nothing but close), Tab and
    /// Shift+Tab stay inside, the arrows move in the thread list and the radio group, Space chooses,
    /// Enter presses the focused button; Escape closes a dialog without doing anything.
    pub(super) fn cm28_the_keys_in_a_dialog() {
        let mut f = with_mail("l4e-dialog-keys");
        open_inbox(&mut f.app);
        message(&mut f.app, "Bob", S_MINUTES);
        let before = documents(&f.app).len();

        // Enter on « Cancel », where the focus starts: nothing made.
        click_button(&mut f.app, MAKE_A_DOCUMENT);
        press(&mut f.app, NamedKey::Enter);
        let t = T::of(&mut f.app);
        assert!(t.dialog().is_none() && inbox_open(&f.app), "Enter on « {CANCEL} » closes the dialog:\n{}", t.dump());
        assert_eq!(documents(&f.app).len(), before, "nothing is made");

        // Tab and Shift+Tab stay inside.
        click_button(&mut f.app, MAKE_A_DOCUMENT);
        let t = T::of(&mut f.app);
        let d = t.dialog().unwrap();
        let inside: Vec<NodeId> = t.under(d);
        let mut met_item = false;
        let mut met_radio = false;
        for _ in 0..12 {
            press(&mut f.app, NamedKey::Tab);
            let t = T::of(&mut f.app);
            assert!(inside.contains(&t.up.focus), "CM28: Tab stays inside the dialog:\n{}", t.dump());
            met_item |= t.role(t.up.focus) == AkRole::ListItem;
            met_radio |= t.role(t.up.focus) == AkRole::RadioButton;
        }
        assert!(met_item && met_radio, "CM28: Tab moves through the dialog's groups (the radio group and the thread list)");
        for _ in 0..12 {
            shift_tab(&mut f.app);
            let t = T::of(&mut f.app);
            assert!(inside.contains(&t.up.focus), "CM28: Shift+Tab stays inside the dialog:\n{}", t.dump());
        }

        // The radio group: an arrow moves, Space chooses.
        for _ in 0..12 {
            if focus_role(&mut f.app) == AkRole::RadioButton {
                break;
            }
            press(&mut f.app, NamedKey::Tab);
        }
        let t = T::of(&mut f.app);
        let at = t.up.focus;
        assert_eq!(t.role(at), AkRole::RadioButton, "setup: a radio button focused:\n{}", t.dump());
        press(&mut f.app, NamedKey::ArrowDown);
        let t = T::of(&mut f.app);
        let next = t.up.focus;
        assert!(next != at && t.role(next) == AkRole::RadioButton, "CM28: the arrow moves in the radio group:\n{}", t.dump());
        press(&mut f.app, NamedKey::Space);
        let t = T::of(&mut f.app);
        assert!(t.checked(next), "CM28: Space chooses:\n{}", t.dump());
        let chosen_source = t.spoken(next);

        // The thread list: an arrow moves, Space chooses.
        for _ in 0..12 {
            if focus_role(&mut f.app) == AkRole::ListItem {
                break;
            }
            press(&mut f.app, NamedKey::Tab);
        }
        let t = T::of(&mut f.app);
        let at = t.up.focus;
        assert_eq!(t.role(at), AkRole::ListItem, "setup: a thread focused:\n{}", t.dump());
        press(&mut f.app, NamedKey::ArrowDown);
        let t = T::of(&mut f.app);
        let next = t.up.focus;
        assert!(next != at && t.role(next) == AkRole::ListItem, "CM28: the arrow moves in the thread list:\n{}", t.dump());
        let thread = t.spoken(next);
        press(&mut f.app, NamedKey::Space);
        let t = T::of(&mut f.app);
        assert!(t.selected(next), "CM28: Space chooses the thread:\n{}", t.dump());

        // Tab to « Make the document », Enter presses it.
        for _ in 0..12 {
            let t = T::of(&mut f.app);
            if t.spoken(t.up.focus) == MAKE_THE_DOCUMENT {
                break;
            }
            press(&mut f.app, NamedKey::Tab);
        }
        let t = T::of(&mut f.app);
        assert_eq!(t.spoken(t.up.focus), MAKE_THE_DOCUMENT, "setup: Tab reaches « {MAKE_THE_DOCUMENT} »:\n{}", t.dump());
        press(&mut f.app, NamedKey::Enter);
        assert!(until(&mut f.app, 20, |a| documents(a).len() == before + 1), "CM28, SQ5: Enter presses the focused button; one document made");
        let made = documents(&f.app).into_iter().find(|d| d.title == S_MINUTES).expect("the document");
        let view = f.app.rt.block_on(f.app.docs.clone().unwrap().read(&made.id)).unwrap();
        assert_eq!(view.thread_id, f.threads[thread.as_str()], "CM28: in the thread chosen by the keys ({thread})");
        if chosen_source.contains(ATTACHMENT_TEXT) {
            assert!(view.plain_text().contains(ATTACHMENT_TEXT_BODY), "CM28: from what the keys chose ({chosen_source}): {:?}", view.plain_text());
        }

        // Escape closes a dialog without doing anything.
        message(&mut f.app, "Bob", S_MINUTES);
        let id = message_by_subject(&f.app, S_MINUTES).identity;
        click_button(&mut f.app, FILE_INTO);
        choose_thread(&mut f.app, ARCHIVE);
        press(&mut f.app, NamedKey::Escape);
        let t = T::of(&mut f.app);
        assert!(t.dialog().is_none(), "CM28: Escape closes the dialog:\n{}", t.dump());
        assert!(inbox_open(&f.app) && t.button(HIDE).is_some(), "CM28: Escape closes the dialog only, the message stays opened:\n{}", t.dump());
        assert_eq!(store(&f.app).filed(&additions(&f.app), &id), None, "CM28: Escape files nothing");
        let n = documents(&f.app).len();
        click_button(&mut f.app, MAKE_A_DOCUMENT);
        choose_thread(&mut f.app, ARCHIVE);
        press(&mut f.app, NamedKey::Escape);
        frames(&mut f.app, 10);
        assert_eq!(documents(&f.app).len(), n, "CM28: Escape makes nothing");
        assert!(T::of(&mut f.app).dialog().is_none() && inbox_open(&f.app), "CM28: and closes only the dialog");
        done(f);
    }

    /// CM28's keys on a view: Tab reaches its buttons and its group; the arrows move in the group,
    /// Space chooses; Enter presses the focused button (SQ5), on a contact's view and on a message.
    pub(super) fn cm28_the_keys_on_a_view() {
        let mut f = with_mail("l4e-view-keys");
        let alice = store(&f.app).contact_identity(ALICE);
        open_inbox(&mut f.app);
        entry(&mut f.app, ALICE_NAME);
        let mut met = BTreeSet::new();
        for _ in 0..16 {
            press(&mut f.app, NamedKey::Tab);
            let t = T::of(&mut f.app);
            let focus = t.up.focus;
            match t.role(focus) {
                AkRole::RadioButton => {
                    met.insert(NATURE_GROUP.to_string());
                }
                r if is_button(r) => {
                    met.insert(t.spoken(focus));
                }
                _ => {}
            }
        }
        for name in [ADD_FAVOURITE, NATURE_GROUP, FILE_CONTACT] {
            assert!(met.contains(name), "CM28: Tab reaches « {name} » on a contact's view: {met:?}");
        }
        for _ in 0..16 {
            if focus_role(&mut f.app) == AkRole::RadioButton {
                break;
            }
            press(&mut f.app, NamedKey::Tab);
        }
        let t = T::of(&mut f.app);
        let at = t.up.focus;
        assert_eq!(t.role(at), AkRole::RadioButton, "setup: a nature focused:\n{}", t.dump());
        press(&mut f.app, NamedKey::ArrowDown);
        let t = T::of(&mut f.app);
        let next = t.up.focus;
        assert!(next != at && t.role(next) == AkRole::RadioButton, "CM28: the arrow moves in the radio group:\n{}", t.dump());
        let word = t.spoken(next);
        press(&mut f.app, NamedKey::Space);
        let want = match word.as_str() {
            A_PERSON => Nature::Person,
            AN_ORGANISATION => Nature::Organisation,
            AUTOMATIC => Nature::Automatic,
            other => panic!("a nature's button: {other:?}"),
        };
        assert_eq!(additions(&f.app).nature(&alice), Some(want), "CM28: Space chooses the nature focused");
        for _ in 0..16 {
            let t = T::of(&mut f.app);
            if t.spoken(t.up.focus) == ADD_FAVOURITE {
                break;
            }
            press(&mut f.app, NamedKey::Tab);
        }
        press(&mut f.app, NamedKey::Enter);
        assert!(additions(&f.app).is_favourite(&alice), "CM28, SQ5: Enter presses « {ADD_FAVOURITE} »");

        message(&mut f.app, ALICE_NAME, S_LATEST);
        let mut met = BTreeSet::new();
        for _ in 0..16 {
            press(&mut f.app, NamedKey::Tab);
            let t = T::of(&mut f.app);
            if is_button(t.role(t.up.focus)) {
                met.insert(t.spoken(t.up.focus));
            }
        }
        for name in [HIDE, MAKE_A_DOCUMENT, FILE_INTO] {
            assert!(met.contains(name), "CM28: Tab reaches « {name} » on an opened message: {met:?}");
        }
        for _ in 0..16 {
            let t = T::of(&mut f.app);
            if t.spoken(t.up.focus) == HIDE {
                break;
            }
            press(&mut f.app, NamedKey::Tab);
        }
        press(&mut f.app, NamedKey::Enter);
        assert!(hidden(&f.app, S_LATEST), "CM28, SQ5: Enter presses « {HIDE} »");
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
    cm28_the_buttons_on_a_message_and_a_contacts_view_and_none_on_not_recognized,
    cm28_a_hide_and_its_undo_by_the_toast_with_nothing_sent,
    cm28_hidden_messages_at_the_end_of_a_view_and_brought_back,
    cm28_ctrl_z_undoes_only_when_a_click_would,
    cm28_the_make_a_document_dialog_in_the_tree,
    cm28_a_document_from_the_text_in_the_thread_chosen_and_nothing_without_one,
    cm28_a_document_from_an_attachment,
    cm28_a_message_filed_and_unfiled,
    cm28_a_contacts_rule_set_applying_to_later_mail_and_stopped,
    cm28_a_favourite_added_and_removed_and_a_nature_chosen_none_before,
    cm28_the_keys_in_a_dialog,
    cm28_the_keys_on_a_view,
);

/// One launch, run by its parent test in a child process on a profile of its own.
#[test]
#[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    match scenario.as_str() {
        "cm28_the_buttons_on_a_message_and_a_contacts_view_and_none_on_not_recognized" => {
            scenarios::cm28_the_buttons_on_a_message_and_a_contacts_view_and_none_on_not_recognized()
        }
        "cm28_a_hide_and_its_undo_by_the_toast_with_nothing_sent" => scenarios::cm28_a_hide_and_its_undo_by_the_toast_with_nothing_sent(),
        "cm28_hidden_messages_at_the_end_of_a_view_and_brought_back" => scenarios::cm28_hidden_messages_at_the_end_of_a_view_and_brought_back(),
        "cm28_ctrl_z_undoes_only_when_a_click_would" => scenarios::cm28_ctrl_z_undoes_only_when_a_click_would(),
        "cm28_the_make_a_document_dialog_in_the_tree" => scenarios::cm28_the_make_a_document_dialog_in_the_tree(),
        "cm28_a_document_from_the_text_in_the_thread_chosen_and_nothing_without_one" => {
            scenarios::cm28_a_document_from_the_text_in_the_thread_chosen_and_nothing_without_one()
        }
        "cm28_a_document_from_an_attachment" => scenarios::cm28_a_document_from_an_attachment(),
        "cm28_a_message_filed_and_unfiled" => scenarios::cm28_a_message_filed_and_unfiled(),
        "cm28_a_contacts_rule_set_applying_to_later_mail_and_stopped" => scenarios::cm28_a_contacts_rule_set_applying_to_later_mail_and_stopped(),
        "cm28_a_favourite_added_and_removed_and_a_nature_chosen_none_before" => {
            scenarios::cm28_a_favourite_added_and_removed_and_a_nature_chosen_none_before()
        }
        "cm28_the_keys_in_a_dialog" => scenarios::cm28_the_keys_in_a_dialog(),
        "cm28_the_keys_on_a_view" => scenarios::cm28_the_keys_on_a_view(),
        other => panic!("unknown scenario {other}"),
    }
}
