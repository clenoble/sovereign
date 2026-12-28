//! **An opened message is laid out as far as its view reaches** (spec ch. 13, *Email, read-only — contract
//! (C-COMMS)*, CM27, the line « nor laid out », v0.0.15, spec v2.0.273, and its estimated heights, v2.0.274).
//! Decided for v0.0.15 by the project owner (2026-12-03); the estimated heights are a decision made by Claude Fable 5.2
//! (2026-12-10), based on principles set by the project owner (2026-11-14). Behaviours on a real, headless `App` whose mail is fetched from the mail engine's recording IMAP
//! server on loopback, behind the persona's gate, as `rc1_mends_mail_tests.rs` fetches it (its fixture is copied
//! here, reduced); the message opened by a screen reader's Click, scrolled by the wheel, Page Up and Page Down and
//! the scrollbar's thumb; what is drawn read in the record of drawn text (`text::take_drawn`). Nothing drives or
//! captures the desktop.
//!
//! **Each test is one launch of this binary in a child process, on a temporary profile of its own**
//! (`SOVEREIGN_DATA_DIR`), as the rc1 mends' tests are.
//!
//! **The contract's words:** « a line of an opened message is laid out only when it is in the view or near it,
//! within a window's height above and below, as a document's runs are placed (ch. 12, C-READ RD2); a line laid out is
//! not laid out again while it stays near the view and the message, the window's width and the text's size stay the
//! same, two lines of the same text included; a line that leaves the view's neighbourhood lets its layout go; and a
//! frame copies neither a line's layout nor its text to keep what it laid out. » Its tests' item: « a message of
//! 200,000 lines, all of the same text, opened, scrolled to its end and back: at no frame are more lines laid out, or
//! more layouts kept, than three window heights hold, and a frame with nothing changed lays out none; the lines
//! drawn, the scroll's reach and the body's text in the tree as before. » Since v2.0.274: « a line not yet laid out
//! counts by an estimated height for the scroll's reach and the scrollbar, replaced by its true height when it comes
//! near. What is drawn in the view does not move when an estimate settles: the view stays held to its top line, and
//! the thumb and the reach take the difference; scrolled to the bottom, the last line is drawn, and stays drawn while
//! the last estimates settle »; its tests' item: « distinct lines long enough to wrap, the view in the middle, lines
//! above it coming near: the lines drawn in the view keep their place as heights above settle, and once the bottom is
//! reached the last line is drawn at every frame. »
//!
//! **Each guarantee and the tests that hold it:**
//! - « laid out only when it is in the view or near it, within a window's height above and below », read as « at no
//!   frame are more lines laid out than three window heights hold »: every frame read by the four tests, from the
//!   one that opens the message;
//!   `cm27_a_message_of_200000_lines_of_the_same_text_opened_scrolled_to_its_end_and_back` (the tests' item),
//!   `cm27_distinct_lines_scrolled_through_are_laid_out_as_they_come_near_and_let_go_as_they_leave`.
//! - « not laid out again while it stays near the view and the message, the window's width and the text's size stay
//!   the same, two lines of the same text included »: a frame after the view moved by `d` lays out no more lines than
//!   a move of `d` brings near; `cm27_lines_of_the_same_text_near_the_view_are_not_laid_out_again_when_it_moves_a_little`
//!   (the same text), and every wheel's frame of
//!   `cm27_distinct_lines_scrolled_through_are_laid_out_as_they_come_near_and_let_go_as_they_leave` (texts that
//!   differ).
//! - « a line that leaves the view's neighbourhood lets its layout go », read as « at no frame are more layouts kept
//!   than three window heights hold »: every frame of the four tests; with lines that all differ, scrolled through
//!   3,000 of them (`cm27_distinct_lines_…`), a layout kept by its text and never let go would be counted, and with
//!   200,000 lines of the same text, one kept by its line's place would be (`cm27_a_message_of_200000_lines_…`).
//! - « a frame with nothing changed lays out none »: frames with no input between them, at the message's top, after
//!   the wheel, after Page Down, at its end and back at its top (`cm27_a_message_of_200000_lines_…`), and after the
//!   small moves (`cm27_lines_of_the_same_text_…`).
//! - « the lines drawn, the scroll's reach and the body's text in the tree as before »: the body's lines drawn one
//!   after the other, the same distance apart, in the message's order, as many as the view holds when it shows only
//!   the body; the view's end reached by the thumb and by the wheel (the keys line drawn whole, the last line drawn),
//!   and its top again (« Hide on this device », « From: »); the body's text in the tree as its pieces (C-TREE TR4).
//! - v2.0.274, « what is drawn in the view does not move when an estimate settles » and « scrolled to the bottom, the
//!   last line is drawn, and stays drawn while the last estimates settle »:
//!   `cm27_wrapped_lines_settling_above_the_view_leave_the_text_in_view_still_and_the_last_line_drawn_at_the_bottom`,
//!   whose frames are also held to the bound of the first guarantee. A layout made only to measure a line's true
//!   height still counts as a layout (the counts above are unchanged by the estimate).
//!
//! **Not held here:** « a frame copies neither a line's layout nor its text to keep what it laid out ». A copy cannot
//! be seen from outside without a seam that would only repeat the implementer's word; it is left to the reading of
//! the code at the second run. Its consequence on the cost is held in part by the counts above.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not edit it):
//! - **« A window's height »** is the inbox window's height (its bounds, header included), the larger of the two the
//!   contract could mean; **« three window heights hold »** that many lines: `ceil(3 × window height / pitch) +
//!   SLACK`, where the pitch is the distance between two body lines' tops as the frame that opens the message draws
//!   them, and `SLACK` (4) allows for what is held at the top (the window's title, « Fetch mail ») and for a line
//!   met at each edge of the neighbourhood.
//! - **« Lines laid out »** in a frame: every layout the inbox made in that frame (a text shaped or broken into lines,
//!   also one made only to measure a height), whatever its text: the message's lines and the window's other texts.
//!   **« Layouts kept »**: every layout the inbox holds after that frame for a later one. Both are read through the
//!   seams below; a layout two lines of the same text share may be counted once.
//! - **« Not laid out again while it stays near »**: after the view moved by `d` pixels (read from where a text drawn
//!   in both frames moved), the frame lays out at most `ceil(d / pitch) + 2` lines: those a move of `d` brings into
//!   the neighbourhood, and one more at its edge. The lines that stayed near are not among them.
//! - **« A frame with nothing changed »**: a frame drawn with no key, wheel, pointer or action given since the frame
//!   before, the frame after the opening and after each gesture being the one that may lay out.
//! - **« The lines drawn as before »**: the drawn texts that are body lines, ordered by their top, stand `pitch` apart
//!   (half a pixel allowed); with lines that differ, they are consecutive lines of the message, in order; when nothing
//!   but body lines is drawn under « Fetch mail », they are at least as many as the view holds,
//!   `floor((body's bottom − « Fetch mail »'s bottom) / pitch)`.
//! - **« The scroll's reach »**: the thumb dragged below the body, and the wheel turned until it stops, show the
//!   keys line drawn whole inside the body and the message's last line drawn; dragged above the body, « Hide on this
//!   device » and « From: » drawn again.
//! - **« The body's text in the tree »**: since C-TREE's TR4 (validated by the project owner, 2026-12-10), the body's
//!   node holds its pieces, joined in order the message's lines; past the limit, the part near the view with its
//!   sentence (TR6, TR7).
//! - **« Lines long enough to wrap »**: 400 lines of about 440 letters and spaces, none over 1,000 characters (so
//!   none is cut); the opening frame draws each on two lines or more, so a one-line estimate is not its true height.
//!   **« The view in the middle »**: the thumb dragged to the body's middle; its first line drawn more than 40 lines
//!   from either end (more than three window heights).
//! - **« The lines drawn in the view keep their place as heights above settle »**, read two ways:
//!   - on frames where no input moved the view: after every gesture, frames with nothing changed are each compared
//!     with the frame before (the first with the gesture's frame, no input between them); the body lines that meet
//!     the view are the same lines, each drawn at the same top (half a pixel allowed). If heights settled over frames
//!     after a gesture, this is where the text would be seen to move;
//!   - on the frames of the gestures that bring lines above near: a turn of the wheel down, in the middle, measures
//!     how far one turn moves the text where no line above the view comes near; then each of eight turns up, each
//!     bringing lines never near before into the neighbourhood above, moves the text as far the other way (half a
//!     pixel allowed). This reads « the view stays held to its top line » as: a settled height above the view adds
//!     nothing to how far a turn moves what is drawn. It assumes a turn of the wheel scrolls the same distance up and
//!     down, which the inbox does today and the contract does not say otherwise.
//! - **« Once the bottom is reached the last line is drawn at every frame »**: the thumb dragged below the body; from
//!   the first frame that draws the message's last line (during the drag or at its release, which must draw it), it
//!   is drawn at every frame read after: the rest of the drag, the release, frames with nothing changed, three turns
//!   of the wheel down and two Page Down at the bottom, and frames with nothing changed again. « Drawn » is drawn in
//!   the window, whole or in part; where the end stands once the estimates settle is not held (the contract lets it
//!   move by a few lines).
//!
//! **The seams** (new: the code gives them; nothing else is assumed of it):
//!
//! | Seam | Signature | What it reports |
//! |---|---|---|
//! | `MailInbox::laid_out_last_frame` | `pub(crate) fn laid_out_last_frame(&self) -> usize` | how many layouts the last frame that drew this inbox made (each text shaped or broken into lines, for any purpose); 0 when it made none |
//! | `MailInbox::layouts_kept` | `pub(crate) fn layouts_kept(&self) -> usize` | how many layouts this inbox holds, after its last frame, for a later one |
//!
//! Until the code gives them, the trait `LayoutSeams` below stands in for them: an inherent method of the same name
//! on `MailInbox` is called before a trait's, so once the seams exist they are what these tests call, and this
//! trait is no longer used. Until then every test of this file fails at its first reading of a seam, saying which is
//! missing, and the shell's other tests compile and run as before.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A test
//! that looks wrong is reported, not worked around.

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
use sovereign_db::GraphDB;
use vello::kurbo::Rect;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::first_run_tests::{is_button, launch, profile, shut_runtime, CHILD_VAR, H, W};
use super::{App, WindowContent};
use crate::gate_support::{Ca, LOOPBACK};
use crate::imap_server::ImapServer;
use crate::mail_inbox::MailInbox;
use crate::panels::window_chrome;
use crate::text::{take_drawn, DrawnText};

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= the seams

