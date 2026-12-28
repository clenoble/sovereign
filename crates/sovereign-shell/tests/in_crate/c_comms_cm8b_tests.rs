//! **CM8b in the native shell: what the inbox and the form say when a server's mail meets a bound**
//! (spec ch. 13, C-COMMS, CM8b at v2.0.269, brought to v2.0.270, with CM26 and CM27). Behaviours on a real, headless `App`,
//! read and pressed through the accessibility tree and its actions, as she reaches them. Nothing
//! drives or captures the desktop. The bounds themselves are held in the engine
//! (`crates/sovereign-comms/tests/mail_sync_bound/`, and the engine's report in
//! `tests/mail_sync_bound_reports/`).
//!
//! **Where this file lives, and how it is built.** The shell is a binary: its tests that reach the
//! tree are compiled inside it, as modules of `app`. This file's author was asked to touch nothing
//! under `src/`, so it lives here, in a folder Cargo does not take for a test target (no `main.rs`),
//! and a module line in `crates/sovereign-shell/src/app.rs`, beside the other inbox tests', compiles
//! it (`#[path = "../tests/in_crate/c_comms_cm8b_tests.rs"] mod c_comms_cm8b_tests;`). It needs no
//! new seam of the shell: the shell's tests build against the code as it is, and these fail until the
//! code is written.
//!
//! CM8b, the sentences it gives the shell:
//! - « A bound reached ends the fetch, said as a fetch that fails (CM8), on the account's line and
//!   once in the inbox, in CM26's words for any other failure, « This account could not be fetched. »,
//!   never as a crash or a hang. » (v2.0.270)
//! - « While a folder has more waiting, the inbox says it once, after the fetch: « More mail is
//!   waiting on the server. It comes with the next fetch. » »
//! - « A folder whose name is longer than 1,024 bytes is not fetched, and a listing is read no further
//!   than its 10,000th name. When any of these leaves a folder out, the account's line in the form
//!   says it: « Some folders were not fetched: too many, or a name too long. » » (v2.0.270; spam and
//!   trash, not fetched, do not count among the 200)
//! - « Past 100, the entry says « Messages too large, more than 100 », and the lines shown are the
//!   100 kept. »
//! - « What the inbox and the form say is in the tree, not heard. »
//!
//! **Each test is one launch of this binary in a child process, on a temporary profile of its own**
//! (`SOVEREIGN_DATA_DIR`), as the other inbox tests run. The fixture is theirs: a real fetch from the
//! mail engine's recording IMAP server on loopback, behind the persona's gate; its helpers are copied
//! from `c_comms_cm8_hostile_tests.rs` and `c_comms_too_large_tests.rs`, so those files stay as their
//! authors left them. The server's new abilities (a size it lies about, many messages delivered at
//! once, interference with its answers) are in its own file, `sovereign-comms`'s
//! `tests/mail_engine/imap_server.rs`, which the shell already reads by path.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - **« The inbox says it once, after the fetch »**: after one fetch in which two folders each have
//!   more waiting (1,001 new each), the tree holds exactly one status whose name holds the sentence,
//!   and the sentence is heard once (a status, as the inbox's other sentences under « Fetch mail »,
//!   CM27). After the next fetch, which brings the rest, it is no longer in the tree.
//! - **« The account's line in the form says it »**: the dialog « Email accounts » holds the sentence
//!   after a fetch that left a folder out (a name of 1,025 bytes; 300 folders; a listing of 10,001
//!   names), and does not after a fetch that left none out, nor before any fetch. Which node of the
//!   line carries it is not read.
//! - **« Past 100, the entry says « Messages too large, more than 100 » »**: the list's entry is named
//!   exactly that; opened, it shows exactly 100 lines that start as a message too large's line
//!   (« A message too large to fetch: »). Their order is not read.
//! - **« Said as a fetch that fails »**: as CM8's hostile tests read it, once in the inbox as a status
//!   naming the account (its server or its address) that takes no focus, and a new string naming the
//!   account's server in the form; her other account fetched as before. **Its words** are CM26's for
//!   any other failure, « This account could not be fetched. », as v2.0.270 names them.
//! - **« Never as a crash or a hang »**: the launch passes in its child process, the fetch ends within
//!   its bound, and the tree still answers after it.
//!
//! **The seams:** none new in the shell. `App::fetch_mail`, `App::mail_gate_config`,
//! `App::install_mail_host`, `App::mail_host_installed`, `App::mail_account_form_open` as the inbox
//! tests named them. The engine's own report (`MailStore::last_fetch`, `too_large_past_kept`) is the
//! engine's seam, read by the host, not by these tests.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

