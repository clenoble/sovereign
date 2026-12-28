//! **CM29 — Mail's own files are written as Sovereign's sealed files are, and one that does not open is
//! said** (spec ch. 13, *Email, read-only — contract (C-COMMS)*, spec v2.0.287), the desktop shell's part.
//!
//! The contract's words held here:
//! - « every file of a persona's mail area, the index, each kept message, the accounts, the passwords kept
//!   on this device and the gate's consents, is written owner-only where the system has modes [...] »;
//! - « When one of the four files mail opens at the unlock (the index, the accounts, the passwords, the
//!   consents) cannot be read with the persona's key, mail stays off for that persona, as today, and nothing
//!   of that file is read or changed. It is said in Sovereign's words, naming the file by what it holds,
//!   never by its name on the disk: « Your mail could not be opened: {what} cannot be read. It may have been
//!   changed while Sovereign was closed, or a write was cut short (a crash, a full disk). Sovereign left it as it
//!   is. », {what} being « its list of messages », « its accounts », « its saved passwords » or « its
//!   permissions for mail servers ». (The sentence decided by the project owner, 2026-12-11, spec v2.0.293; through
//!   v2.0.292 it ended « Nothing was changed. ».) It is said once at the unlock, as a notice (SQ6: in the tree, read once,
//!   no focus taken), and again wherever she reaches for mail: `e` opens the account form on that sentence,
//!   and the inbox shows it in place of its list. »
//! - « Beside the sentence, « Set it aside and start again » and « Not now ». « Not now » changes nothing.
//!   « Set it aside and start again » asks first, saying what follows for that file: [...]; then « The file
//!   is kept beside the others, not deleted. », with « Start again » and « Cancel », the focus on « Cancel ».
//!   « Start again » renames the file with its date, unchanged, and opens mail with that part empty; the
//!   other files stay as they are. Each button is in the tree by its name and answers Enter and Space;
//!   Escape answers as « Cancel » or « Not now ». »
//! - « Its persona's alone: what is said and done is the persona's whose file it is (CM22); the other
//!   persona's mail is not touched and its session says nothing of it. »
//! - Its tests line: « on a system with modes, each of the five kinds of file owner-only after a write; a
//!   file cut short, one altered and one sealed by the other persona's key, for each of the four: mail off,
//!   the notice once at the unlock in the tree, the account form and the inbox showing the sentence with its
//!   {what}; « Not now » and « Cancel » leaving the file byte for byte; « Start again » keeping it under its
//!   new name, byte for byte, and mail opening with that part empty and the others' contents unchanged; the
//!   other persona's session saying nothing; the buttons by the keys. What the notice says is in the tree,
//!   not heard. »
//! - And, from the decision on its sentence and gesture (decision made by Claude Fable 5.2, 2026-12-10, based
//!   on principles set by the project owner, 2026-11-14), for the list of messages the question also says, in
//!   substance, that a message no longer on the server is not shown again and stays on this device; and the
//!   messages fetched again come back under the same identity, her additions found on them (CM7, CM15).
//!
//! The source scan (« No file of mail is written another way ») is the engine's test
//! `crates/sovereign-comms/tests/mail_files_cm29_source.rs`.
//!
//! **How**: behaviours on a real, headless `App` whose mail is fetched from the mail engine's recording IMAP
//! server on loopback, behind the persona's gate, as `rc1_mends_mail_tests.rs` fetches it (its fixture is
//! copied here, reduced); read and pressed through the accessibility tree and its actions, the keys and the
//! pointer (`App::handle_click` at a node's bounds, as `c_send_shell_tests.rs` clicks). Each test is one
//! launch of this binary in a child process, on a temporary profile of its own (`SOVEREIGN_DATA_DIR`); the
//! other persona's test is two launches on one profile. Nothing drives or captures the desktop.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not edit it):
//! - **« The unlock »** is `App::install_mail_host` with the switch on, after the persona's key and store are
//!   set, as `cm24_inbox_says_tests.rs` reads « when the store is next opened »: what the shell does at every
//!   unlock. Mail is closed before a file is damaged by turning the switch off and calling it again, which
//!   closes the host as a lock does.
//! - **The four files**, where today's code puts them (read in `mail/mod.rs`, `mail/accounts.rs`,
//!   `gate/consents.rs`): the list of messages, `mail_store/index.sealed`; the accounts,
//!   `mail_accounts/accounts.sealed`; the passwords, `mail_accounts/credentials.sealed`; the permissions,
//!   `mail_consents.sealed` at the area's root; for the other persona, `mail_store.duress/`,
//!   `mail_accounts.duress/` and `mail_consents.duress.sealed` in its own area. Each fixture checks, as
//!   setup, that the file is there before it is damaged.
//! - **« Cut short »**: its first half kept. **« Altered »**: one byte in its middle changed, its length
//!   kept. **« Sealed by the other persona's key »**: the other persona's own file of the same kind, written by
//!   the engine under that persona's key (`MailStore`, `MailAccounts`, `MailCredentials`, `ConsentStore` opened
//!   for the duress persona), copied in its place.
//! - **« Mail stays off »**: `App::mail_host_installed()` is false, and a fetch asked (`App::fetch_mail`)
//!   reaches no server (no new `LOGIN` at the recording server within two seconds of frames).
//! - **« Nothing of that file is read or changed »**: every file of the persona's mail parts (the two folders
//!   and the consents' file, with anything beside it named for them) is byte for byte as it was, and no file
//!   is added, from the unlock to her answer; held again after « Not now » and after « Cancel ».
//! - **« Naming the file by what it holds, never by its name on the disk »**: the sentence, word for word, with
//!   its {what}; and no string of the tree (a node's spoken name, label, value, description) holds `.sealed`,
//!   `mail_store`, `mail_accounts` or `mail_consents`, at the unlock, in the form, in the inbox, in the question.
//! - **« Said once at the unlock, as a notice (SQ6: in the tree, read once, no focus taken) »**: over the
//!   frames from the unlock (`UNLOCK_FRAMES`), a node with a live setting other than off holds the sentence in
//!   one of its strings at some frame; it is heard once by the Windows adapter's rule (as
//!   `cm24_inbox_says_tests.rs` hears); and at no frame is the focus on a node holding it, inside such a node's
//!   branch, inside a dialog whose branch holds it, or on a node of role `Status`. SQ6 as written in ch. 12 is
//!   an alert dialog that holds the focus; CM29's own words (« no focus taken ») are held.
//! - **« `e` opens the account form on that sentence »**: after `e`, a modal dialog named « Email accounts »
//!   (the form's name, CM26) whose branch holds the sentence and the two buttons. **« The inbox shows it in place
//!   of its list »**: after `i`, the inbox is the top window, no modal dialog is shown, the tree holds the
//!   sentence and the two buttons, and no list item. **« Beside the sentence »**: the two buttons are held in
//!   the form and in the inbox; whether the notice at the unlock carries them is not held.
//! - **« Escape answers as « Not now » »** on the form's sentence: the tests close what is open with Escape
//!   (at most four times), reading that an answer that changes nothing also closes the form it is in, as
//!   Escape closes every dialog (SQ4). An inbox that Escape does not close is taken off the screen by the test
//!   (setup), never the form.
//! - **« Asks first »**: a modal dialog (role `Dialog` or `AlertDialog`) whose branch holds the line of what
//!   follows for that file, word for word, and « The file is kept beside the others, not deleted. », with the
//!   buttons « Start again » and « Cancel » in it, and the tree's focus on its « Cancel ». **For the list of
//!   messages** the spec's sentence is « Your messages will be fetched again from your providers. », held word
//!   for word; the second fact, which the spec on this branch does not word, is held in substance: the
//!   question's branch holds « no longer » and « this device ».
//! - **« Renames the file with its date, unchanged »**: after « Start again », one file that was not there,
//!   in the same folder, holds the damaged bytes exactly; its name holds the original's name up to its first
//!   dot (`index`, `accounts`, `credentials`, `mail_consents`) and today's date, local or UTC, written
//!   `YYYY-MM-DD` or `YYYYMMDD` (the file was damaged today, so its own date is today's too). **« Nothing is
//!   deleted »**: every file of the mail parts that was there before is still there, the set-aside one under
//!   its new name.
//! - **« Opens mail with that part empty; the other files stay as they are »** (the tests line: « the others'
//!   contents unchanged »): `App::mail_host_installed()` becomes true; read through the engine with the
//!   persona's keys, that part is empty (no message; no account; no password for the fixture's account; no
//!   consent) and the three others hold what they held (the messages' identities, folders and hides; the
//!   accounts; the account's password; the consents with their dates). Contents, not bytes: a store that opens
//!   may seal its index again. For the list of messages, the server is emptied before (setup), so that no
//!   fetch can fill the list again before it is read; its kept originals are byte for byte as they were.
//!   Afterwards `e` and `i` no longer say the sentence.
//! - **« The other persona's session says nothing of it »**: a first launch damages the primary's accounts'
//!   file and unlocks the primary; a second launch, on the same profile, unlocks the duress persona: over its
//!   frames no string of the tree holds « Your mail could not be opened » nor any of the four sentences, none
//!   is heard, and neither `e` nor `i` shows one; **« its own mail opens »**: its host is installed and `e`
//!   lists its account. The primary's mail parts are byte for byte as the first launch left them.
//! - **Owner-only after a write**: after a fetch, each of the five kinds is in the area; on a system with
//!   modes (Unix), each file has no permission for its group or others (`mode & 0o077 == 0`). Windows has no
//!   such modes: ch. 07's helper leaves access to the per-user profile's ACL there, and what can be seen of it
//!   after the writes is held on every system: no temporary file left beside mail's files (no name ending in
//!   `.tmp`).
//! - **Messages fetched again** (the list set aside): the server held three messages; one was filed into a
//!   thread (CM15, her addition, through `MailAdditions`), one hidden by her (CM3, through `MailStore::hide`),
//!   one taken off the server before the index was damaged. After « Start again » and « Fetch mail » (its
//!   button, by a screen reader's Click): the store holds exactly the two still on the server, under the
//!   identities they had; the filing is found on the filed one (`MailStore::filed`); the one no longer on the
//!   server is not in the store, not on the contact's lines, and its kept original is still in the area byte
//!   for byte. **The hide is held** since the question says « A message you hid is shown again. » (decision
//!   made by Claude Fable 5.2, 2026-12-10, based on principles set by the project owner, 2026-11-14): the
//!   question holds that sentence, and the message she hid is listed under Kim and not hidden in the store.
//!
//! **The seams** (they exist): those of `rc1_mends_mail_tests.rs` and `cm24_inbox_says_tests.rs`
//! (`App::mail_gate_config`, `App::mail_switch`, `App::install_mail_host`, `App::mail_host_installed`,
//! `App::fetch_mail`, the accounts, passwords and consents written in the persona's mail area before the host
//! opens them, `App::key_pressed`, `App::a11y_action`, `App::build_scene`, `App::build_a11y_tree`),
//! `App::handle_click`, and the engine's `MailStore`, `MailAccounts`, `MailCredentials`, `ConsentStore`,
//! `MailAdditions`. No new seam is named.
//!
//! **Today**: a file that does not open leaves mail off with no word (the passwords' file is not read at the
//! unlock, so mail opens with it unreadable): every test that waits for the sentence is red there; the owner-only
//! test is red on Unix (today's writer takes the process's umask) and passes on Windows.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file.
//! A test that looks wrong is reported, not worked around.

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use accesskit::{Action, ActionRequest, Live, NodeId, Role as AkRole, TreeId, TreeUpdate};
use accesskit_consumer::{common_filter, FilterResult, Node as CNode, Tree, TreeChangeHandler};
use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};
use sovereign_ai::docs_host::testing;
use sovereign_comms::gate::{ConsentStore, GateConfig, PinnedProvider, Resolver, Roots, Server, Timeouts};
use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailAdditions, MailCredentials, MailStore, MessageIdentity, PasswordChoice};
use sovereign_comms::EmailAccountConfig;
use sovereign_core::auth::PersonaKind;
use sovereign_crypto::account_key::AccountKey;
use sovereign_crypto::master_key::MasterKey;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::Thread;
use sovereign_db::GraphDB;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::first_run_tests::{is_button, launch, profile, shut_runtime, CHILD_VAR, H, W};
use super::{App, WindowContent};
use crate::gate_support::{Ca, LOOPBACK};
use crate::imap_server::ImapServer;

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= the contract's words