/// Stand-ins for the seams while the code does not give them (see the header): each says which seam is missing.
trait LayoutSeams {
    fn laid_out_last_frame(&self) -> usize {
        panic!(
            "the seam `MailInbox::laid_out_last_frame(&self) -> usize` is not given yet: how many layouts the last frame \
             that drew this inbox made"
        )
    }
    fn layouts_kept(&self) -> usize {
        panic!("the seam `MailInbox::layouts_kept(&self) -> usize` is not given yet: how many layouts this inbox holds after its last frame")
    }
}

impl LayoutSeams for MailInbox {}

fn inbox(app: &App) -> &MailInbox {
    app.windows
        .iter()
        .find_map(|w| match &w.content {
            WindowContent::Inbox(ib) => ib.mail.as_ref(),
            _ => None,
        })
        .expect("the mail inbox is open")
}

/// What the seams say of the last frame: the layouts it made, the layouts kept.
fn counts(app: &App) -> (usize, usize) {
    let m = inbox(app);
    (m.laid_out_last_frame(), m.layouts_kept())
}

// ======================================================================= the contract's words

const FETCH_MAIL: &str = "Fetch mail";
const HIDE: &str = "Hide on this device";
const FROM: &str = "From: ";
const KEYS_START: &str = "Up and Down move in the list";

/// What is held at the top, and a line met at each edge of the neighbourhood (see the header).
const SLACK: usize = 4;

// ======================================================================= the fixture's mail (invented)

const HOST_ONE: &str = "imap.one.test";
const USER_ONE: &str = "person@one.test";
const PROVIDER_ONE: &str = "mx.one.test";
const PASSWORD: &str = "app-password-for-the-cm27-layout-tests";

const LOU: &str = "Lou";
const S_SAME: &str = "The same line, many times";
const S_DISTINCT: &str = "Many different lines";

/// The text of every line of the message of 200,000 lines.
const SAME_LINE: &str = "The same text on every line.";
const SAME_COUNT: usize = 200_000;
/// The lines of the message whose lines all differ.
const DISTINCT_COUNT: usize = 3_000;
const S_WRAPPED: &str = "Long paragraphs";
/// The lines of the message whose lines wrap.
const WRAPPED_COUNT: usize = 400;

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

/// A word of eleven letters, the `i`-th of its kind: `prefix` (two letters), five letters counting `i`, then
/// « ings ». Letters only, so that nothing in it is taken for a personal value.
fn word(prefix: &str, i: usize) -> String {
    let mut n = i;
    let mut five = [b'a'; 5];
    for k in (0..5).rev() {
        five[k] = b'a' + (n % 26) as u8;
        n /= 26;
    }
    format!("{prefix}{}ings", std::str::from_utf8(&five).unwrap())
}

