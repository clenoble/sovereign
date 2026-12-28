//! **CM31 — A fetch under way is shown, and said** (spec ch. 13, *Email, read-only — contract (C-COMMS)*, spec
//! v2.0.290), the desktop shell's part. Decided by the project owner (2026-12-03, among mail's cosmetic points).
//!
//! The contract's words held here:
//! - « from « Fetch mail » pressed, or the fetch at the unlock, until every account's fetch has ended (brought its
//!   mail, failed, or stopped), the inbox draws beside « Fetch mail » the word « Fetching » and three dots that come
//!   one after the other. A second press while one is under way starts nothing more. »
//! - « the dots move at most twice a second, and do not move at all when the system asks for less motion [...], the
//!   word and the three dots then drawn still. Whether the dots stop by themselves after five seconds, the word
//!   staying (WCAG 2.2.2, moving content that lasts), is the project owner's to decide; until then they move while the
//!   fetch lasts. »
//! - « For a screen reader: a status « Fetching mail. », said once when the fetch starts, taking no focus (as CM19's
//!   notices); « Fetch mail » stays a button, marked busy while the fetch lasts. At the end, what the fetch says is
//!   said as before (CM19, CM27); a fetch that ends with nothing to say says « Mail fetched. » once, so that the end
//!   is heard too. »
//! - Its tests line: « through the tree and the drawing, with the recording server: from the press to the end, the
//!   word and the dots drawn and the status in the tree, said once; a second press opening no second connection per
//!   account; the sign gone at the end, and « Mail fetched. » once when nothing else is said; with less motion asked
//!   through a seam, the dots drawn the same on every frame; the unlock's fetch showing it as well. What a screen
//!   reader says of it is in the tree, not heard. »
//!
//! **The five seconds, decided by the project owner (2026-12-11):** the dots stop five seconds after the press, and
//! « Fetching » stays, with « Fetch mail » busy, until the fetch ends. That is held by one test of its own,
//! `cm31_the_dots_stop_five_seconds_after_the_press_the_word_and_the_busy_button_staying`; until it was decided the
//! same test held the contract's earlier line (the dots move while the fetch lasts). Read here: « stop » means
//! drawn, and drawn the same on every frame; which dots stay lit is not held. The words are one constant each at the
//! head of this file, so that a change is one line.
//!
//! **Each guarantee and the tests that hold it:**
//! - the word and the dots drawn from the press until every account's fetch has ended, the button busy, the status
//!   in the tree, said once and taking no focus; the sign gone at the end; « Mail fetched. » once at the end of a
//!   fetch with nothing else to say:
//!   `cm31_from_the_press_to_the_end_the_sign_is_drawn_the_button_busy_and_fetching_mail_said_once`;
//! - a second press starts nothing more: `cm31_a_second_press_while_a_fetch_is_under_way_opens_no_second_session`;
//! - the dots move, at most twice a second: `cm31_the_dots_move_while_the_fetch_lasts_at_most_twice_a_second`;
//! - still when the system asks for less motion: `cm31_with_less_motion_asked_the_dots_are_drawn_the_same_on_every_frame`;
//! - the unlock's fetch shows it: `cm31_the_unlocks_fetch_shows_the_sign_as_well`;
//! - the dots stop five seconds after the press, the word and the busy button staying (the project owner,
//!   2026-12-11): `cm31_the_dots_stop_five_seconds_after_the_press_the_word_and_the_busy_button_staying`;
//! - « what the fetch says is said as before », read as « Mail fetched. » not added when the fetch says something:
//!   `cm31_a_fetch_that_brings_mail_says_it_as_before_and_not_mail_fetched`.
//!
//! **How**: behaviours on a real, headless `App` whose mail is fetched from the mail engine's recording IMAP server
//! on loopback, behind the persona's gate, as `c_comms_cm27_layout_tests.rs` fetches it (its fixture is copied here,
//! reduced); pressed through the accessibility tree and its actions, the keys and the pointer (`App::handle_click` at
//! a node's bounds, as `cm29_mail_files_tests.rs` clicks); what is drawn read in the record of drawn text
//! (`text::take_drawn`); what a screen reader hears, by the Windows adapter's rule, as `cm29_mail_files_tests.rs`
//! hears. Each test is one launch of this binary in a child process, on a temporary profile of its own
//! (`SOVEREIGN_DATA_DIR`). Nothing drives or captures the desktop.
//!
//! **A fetch that lasts** is made with what the recording server already offers (`ImapServer::interfere`): its hook
//! holds the first `LOGIN` that arrives after it is armed until the test releases it (at most `HOLD_MOST`), then
//! answers it honestly. No seam is needed for it. The hook runs on one of the runtime's workers, which it holds while
//! it waits; the app's runtime is multi-threaded.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not edit it):
//! - **« The word « Fetching » drawn beside « Fetch mail » »**: a text drawn in the inbox's window that reads
//!   « Fetching », alone or followed only by dots, spaces or an ellipsis (`…`), whose rectangle meets « Fetch mail »'s
//!   row (their vertical spans overlap) and does not overlap it horizontally. It is not drawn before the press nor
//!   after the end.
//! - **« Three dots »** are read through a seam (below), since they may be drawn as shapes, which the record of drawn
//!   text does not see: each frame, the three dots' opacities as drawn. **« They move »**: the three opacities differ
//!   from one frame to the next. **« At most twice a second »**: two changes seen are at least 500 ms apart, less the
//!   longest gap between two frames of the test (a change is seen at the first frame after it). **« They move while
//!   the fetch lasts »**: over three seconds of a fetch held open, they change at least once. **« Drawn still »**:
//!   with less motion asked, the three opacities are the same at every frame, and each is above zero (the three dots
//!   drawn).
//! - **« Until every account's fetch has ended »**: at every frame before the server has recorded the fetch's
//!   `LOGOUT`, the sign is drawn and the button busy; after it, the sign goes within 60 seconds and stays gone (the
//!   word not drawn, the seam's `None`, the button not busy) over the frames that follow.
//! - **« A status « Fetching mail. », said once when the fetch starts, taking no focus »**: a node of role `Status`
//!   with a live setting other than off, named « Fetching mail. », is in the tree at some frame between the press and
//!   the end; over all the frames from the press to after the end, it is heard once by the Windows adapter's rule;
//!   and at no frame is the tree's focus on a node of role `Status` or on one named « Fetching mail. ».
//! - **« « Fetch mail » stays a button, marked busy »**: the button named « Fetch mail » carries accesskit's busy
//!   flag (`Node::is_busy`) at every frame from the press until the server's `LOGOUT`, and not before the press nor
//!   after the end.
//! - **« « Mail fetched. » once »**: over the frames from the press to after the end, a status « Mail fetched. »
//!   is heard once, and not before the server's `LOGOUT`. The fetch of that test brings nothing new (the fixture's
//!   one message was fetched at setup).
//! - **« What the fetch says is said as before »** is read as: a fetch that brings a new message says CM19's notice
//!   (some status other than « Fetching mail. » is heard), and « Mail fetched. » is not heard. If the contract means
//!   that « Mail fetched. » may be said there too, that one test goes, alone.
//! - **« A second press starts nothing more »**: while the first fetch is held at its `LOGIN`, « Fetch mail » is
//!   pressed again by the pointer (a click at the button's bounds) and by Enter (the focus on it); once all is quiet,
//!   the server has received as many `LOGIN`s since the first press as one fetch of the same account sends (counted
//!   at the fixture's own fetch): one fetch's sessions, not two.
//! - **« The fetch at the unlock »** is what the login does (`app.rs`, after the password is checked):
//!   `App::install_mail_host` then `App::fetch_mail`. Mail is closed before (the switch off, the host closed), as
//!   `cm29_mail_files_tests.rs` closes it; the inbox is opened by `i` while that fetch is held: the word and the dots
//!   are drawn and the button is busy. Whether the status « Fetching mail. » is said for a fetch that started before
//!   the inbox was open is not held (the contract says when it is said, not where).
//! - **Not held:** whether « Fetching mail. » or « Mail fetched. » are also drawn under « Fetch mail » as CM27's
//!   sentences are; whether the status node « Fetching mail. » leaves the tree at the end; the dots' order (« one
//!   after the other »), beyond their moving.
//!
//! **The seams** (new: the code gives them; nothing else is assumed of it):
//!
//! | Seam | Signature | What it reports or does |
//! |---|---|---|
//! | `MailInbox::fetch_dots_drawn` | `pub(crate) fn fetch_dots_drawn(&self) -> Option<[f32; 3]>` | the three dots as the last frame that drew this inbox drew them: each one's opacity from 0.0 (not drawn) to 1.0, in their order from the word; `None` when that frame drew no sign of a fetch |
//! | `App::set_less_motion` | `pub(crate) fn set_less_motion(&mut self, less: bool)` | tells the shell that the system asks for less motion (`true`) or not, as it would learn it from Windows' « Show animations » or the desktop's equivalent on Linux |
//!
//! Until the code gives them, the traits `DotsSeam` and `MotionSeam` below stand in for them: an inherent method of
//! the same name is called before a trait's, so once the seams exist they are what these tests call, and the traits
//! are no longer used. Until then a test fails at its first use of a seam, saying which is missing, and the shell's
//! other tests compile and run as before.
//!
//! **Today**: no sign is drawn and nothing is said while a fetch is under way, and a second press starts a second
//! fetch: every test is red there, six at their first use of a seam; the second press's test, which reads no seam,
//! sees each press start a fetch of its own (run of 2026-12-11: 6 `LOGIN`s where one fetch sends 2).
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A test
//! that looks wrong is reported, not worked around.

