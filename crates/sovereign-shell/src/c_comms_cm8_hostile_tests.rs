//! **CM8 in the native shell: nothing a sender writes can panic or abort; a fetch that fails is
//! said** (spec ch. 13, C-COMMS, CM8 at v2.0.217, with CM26, CM27, CM11). Behaviours on a real,
//! headless `App`, read and pressed through the accessibility tree and its actions, as she reaches
//! them. Nothing drives or captures the desktop.
//!
//! « Nothing a sender writes can panic or abort, in the walk, in the HTML's turning into text (a cut
//! never falls inside a character) or in the reading of links. A message that cannot be read within
//! the bounds is kept, its original whole, and shown in its place as that (CM8's line); the fetch
//! goes on with the next message and the next folder. A fetch that fails is said, never silent: on
//! its account's line in the form (CM26) and once as a status in the inbox (CM27), whatever made it
//! fail. Its tests hold each reading against messages built to exceed the bounds or to break the
//! text's turning, at fetch and at opening. »
//!
//! And decided since (Decision made by Claude Fable 5.2 (2026-11-29), based on principles set by the
//! project owner (2026-11-14)): « A message that cannot be read safely is shown as a damaged
//! original already is (CM8, « stays in the list, said unreadable »): it keeps its place in the
//! list; where its text would be, in the list and when opened, one sentence whatever the cause:
//! « This message could not be read safely. Its original is kept. » What the walk read within the
//! bounds (sender, date, subject) is shown under the usual rules and marks, and its sender is never
//! better than not verified when no provider's line was read. Nothing of it reaches the assistant
//! (CM11). […] The same in the accessibility tree. »
//!
//! **Each test is one launch of this binary in a child process, on a temporary profile of its own**
//! (`SOVEREIGN_DATA_DIR`), as the L4c to L4e tests are: a message that overflows a thread's stack
//! aborts the process, which no in-process test survives; the child's death is the failure. The
//! fixture is a real fetch from the mail engine's recording IMAP server on loopback, behind the
//! persona's gate (L4d's), its helpers copied here so that L4d's file stays as its author left it.
//!
//! **The messages built to break a reading**, from a sender her provider did not verify (no provider
//! line): nested fifty thousand deep, plainly and under a top `Content-Type` written as an encoded
//! word, an HTML part with a marked text and a marked link at the bottom; an HTML body ending in a
//! tag never closed whose last character is not ASCII; an anchor whose text ends so. Among them, in
//! her first folder, a verified contact's message before and another after; in her second folder, a
//! third contact's message.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - « Cannot be read safely »: a message nested past the depth bound is one (a bound reached is
//!   « cannot be read within the bounds »), whichever way its top type is written. The HTML whose cut
//!   would fall inside a character may be read (its text, the cut whole) or said so: either holds.
//! - « Keeps its place in the list »: each message built to break a reading is a line of « Not
//!   recognized » (its sender not verified), found by its subject.
//! - « Where its text would be, when opened: one sentence »: the opened message's strings hold the
//!   sentence, and none of the marks written past the bound; no link of the tree names them. « In the
//!   list »: the lines show no text today; the sentence is not read there.
//! - « The fetch goes on with the next message and the next folder »: after one fetch, the entries of
//!   the contact before them, the contact after them and the contact of the second folder are in the
//!   inbox.
//! - « Opened without a crash »: the process lives on through every opening and back, and the tree
//!   still answers; no string of the tree holds U+FFFD (a cut repaired is not a cut avoided).
//! - « A fetch that fails is said […], whatever made it fail »: a fault inside the fetch of one
//!   account, there where the engine's sync runs (a panic, the way an engine fault would surface), is
//!   said once in the inbox as a status naming the account's server, which takes no focus, and on its
//!   line in the form (a new string naming its server, in the dialog named « Email accounts »); her
//!   other account is fetched as before.
//!
//! **Not held here:** the line's words, « Make a document », her gestures and what the assistant is
//! given for a message that cannot be read safely (CM8 at v2.0.218): `c_comms_cm8_unsafe_tests.rs`,
//! and `sovereign-comms`, `tests/mail_engine/cm8_hostile.rs`.
//!
//! **The seams** (the code supplies them; nothing else is assumed of it):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `App::mail_fetch_fault` | `pub(crate) mail_fetch_fault: Arc<dyn Fn(&str) + Send + Sync>`, a no-op by default, given to the mail host as `mail_gate_config` is, at `install_mail_host` | called by the host's fetch of an account with its server's name (`imap_host`), inside the task that fetches it, where the engine's connection and sync run, so that whatever it does (here: it panics) stands for a fault of the engine. A test seam: nothing else sets it |
//! | `App::fetch_mail`, `App::mail_gate_config`, `App::install_mail_host`, `App::mail_host_installed`, `App::mail_account_form_open` | as L4a and L4c named them | |
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use accesskit::{Action, ActionRequest, Live, NodeId, Role as AkRole, TreeId, TreeUpdate};
use accesskit_consumer::{common_filter, FilterResult, Node as CNode, Tree, TreeChangeHandler};
use chrono::{DateTime, Utc};
use sovereign_ai::docs_host::testing;
use sovereign_comms::gate::{ConsentStore, GateConfig, PinnedProvider, Resolver, Roots, Server, Timeouts};
use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailCredentials, PasswordChoice};
use sovereign_comms::EmailAccountConfig;
use sovereign_core::auth::PersonaKind;
use sovereign_db::encrypted::EncryptedGraphDB;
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