const SENTENCE_START: &str = "Your mail could not be opened";
const SET_ASIDE: &str = "Set it aside and start again";
const NOT_NOW: &str = "Not now";
const START_AGAIN: &str = "Start again";
const CANCEL: &str = "Cancel";
const KEPT_LINE: &str = "The file is kept beside the others, not deleted.";
/// The list of messages' question, its last sentence.
const HID_SHOWN_AGAIN: &str = "A message you hid is shown again.";
/// The account form's name (CM26).
const TITLE: &str = "Email accounts";
const FETCH_MAIL: &str = "Fetch mail";
/// What no string of the tree may hold: the files' names on the disk.
const DISK_NAMES: [&str; 4] = [".sealed", "mail_store", "mail_accounts", "mail_consents"];

/// Frames drawn after the unlock, over which the notice is looked for and heard.
const UNLOCK_FRAMES: usize = 40;

/// One of the four files mail opens at the unlock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Index,
    Accounts,
    Passwords,
    Consents,
}

impl Part {
    const ALL: [Part; 4] = [Part::Index, Part::Accounts, Part::Passwords, Part::Consents];

    fn what(self) -> &'static str {
        match self {
            Part::Index => "its list of messages",
            Part::Accounts => "its accounts",
            Part::Passwords => "its saved passwords",
            Part::Consents => "its permissions for mail servers",
        }
    }

    fn sentence(self) -> String {
        format!(
            "Your mail could not be opened: {} cannot be read. It may have been changed while Sovereign was closed, \
             or a write was cut short (a crash, a full disk). Sovereign left it as it is.",
            self.what()
        )
    }

    /// The question's line of what follows for that file.
    fn follows(self) -> &'static str {
        match self {
            Part::Index => "Your messages will be fetched again from your providers.",
            Part::Accounts => "You will add your accounts again.",
            Part::Passwords => "You will type each account's password again.",
            Part::Consents => "Each mail server will ask for your permission again at its first connection.",
        }
    }

    /// The file's path in `area`.
    fn path(self, area: &Area) -> PathBuf {
        match self {
            Part::Index => area.root.join(area.store).join("index.sealed"),
            Part::Accounts => area.root.join(area.accounts).join("accounts.sealed"),
            Part::Passwords => area.root.join(area.accounts).join("credentials.sealed"),
            Part::Consents => area.root.join(format!("{}.sealed", area.consents)),
        }
    }

    /// The original's name up to its first dot.
    fn stem(self) -> &'static str {
        match self {
            Part::Index => "index",
            Part::Accounts => "accounts",
            Part::Passwords => "credentials",
            Part::Consents => "mail_consents",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Damage {
    CutShort,
    Altered,
    OtherPersonasKey,
}

// ======================================================================= the fixture's mail (invented)

const HOST_ONE: &str = "imap.one.test";
const USER_ONE: &str = "person@one.test";
const PROVIDER_ONE: &str = "mx.one.test";
const PASSWORD: &str = "app-password-for-the-cm29-tests";

const OTHER_HOST: &str = "imap.other.test";
const OTHER_USER: &str = "someone-else@other.test";
const OTHER_PASSWORD: &str = "the-other-personas-app-password";

const KIM: &str = "Kim";
const KIM_ADDRESS: &str = "kim@good.test";
const S_FILED: &str = "A note to be filed";
const S_HIDDEN: &str = "A note she hid";
const S_GONE: &str = "A note no longer on the server";
const THREAD: &str = "Kept from mail";

fn ago_hours(h: i64) -> DateTime<Utc> {
    Utc::now() - chrono::Duration::hours(h)
}

fn verified_by(provider: &str, domain: &str) -> String {
    format!("Authentication-Results: {provider};\r\n\tdkim=pass header.d={domain} header.s=s1;\r\n\tdmarc=pass (p=REJECT) header.from={domain}")
}

fn mail(subject: &str, hours: i64, id: &str) -> Vec<u8> {
    let date = ago_hours(hours);
    let mut out = String::new();
    out.push_str(&verified_by(PROVIDER_ONE, "good.test"));
    out.push_str("\r\n");
    out.push_str(&format!(
        "From: {KIM} <{KIM_ADDRESS}>\r\nTo: {USER_ONE}\r\nSubject: {subject}\r\nDate: {}\r\nMessage-ID: <{id}>\r\nMIME-Version: 1.0\r\n",
        date.to_rfc2822()
    ));
    out.push_str("Content-Type: text/plain; charset=UTF-8\r\n\r\nA short note.\r\n");
    out.into_bytes()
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

// ======================================================================= the two personas' areas

/// A persona's mail area and the names of its mail parts in it.
struct Area {
    root: PathBuf,
    store: &'static str,
    accounts: &'static str,
    consents: &'static str,
}

fn primary_area() -> Area {
    Area {
        root: crate::comms::mail_area(PersonaKind::Primary).expect("the primary's mail area"),
        store: "mail_store",
        accounts: "mail_accounts",
        consents: "mail_consents",
    }
}

fn other_area() -> Area {
    Area {
        root: crate::comms::mail_area(PersonaKind::Duress).expect("the duress persona's mail area"),
        store: "mail_store.duress",
        accounts: "mail_accounts.duress",
        consents: "mail_consents.duress",
    }
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else {
            out.push(p);
        }
    }
}

/// Every file of the area's mail parts: its two folders, and the files at its root named for its consents.
fn mail_files(area: &Area) -> Vec<PathBuf> {
    let mut out = Vec::new();
    walk(&area.root.join(area.store), &mut out);
    walk(&area.root.join(area.accounts), &mut out);
    if let Ok(rd) = std::fs::read_dir(&area.root) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file() && p.file_name().is_some_and(|n| n.to_string_lossy().contains(area.consents)) {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// The mail parts' files and their bytes.
fn snapshot(area: &Area) -> BTreeMap<PathBuf, Vec<u8>> {
    mail_files(area).into_iter().map(|p| (p.clone(), std::fs::read(&p).unwrap_or_default())).collect()
}

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// How two snapshots differ, in a few lines.
fn differences(before: &BTreeMap<PathBuf, Vec<u8>>, after: &BTreeMap<PathBuf, Vec<u8>>) -> Vec<String> {
    let mut out = Vec::new();
    for (p, b) in before {
        match after.get(p) {
            None => out.push(format!("gone: {}", p.display())),
            Some(a) if a != b => out.push(format!("changed: {}", p.display())),
            _ => {}
        }
    }
    for p in after.keys() {
        if !before.contains_key(p) {
            out.push(format!("added: {}", p.display()));
        }
    }
    out
}

/// Waits until the area's mail files have not changed for one second, so that nothing still written by a
/// closed host changes them afterwards.
fn files_still(area: &Area) {
    let start = Instant::now();
    let mut last = snapshot(area);
    let mut since = Instant::now();
    while since.elapsed() < Duration::from_secs(1) {
        assert!(start.elapsed() < Duration::from_secs(30), "setup: the mail files stay still once the host is closed");
        std::thread::sleep(Duration::from_millis(100));
        let now = snapshot(area);
        if now != last {
            last = now;
            since = Instant::now();
        }
    }
}

// ======================================================================= the personas' keys and accounts

fn other_key() -> Arc<AccountKey> {
    let mk = MasterKey::from_passphrase(b"cm29-the-other-persona", b"salt").expect("a master key");
    Arc::new(AccountKey::derive(&mk).expect("an account key"))
}

fn store_key(app: &App) -> [u8; 32] {
    app.account_key.as_ref().expect("an account key").derive_mail_store_key()
}

fn consent_key(app: &App) -> [u8; 32] {
    app.account_key.as_ref().expect("an account key").derive_mail_consent_key()
}

fn config_of(host: &str, port: u16, user: &str) -> EmailAccountConfig {
    EmailAccountConfig { imap_host: host.to_string(), imap_port: port, smtp_host: String::new(), smtp_port: 0, username: user.to_string(), display_name: None }
}

/// An account written in the primary's mail area, with her password and her consent, as the form leaves them.
fn write_account(app: &App, host: &str, port: u16, user: &str, provider: Option<&str>, password: &str) {
    let area = primary_area();
    let key = store_key(app);
    let db = app.db.clone().expect("a store");
    let config = config_of(host, port, user);
    let id = AccountId::of(&config);
    MailAccounts::open(&area.root, PersonaKind::Primary, key)
        .expect("setup: the accounts' configuration opens")
        .add(MailAccount { config, provider_identifier: provider.map(str::to_string), password: PasswordChoice::PerDevice })
        .expect("setup: the account is added");
    let creds = MailCredentials::open(&area.root, PersonaKind::Primary, key, db).expect("setup: the passwords open");
    app.rt.block_on(creds.keep(&id, password, PasswordChoice::PerDevice)).expect("setup: her password is kept");
    let consents = ConsentStore::open(&area.root, PersonaKind::Primary, consent_key(app)).expect("setup: the consents open");
    if consents.account_consent(&Server { host: host.to_string(), port }).is_none() {
        consents.add_account(Server { host: host.to_string(), port }).expect("setup: her consent is kept");
    }
}

/// The duress persona's own four files, written by the engine under that persona's key: an account, its
/// password on this device, its consent, and its list of messages (empty, written by a deletion).
fn write_other_persona(app: &App) {
    let area = other_area();
    let key = other_key();
    let skey = key.derive_mail_store_key();
    let config = config_of(OTHER_HOST, 993, OTHER_USER);
    let id = AccountId::of(&config);
    MailAccounts::open(&area.root, PersonaKind::Duress, skey)
        .expect("setup: the other persona's accounts open")
        .add(MailAccount { config, provider_identifier: None, password: PasswordChoice::PerDevice })
        .expect("setup: the other persona's account is added");
    let vault: Arc<dyn GraphDB> = app.rt.block_on(testing::encrypted_memory_store("cm29-the-other-personas-vault"));
    let creds = MailCredentials::open(&area.root, PersonaKind::Duress, skey, vault).expect("setup: the other persona's passwords open");
    app.rt.block_on(creds.keep(&id, OTHER_PASSWORD, PasswordChoice::PerDevice)).expect("setup: the other persona's password is kept");
    ConsentStore::open(&area.root, PersonaKind::Duress, key.derive_mail_consent_key())
        .expect("setup: the other persona's consents open")
        .add_account(Server { host: OTHER_HOST.to_string(), port: 993 })
        .expect("setup: the other persona's consent is kept");
    MailStore::open(&area.root, PersonaKind::Duress, skey)
        .expect("setup: the other persona's store opens")
        .delete_account(&id)
        .expect("setup: the other persona's list of messages is written");
    for part in Part::ALL {
        assert!(part.path(&area).is_file(), "setup: the other persona's {part:?} file is at {}", part.path(&area).display());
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

fn logins(server: &ImapServer) -> usize {
    server.commands().iter().filter(|c| c.name == "LOGIN").count()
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
    /// Each subject with its UID in the server's INBOX.
    uids: Vec<(&'static str, u32)>,
}

/// Three messages from Kim fetched into the primary's store; the other persona's files written; the inbox not
/// open; mail on.
fn with_mail(tag: &str) -> Fixture {
    let mut app = unlocked(tag);
    let ca = Ca::root("C-COMMS CM29 Test Root", "C-COMMS CM29 Test Authority");
    let one = app.rt.block_on(ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)));
    one.add_user(USER_ONE, PASSWORD);
    let mut uids = Vec::new();
    for (k, s) in [S_FILED, S_HIDDEN, S_GONE].into_iter().enumerate() {
        let h = 2 + k as i64;
        uids.push((s, one.deliver(USER_ONE, "INBOX", &mail(s, h, &format!("cm29-{k}@good.test")), ago_hours(h))));
    }
    write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE), PASSWORD);
    write_other_persona(&app);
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
    let key = store_key(&app);
    let root = primary_area().root;
    assert!(
        until(&mut app, 180, |_| MailStore::open(&root, PersonaKind::Primary, key).map(|s| s.messages().len()).unwrap_or(0) == 3),
        "setup: the fetch stored the three messages the server holds"
    );
    quiet(&mut app, &one);
    frames(&mut app, 5);
    app.notice = None;
    let area = primary_area();
    for part in Part::ALL {
        assert!(part.path(&area).is_file(), "setup: the primary's {part:?} file is at {}", part.path(&area).display());
    }
    Fixture { app, one, uids }
}

/// The identity of the stored message whose original holds `subject`.
fn identity_of(app: &App, subject: &str) -> MessageIdentity {
    let store = MailStore::open(&primary_area().root, PersonaKind::Primary, store_key(app)).expect("setup: the store opens");
    let found: Vec<MessageIdentity> = store
        .messages()
        .into_iter()
        .filter(|m| store.original(&m.identity).is_ok_and(|raw| String::from_utf8_lossy(&raw).contains(&format!("Subject: {subject}\r\n"))))
        .map(|m| m.identity)
        .collect();
    assert_eq!(found.len(), 1, "setup: one stored message « {subject} »");
    found.into_iter().next().unwrap()
}

fn kept_file(id: &MessageIdentity) -> PathBuf {
    let hex: String = id.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
    primary_area().root.join("mail_store").join(format!("m-{hex}.sealed"))
}

// ======================================================================= mail closed, damaged, opened

fn inbox_open(app: &App) -> bool {
    app.windows.iter().any(|w| matches!(w.content, WindowContent::Inbox(_)))
}

fn inbox_on_top(app: &App) -> bool {
    app.windows.last().is_some_and(|w| matches!(w.content, WindowContent::Inbox(_)))
}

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
    frames(app, 3);
}

/// What is open closed by Escape (at most four times); an inbox Escape leaves open is taken off the screen
/// (setup). The account form and every dialog must close by Escape.
fn clear_screen(app: &mut App) {
    for _ in 0..4 {
        let t = T::of(app);
        if t.modal().is_none() && !inbox_open(app) {
            return;
        }
        press(app, NamedKey::Escape);
    }
    if inbox_open(app) {
        app.windows.retain(|w| !matches!(w.content, WindowContent::Inbox(_)));
        frames(app, 2);
    }
    let t = T::of(app);
    assert!(t.modal().is_none(), "setup: Escape closes the account form and every dialog, as it answers « {NOT_NOW} » or « {CANCEL} »:\n{}", t.dump());
}

/// Mail closed, as a lock closes it: the switch off and the host closed; the mail files then still.
fn close_mail(app: &mut App) {
    clear_screen(app);
    app.mail_switch = false;
    app.install_mail_host();
    assert!(!app.mail_host_installed(), "setup: with the switch off, the mail host is closed");
    files_still(&primary_area());
}

/// Damages the primary's `part`; returns the damaged bytes.
fn damage(part: Part, how: Damage) -> Vec<u8> {
    let path = part.path(&primary_area());
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("setup: the primary's {part:?} file is read at {}: {e}", path.display()));
    let damaged = match how {
        Damage::CutShort => bytes[..bytes.len() / 2].to_vec(),
        Damage::Altered => {
            let mut b = bytes.clone();
            let at = b.len() / 2;
            b[at] ^= 0x5a;
            b
        }
        Damage::OtherPersonasKey => {
            let other = part.path(&other_area());
            let b = std::fs::read(&other).unwrap_or_else(|e| panic!("setup: the other persona's {part:?} file is read at {}: {e}", other.display()));
            assert_ne!(b, bytes, "setup: the other persona's {part:?} file differs from the primary's");
            b
        }
    };
    assert_ne!(damaged, bytes, "setup: the damage changes the file");
    std::fs::write(&path, &damaged).expect("setup: the damaged file is written");
    damaged
}

