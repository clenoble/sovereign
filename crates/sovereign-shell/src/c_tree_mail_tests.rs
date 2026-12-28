//! **The accessibility tree is built for a screen reader, not at every frame: an opened message** (spec ch. 12, C-TREE,
//! TR1 to TR7, v0.0.15, spec v2.0.284; with ch. 13, CM27, an opened message's lines, and ch. 12, C-READ RD2 and RD3).
//! The guarantees, the seams and the readings are in the header of `c_tree_tests.rs`, whose seams, screen reader and
//! readings these tests use; this file holds what needs mail.
//!
//! A real, headless `App` whose mail is fetched from the mail engine's recording IMAP server on loopback, behind the
//! persona's gate, as `c_comms_cm27_layout_tests.rs` fetches it (its fixture is copied here, reduced); a thread and two
//! documents on the desktop, a document's window and the Chat open below the inbox; the message opened by a screen
//! reader's Click on its entry and its line; the view moved by Page Up and Page Down, the arrows, the wheel and a
//! screen reader's « scroll into view »; what is drawn read in the record of drawn text (`text::take_drawn`). Nothing
//! drives or captures the desktop.
//!
//! **Each test is one launch of this binary in a child process, on a temporary profile of its own**
//! (`SOVEREIGN_DATA_DIR`), as CM27's tests are.
//!
//! **Readings of this file** (beyond those of `c_tree_tests.rs`; the implementer may report one as wrong, not edit it):
//! - **The message's lines** are « Line 0000123 of … »: a line is told by its number. A piece of a message is a line,
//!   or a part of a line longer than 1,000 characters (TR4).
//! - **« The pieces in view »**: every body line drawn in the inbox's window, under « Fetch mail » and above the body's
//!   bottom, is held. **The view's lines** are those lines; the part's « middle » is read on line numbers (every line
//!   of the 6 MB message has the same length).
//! - **« Page Down to the end »**: the message is too long for every page to be read in a bounded time (about 6,000
//!   pages); the view is brought near the end by the wheel, then Page Down to the end, each step read; Page Up back
//!   twenty pages, each step read. The end is reached when the message's last line is drawn.
//! - **TR1's « a key, a click and a received reply between them do what they did »**: Page Down moves the view (a
//!   later line is drawn at the top); a click on the Chat brings it on top, a click on the inbox brings the inbox back;
//!   the reply is in the Chat; Tab moves the inbox's focus, and TR2's start finds the focus there.
//! - **A message opened where another of the same length was** (TR4, TR5): two notices of one template whose lines
//!   have the same lengths and differ by a code; the switch, Backspace, the arrows and Enter, is given before the next
//!   frame (the arrows always move the focus, down then up when it is already on the line: Enter before a frame acts on
//!   a line the keys moved to, not on one the last frame did not draw). « Sent again » is read in that frame's updates:
//!   every piece the body's node holds after it is among them. Whether the new body reuses the old one's address is
//!   read through `Opened::body` and written to the log, not asserted: the allocator decides it.
//! - **TR2's « every window's root »**: the tree a v0.0.14 frame gives names the window on top and counts the others
//!   (« 2 more window(s) open »); its root is the shell's window, the inbox's pane under it.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A test
//! that looks wrong is reported, not worked around.

#![allow(dead_code)]

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use accesskit::{Action, NodeId, Role};
use chrono::{DateTime, Utc};
use sovereign_ai::docs_host::{new_user_document, testing};
use sovereign_comms::gate::{ConsentStore, GateConfig, PinnedProvider, Resolver, Roots, Server, Timeouts};
use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailCredentials, MailStore, PasswordChoice};
use sovereign_comms::EmailAccountConfig;
use sovereign_core::auth::PersonaKind;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::Thread;
use sovereign_db::GraphDB;
use vello::kurbo::Rect;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::c_tree_tests::{
    first_difference, key, limit, named, no_space, piece_len, read_part, sentence_numbers, sr, text_of, Part, Reader, COMES_BEFORE, FOLLOWS,
    PIECE_MAX, SENTENCE_START,
};
use super::first_run_tests::{launch, profile, shut_runtime, CHILD_VAR, H, W};
use super::{App, WindowContent, WindowKind};
use crate::gate_support::{Ca, LOOPBACK};
use crate::imap_server::ImapServer;
use crate::mail_inbox::MailInbox;
use crate::panels::{window_chrome, ChatMsg, Role as ChatRole};
use crate::text::{take_drawn, DrawnText};

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= the words

const FETCH_MAIL: &str = "Fetch mail";
const HIDE: &str = "Hide on this device";

// ======================================================================= the fixture's mail (invented)

const HOST_ONE: &str = "imap.one.test";
const USER_ONE: &str = "person@one.test";
const PROVIDER_ONE: &str = "mx.one.test";
const PASSWORD: &str = "app-password-for-the-c-tree-tests";

const LOU: &str = "Lou";
const S_BIG: &str = "A very long message";
const S_UNDER: &str = "Two thousand lines";

/// The 6 MB message's body: at least 6 MB, and at least twice the limit and 100,000 characters.
fn big_bytes() -> usize {
    (6 * 1024 * 1024).max(2 * limit() + 100_000)
}

/// Line `i` (from 1) of a message: 49 characters.
fn line(i: usize) -> String {
    format!("Line {i:07} of the long message, read in the tree.")
}

/// The number of a message's line, if `s` is one.
fn line_no(s: &str) -> Option<usize> {
    let t = s.trim().strip_prefix("Line ")?;
    let d = t.get(0..7)?;
    if !d.bytes().all(|b| b.is_ascii_digit()) || !t[7..].starts_with(" of the long message") {
        return None;
    }
    d.parse().ok()
}

fn is_line(s: &str) -> bool {
    line_no(s).is_some()
}

/// The lines of the 6 MB message.
fn big_count() -> usize {
    big_bytes() / 51 + 1
}