/// The lines of the message whose lines all differ, in order.
fn distinct_lines() -> Vec<String> {
    (0..DISTINCT_COUNT).map(|i| format!("Notes {} here.", word("dl", i))).collect()
}

/// Lou's message of 200,000 lines, all of the same text.
fn deliver_same(one: &ImapServer) {
    let v = vec![verified_by(PROVIDER_ONE, "good.test")];
    let from = format!("{LOU} <lou@good.test>");
    let body = vec![SAME_LINE; SAME_COUNT].join("\r\n");
    let raw = mail(&v, &from, USER_ONE, S_SAME, ago_hours(2), "same@good.test", &plain(&body));
    one.deliver(USER_ONE, "INBOX", &raw, ago_hours(2));
}

/// Lou's message of 3,000 lines that all differ.
fn deliver_distinct(one: &ImapServer) {
    let v = vec![verified_by(PROVIDER_ONE, "good.test")];
    let from = format!("{LOU} <lou@good.test>");
    let body = distinct_lines().join("\r\n");
    let raw = mail(&v, &from, USER_ONE, S_DISTINCT, ago_hours(2), "distinct@good.test", &plain(&body));
    one.deliver(USER_ONE, "INBOX", &raw, ago_hours(2));
}

/// The lines of the message whose lines wrap, in order: each « Paragraph » and 36 words of eleven letters, about
/// 440 characters, no line longer than 1,000 (so none is cut, CM27): wider than the inbox's window, each wraps.
fn wrapped_lines() -> Vec<String> {
    (0..WRAPPED_COUNT).map(|i| format!("Paragraph {}", (0..36).map(|k| word("wp", i * 40 + k)).collect::<Vec<_>>().join(" "))).collect()
}

/// Lou's message of 400 lines that differ and wrap.
fn deliver_wrapped(one: &ImapServer) {
    let v = vec![verified_by(PROVIDER_ONE, "good.test")];
    let from = format!("{LOU} <lou@good.test>");
    let body = wrapped_lines().join("\r\n");
    let raw = mail(&v, &from, USER_ONE, S_WRAPPED, ago_hours(2), "wrapped@good.test", &plain(&body));
    one.deliver(USER_ONE, "INBOX", &raw, ago_hours(2));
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

/// The mail `deliver` puts on the server, fetched into the persona's store; the inbox open on its list, and a seam
/// read once, so that a test fails at once, saying so, while the seams are not given.
fn with_mail(tag: &str, deliver: fn(&ImapServer)) -> Fixture {
    let mut app = unlocked(tag);
    let ca = Ca::root("C-COMMS CM27 layout Test Root", "C-COMMS CM27 layout Test Authority");
    let one = app.rt.block_on(ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)));
    one.add_user(USER_ONE, PASSWORD);
    deliver(&one);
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
    assert!(until(&mut app, 300, |_| logouts(&one) > before), "setup: the fetch reached the account and ended");
    let held: usize = one.contents_snapshot().values().map(|(_, m)| m.len()).sum();
    assert!(until(&mut app, 300, |a| store(a).messages().len() == held), "setup: the fetch stored every message the server holds ({held})");
    quiet(&mut app, &one);
    frames(&mut app, 5);
    app.notice = None;
    app.key_pressed(&Key::Character("i".into()), Some("i"), ModifiersState::empty());
    frames(&mut app, 3);
    assert!(inbox_open(&app), "setup: `i` opens the inbox");
    // The fetch's sentences, held under « Fetch mail », go with the inbox's close (CM27): opened again, nothing but
    // « Fetch mail » is held at the top, and the view's top is under it.
    key(&mut app, NamedKey::Escape);
    frames(&mut app, 3);
    assert!(!inbox_open(&app), "setup: Escape closes the inbox");
    app.key_pressed(&Key::Character("i".into()), Some("i"), ModifiersState::empty());
    frames(&mut app, 3);
    assert!(inbox_open(&app), "setup: `i` opens the inbox again");
    let t = T::of(&mut app);
    assert!(t.statuses().is_empty(), "setup: no sentence is held under « {FETCH_MAIL} »: {:?}", t.statuses());
    let _ = counts(&app);
    Fixture { app, one }
}

