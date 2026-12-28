//! **The inbox's mends before the first candidate** (spec ch. 13, *Email, read-only — contract
//! (C-COMMS)*, CM19b, CM26 and CM27 at v2.0.253). Each « Decision made by Claude Fable 5.2
//! (2026-12-03), based on principles set by the project owner (2026-11-14) ». Behaviours on a real,
//! headless `App` whose mail is fetched from the mail engine's recording IMAP server on loopback,
//! behind the persona's gate, as `c_comms_check2_tests.rs` fetches it (its fixture is copied here,
//! reduced); read and pressed through the accessibility tree and its actions, the keys and the wheel;
//! what is drawn is read in the record of drawn text (`text::take_drawn`), and what a frame costs in
//! the scene's encoding (`vello::Scene::encoding()`). Nothing drives or captures the desktop.
//!
//! **Each test is one launch of this binary in a child process, on a temporary profile of its own**
//! (`SOVEREIGN_DATA_DIR`), as the check2 tests are.
//!
//! **What is held here, with the contract's words:**
//! - CM19b, CM27, **an address's marks**: « Control and direction-override characters in a subject, a
//!   name, an address or an attachment's name are shown as marks, never obeyed »; « every address the
//!   inbox draws (on a message's line, in a contact's entry, beside « Sender not verified », in
//!   « From: » and « To: » of an opened message, and a link's address) shows them as marks, and the
//!   tree's names with it. The address kept, compared and opened is the one written. »
//! - CM27, **a long line**: « a line of an opened message longer than 1,000 characters is drawn as
//!   several lines, each piece cut at its last white space when it has one, else at 1,000 characters,
//!   so that one long paragraph is never one line too large to draw. The cut is for the drawing only:
//!   the body kept, a document made from the message and the body's text in the tree are unchanged. An
//!   attachment's line and a link's line are cut the same way. »
//! - CM26, **a deleted account's failure line**: « Deleting an account forgets its failure line as
//!   well » (as « Save password » does: the line is kept « until a fetch of it succeeds or a new
//!   password is saved for it »).
//! - CM27's tests' bullet: « an address with a right-to-left override shown with marks in each place an
//!   address is drawn, and in the tree's names, the address kept unchanged; a body line of more than
//!   1,000 characters drawn as several lines, cut at white space, and one with no white space cut at
//!   1,000, the body's text in the tree unchanged; a deleted account's failure line gone. »
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - **« Shown as marks »**, as `c_comms_l4d_tests.rs` holds a name's marks: no string of the place (its
//!   node's name, label, value and description in the tree; its text in the record of drawn text)
//!   holds the character itself (a control character other than a line break or a tab, or one of
//!   U+061C, U+200E, U+200F, U+202A to U+202E, U+2066 to U+2069), and the address's text on each side
//!   of it is there with something standing between the two. What the mark looks like is not held.
//!   The characters staged: U+202E RIGHT-TO-LEFT OVERRIDE (a contact's address, a sender not verified,
//!   a link's address), U+2066 and U+2069 (an address with no display name), U+202D (a recipient),
//!   U+0007, a C0 control (a recipient).
//! - **« The address kept, compared and opened is the one written »**: the contact's entry opens on its
//!   messages, and « Add to favourites » marks the contact whose identity is that of the address as
//!   written (`MailStore::contact_identity` of it); the link's Click hands the browser the address as
//!   written, its override included (`App::browser_requests`).
//! - **« Drawn as several lines »**: each piece is drawn as a text of its own in the record of drawn
//!   text. The pieces are found by scrolling the opened message with the wheel from its top to its
//!   keys line, every frame read. The expected pieces are computed by the rule (`pieces` below): while
//!   more than 1,000 characters are left, the first 1,000 are looked at; cut at the last white space
//!   among them when there is one (that white space belongs to neither piece), else after the 1,000th.
//!   Texts are compared with their runs of white space made single and trimmed (`flat`), so where the
//!   white space at a cut goes is not held. The fixture's lines are built so that no cut falls where
//!   the rule could be read two ways (no white space just after the first 1,000 characters).
//!   « Characters » are Unicode scalar values (`char`): a line of 1,500 « é » is cut at 1,000 of them.
//! - **« The body's text in the tree unchanged »**: a label of the opened message holds each long line
//!   whole; so do the attachment's label and the link's name (« for the drawing only »).
//! - **« The body kept »**: the store's text of the message's body holds each long line whole.
//!   **« A document made from the message »**: made by « Make a document », its text holds each long
//!   line whole.
//! - **« One long paragraph is never one line too large to draw »** (the desktop went blank): a blank
//!   frame cannot be seen headlessly (nothing is rendered by a GPU here). What is held: with a message
//!   of one paragraph of 149,999 characters with no line break open, the frame encodes no more glyphs than with a short
//!   message open plus `GLYPH_SLACK` (the paragraph drawn whole would encode about 150,000), at its top
//!   and after the wheel; every text drawn is at most 1,000 characters; « Fetch mail » and the
//!   paragraph's first piece are drawn.
//! - **« Deleting an account forgets its failure line »**: an account whose fetch was refused, deleted
//!   in the form (« Delete on this device », then « Delete »), then added again in the form with the
//!   same address and server (the same account, `AccountId::of`): its line in the form holds no « could
//!   not be fetched ». **« Until a new fetch fails »**: after a fetch of it that fails, its line holds
//!   one again.
//!
//! **The seams** (they exist): those of the check2 tests (`App::mail_gate_config`,
//! `App::install_mail_host`, `App::mail_host_installed`, `App::fetch_mail`, the accounts, passwords and
//! consents written in the persona's mail area before the host opens them, `App::key_pressed`,
//! `App::a11y_action`, `App::wheel_turned` with `App::cursor`, the record of drawn text,
//! `vello::Scene::encoding().resources.glyphs`), `App::browser_requests`, `App::docs`.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

#![allow(dead_code)]

use std::collections::{BTreeSet, HashMap};
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use accesskit::{Action, ActionRequest, Live, NodeId, Role as AkRole, TreeId, TreeUpdate};
use chrono::{DateTime, Utc};
use sovereign_ai::docs_host::testing;
use sovereign_comms::gate::{ConsentStore, GateConfig, PinnedProvider, Resolver, Roots, Server, Timeouts};
use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailAdditions, MailCredentials, MailStore, PasswordChoice, StoredBody};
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
const KEYS_START: &str = "Up and Down move in the list";
const NOT_RECOGNIZED: &str = "Not recognized";
const NOT_VERIFIED: &str = "Sender not verified";
const HIDE: &str = "Hide on this device";
const MAKE: &str = "Make a document";
const MAKE_THE_DOCUMENT: &str = "Make the document";
const ADD_FAVOURITE: &str = "Add to favourites";