#![allow(dead_code)]

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use accesskit::{Action, ActionRequest, Live, NodeId, Role as AkRole, TreeId, TreeUpdate};
use accesskit_consumer::{common_filter, FilterResult, Node as CNode, Tree, TreeChangeHandler};
use chrono::{DateTime, Utc};
use sovereign_ai::docs_host::testing;
use sovereign_comms::gate::{ConsentStore, GateConfig, PinnedProvider, Resolver, Roots, Server, Timeouts};
use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailCredentials, MailStore, PasswordChoice};
use sovereign_comms::EmailAccountConfig;
use sovereign_core::auth::PersonaKind;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::GraphDB;
use vello::kurbo::Rect;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::first_run_tests::{is_button, launch, profile, shut_runtime, CHILD_VAR, H, W};
use super::{App, WindowContent};
use crate::gate_support::{Ca, LOOPBACK};
use crate::imap_server::{Command, ImapServer};
use crate::mail_inbox::MailInbox;
use crate::text::{take_drawn, DrawnText};

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= the contract's words (one line each)

/// The word drawn beside « Fetch mail » while a fetch is under way.
const FETCHING: &str = "Fetching";
/// The status said once when a fetch starts.
const FETCHING_MAIL: &str = "Fetching mail.";
/// The status said once at the end of a fetch that has nothing else to say.
const MAIL_FETCHED: &str = "Mail fetched.";

const FETCH_MAIL: &str = "Fetch mail";

// ======================================================================= the seams