#![allow(dead_code)]

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use accesskit::{Action, ActionRequest, Live, NodeId, Role as AkRole, TreeId, TreeUpdate};
use accesskit_consumer::{common_filter, FilterResult, Node as CNode, Tree, TreeChangeHandler};
use chrono::{DateTime, Utc};
use sovereign_ai::docs_host::testing;
use sovereign_comms::gate::{ConsentStore, GateConfig, PinnedProvider, Resolver, Roots, Server, Timeouts};
use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailCredentials, PasswordChoice, MAX_MESSAGE_SIZE};
use sovereign_comms::EmailAccountConfig;
use sovereign_core::auth::PersonaKind;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::GraphDB;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::first_run_tests::{is_button, launch, profile, shut_runtime, CHILD_VAR, H, W};
use super::App;
use crate::gate_support::{Ca, LOOPBACK};
use crate::imap_server::{ImapServer, Interfere};

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= the contract's words

/// CM8b: what the inbox says while a folder has more waiting.
const MORE_WAITING: &str = "More mail is waiting on the server. It comes with the next fetch.";
/// CM8b: what the account's line in the form says when a folder was left out.
const FOLDERS_LEFT_OUT: &str = "Some folders were not fetched: too many, or a name too long.";
/// CM8b: the entry of « Messages too large » past 100.
const MORE_THAN_100: &str = "Messages too large, more than 100";
/// CM27: how a message too large's line starts.
const LINE_START: &str = "A message too large to fetch: ";
/// CM26: the words for a failure that is none of the causes it lists.
const COULD_NOT_FETCH: &str = "This account could not be fetched.";

const FETCH_MAIL: &str = "Fetch mail";
const EMAIL_ACCOUNTS: &str = "Email accounts";
const BACK: &str = "Back";

// ======================================================================= the fixture's mail

const HOST_ONE: &str = "imap.one.test";
const HOST_TWO: &str = "imap.two.test";
const USER_ONE: &str = "person@one.test";
const USER_TWO: &str = "person@two.test";
const PROVIDER_ONE: &str = "mx.one.test";
const PROVIDER_TWO: &str = "mx.two.test";
const PASSWORD: &str = "app-password-for-the-cm8b-tests";

/// The bounds CM8b names.
const NEW_PER_FETCH: usize = 1_000;
const NAME_BOUND: usize = 1_024;
const LINE_BOUND: u64 = 4 * 1024 * 1024;
const TOO_LARGE_LINES: usize = 100;

fn ago_hours(h: i64) -> DateTime<Utc> {
    Utc::now() - chrono::Duration::hours(h)
}

fn verified_by(provider: &str, domain: &str) -> String {
    format!("Authentication-Results: {provider};\r\n\tdkim=pass header.d={domain} header.s=s1;\r\n\tdmarc=pass (p=REJECT) header.from={domain}")
}

fn mail(above: &[String], from: &str, to: &str, subject: &str, date: DateTime<Utc>, id: &str, body: &str) -> Vec<u8> {
    let mut out = String::new();
    for l in above {
        out.push_str(l);
        out.push_str("\r\n");
    }
    out.push_str(&format!("From: {from}\r\nTo: {to}\r\nSubject: {subject}\r\nDate: {}\r\nMessage-ID: <{id}>\r\nMIME-Version: 1.0\r\n", date.to_rfc2822()));
    out.push_str("Content-Type: text/plain; charset=UTF-8\r\n\r\n");
    out.push_str(body);
    out.push_str("\r\n");
    out.into_bytes()
}

/// `n` small mails from one verified sender (Alice), each its own message, into `folder`.
fn deliver_many(server: &ImapServer, user: &str, provider: &str, folder: &str, tag: &str, n: usize) {
    let v = vec![verified_by(provider, "good.test")];
    let mails = (0..n)
        .map(|i| {
            let d = ago_hours(2) - chrono::Duration::seconds(i as i64);
            (mail(&v, "Alice <alice@good.test>", user, &format!("{tag} {i}"), d, &format!("{}-{i}@good.test", tag.replace(' ', "-")), "Hello."), d, None)
        })
        .collect();
    server.deliver_many(user, folder, mails);
}