const TITLE: &str = "Email accounts";
const ADD_AN_ACCOUNT: &str = "Add an account";
const ADD: &str = "Add";
const ADDRESS: &str = "Address";
const SERVER: &str = "Mail server";
const PASSWORD_FIELD: &str = "Password";
const ON_DEVICE: &str = "On this device only (an app password you can revoke at your provider)";
const CHANGE: &str = "Change password";
const DELETE_HERE: &str = "Delete on this device";
const DELETE: &str = "Delete";

/// A drawn line's most characters (CM27).
const CUT: usize = 1000;
/// Glyphs a frame may encode beyond the short message's, whatever the paragraph's length.
const GLYPH_SLACK: usize = 10_000;

// ======================================================================= the fixture's mail (invented)

const HOST_ONE: &str = "imap.one.test";
const USER_ONE: &str = "person@one.test";
const PROVIDER_ONE: &str = "mx.one.test";
const PASSWORD: &str = "app-password-for-the-rc1-mends-tests";
const WRONG: &str = "not-the-password-the-server-knows";

/// Addresses as written, each with a control or direction character.
const ANN: &str = "ann\u{202E}cod.exe@good.test";
const DAN: &str = "dan\u{2066}gnp\u{2069}.exe@good.test";
const EVE: &str = "eve\u{202E}lmth.exe@nowhere.test";
const BEA: &str = "bea\u{202D}fdp.txt@good.test";
const CYRUS: &str = "cy\u{7}rus@good.test";
const LINK_ADDRESS: &str = "https://www.example.org/inv\u{202E}fdp.exe";
const LINK_TEXT: &str = "The invoice";

const S_MARKED: &str = "Marked addresses";
const S_NO_NAME: &str = "No display name here";
const S_STRANGER: &str = "From someone not verified";

const LOU: &str = "Lou";
const S_LONG_LINES: &str = "Long lines";
const S_LONG_LINK: &str = "A long link";
const S_PARAGRAPH: &str = "One long paragraph";
const S_SHORT: &str = "A short note";
const FIRST_LINE: &str = "The first line of the message.";
const LAST_LINE: &str = "The last line of the message.";
const LONG_LINK_ADDRESS: &str = "https://www.example.org/long-link";
const THREAD: &str = "Kept from mail";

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

fn html(body: &str) -> String {
    format!("Content-Type: text/html; charset=UTF-8\r\n\r\n<html><body>{body}</body></html>\r\n")
}

/// A word of eleven letters, the `i`-th of its kind: `prefix` (two letters), five letters counting
/// `i`, then « ings ». Letters only, so that nothing in it is taken for a personal value.
fn word(prefix: &str, i: usize) -> String {
    let mut n = i;
    let mut five = [b'a'; 5];
    for k in (0..5).rev() {
        five[k] = b'a' + (n % 26) as u8;
        n /= 26;
    }
    format!("{prefix}{}ings", std::str::from_utf8(&five).unwrap())
}

/// `n` words of `prefix`, joined by single spaces: 12 × n − 1 characters. With words of eleven
/// letters, the 1,001st character of any rest is never a white space.
fn words(prefix: &str, n: usize) -> String {
    (0..n).map(|i| word(prefix, i)).collect::<Vec<_>>().join(" ")
}

/// `n` characters of `cycle`, repeated, with no white space.
fn cycled(cycle: &str, n: usize) -> String {
    cycle.chars().cycle().take(n).collect()
}

/// A line of 3,599 characters, cut at white space.
fn long_words() -> String {
    words("lw", 300)
}

/// A line of 2,500 characters with no white space, cut at 1,000.
fn long_unbroken() -> String {
    cycled("abcdefg", 2500)
}

/// A line of exactly 1,000 characters: not longer than 1,000, drawn as one line.
fn exactly_a_thousand() -> String {
    cycled("hijklmn", CUT)
}

/// A line of 1,500 « é » (U+00E9, two bytes each): cut at 1,000 characters, not bytes.
fn long_accented() -> String {
    "\u{e9}".repeat(1500)
}

/// An attachment's name of 1,199 characters.
fn long_attachment_name() -> String {
    words("at", 100)
}

/// A link's text of 1,199 characters.
fn long_link_text() -> String {
    words("lk", 100)
}

