//! **The inbox after the second check on real mail** (spec ch. 13, *Email, read-only — contract
//! (C-COMMS)*, CM26 and CM27 at v2.0.247; ch. 12, *Floating multi-window*). Behaviours on a real,
//! headless `App` whose mail is fetched from the mail engine's recording IMAP server on loopback,
//! behind the persona's gate, as the step L4e tests fetch it; read and pressed through the
//! accessibility tree, its actions, the keys, the wheel and the pointer, as she reaches them; what is
//! drawn is read in the record of drawn text (`text::take_drawn`, `a11y_bounds::drawn`), and what a
//! frame costs in the scene's encoding (`vello::Scene::encoding()`). Nothing drives or captures the
//! desktop.
//!
//! **Each test is one launch of this binary in a child process, on a temporary profile of its own**
//! (`SOVEREIGN_DATA_DIR`), as the L4c, L4d and L4e tests are.
//!
//! **What is held here, with the contract's words** (all « Decision made by Claude Fable 5.2
//! (2026-12-02), based on principles set by the project owner (2026-11-14) »):
//! - CM27, **the inbox scrolls, in every view** (the list, a contact's messages, an opened message, a
//!   dialog): « held at the top of the body, never scrolled: « Fetch mail » and the sentences said
//!   under it […]; in a dialog, its name. Everything under them scrolls, the keys line included, which
//!   stays the last line; the wheel scrolls the rest […]; the focused line is always drawn whole:
//!   after every move of the focus (the arrows, Tab and Shift+Tab, Page Up and Page Down), the least
//!   scroll that brings it wholly into view; Page Up and Page Down move the focus by as many lines as
//!   the view holds; a key that acts on the focused line acts only on one drawn whole; a line outside
//!   the view is not drawn, so what is not seen costs nothing to draw, however long the list or the
//!   message; a click is resolved against what was drawn; a refresh (a fetch that brings mail, a
//!   gesture) keeps the focused line and the scroll where they were ». And its tests: « a list and an
//!   opened message longer than the window: the wheel, the scrollbar, the arrows and Page Up and Page
//!   Down reach their last line, the focused line drawn whole after every move, « Fetch mail » and the
//!   sentences held at the top, and no line outside the view drawn ». The scrollbar is held in
//!   `c_comms_check2_scrollbar_tests.rs`.
//! - Ch. 12: « Inbox » stays in the inbox's header bar while one of its dialogs is shown; the dialog's
//!   name in the body, larger, as its first line (here with the dialog opened on real mail; the same
//!   is held without a server in `check2_shell_tests.rs`).
//! - CM26/CM27, **a refusal's reason is written for a person**: « on the account's line (« {server}
//!   could not be fetched at {time}: … ») and in the sentence under « Fetch mail » (CM27), whatever
//!   refused, the gate or the server: « The server refused the address or the password. » (a login
//!   refused); « The server's certificate did not pass validation. »; « The server's name has no
//!   address. »; « The server could not be reached. »; « The server did not answer in time. »; « The
//!   server's address is not a public address. »; and, for any other failure, […]. When the server
//!   gave a text of its own, it may follow, quoted: « The server said: « … » », shown with the marks
//!   of a sender's text and cut at 256 characters […]. Nothing of a library's own notation reaches her
//!   (`code:`, `None`, `Some(…)`, an error's type name). »
//!   - **The sentence for any other failure** is « This account could not be fetched. »: Decision made
//!     by Claude Fable 5.2 (2026-12-02), based on principles set by the project owner (2026-11-14),
//!     taken after v2.0.247 was written (« The connection to the server failed. » is not true of what
//!     it covers, Sovereign's own refusals among them); CM26's line follows with this lot's second run
//!     (2026-12-02).
//! - **A failure's line belongs to its account, and leaves when its password is changed** (Decision
//!   made by Claude Fable 5.2 (2026-12-02), based on principles set by the project owner (2026-11-14);
//!   CM26's line follows with this lot's second run, 2026-12-02): a failure is kept for the account it
//!   happened to, not for its server; saving a new password for an account (« Change password »)
//!   removes that account's failure line at once; the form still connects to nothing by itself.
//!
//! **The seams** (they exist): those of L4e (`App::mail_gate_config`, `App::install_mail_host`,
//! `App::mail_host_installed`, `App::fetch_mail`, the accounts, passwords and consents written in the
//! persona's mail area before the host opens them), `App::mail_fetch_fault` (as the CM8 hostile tests
//! use it), `App::key_pressed`, `App::a11y_action`, `App::handle_click`, `App::wheel_turned` with
//! `App::cursor` (as the Alerts window's AL6 tests turn the wheel), the record of drawn text, and
//! `vello::Scene::encoding().resources.glyphs` (`vello_encoding` 0.9.0, public: every glyph the frame
//! encodes).
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - **The view** is the window's body (`panels::window_chrome`) below what is held at its top: the
//!   bottom of the drawn « Fetch mail » and of each sentence said drawn under it; in a dialog, the
//!   bottom of its drawn name. « Drawn whole »: a text's drawn rectangle lies within the view (half a
//!   pixel allowed).
//! - **The inbox's texts** are found in the record by their words: the fixture's names, subjects,
//!   lines and links, « Fetch mail », « Back », the keys line, the threads of the dialog. **« A line
//!   outside the view is not drawn »**: every such text that is scrolled and drawn meets the view
//!   (a line the view's edge cuts may be drawn), and is no taller than the view (`EDGE` pixels
//!   allowed): the record gives each text the rectangle it was laid out in, so a text drawn as one
//!   layout taller than the view draws lines outside it.
//! - **« Costs nothing to draw, however long the message »**: with a message of 3,000 lines open, the
//!   frame encodes no more glyphs than with a message of 200 lines open (both longer than the window),
//!   give or take half of the shorter one's and `GLYPH_SLACK`. Shaping is not held: the contract says
//!   « draw », and laying a text out may need its whole height.
//! - **« Held at the top »**: after the view is scrolled to its end, « Fetch mail » (and each sentence
//!   said, and a dialog's name) is drawn where it was before, to half a pixel.
//! - **« The keys line … stays the last line »**: once the wheel has reached the end, the keys line is
//!   drawn whole and below every other text of the inbox. In a dialog the keys line is the dialog's,
//!   followed by its buttons, as before; it is not read there.
//! - **« Reach their last line »**: in the list, the wheel reaches the keys line drawn whole; the
//!   arrows and Page Down reach the last entry drawn whole (the last line they move the focus to; the
//!   least scroll then need not show the keys line under it). In an opened message, whose text lines
//!   take no focus, the arrows, Page Down and the wheel each reach its last line, the keys line, drawn
//!   whole; the wheel, three lines a turn, and the arrows show its text's last line drawn whole on the
//!   way (in the long message its links stand between its text and the keys line); Page Up and Up
//!   bring back its text's first line.
//! - **« The least scroll »**: a move to a line already drawn whole moves nothing drawn; a move down
//!   to a line not drawn whole brings it to the view's bottom (its bottom within a line's height and a
//!   gap, `ROW_SLACK`, of the view's bottom), a move up to its top.
//! - **« By as many lines as the view holds »**: from the first entry, Page Down moves the focus by the
//!   number of entries drawn whole before the press, give or take one (where the view's edge falls
//!   decides whether a last line counts).
//! - **« A key acts only on a line drawn whole »**: the wheel scrolls the focused entry out of view;
//!   Enter and Space then open nothing (the list is still shown).
//! - **« A click is resolved against what was drawn »**: after the wheel, the pointer's click at the
//!   centre of an entry drawn whole opens that entry.
//! - **« A refresh keeps the focused line and the scroll »**: with the focus on an entry far down the
//!   list, a fetch that brings a new message from a sender not recognized (it adds to « Not
//!   recognized », after every contact, so no contact's place changes) leaves the focus on that entry,
//!   drawn where it was.
//! - **A refusal's sentence**: for each account the fetch failed, a status region names its server and
//!   holds the contract's sentence, and that sentence is drawn in the inbox; the account's line in the
//!   form (its labels, from its address to its « Delete on this device ») holds a text starting
//!   « {server} could not be fetched at » and holding the sentence. « The server said: « … » », when
//!   present, is followed by a text in « » of at most 256 characters before an optional « … ». No
//!   string of a status or of the form holds `code:`, `None`, `Some(`, `Error`, `::`, `No(`, `Bad(`.
//!   **The catch-all**: a fetch whose task stops on a fault (`App::mail_fetch_fault` panics) is « any
//!   other failure ».
//! - **Staged refusals**: a login refused by the recording server (its user's password differs from
//!   the account's); a name the resolver finds no address for; a name resolved to an address that is
//!   not public (10.1.2.3); a name resolved to loopback on a port where nothing listens; a resolver
//!   that never answers (the gate's resolve bound, 2 s); a server whose certificate chains to an
//!   authority the gate does not trust and which no pin covers.
//! - **The 256-character cut** of the server's text is not held: the recording server answers a
//!   refused login with its own short text (« [AUTHENTICATIONFAILED] invalid credentials »), and no
//!   server here can be made to send a longer one.
//! - **« Its line, under that account only »**: two accounts on one server (two logins), the second
//!   refused: the first's line holds no « could not be fetched », the second's does. **« Leaves when
//!   its password is changed »**: after « Save password » in the account's « Change password » view,
//!   at the next frame its line holds no « could not be fetched ». **« Connects to nothing »**: for
//!   three seconds after, the server receives no command and the resolver is asked no name.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

