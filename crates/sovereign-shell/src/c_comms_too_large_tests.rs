//! **CM8 and CM27 in the native shell: messages too large to fetch** (spec ch. 13, C-COMMS, CM8 and
//! CM27 at v2.0.227, with CM1, CM24 and CM28). Behaviours on a real, headless `App`, read and pressed
//! through the accessibility tree and its actions, as she reaches them. Nothing drives or captures
//! the desktop.
//!
//! CM8: « A message past the size bound is not fetched whole, so it has no identity (CM7) and is not
//! stored. In its place the inbox shows one line: a message too large, with its size, its date and
//! its folder, in an entry of its own (CM27), since with no identity it has no sender to be listed
//! under. Nothing guesses an identity for it. »
//!
//! CM27: « Messages too large (CM8): after « Not recognized », while any message was past the size
//! bound, an entry of its own, « Messages too large, {n} » (« 1 message too large » for one). Opened,
//! one line per such message: « A message too large to fetch: {size} MB, received {date}, in {folder}
//! ({account}) », its date the server's. Such a message has no identity, so no sender and no
//! contact; its line cannot be opened, hidden or filed, and its original stays on the server,
//! untouched. In the accessibility tree, the entry and each line are list items named as drawn; the
//! keys are the list's. Decision made by Claude Fable 5.2 (2026-11-30), based on principles set by
//! the project owner (2026-11-14). »
//!
//! **Each test is one launch of this binary in a child process, on a temporary profile of its own**
//! (`SOVEREIGN_DATA_DIR`), as the other inbox tests run. The fixture is theirs: a real fetch from the
//! mail engine's recording IMAP server on loopback, behind the persona's gate, before the inbox
//! opens; its helpers are copied from `c_comms_l4d_tests.rs` and `c_comms_cm8_unsafe_tests.rs` so
//! those files stay as their authors left them. A message past the bound is a real message whose
//! bytes exceed the engine's `MAX_MESSAGE_SIZE`: the server announces its size as its length.
//!
//! Her mail, by fixture:
//! - **three too large**: account one (`person@one.test`) holds Alice's verified message, a
//!   stranger's message with no provider's line (so « Not recognized » holds mail), one message too
//!   large in INBOX and one in Archive; account two (`person@two.test`) holds Carol's verified
//!   message and one too large in its INBOX. Each message too large claims a sender of its own
//!   (`huge@good.test`, with the provider's verifying line) and a subject of its own, which no part
//!   of the inbox may show;
//! - **one too large**: account one only, Alice's verified message and one message too large, no
//!   stranger (so « Not recognized » is not listed);
//! - **none too large**: account one only, Alice's and the stranger's messages.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - **{size} MB** (fixed by the decision owner, 2026-11-30): the bytes / 1 000 000 with one
//!   decimal, then « MB »: 34 000 000 bytes read « 34.0 MB ».
//! - **{date}** (fixed by the decision owner, 2026-11-30): the inbox's own format for a message's
//!   date on its line, `%Y-%m-%d %H:%M`, of the date the server received it (`INTERNALDATE`, kept
//!   in UTC as `received_at` is).
//! - **{account}**: the account as the opened message's « Account: » part already names it, its
//!   user name (`person@one.test`).
//! - **{folder}**: the folder's name on the server (`INBOX`, `Archive`). A folder's name, which a
//!   server chooses, is drawn and named in the tree with the same marks as a sender's text (CM19b;
//!   the decision owner, 2026-11-30): a control character or a direction override in it is shown as
//!   a mark, never as itself. Read as the CM8 and CM19b tests read a mark: no such character in any
//!   string of the tree or of what is drawn, and the text on each side of it still there with
//!   something between them; the mark's own form is not asserted. A zero-width character is not
//!   asserted either (whether it is marked is open). An ordinary name is shown unchanged.
//! - **The folder's name is shown whole up to 256 characters; past it, cut on a character and ended
//!   with « … »** (the decision owner, 2026-11-30), on screen and in the tree. A character is a Rust
//!   `char`, a Unicode scalar value: a name of exactly 256 is shown whole, one of 300 as its first
//!   256 `chars()` then « … ».
//! - **What this fixture cannot carry** (the folder tests): the recording IMAP server writes a
//!   folder's name in LIST as a quoted string, and the engine's IMAP parser takes a quoted string as
//!   7-bit text (bytes 0x01 to 0x7F) and does not decode modified UTF-7. So no name with a character
//!   past ASCII reaches the store through it: not U+202E, not a zero-width character, not an
//!   accented letter. The folder tests use the control characters U+0001 and U+007F, which pass,
//!   and ASCII names for the bound; a cut on bytes instead of characters is therefore not
//!   distinguishable here (an open point, reported with the commit).
//! - **« After « Not recognized » »**: the entry is the list item right after « Not recognized »
//!   when that is listed, and the last item of the list either way. With no « Not recognized »
//!   listed, « after » is read as « after where it would be »: last, after every contact.
//! - **The order of the lines** inside the entry is not fixed by the contract: not asserted.
//! - **« Cannot be opened, hidden or filed »**: a click on a line (its Click action), or Enter with
//!   the focus on it, leaves the entry's lines shown; no « Hide on this device », « Make a document »,
//!   « File into a thread », « Undo filing » or « Bring back » is in the tree while the entry is
//!   shown, before or after; no contact's controls (favourite, nature, filing rule) either, since it
//!   has no contact.
//! - **« The keys are the list's »**: Down moves the focus from one line to the next, Up back;
//!   Backspace, and « Back », return to the list of entries.
//! - **« No identity, so no sender and no contact »**: the sender's address and the subject a
//!   message too large wrote are no string of the tree, at any level visited; no contact's entry
//!   gains a message, and « Not recognized » counts only the stranger's.
//! - **« Its original stays on the server, untouched »**: every command the server received is in
//!   CM1's closed list, no flag changed, every mailbox holds what it held, and no `BODY` section of a
//!   message too large was served — after opening the entry and pressing on its lines.
//! - **« Named as drawn »**: the entry's and each line's spoken name (their tree name) equal a text
//!   the inbox draws (`MailInbox::drawn`).
//!
//! **The seams** are the inbox tests' own, unchanged: `App::fetch_mail`, `App::mail_gate_config`,
//! `App::install_mail_host`, `App::mail_host_installed`, the mail store read back
//! (`MailStore::messages`, `MailStore::too_large`, both exist), the inbox window's
//! `MailInbox::drawn` (exists). No new seam.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