/// The sentence in a message's place when it cannot be read safely (decided 2026-11-29).
const NOT_READ_SAFELY: &str = "This message could not be read safely. Its original is kept.";
const FETCH_MAIL: &str = "Fetch mail";
const NOT_RECOGNIZED: &str = "Not recognized";
const EMAIL_ACCOUNTS: &str = "Email accounts";

// ======================================================================= the fixture's mail

const HOST_ONE: &str = "imap.one.test";
const HOST_TWO: &str = "imap.two.test";
const USER_ONE: &str = "person@one.test";
const USER_TWO: &str = "person@two.test";
const PROVIDER_ONE: &str = "mx.one.test";
const PROVIDER_TWO: &str = "mx.two.test";
const PASSWORD: &str = "app-password-for-the-cm8-tests";

const ALICE: &str = "alice@good.test";
const BOB: &str = "bob@good.test";
const CAROL: &str = "carol@good.test";
const DORA: &str = "dora@good.test";

const DEEP: usize = 50_000;
const DEEP_TEXT: &str = "DEEPBOTTOMTEXT";
const DEEP_LINK_TEXT: &str = "DEEPBOTTOMLINK";
const DEEP_LINK_ADDRESS: &str = "https://deep-bottom.example/past-the-bound";

const S_DEEP_PLAIN: &str = "Nested plainly";
const S_DEEP_ENCODED: &str = "Nested under a word";
const S_HTML_CUT: &str = "Cut in a character";
const S_ANCHOR_CUT: &str = "Anchor cut in a character";

fn ago_hours(h: i64) -> DateTime<Utc> {
    Utc::now() - chrono::Duration::hours(h)
}