/// Stand-in for the dots' seam while the code does not give it (see the header).
trait DotsSeam {
    fn fetch_dots_drawn(&self) -> Option<[f32; 3]> {
        panic!(
            "the seam `MailInbox::fetch_dots_drawn(&self) -> Option<[f32; 3]>` is not given yet: the three dots as the last \
             frame that drew this inbox drew them, each one's opacity, None when no sign of a fetch was drawn"
        )
    }
}

impl DotsSeam for MailInbox {}

/// Stand-in for the less-motion seam while the code does not give it (see the header).
trait MotionSeam {
    fn set_less_motion(&mut self, _less: bool) {
        panic!(
            "the seam `App::set_less_motion(&mut self, less: bool)` is not given yet: how a test tells the shell that the \
             system asks for less motion"
        )
    }
}

impl MotionSeam for App {}

// ======================================================================= the timings

/// The longest the server holds a `LOGIN` if the test never releases it.
const HOLD_MOST: Duration = Duration::from_secs(40);
/// How long the tests watch a fetch held open.
const WATCH_HELD: Duration = Duration::from_secs(3);
/// The fastest the dots may change: twice a second.
const MOVE_EVERY: Duration = Duration::from_millis(500);

// ======================================================================= the fixture's mail (invented)

const HOST_ONE: &str = "imap.one.test";
const USER_ONE: &str = "person@one.test";
const PROVIDER_ONE: &str = "mx.one.test";
const PASSWORD: &str = "app-password-for-the-cm31-tests";
const LOU: &str = "Lou";

fn ago_hours(h: i64) -> DateTime<Utc> {
    Utc::now() - chrono::Duration::hours(h)
}

fn verified_by(provider: &str, domain: &str) -> String {
    format!("Authentication-Results: {provider};\r\n\tdkim=pass header.d={domain} header.s=s1;\r\n\tdmarc=pass (p=REJECT) header.from={domain}")
}

fn deliver(one: &ImapServer, subject: &str, hours: i64, id: &str) {
    let date = ago_hours(hours);
    let raw = format!(
        "{}\r\nFrom: {LOU} <lou@good.test>\r\nTo: {USER_ONE}\r\nSubject: {subject}\r\nDate: {}\r\nMessage-ID: <{id}>\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nA few words.\r\n",
        verified_by(PROVIDER_ONE, "good.test"),
        date.to_rfc2822()
    );
    one.deliver(USER_ONE, "INBOX", raw.as_bytes(), date);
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
        timeouts: Timeouts { resolve: Duration::from_secs(2), connect: Duration::from_secs(10), read: Duration::from_secs(60) },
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

/// An account written in the persona's mail area, with her password and her consent, as the form leaves them.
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

fn named(server: &ImapServer, name: &str) -> usize {
    server.commands().iter().filter(|c| c.name == name).count()
}

fn logins(server: &ImapServer) -> usize {
    named(server, "LOGIN")
}

fn logouts(server: &ImapServer) -> usize {
    named(server, "LOGOUT")
}

/// Frames until no command arrived for two seconds (at most two minutes).
fn quiet(app: &mut App, one: &ImapServer) {
    let end = Instant::now() + Duration::from_secs(120);
    let mut last = one.command_count();
    let mut since = Instant::now();
    while Instant::now() < end && since.elapsed() < Duration::from_secs(2) {
        frames(app, 1);
        std::thread::sleep(Duration::from_millis(15));
        let now = one.command_count();
        if now != last {
            last = now;
            since = Instant::now();
        }
    }
}

struct Fixture {
    app: App,
    one: ImapServer,
    /// The `LOGIN`s one fetch of the account sends, counted at the fixture's own fetch.
    per_fetch: usize,
}

/// One message from Lou on the server, fetched into the persona's store; the inbox open on its list, nothing said
/// under « Fetch mail ».
fn with_mail(tag: &str) -> Fixture {
    let mut app = unlocked(tag);
    let ca = Ca::root("C-COMMS CM31 Test Root", "C-COMMS CM31 Test Authority");
    let one = app.rt.block_on(ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)));
    one.add_user(USER_ONE, PASSWORD);
    deliver(&one, "First words", 2, "cm31-first@good.test");
    write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE), PASSWORD);
    let der = ca.der();
    let mut answers = HashMap::new();
    answers.insert(HOST_ONE.to_string(), vec![LOOPBACK]);
    let asked = Asked::default();
    app.mail_gate_config = Arc::new(move || gate_config(der.clone(), answers.clone(), asked.clone()));
    app.mail_switch = true;
    app.install_mail_host();
    assert!(app.mail_host_installed(), "setup: mail is on, the persona's mail host is installed");
    let (before_in, before_out) = (logins(&one), logouts(&one));
    app.fetch_mail();
    assert!(until(&mut app, 300, |_| logouts(&one) > before_out), "setup: the fetch reached the account and ended");
    assert!(until(&mut app, 300, |a| store(a).messages().len() == 1), "setup: the fetch stored the message the server holds");
    quiet(&mut app, &one);
    let per_fetch = logins(&one) - before_in;
    assert!(per_fetch >= 1, "setup: one fetch of the account logs in at least once");
    frames(&mut app, 5);
    app.notice = None;
    open_inbox_afresh(&mut app);
    Fixture { app, one, per_fetch }
}

/// The inbox opened by `i`, closed by Escape and opened again, so that nothing is held under « Fetch mail » (CM27:
/// the sentences said go with the inbox's close).
fn open_inbox_afresh(app: &mut App) {
    key_char(app, "i");
    assert!(inbox_open(app), "setup: `i` opens the inbox");
    press(app, NamedKey::Escape);
    frames(app, 3);
    assert!(!inbox_open(app), "setup: Escape closes the inbox");
    key_char(app, "i");
    assert!(inbox_open(app), "setup: `i` opens the inbox again");
}