#![allow(dead_code)]

use std::collections::{BTreeMap, HashMap};
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use accesskit::{Action, ActionRequest, NodeId, Role as AkRole, TreeId, TreeUpdate};
use chrono::{DateTime, Utc};
use sovereign_ai::docs_host::testing;
use sovereign_comms::gate::{ConsentStore, GateConfig, PinnedProvider, Resolver, Roots, Server, Timeouts};
use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailCredentials, MailStore, PasswordChoice, MAX_MESSAGE_SIZE};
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

const NOT_RECOGNIZED: &str = "Not recognized";
const BACK: &str = "Back";
const LINE_START: &str = "A message too large to fetch: ";

/// The entry's name (CM27, v2.0.227).
fn too_large_entry(n: usize) -> String {
    if n == 1 {
        "1 message too large".to_string()
    } else {
        format!("Messages too large, {n}")
    }
}

/// What every entry of « Messages too large » names, singular or plural.
fn is_too_large_entry(name: &str) -> bool {
    name == "1 message too large" || name.starts_with("Messages too large, ")
}

/// The buttons of an opened message and of a view's hidden messages (CM28), and a contact's
/// controls: none of them for a message too large.
const NO_GESTURE: [&str; 9] = [
    "Hide on this device",
    "Make a document",
    "File into a thread",
    "Undo filing",
    "Bring back",
    "Add to favourites",
    "Remove from favourites",
    "File this contact's mail into a thread",
    "Stop filing",
];

/// CM1's closed list of commands.
const CM1_COMMANDS: &[&str] = &["CAPABILITY", "LOGIN", "LIST", "EXAMINE", "UID SEARCH", "UID FETCH", "NOOP", "LOGOUT"];

// ======================================================================= the fixture's mail

const HOST_ONE: &str = "imap.one.test";
const USER_ONE: &str = "person@one.test";
const PROVIDER_ONE: &str = "mx.one.test";
const HOST_TWO: &str = "imap.two.test";
const USER_TWO: &str = "person@two.test";
const PROVIDER_TWO: &str = "mx.two.test";
const PASSWORD: &str = "app-password-for-the-too-large-tests";

const S_ALICE: &str = "Lunch on Friday";
const S_STRANGER: &str = "A stranger writes";
const S_CAROL: &str = "Hello from Carol";

/// What a message too large claims; no part of the inbox may show it (no identity, no sender).
const HUGE_ADDRESS: &str = "huge@good.test";
const HUGE_NAME: &str = "Huge Sender";
const S_HUGE: &str = "HUGESUBJECTNEVERSHOWN";

/// The sizes, in bytes, of the messages too large: past the bound, each shown apart (« 34.0 MB »,
/// « 40.0 MB », « 46.0 MB », « 35.0 MB »).
const SIZE_ONE_INBOX: u64 = 34_000_000;
const SIZE_ONE_ARCHIVE: u64 = 40_000_000;
const SIZE_TWO_INBOX: u64 = 46_000_000;
const SIZE_LONG_CUT: u64 = 35_000_000;

/// An ordinary folder name, shown unchanged.
const PLAIN_FOLDER: &str = "Plain";
/// A folder name a server chose, with control characters in it (U+0001, U+007F): shown as marks.
/// The text on each side of them.
const ODD_PARTS: [&str; 3] = ["Odd", "Name", "End"];
fn odd_folder() -> String {
    format!("{}\u{1}{}\u{7f}{}", ODD_PARTS[0], ODD_PARTS[1], ODD_PARTS[2])
}
/// The bound on a folder's name, in characters (Rust `chars()`).
const FOLDER_BOUND: usize = 256;
/// A folder name of exactly 256 characters: shown whole.
fn folder_of_256() -> String {
    let mut n = String::from("Whole-");
    while n.chars().count() < FOLDER_BOUND {
        n.push('w');
    }
    n
}
/// A folder name of 300 characters, each place's digit telling where a cut fell: shown as its
/// first 256 characters, then « … ».
fn folder_of_300() -> String {
    let mut n = String::from("Cut-");
    let mut i = 0;
    while n.chars().count() < 300 {
        n.push(char::from(b'0' + (i % 10) as u8));
        i += 1;
    }
    n
}

fn ago_hours(h: i64) -> DateTime<Utc> {
    // Whole minutes, so that the date's reading does not straddle a minute.
    let now = Utc::now() - chrono::Duration::hours(h);
    DateTime::from_timestamp(now.timestamp() / 60 * 60, 0).unwrap()
}

/// The line her provider adds when the mail passed DMARC for the `From`'s domain.
fn verified_by(provider: &str, domain: &str) -> String {
    format!("Authentication-Results: {provider};\r\n\tdkim=pass header.d={domain} header.s=s1;\r\n\tdmarc=pass (p=REJECT) header.from={domain}")
}

fn mail(above: &[String], from: &str, to: &str, subject: &str, date: DateTime<Utc>, id: &str, body: &str) -> Vec<u8> {
    let mut out = String::new();
    for l in above {
        out.push_str(l);
        out.push_str("\r\n");
    }
    out.push_str(&format!("From: {from}\r\nTo: {to}\r\nSubject: {subject}\r\nDate: {}\r\nMessage-ID: <{id}>\r\n", date.to_rfc2822()));
    out.push_str("MIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\n");
    out.push_str(body);
    out.push_str("\r\n");
    out.into_bytes()
}