#![allow(dead_code)]

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use accesskit::{Action, ActionRequest, Live, NodeId, Role as AkRole, TreeId, TreeUpdate};
use chrono::{DateTime, Utc};
use sovereign_ai::docs_host::testing;
use sovereign_comms::gate::{ConsentStore, GateConfig, PinnedProvider, Resolver, Roots, Server, Timeouts};
use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailCredentials, MailStore, PasswordChoice};
use sovereign_comms::EmailAccountConfig;
use sovereign_core::auth::PersonaKind;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::Thread;
use sovereign_db::GraphDB;
use vello::kurbo::Rect;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::first_run_tests::{is_button, is_field, launch, profile, shut_runtime, CHILD_VAR, H, W};
use super::{App, WindowContent};
use crate::gate_support::{Ca, LOOPBACK};
use crate::imap_server::ImapServer;
use crate::panels::window_chrome;
use crate::text::{take_drawn, DrawnText};

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= the contract's words

const FETCH_MAIL: &str = "Fetch mail";
const BACK: &str = "Back";
const INBOX: &str = "Inbox";
const KEYS_START: &str = "Up and Down move in the list";
const FILE_INTO: &str = "File into a thread";
const FILE_DIALOG: &str = "File this message into a thread";
const CANCEL: &str = "Cancel";
const NOT_RECOGNIZED: &str = "Not recognized";

const LOGIN_REFUSED: &str = "The server refused the address or the password.";
const CERTIFICATE: &str = "The server's certificate did not pass validation.";
const NO_ADDRESS: &str = "The server's name has no address.";
const NOT_REACHED: &str = "The server could not be reached.";
const NO_ANSWER: &str = "The server did not answer in time.";
const NOT_PUBLIC: &str = "The server's address is not a public address.";
/// Decision made by Claude Fable 5.2 (2026-12-02), based on principles set by the project owner
/// (2026-11-14); CM26's line follows with this lot's second run (2026-12-02).
const ANY_OTHER: &str = "This account could not be fetched.";
const SERVER_SAID: &str = "The server said: \u{ab} ";
/// What no sentence for her holds: a library's own notation.
const NOTATION: [&str; 7] = ["code:", "None", "Some(", "Error", "::", "No(", "Bad("];

const TITLE: &str = "Email accounts";
const CHANGE: &str = "Change password";
const DELETE_HERE: &str = "Delete on this device";
const PASSWORD_FIELD: &str = "Password";
const ON_DEVICE: &str = "On this device only (an app password you can revoke at your provider)";
const SAVE_PASSWORD: &str = "Save password";

/// How much taller than the view a drawn text may be.
const EDGE: f64 = 40.0;
/// A line's height and the gap under it, for « the least scroll ».
const ROW_SLACK: f64 = 14.0;
/// Glyphs a frame may encode beyond the shorter message's, whatever the message's length.
const GLYPH_SLACK: usize = 3000;

// ======================================================================= the fixture's mail (invented)

const HOST_ONE: &str = "imap.one.test";
const USER_ONE: &str = "person@one.test";
const PROVIDER_ONE: &str = "mx.one.test";
const PASSWORD: &str = "app-password-for-the-check2-tests";
const WRONG: &str = "not-the-password-the-server-knows";

const CONTACTS: usize = 60;
const NOTES: usize = 60;
const MANY: &str = "Many Notes";
const LONG_READER: &str = "Long Reader";
const S_LONG: &str = "The long message";
const S_MEDIUM: &str = "The medium message";
const LONG_LINES: usize = 3000;
const MEDIUM_LINES: usize = 200;
const LINKS: usize = 40;
const LONG_FIRST: &str = "Line 0001 of the long message";
const LONG_LAST: &str = "The last line of the long message.";
const MEDIUM_FIRST: &str = "Row 001 of the medium message";
const MEDIUM_LAST: &str = "The last row of the medium message.";

fn contact_name(i: usize) -> String {
    format!("Contact {i:02}")
}

fn ago_hours(h: i64) -> DateTime<Utc> {
    Utc::now() - chrono::Duration::hours(h)
}

fn verified_by(provider: &str, domain: &str) -> String {
    format!("Authentication-Results: {provider};\r\n\tdkim=pass header.d={domain} header.s=s1;\r\n\tdmarc=pass (p=REJECT) header.from={domain}")
}

fn mail(above: &[String], from: &str, to: &str, subject: &str, date: DateTime<Utc>, id: &str, content: &str) -> Vec<u8> {
    let mut out = String::new();
    for l in above {
        out.push_str(l);
        out.push_str("\r\n");
    }
    out.push_str(&format!("From: {from}\r\nTo: {to}\r\nSubject: {subject}\r\nDate: {}\r\nMessage-ID: <{id}>\r\n", date.to_rfc2822()));
    out.push_str("MIME-Version: 1.0\r\n");
    out.push_str(content);
    out.into_bytes()
}

fn plain(body: &str) -> String {
    format!("Content-Type: text/plain; charset=UTF-8\r\n\r\n{body}\r\n")
}

fn long_html() -> String {
    let mut h = String::from("Content-Type: text/html; charset=UTF-8\r\n\r\n<html><body>");
    for i in 1..=LONG_LINES {
        h.push_str(&format!("<p>Line {i:04} of the long message, read to the end.</p>\r\n"));
    }
    for k in 0..LINKS {
        h.push_str(&format!("<p><a href=\"https://www.example.org/page/{k}\">Link {k:02}</a></p>\r\n"));
    }
    h.push_str(&format!("<p>{LONG_LAST}</p></body></html>\r\n"));
    h
}

fn medium_text() -> String {
    let mut t = String::new();
    for i in 1..=MEDIUM_LINES {
        t.push_str(&format!("Row {i:03} of the medium message, read to the end.\r\n"));
    }
    t.push_str(MEDIUM_LAST);
    plain(&t)
}

/// Her mail: sixty contacts with one message each, « Many Notes » with sixty, « Long Reader » with a
/// message of 3,000 lines and forty links and one of 200 lines.
fn deliver_long_mail(one: &ImapServer) {
    let v = vec![verified_by(PROVIDER_ONE, "good.test")];
    for i in 0..CONTACTS {
        let from = format!("{} <c{i:02}@good.test>", contact_name(i));
        let raw = mail(&v, &from, USER_ONE, &format!("Hello {i:02}"), ago_hours(2 + i as i64), &format!("hello{i}@good.test"), &plain("A short note."));
        one.deliver(USER_ONE, "INBOX", &raw, ago_hours(2 + i as i64));
    }
    for i in 0..NOTES {
        let raw = mail(&v, "Many Notes <many@good.test>", USER_ONE, &format!("Note {i:02}"), ago_hours(3 + i as i64), &format!("note{i}@good.test"), &plain("Another note."));
        one.deliver(USER_ONE, "INBOX", &raw, ago_hours(3 + i as i64));
    }
    let raw = mail(&v, "Long Reader <long@good.test>", USER_ONE, S_LONG, ago_hours(5), "long@good.test", &long_html());
    one.deliver(USER_ONE, "INBOX", &raw, ago_hours(5));
    let raw = mail(&v, "Long Reader <long@good.test>", USER_ONE, S_MEDIUM, ago_hours(6), "medium@good.test", &medium_text());
    one.deliver(USER_ONE, "INBOX", &raw, ago_hours(6));
}

// ======================================================================= the gate, the servers

#[derive(Clone, Default)]
struct Asked(Arc<Mutex<Vec<String>>>);

impl Asked {
    fn count(&self) -> usize {
        self.0.lock().unwrap().len()
    }
    fn of(&self, host: &str) -> usize {
        self.0.lock().unwrap().iter().filter(|h| h.eq_ignore_ascii_case(host)).count()
    }
}

#[derive(Clone)]
enum Answer {
    At(Vec<IpAddr>),
    NoAddress,
    Never,
}

struct Names {
    answers: HashMap<String, Answer>,
    asked: Asked,
}

#[async_trait::async_trait]
impl Resolver for Names {
    async fn resolve(&self, host: &str) -> std::io::Result<Vec<IpAddr>> {
        self.asked.0.lock().unwrap().push(host.to_string());
        match self.answers.get(&host.to_ascii_lowercase()).cloned().unwrap_or(Answer::NoAddress) {
            Answer::At(a) => Ok(a),
            Answer::NoAddress => Err(std::io::Error::new(std::io::ErrorKind::NotFound, "no test address")),
            Answer::Never => {
                std::future::pending::<()>().await;
                unreachable!()
            }
        }
    }
}