/// What each part holds, read through the engine with the primary's keys; `None` for a part that does not open.
#[derive(Debug, PartialEq, Eq)]
struct Contents {
    messages: Option<Vec<(String, bool, Vec<String>)>>,
    accounts: Option<Vec<String>>,
    password: Option<String>,
    consents: Option<Vec<String>>,
}

fn contents(app: &App) -> Contents {
    let root = primary_area().root;
    let key = store_key(app);
    let messages = MailStore::open(&root, PersonaKind::Primary, key).ok().map(|s| {
        let mut v: Vec<(String, bool, Vec<String>)> = s
            .messages()
            .into_iter()
            .map(|m| (m.identity.as_bytes().iter().map(|b| format!("{b:02x}")).collect(), m.hidden, m.folders.into_iter().collect()))
            .collect();
        v.sort();
        v
    });
    let accounts = MailAccounts::open(&root, PersonaKind::Primary, key)
        .ok()
        .map(|a| a.accounts().into_iter().map(|a| format!("{} {} {}", a.config.imap_host, a.config.imap_port, a.config.username)).collect());
    let one = AccountId::of(&config_of(HOST_ONE, 0, USER_ONE));
    let id = MailAccounts::open(&root, PersonaKind::Primary, key)
        .ok()
        .and_then(|a| a.accounts().into_iter().find(|a| a.config.username == USER_ONE).map(|a| AccountId::of(&a.config)))
        .unwrap_or(one);
    let password = app.db.clone().and_then(|db| {
        let creds = MailCredentials::open(&root, PersonaKind::Primary, key, db).ok()?;
        app.rt.block_on(creds.password(&id)).map(|p| p.to_string())
    });
    let consents = ConsentStore::open(&root, PersonaKind::Primary, consent_key(app))
        .ok()
        .map(|c| c.records().into_iter().map(|r| format!("{:?} {} {:?}", r.persona, r.given_at.to_rfc3339(), r.kind)).collect());
    Contents { messages, accounts, password, consents }
}