fn b64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for (i, c) in bytes.chunks(3).enumerate() {
        if i > 0 && i % 19 == 0 {
            out.push_str("\r\n");
        }
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

fn verified_by(provider: &str, domain: &str) -> String {
    format!("Authentication-Results: {provider};\r\n\tdkim=pass header.d={domain} header.s=s1;\r\n\tdmarc=pass (p=REJECT) header.from={domain}")
}

/// A mail: `above` (her provider's lines), the fields, then `content` (its content headers, the
/// empty line and the body).
fn mail(above: &[String], from: &str, to: &str, subject: &str, date: DateTime<Utc>, id: &str, content: &str) -> Vec<u8> {
    let mut out = String::new();
    for l in above {
        out.push_str(l);
        out.push_str("\r\n");
    }
    out.push_str(&format!("From: {from}\r\nTo: {to}\r\nSubject: {subject}\r\nDate: {}\r\nMessage-ID: <{id}>\r\nMIME-Version: 1.0\r\n", date.to_rfc2822()));
    out.push_str(content);
    out.into_bytes()
}

fn plain(body: &str) -> String {
    format!("Content-Type: text/plain; charset=UTF-8\r\n\r\n{body}\r\n")
}

/// `DEEP` multiparts nested under `top` (its boundary `n0`), an HTML part with the marks at the bottom.
fn nested(top: &str) -> String {
    let mut out = String::with_capacity(DEEP * 64 + 512);
    out.push_str(&format!("Content-Type: {top}\r\n\r\n--n0\r\n"));
    for i in 1..DEEP {
        out.push_str(&format!("Content-Type: multipart/mixed; boundary=\"n{i}\"\r\n\r\n--n{i}\r\n"));
    }
    out.push_str(&format!(
        "Content-Type: text/html; charset=UTF-8\r\n\r\n<p>{DEEP_TEXT}</p><a href=\"{DEEP_LINK_ADDRESS}\">{DEEP_LINK_TEXT}</a>\r\n"
    ));
    for i in (0..DEEP).rev() {
        out.push_str(&format!("\r\n--n{i}--\r\n"));
    }
    out
}

const STRANGER: &str = "Stranger <stranger@nowhere.test>";

/// Her mail: in her first folder Alice (verified) before the messages built to break a reading and
/// Bob (verified) after them; in her second folder, Carol (verified).
fn deliver_hostile_among_others(one: &ImapServer) {
    let v = vec![verified_by(PROVIDER_ONE, "good.test")];
    one.deliver(USER_ONE, "INBOX", &mail(&v, "Alice <alice@good.test>", USER_ONE, "Before them", ago_hours(10), "before@good.test", &plain("Hello before.")), ago_hours(10));
    let hostile = [
        (S_DEEP_PLAIN, "deep-plain@nowhere.test", nested("multipart/mixed; boundary=\"n0\"")),
        (S_DEEP_ENCODED, "deep-encoded@nowhere.test", nested("=?utf-8?Q?multipart/mixed;_boundary=3Dn0?=")),
        (
            S_HTML_CUT,
            "cut@nowhere.test",
            format!("Content-Type: text/html; charset=UTF-8\r\nContent-Transfer-Encoding: base64\r\n\r\n{}", b64("<p>ok</p><a é".as_bytes())),
        ),
        (
            S_ANCHOR_CUT,
            "anchor@nowhere.test",
            "Content-Type: text/html; charset=UTF-8\r\nContent-Transfer-Encoding: 8bit\r\n\r\n<p>ok</p><a href='https://fine.example/'>x <b é</a>".to_string(),
        ),
    ];
    for (i, (subject, id, content)) in hostile.iter().enumerate() {
        one.deliver(USER_ONE, "INBOX", &mail(&[], STRANGER, USER_ONE, subject, ago_hours(9 - i as i64), id, content), ago_hours(9 - i as i64));
    }
    one.deliver(USER_ONE, "INBOX", &mail(&v, "Bob <bob@good.test>", USER_ONE, "After them", ago_hours(4), "after@good.test", &plain("Hello after.")), ago_hours(4));
    one.deliver(USER_ONE, "Archive", &mail(&v, "Carol <carol@good.test>", USER_ONE, "In the next folder", ago_hours(3), "next@good.test", &plain("Hello from the archive.")), ago_hours(3));
}

// ======================================================================= the gate, the servers

#[derive(Clone, Default)]
struct Asked(Arc<Mutex<Vec<String>>>);

impl Asked {
    fn names(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}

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

/// Her account, written as the form writes it (L4d's).
fn write_account(app: &App, host: &str, port: u16, user: &str, provider: Option<&str>) {
    let key = app.account_key.as_ref().expect("an account key").derive_mail_store_key();
    let db = app.db.clone().expect("a store");
    let config = EmailAccountConfig {
        imap_host: host.to_string(),
        imap_port: port,
        smtp_host: String::new(),
        smtp_port: 0,
        username: user.to_string(),
        display_name: None,
    };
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

/// A shell unlocked as the primary persona on an encrypted in-memory store (L4d's).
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

/// Frames until no server received a `LOGOUT` for two seconds (at most a minute).
fn quiet(app: &mut App, servers: &[&ImapServer]) {
    let end = Instant::now() + Duration::from_secs(60);
    let count = |s: &[&ImapServer]| s.iter().map(|x| logouts(x)).sum::<usize>();
    let mut last = count(servers);
    let mut since = Instant::now();
    while Instant::now() < end && since.elapsed() < Duration::from_secs(2) {
        frames(app, 1);
        std::thread::sleep(Duration::from_millis(15));
        let now = count(servers);
        if now != last {
            last = now;
            since = Instant::now();
        }
    }
}

fn done(mut app: App) {
    shut_runtime(&mut app);
    std::mem::forget(app);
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
    fn strings(&self) -> Vec<String> {
        let mut v = Vec::new();
        for i in self.reachable() {
            v.push(self.spoken(i));
            if let Some(n) = self.node(i) {
                v.extend(n.label().map(str::to_string));
                v.extend(n.value().map(str::to_string));
                v.extend(n.description().map(str::to_string));
            }
        }
        v
    }
    /// The strings of the dialog named `name` (CM26: the form is a dialog named « Email accounts »).
    fn strings_of_dialog(&self, name: &str) -> Vec<String> {
        let Some(d) = self.reachable().into_iter().find(|id| matches!(self.role(*id), AkRole::Dialog | AkRole::AlertDialog) && self.spoken(*id) == name) else {
            return Vec::new();
        };
        let mut v = Vec::new();
        for i in self.under(d) {
            v.push(self.spoken(i));
            if let Some(n) = self.node(i) {
                v.extend(n.label().map(str::to_string));
                v.extend(n.value().map(str::to_string));
                v.extend(n.description().map(str::to_string));
            }
        }
        v
    }
    fn says(&self, text: &str) -> bool {
        self.strings().iter().any(|s| s.contains(text))
    }
    fn items(&self) -> Vec<NodeId> {
        self.reachable().into_iter().filter(|id| self.role(*id) == AkRole::ListItem).collect()
    }
    fn item_names(&self) -> Vec<String> {
        self.items().into_iter().map(|id| self.spoken(id)).collect()
    }
    fn item_holding(&self, part: &str) -> Option<NodeId> {
        self.items().into_iter().find(|id| self.spoken(*id).contains(part))
    }
    fn button(&self, name: &str) -> Option<NodeId> {
        self.reachable().into_iter().find(|id| is_button(self.role(*id)) && self.spoken(*id) == name)
    }
    fn links(&self) -> Vec<String> {
        self.reachable().into_iter().filter(|id| self.role(*id) == AkRole::Link).map(|id| self.spoken(id)).collect()
    }
    fn dump(&self) -> String {
        self.reachable()
            .iter()
            .map(|id| {
                let n = self.node(*id).unwrap();
                format!("{id:?} {:?} {:?} value={:?} live={:?}", n.role(), self.spoken(*id), n.value(), n.live())
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn act(app: &mut App, id: NodeId, action: Action) {
    app.a11y_action(ActionRequest { action, target_tree: TreeId::ROOT, target_node: id, data: None });
    frames(app, 3);
}

fn press(app: &mut App, k: NamedKey) {
    app.key_pressed(&Key::Named(k), None, ModifiersState::empty());
    frames(app, 2);
}

fn type_char(app: &mut App, c: &str) {
    app.key_pressed(&Key::Character(c.into()), Some(c), ModifiersState::empty());
    frames(app, 2);
}

fn inbox_open(app: &App) -> bool {
    app.windows.iter().any(|w| matches!(w.content, super::WindowContent::Inbox(_)))
}

fn no_repair(t: &T, what: &str) {
    for s in t.strings() {
        assert!(!s.contains('\u{FFFD}'), "CM8: {what}: a cut fell inside a character, a string holds U+FFFD: {s:?}");
    }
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
    fn heard(&self, text: &str) -> Vec<String> {
        self.said.iter().filter(|s| s.contains(text)).cloned().collect()
    }
}

// ======================================================================= the scenarios

mod scenarios {
    use super::*;

    /// CM8: messages built to break a reading are fetched among others, the fetch going on with the
    /// next message and the next folder; each keeps its place in the list and opens without a crash;
    /// one that cannot be read safely says so where its text would be, and shows nothing read past
    /// the bound.
    pub(super) fn cm8_messages_built_to_break_the_readings_are_fetched_listed_and_opened() {
        let mut app = unlocked("cm8-hostile-open");
        let ca = Ca::root("C-COMMS CM8 Test Root", "C-COMMS CM8 Test Authority");
        let one = app.rt.block_on(ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)));
        one.add_user(USER_ONE, PASSWORD);
        deliver_hostile_among_others(&one);
        write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE));
        let asked = Asked::default();
        let (der, a) = (ca.der(), asked.clone());
        app.mail_gate_config = Arc::new(move || gate_config(der.clone(), &[HOST_ONE], a.clone()));
        app.mail_switch = true;
        app.install_mail_host();
        assert!(app.mail_host_installed(), "setup: mail is on, the host installed");
        quiet(&mut app, &[&one]);
        let before = logouts(&one);
        app.fetch_mail();
        // Ended: its last folder served and its connection closed (or three minutes passed; what was
        // not reached is then found missing below).
        let ended = until(&mut app, 180, |_| logouts(&one) > before && one.served().iter().any(|s| s.mailbox == "Archive"));
        let _ = ended;
        quiet(&mut app, &[&one]);
        frames(&mut app, 10);

        type_char(&mut app, "i");
        assert!(inbox_open(&app), "`i` opens the inbox");
        let t = T::of(&mut app);
        let names = t.item_names();
        for (who, address) in [("before them, in her first folder", ALICE), ("after them, in her first folder", BOB), ("in her second folder", CAROL)] {
            assert!(names.iter().any(|n| n.contains(address)), "CM8: the fetch goes on: the contact {who} is in the inbox: {names:#?}\n{}", t.dump());
        }
        no_repair(&t, "the inbox's list");

        let nr = t.item_holding(NOT_RECOGNIZED).unwrap_or_else(|| panic!("« {NOT_RECOGNIZED} » holds the stranger's messages:\n{}", t.dump()));
        act(&mut app, nr, Action::Click);
        let t = T::of(&mut app);
        for subject in [S_DEEP_PLAIN, S_DEEP_ENCODED, S_HTML_CUT, S_ANCHOR_CUT] {
            assert!(t.item_holding(subject).is_some(), "CM8: « {subject} » keeps its place in the list:\n{}", t.dump());
        }

        for (subject, unsafe_to_read) in [(S_DEEP_PLAIN, true), (S_DEEP_ENCODED, true), (S_HTML_CUT, false), (S_ANCHOR_CUT, false)] {
            let t = T::of(&mut app);
            let line = t.item_holding(subject).unwrap_or_else(|| panic!("« {subject} »'s line:\n{}", t.dump()));
            act(&mut app, line, Action::Click);
            frames(&mut app, 20);
            let t = T::of(&mut app);
            assert!(t.says(subject), "CM8: « {subject} » opens, its subject shown (the process lives on):\n{}", t.dump());
            no_repair(&t, &format!("« {subject} » opened"));
            for mark in [DEEP_TEXT, DEEP_LINK_TEXT, DEEP_LINK_ADDRESS] {
                assert!(!t.says(mark), "CM8: « {subject} » opened shows {mark:?}, written past the depth bound:\n{}", t.dump());
                assert!(!t.links().iter().any(|l| l.contains(mark)), "CM8: a link written past the depth bound is in the tree: {:?}", t.links());
            }
            if unsafe_to_read {
                assert!(t.says(NOT_READ_SAFELY), "CM8: « {subject} » cannot be read safely: « {NOT_READ_SAFELY} » where its text would be:\n{}", t.dump());
            }
            press(&mut app, NamedKey::Backspace);
            frames(&mut app, 5);
        }
        let t = T::of(&mut app);
        assert!(t.item_holding(S_DEEP_ENCODED).is_some(), "back in the list, after every opening:\n{}", t.dump());
        done(app);
    }

    /// CM8, CM26, CM27: a fetch that fails inside the engine, for whatever reason, is said once in the
    /// inbox as a status that takes no focus and on its account's line in the form; her other account
    /// is fetched as before.
    pub(super) fn cm8_a_fetch_that_fails_inside_the_engine_is_said() {
        let mut app = unlocked("cm8-fetch-fault");
        let ca = Ca::root("C-COMMS CM8 Test Root", "C-COMMS CM8 Test Authority");
        let one = app.rt.block_on(ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)));
        let two = app.rt.block_on(ImapServer::start(HOST_TWO, ca.leaf_chain(HOST_TWO)));
        one.add_user(USER_ONE, PASSWORD);
        two.add_user(USER_TWO, PASSWORD);
        let v1 = vec![verified_by(PROVIDER_ONE, "good.test")];
        let v2 = vec![verified_by(PROVIDER_TWO, "good.test")];
        one.deliver(USER_ONE, "INBOX", &mail(&v1, "Alice <alice@good.test>", USER_ONE, "On the first account", ago_hours(5), "a1@good.test", &plain("Hi.")), ago_hours(5));
        write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE));
        write_account(&app, HOST_TWO, two.port(), USER_TWO, Some(PROVIDER_TWO));
        let asked = Asked::default();
        let (der, a) = (ca.der(), asked.clone());
        app.mail_gate_config = Arc::new(move || gate_config(der.clone(), &[HOST_ONE, HOST_TWO], a.clone()));
        app.mail_switch = true;
        app.install_mail_host();
        assert!(app.mail_host_installed(), "setup: mail is on, the host installed");
        quiet(&mut app, &[&one, &two]);
        let before = logouts(&one);
        app.fetch_mail();
        assert!(until(&mut app, 60, |_| logouts(&one) > before), "setup: a first fetch of both accounts, no fault yet");
        quiet(&mut app, &[&one, &two]);

        // The form, before.
        type_char(&mut app, "e");
        assert!(app.mail_account_form_open(), "setup: `e` opens the form");
        let form_before = T::of(&mut app).strings_of_dialog(EMAIL_ACCOUNTS);
        assert!(!form_before.is_empty(), "setup: the form is a dialog named « {EMAIL_ACCOUNTS} » (CM26)");
        press(&mut app, NamedKey::Escape);
        frames(&mut app, 5);

        // From now on the fetch of the second account faults inside, where its engine runs.
        app.mail_fetch_fault = Arc::new(|host: &str| {
            if host.eq_ignore_ascii_case(HOST_TWO) {
                panic!("a fault inside the fetch of {host}, for the test");
            }
        });
        app.install_mail_host();
        assert!(app.mail_host_installed(), "setup: the host installed again, with the fault");
        two.deliver(USER_TWO, "INBOX", &mail(&v2, "Dora <dora@good.test>", USER_TWO, "Never fetched", ago_hours(1), "d1@good.test", &plain("Hi.")), ago_hours(1));
        one.deliver(USER_ONE, "INBOX", &mail(&v1, "Carol <carol@good.test>", USER_ONE, "Fetched as before", ago_hours(1), "c1@good.test", &plain("Hi.")), ago_hours(1));

        type_char(&mut app, "i");
        assert!(inbox_open(&app), "`i` opens the inbox");
        let t = T::of(&mut app);
        let fetch = t.button(FETCH_MAIL).unwrap_or_else(|| panic!("« {FETCH_MAIL} »:\n{}", t.dump()));
        act(&mut app, fetch, Action::Focus);
        let focus_before = T::of(&mut app).up.focus;
        let mut ear = Ear::on(&mut app);
        let lo = logouts(&one);
        app.a11y_action(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: fetch, data: None });
        let end = Instant::now() + Duration::from_secs(60);
        while Instant::now() < end && logouts(&one) <= lo {
            ear.frame(&mut app);
            std::thread::sleep(Duration::from_millis(15));
        }
        for _ in 0..200 {
            ear.frame(&mut app);
            std::thread::sleep(Duration::from_millis(15));
        }
        let t = T::of(&mut app);
        assert!(t.item_names().iter().any(|n| n.contains(CAROL)), "CM8: her other account is fetched as before:\n{}", t.dump());
        assert!(!t.item_names().iter().any(|n| n.contains(DORA)), "setup: the faulty account brought nothing:\n{}", t.dump());
        let status: Vec<NodeId> = t
            .reachable()
            .into_iter()
            .filter(|id| t.role(*id) == AkRole::Status && (t.spoken(*id).contains(HOST_TWO) || t.spoken(*id).contains(USER_TWO)))
            .collect();
        assert_eq!(status.len(), 1, "CM8, CM27: a fetch that fails, whatever made it fail, is said once in the inbox as a status:\n{}", t.dump());
        let said = t.spoken(status[0]);
        assert_eq!(ear.heard(&said).len(), 1, "CM27: said once: {:#?}", ear.said);
        assert_eq!(t.up.focus, focus_before, "CM27: the status takes no focus:\n{}", t.dump());

        press(&mut app, NamedKey::Escape);
        type_char(&mut app, "e");
        let form_after = T::of(&mut app).strings_of_dialog(EMAIL_ACCOUNTS);
        let new: Vec<&String> = form_after.iter().filter(|s| s.contains(HOST_TWO) && !form_before.contains(s)).collect();
        assert!(!new.is_empty(), "CM8, CM26: the account's line in the form says its fetch failed: {form_after:#?}");
        done(app);
    }
}

// ======================================================================= the launches

#[test]
fn cm8_messages_built_to_break_the_readings_are_fetched_listed_and_opened() {
    let p = profile();
    launch(module(), "cm8_messages_built_to_break_the_readings_are_fetched_listed_and_opened", p.path());
}

#[test]
fn cm8_a_fetch_that_fails_inside_the_engine_is_said() {
    let p = profile();
    launch(module(), "cm8_a_fetch_that_fails_inside_the_engine_is_said", p.path());
}

/// One launch, run by its parent test in a child process on a profile of its own.
#[test]
#[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    match scenario.as_str() {
        "cm8_messages_built_to_break_the_readings_are_fetched_listed_and_opened" => {
            scenarios::cm8_messages_built_to_break_the_readings_are_fetched_listed_and_opened()
        }
        "cm8_a_fetch_that_fails_inside_the_engine_is_said" => scenarios::cm8_a_fetch_that_fails_inside_the_engine_is_said(),
        other => panic!("unknown scenario {other}"),
    }
}