fn gate_config(ca_der: Vec<u8>, pinned_hosts: &[&str], answers: HashMap<String, Answer>, asked: Asked) -> GateConfig {
    GateConfig {
        normal_roots: Roots::Only(vec![ca_der.clone()]),
        pinned: vec![PinnedProvider { hosts: pinned_hosts.iter().map(|h| h.to_string()).collect(), roots: vec![ca_der] }],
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

fn area() -> std::path::PathBuf {
    crate::comms::mail_area(PersonaKind::Primary).expect("the persona's mail area")
}

/// An account written in the persona's mail area, with her password and her consent, as the form
/// leaves them.
fn write_account(app: &App, host: &str, port: u16, user: &str, provider: Option<&str>, password: &str) {
    let key = app.account_key.as_ref().expect("an account key").derive_mail_store_key();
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

fn store(app: &App) -> MailStore {
    let key = app.account_key.as_ref().unwrap().derive_mail_store_key();
    MailStore::open(&area(), PersonaKind::Primary, key).expect("the mail store opens")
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
}

/// Her long mail fetched into the persona's store, `threads` threads made, the inbox not yet open.
fn with_long_mail(tag: &str, threads: usize) -> Fixture {
    let mut app = unlocked(tag);
    let db = app.db.clone().unwrap();
    for i in 0..threads {
        app.rt.block_on(db.create_thread(Thread::new(format!("Thread {i:03}"), String::new()))).expect("setup: a thread is made");
    }
    app.load_workspace_now();
    let ca = Ca::root("C-COMMS check2 Test Root", "C-COMMS check2 Test Authority");
    let one = app.rt.block_on(ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)));
    one.add_user(USER_ONE, PASSWORD);
    deliver_long_mail(&one);
    write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE), PASSWORD);
    let der = ca.der();
    let mut answers = HashMap::new();
    answers.insert(HOST_ONE.to_string(), Answer::At(vec![LOOPBACK]));
    let asked = Asked::default();
    app.mail_gate_config = Arc::new(move || gate_config(der.clone(), &[HOST_ONE], answers.clone(), asked.clone()));
    app.mail_switch = true;
    app.install_mail_host();
    assert!(app.mail_host_installed(), "setup: mail is on, the persona's mail host is installed");
    let before = logouts(&one);
    app.fetch_mail();
    assert!(until(&mut app, 120, |_| logouts(&one) > before), "setup: the fetch reached the account and ended");
    let held: usize = one.contents_snapshot().values().map(|(_, m)| m.len()).sum();
    assert!(until(&mut app, 120, |a| store(a).messages().len() == held), "setup: the fetch stored every message the server holds ({held})");
    quiet(&mut app, &one);
    frames(&mut app, 5);
    app.notice = None;
    Fixture { app, one }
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
    fn items(&self) -> Vec<NodeId> {
        self.reachable().into_iter().filter(|id| self.role(*id) == AkRole::ListItem).collect()
    }
    fn item_starting(&self, prefix: &str) -> Option<NodeId> {
        self.items().into_iter().find(|id| self.spoken(*id).starts_with(prefix))
    }
    fn item_holding(&self, part: &str) -> Option<NodeId> {
        self.items().into_iter().find(|id| self.spoken(*id).contains(part))
    }
    fn button(&self, name: &str) -> Option<NodeId> {
        self.reachable().into_iter().find(|id| is_button(self.role(*id)) && self.spoken(*id) == name)
    }
    fn focus_name(&self) -> String {
        self.spoken(self.up.focus)
    }
    fn statuses(&self) -> Vec<String> {
        self.reachable()
            .into_iter()
            .filter(|id| self.role(*id) == AkRole::Status && self.node(*id).and_then(|n| n.live()).is_some_and(|l| l != Live::Off))
            .map(|id| self.spoken(id))
            .collect()
    }
    fn form(&self) -> Option<NodeId> {
        self.reachable().into_iter().find(|id| {
            matches!(self.role(*id), AkRole::Dialog | AkRole::AlertDialog) && self.node(*id).is_some_and(|n| n.is_modal()) && self.spoken(*id) == TITLE
        })
    }
    /// Every string of a node and its branch: its spoken name, label, value and description.
    fn strings(&self, scope: NodeId) -> Vec<String> {
        let mut v = Vec::new();
        for id in self.under(scope) {
            v.push(self.spoken(id));
            if let Some(n) = self.node(id) {
                v.extend(n.label().map(str::to_string));
                v.extend(n.value().map(str::to_string));
                v.extend(n.description().map(str::to_string));
            }
        }
        v
    }
    fn dump(&self) -> String {
        self.reachable()
            .iter()
            .map(|id| {
                let n = self.node(*id).unwrap();
                format!("{id:?} {:?} {:?} value={:?} desc={:?}", n.role(), self.spoken(*id), n.value(), n.description())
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

fn press(app: &mut App, k: NamedKey) {
    let text = match k {
        NamedKey::Space => Some(" "),
        NamedKey::Enter => Some("\r"),
        _ => None,
    };
    app.mods = ModifiersState::empty();
    app.key_pressed(&Key::Named(k), text, ModifiersState::empty());
    frames(app, 1);
}

fn shift_tab(app: &mut App) {
    app.mods = ModifiersState::SHIFT;
    app.key_pressed(&Key::Named(NamedKey::Tab), None, ModifiersState::SHIFT);
    app.mods = ModifiersState::empty();
    frames(app, 1);
}

fn type_text(app: &mut App, s: &str) {
    for c in s.chars() {
        let t = c.to_string();
        app.key_pressed(&Key::Character(t.as_str().into()), Some(&t), ModifiersState::empty());
    }
    frames(app, 1);
}

fn inbox_bounds(app: &App) -> Rect {
    app.windows.iter().find(|w| matches!(w.content, WindowContent::Inbox(_))).map(|w| w.bounds).expect("the inbox is open")
}

fn inbox_open(app: &App) -> bool {
    app.windows.iter().any(|w| matches!(w.content, WindowContent::Inbox(_)))
}

fn open_inbox(app: &mut App) {
    app.key_pressed(&Key::Character("i".into()), Some("i"), ModifiersState::empty());
    frames(app, 3);
    assert!(inbox_open(app), "`i` opens the inbox");
}

/// The wheel turned `lines` lines down (negative: up) over the middle of the inbox's body.
fn wheel(app: &mut App, lines: f64) {
    let body = window_chrome(inbox_bounds(app)).2;
    app.cursor = ((body.x0 + body.x1) * 0.5, (body.y0 + body.y1) * 0.5);
    app.wheel_turned(0.0, -lines);
    frames(app, 1);
}

fn level_is_list(app: &mut App) -> bool {
    T::of(app).button(BACK).is_none()
}

/// Opens the entry whose name starts with `prefix`, by a screen reader's Click.
fn open_entry(app: &mut App, prefix: &str) {
    let t = T::of(app);
    let id = t.item_starting(prefix).unwrap_or_else(|| panic!("setup: the entry « {prefix}… »:\n{}", t.dump()));
    act(app, id, Action::Click);
    assert!(T::of(app).button(BACK).is_some(), "setup: « {prefix} » opened");
}

/// Opens the message `subject` from the entry `prefix`.
fn open_message(app: &mut App, prefix: &str, subject: &str) {
    open_entry(app, prefix);
    let t = T::of(app);
    let id = t.item_holding(subject).unwrap_or_else(|| panic!("setup: the line of « {subject} »:\n{}", t.dump()));
    act(app, id, Action::Click);
    let t = T::of(app);
    assert!(t.button("Hide on this device").is_some(), "setup: « {subject} » opened:\n{}", t.dump());
}

// ======================================================================= what is drawn

fn flat(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The texts the next frame draws.
fn drawn_frame(app: &mut App) -> Vec<DrawnText> {
    let _ = take_drawn();
    app.build_scene(W, H);
    take_drawn().into_iter().map(|mut d| {
        d.text = flat(&d.text);
        d
    }).collect()
}

/// Whether a drawn text is one of the inbox's own (by its words, the fixture's and the inbox's).
fn inbox_text(t: &str) -> bool {
    t == FETCH_MAIL
        || t == BACK
        || t.starts_with(KEYS_START)
        || t.starts_with("Contact ")
        || t.starts_with(MANY)
        || t.starts_with(LONG_READER)
        || t.contains("Hello ")
        || t.contains("Note ")
        || t.contains("Line 0")
        || t.contains("Row 0")
        || t.contains("Row 1")
        || t.starts_with("Link ")
        || t.contains("Thread ")
        || t.contains(LONG_LAST)
        || t.contains(MEDIUM_LAST)
}

/// The inbox's own texts in the frame, inside its window's columns.
fn inbox_texts(drawn: &[DrawnText], bounds: Rect) -> Vec<DrawnText> {
    drawn
        .iter()
        .filter(|d| {
            let cx = (d.rect.x0 + d.rect.x1) * 0.5;
            cx >= bounds.x0 && cx <= bounds.x1 && inbox_text(&d.text)
        })
        .cloned()
        .collect()
}

fn first_drawn<'a>(drawn: &'a [DrawnText], bounds: Rect, text: &str) -> Option<&'a DrawnText> {
    drawn.iter().find(|d| {
        let cx = (d.rect.x0 + d.rect.x1) * 0.5;
        cx >= bounds.x0 && cx <= bounds.x1 && d.text == flat(text)
    })
}

/// What the frame holds at the top of the inbox's body: « Fetch mail » and the sentences said (or, in a
/// dialog, its name), as drawn.
fn held(app: &mut App, drawn: &[DrawnText], dialog_name: Option<&str>) -> Vec<DrawnText> {
    let bounds = inbox_bounds(app);
    let mut v = Vec::new();
    match dialog_name {
        Some(name) => v.extend(first_drawn(drawn, bounds, name).cloned()),
        None => {
            v.extend(first_drawn(drawn, bounds, FETCH_MAIL).cloned());
            for s in T::of(app).statuses() {
                v.extend(first_drawn(drawn, bounds, &s).cloned());
            }
        }
    }
    v
}

/// The view: the body below what is held at its top.
fn view_of(app: &mut App, drawn: &[DrawnText], dialog_name: Option<&str>) -> Rect {
    let body = window_chrome(inbox_bounds(app)).2;
    let top = held(app, drawn, dialog_name).iter().map(|d| d.rect.y1).fold(body.y0, f64::max);
    Rect::new(body.x0, top, body.x1, body.y1)
}

fn whole(r: &Rect, view: &Rect) -> bool {
    r.y0 >= view.y0 - 0.5 && r.y1 <= view.y1 + 0.5
}

/// The drawn text of the line the tree's focus is on: its name exactly, or a line that starts with
/// it (a line drawn with what it also shows) or ends with it (a radio button drawn with its mark).
fn focused_drawn(app: &mut App, drawn: &[DrawnText]) -> (String, Option<DrawnText>) {
    let name = flat(&T::of(app).focus_name());
    let bounds = inbox_bounds(app);
    let inside = |d: &&DrawnText| {
        let cx = (d.rect.x0 + d.rect.x1) * 0.5;
        cx >= bounds.x0 && cx <= bounds.x1
    };
    let exact = drawn.iter().filter(inside).find(|d| d.text == name);
    let near = drawn.iter().filter(inside).find(|d| !name.is_empty() && (d.text.starts_with(&format!("{name} ")) || d.text.ends_with(&format!(" {name}"))));
    (name, exact.or(near).cloned())
}

/// The focused line is drawn whole in the view.
fn assert_focused_whole(app: &mut App, dialog_name: Option<&str>, after: &str) -> DrawnText {
    let drawn = drawn_frame(app);
    let view = view_of(app, &drawn, dialog_name);
    let (name, d) = focused_drawn(app, &drawn);
    let d = d.unwrap_or_else(|| panic!("CM27: after {after}, the focused line « {name} » is drawn"));
    // A line held at the top (« Fetch mail ») is in view wherever the rest is scrolled.
    let held_here = held(app, &drawn, dialog_name).into_iter().any(|h| h.text == d.text && (h.rect.y0 - d.rect.y0).abs() <= 0.5);
    let body = window_chrome(inbox_bounds(app)).2;
    let view = if held_here { body } else { view };
    assert!(whole(&d.rect, &view), "CM27: after {after}, the focused line « {name} » is drawn whole in the view {view:?}: {:?}", d.rect);
    d
}

/// No line outside the view is drawn: every scrolled text of the inbox drawn meets the view and is no
/// taller than it (`EDGE` allowed).
fn assert_nothing_outside(app: &mut App, dialog_name: Option<&str>, when: &str) {
    let drawn = drawn_frame(app);
    let bounds = inbox_bounds(app);
    let view = view_of(app, &drawn, dialog_name);
    let held: Vec<String> = held(app, &drawn, dialog_name).into_iter().map(|d| d.text).collect();
    for d in inbox_texts(&drawn, bounds) {
        if held.contains(&d.text) {
            continue;
        }
        let ok = d.rect.y1 > view.y0 && d.rect.y0 < view.y1 && d.rect.height() <= view.height() + EDGE;
        assert!(
            ok,
            "CM27 ({when}): a line outside the view is not drawn; « {:.60} » ({} line(s)) is drawn at {:?}, the view is {view:?}",
            d.text,
            d.lines,
            d.rect
        );
    }
}

/// Where « Fetch mail » (or a dialog's name) is drawn.
fn held_rects(app: &mut App, dialog_name: Option<&str>) -> Vec<(String, Rect)> {
    let drawn = drawn_frame(app);
    held(app, &drawn, dialog_name).into_iter().map(|d| (d.text, d.rect)).collect()
}

fn assert_held_where_it_was(before: &[(String, Rect)], now: &[(String, Rect)], when: &str) {
    assert!(!before.is_empty(), "setup: something is held at the top");
    for (t, r) in before {
        let at = now.iter().find(|(u, _)| u == t).map(|(_, r)| *r);
        let Some(at) = at else { panic!("CM27 ({when}): « {t} » is still drawn at the top") };
        assert!(
            (at.y0 - r.y0).abs() <= 0.5 && (at.x0 - r.x0).abs() <= 0.5,
            "CM27 ({when}): « {t} » is held at the top, never scrolled: drawn at {at:?}, before at {r:?}"
        );
    }
}

/// The keys line drawn whole, below every other text of the inbox.
fn assert_keys_line_last(app: &mut App, when: &str) {
    let drawn = drawn_frame(app);
    let bounds = inbox_bounds(app);
    let view = view_of(app, &drawn, None);
    let texts = inbox_texts(&drawn, bounds);
    let keys: Vec<&DrawnText> = texts.iter().filter(|d| d.text.starts_with(KEYS_START)).collect();
    assert_eq!(keys.len(), 1, "CM27 ({when}): the keys line is drawn once");
    let k = keys[0];
    assert!(whole(&k.rect, &view), "CM27 ({when}): the keys line is drawn whole in the view {view:?}: {:?}", k.rect);
    for d in &texts {
        if d.text.starts_with(KEYS_START) || d.text == FETCH_MAIL {
            continue;
        }
        assert!(d.rect.y1 <= k.rect.y0 + 0.5, "CM27 ({when}): the keys line stays the last line; « {:.60} » is drawn under it ({:?} vs {:?})", d.text, d.rect, k.rect);
    }
}

/// A text holding `part` is drawn whole in the view.
fn drawn_whole_holding(app: &mut App, part: &str) -> bool {
    let drawn = drawn_frame(app);
    let view = view_of(app, &drawn, None);
    let bounds = inbox_bounds(app);
    inbox_texts(&drawn, bounds).iter().any(|d| d.text.contains(part) && whole(&d.rect, &view))
}

fn keys_line_whole(app: &mut App) -> bool {
    drawn_whole_holding(app, KEYS_START)
}

/// The glyphs the frame encodes.
fn glyphs(app: &mut App) -> usize {
    app.build_scene(W, H);
    app.scene.encoding().resources.glyphs.len()
}

// ======================================================================= the account form

fn open_form(app: &mut App) {
    app.key_pressed(&Key::Character("e".into()), Some("e"), ModifiersState::empty());
    frames(app, 2);
    assert!(app.mail_account_form_open(), "setup: `e` opens the account form while mail is on");
}

fn close_form(app: &mut App) {
    press(app, NamedKey::Escape);
    frames(app, 2);
}

/// The strings of `address`'s line in the open form: from its address to its « Delete on this
/// device », in the tree's order; and the id of its « Change password ».
fn line_of(app: &mut App, address: &str) -> (Vec<String>, Option<NodeId>) {
    let t = T::of(app);
    let f = t.form().unwrap_or_else(|| panic!("the form is in the tree:\n{}", t.dump()));
    let mut on = false;
    let mut out = Vec::new();
    let mut change = None;
    for id in t.under(f) {
        let s = t.spoken(id);
        if !on {
            if t.role(id) == AkRole::Label && flat(&s) == address {
                on = true;
            } else {
                continue;
            }
        }
        if is_button(t.role(id)) && s == DELETE_HERE {
            break;
        }
        if is_button(t.role(id)) && (s == CHANGE || s == "Enter password") {
            change = Some(id);
        }
        out.extend(t.strings(id));
    }
    assert!(on, "setup: the form lists the account « {address} »:\n{}", t.dump());
    (out, change)
}

fn tab_to_field(app: &mut App, name: &str) {
    for _ in 0..30 {
        let t = T::of(app);
        if is_field(t.role(t.up.focus)) && t.spoken(t.up.focus) == name {
            return;
        }
        press(app, NamedKey::Tab);
    }
    panic!("Tab reaches the field « {name} »:\n{}", T::of(app).dump());
}

fn click_named(app: &mut App, name: &str, role_ok: impl Fn(AkRole) -> bool) {
    let t = T::of(app);
    let id = t
        .reachable()
        .into_iter()
        .find(|id| role_ok(t.role(*id)) && t.spoken(*id) == name)
        .unwrap_or_else(|| panic!("« {name} » is in the tree:\n{}", t.dump()));
    act(app, id, Action::Click);
}

/// No string holds a library's own notation.
fn assert_no_notation(strings: &[String], whose: &str) {
    for s in strings {
        for n in NOTATION {
            assert!(!s.contains(n), "CM26: nothing of a library's own notation reaches her; {whose} says « {s} », holding « {n} »");
        }
    }
}

/// « The server said: « … » », when present, quotes at most 256 characters in « ».
fn assert_server_text_quoted(s: &str) {
    if let Some(at) = s.find(SERVER_SAID) {
        let rest = &s[at + SERVER_SAID.len()..];
        let end = rest.rfind(" \u{bb}").or_else(|| rest.rfind('\u{bb}')).unwrap_or_else(|| panic!("CM26: the server's text is closed by « » »: « {s} »"));
        let inner = rest[..end].trim_end_matches('\u{2026}');
        assert!(inner.chars().count() <= 256, "CM26: the server's text is cut at 256 characters: « {s} »");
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
    cm27_the_wheel_reaches_the_lists_keys_line_fetch_mail_held_and_no_line_outside_the_view,
    cm27_the_arrows_reach_the_last_entry_each_drawn_whole_by_the_least_scroll,
    cm27_page_down_and_page_up_move_by_the_view_and_reach_both_ends_of_the_list,
    cm27_a_key_acts_only_on_a_line_drawn_whole_and_a_click_on_what_was_drawn,
    cm27_a_refresh_keeps_the_focused_line_and_the_scroll_and_the_sentence_is_held,
    cm27_a_contacts_messages_tab_shift_tab_and_page_keys_keep_the_focused_line_whole,
    cm27_an_opened_long_message_is_reached_to_its_last_line_by_wheel_page_down_and_tab,
    cm27_an_opened_long_message_costs_no_more_to_draw_than_a_shorter_one,
    cm27_an_opened_message_is_reached_to_its_last_line_by_the_arrows,
    cm27_a_dialogs_long_list_scrolls_under_its_held_name_and_inbox_stays_in_the_header,
    cm26_each_refusal_is_said_in_words_on_its_line_and_under_fetch_mail,
    cm26_a_failure_stands_under_its_own_account_not_its_servers,
    cm26_a_new_password_removes_the_accounts_failure_line_and_connects_nothing,
);

mod scenarios {
    use super::*;

    fn list_open(tag: &str) -> Fixture {
        let mut f = with_long_mail(tag, 0);
        open_inbox(&mut f.app);
        frames(&mut f.app, 3);
        let t = T::of(&mut f.app);
        assert!(t.items().len() >= CONTACTS, "setup: the list holds her {CONTACTS} contacts and more:\n{}", t.dump());
        f
    }

    fn last_item_name(app: &mut App) -> String {
        let t = T::of(app);
        let last = *t.items().last().expect("setup: the list has items");
        flat(&t.spoken(last))
    }

    /// CM27: the wheel reaches the list's last line, the keys line, drawn whole and last; « Fetch
    /// mail » held where it was; no line outside the view drawn on the way; back at the top, the first
    /// entry again.
    pub(super) fn cm27_the_wheel_reaches_the_lists_keys_line_fetch_mail_held_and_no_line_outside_the_view() {
        let mut f = list_open("check2-wheel");
        let app = &mut f.app;
        let top = held_rects(app, None);
        assert_nothing_outside(app, None, "the list opened");
        assert!(!keys_line_whole(app), "setup: the list is longer than the window: its keys line is not in view at the top");
        let mut reached = false;
        for turn in 0..400 {
            wheel(app, 3.0);
            if turn % 10 == 0 {
                assert_nothing_outside(app, None, &format!("after {turn} turns of the wheel"));
            }
            if keys_line_whole(app) {
                reached = true;
                break;
            }
        }
        assert!(reached, "CM27: the wheel reaches the list's last line, its keys line, drawn whole");
        let last = last_item_name(app);
        assert!(drawn_whole_holding(app, &last), "CM27: at the end, the last entry « {last} » is drawn whole");
        assert_keys_line_last(app, "the wheel at the end of the list");
        assert_nothing_outside(app, None, "the wheel at the end of the list");
        assert_held_where_it_was(&top, &held_rects(app, None), "the wheel at the end of the list");
        for _ in 0..400 {
            wheel(app, -3.0);
        }
        let first = contact_like_first(app);
        assert!(drawn_whole_holding(app, &first), "CM27: the wheel brings back the first entry « {first} »");
        done(f.app);
    }

    fn contact_like_first(app: &mut App) -> String {
        let t = T::of(app);
        let first = *t.items().first().expect("setup: the list has items");
        flat(&t.spoken(first))
    }

    /// The names of the list's entries, in the tree's order.
    fn item_names(app: &mut App) -> Vec<String> {
        let t = T::of(app);
        t.items().into_iter().map(|id| flat(&t.spoken(id))).collect()
    }

    /// The rectangles the frame drew the entries `names` at.
    fn entry_rects(app: &mut App, names: &[String]) -> HashMap<String, Rect> {
        let drawn = drawn_frame(app);
        let bounds = inbox_bounds(app);
        let mut m = HashMap::new();
        for n in names {
            if let Some(d) = first_drawn(&drawn, bounds, n) {
                m.insert(n.clone(), d.rect);
            }
        }
        m
    }

    /// CM27: Down from the first entry to the last, then Up back: after each, the focused entry drawn
    /// whole, by the least scroll.
    pub(super) fn cm27_the_arrows_reach_the_last_entry_each_drawn_whole_by_the_least_scroll() {
        let mut f = list_open("check2-arrows");
        let app = &mut f.app;
        let names = item_names(app);
        let top = held_rects(app, None);
        assert_eq!(flat(&T::of(app).focus_name()), names[0], "setup: the focus is on the first entry");
        for (dir, key, order) in [("Down", NamedKey::ArrowDown, (1..names.len()).collect::<Vec<_>>()), ("Up", NamedKey::ArrowUp, (0..names.len() - 1).rev().collect())] {
            for i in order {
                let before = entry_rects(app, &names);
                let drawn = drawn_frame(app);
                let view = view_of(app, &drawn, None);
                let was_whole = before.get(&names[i]).is_some_and(|r| whole(r, &view));
                press(app, key);
                assert_eq!(flat(&T::of(app).focus_name()), names[i], "CM27: {dir} moves the focus to « {} »", names[i]);
                let d = assert_focused_whole(app, None, &format!("{dir} to « {} »", names[i]));
                let after = entry_rects(app, &names);
                if was_whole {
                    for (n, r) in &before {
                        if let Some(a) = after.get(n) {
                            assert!((a.y0 - r.y0).abs() <= 0.5, "CM27: the least scroll: {dir} to « {} », already drawn whole, moves nothing (« {n} » from {r:?} to {a:?})", names[i]);
                        }
                    }
                } else if key == NamedKey::ArrowDown {
                    assert!(d.rect.y1 >= view.y1 - (d.rect.height() + ROW_SLACK), "CM27: the least scroll: {dir} brings « {} » to the view's bottom {view:?}: {:?}", names[i], d.rect);
                } else {
                    assert!(d.rect.y0 <= view.y0 + d.rect.height() + ROW_SLACK, "CM27: the least scroll: {dir} brings « {} » to the view's top {view:?}: {:?}", names[i], d.rect);
                }
            }
            if dir == "Down" {
                assert_nothing_outside(app, None, "Down at the last entry");
                assert_held_where_it_was(&top, &held_rects(app, None), "Down at the last entry");
            }
        }
        done(f.app);
    }

    /// CM27: Page Down from the first entry moves the focus by the entries the view holds; Page Down
    /// reaches the last entry, Page Up the first, each drawn whole.
    pub(super) fn cm27_page_down_and_page_up_move_by_the_view_and_reach_both_ends_of_the_list() {
        let mut f = list_open("check2-pages");
        let app = &mut f.app;
        let names = item_names(app);
        let drawn = drawn_frame(app);
        let view = view_of(app, &drawn, None);
        let rects = entry_rects(app, &names);
        let held_whole = names.iter().filter(|n| rects.get(*n).is_some_and(|r| whole(r, &view))).count();
        assert!(held_whole >= 3 && held_whole < names.len(), "setup: the view holds some entries, not all ({held_whole} of {})", names.len());
        press(app, NamedKey::PageDown);
        let at = names.iter().position(|n| *n == flat(&T::of(app).focus_name())).unwrap_or_else(|| panic!("CM27: Page Down leaves the focus on an entry"));
        assert!(
            at + 1 >= held_whole && at <= held_whole + 1,
            "CM27: Page Down moves the focus by as many lines as the view holds ({held_whole}): from the first entry to entry {at}"
        );
        assert_focused_whole(app, None, "Page Down");
        let mut n = 0;
        while flat(&T::of(app).focus_name()) != *names.last().unwrap() {
            n += 1;
            assert!(n <= names.len(), "CM27: Page Down reaches the last entry");
            press(app, NamedKey::PageDown);
            assert_focused_whole(app, None, &format!("Page Down {n}"));
        }
        assert_nothing_outside(app, None, "Page Down at the last entry");
        let mut n = 0;
        while flat(&T::of(app).focus_name()) != names[0] {
            n += 1;
            assert!(n <= names.len(), "CM27: Page Up reaches the first entry");
            press(app, NamedKey::PageUp);
            assert_focused_whole(app, None, &format!("Page Up {n}"));
        }
        done(f.app);
    }

    /// CM27: the focused entry scrolled out of view by the wheel: Enter and Space open nothing; a click
    /// on an entry drawn whole opens it.
    pub(super) fn cm27_a_key_acts_only_on_a_line_drawn_whole_and_a_click_on_what_was_drawn() {
        let mut f = list_open("check2-acts");
        let app = &mut f.app;
        let names = item_names(app);
        let focused = flat(&T::of(app).focus_name());
        assert_eq!(focused, names[0], "setup: the focus is on the first entry");
        let mut gone = false;
        for _ in 0..60 {
            wheel(app, 3.0);
            let drawn = drawn_frame(app);
            let view = view_of(app, &drawn, None);
            let (_, d) = focused_drawn(app, &drawn);
            if !d.is_some_and(|d| whole(&d.rect, &view)) {
                gone = true;
                break;
            }
        }
        assert!(gone, "setup: the wheel scrolls the focused entry out of view (CM27, the wheel scrolls)");
        for k in [NamedKey::Enter, NamedKey::Space] {
            press(app, k);
            frames(app, 2);
            assert!(level_is_list(app), "CM27: a key acts only on a line drawn whole: {k:?} opened the entry scrolled out of view");
        }
        // A contact's entry drawn whole now: the click at its centre opens it.
        let drawn = drawn_frame(app);
        let view = view_of(app, &drawn, None);
        let bounds = inbox_bounds(app);
        let target = (0..CONTACTS)
            .rev()
            .map(contact_name)
            .find_map(|c| {
                drawn.iter().find(|d| {
                    let cx = (d.rect.x0 + d.rect.x1) * 0.5;
                    cx >= bounds.x0 && cx <= bounds.x1 && d.text.starts_with(&c) && whole(&d.rect, &view)
                }).map(|d| (c, d.rect))
            });
        let (contact, r) = target.expect("setup: some contact's entry is drawn whole after the wheel");
        let (x, y) = ((r.x0 + r.x1) * 0.5, (r.y0 + r.y1) * 0.5);
        app.cursor = (x, y);
        app.handle_click(x, y);
        frames(app, 3);
        let t = T::of(app);
        let n = contact.trim_start_matches("Contact ");
        assert!(
            t.button(BACK).is_some() && t.item_holding(&format!("Hello {n}")).is_some(),
            "CM27: a click is resolved against what was drawn: the click on « {contact} » opens it:\n{}",
            t.dump()
        );
        done(f.app);
    }

    /// CM27: with the focus far down the list, a fetch that brings mail keeps the focused entry drawn
    /// where it was; the sentence it says is held under « Fetch mail ».
    pub(super) fn cm27_a_refresh_keeps_the_focused_line_and_the_scroll_and_the_sentence_is_held() {
        let mut f = list_open("check2-refresh");
        let names = item_names(&mut f.app);
        for _ in 0..30 {
            press(&mut f.app, NamedKey::ArrowDown);
        }
        let focused = flat(&T::of(&mut f.app).focus_name());
        assert_eq!(focused, names[30], "setup: the focus is on the 31st entry");
        let before = assert_focused_whole(&mut f.app, None, "30 presses of Down");
        let v = vec![];
        let raw = mail(&v, "Stranger <stranger@nowhere.test>", USER_ONE, "You won", ago_hours(1), "won@nowhere.test", &plain("Claim it."));
        f.one.deliver(USER_ONE, "INBOX", &raw, ago_hours(1));
        f.app.fetch_mail();
        let refreshed = until(&mut f.app, 60, |a| T::of(a).item_starting(NOT_RECOGNIZED).is_some());
        assert!(refreshed, "setup: the fetch brings the stranger's message, and the list shows « {NOT_RECOGNIZED} »");
        quiet(&mut f.app, &f.one);
        frames(&mut f.app, 5);
        let app = &mut f.app;
        assert_eq!(flat(&T::of(app).focus_name()), focused, "CM27: a refresh keeps the focused line");
        let after = assert_focused_whole(app, None, "the refresh");
        assert!(
            (after.rect.y0 - before.rect.y0).abs() <= 0.5,
            "CM27: a refresh keeps the scroll: « {focused} » drawn at {:?}, before at {:?}",
            after.rect,
            before.rect
        );
        // The sentence the fetch said, held at the top under « Fetch mail ».
        let said = T::of(app).statuses().into_iter().find(|s| s.contains("new message")).unwrap_or_else(|| panic!("setup: the fetch says its new message:\n{}", T::of(app).dump()));
        let top = held_rects(app, None);
        assert!(top.iter().any(|(t, _)| *t == flat(&said)), "CM27: the sentence « {said} » is drawn under « {FETCH_MAIL} »: {top:?}");
        for _ in 0..40 {
            wheel(app, 3.0);
        }
        assert_held_where_it_was(&top, &held_rects(app, None), "the wheel after the sentence was said");
        assert_nothing_outside(app, None, "the wheel after the sentence was said");
        done(f.app);
    }

    /// CM27: in a contact's messages, Tab and Shift+Tab through every stop, then Page Down to the
    /// last line and Page Up back: the focused line drawn whole after each.
    pub(super) fn cm27_a_contacts_messages_tab_shift_tab_and_page_keys_keep_the_focused_line_whole() {
        let mut f = list_open("check2-contact");
        let app = &mut f.app;
        open_entry(app, MANY);
        let t = T::of(app);
        let lines: Vec<String> = t.items().into_iter().map(|id| flat(&t.spoken(id))).collect();
        assert!(lines.len() >= NOTES, "setup: the contact's view lists its {NOTES} messages:\n{}", t.dump());
        let top = held_rects(app, None);
        for i in 0..14 {
            press(app, NamedKey::Tab);
            assert_focused_whole(app, None, &format!("Tab {}", i + 1));
        }
        for i in 0..14 {
            shift_tab(app);
            assert_focused_whole(app, None, &format!("Shift+Tab {}", i + 1));
        }
        // To the messages, then Page Down to the last.
        let mut n = 0;
        while !lines.contains(&flat(&T::of(app).focus_name())) {
            n += 1;
            assert!(n < 20, "setup: Tab reaches the messages");
            press(app, NamedKey::Tab);
        }
        let mut n = 0;
        while flat(&T::of(app).focus_name()) != *lines.last().unwrap() {
            n += 1;
            assert!(n <= lines.len(), "CM27: Page Down reaches the contact's last message");
            press(app, NamedKey::PageDown);
            assert_focused_whole(app, None, &format!("Page Down {n}"));
        }
        assert_nothing_outside(app, None, "Page Down at the contact's last message");
        assert_held_where_it_was(&top, &held_rects(app, None), "Page Down at the contact's last message");
        let mut n = 0;
        while flat(&T::of(app).focus_name()) != lines[0] {
            n += 1;
            assert!(n <= lines.len(), "CM27: Page Up reaches the contact's first message");
            press(app, NamedKey::PageUp);
            assert_focused_whole(app, None, &format!("Page Up {n}"));
        }
        done(f.app);
    }

    /// CM27: the long message opened: the wheel reaches its last line and the keys line; Page Down too,
    /// and Page Up brings back its first line; Tab reaches each of its links, drawn whole.
    pub(super) fn cm27_an_opened_long_message_is_reached_to_its_last_line_by_wheel_page_down_and_tab() {
        let mut f = list_open("check2-long");
        let app = &mut f.app;
        open_message(app, LONG_READER, S_LONG);
        let top = held_rects(app, None);
        assert_nothing_outside(app, None, "the long message opened");
        assert!(!drawn_whole_holding(app, LONG_LAST), "setup: the message is longer than the window");
        let mut reached = false;
        let mut text_end_seen = false;
        for turn in 0..3000 {
            wheel(app, 3.0);
            if turn % 50 == 0 {
                assert_nothing_outside(app, None, &format!("after {turn} turns of the wheel in the long message"));
            }
            text_end_seen |= drawn_whole_holding(app, LONG_LAST);
            if keys_line_whole(app) {
                reached = true;
                break;
            }
        }
        assert!(reached, "CM27: the wheel reaches the long message's last line, the keys line");
        assert!(text_end_seen, "CM27: on the way, the wheel shows the message's text's last line drawn whole");
        assert_keys_line_last(app, "the wheel at the end of the long message");
        assert_held_where_it_was(&top, &held_rects(app, None), "the wheel at the end of the long message");
        for _ in 0..3000 {
            wheel(app, -10.0);
            if drawn_whole_holding(app, LONG_FIRST) {
                break;
            }
        }
        assert!(drawn_whole_holding(app, LONG_FIRST), "CM27: the wheel brings back the message's first line");

        let mut reached = false;
        for _ in 0..800 {
            press(app, NamedKey::PageDown);
            if keys_line_whole(app) {
                reached = true;
                break;
            }
        }
        assert!(reached, "CM27: Page Down reaches the long message's last line, the keys line");
        assert_nothing_outside(app, None, "Page Down at the end of the long message");
        let mut back = false;
        for _ in 0..800 {
            press(app, NamedKey::PageUp);
            if drawn_whole_holding(app, LONG_FIRST) {
                back = true;
                break;
            }
        }
        assert!(back, "CM27: Page Up brings back the message's first line");

        // Tab through every stop, the links after 3,000 lines among them.
        let mut seen_links = std::collections::BTreeSet::new();
        for i in 0..(LINKS + 12) {
            press(app, NamedKey::Tab);
            let d = assert_focused_whole(app, None, &format!("Tab {}", i + 1));
            if d.text.starts_with("Link ") {
                seen_links.insert(d.text.clone());
            }
        }
        assert!(seen_links.len() >= LINKS, "CM27: Tab reaches each of the {LINKS} links, drawn whole: {} reached", seen_links.len());
        for i in 0..8 {
            shift_tab(app);
            assert_focused_whole(app, None, &format!("Shift+Tab {}", i + 1));
        }
        done(f.app);
    }

    /// CM27: « a line outside the view is not drawn, so what is not seen costs nothing to draw, however
    /// long the message »: the long message open encodes about as many glyphs as the medium one, at its
    /// top and after the wheel.
    pub(super) fn cm27_an_opened_long_message_costs_no_more_to_draw_than_a_shorter_one() {
        let mut f = list_open("check2-cost");
        let app = &mut f.app;
        open_message(app, LONG_READER, S_MEDIUM);
        assert!(!drawn_whole_holding(app, MEDIUM_LAST), "setup: the medium message is longer than the window");
        let medium = glyphs(app);
        press(app, NamedKey::Backspace);
        frames(app, 2);
        let t = T::of(app);
        let id = t.item_holding(S_LONG).unwrap_or_else(|| panic!("setup: the long message's line:\n{}", t.dump()));
        act(app, id, Action::Click);
        assert!(T::of(app).button("Hide on this device").is_some(), "setup: the long message opened");
        let long_top = glyphs(app);
        for _ in 0..150 {
            wheel(app, 10.0);
        }
        let long_middle = glyphs(app);
        let allowed = medium + medium / 2 + GLYPH_SLACK;
        assert!(
            long_top <= allowed,
            "CM27: what is not seen costs nothing to draw: the message of {LONG_LINES} lines encodes {long_top} glyphs at its top, the message of {MEDIUM_LINES} lines {medium} (at most {allowed})"
        );
        assert!(
            long_middle <= allowed,
            "CM27: what is not seen costs nothing to draw: the message of {LONG_LINES} lines encodes {long_middle} glyphs in its middle, the message of {MEDIUM_LINES} lines {medium} (at most {allowed})"
        );
        done(f.app);
    }

    /// CM27: the medium message opened, its text lines taking no focus: Down reaches its last line and
    /// the keys line, Up brings back its first line.
    pub(super) fn cm27_an_opened_message_is_reached_to_its_last_line_by_the_arrows() {
        let mut f = list_open("check2-arrows-message");
        let app = &mut f.app;
        open_message(app, LONG_READER, S_MEDIUM);
        let top = held_rects(app, None);
        assert!(!drawn_whole_holding(app, MEDIUM_LAST), "setup: the medium message is longer than the window");
        let mut reached = false;
        for i in 0..(MEDIUM_LINES * 3) {
            press(app, NamedKey::ArrowDown);
            if i % 25 == 0 {
                assert_nothing_outside(app, None, &format!("after {i} presses of Down in the message"));
            }
            if keys_line_whole(app) && drawn_whole_holding(app, MEDIUM_LAST) {
                reached = true;
                break;
            }
        }
        assert!(reached, "CM27: the arrows reach the opened message's last line and the keys line");
        assert_held_where_it_was(&top, &held_rects(app, None), "Down at the end of the message");
        let mut back = false;
        for _ in 0..(MEDIUM_LINES * 3) {
            press(app, NamedKey::ArrowUp);
            if drawn_whole_holding(app, MEDIUM_FIRST) {
                back = true;
                break;
            }
        }
        assert!(back, "CM27: Up brings back the opened message's first line");
        done(f.app);
    }

    /// CM27 in a dialog, and ch. 12: « File this message into a thread » with 120 threads: its name held
    /// at the top, larger, « Inbox » in the header; Down reaches the last thread, each drawn whole; Tab
    /// reaches « Cancel » drawn whole.
    pub(super) fn cm27_a_dialogs_long_list_scrolls_under_its_held_name_and_inbox_stays_in_the_header() {
        let mut f = with_long_mail("check2-dialog", 120);
        let app = &mut f.app;
        open_inbox(app);
        open_message(app, &contact_name(0), "Hello 00");
        let t = T::of(app);
        let b = t.button(FILE_INTO).unwrap_or_else(|| panic!("setup: « {FILE_INTO} »:\n{}", t.dump()));
        act(app, b, Action::Click);
        let t = T::of(app);
        let threads: Vec<String> = t.items().into_iter().map(|id| flat(&t.spoken(id))).filter(|n| n.starts_with("Thread ")).collect();
        assert!(threads.len() >= 120, "setup: the dialog lists her 120 threads:\n{}", t.dump());

        // Ch. 12: « Inbox » in the header, the dialog's name in the body, larger.
        let bounds = inbox_bounds(app);
        let (header, _, body) = window_chrome(bounds);
        let drawn = drawn_frame(app);
        let in_header = crate::a11y_bounds::drawn(INBOX).into_iter().filter(|r| r.y0 >= header.y0 - 0.5 && r.y1 <= header.y1 + 0.5 && r.x0 >= header.x0 && r.x1 <= header.x1).count();
        assert_eq!(in_header, 1, "ch. 12: « {INBOX} » stays in the header bar {header:?} while the dialog is shown");
        let name = first_drawn(&drawn, bounds, FILE_DIALOG).cloned().unwrap_or_else(|| panic!("ch. 12: the dialog's name « {FILE_DIALOG} » is drawn"));
        assert!(name.rect.y0 >= body.y0 - 0.5, "ch. 12: the dialog's name is drawn in the body: {:?}", name.rect);
        let cancel = first_drawn(&drawn, bounds, CANCEL).cloned();
        if let Some(c) = cancel {
            if c.lines == 1 && name.lines == 1 {
                assert!(name.rect.height() > c.rect.height() + 0.5, "ch. 12: the dialog's name is larger than « {CANCEL} »");
            }
        }

        let top = held_rects(app, Some(FILE_DIALOG));
        assert_nothing_outside(app, Some(FILE_DIALOG), "the dialog opened");
        // To the thread list, then Down to its last thread.
        let mut n = 0;
        while !threads.contains(&flat(&T::of(app).focus_name())) {
            n += 1;
            assert!(n < 10, "setup: Tab reaches the thread list");
            press(app, NamedKey::Tab);
        }
        let mut n = 0;
        while flat(&T::of(app).focus_name()) != *threads.last().unwrap() {
            n += 1;
            assert!(n <= threads.len() + 2, "CM27: Down reaches the dialog's last thread");
            press(app, NamedKey::ArrowDown);
            assert_focused_whole(app, Some(FILE_DIALOG), &format!("Down {n} in the dialog"));
            if n % 20 == 0 {
                assert_nothing_outside(app, Some(FILE_DIALOG), &format!("Down {n} in the dialog"));
            }
        }
        assert_held_where_it_was(&top, &held_rects(app, Some(FILE_DIALOG)), "Down at the dialog's last thread");
        let in_header = crate::a11y_bounds::drawn(INBOX).into_iter().filter(|r| r.y0 >= header.y0 - 0.5 && r.y1 <= header.y1 + 0.5).count();
        assert_eq!(in_header, 1, "ch. 12: « {INBOX} » stays in the header bar after the dialog scrolled");
        let mut n = 0;
        while flat(&T::of(app).focus_name()) != CANCEL {
            n += 1;
            assert!(n < 6, "setup: Tab reaches « {CANCEL} »");
            press(app, NamedKey::Tab);
            assert_focused_whole(app, Some(FILE_DIALOG), &format!("Tab {n} in the dialog"));
        }
        press(app, NamedKey::Tab);
        assert_focused_whole(app, Some(FILE_DIALOG), "Tab to the dialog's confirming button");
        shift_tab(app);
        assert_focused_whole(app, Some(FILE_DIALOG), "Shift+Tab in the dialog");
        done(f.app);
    }

    // ------------------------------------------------------------------- CM26, a refusal in words

    /// A port on loopback where nothing listens.
    fn closed_port() -> u16 {
        let l = std::net::TcpListener::bind("127.0.0.1:0").expect("setup: a port");
        l.local_addr().unwrap().port()
    }

    /// CM26/CM27: one fetch, each account refused for another reason: each said in the contract's
    /// sentence, on its line and under « Fetch mail », nothing of a library's notation.
    pub(super) fn cm26_each_refusal_is_said_in_words_on_its_line_and_under_fetch_mail() {
        let mut app = unlocked("check2-refusals");
        let ca = Ca::root("C-COMMS check2 Test Root", "C-COMMS check2 Test Authority");
        let other = Ca::root("C-COMMS check2 Untrusted Root", "C-COMMS check2 Untrusted Authority");
        let one = app.rt.block_on(ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)));
        one.add_user(USER_ONE, PASSWORD);
        let badcert = app.rt.block_on(ImapServer::start("badcert.test", other.leaf_chain("badcert.test")));
        badcert.add_user("person@badcert.test", PASSWORD);
        let cases: Vec<(&str, u16, &str, &str, Answer)> = vec![
            (HOST_ONE, one.port(), USER_ONE, LOGIN_REFUSED, Answer::At(vec![LOOPBACK])),
            ("badcert.test", badcert.port(), "person@badcert.test", CERTIFICATE, Answer::At(vec![LOOPBACK])),
            ("nowhere.test", 993, "person@nowhere.test", NO_ADDRESS, Answer::NoAddress),
            ("private.test", 993, "person@private.test", NOT_PUBLIC, Answer::At(vec!["10.1.2.3".parse().unwrap()])),
            ("closed.test", closed_port(), "person@closed.test", NOT_REACHED, Answer::At(vec![LOOPBACK])),
            ("slow.test", 993, "person@slow.test", NO_ANSWER, Answer::Never),
            ("fault.test", 993, "person@fault.test", ANY_OTHER, Answer::NoAddress),
        ];
        let mut answers = HashMap::new();
        for (host, port, user, _, answer) in &cases {
            // The login refused: the account's password is not the one the server knows.
            let password = if *host == HOST_ONE { WRONG } else { PASSWORD };
            write_account(&app, host, *port, user, None, password);
            answers.insert(host.to_string(), answer.clone());
        }
        let der = ca.der();
        let asked = Asked::default();
        let a = asked.clone();
        app.mail_gate_config = Arc::new(move || gate_config(der.clone(), &[HOST_ONE], answers.clone(), a.clone()));
        // Any other failure: the fetch of that account stops on a fault (as the CM8 hostile tests stage it).
        app.mail_fetch_fault = Arc::new(|host: &str| {
            if host == "fault.test" {
                panic!("a fault staged by the test");
            }
        });
        app.mail_switch = true;
        app.install_mail_host();
        assert!(app.mail_host_installed(), "setup: the mail host is installed");
        open_inbox(&mut app);
        let t = T::of(&mut app);
        let b = t.button(FETCH_MAIL).unwrap_or_else(|| panic!("setup: « {FETCH_MAIL} »:\n{}", t.dump()));
        act(&mut app, b, Action::Click);
        let all = until(&mut app, 90, |a| {
            let s = T::of(a).statuses();
            cases.iter().all(|(host, ..)| s.iter().any(|x| x.contains(host)))
        });
        let statuses = T::of(&mut app).statuses();
        assert!(all, "setup: the fetch says a sentence for each refused account: {statuses:#?}");
        frames(&mut app, 3);
        for (host, _, _, sentence, _) in &cases {
            let said: Vec<&String> = statuses.iter().filter(|s| s.contains(host)).collect();
            assert!(
                said.iter().any(|s| s.contains(sentence)),
                "CM26/CM27: under « {FETCH_MAIL} », the failure of {host} is said in words: « {sentence} »; said: {said:#?}"
            );
            for s in &said {
                assert_server_text_quoted(s);
                assert!(!crate::a11y_bounds::drawn(s).is_empty(), "CM27: the sentence « {s} » is drawn in the inbox");
            }
        }
        assert_no_notation(&statuses, "the sentences under « Fetch mail »");
        assert!(asked.of(HOST_ONE) >= 1, "setup: the login was tried");

        open_form(&mut app);
        frames(&mut app, 3);
        let t = T::of(&mut app);
        let form = t.form().unwrap_or_else(|| panic!("the form:\n{}", t.dump()));
        assert_no_notation(&t.strings(form), "the account form");
        for (host, _, user, sentence, _) in &cases {
            let (line, _) = line_of(&mut app, user);
            let fetched: Vec<&String> = line.iter().filter(|s| s.starts_with(&format!("{host} could not be fetched at "))).collect();
            assert!(
                fetched.iter().any(|s| s.contains(sentence)),
                "CM26: {user}'s line says « {host} could not be fetched at {{time}}: {sentence} »; its line: {line:#?}"
            );
            for s in fetched {
                assert_server_text_quoted(s);
            }
        }
        done(app);
    }

    /// Two accounts on one server, the second's login refused (as staged by `cm26_each_refusal…`).
    fn two_accounts_one_refused(tag: &str, both: bool) -> (App, ImapServer, Asked) {
        let mut app = unlocked(tag);
        let ca = Ca::root("C-COMMS check2 Test Root", "C-COMMS check2 Test Authority");
        let one = app.rt.block_on(ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)));
        one.add_user("alice@one.test", PASSWORD);
        one.add_user("bob@one.test", PASSWORD);
        if both {
            write_account(&app, HOST_ONE, one.port(), "alice@one.test", Some(PROVIDER_ONE), PASSWORD);
        }
        write_account(&app, HOST_ONE, one.port(), "bob@one.test", Some(PROVIDER_ONE), WRONG);
        let der = ca.der();
        let mut answers = HashMap::new();
        answers.insert(HOST_ONE.to_string(), Answer::At(vec![LOOPBACK]));
        let asked = Asked::default();
        let a = asked.clone();
        app.mail_gate_config = Arc::new(move || gate_config(der.clone(), &[HOST_ONE], answers.clone(), a.clone()));
        app.mail_switch = true;
        app.install_mail_host();
        assert!(app.mail_host_installed(), "setup: the mail host is installed");
        let logins = |s: &ImapServer| s.commands().iter().filter(|c| c.name == "LOGIN").count();
        app.fetch_mail();
        let want = if both { 2 } else { 1 };
        assert!(until(&mut app, 60, |_| logins(&one) >= want), "setup: the fetch tries each account's login");
        quiet(&mut app, &one);
        assert!(
            until(&mut app, 30, |a| T::of(a).statuses().iter().any(|s| s.contains(HOST_ONE))),
            "setup: the refused login is said"
        );
        frames(&mut app, 5);
        (app, one, asked)
    }

    fn failure_in(line: &[String]) -> bool {
        line.iter().any(|s| s.contains("could not be fetched"))
    }

    /// A failure is kept for the account it happened to: of two accounts on one server, only the
    /// refused one's line says it could not be fetched.
    pub(super) fn cm26_a_failure_stands_under_its_own_account_not_its_servers() {
        let (mut app, _one, _asked) = two_accounts_one_refused("check2-two-accounts", true);
        open_form(&mut app);
        frames(&mut app, 3);
        let (bob, _) = line_of(&mut app, "bob@one.test");
        let (alice, _) = line_of(&mut app, "alice@one.test");
        assert!(failure_in(&bob), "CM26: the refused account's line says it could not be fetched: {bob:#?}");
        assert!(
            !failure_in(&alice),
            "CM26: a failure is kept for the account it happened to, not for its server: alice's line, fetched, says {alice:#?}"
        );
        done(app);
    }

    /// Saving a new password removes that account's failure line at once, and the form connects to
    /// nothing.
    pub(super) fn cm26_a_new_password_removes_the_accounts_failure_line_and_connects_nothing() {
        let (mut app, one, asked) = two_accounts_one_refused("check2-new-password", false);
        open_form(&mut app);
        frames(&mut app, 3);
        let (bob, change) = line_of(&mut app, "bob@one.test");
        assert!(failure_in(&bob), "setup: the refused account's line says it could not be fetched: {bob:#?}");
        let commands = one.commands().len();
        let names = asked.count();
        let change = change.expect("setup: the line's « Change password »");
        act(&mut app, change, Action::Click);
        tab_to_field(&mut app, PASSWORD_FIELD);
        type_text(&mut app, PASSWORD);
        click_named(&mut app, ON_DEVICE, |r| r == AkRole::RadioButton);
        click_named(&mut app, SAVE_PASSWORD, is_button);
        frames(&mut app, 1);
        let (bob, _) = line_of(&mut app, "bob@one.test");
        assert!(!failure_in(&bob), "CM26: saving a new password removes the account's failure line at once: {bob:#?}");
        let end = Instant::now() + Duration::from_secs(3);
        while Instant::now() < end {
            frames(&mut app, 1);
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(one.commands().len(), commands, "CM26: the form connects to nothing by itself: the server received {:?}", &one.commands()[commands..].iter().map(|c| c.shown()).collect::<Vec<_>>());
        assert_eq!(asked.count(), names, "CM26: the form connects to nothing by itself: the resolver was asked a name");
        let (bob, _) = line_of(&mut app, "bob@one.test");
        assert!(!failure_in(&bob), "CM26: the line stays without its failure: {bob:#?}");
        close_form(&mut app);
        done(app);
    }
}

// The scrollbar, whose seams are new (see its header).
#[path = "c_comms_check2_scrollbar_tests.rs"]
mod scrollbar;