/// The message of 2,000 lines under the limit, its 1,000th a line of 2,500 characters with spaces.
fn under_lines() -> Vec<String> {
    (1..=2000)
        .map(|i| {
            if i == 1000 {
                let mut s = String::from("Wide");
                while s.len() < 2_500 {
                    s.push_str(" wordings");
                }
                s.truncate(2_500);
                s
            } else {
                line(i)
            }
        })
        .collect()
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

fn deliver(one: &ImapServer, subject: &str, id: &str, lines: &[String]) {
    let v = vec![verified_by(PROVIDER_ONE, "good.test")];
    let from = format!("{LOU} <lou@good.test>");
    let raw = mail(&v, &from, USER_ONE, subject, ago_hours(2), id, &plain(&lines.join("\r\n")));
    one.deliver(USER_ONE, "INBOX", &raw, ago_hours(2));
}

fn deliver_big(one: &ImapServer) {
    let lines: Vec<String> = (1..=big_count()).map(line).collect();
    deliver(one, S_BIG, "big@good.test", &lines);
}

fn deliver_under(one: &ImapServer) {
    deliver(one, S_UNDER, "under@good.test", &under_lines());
}

const S_WRAPPED: &str = "Long paragraphs";
/// The lines of the message whose heights settle.
const WRAPPED_COUNT: usize = 200;
/// The line whose piece the settling test watches: far below the view when the message opens.
const WATCHED: usize = 120;

/// Line `i` (from 1) of the message whose lines wrap: « Paragraph 0001 » and 36 words of eleven letters, about 450
/// characters, none over 1,000 (so none is cut), wider than the inbox's window (as CM27's tests make them).
fn wrapped_line(i: usize) -> String {
    let word = |k: usize| {
        let mut n = k;
        let mut five = [b'a'; 5];
        for c in (0..5).rev() {
            five[c] = b'a' + (n % 26) as u8;
            n /= 26;
        }
        format!("wp{}ings", std::str::from_utf8(&five).unwrap())
    };
    format!("Paragraph {i:04} {}", (0..36).map(|k| word(i * 40 + k)).collect::<Vec<_>>().join(" "))
}

fn wrapped_lines() -> Vec<String> {
    (1..=WRAPPED_COUNT).map(wrapped_line).collect()
}

/// The number of a wrapped line, if `s` is one.
fn wrapped_no(s: &str) -> Option<usize> {
    let t = s.trim().strip_prefix("Paragraph ")?;
    let d = t.get(0..4)?;
    if !d.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    d.parse().ok()
}

fn is_wrapped(s: &str) -> bool {
    wrapped_no(s).is_some()
}

fn deliver_wrapped(one: &ImapServer) {
    deliver(one, S_WRAPPED, "wrapped@good.test", &wrapped_lines());
}

const S_NOTICE_A: &str = "Code notice one";
const S_NOTICE_B: &str = "Code notice two";
/// The lines of the two notices.
const NOTICE_LINES: usize = 200;

/// The body of a notice whose code is `code` (four digits): the same template, so that two notices have the same
/// length and the same lines, their texts differing by the code only.
fn notice_lines(code: &str) -> Vec<String> {
    assert_eq!(code.len(), 4, "setup: a code of four digits");
    (1..=NOTICE_LINES).map(|i| format!("Notice line {i:04}: your code is {code}, and the rest of the line stays the same.")).collect()
}

const CODE_A: &str = "4821";
const CODE_B: &str = "9375";

fn deliver_notices(one: &ImapServer) {
    deliver(one, S_NOTICE_A, "notice-a@good.test", &notice_lines(CODE_A));
    let v = vec![verified_by(PROVIDER_ONE, "good.test")];
    let from = format!("{LOU} <lou@good.test>");
    let raw = mail(&v, &from, USER_ONE, S_NOTICE_B, ago_hours(3), "notice-b@good.test", &plain(&notice_lines(CODE_B).join("\r\n")));
    one.deliver(USER_ONE, "INBOX", &raw, ago_hours(3));
}

fn is_notice(s: &str) -> bool {
    s.trim().starts_with("Notice line ")
}

/// The opened message's subject and its body's address and length, as the inbox holds them.
fn opened_body(app: &App) -> Option<(usize, usize)> {
    inbox(app).opened.as_ref().map(|o| (o.body.as_ptr() as usize, o.body.len()))
}

/// From an opened message: Backspace back to its line, the arrows to the line of `subject`, Enter: all before the next
/// frame. Where the focus lands after Backspace is read in the inbox's own tree.
fn switch_to(app: &mut App, subject: &str) {
    key(app, Key::Named(NamedKey::Backspace), ModifiersState::empty());
    let own = inbox(app).accessibility_tree();
    let items: Vec<(NodeId, String)> = own
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::ListItem)
        .map(|(id, n)| (*id, [n.label(), n.description()].into_iter().flatten().collect::<Vec<_>>().join(" ")))
        .collect();
    let at = items.iter().position(|(id, _)| *id == own.focus).unwrap_or_else(|| panic!("setup: after Backspace the focus is on a line of the list: {items:?}"));
    let to = items.iter().position(|(_, t)| t.contains(subject)).unwrap_or_else(|| panic!("setup: the line of « {subject} » is in the list: {items:?}"));
    // The focus is moved by the arrows even when it is already on the line (down then up, or up then down): Enter
    // before a frame acts on a line the keys moved to, not on one the last frame did not draw (CM27).
    let path: Vec<NamedKey> = if to > at {
        vec![NamedKey::ArrowDown; to - at]
    } else if to < at {
        vec![NamedKey::ArrowUp; at - to]
    } else if to + 1 < items.len() {
        vec![NamedKey::ArrowDown, NamedKey::ArrowUp]
    } else {
        vec![NamedKey::ArrowUp, NamedKey::ArrowDown]
    };
    for k in path {
        key(app, Key::Named(k), ModifiersState::empty());
    }
    key(app, Key::Named(NamedKey::Enter), ModifiersState::empty());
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
        timeouts: Timeouts { resolve: Duration::from_secs(2), connect: Duration::from_secs(10), read: Duration::from_secs(120) },
        allow_loopback_for_tests: true,
        ..GateConfig::builtin()
    }
}

fn done(mut app: App) {
    shut_runtime(&mut app);
    std::mem::forget(app);
}

/// Frames of the full build's drawing only, for the setup (before any screen reader).
fn plain_frames(app: &mut App, n: usize) {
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

const DOC_AT: Rect = Rect::new(20.0, 40.0, 480.0, 400.0);
const CHAT_AT: Rect = Rect::new(20.0, 420.0, 480.0, 780.0);
const INBOX_AT: Rect = Rect::new(500.0, 40.0, 1260.0, 780.0);

/// An unlocked shell with a thread and two documents on the desktop, the first open in its window, the Chat open
/// above it.
fn unlocked(tag: &str) -> App {
    let mut app = App::new();
    app.test_view = Some((W, H));
    let store: Arc<EncryptedGraphDB> = app.rt.block_on(testing::encrypted_memory_store(tag));
    let thread = app.rt.block_on(store.create_thread(Thread::new("Notes".into(), String::new()))).unwrap().id_string().unwrap();
    app.account_key = Some(testing::account_key());
    app.db = Some(store.clone() as Arc<dyn GraphDB>);
    app.persona = Some(PersonaKind::Primary);
    app.install_document_service(store);
    if let Some(task) = app.migration_task.take() {
        let _ = app.rt.block_on(task);
    }
    app.wizard = None;
    app.locked = false;
    let docs = app.docs.clone().expect("the document service");
    let first = app.rt.block_on(docs.create(new_user_document("Orchard notes", &thread, "Pruning in March.\nApples in October."))).unwrap().id;
    app.rt.block_on(docs.create(new_user_document("Garden notes", &thread, "Beans along the fence."))).unwrap();
    app.load_workspace_now();
    plain_frames(&mut app, 3);
    app.notice = None;
    app.delete_notice = None;
    app.windows.clear();
    let ci = app.cards.iter().position(|c| c.id == first).expect("setup: the first document's card");
    app.open_doc_window(ci);
    let i = app.windows.len() - 1;
    app.windows[i].bounds = DOC_AT;
    app.focus_or_toggle(WindowKind::Chat);
    let i = app.windows.len() - 1;
    app.windows[i].bounds = CHAT_AT;
    if let WindowContent::Chat(c) = &mut app.windows[i].content {
        c.msgs = vec![
            ChatMsg { role: ChatRole::User, text: "What did I write about the orchard?".into() },
            ChatMsg { role: ChatRole::Assistant, text: "You wrote two notes about the orchard.".into() },
        ];
        c.pending = false;
    }
    plain_frames(&mut app, 2);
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
        plain_frames(app, 1);
        std::thread::sleep(Duration::from_millis(15));
        let now = logouts(one);
        if now != last {
            last = now;
            since = Instant::now();
        }
    }
}

fn inbox_open(app: &App) -> bool {
    app.windows.iter().any(|w| matches!(w.content, WindowContent::Inbox(_)))
}

fn inbox_on_top(app: &App) -> bool {
    matches!(app.windows.last().map(|w| &w.content), Some(WindowContent::Inbox(_)))
}