// ======================================================================= the tree of the lists, as read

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
    /// The inbox's sentences said under « Fetch mail »: its status nodes.
    fn statuses(&self) -> Vec<String> {
        self.reachable()
            .into_iter()
            .filter(|id| self.role(*id) == AkRole::Status && self.node(*id).and_then(|n| n.live()).is_some_and(|l| l != Live::Off))
            .map(|id| self.spoken(id)).collect()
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

fn act(app: &mut App, id: NodeId, action: Action) {
    app.a11y_action(ActionRequest { action, target_tree: TreeId::ROOT, target_node: id, data: None });
    frames(app, 3);
}

fn inbox_bounds(app: &App) -> Rect {
    app.windows.iter().find(|w| matches!(w.content, WindowContent::Inbox(_))).map(|w| w.bounds).expect("the inbox is open")
}

fn inbox_open(app: &App) -> bool {
    app.windows.iter().any(|w| matches!(w.content, WindowContent::Inbox(_)))
}

fn body_of(app: &App) -> Rect {
    window_chrome(inbox_bounds(app)).2
}

fn flat(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ======================================================================= the gestures, given without a frame

/// The wheel turned `lines` lines down (negative: up) over the middle of the inbox's body.
fn wheel(app: &mut App, lines: f64) {
    let body = body_of(app);
    app.cursor = ((body.x0 + body.x1) * 0.5, (body.y0 + body.y1) * 0.5);
    app.wheel_turned(0.0, -lines);
}

fn key(app: &mut App, k: NamedKey) {
    app.mods = ModifiersState::empty();
    app.key_pressed(&Key::Named(k), None, ModifiersState::empty());
}

// ======================================================================= the frames, each read

/// One frame: the texts drawn in the inbox's window (those whose horizontal centre is in it and whose rectangle
/// meets it), and what the seams say of it: the layouts it made, the layouts kept.
fn raw_frame(app: &mut App) -> (Vec<DrawnText>, usize, usize) {
    let _ = take_drawn();
    app.build_scene(W, H);
    let b = inbox_bounds(app);
    let drawn = take_drawn()
        .into_iter()
        .filter(|d| {
            let cx = (d.rect.x0 + d.rect.x1) * 0.5;
            cx >= b.x0 && cx <= b.x1 && d.rect.y0 < b.y1 && d.rect.y1 > b.y0
        })
        .collect();
    let (laid, kept) = counts(app);
    (drawn, laid, kept)
}

/// What every frame since the message opened is held to.
struct Watch {
    /// The inbox window's height.
    window_h: f64,
    /// The distance between two body lines' tops, as the opening frame drew them.
    pitch: f64,
    frames: usize,
    most_laid: usize,
    most_kept: usize,
}

impl Watch {
    /// The lines three window heights hold (see the header).
    fn bound(&self) -> usize {
        (3.0 * self.window_h / self.pitch).ceil() as usize + SLACK
    }

    /// The lines a move of the view by `d` pixels brings near, and one more at the neighbourhood's edge.
    fn near_move(&self, d: f64) -> usize {
        (d.abs() / self.pitch).ceil() as usize + 2
    }

    fn check(&mut self, laid: usize, kept: usize, why: &str) {
        self.frames += 1;
        self.most_laid = self.most_laid.max(laid);
        self.most_kept = self.most_kept.max(kept);
        let b = self.bound();
        assert!(
            laid <= b,
            "CM27, « a line of an opened message is laid out only when it is in the view or near it, within a window's height above and below »: \
             frame {} ({why}) laid out {laid} lines; three window heights ({:.0} px each, a line every {:.1} px) hold at most {b}",
            self.frames,
            self.window_h,
            self.pitch
        );
        assert!(
            kept <= b,
            "CM27, « a line that leaves the view's neighbourhood lets its layout go »: after frame {} ({why}), {kept} layouts are kept; \
             three window heights ({:.0} px each, a line every {:.1} px) hold at most {b} lines",
            self.frames,
            self.window_h,
            self.pitch
        );
    }
}

/// A frame after a gesture: held to the bound.
fn frame(app: &mut App, w: &mut Watch, why: &str) -> Vec<DrawnText> {
    let (drawn, laid, kept) = raw_frame(app);
    w.check(laid, kept, why);
    drawn
}

/// `n` frames with nothing changed: each lays out none.
fn idle(app: &mut App, w: &mut Watch, n: usize, why: &str) -> Vec<DrawnText> {
    let mut last = Vec::new();
    for k in 0..n {
        let (drawn, laid, kept) = raw_frame(app);
        w.check(laid, kept, why);
        assert_eq!(
            laid,
            0,
            "CM27, « a line laid out is not laid out again while it stays near the view and the message, the window's width and the text's size stay the same »: \
             a frame with nothing changed lays out none; frame {} ({why}, {} of {n} with nothing changed) laid out {laid}",
            w.frames,
            k + 1
        );
        last = drawn;
    }
    last
}

/// How far the view moved between two frames: the farthest that a text drawn once in each, under « Fetch mail » in
/// the first, moved (what is held at the top does not move; what scrolls moves together); upward positive.
fn moved(before: &[DrawnText], after: &[DrawnText]) -> Option<f64> {
    let top = before.iter().find(|d| flat(&d.text) == FETCH_MAIL).map(|d| d.rect.y1).unwrap_or(f64::MIN);
    let once = |v: &[DrawnText]| {
        let mut m: HashMap<String, (usize, f64)> = HashMap::new();
        for d in v {
            let e = m.entry(flat(&d.text)).or_insert((0, d.rect.y0));
            e.0 += 1;
        }
        m.into_iter().filter(|(_, (n, _))| *n == 1).map(|(t, (_, y))| (t, y)).collect::<HashMap<_, _>>()
    };
    let (a, b) = (once(before), once(after));
    a.iter()
        .filter(|(_, y)| **y >= top - 0.5)
        .filter_map(|(t, y)| b.get(t).map(|y2| y - y2))
        .fold(None, |m: Option<f64>, d| Some(m.map_or(d, |m| if d.abs() > m.abs() { d } else { m })))
}

/// A frame after a move of the view: held to the bound, and laying out no more than the move brings near.
fn moved_frame(app: &mut App, w: &mut Watch, before: &[DrawnText], why: &str) -> Vec<DrawnText> {
    let (drawn, laid, kept) = raw_frame(app);
    w.check(laid, kept, why);
    let d = moved(before, &drawn).unwrap_or_else(|| panic!("setup: a text drawn once in both frames shows how far the view moved ({why})"));
    assert!(d.abs() > 0.5, "setup: the view moved ({why})");
    let most = w.near_move(d);
    assert!(
        laid <= most,
        "CM27, « a line laid out is not laid out again while it stays near the view […], two lines of the same text included »: \
         frame {} ({why}) moved the view {d:.1} px and laid out {laid} lines; a move of {d:.1} px brings at most {most} lines near (a line every {:.1} px)",
        w.frames,
        w.pitch
    );
    drawn
}

/// The distance between two body lines' tops in `drawn`.
fn pitch_of(drawn: &[DrawnText], is_body: &dyn Fn(&str) -> bool) -> Option<f64> {
    let mut ys: Vec<f64> = drawn.iter().filter(|d| is_body(&flat(&d.text))).map(|d| d.rect.y0).collect();
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
    ys.windows(2).map(|p| p[1] - p[0]).filter(|g| *g > 0.5).fold(None, |m: Option<f64>, g| Some(m.map_or(g, |m| m.min(g))))
}

/// Opens the message `subject` from Lou's entry by a screen reader's Click on its line. The first frame that draws
/// it is the opening frame: the pitch and the window's height are read from it, and it is held to the bound.
fn open_watched(app: &mut App, subject: &str, is_body: &dyn Fn(&str) -> bool) -> (Watch, Vec<DrawnText>) {
    let t = T::of(app);
    let entry = t.item_starting(LOU).unwrap_or_else(|| panic!("setup: Lou's entry:\n{}", t.dump()));
    act(app, entry, Action::Click);
    let t = T::of(app);
    assert!(t.button("Back").is_some(), "setup: Lou's entry opened:\n{}", t.dump());
    let line = t.item_holding(subject).unwrap_or_else(|| panic!("setup: the line of « {subject} »:\n{}", t.dump()));
    app.a11y_action(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: line, data: None });
    for _ in 0..100 {
        let (drawn, laid, kept) = raw_frame(app);
        if drawn.iter().any(|d| flat(&d.text) == HIDE) {
            let pitch = pitch_of(&drawn, is_body).expect("setup: the opening frame draws at least two lines of the body");
            let mut w = Watch { window_h: inbox_bounds(app).height(), pitch, frames: 0, most_laid: 0, most_kept: 0 };
            w.check(laid, kept, "the frame that opens the message");
            return (w, drawn);
        }
    }
    panic!("setup: the message « {subject} » opens: its « {HIDE} » is drawn");
}

/// A drag of the scrollbar's thumb from its centre to `to_y`, in twelve steps, each frame read.
fn drag_thumb(app: &mut App, w: &mut Watch, to_y: f64, why: &str) -> Vec<DrawnText> {
    drag_thumb_seeing(app, w, to_y, why, &mut |_, _, _| {})
}

/// The same drag, `each` given every frame's drawn texts, the watch and what the frame follows.
fn drag_thumb_seeing(app: &mut App, w: &mut Watch, to_y: f64, why: &str, each: &mut dyn FnMut(&[DrawnText], &Watch, &str)) -> Vec<DrawnText> {
    let t = inbox(app).scrollbar().unwrap_or_else(|| panic!("CM27: a scrollbar is drawn for a message longer than the window ({why})"));
    let (x, y) = ((t.x0 + t.x1) * 0.5, (t.y0 + t.y1) * 0.5);
    app.cursor = (x, y);
    app.pointer_pressed(x, y);
    let what = format!("{why}: the thumb pressed");
    let d = frame(app, w, &what);
    each(&d, w, &what);
    let steps = 12;
    for k in 1..=steps {
        let yy = y + (to_y - y) * k as f64 / steps as f64;
        app.pointer_moved(x, yy);
        let what = format!("{why}: the thumb dragged, step {k} of {steps}");
        let d = frame(app, w, &what);
        each(&d, w, &what);
    }
    app.pointer_released(x, to_y);
    let what = format!("{why}: the thumb released");
    let d = frame(app, w, &what);
    each(&d, w, &what);
    d
}

// ======================================================================= what is drawn, as before

/// The body's lines drawn as before (see the header): `pitch` apart; in the message's order when `order` gives
/// each line's place; and as many as the view holds when nothing but body lines is drawn under « Fetch mail ».
fn assert_drawn_as_before(app: &App, drawn: &[DrawnText], w: &Watch, is_body: &dyn Fn(&str) -> bool, order: Option<&HashMap<String, usize>>, when: &str) {
    let body = body_of(app);
    let fetch = drawn
        .iter()
        .find(|d| flat(&d.text) == FETCH_MAIL)
        .unwrap_or_else(|| panic!("CM27: « {FETCH_MAIL} » is held at the top and drawn ({when})"));
    let view_top = fetch.rect.y1;
    let mut lines: Vec<&DrawnText> = drawn.iter().filter(|d| is_body(&flat(&d.text))).collect();
    lines.sort_by(|a, b| a.rect.y0.partial_cmp(&b.rect.y0).unwrap());
    assert!(!lines.is_empty(), "CM27: the body's lines are drawn ({when})");
    for p in lines.windows(2) {
        let gap = p[1].rect.y0 - p[0].rect.y0;
        assert!(
            (gap - w.pitch).abs() <= 0.5,
            "CM27, the lines drawn as before ({when}): two body lines drawn one after the other stand {:.1} px apart, as at the opening; these stand {gap:.1} px apart",
            w.pitch
        );
        if let Some(o) = order {
            let (a, b) = (o.get(&flat(&p[0].text)), o.get(&flat(&p[1].text)));
            assert!(
                matches!((a, b), (Some(a), Some(b)) if *b == *a + 1),
                "CM27, the lines drawn as before ({when}): lines drawn one under the other are consecutive lines of the message, in order: {:?} then {:?}",
                a,
                b
            );
        }
    }
    // Anything else that meets the view (a part of the message, a button, the keys line), « Fetch mail » aside.
    let others = drawn.iter().any(|d| {
        let t = flat(&d.text);
        d.rect.y1 > view_top + 0.5 && d.rect.y0 < body.y1 && t != FETCH_MAIL && !is_body(&t)
    });
    if !others {
        let holds = ((body.y1 - view_top) / w.pitch).floor() as usize;
        assert!(
            lines.len() >= holds,
            "CM27, the lines drawn as before ({when}): a view of {:.0} px showing only the body draws at least {holds} of its lines; it draws {}",
            body.y1 - view_top,
            lines.len()
        );
    }
}

/// The keys line drawn whole inside the body: the view's end reached.
fn keys_line_whole(app: &App, drawn: &[DrawnText]) -> bool {
    let body = body_of(app);
    drawn.iter().any(|d| flat(&d.text).starts_with(KEYS_START) && d.rect.y0 >= body.y0 - 0.5 && d.rect.y1 <= body.y1 + 0.5)
}

fn drawn_text(drawn: &[DrawnText], text: &str) -> bool {
    drawn.iter().any(|d| flat(&d.text) == text)
}

fn drawn_starting(drawn: &[DrawnText], prefix: &str) -> bool {
    drawn.iter().any(|d| flat(&d.text).starts_with(prefix))
}

/// The message's top drawn again: its « From: » and « Hide on this device ».
fn assert_top_drawn(drawn: &[DrawnText], when: &str) {
    assert!(drawn_starting(drawn, FROM) && drawn_text(drawn, HIDE), "CM27, the scroll's reach ({when}): the message's top is drawn again, « {FROM}… » and « {HIDE} »");
}

/// The body's text in the tree, since C-TREE (ch. 12, TR4, TR6, TR7, spec v2.0.284; brought in line by a decision made by
/// Claude Fable 5.2, 2026-12-10, based on principles set by the project owner, 2026-11-14): the body's node holds its
/// lines as its children, in order, none over 1,000 characters (these lines are short, so a line is one piece). Under
/// the limit the pieces are `want` whole. Past it (TR6), the tree holds the part near the view: a sentence « Long text:
/// the part near the view is here, lines {first} to {last} of {all}. … » before it, the pieces lines `first` to `last`
/// of `want`, fewer than all of them, `{all}` the message's lines (a last empty line may count), « More text comes
/// before: Page Up. » just before the part when it does not start at line 1, and « More text follows: Page Down. »
/// just after it while text follows: the rest is reached by moving.
fn assert_tree_holds_body(app: &mut App, want: &[&str], when: &str) {
    use super::c_tree_tests::{sentence_numbers, COMES_BEFORE, FOLLOWS, PIECE_MAX, SENTENCE_START};
    let up = app.build_a11y_tree();
    let nodes: HashMap<NodeId, &accesskit::Node> = up.nodes.iter().map(|(i, n)| (*i, n)).collect();
    let text = |id: &NodeId| nodes.get(id).and_then(|n| n.value().or(n.label())).map(flat).unwrap_or_default();
    let root = up.tree.as_ref().map(|t| t.root).unwrap_or(NodeId(0));
    let (mut order, mut seen, mut stack) = (Vec::new(), std::collections::HashSet::new(), vec![root]);
    while let Some(id) = stack.pop() {
        if !seen.insert(id) {
            continue;
        }
        if let Some(n) = nodes.get(&id) {
            order.push(id);
            stack.extend(n.children().iter().rev().copied());
        }
    }
    let first_line = flat(want[0]);
    let leaf = order.iter().copied().find(|id| nodes[id].children().is_empty() && text(id) == first_line).unwrap_or_else(|| {
        panic!("CM27 and C-TREE TR4, the body's text in the tree ({when}): the body's node holds its lines as pieces; no piece says its first line « {first_line} »")
    });
    let parent = order.iter().copied().find(|id| nodes[id].children().contains(&leaf)).expect("the body's node");
    let is_tree_line = |s: &str| s.starts_with(SENTENCE_START.trim()) || s == FOLLOWS || s == COMES_BEFORE;
    let kids: Vec<NodeId> = nodes[&parent].children().iter().copied().filter(|c| nodes.contains_key(c) && !is_tree_line(&text(c))).collect();
    let pieces: Vec<String> = kids.iter().map(text).collect();
    let long = pieces.iter().filter(|p| p.chars().count() > PIECE_MAX).count();
    assert_eq!(long, 0, "C-TREE TR4 ({when}): no piece of the body holds more than 1,000 characters");
    let want: Vec<String> = want.iter().map(|w| flat(w)).collect();
    let sentence = order.iter().flat_map(|id| [nodes[id].label(), nodes[id].value(), nodes[id].description()].into_iter().flatten().map(str::to_string)).find(|s| s.trim().starts_with(SENTENCE_START));
    match sentence {
        None => assert!(
            pieces == want,
            "CM27 and C-TREE TR4, the body's text in the tree ({when}): the body's pieces, joined in order, are the body whole, its {} lines in order; the node holds {} pieces",
            want.len(),
            pieces.len()
        ),
        Some(said) => {
            let (first, last, all) = sentence_numbers(&said, "lines").unwrap_or_else(|| panic!("C-TREE TR7 ({when}): the sentence in lines, as the contract words it: « {said} »"));
            assert!(all == want.len() || all == want.len() + 1, "C-TREE TR7 ({when}): {{all}} is the message's {} lines: « {said} »", want.len());
            assert!(first >= 1 && last >= first && last <= want.len(), "C-TREE TR7 ({when}): the part's lines lie in the message: « {said} »");
            assert!(last - first + 1 < want.len(), "C-TREE TR6 ({when}): a sentence is said only while the text is held in part: « {said} »");
            assert!(
                pieces[..] == want[first - 1..last],
                "C-TREE TR6 ({when}): the part held is the message's lines {first} to {last}, in order: the node holds {} pieces",
                pieces.len()
            );
            let pos = |id: NodeId| order.iter().position(|x| *x == id);
            let (a, z) = (pos(kids[0]).unwrap(), pos(*kids.last().unwrap()).unwrap());
            let before = a > 0 && text(&order[a - 1]) == COMES_BEFORE;
            let after = order.get(z + 1).is_some_and(|id| text(id) == FOLLOWS);
            assert_eq!(before, first > 1, "C-TREE TR7 ({when}): « {COMES_BEFORE} » just before the part when text comes before it (line {first})");
            assert_eq!(after, last < want.len(), "C-TREE TR7 ({when}): « {FOLLOWS} » just after the part while text follows (line {last} of {}): the rest is reached by moving", want.len());
        }
    }
}

// ======================================================================= the view held still (v2.0.274)

/// The body's lines drawn in the view (meeting it, under « Fetch mail » and above the body's bottom), each with
/// its top, from the top down.
fn in_view(app: &App, drawn: &[DrawnText], is_body: &dyn Fn(&str) -> bool) -> Vec<(String, f64)> {
    let body = body_of(app);
    let top = drawn
        .iter()
        .find(|d| flat(&d.text) == FETCH_MAIL)
        .map(|d| d.rect.y1)
        .unwrap_or_else(|| panic!("CM27: « {FETCH_MAIL} » is held at the top and drawn"));
    let mut v: Vec<(String, f64)> = drawn
        .iter()
        .filter(|d| is_body(&flat(&d.text)) && d.rect.y1 > top + 0.5 && d.rect.y0 < body.y1 - 0.5)
        .map(|d| (flat(&d.text), d.rect.y0))
        .collect();
    v.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    v
}

fn short(v: &[(String, f64)]) -> Vec<(String, String)> {
    v.iter().map(|(t, y)| (t.chars().take(24).collect(), format!("{y:.1}"))).collect()
}

/// `n` frames with nothing changed, each compared with the frame before it (the first with `before`, the frame of
/// the last gesture, no input between them): the body's lines drawn in the view are the same lines, each drawn
/// where it was (half a pixel allowed). `each` is given every frame.
fn held_still(
    app: &mut App,
    w: &mut Watch,
    before: Vec<DrawnText>,
    n: usize,
    is_body: &dyn Fn(&str) -> bool,
    why: &str,
    each: &mut dyn FnMut(&[DrawnText], &Watch, &str),
) -> Vec<DrawnText> {
    let mut prev = before;
    for k in 0..n {
        let drawn = idle(app, w, 1, why);
        each(&drawn, w, why);
        let (a, b) = (in_view(app, &prev, is_body), in_view(app, &drawn, is_body));
        assert!(!a.is_empty(), "setup: lines of the body are drawn in the view ({why})");
        let same = a.len() == b.len() && a.iter().zip(&b).all(|((t1, y1), (t2, y2))| t1 == t2 && (y1 - y2).abs() <= 0.5);
        assert!(
            same,
            "CM27, « what is drawn in the view does not move when an estimate settles »: with nothing changed ({why}, frame {} of {n} after it), the lines drawn in the view stay where they were drawn: before {:?}, after {:?}",
            k + 1,
            short(&a),
            short(&b)
        );
        prev = drawn;
    }
    prev
}

/// The message's last line, once drawn at the bottom, drawn at every frame after.
struct Bottom {
    last: String,
    since: Option<usize>,
}

impl Bottom {
    fn see(&mut self, drawn: &[DrawnText], w: &Watch, why: &str) {
        match (drawn_text(drawn, &self.last), self.since) {
            (true, None) => self.since = Some(w.frames),
            (false, Some(f)) => panic!(
                "CM27, « scrolled to the bottom, the last line is drawn, and stays drawn while the last estimates settle »: drawn from frame {f}, the message's last line is not drawn at frame {} ({why})",
                w.frames
            ),
            _ => {}
        }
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
    cm27_a_message_of_200000_lines_of_the_same_text_opened_scrolled_to_its_end_and_back,
    cm27_lines_of_the_same_text_near_the_view_are_not_laid_out_again_when_it_moves_a_little,
    cm27_distinct_lines_scrolled_through_are_laid_out_as_they_come_near_and_let_go_as_they_leave,
    cm27_wrapped_lines_settling_above_the_view_leave_the_text_in_view_still_and_the_last_line_drawn_at_the_bottom,
);

mod scenarios {
    use super::*;

    fn same(s: &str) -> bool {
        s == SAME_LINE
    }

    /// The tests' item: 200,000 lines of the same text, opened, scrolled to the end and back by the wheel, Page
    /// Down and Page Up and the thumb. Every frame since the opening lays out, and keeps, no more than three window
    /// heights hold; each frame with nothing changed lays out none; the lines drawn, the scroll's reach and the
    /// body's text in the tree as before.
    pub(super) fn cm27_a_message_of_200000_lines_of_the_same_text_opened_scrolled_to_its_end_and_back() {
        let mut f = with_mail("cm27-layout-same", deliver_same);
        let app = &mut f.app;
        let (mut w, drawn) = open_watched(app, S_SAME, &same);
        assert_top_drawn(&drawn, "at the opening");
        let drawn = idle(app, &mut w, 3, "the message open at its top");
        assert_drawn_as_before(app, &drawn, &w, &same, None, "at the message's top");

        // The wheel, three lines at a time.
        for k in 0..20 {
            wheel(app, 3.0);
            frame(app, &mut w, &format!("the wheel down, turn {}", k + 1));
        }
        let drawn = idle(app, &mut w, 2, "after the wheel");
        assert_drawn_as_before(app, &drawn, &w, &same, None, "after the wheel");

        // Page Down.
        for k in 0..30 {
            key(app, NamedKey::PageDown);
            frame(app, &mut w, &format!("Page Down, press {}", k + 1));
        }
        let drawn = idle(app, &mut w, 2, "after Page Down");
        assert_drawn_as_before(app, &drawn, &w, &same, None, "after Page Down");

        // The thumb to the end.
        let body = body_of(app);
        drag_thumb(app, &mut w, body.y1 + 200.0, "to the end");
        let drawn = idle(app, &mut w, 2, "at the message's end");
        assert!(keys_line_whole(app, &drawn), "CM27, the scroll's reach: the thumb dragged below the body shows the view's end, the keys line drawn whole");
        assert!(drawn_text(&drawn, SAME_LINE), "CM27, the scroll's reach: at the view's end, the message's last lines are drawn");
        assert_drawn_as_before(app, &drawn, &w, &same, None, "at the message's end");

        // Back a little, by the wheel and Page Up, then the wheel to the end again.
        for k in 0..20 {
            wheel(app, -3.0);
            frame(app, &mut w, &format!("the wheel up from the end, turn {}", k + 1));
        }
        for k in 0..5 {
            key(app, NamedKey::PageUp);
            frame(app, &mut w, &format!("Page Up, press {}", k + 1));
        }
        let drawn = idle(app, &mut w, 2, "near the end, after Page Up");
        assert_drawn_as_before(app, &drawn, &w, &same, None, "near the end, after Page Up");
        let mut reached = false;
        for k in 0..200 {
            wheel(app, 3.0);
            let drawn = frame(app, &mut w, &format!("the wheel down to the end, turn {}", k + 1));
            if keys_line_whole(app, &drawn) {
                reached = true;
                break;
            }
        }
        assert!(reached, "CM27, the scroll's reach: the wheel reaches the view's end again, the keys line drawn whole");

        // The thumb back to the top.
        let body = body_of(app);
        drag_thumb(app, &mut w, body.y0 - 200.0, "back to the top");
        let drawn = idle(app, &mut w, 2, "back at the message's top");
        assert_top_drawn(&drawn, "the thumb dragged above the body");
        assert_drawn_as_before(app, &drawn, &w, &same, None, "back at the message's top");

        let want = vec![SAME_LINE; SAME_COUNT];
        assert_tree_holds_body(app, &want, "after the walk");
        eprintln!(
            "CM27 layout, 200,000 lines of the same text: {} frames read, at most {} lines laid out and {} layouts kept in one frame (bound {})",
            w.frames,
            w.most_laid,
            w.most_kept,
            w.bound()
        );
        done(f.app);
    }

    /// Lines of the same text, near the view, are not laid out again when the view moves by a wheel's line, down
    /// then up: each frame lays out no more lines than the move brings near; then a frame with nothing changed lays
    /// out none. The view's move is read from « Hide on this device », drawn once in each frame.
    pub(super) fn cm27_lines_of_the_same_text_near_the_view_are_not_laid_out_again_when_it_moves_a_little() {
        let mut f = with_mail("cm27-layout-same-little", deliver_same);
        let app = &mut f.app;
        let (mut w, _) = open_watched(app, S_SAME, &same);
        let mut before = idle(app, &mut w, 2, "the message open at its top");
        for k in 0..5 {
            wheel(app, 1.0);
            before = moved_frame(app, &mut w, &before, &format!("the wheel down one line, turn {}", k + 1));
        }
        for k in 0..5 {
            wheel(app, -1.0);
            before = moved_frame(app, &mut w, &before, &format!("the wheel up one line, turn {}", k + 1));
        }
        let drawn = idle(app, &mut w, 2, "after the small moves");
        assert_top_drawn(&drawn, "after moving down and back up as much");
        assert_drawn_as_before(app, &drawn, &w, &same, None, "after the small moves");
        done(f.app);
    }

    /// 3,000 lines that all differ, scrolled through by the wheel ten lines at a time: each frame lays out no more
    /// than its move brings near, and keeps no more than three window heights hold, so the lines the view left
    /// behind have let their layouts go; the lines drawn are consecutive and in order; the end is reached; the thumb
    /// back to the top draws the top again; the body's text in the tree as its pieces.
    pub(super) fn cm27_distinct_lines_scrolled_through_are_laid_out_as_they_come_near_and_let_go_as_they_leave() {
        let mut f = with_mail("cm27-layout-distinct", deliver_distinct);
        let app = &mut f.app;
        let lines = distinct_lines();
        let order: HashMap<String, usize> = lines.iter().enumerate().map(|(i, l)| (l.clone(), i)).collect();
        let is_body = |s: &str| order.contains_key(s);
        let (mut w, _) = open_watched(app, S_DISTINCT, &is_body);
        let mut before = idle(app, &mut w, 2, "the message open at its top");
        assert_drawn_as_before(app, &before, &w, &is_body, Some(&order), "at the message's top");

        let mut reached = false;
        for k in 0..2_000 {
            wheel(app, 10.0);
            let drawn = moved_frame(app, &mut w, &before, &format!("the wheel down ten lines, turn {}", k + 1));
            assert_drawn_as_before(app, &drawn, &w, &is_body, Some(&order), &format!("the wheel down ten lines, turn {}", k + 1));
            if keys_line_whole(app, &drawn) {
                reached = true;
                assert!(drawn_text(&drawn, lines.last().unwrap()), "CM27, the scroll's reach: at the view's end, the message's last line is drawn");
                break;
            }
            before = drawn;
        }
        assert!(reached, "CM27, the scroll's reach: the wheel reaches the view's end, the keys line drawn whole");
        let drawn = idle(app, &mut w, 2, "at the message's end");
        assert_drawn_as_before(app, &drawn, &w, &is_body, Some(&order), "at the message's end");

        let body = body_of(app);
        drag_thumb(app, &mut w, body.y0 - 200.0, "back to the top");
        let drawn = idle(app, &mut w, 2, "back at the message's top");
        assert_top_drawn(&drawn, "the thumb dragged above the body");
        assert_drawn_as_before(app, &drawn, &w, &is_body, Some(&order), "back at the message's top");

        let want: Vec<&str> = lines.iter().map(String::as_str).collect();
        assert_tree_holds_body(app, &want, "after the walk");
        eprintln!(
            "CM27 layout, 3,000 distinct lines: {} frames read, at most {} lines laid out and {} layouts kept in one frame (bound {})",
            w.frames,
            w.most_laid,
            w.most_kept,
            w.bound()
        );
        done(f.app);
    }

    /// v2.0.274: 400 lines that differ and wrap at the window's width, so a line's true height differs from a
    /// line's. The view is put in the middle by the thumb; a turn of the wheel down measures how far a turn moves the
    /// text where no line above the view comes near; then turn after turn up, lines above it come near and their
    /// heights settle, and each turn moves the text as far as the turn down did, the other way. After every gesture,
    /// frames with nothing changed draw the lines in the view where they were. Then the thumb below the body: the last
    /// line is drawn, and from the first frame that draws it, at every frame after (the rest of the drag, its
    /// release, the wheel and Page Down at the bottom, frames with nothing changed). Every frame is held to the
    /// bound of the other tests.
    pub(super) fn cm27_wrapped_lines_settling_above_the_view_leave_the_text_in_view_still_and_the_last_line_drawn_at_the_bottom() {
        let mut f = with_mail("cm27-layout-wrapped", deliver_wrapped);
        let app = &mut f.app;
        let lines = wrapped_lines();
        let order: HashMap<String, usize> = lines.iter().enumerate().map(|(i, l)| (l.clone(), i)).collect();
        let is_body = |s: &str| order.contains_key(s);
        let mut nothing = |_: &[DrawnText], _: &Watch, _: &str| {};
        let (mut w, drawn) = open_watched(app, S_WRAPPED, &is_body);
        let shown: Vec<usize> = drawn.iter().filter(|d| is_body(&flat(&d.text))).map(|d| d.lines).collect();
        assert!(!shown.is_empty() && shown.iter().all(|n| *n >= 2), "setup: each line of the message wraps at the window's width; drawn on {shown:?} lines");
        idle(app, &mut w, 1, "the message open at its top");

        // The view in the middle, by the thumb.
        let body = body_of(app);
        let at = drag_thumb(app, &mut w, (body.y0 + body.y1) * 0.5, "to the middle");
        let mut prev = held_still(app, &mut w, at, 3, &is_body, "in the middle, after the thumb", &mut nothing);
        let mid = in_view(app, &prev, &is_body);
        let first = order[&mid[0].0];
        assert!(
            first > 40 && first + 40 < WRAPPED_COUNT,
            "setup: the thumb puts the view in the middle, far from both ends; its first line is line {} of {WRAPPED_COUNT}",
            first + 1
        );

        // A turn down, where no line above the view comes near: how far a turn moves the text.
        wheel(app, 3.0);
        let down = frame(app, &mut w, "the wheel down three lines, in the middle");
        let d_ref = moved(&prev, &down).expect("setup: a text drawn in both frames shows how far the turn down moved the view");
        assert!(d_ref > 0.5, "setup: the wheel down moves the text up ({d_ref:.1} px)");
        prev = held_still(app, &mut w, down, 2, &is_body, "after the wheel down", &mut nothing);

        // Turn after turn up: lines above the view come near, their heights settle.
        for k in 0..8 {
            wheel(app, -3.0);
            let why = format!("the wheel up three lines, turn {}", k + 1);
            let up = frame(app, &mut w, &why);
            let d = moved(&prev, &up).unwrap_or_else(|| panic!("setup: a text drawn in both frames shows how far the view moved ({why})"));
            assert!(
                (d + d_ref).abs() <= 0.5,
                "CM27, « what is drawn in the view does not move when an estimate settles: the view stays held to its top line »: in the middle, a turn down moved the text {d_ref:.1} px up; {why} moved it {:.1} px down, not as far (lines above the view came near)",
                -d
            );
            prev = held_still(app, &mut w, up, 2, &is_body, &format!("after {why}"), &mut nothing);
        }

        // The bottom, by the thumb.
        let mut bottom = Bottom { last: lines.last().unwrap().clone(), since: None };
        let mut see = |d: &[DrawnText], w: &Watch, why: &str| bottom.see(d, w, why);
        let body = body_of(app);
        let released = drag_thumb_seeing(app, &mut w, body.y1 + 200.0, "to the bottom", &mut see);
        assert!(
            drawn_text(&released, lines.last().unwrap()),
            "CM27, « scrolled to the bottom, the last line is drawn »: the thumb dragged below the body and released, the message's last line is drawn"
        );
        let mut prev = held_still(app, &mut w, released, 3, &is_body, "at the bottom, after the thumb", &mut see);
        for k in 0..3 {
            wheel(app, 3.0);
            let why = format!("the wheel down at the bottom, turn {}", k + 1);
            prev = frame(app, &mut w, &why);
            see(&prev, &w, &why);
        }
        for k in 0..2 {
            key(app, NamedKey::PageDown);
            let why = format!("Page Down at the bottom, press {}", k + 1);
            prev = frame(app, &mut w, &why);
            see(&prev, &w, &why);
        }
        let _ = held_still(app, &mut w, prev, 5, &is_body, "at the bottom, after the wheel and Page Down", &mut see);
        eprintln!(
            "CM27 layout, 400 wrapped lines: {} frames read, at most {} lines laid out and {} layouts kept in one frame (bound {}); a turn of the wheel moved the text {d_ref:.1} px",
            w.frames,
            w.most_laid,
            w.most_kept,
            w.bound()
        );
        done(f.app);
    }
}