// ======================================================================= the gate, the servers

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

fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.build_scene(W, H);
    }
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

/// What tells a fetch of a server ended: a `LOGOUT` received, or a connection ended.
fn ends(server: &ImapServer) -> usize {
    logouts(server) + server.ended_connections().len()
}

/// Frames until no server received a `LOGOUT` nor ended a connection for two seconds (at most a
/// minute).
fn quiet(app: &mut App, servers: &[&ImapServer]) {
    let end = Instant::now() + Duration::from_secs(60);
    let count = |s: &[&ImapServer]| s.iter().map(|x| ends(x)).sum::<usize>();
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

/// Mail on, the host installed with the test's gate for `hosts`.
fn mail_on(app: &mut App, ca: &Ca, hosts: &[&'static str]) {
    let asked = Asked::default();
    let der = ca.der();
    let hosts: Vec<&'static str> = hosts.to_vec();
    app.mail_gate_config = Arc::new(move || gate_config(der.clone(), &hosts, asked.clone()));
    app.mail_switch = true;
    app.install_mail_host();
    assert!(app.mail_host_installed(), "setup: mail is on, the persona's mail host is installed");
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
    fn strings_under(&self, from: NodeId) -> Vec<String> {
        let mut v = Vec::new();
        for i in self.under(from) {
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
        self.strings_under(self.root())
    }
    /// The strings of the dialog named `name` (CM26: the form is a dialog named « Email accounts »).
    fn strings_of_dialog(&self, name: &str) -> Vec<String> {
        match self.reachable().into_iter().find(|id| matches!(self.role(*id), AkRole::Dialog | AkRole::AlertDialog) && self.spoken(*id) == name) {
            Some(d) => self.strings_under(d),
            None => Vec::new(),
        }
    }
    fn says(&self, text: &str) -> bool {
        self.strings().iter().any(|s| s.contains(text))
    }
    /// The statuses whose spoken name holds `text`.
    fn statuses_saying(&self, text: &str) -> Vec<NodeId> {
        self.reachable().into_iter().filter(|id| self.role(*id) == AkRole::Status && self.spoken(*id).contains(text)).collect()
    }
    fn items(&self) -> Vec<NodeId> {
        self.reachable().into_iter().filter(|id| self.role(*id) == AkRole::ListItem).collect()
    }
    fn item_names(&self) -> Vec<String> {
        self.items().into_iter().map(|id| self.spoken(id)).collect()
    }
    fn button(&self, name: &str) -> Option<NodeId> {
        self.reachable().into_iter().find(|id| is_button(self.role(*id)) && self.spoken(*id) == name)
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

/// Opens the inbox when it is not, presses « Fetch mail » by a screen reader's Click with an ear on
/// the tree, and listens until every server in `servers` has received a `LOGOUT` or ended a
/// connection more than before, then three seconds more. Returns the ear.
fn fetch_from_the_inbox(app: &mut App, servers: &[&ImapServer], secs: u64) -> Ear {
    if !inbox_open(app) {
        type_char(app, "i");
        assert!(inbox_open(app), "`i` opens the inbox");
    }
    let t = T::of(app);
    let fetch = t.button(FETCH_MAIL).unwrap_or_else(|| panic!("« {FETCH_MAIL} »:\n{}", t.dump()));
    act(app, fetch, Action::Focus);
    let mut ear = Ear::on(app);
    let before: Vec<usize> = servers.iter().map(|s| ends(s)).collect();
    app.a11y_action(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: fetch, data: None });
    let end = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < end && servers.iter().zip(&before).any(|(s, b)| ends(s) <= *b) {
        ear.frame(app);
        std::thread::sleep(Duration::from_millis(15));
    }
    assert!(servers.iter().zip(&before).all(|(s, b)| ends(s) > *b), "CM8b: the fetch ends, never as a hang; it did not end within {secs} s");
    for _ in 0..200 {
        ear.frame(app);
        std::thread::sleep(Duration::from_millis(15));
    }
    ear
}

/// The form's strings: the form opened by `e` (after Escape closes what is open) and closed again.
fn form_strings(app: &mut App) -> Vec<String> {
    press(app, NamedKey::Escape);
    frames(app, 3);
    type_char(app, "e");
    assert!(app.mail_account_form_open(), "`e` opens the account form");
    let s = T::of(app).strings_of_dialog(EMAIL_ACCOUNTS);
    assert!(!s.is_empty(), "the form is a dialog named « {EMAIL_ACCOUNTS} » (CM26)");
    press(app, NamedKey::Escape);
    frames(app, 3);
    s
}

/// The test authority and a recording server for `host`, with her account on it.
fn server(app: &App, ca: &Ca, host: &str, user: &str) -> ImapServer {
    let s = app.rt.block_on(ImapServer::start(host, ca.leaf_chain(host)));
    s.add_user(user, PASSWORD);
    s
}

// ======================================================================= the scenarios

mod scenarios {
    use super::*;

    /// CM8b: two folders each with more waiting; the inbox says it once, after the fetch; the next
    /// fetch brings the rest and it is no longer said. No folder left out: the form says nothing of it.
    pub(super) fn cm8b_more_mail_waiting_is_said_once_in_the_inbox_after_the_fetch() {
        let mut app = unlocked("cm8b-more-waiting");
        let ca = Ca::root("C-COMMS CM8b Test Root", "C-COMMS CM8b Test Authority");
        let one = server(&app, &ca, HOST_ONE, USER_ONE);
        write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE));
        mail_on(&mut app, &ca, &[HOST_ONE]);
        quiet(&mut app, &[&one]);
        deliver_many(&one, USER_ONE, PROVIDER_ONE, "INBOX", "Waiting in the inbox", NEW_PER_FETCH + 1);
        deliver_many(&one, USER_ONE, PROVIDER_ONE, "Archive", "Waiting in the archive", NEW_PER_FETCH + 1);

        let ear = fetch_from_the_inbox(&mut app, &[&one], 900);
        let t = T::of(&mut app);
        let said = t.statuses_saying(MORE_WAITING);
        assert_eq!(said.len(), 1, "CM8b: while a folder has more waiting, the inbox says it once, after the fetch, as a status:\n{}", t.dump());
        assert_eq!(ear.heard(MORE_WAITING).len(), 1, "CM8b: said once: {:#?}", ear.said);
        let form = form_strings(&mut app);
        assert!(!form.iter().any(|s| s.contains(FOLDERS_LEFT_OUT)), "CM8b: no folder was left out; the form says one was: {form:#?}");

        quiet(&mut app, &[&one]);
        let _ear = fetch_from_the_inbox(&mut app, &[&one], 300);
        let t = T::of(&mut app);
        assert!(
            t.statuses_saying(MORE_WAITING).is_empty() && !t.says(MORE_WAITING),
            "CM8b: the fetch that brought the rest leaves nothing waiting, and says nothing of it:\n{}",
            t.dump()
        );
        done(app);
    }

    /// CM8b: a folder named with 1,025 bytes is left out, and the account's line in the form says it.
    pub(super) fn cm8b_a_folder_left_out_for_its_name_is_said_in_the_form() {
        let mut app = unlocked("cm8b-name-left-out");
        let ca = Ca::root("C-COMMS CM8b Test Root", "C-COMMS CM8b Test Authority");
        let one = server(&app, &ca, HOST_ONE, USER_ONE);
        let long = "L".repeat(NAME_BOUND + 1);
        one.add_mailbox(USER_ONE, &long, None, 4_001);
        deliver_many(&one, USER_ONE, PROVIDER_ONE, &long, "In the long name", 1);
        deliver_many(&one, USER_ONE, PROVIDER_ONE, "INBOX", "In the inbox", 1);
        write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE));
        mail_on(&mut app, &ca, &[HOST_ONE]);
        quiet(&mut app, &[&one]);

        let before = form_strings(&mut app);
        assert!(!before.iter().any(|s| s.contains(FOLDERS_LEFT_OUT)), "setup: before the fetch, the form does not say a folder was left out: {before:#?}");
        let _ear = fetch_from_the_inbox(&mut app, &[&one], 120);
        let after = form_strings(&mut app);
        assert!(
            after.iter().any(|s| s.contains(FOLDERS_LEFT_OUT)),
            "CM8b: a folder whose name is longer than 1,024 bytes is not fetched, and the account's line in the form says it: {after:#?}"
        );
        done(app);
    }

    /// CM8b: 300 folders, the inbox listed last, 200 fetched; the account's line in the form says the
    /// rest were not.
    pub(super) fn cm8b_too_many_folders_are_said_in_the_form() {
        let mut app = unlocked("cm8b-too-many");
        let ca = Ca::root("C-COMMS CM8b Test Root", "C-COMMS CM8b Test Authority");
        let one = server(&app, &ca, HOST_ONE, USER_ONE);
        // Her spam and trash stay: not fetched, not counted among the 200 (v2.0.270).
        for f in ["Sent", "Archive"] {
            one.remove_mailbox(USER_ONE, f);
        }
        for i in 1..300 {
            one.add_mailbox(USER_ONE, &format!("Folder {i:03}"), None, 3_000 + i as u32);
        }
        one.list_last(USER_ONE, "INBOX");
        deliver_many(&one, USER_ONE, PROVIDER_ONE, "INBOX", "In the inbox listed last", 1);
        write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE));
        mail_on(&mut app, &ca, &[HOST_ONE]);
        quiet(&mut app, &[&one]);

        let _ear = fetch_from_the_inbox(&mut app, &[&one], 300);
        let t = T::of(&mut app);
        assert!(t.item_names().iter().any(|n| n.contains("alice@good.test")), "CM8b: the inbox, listed last, is still fetched:\n{}", t.dump());
        let after = form_strings(&mut app);
        assert!(after.iter().any(|s| s.contains(FOLDERS_LEFT_OUT)), "CM8b: past 200 folders the rest are not fetched, and the account's line in the form says it: {after:#?}");
        done(app);
    }

    /// CM8b (v2.0.270): a listing of 10,001 names read to its 10,000th; the account's line in the form
    /// says the rest were not fetched. The names before the last two are folders marked as trash, not
    /// fetched (CM5); « Within » is listed 10,000th, « Beyond » 10,001st.
    pub(super) fn cm8b_a_listing_past_its_10000th_name_is_said_in_the_form() {
        let mut app = unlocked("cm8b-10001");
        let ca = Ca::root("C-COMMS CM8b Test Root", "C-COMMS CM8b Test Authority");
        let one = server(&app, &ca, HOST_ONE, USER_ONE);
        for f in ["Sent", "Archive", "Junk", "Trash"] {
            one.remove_mailbox(USER_ONE, f);
        }
        for i in 0..9_998 {
            one.add_mailbox(USER_ONE, &format!("Bin {i:05}"), Some("\\Trash"), 6_000 + i as u32);
        }
        one.add_mailbox(USER_ONE, "Within", None, 20_000);
        one.add_mailbox(USER_ONE, "Beyond", None, 20_001);
        assert_eq!(one.mailbox_names(USER_ONE).len(), 10_001, "setup: a listing of 10,001 names");
        deliver_many(&one, USER_ONE, PROVIDER_ONE, "Within", "Listed ten thousandth", 1);
        write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE));
        mail_on(&mut app, &ca, &[HOST_ONE]);
        quiet(&mut app, &[&one]);

        let _ear = fetch_from_the_inbox(&mut app, &[&one], 300);
        let after = form_strings(&mut app);
        assert!(
            after.iter().any(|s| s.contains(FOLDERS_LEFT_OUT)),
            "CM8b: a listing is read no further than its 10,000th name, and the account's line in the form says the rest: {after:#?}"
        );
        done(app);
    }

    /// CM8b: 150 messages too large; the entry says « more than 100 » and shows the 100 kept.
    pub(super) fn cm8b_past_100_messages_too_large_the_entry_says_more_than_100_and_shows_100() {
        let mut app = unlocked("cm8b-more-than-100");
        let ca = Ca::root("C-COMMS CM8b Test Root", "C-COMMS CM8b Test Authority");
        let one = server(&app, &ca, HOST_ONE, USER_ONE);
        deliver_many(&one, USER_ONE, PROVIDER_ONE, "INBOX", "A verified one", 1);
        let v = vec![verified_by(PROVIDER_ONE, "good.test")];
        let mails = (0..150)
            .map(|i| {
                let d = ago_hours(3) - chrono::Duration::minutes(i as i64);
                let raw = mail(&v, "Huge <huge@good.test>", USER_ONE, &format!("Huge {i}"), d, &format!("huge-{i}@good.test"), "");
                (raw, d, Some(MAX_MESSAGE_SIZE + 1 + 1_000_000 * i as u64))
            })
            .collect();
        one.deliver_many(USER_ONE, "INBOX", mails);
        write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE));
        mail_on(&mut app, &ca, &[HOST_ONE]);
        quiet(&mut app, &[&one]);
        let _ear = fetch_from_the_inbox(&mut app, &[&one], 120);

        let t = T::of(&mut app);
        let Some(entry) = t.items().into_iter().find(|id| t.spoken(*id) == MORE_THAN_100) else {
            panic!("CM8b: past 100, the entry says « {MORE_THAN_100} »:\n{}", t.dump());
        };
        act(&mut app, entry, Action::Click);
        let t = T::of(&mut app);
        assert!(t.button(BACK).is_some(), "CM27: the entry opens, as any entry of the list:\n{}", t.dump());
        let lines: Vec<String> = t.item_names().into_iter().filter(|n| n.starts_with(LINE_START)).collect();
        assert_eq!(lines.len(), TOO_LARGE_LINES, "CM8b: the lines shown are the 100 kept:\n{}", t.dump());
        done(app);
    }

    /// CM8b: a bound reached (a line past 4 MiB in a server's answer) ends that account's fetch, said
    /// as a fetch that fails, once in the inbox and on its line in the form; her other account is
    /// fetched as before; nothing crashes or hangs.
    pub(super) fn cm8b_a_bound_reached_is_said_as_a_fetch_that_fails() {
        let mut app = unlocked("cm8b-bound-said");
        let ca = Ca::root("C-COMMS CM8b Test Root", "C-COMMS CM8b Test Authority");
        let one = server(&app, &ca, HOST_ONE, USER_ONE);
        let two = server(&app, &ca, HOST_TWO, USER_TWO);
        write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE));
        write_account(&app, HOST_TWO, two.port(), USER_TWO, Some(PROVIDER_TWO));
        mail_on(&mut app, &ca, &[HOST_ONE, HOST_TWO]);
        quiet(&mut app, &[&one, &two]);
        let form_before = form_strings(&mut app);

        let v1 = vec![verified_by(PROVIDER_ONE, "good.test")];
        let v2 = vec![verified_by(PROVIDER_TWO, "good.test")];
        one.deliver(USER_ONE, "INBOX", &mail(&v1, "Carol <carol@good.test>", USER_ONE, "Fetched as before", ago_hours(1), "c1@good.test", "Hi."), ago_hours(1));
        two.deliver(USER_TWO, "INBOX", &mail(&v2, "Dora <dora@good.test>", USER_TWO, "Never fetched", ago_hours(1), "d1@good.test", "Hi."), ago_hours(1));
        // Her second server answers the first mailbox opened with a line past 4 MiB first.
        let mut poison = Some(Interfere::Before({
            let mut v = b"* OK ".to_vec();
            v.resize(LINE_BOUND as usize + 2, b'x');
            v.extend_from_slice(b"\r\n");
            v
        }));
        two.interfere(move |c, _| if c.name == "EXAMINE" || c.name == "SELECT" { poison.take() } else { None });

        type_char(&mut app, "i");
        assert!(inbox_open(&app), "`i` opens the inbox");
        let t = T::of(&mut app);
        let fetch = t.button(FETCH_MAIL).unwrap_or_else(|| panic!("« {FETCH_MAIL} »:\n{}", t.dump()));
        act(&mut app, fetch, Action::Focus);
        let focus_before = T::of(&mut app).up.focus;
        let mut ear = fetch_from_the_inbox(&mut app, &[&one, &two], 120);
        assert_eq!(two.interferences().len(), 1, "setup: her second server answered with a line past 4 MiB");

        // A server's ended connection can be an earlier session of the same fetch (the account's
        // connection test ends before its sync begins), so the wait above may end before this
        // account's fetch does. Wait for the outcome itself: the status that names this account,
        // bounded, so that a hang still fails.
        let naming_two = |t: &T| -> Vec<NodeId> {
            t.reachable()
                .into_iter()
                .filter(|id| t.role(*id) == AkRole::Status && (t.spoken(*id).contains(HOST_TWO) || t.spoken(*id).contains(USER_TWO)))
                .collect()
        };
        let end = Instant::now() + Duration::from_secs(120);
        while Instant::now() < end && naming_two(&T::of(&mut app)).is_empty() {
            ear.frame(&mut app);
            std::thread::sleep(Duration::from_millis(15));
        }
        for _ in 0..20 {
            ear.frame(&mut app);
            std::thread::sleep(Duration::from_millis(15));
        }

        let t = T::of(&mut app);
        assert!(t.item_names().iter().any(|n| n.contains("carol@good.test")), "CM8b: her other account is fetched as before:\n{}", t.dump());
        assert!(!t.item_names().iter().any(|n| n.contains("dora@good.test")), "CM8b: the fetch past a bound brought nothing of that account:\n{}", t.dump());
        let status: Vec<NodeId> = naming_two(&t);
        assert_eq!(status.len(), 1, "CM8b: a bound reached ends the fetch, said once in the inbox as a status:\n{}", t.dump());
        let said = t.spoken(status[0]);
        assert!(said.contains(COULD_NOT_FETCH), "CM8b, CM26: said as a fetch that fails, in CM26's words for another failure (« {COULD_NOT_FETCH} »): {said:?}");
        assert_eq!(ear.heard(&said).len(), 1, "CM8b: said once: {:#?}", ear.said);
        assert_eq!(t.up.focus, focus_before, "CM27: the status takes no focus:\n{}", t.dump());

        let form_after = form_strings(&mut app);
        let new: Vec<&String> = form_after.iter().filter(|s| s.contains(HOST_TWO) && !form_before.contains(s)).collect();
        assert!(!new.is_empty(), "CM8b, CM26: the account's line in the form says its fetch failed: {form_after:#?}");
        assert!(form_after.iter().any(|s| s.contains(COULD_NOT_FETCH)), "CM26: the line gives its reason, « {COULD_NOT_FETCH} »: {form_after:#?}");
        let t = T::of(&mut app);
        assert!(!t.reachable().is_empty(), "the shell lives on, its tree answers");
        done(app);
    }
}