/// A paragraph of 149,999 characters (12,500 words) with no line break.
fn paragraph() -> String {
    words("pq", 12_500)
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

/// The addresses' mail: Ann, a contact with a direction override in her address, wrote to her and to
/// two recipients with marks, with a link whose address holds an override; a contact with no display
/// name and direction isolates in its address; a sender not verified with an override.
fn deliver_addresses(one: &ImapServer) {
    let v = vec![verified_by(PROVIDER_ONE, "good.test")];
    let body = html(&format!("<p>Please find the invoice.</p><p><a href=\"{LINK_ADDRESS}\">{LINK_TEXT}</a></p>"));
    let raw = mail(&v, &format!("Ann <{ANN}>"), &format!("{USER_ONE}, {BEA}, {CYRUS}"), S_MARKED, ago_hours(2), "marked@good.test", &body);
    one.deliver(USER_ONE, "INBOX", &raw, ago_hours(2));
    let raw = mail(&v, DAN, USER_ONE, S_NO_NAME, ago_hours(3), "noname@good.test", &plain("A note with no name."));
    one.deliver(USER_ONE, "INBOX", &raw, ago_hours(3));
    let raw = mail(&[], &format!("Eve <{EVE}>"), USER_ONE, S_STRANGER, ago_hours(4), "stranger@nowhere.test", &plain("Claim it."));
    one.deliver(USER_ONE, "INBOX", &raw, ago_hours(4));
}

/// Lou's long lines: a message whose body holds the four long lines between a first and a last line,
/// with an attachment of a long name; a message whose link has a long text; a short note.
fn deliver_long_lines(one: &ImapServer) {
    let v = vec![verified_by(PROVIDER_ONE, "good.test")];
    let from = format!("{LOU} <lou@good.test>");
    let body = format!("{FIRST_LINE}\r\n{}\r\n{}\r\n{}\r\n{}\r\n{LAST_LINE}", long_words(), long_unbroken(), exactly_a_thousand(), long_accented());
    let name = long_attachment_name();
    let multipart = format!(
        "Content-Type: multipart/mixed; boundary=\"b1\"\r\n\r\n--b1\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\n{body}\r\n\
         --b1\r\nContent-Type: text/plain; name=\"{name}\"\r\nContent-Disposition: attachment; filename=\"{name}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n--b1--\r\n",
        base64(b"The attachment's text.")
    );
    let raw = mail(&v, &from, USER_ONE, S_LONG_LINES, ago_hours(2), "long-lines@good.test", &multipart);
    one.deliver(USER_ONE, "INBOX", &raw, ago_hours(2));
    let link = html(&format!("<p>{FIRST_LINE}</p><p><a href=\"{LONG_LINK_ADDRESS}\">{}</a></p><p>{LAST_LINE}</p>", long_link_text()));
    let raw = mail(&v, &from, USER_ONE, S_LONG_LINK, ago_hours(3), "long-link@good.test", &link);
    one.deliver(USER_ONE, "INBOX", &raw, ago_hours(3));
    let raw = mail(&v, &from, USER_ONE, S_SHORT, ago_hours(4), "short@good.test", &plain(&format!("{FIRST_LINE}\r\nA short note.\r\n{LAST_LINE}")));
    one.deliver(USER_ONE, "INBOX", &raw, ago_hours(4));
}

/// Lou's paragraph of 150,000 characters, and a short note.
fn deliver_paragraph(one: &ImapServer) {
    let v = vec![verified_by(PROVIDER_ONE, "good.test")];
    let from = format!("{LOU} <lou@good.test>");
    let raw = mail(&v, &from, USER_ONE, S_PARAGRAPH, ago_hours(2), "paragraph@good.test", &plain(&format!("{FIRST_LINE}\r\n{}\r\n{LAST_LINE}", paragraph())));
    one.deliver(USER_ONE, "INBOX", &raw, ago_hours(2));
    let raw = mail(&v, &from, USER_ONE, S_SHORT, ago_hours(4), "short@good.test", &plain(&format!("{FIRST_LINE}\r\nA short note.\r\n{LAST_LINE}")));
    one.deliver(USER_ONE, "INBOX", &raw, ago_hours(4));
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

/// The mail `deliver` puts on the server, fetched into the persona's store; a thread made; the inbox
/// not yet open.
fn with_mail(tag: &str, deliver: fn(&ImapServer)) -> Fixture {
    let mut app = unlocked(tag);
    let db = app.db.clone().unwrap();
    app.rt.block_on(db.create_thread(Thread::new(THREAD.to_string(), String::new()))).expect("setup: a thread is made");
    app.load_workspace_now();
    let ca = Ca::root("C-COMMS rc1 mends Test Root", "C-COMMS rc1 mends Test Authority");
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
    assert!(until(&mut app, 120, |_| logouts(&one) > before), "setup: the fetch reached the account and ended");
    let held: usize = one.contents_snapshot().values().map(|(_, m)| m.len()).sum();
    assert!(until(&mut app, 180, |a| store(a).messages().len() == held), "setup: the fetch stored every message the server holds ({held})");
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
    fn links(&self) -> Vec<NodeId> {
        self.reachable().into_iter().filter(|id| self.role(*id) == AkRole::Link).collect()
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
    /// Every string of a node (not its branch): its spoken name, label, value and description.
    fn own_strings(&self, id: NodeId) -> Vec<String> {
        let mut v = vec![self.spoken(id)];
        if let Some(n) = self.node(id) {
            v.extend(n.label().map(str::to_string));
            v.extend(n.value().map(str::to_string));
            v.extend(n.description().map(str::to_string));
        }
        v
    }
    /// Every string of a node and its branch.
    fn strings(&self, scope: NodeId) -> Vec<String> {
        self.under(scope).into_iter().flat_map(|id| self.own_strings(id)).collect()
    }
    /// The nodes one of whose own strings holds `part`.
    fn holding(&self, part: &str) -> Vec<NodeId> {
        self.reachable().into_iter().filter(|id| self.own_strings(*id).iter().any(|s| s.contains(part))).collect()
    }
    fn dump(&self) -> String {
        self.reachable()
            .iter()
            .map(|id| {
                let n = self.node(*id).unwrap();
                let short = |s: &str| s.chars().take(160).collect::<String>();
                format!("{id:?} {:?} {:?} value={:?} desc={:?}", n.role(), short(&self.spoken(*id)), n.value().map(short), n.description().map(short))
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
    assert!(inbox_open(app), "setup: `i` opens the inbox");
}

/// The wheel turned `lines` lines down (negative: up) over the middle of the inbox's body.
fn wheel(app: &mut App, lines: f64) {
    let body = window_chrome(inbox_bounds(app)).2;
    app.cursor = ((body.x0 + body.x1) * 0.5, (body.y0 + body.y1) * 0.5);
    app.wheel_turned(0.0, -lines);
    frames(app, 1);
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
    assert!(t.button(HIDE).is_some(), "setup: « {subject} » opened:\n{}", t.dump());
}

/// Back to the list of the entry, by Backspace.
fn back(app: &mut App) {
    press(app, NamedKey::Backspace);
    frames(app, 2);
}

// ======================================================================= what is drawn

fn flat(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The texts the next frame draws in the inbox's window, as drawn (not made flat): those whose
/// horizontal centre is in the window and whose rectangle meets it (a text taller than the window,
/// drawn across it, is one of them).
fn drawn_in_inbox(app: &mut App) -> Vec<DrawnText> {
    let _ = take_drawn();
    app.build_scene(W, H);
    let b = inbox_bounds(app);
    take_drawn()
        .into_iter()
        .filter(|d| {
            let cx = (d.rect.x0 + d.rect.x1) * 0.5;
            cx >= b.x0 && cx <= b.x1 && d.rect.y0 < b.y1 && d.rect.y1 > b.y0
        })
        .collect()
}

/// The keys line drawn whole inside the body (the view's end reached).
fn keys_line_whole(drawn: &[DrawnText], body: Rect) -> bool {
    drawn.iter().any(|d| flat(&d.text).starts_with(KEYS_START) && d.rect.y0 >= body.y0 - 0.5 && d.rect.y1 <= body.y1 + 0.5)
}

/// Every text the opened view draws, its top to its end: the frame at its top, then a frame after each
/// turn of the wheel until the keys line is drawn whole. Made flat, each once.
fn every_text_drawn(app: &mut App) -> BTreeSet<String> {
    let body = window_chrome(inbox_bounds(app)).2;
    let mut seen = BTreeSet::new();
    for _ in 0..3000 {
        let drawn = drawn_in_inbox(app);
        seen.extend(drawn.iter().map(|d| flat(&d.text)));
        if keys_line_whole(&drawn, body) {
            return seen;
        }
        wheel(app, 3.0);
    }
    panic!("setup: the wheel reaches the opened message's keys line");
}

/// The body's text in the tree, since C-TREE (ch. 12, TR4, spec v2.0.284; brought in line by a decision made by
/// Claude Fable 5.2, 2026-12-10, based on principles set by the project owner, 2026-11-14): under the limit, the body's
/// node holds its pieces as its children, in order, a line each, a line over 1,000 characters cut as it is drawn
/// (`pieces`); their texts, each made flat and joined in order, are the body as shown, `lines`.
fn assert_body_pieces(t: &T, lines: &[String], what: &str) {
    let text = |id: NodeId| t.node(id).and_then(|n| n.value().or(n.label())).map(flat).unwrap_or_default();
    let reach = t.reachable();
    let first = flat(&lines[0]);
    let leaf = reach.iter().copied().find(|id| t.node(*id).is_some_and(|n| n.children().is_empty()) && text(*id) == first).unwrap_or_else(|| {
        panic!("CM27 and C-TREE TR4 ({what}): the body's node holds its lines as pieces; no piece says its first line « {first} »:\n{}", t.dump())
    });
    let parent = reach.iter().copied().find(|id| t.node(*id).is_some_and(|n| n.children().contains(&leaf))).expect("the body's node");
    let got: Vec<String> = t.node(parent).unwrap().children().iter().map(|c| text(*c)).collect();
    let want: Vec<String> = lines.iter().flat_map(|l| pieces(l)).collect();
    let long = got.iter().filter(|g| g.chars().count() > CUT).count();
    assert_eq!(long, 0, "C-TREE TR4 ({what}): no piece of the body holds more than 1,000 characters");
    assert!(
        got == want,
        "CM27 and C-TREE TR4 ({what}): the body's pieces, joined in order, are the body as shown, each line over 1,000 characters cut as it is drawn: {} pieces expected, {} held",
        want.len(),
        got.len()
    );
}

/// The pieces a line is drawn as, by the contract's rule (see the header), each made flat.
fn pieces(line: &str) -> Vec<String> {
    let mut rest: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    while rest.len() > CUT {
        assert!(!rest[CUT].is_whitespace(), "setup: the fixture's line has no white space just after a piece's first 1,000 characters");
        let window = &rest[..CUT];
        match window.iter().rposition(|c| c.is_whitespace()) {
            Some(p) if p > 0 => {
                out.push(window[..p].iter().collect::<String>());
                rest = rest[p + 1..].to_vec();
            }
            _ => {
                out.push(window.iter().collect::<String>());
                rest = rest[CUT..].to_vec();
            }
        }
    }
    out.push(rest.iter().collect::<String>());
    out.into_iter().map(|s| flat(&s)).collect()
}

/// Each piece of `line` is drawn as a text of its own; the line whole, when longer than 1,000
/// characters, is not drawn as one text.
fn assert_drawn_as_pieces(seen: &BTreeSet<String>, line: &str, what: &str) {
    let want = pieces(line);
    let n = flat(line).chars().count();
    if n > CUT {
        assert!(want.len() > 1, "setup: {what} is longer than 1,000 characters");
        assert!(!seen.contains(&flat(line)), "CM27: {what} ({n} characters) is not drawn as one line");
    }
    for (k, p) in want.iter().enumerate() {
        assert!(
            seen.contains(p),
            "CM27: {what} ({n} characters) is drawn as {} lines, cut at the last white space in each 1,000 characters, else at 1,000 characters; its piece {} ({} characters, « {}… ») is not drawn as a line of its own. Drawn texts of more than 200 characters: {:?}",
            want.len(),
            k + 1,
            p.chars().count(),
            p.chars().take(40).collect::<String>(),
            seen.iter().filter(|s| s.chars().count() > 200).map(|s| (s.chars().count(), s.chars().take(40).collect::<String>())).collect::<Vec<_>>()
        );
    }
}

fn assert_no_text_over_a_thousand(seen: &BTreeSet<String>, when: &str) {
    for s in seen {
        let n = s.chars().count();
        assert!(n <= CUT, "CM27 ({when}): no line drawn in the opened message is longer than 1,000 characters; one of {n} is drawn: « {}… »", s.chars().take(60).collect::<String>());
    }
}

/// The glyphs the frame encodes.
fn glyphs(app: &mut App) -> usize {
    app.build_scene(W, H);
    app.scene.encoding().resources.glyphs.len()
}

// ======================================================================= marks

/// A control character (but a line break or a tab) or a direction character.
fn obeyed(c: char) -> bool {
    (c.is_control() && c != '\n' && c != '\t') || matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// `s` holds no character that would be obeyed, and `left`, then something, then `right`.
fn marked_between(s: &str, left: &str, right: &str) -> bool {
    if s.chars().any(obeyed) {
        return false;
    }
    let Some(l) = s.find(left) else { return false };
    s[l + left.len()..].find(right).is_some_and(|r| r > 0)
}

/// In the place `what`, the strings `strings`: none holds a character obeyed, and one holds `left`, a
/// mark, then `right`.
fn assert_marked(strings: &[String], left: &str, right: &str, what: &str) {
    for s in strings {
        if let Some(c) = s.chars().find(|c| obeyed(*c)) {
            panic!("CM19b, CM27: in {what}, U+{:04X} is shown as a mark, never as itself: {s:?}", c as u32);
        }
    }
    assert!(
        strings.iter().any(|s| marked_between(s, left, right)),
        "CM19b, CM27: in {what}, « {left} », a mark, then « {right} », in one string: {strings:?}"
    );
}

/// The tree's strings of the nodes holding `part`, and the drawn texts holding it.
fn place(app: &mut App, part: &str) -> (Vec<String>, Vec<String>) {
    let t = T::of(app);
    let tree: Vec<String> = t.holding(part).into_iter().flat_map(|id| t.own_strings(id)).filter(|s| s.contains(part)).collect();
    let drawn: Vec<String> = drawn_in_inbox(app).into_iter().map(|d| d.text).filter(|s| s.contains(part)).collect();
    (tree, drawn)
}

/// In the place `what`, found by `part`: marked in the tree's names and in what is drawn.
fn assert_place_marked(app: &mut App, part: &str, left: &str, right: &str, what: &str) {
    let (tree, drawn) = place(app, part);
    assert!(!tree.is_empty(), "setup: {what} is in the tree (a node holding « {part} »):\n{}", T::of(app).dump());
    assert!(!drawn.is_empty(), "setup: {what} is drawn (a text holding « {part} »)");
    assert_marked(&tree, left, right, &format!("{what}, in the tree's names"));
    assert_marked(&drawn, left, right, &format!("{what}, as drawn"));
}

/// No string of the tree and no text drawn in the inbox holds a character that would be obeyed.
fn assert_nothing_obeyed(app: &mut App, view: &str) {
    let t = T::of(app);
    for id in t.reachable() {
        for s in t.own_strings(id) {
            if let Some(c) = s.chars().find(|c| obeyed(*c)) {
                panic!("CM19b, CM27 ({view}): U+{:04X} is shown as a mark in the tree's names, never as itself: {s:?}", c as u32);
            }
        }
    }
    for d in drawn_in_inbox(app) {
        if let Some(c) = d.text.chars().find(|c| obeyed(*c)) {
            panic!("CM19b, CM27 ({view}): U+{:04X} is drawn as a mark, never as itself: {:?}", c as u32, d.text);
        }
    }
}

// ======================================================================= the account form

fn open_form(app: &mut App) {
    if app.mail_account_form_open() {
        return;
    }
    app.key_pressed(&Key::Character("e".into()), Some("e"), ModifiersState::empty());
    frames(app, 2);
    assert!(app.mail_account_form_open(), "setup: `e` opens the account form while mail is on");
}

fn close_form(app: &mut App) {
    press(app, NamedKey::Escape);
    frames(app, 2);
}

fn accounts(app: &App) -> Vec<MailAccount> {
    app.mail_host.as_ref().expect("the mail host").accounts()
}

fn click_named(app: &mut App, name: &str, role_ok: impl Fn(AkRole) -> bool) {
    let t = T::of(app);
    let id = t
        .reachable()
        .into_iter()
        .find(|id| role_ok(t.role(*id)) && t.spoken(*id) == name)
        .unwrap_or_else(|| panic!("setup: « {name} » is in the tree:\n{}", t.dump()));
    act(app, id, Action::Click);
}

fn tab_to_field(app: &mut App, name: &str) {
    for _ in 0..30 {
        let t = T::of(app);
        if is_field(t.role(t.up.focus)) && t.spoken(t.up.focus) == name {
            return;
        }
        press(app, NamedKey::Tab);
    }
    panic!("setup: Tab reaches the field « {name} »:\n{}", T::of(app).dump());
}

/// The strings of `address`'s line in the open form: from its address to its « Delete on this
/// device », in the tree's order (as the check2 tests read it).
fn line_of(app: &mut App, address: &str) -> Vec<String> {
    let t = T::of(app);
    let f = t.form().unwrap_or_else(|| panic!("setup: the form is in the tree:\n{}", t.dump()));
    let mut on = false;
    let mut out = Vec::new();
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
        out.extend(t.own_strings(id));
    }
    assert!(on, "setup: the form lists the account « {address} »:\n{}", t.dump());
    out
}

fn failure_in(line: &[String]) -> bool {
    line.iter().any(|s| s.contains("could not be fetched"))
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
    cm27_an_address_in_a_contacts_entry_is_drawn_with_marks_and_named_so_in_the_tree,
    cm27_an_address_on_a_messages_line_is_drawn_with_marks_and_the_contact_compared_as_written,
    cm27_an_address_beside_sender_not_verified_and_in_from_is_drawn_with_marks,
    cm27_from_to_and_a_links_address_of_an_opened_message_are_drawn_with_marks_and_the_link_opens_as_written,
    cm27_a_body_line_over_1000_characters_is_drawn_as_several_cut_at_white_space_else_at_1000,
    cm27_an_attachments_line_and_a_links_line_over_1000_characters_are_cut_the_same_way,
    cm27_the_cut_is_for_the_drawing_only_the_body_kept_and_a_document_made_from_it_unchanged,
    cm27_a_paragraph_of_150000_characters_is_drawn_in_pieces_and_costs_no_more_than_a_short_message,
    cm26_a_deleted_account_added_again_shows_no_failure_line_until_a_new_fetch_fails,
);

mod scenarios {
    use super::*;

    fn addresses(tag: &str) -> Fixture {
        let mut f = with_mail(tag, deliver_addresses);
        open_inbox(&mut f.app);
        frames(&mut f.app, 3);
        f
    }

    // ------------------------------------------------------------------- CM19b, CM27: marks

    /// A contact's entry: « {name}, {address}, … », its address with marks; an entry named by its
    /// address alone (no display name) with marks in both places; nothing obeyed in the list.
    pub(super) fn cm27_an_address_in_a_contacts_entry_is_drawn_with_marks_and_named_so_in_the_tree() {
        let mut f = addresses("rc1-marks-entry");
        let app = &mut f.app;
        let t = T::of(app);
        assert!(t.item_starting("Ann").is_some(), "setup: Ann's entry is listed:\n{}", t.dump());
        assert_place_marked(app, "cod.exe@good.test", "ann", "cod.exe@good.test", "Ann's entry (a contact's address)");
        assert_place_marked(app, "gnp", "dan", "gnp", "the entry of a contact with no display name (its address)");
        assert_place_marked(app, ".exe@good.test", "gnp", ".exe@good.test", "the entry of a contact with no display name (its address, after the isolate)");
        assert_nothing_obeyed(app, "the list");
        done(f.app);
    }

    /// A message's line: a sender with no display name is named on its line by its address, with
    /// marks. Ann's entry opens on her message, and « Add to favourites » marks the contact of the
    /// address as written: the address compared is the one written.
    pub(super) fn cm27_an_address_on_a_messages_line_is_drawn_with_marks_and_the_contact_compared_as_written() {
        let mut f = addresses("rc1-marks-line");
        let app = &mut f.app;
        open_entry(app, "dan");
        let t = T::of(app);
        assert!(t.item_holding(S_NO_NAME).is_some(), "CM27: the contact's entry, opened, lists its message (the address compared is the one written):\n{}", t.dump());
        assert_place_marked(app, S_NO_NAME, "dan", "gnp", "the line of a message from a sender with no display name");
        assert_nothing_obeyed(app, "a contact's messages");
        back(app);

        open_entry(app, "Ann");
        let t = T::of(app);
        assert!(t.item_holding(S_MARKED).is_some(), "CM27: Ann's entry, opened, lists her message (the address compared is the one written):\n{}", t.dump());
        let fav = t.button(ADD_FAVOURITE).unwrap_or_else(|| panic!("setup: « {ADD_FAVOURITE} »:\n{}", t.dump()));
        act(app, fav, Action::Click);
        let db = app.db.clone().unwrap();
        let additions = app.rt.block_on(MailAdditions::new(db).read()).expect("the additions read");
        assert!(
            additions.is_favourite(&store(app).contact_identity(ANN)),
            "CM27: the address kept and compared is the one written: « {ADD_FAVOURITE} » marks the contact of {ANN:?}"
        );
        done(f.app);
    }

    /// « Not recognized »: a sender not verified's line shows its address beside « Sender not
    /// verified », with marks; opened, its « From: » too.
    pub(super) fn cm27_an_address_beside_sender_not_verified_and_in_from_is_drawn_with_marks() {
        let mut f = addresses("rc1-marks-not-verified");
        let app = &mut f.app;
        open_entry(app, NOT_RECOGNIZED);
        let t = T::of(app);
        let line = t.item_holding(S_STRANGER).unwrap_or_else(|| panic!("setup: the stranger's line:\n{}", t.dump()));
        let strings = t.own_strings(line);
        assert!(strings.iter().any(|s| s.contains(NOT_VERIFIED)), "setup: its line says « {NOT_VERIFIED} »: {strings:?}");
        let beside: Vec<String> = strings.into_iter().filter(|s| s.contains("lmth.exe@nowhere.test")).collect();
        assert!(!beside.is_empty(), "setup: its line names the sender's address beside « {NOT_VERIFIED} »:\n{}", t.dump());
        assert_marked(&beside, "eve", "lmth.exe@nowhere.test", "the address beside « Sender not verified », in the tree's names");
        assert_place_marked(app, "lmth.exe@nowhere.test", "eve", "lmth.exe@nowhere.test", "the address beside « Sender not verified »");
        assert_nothing_obeyed(app, "« Not recognized »");

        act(app, line, Action::Click);
        let t = T::of(app);
        assert!(t.button(HIDE).is_some(), "setup: the stranger's message opened:\n{}", t.dump());
        let (tree, drawn) = place(app, "From: ");
        let tree: Vec<String> = tree.into_iter().filter(|s| s.contains("nowhere.test")).collect();
        let drawn: Vec<String> = drawn.into_iter().filter(|s| s.contains("nowhere.test")).collect();
        assert!(!tree.is_empty() && !drawn.is_empty(), "setup: « From: » names the sender's address:\n{}", T::of(app).dump());
        assert_marked(&tree, "eve", "lmth.exe@nowhere.test", "« From: » of a message not verified, in the tree's names");
        assert_marked(&drawn, "eve", "lmth.exe@nowhere.test", "« From: » of a message not verified, as drawn");
        assert_nothing_obeyed(app, "a message not verified, opened");
        done(f.app);
    }

    /// Ann's message opened: « From: » and « To: » with marks; the link named « {text} — {address} »
    /// with marks, and its Click hands the browser the address as written.
    pub(super) fn cm27_from_to_and_a_links_address_of_an_opened_message_are_drawn_with_marks_and_the_link_opens_as_written() {
        let mut f = addresses("rc1-marks-opened");
        let app = &mut f.app;
        open_message(app, "Ann", S_MARKED);
        assert_place_marked(app, "From: ", "ann", "cod.exe@good.test", "« From: » of an opened message");
        assert_place_marked(app, "To: ", "bea", "fdp.txt@good.test", "« To: » of an opened message (a recipient with U+202D)");
        assert_place_marked(app, "To: ", "cy", "rus@good.test", "« To: » of an opened message (a recipient with U+0007)");
        assert_place_marked(app, "www.example.org/inv", "www.example.org/inv", "fdp.exe", "a link's address");
        let t = T::of(app);
        let links = t.links();
        assert_eq!(links.len(), 1, "setup: the message has one link:\n{}", t.dump());
        let name = t.spoken(links[0]);
        assert!(name.starts_with(LINK_TEXT), "setup: the link is named by its text first: « {name} »");
        assert!(marked_between(&name, "www.example.org/inv", "fdp.exe"), "CM27: the link's name in the tree shows its address with marks: {name:?}");
        assert_nothing_obeyed(app, "an opened message");

        assert!(app.browser_requests().is_empty(), "setup: nothing handed to the browser before her gesture");
        act(app, links[0], Action::Click);
        frames(app, 5);
        assert_eq!(app.browser_requests(), vec![LINK_ADDRESS.to_string()], "CM27: the address opened is the one written, its override included");
        done(f.app);
    }

    // ------------------------------------------------------------------- CM27: a long line

    fn long_lines(tag: &str) -> Fixture {
        let mut f = with_mail(tag, deliver_long_lines);
        open_inbox(&mut f.app);
        frames(&mut f.app, 3);
        f
    }

    /// The opened « Long lines »: each line over 1,000 characters drawn as its pieces; a line of
    /// exactly 1,000 drawn as one; the first and the last line as they are; nothing drawn longer than
    /// 1,000 characters; and the tree's body label holds each line whole.
    pub(super) fn cm27_a_body_line_over_1000_characters_is_drawn_as_several_cut_at_white_space_else_at_1000() {
        let mut f = long_lines("rc1-long-lines");
        let app = &mut f.app;
        open_message(app, LOU, S_LONG_LINES);
        let t = T::of(app);
        let lines = [FIRST_LINE.to_string(), long_words(), long_unbroken(), exactly_a_thousand(), long_accented(), LAST_LINE.to_string()];
        assert_body_pieces(&t, &lines, "the message « Long lines »");

        let seen = every_text_drawn(app);
        assert!(seen.contains(FIRST_LINE) && seen.contains(LAST_LINE), "setup: the message's first and last lines are drawn");
        assert_drawn_as_pieces(&seen, &long_words(), "a line of 3,599 characters with white space");
        assert_drawn_as_pieces(&seen, &long_unbroken(), "a line of 2,500 characters with no white space");
        assert_drawn_as_pieces(&seen, &long_accented(), "a line of 1,500 « é » (characters, not bytes)");
        assert!(seen.contains(&exactly_a_thousand()), "CM27: a line of exactly 1,000 characters is not longer than 1,000: drawn as one line");
        assert_no_text_over_a_thousand(&seen, "the message « Long lines »");
        done(f.app);
    }

    /// The attachment's line of « Long lines » and the link's line of « A long link », each over 1,000
    /// characters, drawn as their pieces; the tree names each whole.
    pub(super) fn cm27_an_attachments_line_and_a_links_line_over_1000_characters_are_cut_the_same_way() {
        let mut f = long_lines("rc1-long-attachment-link");
        let app = &mut f.app;
        open_message(app, LOU, S_LONG_LINES);
        let t = T::of(app);
        let name = long_attachment_name();
        let attachment = t
            .holding(&name)
            .into_iter()
            .flat_map(|id| t.own_strings(id))
            .find(|s| s.starts_with(&name) && s.contains("bytes"))
            .unwrap_or_else(|| panic!("setup: the attachment's line, its name whole, is in the tree:\n{}", t.dump()));
        assert!(attachment.chars().count() > CUT, "setup: the attachment's line is longer than 1,000 characters");
        let seen = every_text_drawn(app);
        assert_drawn_as_pieces(&seen, &attachment, "the attachment's line");
        assert_no_text_over_a_thousand(&seen, "the message « Long lines »");

        back(app);
        let t = T::of(app);
        let id = t.item_holding(S_LONG_LINK).unwrap_or_else(|| panic!("setup: the line of « {S_LONG_LINK} »:\n{}", t.dump()));
        act(app, id, Action::Click);
        let t = T::of(app);
        assert!(t.button(HIDE).is_some(), "setup: « {S_LONG_LINK} » opened:\n{}", t.dump());
        let links = t.links();
        assert_eq!(links.len(), 1, "setup: one link:\n{}", t.dump());
        let link = t.spoken(links[0]);
        assert!(
            link.starts_with(&long_link_text()) && link.ends_with(LONG_LINK_ADDRESS),
            "CM27: the link's name in the tree is unchanged, « {{text}} — {{address}} » whole: « {}… »",
            link.chars().take(60).collect::<String>()
        );
        let seen = every_text_drawn(app);
        assert_drawn_as_pieces(&seen, &link, "the link's line");
        assert_no_text_over_a_thousand(&seen, "the message « A long link »");
        done(f.app);
    }

    /// The cut is for the drawing only: the store's body holds each long line whole, and a document
    /// made from the message (« Make a document ») holds each whole.
    pub(super) fn cm27_the_cut_is_for_the_drawing_only_the_body_kept_and_a_document_made_from_it_unchanged() {
        let mut f = long_lines("rc1-long-kept");
        let app = &mut f.app;
        let lines = [long_words(), long_unbroken(), exactly_a_thousand(), long_accented()];
        let s = store(app);
        let m = s
            .messages()
            .into_iter()
            .find(|m| matches!(s.subject(&m.identity), Some(StoredBody::Tokenised(t)) if t == S_LONG_LINES))
            .expect("setup: the store holds « Long lines »");
        match s.body(&m.identity) {
            Some(StoredBody::Tokenised(body)) => {
                for l in &lines {
                    assert!(body.contains(l.as_str()), "CM27: the body kept is unchanged: it holds a line of {} characters whole", l.chars().count());
                }
            }
            other => panic!("setup: the body of « Long lines » is kept as text: {other:?}"),
        }

        open_message(app, LOU, S_LONG_LINES);
        let _ = every_text_drawn(app);
        let docs = app.docs.clone().expect("the document service");
        let before = app.rt.block_on(docs.list(None)).expect("the documents list").len();
        let t = T::of(app);
        let make = t.button(MAKE).unwrap_or_else(|| panic!("setup: « {MAKE} »:\n{}", t.dump()));
        act(app, make, Action::Click);
        let t = T::of(app);
        let thread = t.item_holding(THREAD).unwrap_or_else(|| panic!("setup: the thread « {THREAD} » in the dialog:\n{}", t.dump()));
        act(app, thread, Action::Click);
        let t = T::of(app);
        let confirm = t.button(MAKE_THE_DOCUMENT).unwrap_or_else(|| panic!("setup: « {MAKE_THE_DOCUMENT} »:\n{}", t.dump()));
        act(app, confirm, Action::Click);
        assert!(
            until(app, 20, |a| a.rt.block_on(docs.list(None)).map(|l| l.len()).unwrap_or(0) > before),
            "setup: « {MAKE_THE_DOCUMENT} » makes a document"
        );
        let all = app.rt.block_on(docs.list(None)).expect("the documents list");
        let made = all.iter().find(|d| d.title == S_LONG_LINES).unwrap_or_else(|| panic!("setup: the document is titled « {S_LONG_LINES} »"));
        let text = app.rt.block_on(docs.read(&made.id)).expect("the document reads").plain_text();
        for l in &lines {
            assert!(text.contains(l.as_str()), "CM27: a document made from the message is unchanged: it holds a line of {} characters whole", l.chars().count());
        }
        done(f.app);
    }

    /// One paragraph of 150,000 characters: drawn in pieces, its first piece and « Fetch mail » drawn,
    /// no text over 1,000 characters drawn, and the frame encodes no more glyphs than with a short
    /// message open plus `GLYPH_SLACK`, at its top and after the wheel; the tree holds it as its pieces (C-TREE TR4).
    pub(super) fn cm27_a_paragraph_of_150000_characters_is_drawn_in_pieces_and_costs_no_more_than_a_short_message() {
        let mut f = with_mail("rc1-paragraph", deliver_paragraph);
        let app = &mut f.app;
        open_inbox(app);
        open_message(app, LOU, S_SHORT);
        frames(app, 2);
        let short = glyphs(app);
        back(app);
        let t = T::of(app);
        let id = t.item_holding(S_PARAGRAPH).unwrap_or_else(|| panic!("setup: the paragraph's line:\n{}", t.dump()));
        act(app, id, Action::Click);
        let t = T::of(app);
        assert!(t.button(HIDE).is_some(), "setup: « {S_PARAGRAPH} » opened:\n{}", t.dump());
        let p = paragraph();
        assert_body_pieces(&t, &[FIRST_LINE.to_string(), p.clone(), LAST_LINE.to_string()], "the paragraph of 150,000 characters");

        let allowed = short + GLYPH_SLACK;
        let top = glyphs(app);
        assert!(
            top <= allowed,
            "CM27: one long paragraph is never one line too large to draw: the frame with the paragraph open encodes {top} glyphs, with a short message open {short} (at most {allowed})"
        );
        let drawn = drawn_in_inbox(app);
        let texts: BTreeSet<String> = drawn.iter().map(|d| flat(&d.text)).collect();
        assert!(texts.contains(FETCH_MAIL), "CM27: the inbox is drawn: « {FETCH_MAIL} » is drawn");
        assert!(texts.contains(FIRST_LINE), "CM27: the message's first line is drawn");
        let first = pieces(&p).into_iter().next().unwrap();
        assert!(texts.contains(&first), "CM27: the paragraph's first piece ({} characters) is drawn as a line of its own", first.chars().count());
        assert_no_text_over_a_thousand(&texts, "the paragraph at its top");

        for _ in 0..60 {
            wheel(app, 10.0);
        }
        let middle = glyphs(app);
        assert!(middle <= allowed, "CM27: after the wheel, the frame encodes {middle} glyphs, with a short message open {short} (at most {allowed})");
        let texts: BTreeSet<String> = drawn_in_inbox(app).iter().map(|d| flat(&d.text)).collect();
        assert!(
            texts.iter().any(|s| s.starts_with("pq")),
            "CM27: after the wheel, a piece of the paragraph is drawn; drawn: {:?}",
            texts.iter().map(|s| (s.chars().count(), s.chars().take(30).collect::<String>())).collect::<Vec<_>>()
        );
        assert_no_text_over_a_thousand(&texts, "the paragraph after the wheel");
        done(f.app);
    }

    // ------------------------------------------------------------------- CM26: a deleted account

    /// An account whose login was refused, its failure on its line; deleted in the form, then added
    /// again in the form: its line holds no failure. A fetch of it that fails puts one there again.
    pub(super) fn cm26_a_deleted_account_added_again_shows_no_failure_line_until_a_new_fetch_fails() {
        const BOB: &str = "bob@one.test";
        let mut app = unlocked("rc1-deleted-account");
        let ca = Ca::root("C-COMMS rc1 mends Test Root", "C-COMMS rc1 mends Test Authority");
        let one = app.rt.block_on(ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)));
        one.add_user(BOB, PASSWORD);
        write_account(&app, HOST_ONE, one.port(), BOB, Some(PROVIDER_ONE), WRONG);
        let der = ca.der();
        let mut answers = HashMap::new();
        answers.insert(HOST_ONE.to_string(), vec![LOOPBACK]);
        let asked = Asked::default();
        app.mail_gate_config = Arc::new(move || gate_config(der.clone(), answers.clone(), asked.clone()));
        app.mail_switch = true;
        app.install_mail_host();
        assert!(app.mail_host_installed(), "setup: the mail host is installed");
        let logins = |s: &ImapServer| s.commands().iter().filter(|c| c.name == "LOGIN").count();
        app.fetch_mail();
        assert!(until(&mut app, 60, |_| logins(&one) >= 1), "setup: the fetch tries the account's login");
        quiet(&mut app, &one);
        assert!(until(&mut app, 30, |a| T::of(a).statuses().iter().any(|s| s.contains(HOST_ONE))), "setup: the refused login is said");
        frames(&mut app, 5);

        open_form(&mut app);
        frames(&mut app, 3);
        let line = line_of(&mut app, BOB);
        assert!(failure_in(&line), "setup: the refused account's line says it could not be fetched: {line:#?}");

        // Deleted in the form.
        click_named(&mut app, DELETE_HERE, is_button);
        click_named(&mut app, DELETE, is_button);
        assert!(until(&mut app, 15, |a| accounts(a).is_empty()), "setup: « {DELETE} » deletes the account:\n{}", T::of(&mut app).dump());
        frames(&mut app, 2);

        // Added again in the form: the same address on the same server.
        open_form(&mut app);
        click_named(&mut app, ADD_AN_ACCOUNT, is_button);
        tab_to_field(&mut app, ADDRESS);
        type_text(&mut app, BOB);
        tab_to_field(&mut app, SERVER);
        type_text(&mut app, HOST_ONE);
        tab_to_field(&mut app, PASSWORD_FIELD);
        type_text(&mut app, PASSWORD);
        click_named(&mut app, ON_DEVICE, |r| r == AkRole::RadioButton);
        click_named(&mut app, ADD, is_button);
        assert!(until(&mut app, 15, |a| accounts(a).len() == 1), "setup: « {ADD} » adds the account again:\n{}", T::of(&mut app).dump());
        let again = accounts(&app);
        assert!(
            AccountId::of(&again[0].config) == AccountId::of(&EmailAccountConfig {
                imap_host: HOST_ONE.into(),
                imap_port: 993,
                smtp_host: String::new(),
                smtp_port: 0,
                username: BOB.into(),
                display_name: None
            }),
            "setup: the account added again is the same account (its server and its address)"
        );
        frames(&mut app, 3);
        open_form(&mut app);
        let line = line_of(&mut app, BOB);
        assert!(
            !failure_in(&line),
            "CM26: deleting an account forgets its failure line: added again, its line says nothing of the failure before: {line:#?}"
        );

        // Until a new fetch fails: the account added again is on port 993, where nothing listens here.
        close_form(&mut app);
        app.fetch_mail();
        assert!(
            until(&mut app, 60, |a| T::of(a).statuses().iter().any(|s| s.contains(HOST_ONE))),
            "setup: the new fetch of the account added again fails and says so: {:?}",
            T::of(&mut app).statuses()
        );
        frames(&mut app, 3);
        open_form(&mut app);
        frames(&mut app, 2);
        let line = line_of(&mut app, BOB);
        assert!(failure_in(&line), "CM26: a new fetch that fails puts its failure on the line again: {line:#?}");
        done(app);
    }
}