/// The account's id as the fixture wrote it (its port is the server's).
fn fixture_account(f: &Fixture) -> AccountId {
    AccountId::of(&config_of(HOST_ONE, f.one.port(), USER_ONE))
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
    fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.reachable().into_iter().find(|p| self.node(*p).is_some_and(|n| n.children().contains(&id)))
    }
    /// `id` and its ancestors.
    fn chain(&self, id: NodeId) -> Vec<NodeId> {
        let mut out = vec![id];
        let mut at = id;
        while let Some(p) = self.parent(at) {
            if out.contains(&p) {
                break;
            }
            out.push(p);
            at = p;
        }
        out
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
    fn all_strings(&self) -> Vec<String> {
        self.strings(self.root())
    }
    /// The nodes one of whose own strings holds `part`.
    fn holding(&self, part: &str) -> Vec<NodeId> {
        self.reachable().into_iter().filter(|id| self.own_strings(*id).iter().any(|s| s.contains(part))).collect()
    }
    fn branch_holds(&self, scope: NodeId, part: &str) -> bool {
        self.strings(scope).iter().any(|s| s.contains(part))
    }
    fn is_dialog(&self, id: NodeId) -> bool {
        matches!(self.role(id), AkRole::Dialog | AkRole::AlertDialog) && self.node(id).is_some_and(|n| n.is_modal())
    }
    /// A modal dialog shown, the last in the tree's order (the one on top).
    fn modal(&self) -> Option<NodeId> {
        self.reachable().into_iter().filter(|id| self.is_dialog(*id)).last()
    }
    fn form(&self) -> Option<NodeId> {
        self.reachable().into_iter().find(|id| self.is_dialog(*id) && self.spoken(*id) == TITLE)
    }
    /// The question « Set it aside and start again » asks: a modal dialog whose branch holds its kept line.
    fn question(&self) -> Option<NodeId> {
        self.reachable().into_iter().filter(|id| self.is_dialog(*id) && self.branch_holds(*id, KEPT_LINE)).last()
    }
    fn button_in(&self, scope: NodeId, name: &str) -> Option<NodeId> {
        self.under(scope).into_iter().find(|id| is_button(self.role(*id)) && self.spoken(*id) == name)
    }
    fn button(&self, name: &str) -> Option<NodeId> {
        self.button_in(self.root(), name)
    }
    fn list_items(&self) -> Vec<NodeId> {
        self.reachable().into_iter().filter(|id| self.role(*id) == AkRole::ListItem).collect()
    }
    fn live(&self, id: NodeId) -> bool {
        self.node(id).and_then(|n| n.live()).is_some_and(|l| l != Live::Off)
    }
    /// A string of the tree that names a mail file by its name on the disk.
    fn disk_name(&self) -> Option<String> {
        self.all_strings().into_iter().find(|s| DISK_NAMES.iter().any(|d| s.contains(d)))
    }
    fn dump(&self) -> String {
        self.reachable()
            .iter()
            .map(|id| {
                let n = self.node(*id).unwrap();
                let short = |s: &str| s.chars().take(160).collect::<String>();
                format!("{id:?} {:?} {:?} value={:?} live={:?}", n.role(), short(&self.spoken(*id)), n.value().map(short), n.live())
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

/// Watches the frames of an app, hearing them as the Windows adapter does.
struct Watch {
    tree: Tree,
    said: Vec<String>,
}

impl Watch {
    fn on(app: &mut App) -> Watch {
        app.build_scene(W, H);
        Watch { tree: Tree::new(app.build_a11y_tree(), true), said: Vec::new() }
    }
    fn frame(&mut self, app: &mut App) -> T {
        app.build_scene(W, H);
        let up = app.build_a11y_tree();
        let mut ev = Events::default();
        self.tree.update_and_process_changes(up.clone(), &mut ev);
        self.said.extend(ev.said);
        T { up }
    }
    fn heard(&self, text: &str) -> usize {
        self.said.iter().filter(|s| s.contains(text)).count()
    }
}

// ======================================================================= pressing, as she does

fn act(app: &mut App, id: NodeId, action: Action) {
    app.a11y_action(ActionRequest { action, target_tree: TreeId::ROOT, target_node: id, data: None });
    frames(app, 3);
}

/// A screen reader's Click on the button `name` in `scope` (the whole tree when `None`).
fn click(app: &mut App, scope: Option<NodeId>, name: &str, what: &str) {
    let t = T::of(app);
    let s = scope.unwrap_or(t.root());
    let id = t.button_in(s, name).unwrap_or_else(|| panic!("{what}: « {name} » is a button in the tree:\n{}", t.dump()));
    act(app, id, Action::Click);
}

/// The pointer's click at the centre of the button `name`'s bounds.
fn pointer(app: &mut App, scope: Option<NodeId>, name: &str, what: &str) {
    let t = T::of(app);
    let s = scope.unwrap_or(t.root());
    let id = t.button_in(s, name).unwrap_or_else(|| panic!("{what}: « {name} » is a button in the tree:\n{}", t.dump()));
    let b = t.node(id).and_then(|n| n.bounds()).unwrap_or_else(|| panic!("{what}: « {name} » carries its bounds, for the pointer to click it:\n{}", t.dump()));
    app.handle_click((b.x0 + b.x1) * 0.5, (b.y0 + b.y1) * 0.5);
    frames(app, 3);
}

/// Tab until the focus is on the button `name`.
fn tab_to(app: &mut App, name: &str, what: &str) {
    for _ in 0..40 {
        let t = T::of(app);
        if is_button(t.role(t.up.focus)) && t.spoken(t.up.focus) == name {
            return;
        }
        press(app, NamedKey::Tab);
    }
    panic!("{what}: Tab reaches « {name} »:\n{}", T::of(app).dump());
}

/// How a button is pressed.
#[derive(Clone, Copy, Debug)]
enum Hand {
    ScreenReader,
    Pointer,
    Enter,
    Space,
}

fn press_by(app: &mut App, scope: Option<NodeId>, name: &str, hand: Hand, what: &str) {
    match hand {
        Hand::ScreenReader => click(app, scope, name, what),
        Hand::Pointer => pointer(app, scope, name, what),
        Hand::Enter | Hand::Space => {
            tab_to(app, name, what);
            press(app, if matches!(hand, Hand::Enter) { NamedKey::Enter } else { NamedKey::Space });
        }
    }
}

// ======================================================================= what is held, step by step

/// Mail off: no host, and a fetch asked reaches no server.
fn assert_mail_off(app: &mut App, one: &ImapServer, when: &str) {
    assert!(!app.mail_host_installed(), "CM29 ({when}): mail stays off for the persona whose file does not open");
    let before = logins(one);
    app.fetch_mail();
    let end = Instant::now() + Duration::from_secs(2);
    while Instant::now() < end {
        frames(app, 1);
        std::thread::sleep(Duration::from_millis(15));
    }
    assert_eq!(logins(one), before, "CM29 ({when}): mail stays off: a fetch asked reaches no server");
}

fn assert_unchanged(before: &BTreeMap<PathBuf, Vec<u8>>, when: &str) {
    let after = snapshot(&primary_area());
    let d = differences(before, &after);
    assert!(d.is_empty(), "CM29 ({when}): nothing of the mail files is changed, the damaged one byte for byte as it was:\n{}", d.join("\n"));
}

fn assert_no_disk_name(t: &T, when: &str) {
    if let Some(s) = t.disk_name() {
        panic!("CM29 ({when}): the file is named by what it holds, never by its name on the disk; the tree says « {s} »");
    }
}

/// The focus is on no node holding `sentence`, inside no such node's branch nor a dialog holding it, and on no
/// status.
fn focus_problem(t: &T, sentence: &str) -> Option<String> {
    let f = t.up.focus;
    if t.role(f) == AkRole::Status {
        return Some(format!("the focus is on a status, {f:?} « {} »", t.spoken(f)));
    }
    let holders = t.holding(sentence);
    for a in t.chain(f) {
        if holders.contains(&a) || (matches!(t.role(a), AkRole::Dialog | AkRole::AlertDialog | AkRole::Alert) && t.branch_holds(a, sentence)) {
            return Some(format!("the focus is on {f:?} ({:?}, « {} »), in the notice's {a:?} ({:?})", t.role(f), t.spoken(f), t.role(a)));
        }
    }
    None
}

/// The unlock, with the switch on; then the notice, over `UNLOCK_FRAMES`: in the tree, heard once, no focus.
fn unlock_and_hear(app: &mut App, part: Part) {
    let sentence = part.sentence();
    let mut w = Watch::on(app);
    app.mail_switch = true;
    app.install_mail_host();
    let mut in_tree = 0;
    for k in 0..UNLOCK_FRAMES {
        let t = w.frame(app);
        if t.holding(&sentence).iter().any(|id| t.live(*id)) {
            in_tree += 1;
        }
        if let Some(p) = focus_problem(&t, &sentence) {
            panic!("CM29: the notice at the unlock takes no focus; at frame {k}, {p}:\n{}", t.dump());
        }
        assert_no_disk_name(&t, "the notice at the unlock");
        std::thread::sleep(Duration::from_millis(10));
    }
    let t = T::of(app);
    assert!(
        in_tree > 0,
        "CM29: at the unlock, « {sentence} » is said as a notice in the tree (a node with a live setting other than off holds it), \
         in {UNLOCK_FRAMES} frames:\n{}",
        t.dump()
    );
    assert_eq!(w.heard(&sentence), 1, "CM29: the notice at the unlock is read once (heard by the adapter's rule): {:?}", w.said);
    let others: Vec<&String> = w.said.iter().filter(|s| s.contains(SENTENCE_START) && !s.contains(&sentence)).collect();
    assert!(others.is_empty(), "CM29: only the file that does not open is named: {others:?}");
}

/// `e` opens the account form on the sentence, with its two buttons; returns the form's node.
fn form_says(app: &mut App, part: Part, when: &str) -> NodeId {
    clear_screen(app);
    key_char(app, "e");
    let t = T::of(app);
    let form = t.form().unwrap_or_else(|| panic!("CM29 ({when}): `e` opens the account form (a modal dialog « {TITLE} ») on the sentence:\n{}", t.dump()));
    assert!(t.branch_holds(form, &part.sentence()), "CM29 ({when}): the account form shows « {} »:\n{}", part.sentence(), t.dump());
    for b in [SET_ASIDE, NOT_NOW] {
        assert!(t.button_in(form, b).is_some(), "CM29 ({when}): beside the sentence in the form, the button « {b} »:\n{}", t.dump());
    }
    for other in Part::ALL.into_iter().filter(|p| *p != part) {
        assert!(!t.branch_holds(form, other.what()), "CM29 ({when}): the form names only the file that does not open, not « {} »", other.what());
    }
    assert_no_disk_name(&t, when);
    form
}

/// `i` opens the inbox on the sentence, in place of its list, with its two buttons.
fn inbox_says(app: &mut App, part: Part, when: &str) {
    clear_screen(app);
    key_char(app, "i");
    assert!(inbox_on_top(app), "CM29 ({when}): `i` opens the inbox");
    let t = T::of(app);
    assert!(t.modal().is_none(), "CM29 ({when}): the inbox shows the sentence itself, no dialog over it:\n{}", t.dump());
    assert!(!t.holding(&part.sentence()).is_empty(), "CM29 ({when}): the inbox shows « {} » in place of its list:\n{}", part.sentence(), t.dump());
    for b in [SET_ASIDE, NOT_NOW] {
        assert!(t.button(b).is_some(), "CM29 ({when}): beside the sentence in the inbox, the button « {b} »:\n{}", t.dump());
    }
    assert!(t.list_items().is_empty(), "CM29 ({when}): the sentence is in place of the inbox's list: no list item:\n{}", t.dump());
    assert_no_disk_name(&t, when);
}

/// The question asked by « Set it aside and start again »: its lines, its two answers, the focus on « Cancel ».
fn question_asks(app: &mut App, part: Part, when: &str) -> NodeId {
    let t = T::of(app);
    let q = t.question().unwrap_or_else(|| {
        panic!("CM29 ({when}): « {SET_ASIDE} » asks first: a dialog saying « {KEPT_LINE} »:\n{}", t.dump())
    });
    assert!(t.branch_holds(q, part.follows()), "CM29 ({when}): the question says what follows for that file: « {} »:\n{}", part.follows(), t.dump());
    if part == Part::Index {
        let all = t.strings(q).join(" ").to_lowercase();
        assert!(
            all.contains("no longer") && all.contains("this device"),
            "CM29 ({when}): for the list of messages, the question also says that a message no longer there is not shown again and stays on this device:\n{}",
            t.dump()
        );
    }
    for b in [START_AGAIN, CANCEL] {
        assert!(t.button_in(q, b).is_some(), "CM29 ({when}): the question's answer « {b} » is a button in it:\n{}", t.dump());
    }
    let f = t.up.focus;
    assert!(
        is_button(t.role(f)) && t.spoken(f) == CANCEL && t.under(q).contains(&f),
        "CM29 ({when}): the question opens with the focus on « {CANCEL} »; it is on {f:?} ({:?}, « {} »):\n{}",
        t.role(f),
        t.spoken(f),
        t.dump()
    );
    assert_no_disk_name(&t, when);
    q
}

fn no_question(app: &mut App, when: &str) {
    let t = T::of(app);
    assert!(t.question().is_none(), "CM29 ({when}): the question is closed:\n{}", t.dump());
}

/// Today's date, as a file set aside today may be named with it.
fn today_forms() -> Vec<String> {
    let mut v = Vec::new();
    for d in [chrono::Local::now().date_naive(), Utc::now().date_naive()] {
        v.push(d.format("%Y-%m-%d").to_string());
        v.push(d.format("%Y%m%d").to_string());
    }
    v
}

/// After « Start again »: the file renamed with its date, unchanged, beside the others; nothing deleted; mail
/// opened with that part empty and the others' contents unchanged.
fn assert_set_aside(app: &mut App, part: Part, damaged: &[u8], before: &BTreeMap<PathBuf, Vec<u8>>, held: &Contents, when: &str) {
    assert!(until(app, 15, |a| a.mail_host_installed()), "CM29 ({when}): « {START_AGAIN} » opens mail");
    frames(app, 5);
    let area = primary_area();
    let original = part.path(&area);
    let folder = original.parent().unwrap().to_path_buf();
    let after = snapshot(&area);
    let new: Vec<&PathBuf> = after.keys().filter(|p| !before.contains_key(*p) && p.parent() == Some(folder.as_path())).collect();
    let kept: Vec<&PathBuf> = new.iter().copied().filter(|p| after[*p] == damaged).collect();
    assert_eq!(
        kept.len(),
        1,
        "CM29 ({when}): « {START_AGAIN} » keeps the file, unchanged, under a new name beside the others (in {}); new files there: {:?}",
        folder.display(),
        new
    );
    let name = kept[0].file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.contains(part.stem()), "CM29 ({when}): the file set aside keeps its name, with its date: « {name} » names « {} »", part.stem());
    let dates = today_forms();
    assert!(dates.iter().any(|d| name.contains(d.as_str())), "CM29 ({when}): the file set aside is renamed with its date: « {name} » holds none of {dates:?}");
    let gone: Vec<&PathBuf> = before.keys().filter(|p| **p != original && !after.contains_key(*p)).collect();
    assert!(gone.is_empty(), "CM29 ({when}): nothing is deleted; gone: {gone:?}");
    if part == Part::Index {
        for (p, b) in before.iter().filter(|(p, _)| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("m-"))) {
            assert_eq!(after.get(p), Some(b), "CM29 ({when}): the kept originals stay as they are: {}", p.display());
        }
    }
    let now = contents(app);
    let empty = match part {
        Part::Index => now.messages.as_ref().is_some_and(|m| m.is_empty()),
        Part::Accounts => now.accounts.as_ref().is_some_and(|a| a.is_empty()),
        Part::Passwords => now.password.is_none(),
        Part::Consents => now.consents.as_ref().is_some_and(|c| c.is_empty()),
    };
    assert!(empty, "CM29 ({when}): mail opens with that part ({}) empty: {now:#?}", part.what());
    if part != Part::Index {
        assert_eq!(now.messages, held.messages, "CM29 ({when}): the list of messages stays as it was");
    }
    if part != Part::Accounts {
        assert_eq!(now.accounts, held.accounts, "CM29 ({when}): the accounts stay as they were");
    }
    if part != Part::Passwords {
        assert_eq!(now.password, held.password, "CM29 ({when}): the saved password stays as it was");
    }
    if part != Part::Consents {
        assert_eq!(now.consents, held.consents, "CM29 ({when}): the permissions stay as they were");
    }
}

/// Afterwards, `e` and `i` say nothing of it.
fn assert_no_sentence(app: &mut App, when: &str) {
    clear_screen(app);
    key_char(app, "e");
    let t = T::of(app);
    assert!(t.form().is_some(), "CM29 ({when}): `e` opens the account form:\n{}", t.dump());
    assert!(t.holding(SENTENCE_START).is_empty(), "CM29 ({when}): the account form no longer says the file could not be opened:\n{}", t.dump());
    clear_screen(app);
    key_char(app, "i");
    let t = T::of(app);
    assert!(t.holding(SENTENCE_START).is_empty(), "CM29 ({when}): the inbox no longer says the file could not be opened:\n{}", t.dump());
    clear_screen(app);
}

/// The contents read before the damage, with the damaged part as it then was.
fn held_before(app: &App) -> Contents {
    let c = contents(app);
    assert!(c.messages.is_some() && c.accounts.is_some() && c.password.is_some() && c.consents.is_some(), "setup: every part opens before the damage: {c:#?}");
    c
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

        /// CM29, « its persona's alone »: two launches on one profile, the primary's then the other persona's.
        #[test]
        fn cm29_the_other_personas_session_says_nothing_of_it_and_its_own_mail_opens() {
            let p = profile();
            launch(module(), "persona_primary_unlocks_with_its_accounts_cut_short", p.path());
            launch(module(), "persona_the_other_persona_unlocks", p.path());
        }

        /// One launch, run by its parent test in a child process on a profile of its own.
        #[test]
        #[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
        fn child_entry() {
            let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
            match scenario.as_str() {
                $(stringify!($name) => scenarios::$name(),)*
                "persona_primary_unlocks_with_its_accounts_cut_short" => scenarios::persona_primary_unlocks_with_its_accounts_cut_short(),
                "persona_the_other_persona_unlocks" => scenarios::persona_the_other_persona_unlocks(),
                other => panic!("unknown scenario {other}"),
            }
        }
    };
}

launched!(
    cm29_every_kind_of_mail_file_is_owner_only_after_a_write,
    cm29_its_list_of_messages_cut_short_is_said_and_set_aside_only_on_her_word,
    cm29_its_list_of_messages_altered_is_said_and_set_aside_only_on_her_word,
    cm29_its_list_of_messages_sealed_by_the_other_personas_key_is_said_and_set_aside_only_on_her_word,
    cm29_its_accounts_cut_short_are_said_and_set_aside_only_on_her_word,
    cm29_its_accounts_altered_are_said_and_set_aside_only_on_her_word,
    cm29_its_accounts_sealed_by_the_other_personas_key_are_said_and_set_aside_only_on_her_word,
    cm29_its_saved_passwords_cut_short_are_said_and_set_aside_only_on_her_word,
    cm29_its_saved_passwords_altered_are_said_and_set_aside_only_on_her_word,
    cm29_its_saved_passwords_sealed_by_the_other_personas_key_are_said_and_set_aside_only_on_her_word,
    cm29_its_permissions_cut_short_are_said_and_set_aside_only_on_her_word,
    cm29_its_permissions_altered_are_said_and_set_aside_only_on_her_word,
    cm29_its_permissions_sealed_by_the_other_personas_key_are_said_and_set_aside_only_on_her_word,
    cm29_the_forms_buttons_answer_enter_space_escape_and_the_pointer,
    cm29_the_inboxs_buttons_answer_enter_space_escape_and_the_pointer,
    cm29_a_list_of_messages_set_aside_is_fetched_again_under_the_same_identities_with_her_filing,
);

mod scenarios {
    use super::*;

    // ------------------------------------------------------------------- owner-only after a write

    pub(super) fn cm29_every_kind_of_mail_file_is_owner_only_after_a_write() {
        let mut f = with_mail("cm29-modes");
        // A hide, so that the index is written again over a first one.
        let id = identity_of(&f.app, S_HIDDEN);
        close_mail(&mut f.app);
        MailStore::open(&primary_area().root, PersonaKind::Primary, store_key(&f.app)).expect("the store opens").hide(&id).expect("a hide is kept");
        let area = primary_area();
        let files = mail_files(&area);
        let names: Vec<String> = files.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
        for (kind, found) in [
            ("the index", names.iter().any(|n| n == "index.sealed")),
            ("a kept message", names.iter().any(|n| n.starts_with("m-") && n.ends_with(".sealed"))),
            ("the accounts", names.iter().any(|n| n == "accounts.sealed")),
            ("the passwords kept on this device", names.iter().any(|n| n == "credentials.sealed")),
            ("the gate's consents", names.iter().any(|n| n == "mail_consents.sealed")),
        ] {
            assert!(found, "setup: {kind} is written in the mail area: {names:?}");
        }
        let temporaries: Vec<&String> = names.iter().filter(|n| n.ends_with(".tmp")).collect();
        assert!(temporaries.is_empty(), "CM29: after mail's writes, no temporary file is left beside its files: {temporaries:?}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let open: Vec<String> = files
                .iter()
                .filter_map(|p| {
                    let mode = std::fs::metadata(p).ok()?.permissions().mode() & 0o777;
                    (mode & 0o077 != 0).then(|| format!("{} {:o}", p.display(), mode))
                })
                .collect();
            assert!(open.is_empty(), "CM29: every file of the mail area is owner-only after a write (no permission for its group or others):\n{}", open.join("\n"));
        }
        #[cfg(not(unix))]
        println!("CM29: not a system with modes; the helper leaves access to the per-user profile's ACL here (ch. 07), and no temporary file is left");
        done(f.app);
    }

    // ------------------------------------------------------------------- each file, each damage

    /// One file, one damage: the notice at the unlock; `e` on the sentence and « Not now » by a screen reader;
    /// `e` again; the inbox on the sentence, « Set it aside and start again » and « Cancel » by a screen reader;
    /// then from the form, « Set it aside and start again » and « Start again » by a screen reader.
    fn said_and_set_aside(part: Part, how: Damage, tag: &str) {
        let mut f = with_mail(tag);
        if part == Part::Index {
            // The server emptied, so that no fetch can fill the list again before it is read.
            f.one.add_user(USER_ONE, PASSWORD);
        }
        let held = held_before(&f.app);
        close_mail(&mut f.app);
        let damaged = damage(part, how);
        let before = snapshot(&primary_area());
        let app = &mut f.app;

        unlock_and_hear(app, part);
        assert_mail_off(app, &f.one, "at the unlock");
        assert_unchanged(&before, "at the unlock");

        let form = form_says(app, part, "`e`, the first time");
        click(app, Some(form), NOT_NOW, "the form's « Not now »");
        assert_unchanged(&before, "after « Not now »");
        assert_mail_off(app, &f.one, "after « Not now »");
        form_says(app, part, "`e`, again after « Not now »");

        inbox_says(app, part, "`i`");
        click(app, None, SET_ASIDE, "the inbox's « Set it aside and start again »");
        let q = question_asks(app, part, "the question, from the inbox");
        assert_unchanged(&before, "while the question is asked");
        click(app, Some(q), CANCEL, "the question's « Cancel »");
        no_question(app, "after « Cancel »");
        assert_unchanged(&before, "after « Cancel »");
        assert_mail_off(app, &f.one, "after « Cancel »");

        let form = form_says(app, part, "`e`, after « Cancel »");
        click(app, Some(form), SET_ASIDE, "the form's « Set it aside and start again »");
        let q = question_asks(app, part, "the question, from the form");
        click(app, Some(q), START_AGAIN, "the question's « Start again »");
        assert_set_aside(app, part, &damaged, &before, &held, "after « Start again »");
        assert_no_sentence(app, "after « Start again »");
        done(f.app);
    }

    pub(super) fn cm29_its_list_of_messages_cut_short_is_said_and_set_aside_only_on_her_word() {
        said_and_set_aside(Part::Index, Damage::CutShort, "cm29-index-cut");
    }
    pub(super) fn cm29_its_list_of_messages_altered_is_said_and_set_aside_only_on_her_word() {
        said_and_set_aside(Part::Index, Damage::Altered, "cm29-index-altered");
    }
    pub(super) fn cm29_its_list_of_messages_sealed_by_the_other_personas_key_is_said_and_set_aside_only_on_her_word() {
        said_and_set_aside(Part::Index, Damage::OtherPersonasKey, "cm29-index-other");
    }
    pub(super) fn cm29_its_accounts_cut_short_are_said_and_set_aside_only_on_her_word() {
        said_and_set_aside(Part::Accounts, Damage::CutShort, "cm29-accounts-cut");
    }
    pub(super) fn cm29_its_accounts_altered_are_said_and_set_aside_only_on_her_word() {
        said_and_set_aside(Part::Accounts, Damage::Altered, "cm29-accounts-altered");
    }
    pub(super) fn cm29_its_accounts_sealed_by_the_other_personas_key_are_said_and_set_aside_only_on_her_word() {
        said_and_set_aside(Part::Accounts, Damage::OtherPersonasKey, "cm29-accounts-other");
    }
    pub(super) fn cm29_its_saved_passwords_cut_short_are_said_and_set_aside_only_on_her_word() {
        said_and_set_aside(Part::Passwords, Damage::CutShort, "cm29-passwords-cut");
    }
    pub(super) fn cm29_its_saved_passwords_altered_are_said_and_set_aside_only_on_her_word() {
        said_and_set_aside(Part::Passwords, Damage::Altered, "cm29-passwords-altered");
    }
    pub(super) fn cm29_its_saved_passwords_sealed_by_the_other_personas_key_are_said_and_set_aside_only_on_her_word() {
        said_and_set_aside(Part::Passwords, Damage::OtherPersonasKey, "cm29-passwords-other");
    }
    pub(super) fn cm29_its_permissions_cut_short_are_said_and_set_aside_only_on_her_word() {
        said_and_set_aside(Part::Consents, Damage::CutShort, "cm29-consents-cut");
    }
    pub(super) fn cm29_its_permissions_altered_are_said_and_set_aside_only_on_her_word() {
        said_and_set_aside(Part::Consents, Damage::Altered, "cm29-consents-altered");
    }
    pub(super) fn cm29_its_permissions_sealed_by_the_other_personas_key_are_said_and_set_aside_only_on_her_word() {
        said_and_set_aside(Part::Consents, Damage::OtherPersonasKey, "cm29-consents-other");
    }

    // ------------------------------------------------------------------- the buttons by the keys and the pointer

    /// In the account form: « Not now » by Enter, by Space, by Escape; « Set it aside and start again » by Space,
    /// then « Cancel » by the pointer; by Enter, then « Cancel » by Enter (the focus starts on it); by the
    /// pointer, then Escape; by Enter, then « Start again » by Space.
    pub(super) fn cm29_the_forms_buttons_answer_enter_space_escape_and_the_pointer() {
        let part = Part::Passwords;
        let mut f = with_mail("cm29-keys-form");
        let held = held_before(&f.app);
        close_mail(&mut f.app);
        let damaged = damage(part, Damage::CutShort);
        let before = snapshot(&primary_area());
        let app = &mut f.app;
        unlock_and_hear(app, part);

        for (hand, what) in [(Hand::Enter, "Enter"), (Hand::Space, "Space")] {
            let form = form_says(app, part, &format!("`e`, before « Not now » by {what}"));
            press_by(app, Some(form), NOT_NOW, hand, &format!("the form's « Not now » by {what}"));
            assert_unchanged(&before, &format!("after « Not now » by {what}"));
            assert_mail_off(app, &f.one, &format!("after « Not now » by {what}"));
        }
        form_says(app, part, "`e`, before Escape");
        press(app, NamedKey::Escape);
        assert!(T::of(app).form().is_none(), "CM29: Escape answers as « {NOT_NOW} » on the form's sentence:\n{}", T::of(app).dump());
        assert_unchanged(&before, "after Escape on the form's sentence");
        assert_mail_off(app, &f.one, "after Escape on the form's sentence");

        let form = form_says(app, part, "`e`, before « Set it aside » by Space");
        press_by(app, Some(form), SET_ASIDE, Hand::Space, "the form's « Set it aside and start again » by Space");
        let q = question_asks(app, part, "the question, opened by Space");
        pointer(app, Some(q), CANCEL, "the question's « Cancel » by the pointer");
        no_question(app, "after « Cancel » by the pointer");
        assert_unchanged(&before, "after « Cancel » by the pointer");

        let form = form_says(app, part, "`e`, before « Set it aside » by Enter");
        press_by(app, Some(form), SET_ASIDE, Hand::Enter, "the form's « Set it aside and start again » by Enter");
        question_asks(app, part, "the question, opened by Enter");
        press(app, NamedKey::Enter);
        no_question(app, "after Enter on the question (its focus on « Cancel »)");
        assert_unchanged(&before, "after Enter on the question");
        assert_mail_off(app, &f.one, "after Enter on the question");

        let form = form_says(app, part, "`e`, before « Set it aside » by the pointer");
        press_by(app, Some(form), SET_ASIDE, Hand::Pointer, "the form's « Set it aside and start again » by the pointer");
        question_asks(app, part, "the question, opened by the pointer");
        press(app, NamedKey::Escape);
        no_question(app, "after Escape on the question");
        assert_unchanged(&before, "after Escape on the question");
        assert_mail_off(app, &f.one, "after Escape on the question");

        let form = form_says(app, part, "`e`, before « Start again » by Space");
        press_by(app, Some(form), SET_ASIDE, Hand::Enter, "the form's « Set it aside and start again » by Enter");
        let q = question_asks(app, part, "the question, before « Start again » by Space");
        press_by(app, Some(q), START_AGAIN, Hand::Space, "the question's « Start again » by Space");
        assert_set_aside(app, part, &damaged, &before, &held, "after « Start again » by Space");
        done(f.app);
    }

    /// In the inbox: « Not now » by Space, by the pointer; « Set it aside and start again » by Enter, then
    /// « Cancel » by Space; by Space, then Escape; by the pointer, then « Start again » by Enter.
    pub(super) fn cm29_the_inboxs_buttons_answer_enter_space_escape_and_the_pointer() {
        let part = Part::Consents;
        let mut f = with_mail("cm29-keys-inbox");
        let held = held_before(&f.app);
        close_mail(&mut f.app);
        let damaged = damage(part, Damage::Altered);
        let before = snapshot(&primary_area());
        let app = &mut f.app;
        unlock_and_hear(app, part);

        for (hand, what) in [(Hand::Space, "Space"), (Hand::Pointer, "the pointer")] {
            inbox_says(app, part, &format!("`i`, before « Not now » by {what}"));
            press_by(app, None, NOT_NOW, hand, &format!("the inbox's « Not now » by {what}"));
            assert_unchanged(&before, &format!("after the inbox's « Not now » by {what}"));
            assert_mail_off(app, &f.one, &format!("after the inbox's « Not now » by {what}"));
        }

        inbox_says(app, part, "`i`, before « Set it aside » by Enter");
        press_by(app, None, SET_ASIDE, Hand::Enter, "the inbox's « Set it aside and start again » by Enter");
        let q = question_asks(app, part, "the question, opened by Enter in the inbox");
        press_by(app, Some(q), CANCEL, Hand::Space, "the question's « Cancel » by Space");
        no_question(app, "after « Cancel » by Space");
        assert_unchanged(&before, "after « Cancel » by Space");
        assert_mail_off(app, &f.one, "after « Cancel » by Space");

        inbox_says(app, part, "`i`, before « Set it aside » by Space");
        press_by(app, None, SET_ASIDE, Hand::Space, "the inbox's « Set it aside and start again » by Space");
        question_asks(app, part, "the question, opened by Space in the inbox");
        press(app, NamedKey::Escape);
        no_question(app, "after Escape on the question, in the inbox");
        assert_unchanged(&before, "after Escape on the question, in the inbox");
        assert_mail_off(app, &f.one, "after Escape on the question, in the inbox");

        inbox_says(app, part, "`i`, before « Start again » by Enter");
        press_by(app, None, SET_ASIDE, Hand::Pointer, "the inbox's « Set it aside and start again » by the pointer");
        let q = question_asks(app, part, "the question, opened by the pointer in the inbox");
        press_by(app, Some(q), START_AGAIN, Hand::Enter, "the question's « Start again » by Enter");
        assert_set_aside(app, part, &damaged, &before, &held, "after « Start again » by Enter");
        done(f.app);
    }

    // ------------------------------------------------------------------- the list of messages fetched again

    pub(super) fn cm29_a_list_of_messages_set_aside_is_fetched_again_under_the_same_identities_with_her_filing() {
        let mut f = with_mail("cm29-fetched-again");
        let db = f.app.db.clone().unwrap();
        let thread = f.app.rt.block_on(db.create_thread(Thread::new(THREAD.to_string(), String::new()))).expect("setup: a thread is made");
        let thread_id = thread.id_string().expect("setup: the thread's id");
        let filed = identity_of(&f.app, S_FILED);
        let hidden = identity_of(&f.app, S_HIDDEN);
        let gone = identity_of(&f.app, S_GONE);
        f.app.rt.block_on(MailAdditions::new(db.clone()).file_message(&filed, &thread_id)).expect("setup: the message is filed (her addition)");
        close_mail(&mut f.app);
        MailStore::open(&primary_area().root, PersonaKind::Primary, store_key(&f.app)).expect("setup: the store opens").hide(&hidden).expect("setup: she hides a message");
        let uid = f.uids.iter().find(|(s, _)| *s == S_GONE).map(|(_, u)| *u).unwrap();
        f.one.expunge_elsewhere(USER_ONE, "INBOX", uid);
        let gone_file = kept_file(&gone);
        let gone_bytes = std::fs::read(&gone_file).expect("setup: the message no longer on the server has its kept original");
        let damaged = damage(Part::Index, Damage::Altered);
        let app = &mut f.app;

        unlock_and_hear(app, Part::Index);
        inbox_says(app, Part::Index, "`i`");
        click(app, None, SET_ASIDE, "the inbox's « Set it aside and start again »");
        let q = question_asks(app, Part::Index, "the question for the list of messages");
        let t = T::of(app);
        assert!(
            t.branch_holds(q, HID_SHOWN_AGAIN),
            "CM29: for the list of messages, the question says « {HID_SHOWN_AGAIN} »:\n{}",
            t.dump()
        );
        click(app, Some(q), START_AGAIN, "the question's « Start again »");
        assert!(until(app, 15, |a| a.mail_host_installed()), "CM29: « {START_AGAIN} » opens mail");
        let set_aside = std::fs::read_dir(primary_area().root.join("mail_store"))
            .unwrap()
            .flatten()
            .any(|e| std::fs::read(e.path()).is_ok_and(|b| b == damaged) && e.path() != Part::Index.path(&primary_area()));
        assert!(set_aside, "CM29: the list of messages is kept beside the others, unchanged");

        clear_screen(app);
        key_char(app, "i");
        assert!(inbox_on_top(app), "CM29: `i` opens the inbox once mail is open");
        let before = logouts(&f.one);
        click(app, None, FETCH_MAIL, "the inbox's « Fetch mail »");
        assert!(until(app, 120, |_| logouts(&f.one) > before), "CM29: « {FETCH_MAIL} » fetches the messages again");
        quiet(app, &f.one);
        let root = primary_area().root;
        let key = store_key(app);
        assert!(
            until(app, 120, |_| MailStore::open(&root, PersonaKind::Primary, key).map(|s| s.messages().len()).unwrap_or(0) >= 2),
            "CM29: the messages still on the server are fetched again"
        );
        frames(app, 10);

        let store = MailStore::open(&root, PersonaKind::Primary, key).expect("the store opens");
        let ids: BTreeSet<Vec<u8>> = store.messages().into_iter().map(|m| m.identity.as_bytes().to_vec()).collect();
        let want: BTreeSet<Vec<u8>> = [filed.as_bytes().to_vec(), hidden.as_bytes().to_vec()].into_iter().collect();
        assert_eq!(ids, want, "CM29, CM7: the messages fetched again come back under the identities they had, and only those still on the server");
        let additions = app.rt.block_on(MailAdditions::new(db.clone()).read()).expect("her additions read");
        assert_eq!(
            store.filed(&additions, &filed),
            Some(thread_id.clone()),
            "CM29, CM15: her filing is found on the message fetched again, by its identity"
        );
        assert!(gone_file.is_file(), "CM29: the kept original of a message no longer on the server stays on this device");
        assert_eq!(std::fs::read(&gone_file).unwrap(), gone_bytes, "CM29: the kept original of a message no longer on the server is unchanged");

        let t = T::of(app);
        let kim = t
            .list_items()
            .into_iter()
            .find(|id| t.spoken(*id).starts_with(KIM))
            .unwrap_or_else(|| panic!("setup: Kim's entry is in the inbox:\n{}", t.dump()));
        act(app, kim, Action::Click);
        let t = T::of(app);
        assert!(t.all_strings().iter().any(|s| s.contains(S_FILED)), "setup: Kim's entry lists the message fetched again:\n{}", t.dump());
        assert!(
            !t.all_strings().iter().any(|s| s.contains(S_GONE)),
            "CM29: a message no longer on the server is not shown again:\n{}",
            t.dump()
        );
        // « A message you hid is shown again. »: listed under Kim, and not hidden in the store fetched again.
        let hidden_now = store.messages().into_iter().find(|m| m.identity == hidden).map(|m| m.hidden);
        let listed = t.all_strings().iter().any(|s| s.contains(S_HIDDEN));
        assert!(
            listed && hidden_now == Some(false),
            "CM29, « {HID_SHOWN_AGAIN} »: the message she hid before the list was set aside is shown again after « {START_AGAIN} » and « {FETCH_MAIL} »; \
             listed under Kim: {listed}; hidden in the store fetched again: {hidden_now:?}:\n{}",
            t.dump()
        );
        done(f.app);
    }

    // ------------------------------------------------------------------- its persona's alone

    fn record_path() -> PathBuf {
        PathBuf::from(std::env::var_os("SOVEREIGN_DATA_DIR").expect("a profile")).join("cm29-test-record").join("primary.txt")
    }

    fn record(snap: &BTreeMap<PathBuf, Vec<u8>>) -> String {
        snap.iter().map(|(p, b)| format!("{} {}", sha(b), p.display())).collect::<Vec<_>>().join("\n")
    }

    /// The first launch: the primary's accounts' file cut short, then the primary unlocked (its sentence said
    /// in its own session); what its mail parts hold, written in the profile for the second launch.
    pub(super) fn persona_primary_unlocks_with_its_accounts_cut_short() {
        let mut f = with_mail("cm29-persona-primary");
        close_mail(&mut f.app);
        damage(Part::Accounts, Damage::CutShort);
        let app = &mut f.app;
        app.mail_switch = true;
        app.install_mail_host();
        frames(app, UNLOCK_FRAMES);
        key_char(app, "e");
        frames(app, 5);
        clear_screen(app);
        key_char(app, "i");
        frames(app, 5);
        clear_screen(app);
        let snap = snapshot(&primary_area());
        let path = record_path();
        std::fs::create_dir_all(path.parent().unwrap()).expect("setup: the record's folder");
        std::fs::write(&path, record(&snap)).expect("setup: the record is written");
        done(f.app);
    }

    /// The second launch: the duress persona unlocked on the same profile.
    pub(super) fn persona_the_other_persona_unlocks() {
        let mut app = App::new();
        app.test_view = Some((W, H));
        let store: Arc<EncryptedGraphDB> = app.rt.block_on(testing::encrypted_memory_store("cm29-persona-other"));
        app.account_key = Some(other_key());
        app.db = Some(store as Arc<dyn GraphDB>);
        app.persona = Some(PersonaKind::Duress);
        app.wizard = None;
        app.locked = false;
        app.load_workspace_now();
        frames(&mut app, 3);
        app.notice = None;
        app.delete_notice = None;
        app.windows.clear();

        let said = |s: &str| s.contains(SENTENCE_START) || Part::ALL.iter().any(|p| s.contains(&p.sentence()));
        let mut w = Watch::on(&mut app);
        app.mail_switch = true;
        app.install_mail_host();
        for k in 0..UNLOCK_FRAMES {
            let t = w.frame(&mut app);
            if let Some(s) = t.all_strings().into_iter().find(|s| said(s)) {
                panic!("CM29: the other persona's session says nothing of the primary's file; at frame {k} the tree says « {s} »");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let heard: Vec<&String> = w.said.iter().filter(|s| said(s)).collect();
        assert!(heard.is_empty(), "CM29: the other persona's session says nothing of the primary's file; heard: {heard:?}");
        assert!(app.mail_host_installed(), "CM29: the other persona's own mail opens");

        clear_screen(&mut app);
        key_char(&mut app, "e");
        let t = T::of(&mut app);
        assert!(t.form().is_some(), "CM29: `e` opens the other persona's account form:\n{}", t.dump());
        assert!(
            t.all_strings().iter().any(|s| s.contains(OTHER_USER)),
            "CM29: the other persona's own mail opens: its form lists its account « {OTHER_USER} »:\n{}",
            t.dump()
        );
        assert!(!t.all_strings().iter().any(|s| said(s)), "CM29: the other persona's form says nothing of the primary's file:\n{}", t.dump());
        clear_screen(&mut app);
        key_char(&mut app, "i");
        let t = T::of(&mut app);
        assert!(!t.all_strings().iter().any(|s| said(s)), "CM29: the other persona's inbox says nothing of the primary's file:\n{}", t.dump());
        clear_screen(&mut app);
        frames(&mut app, 10);

        let now = record(&snapshot(&primary_area()));
        let then = std::fs::read_to_string(record_path()).expect("setup: the first launch's record");
        assert!(now == then, "CM29: the other persona's session does not touch the primary's mail files.\nthen:\n{then}\nnow:\n{now}");
        done(app);
    }
}