// ======================================================================= the launches

#[test]
fn cm8b_more_mail_waiting_is_said_once_in_the_inbox_after_the_fetch() {
    let p = profile();
    launch(module(), "cm8b_more_mail_waiting_is_said_once_in_the_inbox_after_the_fetch", p.path());
}

#[test]
fn cm8b_a_folder_left_out_for_its_name_is_said_in_the_form() {
    let p = profile();
    launch(module(), "cm8b_a_folder_left_out_for_its_name_is_said_in_the_form", p.path());
}

#[test]
fn cm8b_too_many_folders_are_said_in_the_form() {
    let p = profile();
    launch(module(), "cm8b_too_many_folders_are_said_in_the_form", p.path());
}

#[test]
fn cm8b_a_listing_past_its_10000th_name_is_said_in_the_form() {
    let p = profile();
    launch(module(), "cm8b_a_listing_past_its_10000th_name_is_said_in_the_form", p.path());
}

#[test]
fn cm8b_past_100_messages_too_large_the_entry_says_more_than_100_and_shows_100() {
    let p = profile();
    launch(module(), "cm8b_past_100_messages_too_large_the_entry_says_more_than_100_and_shows_100", p.path());
}

#[test]
fn cm8b_a_bound_reached_is_said_as_a_fetch_that_fails() {
    let p = profile();
    launch(module(), "cm8b_a_bound_reached_is_said_as_a_fetch_that_fails", p.path());
}

/// One launch, run by its parent test in a child process on a profile of its own.
#[test]
#[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    match scenario.as_str() {
        "cm8b_more_mail_waiting_is_said_once_in_the_inbox_after_the_fetch" => scenarios::cm8b_more_mail_waiting_is_said_once_in_the_inbox_after_the_fetch(),
        "cm8b_a_folder_left_out_for_its_name_is_said_in_the_form" => scenarios::cm8b_a_folder_left_out_for_its_name_is_said_in_the_form(),
        "cm8b_too_many_folders_are_said_in_the_form" => scenarios::cm8b_too_many_folders_are_said_in_the_form(),
        "cm8b_a_listing_past_its_10000th_name_is_said_in_the_form" => scenarios::cm8b_a_listing_past_its_10000th_name_is_said_in_the_form(),
        "cm8b_past_100_messages_too_large_the_entry_says_more_than_100_and_shows_100" => {
            scenarios::cm8b_past_100_messages_too_large_the_entry_says_more_than_100_and_shows_100()
        }
        "cm8b_a_bound_reached_is_said_as_a_fetch_that_fails" => scenarios::cm8b_a_bound_reached_is_said_as_a_fetch_that_fails(),
        other => panic!("unknown scenario {other}"),
    }
}