/// A message of exactly `size` bytes, past the size bound, from a verified sender.
fn huge(provider: &str, to: &str, date: DateTime<Utc>, id: &str, size: u64) -> Vec<u8> {
    assert!(size > MAX_MESSAGE_SIZE, "setup: {size} bytes is past the size bound ({MAX_MESSAGE_SIZE})");
    let mut raw = mail(&[verified_by(provider, "good.test")], &format!("{HUGE_NAME} <{HUGE_ADDRESS}>"), to, S_HUGE, date, id, "");
    let mut line = 0;
    while (raw.len() as u64) < size {
        if line == 76 && (raw.len() as u64) + 2 <= size {
            raw.extend_from_slice(b"\r\n");
            line = 0;
        } else {
            raw.push(b'x');
            line += 1;
        }
    }
    assert_eq!(raw.len() as u64, size);
    raw
}

/// One message too large, as the fixture delivered it.
#[derive(Clone, Debug)]
struct Large {
    user: &'static str,
    folder: String,
    size: u64,
    date: DateTime<Utc>,
    uid: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mail {
    /// Two accounts, three messages too large, a stranger in « Not recognized ».
    ThreeTooLarge,
    /// One account, one message too large, no stranger.
    OneTooLarge,
    /// One account, none too large, a stranger.
    NoneTooLarge,
    /// One account, Alice's message, and four messages too large in folders of their own: an
    /// ordinary name, a name with control characters, a name of 256 characters, one of 300.
    OddFolders,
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

/// A mailbox's contents reduced to what a write would change: each UID with its length and a hash
/// of its bytes (the bytes themselves are tens of megabytes).
type Contents = BTreeMap<(String, String), (u32, Vec<(u32, usize, u64)>)>;

fn fnv(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

fn contents(server: &ImapServer) -> Contents {
    server
        .contents_snapshot()
        .into_iter()
        .map(|(k, (v, msgs))| (k, (v, msgs.into_iter().map(|(uid, raw)| (uid, raw.len(), fnv(&raw))).collect())))
        .collect()
}

struct Fixture {
    app: App,
    one: ImapServer,
    two: Option<ImapServer>,
    /// The messages too large, as delivered.
    large: Vec<Large>,
    /// Every mailbox's contents on each server, as the fixture left it before the inbox opened.
    before: Vec<Contents>,
}

impl Fixture {
    fn servers(&self) -> Vec<&ImapServer> {
        let mut v = vec![&self.one];
        if let Some(t) = &self.two {
            v.push(t);
        }
        v
    }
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

fn config(host: &str, port: u16, user: &str) -> EmailAccountConfig {
    EmailAccountConfig { imap_host: host.to_string(), imap_port: port, smtp_host: String::new(), smtp_port: 0, username: user.to_string(), display_name: None }
}

fn write_account(app: &App, host: &str, port: u16, user: &str, provider: Option<&str>) {
    let key = mail_key(app);
    let db = app.db.clone().expect("a store");
    let config = config(host, port, user);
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

fn logouts_now(f: &Fixture) -> Vec<usize> {
    f.servers().into_iter().map(logouts).collect()
}

/// Frames until no server received a `LOGOUT` for two seconds (at most a minute).
fn quiet(f: &mut Fixture) {
    let end = Instant::now() + Duration::from_secs(60);
    let mut last = logouts_now(f);
    let mut since = Instant::now();
    while Instant::now() < end && since.elapsed() < Duration::from_secs(2) {
        frames(&mut f.app, 1);
        std::thread::sleep(Duration::from_millis(15));
        let now = logouts_now(f);
        if now != last {
            last = now;
            since = Instant::now();
        }
    }
}

fn store(app: &App) -> MailStore {
    MailStore::open(&area(), PersonaKind::Primary, mail_key(app)).expect("the store opens again, read back")
}

/// Her mail fetched into the persona's store, the inbox not yet open.
fn with_mail(tag: &str, which: Mail) -> Fixture {
    let mut app = unlocked(tag);
    let ca = Ca::root("C-COMMS Too Large Test Root", "C-COMMS Too Large Test Authority");
    let one = app.rt.block_on(ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)));
    one.add_user(USER_ONE, PASSWORD);
    let two = (which == Mail::ThreeTooLarge).then(|| {
        let two = app.rt.block_on(ImapServer::start(HOST_TWO, ca.leaf_chain(HOST_TWO)));
        two.add_user(USER_TWO, PASSWORD);
        two
    });

    let v1 = vec![verified_by(PROVIDER_ONE, "good.test")];
    one.deliver(USER_ONE, "INBOX", &mail(&v1, "Alice <alice@good.test>", USER_ONE, S_ALICE, ago_hours(50), "alice@good.test", "Shall we?"), ago_hours(50));
    if which != Mail::OneTooLarge {
        one.deliver(USER_ONE, "INBOX", &mail(&[], "Stranger <stranger@else.test>", USER_ONE, S_STRANGER, ago_hours(45), "stranger@else.test", "Hello."), ago_hours(45));
    }
    let mut large = Vec::new();
    if matches!(which, Mail::ThreeTooLarge | Mail::OneTooLarge) {
        let d = ago_hours(30);
        let uid = one.deliver(USER_ONE, "INBOX", &huge(PROVIDER_ONE, USER_ONE, d, "huge-one-inbox@good.test", SIZE_ONE_INBOX), d);
        large.push(Large { user: USER_ONE, folder: "INBOX".into(), size: SIZE_ONE_INBOX, date: d, uid });
    }
    if which == Mail::ThreeTooLarge {
        let d = ago_hours(20);
        let uid = one.deliver(USER_ONE, "Archive", &huge(PROVIDER_ONE, USER_ONE, d, "huge-one-archive@good.test", SIZE_ONE_ARCHIVE), d);
        large.push(Large { user: USER_ONE, folder: "Archive".into(), size: SIZE_ONE_ARCHIVE, date: d, uid });
        let two = two.as_ref().unwrap();
        let v2 = vec![verified_by(PROVIDER_TWO, "good.test")];
        two.deliver(USER_TWO, "INBOX", &mail(&v2, "Carol <carol@good.test>", USER_TWO, S_CAROL, ago_hours(40), "carol@good.test", "Hi!"), ago_hours(40));
        let d = ago_hours(10);
        let uid = two.deliver(USER_TWO, "INBOX", &huge(PROVIDER_TWO, USER_TWO, d, "huge-two-inbox@good.test", SIZE_TWO_INBOX), d);
        large.push(Large { user: USER_TWO, folder: "INBOX".into(), size: SIZE_TWO_INBOX, date: d, uid });
    }

    if which == Mail::OddFolders {
        for (i, (folder, size)) in
            [(PLAIN_FOLDER.to_string(), SIZE_ONE_INBOX), (odd_folder(), SIZE_ONE_ARCHIVE), (folder_of_256(), SIZE_TWO_INBOX), (folder_of_300(), SIZE_LONG_CUT)]
                .into_iter()
                .enumerate()
        {
            one.add_mailbox(USER_ONE, &folder, None, 2000 + i as u32);
            let d = ago_hours(30 - 5 * i as i64);
            let uid = one.deliver(USER_ONE, &folder, &huge(PROVIDER_ONE, USER_ONE, d, &format!("huge-{i}@good.test"), size), d);
            large.push(Large { user: USER_ONE, folder, size, date: d, uid });
        }
    }
    write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE));
    if let Some(two) = &two {
        write_account(&app, HOST_TWO, two.port(), USER_TWO, Some(PROVIDER_TWO));
    }
    let asked = Asked::default();
    let der = ca.der();
    app.mail_gate_config = Arc::new(move || gate_config(der.clone(), &[HOST_ONE, HOST_TWO], asked.clone()));
    app.mail_switch = true;
    app.install_mail_host();
    assert!(app.mail_host_installed(), "setup: mail is on, the persona's mail host is installed");
    let mut f = Fixture { app, one, two, large, before: Vec::new() };

    quiet(&mut f);
    let before = logouts_now(&f);
    f.app.fetch_mail();
    let (one, two) = (&f.one, &f.two);
    let ok = until(&mut f.app, 90, |_| logouts(one) > before[0] && two.as_ref().map_or(true, |t| logouts(t) > before[1]));
    assert!(ok, "setup: the fetch reached every account and ended");
    // The store holds every message within the bound, and the engine kept a line for each one too large.
    let held: usize = f.servers().iter().map(|s| s.contents_snapshot().values().map(|(_, m)| m.len()).sum::<usize>()).sum();
    let within = held - f.large.len();
    let ports: Vec<(&str, u16, &str)> = {
        let mut v = vec![(HOST_ONE, f.one.port(), USER_ONE)];
        if let Some(t) = &f.two {
            v.push((HOST_TWO, t.port(), USER_TWO));
        }
        v
    };
    let mut folders: Vec<String> = vec!["INBOX".into(), "Archive".into()];
    folders.extend(f.large.iter().map(|l| l.folder.clone()));
    folders.sort();
    folders.dedup();
    let kept = |a: &App| {
        let s = store(a);
        let mut n = 0;
        for (host, port, user) in &ports {
            let id = AccountId::of(&config(host, *port, user));
            for folder in &folders {
                n += s.too_large(&id, folder).len();
            }
        }
        n
    };
    let n_large = f.large.len();
    let ok = until(&mut f.app, 60, |a| store(a).messages().len() == within && kept(a) == n_large);
    assert!(ok, "setup: the fetch stored every message within the bound ({within}) and the engine kept one line for each message too large ({n_large}, CM8)");
    frames(&mut f.app, 10);
    quiet(&mut f);
    f.app.notice = None;
    f.before = f.servers().into_iter().map(contents).collect();
    f
}

/// CM1, CM27: every command each server received is in the closed list, no flag changed, every
/// mailbox holds what it held, and no message too large was served whole.
fn originals_untouched(f: &Fixture, what: &str) {
    for (i, s) in f.servers().into_iter().enumerate() {
        for c in s.commands() {
            assert!(CM1_COMMANDS.contains(&c.name.as_str()), "CM27, CM1: {what} writes nothing to the server, yet it received {}", c.shown());
        }
        assert!(s.flag_changes().is_empty(), "CM27, CM1: {what} changed a flag on the server: {:?}", s.flag_changes());
        assert_eq!(contents(s), f.before[i], "CM27: {what} changed a mailbox's contents on the server: a message too large stays on the server, untouched");
        for l in &f.large {
            let served: Vec<_> = s.served().into_iter().filter(|x| x.uid == l.uid && x.mailbox == l.folder.as_str() && x.section.to_ascii_uppercase().contains("BODY")).collect();
            if (i == 0) == (l.user == USER_ONE) {
                assert!(served.is_empty(), "CM8: {what}: a message too large ({} in {:?}) was served: {served:?}", l.size, l.folder);
            }
        }
    }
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
    fn says(&self, text: &str) -> bool {
        self.strings().iter().any(|s| s.contains(text))
    }
    fn items(&self) -> Vec<NodeId> {
        self.reachable().into_iter().filter(|id| self.role(*id) == AkRole::ListItem).collect()
    }
    fn item_names(&self) -> Vec<String> {
        self.items().into_iter().map(|id| self.spoken(id)).collect()
    }
    fn item_starting(&self, prefix: &str) -> Option<NodeId> {
        self.items().into_iter().find(|id| self.spoken(*id).starts_with(prefix))
    }
    fn item_named(&self, name: &str) -> Option<NodeId> {
        self.items().into_iter().find(|id| self.spoken(*id) == name)
    }
    fn button(&self, name: &str) -> Option<NodeId> {
        self.reachable().into_iter().find(|id| is_button(self.role(*id)) && self.spoken(*id) == name)
    }
    fn focus(&self) -> NodeId {
        self.up.focus
    }
    fn dump(&self) -> String {
        self.reachable()
            .iter()
            .map(|id| {
                let n = self.node(*id).unwrap();
                format!("{id:?} {:?} {:?} value={:?} description={:?}", n.role(), self.spoken(*id), n.value(), n.description())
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

/// The texts the inbox draws, as it draws them.
fn drawn(app: &App) -> Vec<String> {
    app.windows
        .iter()
        .rev()
        .find_map(|w| match &w.content {
            super::WindowContent::Inbox(ib) => ib.mail.as_ref().map(|m| m.drawn().into_iter().map(|(s, _)| s).collect()),
            _ => None,
        })
        .unwrap_or_default()
}

/// Goes up (Backspace) until the list of her entries is shown.
fn to_list(app: &mut App) -> T {
    for _ in 0..4 {
        let t = T::of(app);
        if t.button(BACK).is_none() {
            break;
        }
        press(app, NamedKey::Backspace);
    }
    T::of(app)
}

/// Opens the entry `prefix` from the list.
fn entry(app: &mut App, prefix: &str) -> T {
    let t = to_list(app);
    let id = t.item_starting(prefix).unwrap_or_else(|| panic!("the entry « {prefix}… »:\n{}", t.dump()));
    click(app, id);
    T::of(app)
}

/// The list's entry of « Messages too large », if listed.
fn too_large_item(t: &T) -> Option<NodeId> {
    t.items().into_iter().find(|id| is_too_large_entry(&t.spoken(*id)))
}

/// Opens the entry of « Messages too large » from the list.
fn open_too_large(app: &mut App) -> T {
    let t = to_list(app);
    let id = too_large_item(&t).unwrap_or_else(|| panic!("CM27: an entry « Messages too large, {{n}} » or « 1 message too large »:\n{}", t.dump()));
    click(app, id);
    let t = T::of(app);
    assert!(t.button(BACK).is_some(), "CM27: the entry opens, as any entry of the list (« Back » shown):\n{}", t.dump());
    t
}

/// The lines shown, those that start as a message too large's line.
fn too_large_lines(t: &T) -> Vec<(NodeId, String)> {
    t.items().into_iter().map(|id| (id, t.spoken(id))).filter(|(_, n)| n.starts_with(LINE_START)).collect()
}

/// A line read back: its size in megabytes as written, its date, its folder, its account.
#[derive(Debug)]
struct Read {
    size: String,
    date: String,
    folder: String,
    account: String,
}

/// Reads « A message too large to fetch: {size} MB, received {date}, in {folder} ({account}) ».
fn read_line(line: &str) -> Read {
    let rest = line.strip_prefix(LINE_START).unwrap_or_else(|| panic!("CM27: the line starts « {LINE_START} »: {line:?}"));
    let (size, rest) = rest.split_once(" MB, received ").unwrap_or_else(|| panic!("CM27: « {{size}} MB, received » in {line:?}"));
    let (date, rest) = rest.rsplit_once(", in ").unwrap_or_else(|| panic!("CM27: « , in {{folder}} » in {line:?}"));
    let rest = rest.strip_suffix(')').unwrap_or_else(|| panic!("CM27: the line ends « ({{account}}) »: {line:?}"));
    let (folder, account) = rest.rsplit_once(" (").unwrap_or_else(|| panic!("CM27: « {{folder}} ({{account}}) » in {line:?}"));
    Read { size: size.to_string(), date: date.to_string(), folder: folder.to_string(), account: account.to_string() }
}

/// A size as the line shows it (the decision owner, 2026-11-30): bytes / 1 000 000, one decimal.
fn size_shown(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / 1_000_000.0)
}

/// Whether `written` is `bytes` as the line shows a size.
fn size_reads_as(written: &str, bytes: u64) -> bool {
    written == size_shown(bytes)
}

/// The date as the inbox shows a message's date on its line: in local time, in History's format (CM27, « a
/// message's date is shown in local time », decided by the project owner, 2026-12-23; until then this helper read
/// universal time). Through the same function the shell reads the offset with, so the comparison holds on any
/// machine; that the date is local and not universal is held apart, with a fixed offset, in `c_send_shell_tests.rs`.
fn date_shown(d: DateTime<Utc>) -> String {
    sovereign_ai::local_time::history_format(d)
}

/// Each message too large has one line, with its size, date, folder and account.
fn lines_match(t: &T, large: &[Large]) {
    let lines = too_large_lines(t);
    assert_eq!(lines.len(), large.len(), "CM27: one line per message too large:\n{}", t.dump());
    let mut matched = vec![false; large.len()];
    for (_, line) in &lines {
        let r = read_line(line);
        let i = large
            .iter()
            .position(|l| size_reads_as(&r.size, l.size))
            .unwrap_or_else(|| panic!("CM27: the size « {} MB » is none of the messages too large's, bytes / 1 000 000 with one decimal ({:?}): {line:?}", r.size, large.iter().map(|l| size_shown(l.size)).collect::<Vec<_>>()));
        assert!(!matched[i], "CM27: two lines for the message of {} bytes:\n{}", large[i].size, t.dump());
        matched[i] = true;
        let l = &large[i];
        assert_eq!(r.folder, l.folder, "CM27: the line names its folder: {line:?}");
        assert_eq!(r.account, l.user, "CM27: the line names its account: {line:?}");
        assert_eq!(r.date, date_shown(l.date), "CM27: the line gives the date the server received it, as the inbox shows a date: {line:?}");
    }
}

/// Nothing a message too large claimed is shown (no identity, no sender).
fn nothing_claimed(t: &T, what: &str) {
    for claim in [HUGE_ADDRESS, HUGE_NAME, S_HUGE] {
        assert!(!t.says(claim), "CM8: {what} shows « {claim} », which a message too large claimed: with no identity, nothing guesses one:\n{}", t.dump());
    }
}

/// No gesture's button, and no contact's control, while a message too large's entry is shown.
fn no_gesture(t: &T, what: &str) {
    for b in NO_GESTURE {
        assert!(t.button(b).is_none(), "CM27: {what}: « {b} » is offered, yet a message too large cannot be opened, hidden or filed, and has no contact:\n{}", t.dump());
    }
    assert!(!t.reachable().into_iter().any(|id| t.role(id) == AkRole::RadioGroup), "CM27: {what}: a contact's nature is offered:\n{}", t.dump());
}

// ======================================================================= the scenarios

mod scenarios {
    use super::*;

    /// CM8, CM27: three messages too large in two folders of one account and in another account:
    /// one entry after « Not recognized », « Messages too large, 3 »; opened, three lines, each with
    /// its size, date, folder and account; none under a contact nor in « Not recognized ».
    pub(super) fn cm27_messages_too_large_have_an_entry_of_their_own_one_line_each() {
        let mut f = with_mail("too-large-three", Mail::ThreeTooLarge);
        let t = open_inbox(&mut f.app);
        let names = t.item_names();
        let at = names.iter().position(|n| n == &too_large_entry(3)).unwrap_or_else(|| {
            panic!("CM27: an entry named « {} »:\n{}", too_large_entry(3), t.dump())
        });
        assert_eq!(names.iter().filter(|n| is_too_large_entry(n)).count(), 1, "CM27: one entry for every message too large: {names:?}");
        let nr = names.iter().position(|n| n.starts_with(NOT_RECOGNIZED)).unwrap_or_else(|| panic!("setup: « Not recognized » is listed: {names:?}"));
        assert_eq!(names[nr], "Not recognized, 1 message", "CM24, CM27: « Not recognized » counts the stranger's message only: {names:?}");
        assert_eq!(at, nr + 1, "CM27: the entry comes right after « Not recognized »: {names:?}");
        nothing_claimed(&t, "the list");

        let t = open_too_large(&mut f.app);
        lines_match(&t, &f.large);
        nothing_claimed(&t, "the entry « Messages too large »");

        // None under a contact, none in « Not recognized ».
        for (prefix, subject) in [("Alice", S_ALICE), ("Carol", S_CAROL), (NOT_RECOGNIZED, S_STRANGER)] {
            let t = entry(&mut f.app, prefix);
            assert!(t.says(subject), "setup: « {prefix} » shows « {subject} »:\n{}", t.dump());
            assert!(too_large_lines(&t).is_empty(), "CM27: a message too large is listed in « {prefix} »:\n{}", t.dump());
            assert!(!t.says("too large"), "CM27: « {prefix} » says a message too large:\n{}", t.dump());
            nothing_claimed(&t, prefix);
        }
        let t = to_list(&mut f.app);
        assert!(t.item_starting(HUGE_NAME).is_none() && t.item_starting(HUGE_ADDRESS).is_none(), "CM8: no contact for a message too large:\n{}", t.dump());
        done(f);
    }

    /// CM27: no entry while no message was past the size bound.
    pub(super) fn cm27_no_entry_without_a_message_too_large() {
        let mut f = with_mail("too-large-none", Mail::NoneTooLarge);
        let t = open_inbox(&mut f.app);
        let names = t.item_names();
        assert!(names.iter().any(|n| n.starts_with(NOT_RECOGNIZED)), "setup: « Not recognized » is listed: {names:?}");
        assert!(!names.iter().any(|n| is_too_large_entry(n) || n.contains("too large")), "CM27: no entry of messages too large when there is none: {names:?}");
        assert!(!drawn(&f.app).iter().any(|s| s.contains("too large")), "CM27: nothing drawn of messages too large when there is none: {:?}", drawn(&f.app));
        done(f);
    }

    /// CM27: « 1 message too large » for one; with no « Not recognized » listed, the entry is last,
    /// after every contact.
    pub(super) fn cm27_one_message_too_large_is_said_in_the_singular_and_listed_last() {
        let mut f = with_mail("too-large-one", Mail::OneTooLarge);
        let t = open_inbox(&mut f.app);
        let names = t.item_names();
        assert!(!names.iter().any(|n| n.starts_with(NOT_RECOGNIZED)), "setup: no « Not recognized »: {names:?}");
        assert!(!names.iter().any(|n| n == "Messages too large, 1"), "CM27: the singular is « 1 message too large », not « Messages too large, 1 »: {names:?}");
        let at = names.iter().position(|n| n == &too_large_entry(1)).unwrap_or_else(|| panic!("CM27: an entry named « {} »:\n{}", too_large_entry(1), t.dump()));
        assert_eq!(at, names.len() - 1, "CM27: with no « Not recognized », the entry is last, after every contact: {names:?}");
        assert!(names[..at].iter().any(|n| n.starts_with("Alice")), "setup: Alice's entry is listed: {names:?}");
        let t = open_too_large(&mut f.app);
        lines_match(&t, &f.large);
        done(f);
    }

    /// CM27: the entry is after « Not recognized » and last in the list.
    pub(super) fn cm27_the_entry_is_after_not_recognized_and_last() {
        let mut f = with_mail("too-large-order", Mail::ThreeTooLarge);
        let t = open_inbox(&mut f.app);
        let names = t.item_names();
        let at = names.iter().position(|n| is_too_large_entry(n)).unwrap_or_else(|| panic!("CM27: the entry is listed: {names:?}"));
        let nr = names.iter().position(|n| n.starts_with(NOT_RECOGNIZED)).unwrap_or_else(|| panic!("setup: « Not recognized » is listed: {names:?}"));
        assert!(at > nr, "CM27: the entry is after « Not recognized », never before: {names:?}");
        assert_eq!(at, names.len() - 1, "CM27: the entry is the list's last: {names:?}");
        for c in ["Alice", "Carol"] {
            let i = names.iter().position(|n| n.starts_with(c)).unwrap_or_else(|| panic!("setup: {c}'s entry: {names:?}"));
            assert!(i < nr, "CM27: her contacts first, then « Not recognized », then the entry: {names:?}");
        }
        // The keyboard reaches it as any entry: Down from the first entry lands on it at the end.
        for _ in 0..names.len() {
            press(&mut f.app, NamedKey::ArrowDown);
        }
        let t = T::of(&mut f.app);
        assert!(is_too_large_entry(&t.spoken(t.focus())), "CM27: the list's keys reach the entry (Down to the last): focus on {:?}:\n{}", t.spoken(t.focus()), t.dump());
        press(&mut f.app, NamedKey::Enter);
        let t = T::of(&mut f.app);
        assert_eq!(too_large_lines(&t).len(), 3, "CM27: Enter opens the entry, as any entry:\n{}", t.dump());
        done(f);
    }

    /// CM27: a line cannot be opened, hidden or filed; the keys are the list's; Backspace and
    /// « Back » return to the list.
    pub(super) fn cm27_a_line_of_a_message_too_large_has_no_gesture() {
        let mut f = with_mail("too-large-gestures", Mail::ThreeTooLarge);
        open_inbox(&mut f.app);
        let t = open_too_large(&mut f.app);
        no_gesture(&t, "the entry shown");
        let lines = too_large_lines(&t);
        assert_eq!(lines.len(), 3, "setup: three lines:\n{}", t.dump());

        // A click on each line leaves the lines shown.
        for (id, name) in &lines {
            click(&mut f.app, *id);
            frames(&mut f.app, 5);
            let t = T::of(&mut f.app);
            assert_eq!(too_large_lines(&t).len(), 3, "CM27: a click on « {name} » opens nothing: the lines stay shown:\n{}", t.dump());
            no_gesture(&t, "after a click on a line");
            nothing_claimed(&t, "after a click on a line");
        }

        // The list's keys: Down and Up move between the lines; Enter opens nothing.
        let t = T::of(&mut f.app);
        act(&mut f.app, lines[0].0, Action::Focus);
        let t0 = T::of(&mut f.app);
        let first = t0.spoken(t0.focus());
        assert!(first.starts_with(LINE_START), "CM27: a line takes the focus, as a list item: {first:?}:\n{}", t.dump());
        press(&mut f.app, NamedKey::ArrowDown);
        let t1 = T::of(&mut f.app);
        let second = t1.spoken(t1.focus());
        assert!(second.starts_with(LINE_START) && second != first, "CM27: Down moves to the next line: from {first:?} to {second:?}");
        press(&mut f.app, NamedKey::ArrowUp);
        let t2 = T::of(&mut f.app);
        assert_eq!(t2.spoken(t2.focus()), first, "CM27: Up moves back to the line before");
        press(&mut f.app, NamedKey::Enter);
        frames(&mut f.app, 5);
        let t = T::of(&mut f.app);
        assert_eq!(too_large_lines(&t).len(), 3, "CM27: Enter on a line opens nothing:\n{}", t.dump());
        no_gesture(&t, "after Enter on a line");

        // Backspace returns to the list.
        press(&mut f.app, NamedKey::Backspace);
        let t = T::of(&mut f.app);
        assert!(t.button(BACK).is_none() && too_large_item(&t).is_some(), "CM27: Backspace returns to the list of entries:\n{}", t.dump());

        // « Back » too.
        let t = open_too_large(&mut f.app);
        let back = t.button(BACK).unwrap();
        click(&mut f.app, back);
        let t = T::of(&mut f.app);
        assert!(t.button(BACK).is_none() && too_large_item(&t).is_some(), "CM27: « Back » returns to the list of entries:\n{}", t.dump());
        done(f);
    }

    /// CM27: in the tree, the entry and each line are list items named as drawn.
    pub(super) fn cm27_the_entry_and_its_lines_are_list_items_named_as_drawn() {
        let mut f = with_mail("too-large-tree", Mail::ThreeTooLarge);
        let t = open_inbox(&mut f.app);
        let id = t.item_named(&too_large_entry(3)).unwrap_or_else(|| panic!("CM27: a list item named exactly « {} »:\n{}", too_large_entry(3), t.dump()));
        assert_eq!(t.role(id), AkRole::ListItem, "CM27: the entry is a list item");
        let d = drawn(&f.app);
        assert!(d.iter().any(|s| s == &too_large_entry(3)), "CM27: the entry is named as drawn; drawn: {d:?}");

        let t = open_too_large(&mut f.app);
        let lines = too_large_lines(&t);
        assert_eq!(lines.len(), 3, "CM27: three list items, one per message too large:\n{}", t.dump());
        let d = drawn(&f.app);
        for (id, name) in &lines {
            assert_eq!(t.role(*id), AkRole::ListItem, "CM27: « {name} » is a list item");
            assert!(d.iter().any(|s| s == name), "CM27: « {name} » is named as drawn; drawn: {d:?}");
        }
        for s in d.iter().filter(|s| s.starts_with(LINE_START)) {
            assert!(lines.iter().any(|(_, n)| n == s), "CM27: the drawn line « {s} » is a list item named so:\n{}", t.dump());
        }
        done(f);
    }

    /// CM27, CM1: a message too large's original stays on the server, untouched, whatever she does
    /// with its entry.
    pub(super) fn cm27_a_message_too_large_stays_on_the_server_untouched() {
        let mut f = with_mail("too-large-server", Mail::ThreeTooLarge);
        originals_untouched(&f, "the fetch");
        open_inbox(&mut f.app);
        let t = open_too_large(&mut f.app);
        for (id, _) in too_large_lines(&t) {
            click(&mut f.app, id);
            press(&mut f.app, NamedKey::Enter);
            press(&mut f.app, NamedKey::Space);
        }
        frames(&mut f.app, 10);
        quiet(&mut f);
        originals_untouched(&f, "opening the entry and pressing on its lines");
        done(f);
    }

    /// The line of the message too large of `size` bytes, read: its spoken name, read back.
    fn line_by_size(t: &T, size: u64) -> (String, Read) {
        let lines = too_large_lines(t);
        let (_, line) = lines
            .iter()
            .find(|(_, n)| n.starts_with(&format!("{LINE_START}{} MB, ", size_shown(size))))
            .unwrap_or_else(|| panic!("CM27: a line « {LINE_START}{} MB, … »:\n{}", size_shown(size), t.dump()));
        (line.clone(), read_line(line))
    }

    /// No control or direction character in any string of the tree nor in any drawn text.
    fn no_raw_controls(t: &T, drawn: &[String], what: &str) {
        let bad = |c: char| (c.is_control() && c != '\n' && c != '\t') || matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}');
        for s in t.strings() {
            if let Some(c) = s.chars().find(|c| bad(*c)) {
                panic!("CM19b, CM27: U+{:04X} in {what}, in the tree, is shown as a mark, never as itself: {s:?}", c as u32);
            }
        }
        for s in drawn {
            if let Some(c) = s.chars().find(|c| bad(*c)) {
                panic!("CM19b, CM27: U+{:04X} in {what}, as drawn, is shown as a mark, never as itself: {s:?}", c as u32);
            }
        }
    }

    /// CM19b, CM27: a folder's name, chosen by a server, is drawn and named with a sender's marks: its
    /// control characters shown as marks, the text around them kept; an ordinary name unchanged.
    pub(super) fn cm27_a_folder_name_is_shown_with_the_marks_of_a_senders_text() {
        let mut f = with_mail("too-large-folder-marks", Mail::OddFolders);
        open_inbox(&mut f.app);
        let t = open_too_large(&mut f.app);
        let d = drawn(&f.app);
        no_raw_controls(&t, &d, "a folder's name");

        // The ordinary name: unchanged, in the tree and as drawn.
        let (line, r) = line_by_size(&t, SIZE_ONE_INBOX);
        assert_eq!(r.folder, PLAIN_FOLDER, "CM27: an ordinary folder name is shown unchanged: {line:?}");
        assert!(d.iter().any(|s| s == &line), "CM27: the line is drawn as named: {line:?}; drawn: {d:?}");

        // The name with control characters: each a mark, the text on each side kept, in order.
        let (line, r) = line_by_size(&t, SIZE_ONE_ARCHIVE);
        let name = &r.folder;
        let a = name.find(ODD_PARTS[0]).unwrap_or_else(|| panic!("CM27: the folder's text « {} » is kept: {line:?}", ODD_PARTS[0]));
        let b = name.find(ODD_PARTS[1]).unwrap_or_else(|| panic!("CM27: the folder's text « {} » is kept: {line:?}", ODD_PARTS[1]));
        let c = name.rfind(ODD_PARTS[2]).unwrap_or_else(|| panic!("CM27: the folder's text « {} » is kept: {line:?}", ODD_PARTS[2]));
        assert!(
            a + ODD_PARTS[0].len() < b && b + ODD_PARTS[1].len() < c,
            "CM19b, CM27: each control character of the folder's name is a mark between the text around it: {name:?} in {line:?}"
        );
        assert_ne!(name, &odd_folder(), "CM19b, CM27: the folder's name is not shown as the server wrote it: {line:?}");
        assert!(d.iter().any(|s| s == &line), "CM27: the marked line is drawn as named: {line:?}; drawn: {d:?}");
        done(f);
    }

    /// CM27: a folder's name is shown whole up to 256 characters; past it, its first 256 characters
    /// then « … », on screen and in the tree.
    pub(super) fn cm27_a_folder_name_is_shown_whole_up_to_256_characters_then_cut() {
        let mut f = with_mail("too-large-folder-bound", Mail::OddFolders);
        open_inbox(&mut f.app);
        let t = open_too_large(&mut f.app);
        let d = drawn(&f.app);

        let (line, r) = line_by_size(&t, SIZE_TWO_INBOX);
        assert_eq!(r.folder, folder_of_256(), "CM27: a folder's name of exactly {FOLDER_BOUND} characters is shown whole: {line:?}");
        assert!(d.iter().any(|s| s == &line), "CM27: drawn as named: {line:?}; drawn: {d:?}");

        let (line, r) = line_by_size(&t, SIZE_LONG_CUT);
        let cut: String = folder_of_300().chars().take(FOLDER_BOUND).collect::<String>() + "\u{2026}";
        assert_eq!(r.folder, cut, "CM27: a folder's name of 300 characters is shown as its first {FOLDER_BOUND} then « … »: {line:?}");
        assert!(d.iter().any(|s| s == &line), "CM27: the cut line is drawn as named, on screen as in the tree: {line:?}; drawn: {d:?}");
        assert!(!t.says(&folder_of_300()) && !d.iter().any(|s| s.contains(&folder_of_300())), "CM27: the whole name past the bound is not shown");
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
    cm27_messages_too_large_have_an_entry_of_their_own_one_line_each,
    cm27_no_entry_without_a_message_too_large,
    cm27_one_message_too_large_is_said_in_the_singular_and_listed_last,
    cm27_the_entry_is_after_not_recognized_and_last,
    cm27_a_line_of_a_message_too_large_has_no_gesture,
    cm27_the_entry_and_its_lines_are_list_items_named_as_drawn,
    cm27_a_message_too_large_stays_on_the_server_untouched,
    cm27_a_folder_name_is_shown_with_the_marks_of_a_senders_text,
    cm27_a_folder_name_is_shown_whole_up_to_256_characters_then_cut,
);

/// One launch, run by its parent test in a child process on a profile of its own.
#[test]
#[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    match scenario.as_str() {
        "cm27_messages_too_large_have_an_entry_of_their_own_one_line_each" => scenarios::cm27_messages_too_large_have_an_entry_of_their_own_one_line_each(),
        "cm27_no_entry_without_a_message_too_large" => scenarios::cm27_no_entry_without_a_message_too_large(),
        "cm27_one_message_too_large_is_said_in_the_singular_and_listed_last" => scenarios::cm27_one_message_too_large_is_said_in_the_singular_and_listed_last(),
        "cm27_the_entry_is_after_not_recognized_and_last" => scenarios::cm27_the_entry_is_after_not_recognized_and_last(),
        "cm27_a_line_of_a_message_too_large_has_no_gesture" => scenarios::cm27_a_line_of_a_message_too_large_has_no_gesture(),
        "cm27_the_entry_and_its_lines_are_list_items_named_as_drawn" => scenarios::cm27_the_entry_and_its_lines_are_list_items_named_as_drawn(),
        "cm27_a_message_too_large_stays_on_the_server_untouched" => scenarios::cm27_a_message_too_large_stays_on_the_server_untouched(),
        "cm27_a_folder_name_is_shown_with_the_marks_of_a_senders_text" => scenarios::cm27_a_folder_name_is_shown_with_the_marks_of_a_senders_text(),
        "cm27_a_folder_name_is_shown_whole_up_to_256_characters_then_cut" => scenarios::cm27_a_folder_name_is_shown_whole_up_to_256_characters_then_cut(),
        other => panic!("unknown scenario {other}"),
    }
}