// ======================================================================= a fetch held open

/// The recording server holds the first `LOGIN` that arrives after `arm` until `release` (at most `HOLD_MOST`),
/// then answers it honestly.
#[derive(Clone, Default)]
struct Hold {
    armed: Arc<AtomicBool>,
    released: Arc<AtomicBool>,
    held: Arc<AtomicUsize>,
}

impl Hold {
    fn arm(one: &ImapServer) -> Hold {
        let h = Hold::default();
        h.armed.store(true, Ordering::SeqCst);
        let k = h.clone();
        one.interfere(move |c: &Command, _served: usize| {
            if c.name == "LOGIN" && k.armed.load(Ordering::SeqCst) && k.held.fetch_add(1, Ordering::SeqCst) == 0 {
                let end = Instant::now() + HOLD_MOST;
                while !k.released.load(Ordering::SeqCst) && Instant::now() < end {
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
            None
        });
        h
    }

    /// Whether the first `LOGIN` has arrived and is held.
    fn holding(&self) -> bool {
        self.held.load(Ordering::SeqCst) >= 1 && !self.released.load(Ordering::SeqCst)
    }

    /// The held `LOGIN` answered; nothing more is held.
    fn release(&self) {
        self.released.store(true, Ordering::SeqCst);
        self.armed.store(false, Ordering::SeqCst);
    }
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
    fn reachable(&self) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut stack = vec![self.root()];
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
    fn role(&self, id: NodeId) -> AkRole {
        self.node(id).map(|n| n.role()).unwrap_or(AkRole::Unknown)
    }
    fn button(&self, name: &str) -> Option<NodeId> {
        self.reachable().into_iter().find(|id| is_button(self.role(*id)) && self.spoken(*id) == name)
    }
    fn live(&self, id: NodeId) -> bool {
        self.node(id).and_then(|n| n.live()).is_some_and(|l| l != Live::Off)
    }
    /// The live status regions' names.
    fn statuses(&self) -> Vec<String> {
        self.reachable().into_iter().filter(|id| self.role(*id) == AkRole::Status && self.live(*id)).map(|id| self.spoken(id)).collect()
    }
    /// Whether « Fetch mail » is marked busy; `None` when it is not in the tree.
    fn fetch_busy(&self) -> Option<bool> {
        self.button(FETCH_MAIL).and_then(|id| self.node(id)).map(|n| n.is_busy())
    }
    fn dump(&self) -> String {
        self.reachable()
            .iter()
            .map(|id| {
                let n = self.node(*id).unwrap();
                let short = |s: &str| s.chars().take(160).collect::<String>();
                format!("{id:?} {:?} {:?} value={:?} live={:?} busy={}", n.role(), short(&self.spoken(*id)), n.value().map(short), n.live(), n.is_busy())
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

/// One frame, as seen: the texts drawn in the inbox's window, the tree, the dots' seam, and when.
struct Seen {
    drawn: Vec<DrawnText>,
    t: T,
    dots: Option<[f32; 3]>,
    at: Instant,
}

/// Watches the frames of an app, hearing them as the Windows adapter does. Every frame of a test from its press on
/// is drawn through it, so that nothing said between two readings is missed.
struct Watch {
    tree: Tree,
    said: Vec<(String, Instant)>,
    seen: Vec<Seen>,
    /// Whether each frame reads the dots' seam (the second press's test counts sessions only).
    read_dots: bool,
}

impl Watch {
    fn on(app: &mut App) -> Watch {
        Watch::reading(app, true)
    }

    /// A watch whose frames do not read the dots' seam.
    fn without_dots(app: &mut App) -> Watch {
        Watch::reading(app, false)
    }

    fn reading(app: &mut App, read_dots: bool) -> Watch {
        app.build_scene(W, H);
        let _ = take_drawn();
        let mut w = Watch { tree: Tree::new(app.build_a11y_tree(), true), said: Vec::new(), seen: Vec::new(), read_dots };
        w.frame(app);
        w
    }

    /// One frame drawn and heard; what it shows is kept.
    fn frame(&mut self, app: &mut App) -> &Seen {
        let _ = take_drawn();
        app.build_scene(W, H);
        let all = take_drawn();
        let up = app.build_a11y_tree();
        let mut ev = Events::default();
        self.tree.update_and_process_changes(up.clone(), &mut ev);
        let at = Instant::now();
        self.said.extend(ev.said.into_iter().map(|s| (s, at)));
        let (drawn, dots) = match inbox_bounds(app) {
            Some(b) => {
                let drawn = all
                    .into_iter()
                    .filter(|d| {
                        let cx = (d.rect.x0 + d.rect.x1) * 0.5;
                        cx >= b.x0 && cx <= b.x1 && d.rect.y0 < b.y1 && d.rect.y1 > b.y0
                    })
                    .collect();
                (drawn, if self.read_dots { inbox(app).fetch_dots_drawn() } else { None })
            }
            None => (Vec::new(), None),
        };
        self.seen.push(Seen { drawn, t: T { up }, dots, at });
        self.seen.last().unwrap()
    }

    fn heard(&self, text: &str) -> usize {
        self.said.iter().filter(|(s, _)| s == text).count()
    }

    fn heard_before(&self, text: &str, before: Instant) -> usize {
        self.said.iter().filter(|(s, at)| s == text && *at < before).count()
    }

    fn last(&self) -> &Seen {
        self.seen.last().expect("a frame was seen")
    }
}

// ======================================================================= the inbox, as drawn

fn inbox_open(app: &App) -> bool {
    app.windows.iter().any(|w| matches!(w.content, WindowContent::Inbox(_)))
}

fn inbox_bounds(app: &App) -> Option<Rect> {
    app.windows.iter().find(|w| matches!(w.content, WindowContent::Inbox(_))).map(|w| w.bounds)
}

fn inbox(app: &App) -> &MailInbox {
    app.windows
        .iter()
        .find_map(|w| match &w.content {
            WindowContent::Inbox(ib) => ib.mail.as_ref(),
            _ => None,
        })
        .expect("the mail inbox is open")
}

fn flat(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether `text` is the word « Fetching », alone or followed only by dots, spaces or an ellipsis.
fn is_the_word(text: &str) -> bool {
    let t = flat(text);
    t.strip_prefix(FETCHING).is_some_and(|rest| rest.chars().all(|c| c == '.' || c == ' ' || c == '\u{2026}'))
}

/// Whether the word is drawn beside « Fetch mail »: on its row, not over it.
fn word_beside(seen: &Seen) -> bool {
    let Some(fetch) = seen.drawn.iter().find(|d| flat(&d.text) == FETCH_MAIL).map(|d| d.rect) else { return false };
    seen.drawn.iter().any(|d| {
        is_the_word(&d.text) && d.rect.y0 < fetch.y1 && d.rect.y1 > fetch.y0 && (d.rect.x0 >= fetch.x1 - 0.5 || d.rect.x1 <= fetch.x0 + 0.5)
    })
}

fn word_drawn(seen: &Seen) -> bool {
    seen.drawn.iter().any(|d| is_the_word(&d.text))
}

fn texts(seen: &Seen) -> Vec<String> {
    seen.drawn.iter().map(|d| flat(&d.text)).collect()
}

// ======================================================================= pressing, as she does, without a frame

fn key_char(app: &mut App, c: &str) {
    app.mods = ModifiersState::empty();
    app.key_pressed(&Key::Character(c.into()), Some(c), ModifiersState::empty());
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
}

/// A screen reader's Click on « Fetch mail », read in the watch's last frame.
fn click_fetch(app: &mut App, w: &Watch, what: &str) {
    let t = &w.last().t;
    let id = t.button(FETCH_MAIL).unwrap_or_else(|| panic!("{what}: « {FETCH_MAIL} » is a button in the tree:\n{}", t.dump()));
    app.a11y_action(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: id, data: None });
}

/// The pointer's click at the centre of « Fetch mail »'s bounds, read in the watch's last frame.
fn point_fetch(app: &mut App, w: &Watch, what: &str) {
    let t = &w.last().t;
    let id = t.button(FETCH_MAIL).unwrap_or_else(|| panic!("{what}: « {FETCH_MAIL} » is a button in the tree:\n{}", t.dump()));
    let b = t.node(id).and_then(|n| n.bounds()).unwrap_or_else(|| panic!("{what}: « {FETCH_MAIL} » carries its bounds:\n{}", t.dump()));
    app.handle_click((b.x0 + b.x1) * 0.5, (b.y0 + b.y1) * 0.5);
}

// ======================================================================= what is held, frame by frame

/// The sign of a fetch under way, at one frame: the word beside the button, the dots, the button busy.
fn sign_problems(seen: &Seen, when: &str) -> Vec<String> {
    let mut wrong = Vec::new();
    if !word_beside(seen) {
        wrong.push(format!("CM31 ({when}): « {FETCHING} » is drawn beside « {FETCH_MAIL} »; drawn: {:?}", texts(seen)));
    }
    if seen.dots.is_none() {
        wrong.push(format!("CM31 ({when}): the three dots are drawn (the seam reads none)"));
    }
    if seen.t.fetch_busy() != Some(true) {
        wrong.push(format!("CM31 ({when}): « {FETCH_MAIL} » stays a button, marked busy while the fetch lasts: {:?}", seen.t.fetch_busy()));
    }
    wrong
}

/// No sign of a fetch at one frame.
fn no_sign_problems(seen: &Seen, when: &str) -> Vec<String> {
    let mut wrong = Vec::new();
    if word_drawn(seen) {
        wrong.push(format!("CM31 ({when}): « {FETCHING} » is not drawn; drawn: {:?}", texts(seen)));
    }
    if seen.dots.is_some() {
        wrong.push(format!("CM31 ({when}): no dots are drawn; the seam reads {:?}", seen.dots));
    }
    if seen.t.fetch_busy() != Some(false) {
        wrong.push(format!("CM31 ({when}): « {FETCH_MAIL} » is a button, not busy: {:?}", seen.t.fetch_busy()));
    }
    wrong
}

/// The tree's focus is on no status, and on no node named « Fetching mail. ».
fn focus_problem(seen: &Seen, when: &str) -> Option<String> {
    let t = &seen.t;
    let f = t.up.focus;
    (t.role(f) == AkRole::Status || t.spoken(f) == FETCHING_MAIL)
        .then(|| format!("CM31 ({when}): « {FETCHING_MAIL} » takes no focus; the focus is on {f:?} ({:?}, « {} »)", t.role(f), t.spoken(f)))
}

fn assert_none(wrong: Vec<String>, w: &Watch) {
    assert!(wrong.is_empty(), "{}\n--- the last frame's tree:\n{}", wrong.join("\n"), w.last().t.dump());
}

/// Frames for `long`, each held to `each`; stops early at the first problem.
fn watch_for(app: &mut App, w: &mut Watch, long: Duration, mut each: impl FnMut(&Seen) -> Vec<String>) {
    let end = Instant::now() + long;
    while Instant::now() < end {
        let wrong = each(w.frame(app));
        assert_none(wrong, w);
        std::thread::sleep(Duration::from_millis(15));
    }
}

/// Frames until the hold has its `LOGIN` (at most 60 s), each held to `each`.
fn until_held(app: &mut App, w: &mut Watch, hold: &Hold, mut each: impl FnMut(&Seen) -> Vec<String>) {
    let end = Instant::now() + Duration::from_secs(60);
    while !hold.holding() {
        assert!(Instant::now() < end, "setup: the fetch reaches the server's LOGIN within a minute");
        let wrong = each(w.frame(app));
        assert_none(wrong, w);
        std::thread::sleep(Duration::from_millis(15));
    }
}

/// After the release: frames until the server records the fetch's `LOGOUT`, each showing the sign; then until the
/// sign goes (at most 60 s); then 30 frames over two seconds with no sign. Returns when the `LOGOUT` was seen.
fn to_the_end(app: &mut App, w: &mut Watch, one: &ImapServer, logouts_before: usize) -> Instant {
    let end = Instant::now() + Duration::from_secs(120);
    while logouts(one) <= logouts_before {
        assert!(Instant::now() < end, "setup: the fetch ends (its LOGOUT) within two minutes of its release");
        let wrong = sign_problems(w.frame(app), "the fetch released, before its LOGOUT");
        // The LOGOUT may have arrived while that frame was drawn: only a frame wholly before it is held.
        if logouts(one) <= logouts_before {
            assert_none(wrong, w);
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    let logout_at = Instant::now();
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        let gone = no_sign_problems(w.frame(app), "the end").is_empty();
        if gone {
            break;
        }
        assert!(
            Instant::now() < end,
            "CM31: the sign is gone at the end, within a minute of the fetch's LOGOUT:\n{}\n{}",
            no_sign_problems(w.last(), "a minute after the LOGOUT").join("\n"),
            w.last().t.dump()
        );
        std::thread::sleep(Duration::from_millis(15));
    }
    watch_for(app, w, Duration::from_secs(2), |s| no_sign_problems(s, "after the end"));
    logout_at
}

/// The changes of the dots between consecutive frames that drew them: when each was seen.
fn dot_changes(seen: &[Seen]) -> Vec<Instant> {
    seen.windows(2)
        .filter_map(|p| match (p[0].dots, p[1].dots) {
            (Some(a), Some(b)) if a != b => Some(p[1].at),
            _ => None,
        })
        .collect()
}

/// The longest gap between two consecutive frames of `seen`.
fn longest_gap(seen: &[Seen]) -> Duration {
    seen.windows(2).map(|p| p[1].at - p[0].at).max().unwrap_or_default()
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
    cm31_from_the_press_to_the_end_the_sign_is_drawn_the_button_busy_and_fetching_mail_said_once,
    cm31_a_second_press_while_a_fetch_is_under_way_opens_no_second_session,
    cm31_the_dots_move_while_the_fetch_lasts_at_most_twice_a_second,
    cm31_with_less_motion_asked_the_dots_are_drawn_the_same_on_every_frame,
    cm31_the_unlocks_fetch_shows_the_sign_as_well,
    cm31_the_dots_stop_five_seconds_after_the_press_the_word_and_the_busy_button_staying,
    cm31_a_fetch_that_brings_mail_says_it_as_before_and_not_mail_fetched,
);

mod scenarios {
    use super::*;

    /// Before any press: no sign, the button not busy.
    fn nothing_under_way(app: &mut App, w: &mut Watch) {
        let wrong = no_sign_problems(w.frame(app), "before the press");
        assert_none(wrong, w);
    }

    /// The tests' item « from the press to the end, the word and the dots drawn and the status in the tree, said
    /// once [...]; the sign gone at the end, and « Mail fetched. » once when nothing else is said ».
    pub(super) fn cm31_from_the_press_to_the_end_the_sign_is_drawn_the_button_busy_and_fetching_mail_said_once() {
        let mut f = with_mail("cm31-press-to-end");
        let (app, one) = (&mut f.app, &f.one);
        let mut w = Watch::on(app);
        nothing_under_way(app, &mut w);
        let out = logouts(&one);
        let hold = Hold::arm(&one);
        let from = w.seen.len();
        click_fetch(app, &w, "the press");
        let mut focus = Vec::new();
        until_held(app, &mut w, &hold, |s| {
            focus.extend(focus_problem(s, "the fetch under way"));
            sign_problems(s, "from the press, the fetch under way")
        });
        watch_for(app, &mut w, WATCH_HELD, |s| {
            focus.extend(focus_problem(s, "the fetch held open"));
            sign_problems(s, "the fetch held open at the server")
        });
        hold.release();
        let logout_at = to_the_end(app, &mut w, &one, out);
        quiet(app, &one);
        for _ in 0..30 {
            w.frame(app);
            std::thread::sleep(Duration::from_millis(15));
        }
        for s in &w.seen[from..] {
            focus.extend(focus_problem(s, "from the press to after the end"));
        }
        assert!(focus.is_empty(), "{}", focus.join("\n"));
        let in_tree = w.seen[from..].iter().filter(|s| s.at < logout_at).any(|s| s.t.statuses().iter().any(|x| x == FETCHING_MAIL));
        assert!(
            in_tree,
            "CM31: a status « {FETCHING_MAIL} » (role Status, live) is in the tree while the fetch is under way; statuses heard: {:?}",
            w.said.iter().map(|(s, _)| s).collect::<Vec<_>>()
        );
        assert_eq!(
            w.heard(FETCHING_MAIL),
            1,
            "CM31: « {FETCHING_MAIL} » is said once when the fetch starts (in the tree, not heard); heard: {:?}",
            w.said.iter().map(|(s, _)| s).collect::<Vec<_>>()
        );
        assert_eq!(
            w.heard_before(MAIL_FETCHED, logout_at),
            0,
            "CM31: « {MAIL_FETCHED} » is not said before the fetch has ended; heard: {:?}",
            w.said.iter().map(|(s, _)| s).collect::<Vec<_>>()
        );
        assert_eq!(
            w.heard(MAIL_FETCHED),
            1,
            "CM31: a fetch that ends with nothing to say says « {MAIL_FETCHED} » once (in the tree, not heard); heard: {:?}",
            w.said.iter().map(|(s, _)| s).collect::<Vec<_>>()
        );
        one.stop_interfering();
        done(f.app);
    }

    /// The tests' item « a second press opening no second connection per account ».
    pub(super) fn cm31_a_second_press_while_a_fetch_is_under_way_opens_no_second_session() {
        let mut f = with_mail("cm31-second-press");
        let per_fetch = f.per_fetch;
        let (app, one) = (&mut f.app, &f.one);
        let mut w = Watch::without_dots(app);
        let since = logins(&one);
        let out = logouts(&one);
        let hold = Hold::arm(&one);
        click_fetch(app, &w, "the first press");
        until_held(app, &mut w, &hold, |_| Vec::new());
        w.frame(app);
        point_fetch(app, &w, "a second press, by the pointer");
        watch_for(app, &mut w, Duration::from_millis(500), |_| Vec::new());
        let t = &w.last().t;
        let focused = t.spoken(t.up.focus);
        assert_eq!(focused, FETCH_MAIL, "setup: the focus is on « {FETCH_MAIL} » after it was pressed, for Enter to press it again:\n{}", t.dump());
        press(app, NamedKey::Enter);
        watch_for(app, &mut w, Duration::from_millis(500), |_| Vec::new());
        hold.release();
        let end = Instant::now() + Duration::from_secs(120);
        while logouts(&one) <= out && Instant::now() < end {
            w.frame(app);
            std::thread::sleep(Duration::from_millis(15));
        }
        quiet(app, &one);
        // A fetch started after the first ends would come here too.
        let tail = Instant::now() + Duration::from_secs(3);
        while Instant::now() < tail {
            w.frame(app);
            std::thread::sleep(Duration::from_millis(15));
        }
        quiet(app, &one);
        let sessions = logins(&one) - since;
        assert_eq!(
            sessions, per_fetch,
            "CM31: a second press while a fetch is under way starts nothing more: the server sees one fetch's sessions ({per_fetch} LOGIN), not more; it saw {sessions}"
        );
        one.stop_interfering();
        done(f.app);
    }

    /// « The dots move at most twice a second », and, until the project owner decides otherwise, while the fetch
    /// lasts.
    pub(super) fn cm31_the_dots_move_while_the_fetch_lasts_at_most_twice_a_second() {
        let mut f = with_mail("cm31-motion");
        let (app, one) = (&mut f.app, &f.one);
        let mut w = Watch::on(app);
        let hold = Hold::arm(&one);
        click_fetch(app, &w, "the press");
        until_held(app, &mut w, &hold, |s| sign_problems(s, "the fetch under way"));
        let from = w.seen.len();
        watch_for(app, &mut w, WATCH_HELD, |s| sign_problems(s, "the fetch held open"));
        hold.release();
        let seen = &w.seen[from..];
        let changes = dot_changes(seen);
        assert!(
            !changes.is_empty(),
            "CM31: the three dots come one after the other while the fetch lasts: over {:?} of a fetch held open, they never changed ({:?} at every frame)",
            WATCH_HELD,
            seen.first().and_then(|s| s.dots)
        );
        let slack = longest_gap(seen) + Duration::from_millis(5);
        let fastest = MOVE_EVERY.saturating_sub(slack);
        for p in changes.windows(2) {
            let gap = p[1] - p[0];
            assert!(
                gap >= fastest,
                "CM31: the dots move at most twice a second: two changes {gap:?} apart (the frames are at most {slack:?} apart, so no less than {fastest:?} is allowed); changes seen at {:?} from the first",
                changes.iter().map(|c| *c - changes[0]).collect::<Vec<_>>()
            );
        }
        one.stop_interfering();
        done(f.app);
    }

    /// The tests' item « with less motion asked through a seam, the dots drawn the same on every frame »: the word and
    /// the three dots drawn still.
    pub(super) fn cm31_with_less_motion_asked_the_dots_are_drawn_the_same_on_every_frame() {
        let mut f = with_mail("cm31-less-motion");
        let (app, one) = (&mut f.app, &f.one);
        app.set_less_motion(true);
        let mut w = Watch::on(app);
        let hold = Hold::arm(&one);
        click_fetch(app, &w, "the press");
        let from = w.seen.len();
        until_held(app, &mut w, &hold, |s| sign_problems(s, "the fetch under way, less motion asked"));
        watch_for(app, &mut w, WATCH_HELD, |s| sign_problems(s, "the fetch held open, less motion asked"));
        hold.release();
        let seen = &w.seen[from..];
        let first = seen.first().and_then(|s| s.dots).expect("the dots are drawn");
        assert!(
            first.iter().all(|a| *a > 0.0),
            "CM31: with less motion asked, the word and the three dots are drawn still: each of the three is drawn; their opacities: {first:?}"
        );
        for (k, s) in seen.iter().enumerate() {
            assert_eq!(
                s.dots,
                Some(first),
                "CM31: with less motion asked, the dots do not move at all: frame {k} of {} draws {:?}, the first drew {first:?}",
                seen.len(),
                s.dots
            );
        }
        one.stop_interfering();
        done(f.app);
    }

    /// The tests' item « the unlock's fetch showing it as well »: the login's sequence, `install_mail_host` then
    /// `fetch_mail`, the inbox opened by `i` while that fetch is held.
    pub(super) fn cm31_the_unlocks_fetch_shows_the_sign_as_well() {
        let mut f = with_mail("cm31-unlock");
        let (app, one) = (&mut f.app, &f.one);
        // Mail closed, as a lock closes it.
        press(app, NamedKey::Escape);
        frames(app, 3);
        assert!(!inbox_open(app), "setup: Escape closes the inbox");
        app.mail_switch = false;
        app.install_mail_host();
        assert!(!app.mail_host_installed(), "setup: with the switch off, the mail host is closed");
        let out = logouts(&one);
        let hold = Hold::arm(&one);
        // The unlock, as the login does it.
        app.mail_switch = true;
        app.install_mail_host();
        assert!(app.mail_host_installed(), "setup: the unlock opens the mail host");
        app.fetch_mail();
        app.notice = None;
        key_char(app, "i");
        assert!(inbox_open(app), "setup: `i` opens the inbox while the unlock's fetch is under way");
        let mut w = Watch::on(app);
        until_held(app, &mut w, &hold, |s| sign_problems(s, "the unlock's fetch under way"));
        watch_for(app, &mut w, Duration::from_secs(1), |s| sign_problems(s, "the unlock's fetch held open"));
        hold.release();
        to_the_end(app, &mut w, &one, out);
        one.stop_interfering();
        done(f.app);
    }

    /// WCAG 2.2.2, moving content that lasts, decided by the project owner (2026-12-11): the dots stop five seconds
    /// after the press, and « Fetching » stays, with « Fetch mail » busy, until the fetch ends. Between 5.5 and 8
    /// seconds after the press, the fetch still held open: the word, the dots and the busy button drawn at every
    /// frame, and the dots drawn the same on every frame.
    pub(super) fn cm31_the_dots_stop_five_seconds_after_the_press_the_word_and_the_busy_button_staying() {
        let mut f = with_mail("cm31-five-seconds");
        let (app, one) = (&mut f.app, &f.one);
        let mut w = Watch::on(app);
        let hold = Hold::arm(&one);
        click_fetch(app, &w, "the press");
        let pressed = Instant::now();
        until_held(app, &mut w, &hold, |s| sign_problems(s, "the fetch under way"));
        let past = pressed + Duration::from_millis(5_500);
        let to = pressed + Duration::from_secs(8);
        while Instant::now() < to {
            let wrong = sign_problems(w.frame(app), "the fetch held open, up to eight seconds");
            assert_none(wrong, &w);
            std::thread::sleep(Duration::from_millis(15));
        }
        hold.release();
        let after: Vec<&Seen> = w.seen.iter().filter(|s| s.at >= past).collect();
        assert!(after.len() >= 2, "setup: frames seen between 5.5 and 8 seconds after the press: {}", after.len());
        let first = after[0].dots;
        for (k, s) in after.iter().enumerate() {
            assert_eq!(
                s.dots,
                first,
                "CM31: the dots stop five seconds after the press (the project owner, 2026-12-11): between 5.5 and 8 seconds, frame {k} of {} draws {:?}, the first drew {first:?}",
                after.len(),
                s.dots
            );
        }
        one.stop_interfering();
        done(f.app);
    }

    /// « At the end, what the fetch says is said as before (CM19, CM27) », read as: a fetch that brings mail says it
    /// as CM19 does, and « Mail fetched. » is not added (see the header).
    pub(super) fn cm31_a_fetch_that_brings_mail_says_it_as_before_and_not_mail_fetched() {
        let mut f = with_mail("cm31-new-mail");
        let (app, one) = (&mut f.app, &f.one);
        deliver(&one, "Later words", 1, "cm31-later@good.test");
        let mut w = Watch::on(app);
        let out = logouts(&one);
        let hold = Hold::arm(&one);
        click_fetch(app, &w, "the press");
        until_held(app, &mut w, &hold, |s| sign_problems(s, "the fetch under way"));
        // What the fetch says at its end is counted from its release, not from the instant the test sees its LOGOUT:
        // the scripted server's thread records the LOGOUT late under load, after a frame may already have said the
        // result (one failure in seven under load, 2026-12-11). What is said after the release, other than the
        // fetch's own sign, is what the fetch says at its end.
        hold.release();
        let released_at = Instant::now();
        to_the_end(app, &mut w, &one, out);
        assert!(until(app, 60, |a| store(a).messages().len() == 2), "setup: the fetch stored the new message");
        quiet(app, &one);
        for _ in 0..30 {
            w.frame(app);
            std::thread::sleep(Duration::from_millis(15));
        }
        let heard: Vec<&String> = w.said.iter().map(|(s, _)| s).collect();
        let others = w.said.iter().filter(|(s, at)| *at >= released_at && s != FETCHING_MAIL && s != MAIL_FETCHED).count();
        assert!(others >= 1, "CM31, CM19: a fetch that brings mail says it as before; heard: {heard:?}");
        assert_eq!(w.heard(MAIL_FETCHED), 0, "CM31: « {MAIL_FETCHED} » is said by a fetch with nothing else to say, not by this one; heard: {heard:?}");
        one.stop_interfering();
        done(f.app);
    }
}