fn chat_on_top(app: &App) -> bool {
    matches!(app.windows.last().map(|w| &w.content), Some(WindowContent::Chat(_)))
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

fn inbox_bounds(app: &App) -> Rect {
    app.windows.iter().find(|w| matches!(w.content, WindowContent::Inbox(_))).map(|w| w.bounds).expect("the inbox is open")
}

fn body_of(app: &App) -> Rect {
    window_chrome(inbox_bounds(app)).2
}

struct Fixture {
    app: App,
    one: ImapServer,
}

/// The mail `deliver` puts on the server, fetched into the persona's store; the inbox open on top of the desktop, on
/// its list, at `INBOX_AT`. Nothing has asked for the tree yet.
fn with_mail(tag: &str, deliver: fn(&ImapServer)) -> Fixture {
    let mut app = unlocked(tag);
    let ca = Ca::root("C-TREE Test Root", "C-TREE Test Authority");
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
    plain_frames(&mut app, 5);
    app.notice = None;
    // Opened, closed and opened again, so that the fetch's sentences have gone with the first close (CM27).
    app.focus_or_toggle(WindowKind::Inbox);
    plain_frames(&mut app, 3);
    assert!(inbox_on_top(&app), "setup: the inbox opens on top");
    app.focus_or_toggle(WindowKind::Inbox);
    plain_frames(&mut app, 3);
    assert!(!inbox_open(&app), "setup: the inbox closes");
    app.focus_or_toggle(WindowKind::Inbox);
    let i = app.windows.len() - 1;
    app.windows[i].bounds = INBOX_AT;
    plain_frames(&mut app, 3);
    assert!(inbox_on_top(&app), "setup: the inbox opens on top again");
    Fixture { app, one }
}

/// The fixture of [`with_mail`], with sending on as a test sets it itself (C-SEND SN1's seam), so that an opened
/// message offers « Reply ». Nothing is sent: the port is never reached.
fn with_mail_sending_on(tag: &str, deliver: fn(&ImapServer)) -> Fixture {
    let mut app = unlocked(tag);
    let ca = Ca::root("C-TREE Test Root", "C-TREE Test Authority");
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
    app.switch_sending_on_for_tests(1, &[]);
    app.install_mail_host();
    assert!(app.mail_host_installed(), "setup: mail is on, the persona's mail host is installed");
    let before = logouts(&one);
    app.fetch_mail();
    assert!(until(&mut app, 300, |_| logouts(&one) > before), "setup: the fetch reached the account and ended");
    let held: usize = one.contents_snapshot().values().map(|(_, m)| m.len()).sum();
    assert!(until(&mut app, 300, |a| store(a).messages().len() == held), "setup: the fetch stored every message the server holds ({held})");
    quiet(&mut app, &one);
    plain_frames(&mut app, 5);
    app.notice = None;
    app.focus_or_toggle(WindowKind::Inbox);
    plain_frames(&mut app, 3);
    assert!(inbox_on_top(&app), "setup: the inbox opens on top");
    app.focus_or_toggle(WindowKind::Inbox);
    plain_frames(&mut app, 3);
    assert!(!inbox_open(&app), "setup: the inbox closes");
    app.focus_or_toggle(WindowKind::Inbox);
    let i = app.windows.len() - 1;
    app.windows[i].bounds = INBOX_AT;
    plain_frames(&mut app, 3);
    assert!(inbox_on_top(&app), "setup: the inbox opens on top again");
    Fixture { app, one }
}

// ======================================================================= what is drawn

fn flat(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// One frame with the screen reader `on`, and the texts drawn in the inbox's window.
fn drawn_frame(app: &mut App, r: &mut Reader, on: bool) -> (super::c_tree_tests::Frame, Vec<DrawnText>) {
    let _ = take_drawn();
    let f = r.frame(app, on);
    let b = inbox_bounds(app);
    let drawn = take_drawn()
        .into_iter()
        .filter(|d| {
            let cx = (d.rect.x0 + d.rect.x1) * 0.5;
            cx >= b.x0 && cx <= b.x1 && d.rect.y0 < b.y1 && d.rect.y1 > b.y0
        })
        .collect();
    (f, drawn)
}

/// The message's lines drawn in the view (under « Fetch mail », above the body's bottom), each with its rectangle,
/// from the top down.
fn view_lines(app: &App, drawn: &[DrawnText]) -> Vec<(usize, Rect)> {
    let body = body_of(app);
    let top = drawn.iter().find(|d| flat(&d.text) == FETCH_MAIL).map(|d| d.rect.y1).unwrap_or(body.y0);
    let mut v: Vec<(usize, Rect)> = drawn
        .iter()
        .filter(|d| d.rect.y1 > top + 0.5 && d.rect.y0 < body.y1 - 0.5)
        .filter_map(|d| line_no(&flat(&d.text)).map(|n| (n, d.rect)))
        .collect();
    v.sort_by(|a, b| a.1.y0.partial_cmp(&b.1.y0).unwrap());
    v
}

/// Opens the message `subject` from Lou's entry by a screen reader's Click on its line, the screen reader running;
/// the frames until the message is drawn.
fn open_by_reader(app: &mut App, r: &mut Reader, subject: &str) -> Vec<DrawnText> {
    r.frames(app, 2);
    let s = r.snap();
    let entry = s
        .order
        .iter()
        .copied()
        .find(|id| r.node(*id).is_some_and(|n| n.role() == Role::ListItem) && r.text(*id).starts_with(LOU))
        .unwrap_or_else(|| panic!("setup: Lou's entry in the tree:\n{}", r.dump()));
    sr(app, entry, Action::Click);
    r.frames(app, 3);
    let s = r.snap();
    let item = s
        .order
        .iter()
        .copied()
        .find(|id| {
            r.node(*id).is_some_and(|n| n.role() == Role::ListItem) && {
                let n = r.node(*id).unwrap();
                [n.label(), n.description()].into_iter().flatten().any(|t| t.contains(subject))
            }
        })
        .unwrap_or_else(|| panic!("setup: the line of « {subject} » in the tree:\n{}", r.dump()));
    sr(app, item, Action::Click);
    for _ in 0..200 {
        let (_, drawn) = drawn_frame(app, r, true);
        if drawn.iter().any(|d| flat(&d.text) == HIDE) {
            r.frames(app, 2);
            let (_, drawn) = drawn_frame(app, r, true);
            return drawn;
        }
    }
    panic!("setup: the message « {subject} » opens: its « {HIDE} » is drawn");
}

/// The keys line drawn whole inside the body: the view's end reached.
fn last_line_drawn(drawn: &[DrawnText], n: usize) -> bool {
    drawn.iter().any(|d| line_no(&flat(&d.text)) == Some(n))
}

fn wheel(app: &mut App, lines: f64) {
    let body = body_of(app);
    app.cursor = ((body.x0 + body.x1) * 0.5, (body.y0 + body.y1) * 0.5);
    app.wheel_turned(0.0, -lines);
}

fn click(app: &mut App, x: f64, y: f64) {
    app.cursor = (x, y);
    app.pointer_pressed(x, y);
    app.pointer_released(x, y);
}

// ======================================================================= TR6 and TR7 for a message

/// What TR6 and TR7 ask of a message held in part (see the readings), at one step.
struct MsgWatch {
    all: usize,
    limit: usize,
}

impl MsgWatch {
    /// The part held at this step, checked against the lines drawn in the view; (first, last) line held.
    fn check(&self, app: &App, r: &Reader, drawn: &[DrawnText], why: &str) -> (usize, usize) {
        let s = r.snap();
        let part = read_part(r, &s, &is_line).unwrap_or_else(|| panic!("TR4 ({why}): the message's body node and its pieces are in the tree:\n{}", r.dump()));
        let held = part.held_chars();
        assert!(held <= self.limit + PIECE_MAX, "TR6 ({why}): « the text in the tree never longer than the limit and one piece »: {held} characters held, the limit {}", self.limit);
        // An empty last line, if the message's body ends with a line break, may be a piece of its own.
        let nums: Vec<usize> = part.texts.iter().filter(|t| !t.trim().is_empty()).map(|t| line_no(t).unwrap_or(0)).collect();
        assert!(!nums.is_empty() && nums.iter().all(|n| *n > 0), "TR4 ({why}): every piece held is a line of the message");
        assert!(nums.windows(2).all(|w| w[1] == w[0] + 1), "TR6 ({why}): the lines held are consecutive, in order");
        let (p0, p1) = (nums[0], *nums.last().unwrap());
        assert!(p1 - p0 + 1 < self.all, "TR6 ({why}): a message longer than the limit is held in part: lines {p0} to {p1} of {}", self.all);
        let view = view_lines(app, drawn);
        assert!(!view.is_empty(), "setup ({why}): lines of the message are drawn in the view");
        let (v0, v1) = (view[0].0, view[view.len() - 1].0);
        assert!(
            p0 <= v0 && v1 <= p1,
            "TR6 ({why}): « the pieces in view » are held: lines {v0} to {v1} are drawn in the view, lines {p0} to {p1} are held"
        );
        if p0 > 1 && p1 < self.all {
            let (before, after) = (v0 - p0, p1 - v1);
            let both = before + after;
            assert!(before * 4 >= both && after * 4 >= both, "TR6 ({why}): « the view's pieces in its middle »: {before} lines held before the view, {after} after");
        }
        let (_, said) = part.sentence.clone().unwrap_or_else(|| panic!("TR7 ({why}): while a text is held in part, its node says so before its pieces:\n{}", r.dump()));
        let (first, last, all) = sentence_numbers(&said, "lines").unwrap_or_else(|| panic!("TR7 ({why}): the sentence for a message, in lines, as the contract words it: « {said} »"));
        assert!(all == self.all || all == self.all + 1, "TR7 ({why}): {{all}} is the message's lines, {}: « {said} »", self.all);
        assert_eq!((first, last), (p0, p1), "TR7 ({why}): {{first}} and {{last}} are the first and last lines held, {p0} and {p1}: « {said} »");
        assert_eq!(part.sentences, 1, "TR7 ({why}): one sentence in the tree");
        assert_eq!(part.before_line, p0 > 1, "TR7 ({why}): « More text comes before: Page Up. » just before the first piece when text comes before (line {p0} first held)");
        assert_eq!(part.after_line, p1 < self.all, "TR7 ({why}): « More text follows: Page Down. » just after the last piece when text follows (line {p1} last held)");
        assert_eq!(part.edge_lines, usize::from(p0 > 1) + usize::from(p1 < self.all), "TR7 ({why}): the edge lines only at the part's edges");
        (p0, p1)
    }

    /// A move, its frames, the step read; nothing of TR7 heard.
    fn step(&self, app: &mut App, r: &mut Reader, g: &dyn Fn(&mut App), why: &str) -> ((usize, usize), Vec<DrawnText>) {
        let at = r.heard.len();
        g(app);
        r.frames(app, 2);
        let (_, drawn) = drawn_frame(app, r, true);
        for h in &r.heard[at..] {
            assert!(h.name != FOLLOWS && h.name != COMES_BEFORE, "TR7 ({why}): the edge lines « are not announced by themselves »: heard « {} »", h.name);
            assert!(!h.name.contains(SENTENCE_START.trim()), "TR7 ({why}): the sentence « is said once when the text opens, not at each move »: heard « {} »", h.name);
        }
        (self.check(app, r, &drawn, why), drawn)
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
    tr1_tr2_a_hundred_frames_without_a_screen_reader_then_one_that_starts,
    tr4_tr5_a_message_of_2000_lines_reaches_the_tree_in_pieces_each_built_once,
    tr4_tr5_heights_that_settle_send_the_near_pieces_again_with_their_place_and_build_none,
    tr6_tr7_a_6_mb_message_holds_the_part_near_the_view_and_follows_the_keys_the_wheel_and_scroll_into_view,
    tr4_tr5_a_message_opened_where_another_of_the_same_length_was_is_in_the_tree_with_its_own_text,
    tr5_a_dialog_cancelled_over_an_opened_message_leaves_the_tree_whole_and_the_message_in_it,
    tr5_a_dialog_closed_by_esc_over_an_opened_message_leaves_the_tree_whole_and_the_message_in_it,
    tr5_the_compose_window_closed_over_an_opened_message_leaves_the_tree_whole_and_the_message_in_it,
    tr5_another_window_on_top_then_the_inbox_back_leaves_the_tree_whole_and_the_message_in_it,
);

mod scenarios {
    use super::*;

    /// TR4 and TR5, a message opened where another of the same length was: two notices of one template, 200 lines
    /// each, the same lengths line for line, their texts differing by a code on every line. A screen reader running,
    /// notice A opened by its Click; then twenty switches, B, A, B…, each by Backspace, the arrows and Enter, all
    /// before the next frame, so that one body is freed and the other made between two frames. After each switch's
    /// first frame: the frame sent every piece the body's node holds (each one's text changed), and the pieces, joined
    /// in order, are the opened message's lines. The body's address is read through the inbox (`Opened::body`) at each
    /// switch and the number of switches that put the new body where the previous one was is written to the log.
    pub(super) fn tr4_tr5_a_message_opened_where_another_of_the_same_length_was_is_in_the_tree_with_its_own_text() {
        let (a, b) = (notice_lines(CODE_A), notice_lines(CODE_B));
        assert!(a.iter().zip(&b).all(|(x, y)| x.len() == y.len() && x != y), "setup: the two notices' lines have the same lengths and differ");
        assert!(a.join("\n").chars().count() <= limit(), "setup: a notice is under the limit");
        let Fixture { mut app, one } = with_mail("c-tree-same-length", deliver_notices);
        let mut r = Reader::new();
        open_by_reader(&mut app, &mut r, S_NOTICE_A);
        notice_in_tree(&r, &a, "notice A opened");
        let mut prev = opened_body(&app);
        let mut same_place = 0;
        for k in 0..20 {
            let (subject, want, code) = if k % 2 == 0 { (S_NOTICE_B, &b, CODE_B) } else { (S_NOTICE_A, &a, CODE_A) };
            let why = format!("switch {} to « {subject} »", k + 1);
            switch_to(&mut app, subject);
            let now = opened_body(&app);
            assert!(
                now.is_some() && inbox(&app).opened.as_ref().is_some_and(|o| o.body.contains(code)),
                "setup ({why}): Backspace, the arrows and Enter open the notice before the next frame"
            );
            if now.map(|x| x.0) == prev.map(|x| x.0) {
                same_place += 1;
            }
            let (f, _) = drawn_frame(&mut app, &mut r, true);
            let s = r.snap();
            let part = read_part(&r, &s, &is_notice).unwrap_or_else(|| panic!("TR4 ({why}): the body's node and its pieces are in the tree:\n{}", r.dump()));
            let sent: std::collections::HashSet<NodeId> = f.updates.iter().flat_map(|u| u.nodes.iter().map(|(id, _)| *id)).collect();
            let unsent = part.pieces.iter().filter(|p| !sent.contains(p)).count();
            assert_eq!(
                unsent,
                0,
                "TR5 ({why}): « sent again only when its text changes »: every line's text changed, and {unsent} of the {} pieces held were not sent by the switch's first frame ({same_place} switches so far put the new body where the previous one was)",
                part.pieces.len()
            );
            notice_in_tree(&r, want, &why);
            prev = now;
        }
        eprintln!("C-TREE, notices of the same length: {same_place} of 20 switches put the new body where the previous one was");
        drop(one);
        done(app);
    }

    /// The body's pieces, joined in order, are `want`'s lines (TR4: what the tree holds for an opened message is that
    /// message's text).
    fn notice_in_tree(r: &Reader, want: &[String], why: &str) {
        let s = r.snap();
        let part = read_part(r, &s, &is_notice).unwrap_or_else(|| panic!("TR4 ({why}): the body's node and its pieces are in the tree:\n{}", r.dump()));
        let got: Vec<String> = part.texts.iter().map(|t| flat(t)).filter(|t| !t.is_empty()).collect();
        let want: Vec<String> = want.iter().map(|w| flat(w)).collect();
        let wrong = got.iter().zip(&want).position(|(g, w)| g != w);
        assert!(
            got.len() == want.len() && wrong.is_none(),
            "TR4 ({why}): what the tree holds for an opened message is that message's text: {} pieces held for {} lines; first that differs: {:?}",
            got.len(),
            want.len(),
            wrong.map(|i| (got[i].clone(), want[i].clone()))
        );
    }

    /// TR4 and TR5 with heights that settle (the decision made by Claude Fable 5.2, 2026-12-10, based on principles
    /// set by the project owner, 2026-11-14): a message of 200 lines of about 440 characters, each wrapped on two rows
    /// or more, so that a line not yet laid out is counted by an estimated height until it comes near (CM27). The
    /// view is moved down by the wheel, three lines a turn, until line 120 is drawn in it; every frame on the way is
    /// read. Held: no frame builds a piece; every piece a frame sends was already held, keeps its text, has a place
    /// that changed, and lies in the view or near it (within the inbox window's height above or below its body, and
    /// 100 pixels for a piece that straddles the edge); line 120's piece, held from the opening far below the view, is
    /// sent again on the way, and once drawn its piece's box holds where it is drawn. Then, the message scrolled to its
    /// end and back so that nothing is left to settle, a scroll builds no piece and sends none.
    pub(super) fn tr4_tr5_heights_that_settle_send_the_near_pieces_again_with_their_place_and_build_none() {
        let lines = wrapped_lines();
        let body = lines.join("\n");
        assert!(body.chars().count() <= limit(), "setup: the message is under the limit ({} characters, the limit {})", body.chars().count(), limit());
        let Fixture { mut app, one } = with_mail("c-tree-settle", deliver_wrapped);
        let mut r = Reader::new();
        r.hearing = false;
        let drawn = open_by_reader(&mut app, &mut r, S_WRAPPED);
        assert!(
            drawn.iter().any(|d| wrapped_no(&flat(&d.text)).is_some() && d.lines >= 2),
            "setup: the message's lines are drawn on two rows or more, so that a one-row estimate is not their height"
        );
        let s = r.snap();
        let part = read_part(&r, &s, &is_wrapped).unwrap_or_else(|| panic!("TR4: the message's body is a text node with its pieces:\n{}", r.dump()));
        assert_eq!(part.pieces.len(), lines.len(), "TR4: under the limit, each of the {} lines is a piece", lines.len());
        let watched = part.pieces[WATCHED - 1];
        assert_eq!(wrapped_no(&r.text(watched)), Some(WATCHED), "setup: the piece watched is line {WATCHED}'s");
        let opening = r.node(watched).and_then(|n| n.bounds());
        let body_rect = body_of(&app);
        let watched_box = r.screen_box(&s, watched);
        assert!(
            watched_box.is_none_or(|b| b.y0 > body_rect.y1 + inbox_bounds(&app).height()),
            "setup: line {WATCHED} is held far below the view at the opening, outside its neighbourhood: {watched_box:?}"
        );
        let mut watched_sent = false;
        let mut sent_total = 0;
        let mut reached = false;
        for turn in 0..400 {
            wheel(&mut app, 3.0);
            for k in 0..2 {
                let before: HashMap<NodeId, (String, Option<accesskit::Rect>)> =
                    part.pieces.iter().map(|p| (*p, (r.text(*p), r.node(*p).and_then(|n| n.bounds())))).collect();
                let (f, drawn) = drawn_frame(&mut app, &mut r, true);
                let why = format!("turn {}, frame {}", turn + 1, k + 1);
                assert_eq!(f.pieces, 0, "TR5 ({why}): « a piece is built once »: a frame whose heights settle built {} pieces", f.pieces);
                let s = r.snap();
                let (body_rect, wh) = (body_of(&app), inbox_bounds(&app).height());
                for (id, n) in f.updates.iter().flat_map(|u| u.nodes.iter()) {
                    let Some((text, bounds)) = before.get(id) else { continue };
                    sent_total += 1;
                    if *id == watched {
                        watched_sent = true;
                    }
                    let no = wrapped_no(text).unwrap_or(0);
                    assert_eq!(&text_of(n), text, "TR5 ({why}): a piece sent again for its place keeps its text (line {no})");
                    assert_ne!(
                        n.bounds(),
                        *bounds,
                        "TR5 ({why}): « sent again only when its text changes » or, by the decision of 2026-12-10, its place: line {no} was sent with its text and place unchanged"
                    );
                    let b = r.screen_box(&s, *id);
                    assert!(
                        b.is_some_and(|b| b.y1 >= body_rect.y0 - wh - 100.0 && b.y0 <= body_rect.y1 + wh + 100.0),
                        "TR5 ({why}): a piece whose place changed is sent « when it is in view or near it »; out of view it keeps its last place: line {no} was sent at {b:?}, the body {body_rect:?}"
                    );
                }
                if let Some(d) = drawn.iter().find(|d| wrapped_no(&flat(&d.text)) == Some(WATCHED)) {
                    if k == 1 {
                        let (cx, cy) = ((d.rect.x0 + d.rect.x1) * 0.5, (d.rect.y0 + d.rect.y1) * 0.5);
                        let b = r.screen_box(&s, watched);
                        assert!(
                            b.is_some_and(|b| cx >= b.x0 - 1.0 && cx <= b.x1 + 1.0 && cy >= b.y0 - 1.0 && cy <= b.y1 + 1.0),
                            "TR4: « the pieces are placed where they are drawn »: line {WATCHED} drawn at ({cx:.0}, {cy:.0}), its piece's box {b:?}"
                        );
                        reached = true;
                    }
                }
            }
            if reached {
                break;
            }
        }
        assert!(reached, "setup: the wheel brought line {WATCHED} into the view");
        assert!(sent_total > 0, "TR5: heights settled on the way and no piece was sent again with its new place");
        assert!(
            watched_sent,
            "TR5: line {WATCHED}'s piece, held from the opening with an estimated place ({opening:?}), was not sent again with its place as it came near"
        );
        // Nothing left to settle: to the end and back, then a scroll.
        for lines in [200.0, -200.0] {
            for _ in 0..40 {
                wheel(&mut app, lines);
                r.frames(&mut app, 1);
            }
        }
        r.frames(&mut app, 3);
        wheel(&mut app, 6.0);
        let (f, _) = drawn_frame(&mut app, &mut r, true);
        assert_eq!(f.pieces, 0, "TR5: « a scroll under the limit builds none »: {} pieces built", f.pieces);
        let sent = f.updates.iter().flat_map(|u| u.nodes.iter()).filter(|(id, _)| part.pieces.contains(id)).count();
        assert_eq!(sent, 0, "TR4: with nothing left to settle, « a scroll changes the text's node, not its pieces »: the wheel's frame sent {sent} pieces");
        drop(one);
        done(app);
    }

    /// TR1 and TR2, the contract's tests: the desktop's windows, the Chat and the inbox open, the 6 MB message opened
    /// (by a screen reader, which then stops). A hundred frames without a screen reader build the tree zero times,
    /// build no piece and send nothing; a key, a click and a received reply between them do what they did. Then the
    /// first frame with a screen reader sends a tree from its root holding the inbox, the message's body node with the
    /// lines in view, the focus where the keys left it, and no announcement for the reply received before; a stop,
    /// frames without it, and a start again send the whole tree again; what is drawn is the same with a screen reader
    /// as without one.
    pub(super) fn tr1_tr2_a_hundred_frames_without_a_screen_reader_then_one_that_starts() {
        let _ = limit();
        let Fixture { mut app, one } = with_mail("c-tree-tr1", deliver_big);
        let mut r = Reader::new();
        let drawn = open_by_reader(&mut app, &mut r, S_BIG);
        let top_before = view_lines(&app, &drawn).first().map(|l| l.0).expect("setup: the message's lines are drawn");
        let (mut builds, mut pieces, mut sent) = (0, 0, 0);
        let mut top_after_key = None;
        for k in 0..100 {
            match k {
                20 => named(&mut app, NamedKey::PageDown),
                40 => {
                    let i = app.windows.iter().position(|w| matches!(w.content, WindowContent::Chat(_))).expect("the Chat is open");
                    if let WindowContent::Chat(c) = &mut app.windows[i].content {
                        c.msgs.push(ChatMsg { role: ChatRole::Assistant, text: "The second note is about apples.".into() });
                    }
                }
                50 => click(&mut app, (CHAT_AT.x0 + CHAT_AT.x1) * 0.5, CHAT_AT.y0 + 10.0),
                55 => assert!(chat_on_top(&app), "TR1: « what a click does [is] unchanged »: a click on the Chat's header brings it on top"),
                60 => click(&mut app, INBOX_AT.x0 + 120.0, INBOX_AT.y0 + 10.0),
                65 => assert!(inbox_on_top(&app), "TR1: a click on the inbox's header brings it back on top"),
                70 => key(&mut app, Key::Named(NamedKey::Tab), ModifiersState::empty()),
                _ => {}
            }
            let (f, drawn) = drawn_frame(&mut app, &mut r, false);
            builds += f.builds;
            pieces += f.pieces;
            sent += f.updates.len();
            if k == 22 {
                top_after_key = view_lines(&app, &drawn).first().map(|l| l.0);
            }
        }
        assert_eq!(builds, 0, "TR1: « while no assistive technology has asked the window for its tree, a frame builds none of it »: 100 frames built it {builds} times");
        assert_eq!(pieces, 0, "TR1: 100 frames without a screen reader built {pieces} pieces");
        assert_eq!(sent, 0, "TR1: 100 frames without a screen reader gave the adapter {sent} updates");
        assert!(top_after_key.is_some_and(|t| t > top_before), "TR1: « the keys […] unchanged »: Page Down moved the message's view (top line {top_before}, then {top_after_key:?})");
        let chat_has = app.windows.iter().any(|w| matches!(&w.content, WindowContent::Chat(c) if c.msgs.iter().any(|m| m.text.contains("apples"))));
        assert!(chat_has, "TR1: the reply received is in the Chat");
        // The inbox's focus, as its own tree names it, where the keys left it.
        let own = inbox(&app).accessibility_tree();
        let own_focus = own.nodes.iter().find(|(id, _)| *id == own.focus).map(|(_, n)| text_of(n)).unwrap_or_default();
        // TR2: the start.
        let heard_at = r.heard.len();
        let (f, drawn) = drawn_frame(&mut app, &mut r, true);
        assert!(f.updates.first().is_some_and(|u| u.tree.is_some()), "TR2: the first frame after a screen reader asks sends the tree from its root");
        assert!(f.builds > 0, "TR2: the first frame after a screen reader asks builds the tree");
        let s = r.snap();
        let root = r.root.and_then(|id| r.node(id)).map(|n| n.role());
        assert_eq!(root, Some(Role::Window), "TR2: the tree's root is the shell's window");
        assert!(r.find(&s, Some(Role::Pane), "Inbox").is_some(), "TR2: the tree holds the inbox's pane:\n{}", r.dump());
        assert!(r.find(&s, None, HIDE).is_some(), "TR2: the tree holds the opened message's controls (« {HIDE} »):\n{}", r.dump());
        assert!(r.find(&s, None, "2 more window(s) open").is_some(), "TR2: the tree counts the windows under the inbox, as a v0.0.14 frame does:\n{}", r.dump());
        let part = read_part(&r, &s, &is_line).unwrap_or_else(|| panic!("TR2: the message's body node is in the tree:\n{}", r.dump()));
        let held: Vec<usize> = part.texts.iter().filter_map(|t| line_no(t)).collect();
        let view = view_lines(&app, &drawn);
        let missing: Vec<usize> = view.iter().map(|l| l.0).filter(|n| !held.contains(n)).collect();
        assert!(missing.is_empty(), "TR2: the body's node holds the lines in view: lines {missing:?} are drawn and not in the tree");
        let focus_text = r.focus.map(|f| r.text(f)).unwrap_or_default();
        assert!(
            !own_focus.is_empty() && focus_text == own_focus,
            "TR2: « the focus where the keys left it »: the tree's focus says « {focus_text} », the inbox's own focus « {own_focus} »"
        );
        r.frames(&mut app, 10);
        let about: Vec<_> = r.heard[heard_at..].iter().filter(|h| h.name.contains("apples")).collect();
        assert!(about.is_empty(), "TR2: the reply received before the start is not announced: {about:?}");
        let first_start = strip_boxes(&r.canonical());
        // Stop, frames, start again.
        for _ in 0..10 {
            let (f, _) = drawn_frame(&mut app, &mut r, false);
            assert!(f.updates.is_empty() && f.builds == 0, "TR1: after a stop, a frame builds no tree and sends nothing");
        }
        let (f, _) = drawn_frame(&mut app, &mut r, true);
        assert!(f.updates.first().is_some_and(|u| u.tree.is_some()), "TR2: « a screen reader that stops, then starts again, receives the whole tree again »: the start's first update carries the root");
        let again = strip_boxes(&r.canonical());
        if let Some(d) = first_difference(&again, &first_start) {
            panic!("TR2: with nothing changed, the tree received at the second start is the one received at the first; it differs at {d}");
        }
        // What is drawn: the same with and without a screen reader.
        let (_, a) = drawn_frame(&mut app, &mut r, false);
        let (_, b) = drawn_frame(&mut app, &mut r, true);
        let key_of = |v: &[DrawnText]| {
            let mut k: Vec<(String, [i64; 4])> =
                v.iter().map(|d| (d.text.clone(), [d.rect.x0, d.rect.y0, d.rect.x1, d.rect.y1].map(|x| (x * 2.0).round() as i64))).collect();
            k.sort();
            k
        };
        assert_eq!(key_of(&a), key_of(&b), "TR1: « what is drawn […] unchanged »: the inbox draws the same with a screen reader as without one");
        drop(one);
        done(app);
    }

    /// The tree's lines without their boxes (a height estimated before a line is laid out may settle between frames,
    /// CM27): what TR2's « the whole tree again » compares.
    fn strip_boxes(v: &[String]) -> Vec<String> {
        v.iter().map(|l| l.split(" box=").next().unwrap_or(l).to_string() + if l.ends_with("<- focus") { " <- focus" } else { "" }).collect()
    }

    /// TR4 and TR5, a message of 2,000 lines under the limit, its 1,000th of 2,500 characters: a text node whose
    /// children are its lines, in order, the long one cut so that none holds more than 1,000 characters, their texts
    /// joined the body; each line drawn in the view inside its piece's box; ten frames with nothing changed build no
    /// piece and send none; a scroll builds none, and, once the message was scrolled to its end and back, sends none
    /// and changes the text's node only.
    pub(super) fn tr4_tr5_a_message_of_2000_lines_reaches_the_tree_in_pieces_each_built_once() {
        let lines = under_lines();
        let body = lines.join("\n");
        assert!(body.chars().count() <= limit(), "setup: the message of TR4's test is under the limit ({} characters, the limit {})", body.chars().count(), limit());
        let Fixture { mut app, one } = with_mail("c-tree-tr4", deliver_under);
        let mut r = Reader::new();
        let drawn = open_by_reader(&mut app, &mut r, S_UNDER);
        let s = r.snap();
        let part = read_part(&r, &s, &is_line).unwrap_or_else(|| panic!("TR4: the message's body is a text node with its pieces:\n{}", r.dump()));
        whole(&part, &body);
        let wide = part.texts.iter().filter(|t| !t.trim().is_empty() && line_no(t).is_none()).count();
        assert!(wide >= 3, "TR4: the line of 2,500 characters is cut in pieces of at most 1,000: {wide} pieces hold it");
        // Placed where drawn.
        let view = view_lines(&app, &drawn);
        assert!(!view.is_empty(), "setup: the message's lines are drawn in the view");
        let mut wrong = Vec::new();
        for (n, rect) in &view {
            let piece = part.pieces.iter().zip(&part.texts).find(|(_, t)| line_no(t) == Some(*n)).map(|(p, _)| *p);
            let (cx, cy) = ((rect.x0 + rect.x1) * 0.5, (rect.y0 + rect.y1) * 0.5);
            match piece.and_then(|p| r.screen_box(&s, p)) {
                None => wrong.push(format!("line {n}: no piece with bounds")),
                Some(b) if !(cx >= b.x0 - 1.0 && cx <= b.x1 + 1.0 && cy >= b.y0 - 1.0 && cy <= b.y1 + 1.0) => {
                    wrong.push(format!("line {n} drawn at ({cx:.0}, {cy:.0}), its piece's box {b:?}"))
                }
                _ => {}
            }
        }
        assert!(wrong.is_empty(), "TR4: « the pieces are placed where they are drawn »:\n{}", wrong.join("\n"));
        // TR5: frames with nothing changed.
        r.frames(&mut app, 2);
        for k in 0..10 {
            let (f, _) = drawn_frame(&mut app, &mut r, true);
            let sent = f.updates.iter().flat_map(|u| u.nodes.iter()).filter(|(id, _)| part.pieces.contains(id)).count();
            assert!(f.pieces == 0 && sent == 0, "TR5: frame {} with nothing changed built {} pieces and sent {sent}", k + 1, f.pieces);
        }
        // TR5: the first scroll builds none.
        wheel(&mut app, 5.0);
        let (f, _) = drawn_frame(&mut app, &mut r, true);
        assert_eq!(f.pieces, 0, "TR5: « a scroll under the limit builds none »: the wheel's frame built {} pieces", f.pieces);
        // To the end and back, then a scroll: the text's node moves, its pieces do not.
        for _ in 0..40 {
            wheel(&mut app, 200.0);
            r.frames(&mut app, 1);
        }
        for _ in 0..40 {
            wheel(&mut app, -200.0);
            r.frames(&mut app, 1);
        }
        r.frames(&mut app, 3);
        let s = r.snap();
        let before = read_part(&r, &s, &is_line).expect("the message's body");
        let pieces_before: Vec<String> = before.pieces.iter().map(|p| format!("{:?}", r.node(*p))).collect();
        let node_before = r.node(before.node).map(|n| format!("{:?} {:?}", n.transform(), n.bounds()));
        wheel(&mut app, 6.0);
        let (f, _) = drawn_frame(&mut app, &mut r, true);
        r.frames(&mut app, 2);
        assert_eq!(f.pieces, 0, "TR5: « a scroll under the limit builds none »: {} pieces built", f.pieces);
        let sent = f.updates.iter().flat_map(|u| u.nodes.iter()).filter(|(id, _)| before.pieces.contains(id)).count();
        assert_eq!(sent, 0, "TR4: « a scroll changes the text's node, not its pieces »: the wheel's frame sent {sent} pieces again");
        let s = r.snap();
        let after = read_part(&r, &s, &is_line).expect("the message's body");
        let pieces_after: Vec<String> = after.pieces.iter().map(|p| format!("{:?}", r.node(*p))).collect();
        assert!(pieces_before == pieces_after, "TR4: « a scroll changes the text's node, not its pieces »: the pieces' nodes changed with the wheel");
        let node_after = r.node(after.node).map(|n| format!("{:?} {:?}", n.transform(), n.bounds()));
        assert_ne!(node_before, node_after, "TR4: the pieces are « moved by the text's scroll as a whole »: the wheel changed the text node's place");
        drop(one);
        done(app);
    }

    /// The message's body whole in the tree (TR4): pieces none longer than 1,000 characters, joined the body, no
    /// sentence and no edge line.
    fn whole(part: &Part, body: &str) {
        let long: Vec<usize> = part.texts.iter().map(|t| piece_len(t)).filter(|l| *l > PIECE_MAX).collect();
        assert!(long.is_empty(), "TR4: « no piece holds more » than 1,000 characters: pieces of {long:?}");
        let joined = part.texts.concat();
        assert!(
            no_space(&joined) == no_space(body),
            "TR4: « their texts, joined, are the text as shown »: {} pieces hold {} characters (white space aside) against the body's {}",
            part.pieces.len(),
            no_space(&joined).len(),
            no_space(body).len()
        );
        assert!(part.sentences == 0 && part.edge_lines == 0, "TR7: « under the limit there is no sentence and no edge line »: {} sentences, {} edge lines", part.sentences, part.edge_lines);
    }

    /// TR6 and TR7, the 6 MB message (at least twice the limit): held near the view, the view in the middle; the part
    /// follows Page Down and the arrows, the wheel, Page Down to the end and Page Up back, and a screen reader's
    /// « scroll into view » on the last line held, which brings it into view and moves the part on; the wheel back to
    /// the top. At each step the sentence in lines and the edge lines.
    pub(super) fn tr6_tr7_a_6_mb_message_holds_the_part_near_the_view_and_follows_the_keys_the_wheel_and_scroll_into_view() {
        let lim = limit();
        let n = big_count();
        assert!(n * 49 > lim + 2 * PIECE_MAX, "setup: the message is longer than the limit");
        let Fixture { mut app, one } = with_mail("c-tree-tr6", deliver_big);
        let mut r = Reader::new();
        let drawn = open_by_reader(&mut app, &mut r, S_BIG);
        let w = MsgWatch { all: n, limit: lim };
        let (p0, _) = w.check(&app, &r, &drawn, "the message opened at its top");
        assert_eq!(p0, 1, "TR6: opened at its top, the part held starts at the message's first line");
        let mut last = (1, 1);
        for k in 0..20 {
            last = w.step(&mut app, &mut r, &|a| named(a, NamedKey::PageDown), &format!("Page Down {}", k + 1)).0;
        }
        for k in 0..5 {
            last = w.step(&mut app, &mut r, &|a| named(a, NamedKey::ArrowDown), &format!("Down {}", k + 1)).0;
        }
        // Turned until the part moves on from where the keys left it (at most 400 turns), each turn read.
        let mut by_wheel = last;
        for k in 0..400 {
            by_wheel = w.step(&mut app, &mut r, &|a| wheel(a, 400.0), &format!("the wheel, turn {}", k + 1)).0;
            if by_wheel.0 > last.0 {
                break;
            }
        }
        assert!(by_wheel.0 > last.0, "TR6: the part follows the wheel: after 400 turns it still starts at line {}", last.0);
        for k in 0..5 {
            w.step(&mut app, &mut r, &|a| wheel(a, 400.0), &format!("the wheel, turn {} after the part moved", k + 1));
        }
        // Near the end by the wheel, then Page Down to the end.
        wheel(&mut app, 1.0e7);
        r.frames(&mut app, 3);
        w.step(&mut app, &mut r, &|a| named(a, NamedKey::PageUp), "Page Up before the end");
        let mut at_end = false;
        for k in 0..60 {
            let ((_, p1), drawn) = w.step(&mut app, &mut r, &|a| named(a, NamedKey::PageDown), &format!("Page Down to the end, {}", k + 1));
            if last_line_drawn(&drawn, n) {
                assert_eq!(p1, n, "TR6: at the message's end, the part held reaches its last line");
                at_end = true;
                break;
            }
        }
        assert!(at_end, "TR6: Page Down reaches the message's end (its last line drawn)");
        for k in 0..20 {
            w.step(&mut app, &mut r, &|a| named(a, NamedKey::PageUp), &format!("Page Up back, {}", k + 1));
        }
        for k in 0..3 {
            w.step(&mut app, &mut r, &|a| named(a, NamedKey::ArrowUp), &format!("Up {}", k + 1));
        }
        // « Scroll into view » on the last line held.
        for k in 0..2 {
            let s = r.snap();
            let part = read_part(&r, &s, &is_line).expect("the message's body");
            let lastp: NodeId = *part.pieces.last().unwrap();
            let lastn = line_no(&r.text(lastp)).unwrap_or(0);
            let ((_, p1), drawn) = w.step(&mut app, &mut r, &|a| sr(a, lastp, Action::ScrollIntoView), &format!("scroll into view {}", k + 1));
            assert!(
                view_lines(&app, &drawn).iter().any(|l| l.0 == lastn),
                "TR6: « a screen reader's « scroll into view » on a piece held […] brings that piece into view »: line {lastn} is not drawn in the view"
            );
            assert!(p1 > lastn || lastn == n, "TR6: after « scroll into view » on the last line held ({lastn}) the part moves on: it ends at {p1}");
        }
        // Back to the top by the wheel.
        wheel(&mut app, -1.0e7);
        r.frames(&mut app, 3);
        let ((p0, _), _) = w.step(&mut app, &mut r, &|_| {}, "the wheel back to the top");
        assert_eq!(p0, 1, "TR6: at the message's top, the part held starts at its first line");
        let said = r.heard.iter().filter(|h| h.name.contains(SENTENCE_START.trim())).count();
        assert!(said <= 1, "TR7: the sentence is said once, not at each move: heard {said} times");
        drop(one);
        done(app);
    }

    // =================================================================== TR5: the inbox leaves the tree and comes back

    // TR5: « a piece is built when it enters the tree ». When the inbox leaves the tree (a dialog or the compose
    // window over it, another window on top) and comes back, its message's pieces enter the tree again. Held, through
    // the ear the screen reader is given (`accesskit_consumer`, the consumer the Windows adapter uses, which stops on
    // an update that names a node it does not hold): every frame's update is one the reader can hold, and once the
    // inbox is back, the tree holds the opened message's text, piece by piece. Written for v0.0.15's audit
    // (2026-12-18): the gestures are a dialog's « Cancel », its Esc, the compose window closed, and another window
    // brought on top then the inbox brought back.

    const MAKE_A_DOCUMENT: &str = "Make a document";
    const DIALOG_CANCEL: &str = "Cancel";
    const DISCARD: &str = "Discard";

    /// One frame with the screen reader running, its updates given to the reader's ear. An update the ear refuses
    /// fails the test with the gesture that came before it.
    fn frame_heard(app: &mut App, r: &mut Reader, after: &str) {
        let held = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            r.frame(app, true);
        }));
        if held.is_err() {
            panic!(
                "TR5: the tree a screen reader receives stays whole when the inbox leaves it and comes back: after {after}, \
                 a frame's update names a node the screen reader no longer holds (the Windows adapter stops the shell on it)"
            );
        }
    }

    fn frames_heard(app: &mut App, r: &mut Reader, n: usize, after: &str) {
        for _ in 0..n {
            frame_heard(app, r, after);
        }
    }

    fn named_in_tree(r: &Reader, name: &str) -> Option<NodeId> {
        let s = r.snap();
        r.find(&s, None, name)
    }

    /// Notice A opened by a screen reader, its text in the tree.
    fn notice_opened(tag: &str, sending: bool) -> (Fixture, Reader, Vec<String>) {
        let a = notice_lines(CODE_A);
        let mut fx = if sending { with_mail_sending_on(tag, deliver_notices) } else { with_mail(tag, deliver_notices) };
        let mut r = Reader::new();
        open_by_reader(&mut fx.app, &mut r, S_NOTICE_A);
        notice_in_tree(&r, &a, "notice A opened");
        (fx, r, a)
    }

    /// The opened message's « Make a document », clicked by the screen reader: its dialog opens over the inbox.
    fn make_dialog_opened(app: &mut App, r: &mut Reader) {
        let make = named_in_tree(r, MAKE_A_DOCUMENT)
            .unwrap_or_else(|| panic!("setup: the opened message's « {MAKE_A_DOCUMENT} » is in the tree:\n{}", r.dump()));
        sr(app, make, Action::Click);
        frames_heard(app, r, 3, &format!("« {MAKE_A_DOCUMENT} » opened its dialog"));
        assert!(inbox(app).dialog.is_some(), "setup: « {MAKE_A_DOCUMENT} » opens its dialog");
    }

    pub(super) fn tr5_a_dialog_cancelled_over_an_opened_message_leaves_the_tree_whole_and_the_message_in_it() {
        let (Fixture { mut app, one }, mut r, a) = notice_opened("c-tree-dialog-cancel", false);
        make_dialog_opened(&mut app, &mut r);
        let cancel = named_in_tree(&r, DIALOG_CANCEL).unwrap_or_else(|| panic!("setup: the dialog's « {DIALOG_CANCEL} » is in the tree:\n{}", r.dump()));
        sr(&mut app, cancel, Action::Click);
        frames_heard(&mut app, &mut r, 10, "the dialog's « Cancel »");
        assert!(inbox(&app).dialog.is_none(), "setup: « {DIALOG_CANCEL} » closes the dialog");
        notice_in_tree(&r, &a, "TR5: after the dialog's « Cancel », the message is in the tree again");
        drop(one);
        done(app);
    }

    pub(super) fn tr5_a_dialog_closed_by_esc_over_an_opened_message_leaves_the_tree_whole_and_the_message_in_it() {
        let (Fixture { mut app, one }, mut r, a) = notice_opened("c-tree-dialog-esc", false);
        make_dialog_opened(&mut app, &mut r);
        named(&mut app, NamedKey::Escape);
        frames_heard(&mut app, &mut r, 10, "Esc on the dialog");
        assert!(inbox(&app).dialog.is_none(), "setup: Esc closes the dialog");
        notice_in_tree(&r, &a, "TR5: after Esc on the dialog, the message is in the tree again");
        drop(one);
        done(app);
    }

    pub(super) fn tr5_the_compose_window_closed_over_an_opened_message_leaves_the_tree_whole_and_the_message_in_it() {
        let (Fixture { mut app, one }, mut r, a) = notice_opened("c-tree-compose", true);
        let reply = named_in_tree(&r, crate::mail_compose::REPLY)
            .unwrap_or_else(|| panic!("setup: with sending on, the opened message's « {} » is in the tree:\n{}", crate::mail_compose::REPLY, r.dump()));
        sr(&mut app, reply, Action::Click);
        frames_heard(&mut app, &mut r, 3, "« Reply » opened the compose window");
        assert!(inbox(&app).compose.is_some(), "setup: « Reply » opens the compose window");
        named(&mut app, NamedKey::Escape);
        frames_heard(&mut app, &mut r, 3, "Esc in the compose window");
        if inbox(&app).compose.is_some() {
            // A reply holds its recipient and subject: Esc asks before discarding it.
            let discard = named_in_tree(&r, DISCARD).unwrap_or_else(|| panic!("setup: Esc in a filled compose window asks « {DISCARD} »:\n{}", r.dump()));
            sr(&mut app, discard, Action::Click);
            frames_heard(&mut app, &mut r, 3, "« Discard » closed the compose window");
        }
        assert!(inbox(&app).compose.is_none(), "setup: the compose window is closed");
        frames_heard(&mut app, &mut r, 10, "the compose window closed");
        notice_in_tree(&r, &a, "TR5: after the compose window closed, the message is in the tree again");
        drop(one);
        done(app);
    }

    pub(super) fn tr5_another_window_on_top_then_the_inbox_back_leaves_the_tree_whole_and_the_message_in_it() {
        let (Fixture { mut app, one }, mut r, a) = notice_opened("c-tree-other-on-top", false);
        click(&mut app, (CHAT_AT.x0 + CHAT_AT.x1) * 0.5, CHAT_AT.y0 + 10.0);
        frames_heard(&mut app, &mut r, 3, "a click on the Chat brought it on top");
        assert!(chat_on_top(&app), "setup: a click on the Chat's title brings it on top");
        click(&mut app, INBOX_AT.x0 + 120.0, INBOX_AT.y0 + 10.0);
        frames_heard(&mut app, &mut r, 10, "a click on the inbox brought it back on top");
        assert!(inbox_on_top(&app), "setup: a click on the inbox's title brings it back on top");
        notice_in_tree(&r, &a, "TR5: after the inbox came back on top, the message is in the tree again");
        drop(one);
        done(app);
    }
}
