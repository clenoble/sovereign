//! **The mail screens after the first check on real mail** (spec ch. 13, *Email, read-only —
//! contract (C-COMMS)*, CM26 and CM27 as of v2.0.245; ch. 12, *Text fields* and the Settings
//! paragraph). Behaviours on a real, headless `App`, read and pressed through the accessibility
//! tree, its actions, the keys and the pointer, as she reaches them; what is drawn is read in SY4's
//! record of the texts each frame draws (`a11y_bounds::drawn`). Nothing drives or captures the
//! desktop, and no test reads or writes her clipboard: a test's clipboard is a fake one.
//!
//! **Each test is one launch of this binary in a child process, on a temporary profile of its own**
//! (`SOVEREIGN_DATA_DIR`), as the step L4c tests are: the accounts' configuration, the passwords and
//! the consents live in the persona's area of the data directory.
//!
//! **What is held here, with the contract's words:**
//! - CM27, the status drawn: « What Sovereign says about mail is drawn in the inbox, on one line
//!   under « Fetch mail »: the last sentence said (mail arrived, CM19; a fetch that failed;
//!   « Document made in … »; a gesture that could not be done), until the next sentence replaces it
//!   or the inbox closes. No timer removes it, and it takes no focus. It is the sentence the status
//!   region reads once in the tree, so what a screen reader hears is also drawn, and stays to be
//!   read. »
//! - CM27, Settings › Comms: « with mail switched on, shows how many accounts there are
//!   (« Accounts: 2 », « Accounts: none ») and « Email accounts: press e », and follows a change: an
//!   account added or deleted while Settings is open shows there at once. » And from the changelog
//!   of v2.0.245, the rows it replaces: « Status: configured / not set up » and « Set up / sync ».
//! - CM26, « Close »: « Last comes « Close », drawn and in the tree, which closes the form as Escape
//!   does, keeping nothing typed: a pointer can leave the form too. » Since CM30 (v2.0.290), « Close »
//!   is drawn as an icon at the form's top right, no longer as text at its foot: « drawn » is read as
//!   the icon drawn, and the pointer clicks the icon (decision made by Claude Fable 5.2, 2026-12-11,
//!   based on principles set by the project owner, 2026-11-14). What CM26 holds besides is unchanged.
//! - CM26, the password field: « Ctrl+V pastes the clipboard's text, trimmed, into the focused
//!   field, the password's included; a button beside the password field, « Show password » or « Hide
//!   password », drawn and in the tree, and Alt+F8 from any field of the form, show or hide what is
//!   typed; the drawn hint under the field says « Alt+F8 to show », and the field's description in
//!   the tree is that hint. Shown or hidden, the field exposes to the tree only its number of
//!   characters. » Ch. 12: the form takes « a paste by Ctrl+V, trimmed, at the end ».
//! - CM26, the true authority: « for a provider the gate pins (LG4), its pinned authority (« Trusts
//!   Google Trust Services », « Trusts Let's Encrypt »), from the moment it is added; for a server
//!   the gate does not pin, before its first connection, « At its first connection, Sovereign will
//!   trust the authority {server} presents, and name it here. », and after it the authority it was
//!   pinned to (« Trusts {authority} »). The first-connection sentence is never said of a pinned
//!   provider. »
//! - CM26, the lines: « they are read again after every fetch and every step on an account, also
//!   while the form is open, so a fetch refused is on its account's line at once. »
//!
//! **The seams** (the code supplies them; nothing else is assumed of it):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `App::mail_gate_config`, `App::install_mail_host`, `App::fetch_mail`, `App::mail_authority_question`, `App::mail_account_form_open`, `MailHost::accounts`, `MailHost::consent_records` | as steps L4a and L4c named them | the gate the host builds; a fetch of every account; LG4's question put to the host |
//! | `App::handle_click` | as lot B's tests use it | a pointer's click at a point of the view |
//! | the form's paste | the form reads the clipboard through the shell's one clipboard state, `editor_v2::shared_clipboard()`, as the shell's fields read it (`clip::FieldClipboard::read`) | a test replaces that state's system clipboard by `editor_v2::use_test_system_clipboard`, so no test reads or writes her clipboard |
//! | SY4's record | `a11y_bounds::drawn(text)`: where the last frame drew a layout whose text, its white space flattened, is `text` | what is drawn, and where |
//! | the Settings window | `App::windows`, `WindowContent::Settings(SettingsPanel)` with `tabs` and `set_active` | the test chooses the Comms tab as a click on it does |
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - « Drawn »: a layout drawn in the frame whose text is the words in question (SY4's record). « On
//!   one line under « Fetch mail » »: the sentence is drawn once, as one text, in the inbox's
//!   rectangle, its top at or below the bottom of the drawn « Fetch mail »; how many rows of pixels
//!   that text takes in a narrow window is not read.
//! - « The status region reads it once »: a node of role `Status` with a live setting other than off
//!   whose spoken name is the drawn sentence, heard once by the Windows adapter's rule (as C-SAY's
//!   tests hear it) over the frames that follow. « Stays »: after 14 seconds of frames (more than the
//!   12 seconds a sentence about mail stayed until v2.0.245) the same sentence is still drawn and
//!   still that node's name. A timer longer than that is not seen.
//! - « A fetch that failed »: the sentence names the account's server. Its other words are not
//!   given by the contract.
//! - What is kept, and when it goes (2026-12-02: Decision made by Claude Fable 5.2 (2026-12-02), based
//!   on principles set by the project owner (2026-11-14), on what « the last sentence » means when one
//!   fetch says several): every sentence said since the last fetch began, or since the last gesture
//!   that said one, is kept; each is its own status in the tree, read once, and each is drawn on its
//!   own line under « Fetch mail », in the order said, the same items as the tree's. They go at the
//!   start of the next fetch (also one that says nothing), at the next gesture that says a sentence,
//!   and when the inbox closes; never by a timer. « The order said » is read as the order of the
//!   status regions in the tree: the drawn lines come in that order from the top. Until 2026-12-02
//!   these tests read « the next sentence replaces it »; the one test that leaned on it
//!   (`cm27_the_sentence_stays_…`) takes its next sentence from a next fetch, so it holds the
//!   ruling's reading: the earlier sentence goes because the next fetch began.
//! - « Its own line »: each sentence drawn once, as one text, the lines not overlapping, all below
//!   « Fetch mail ».
//! - « A fetch that says nothing »: a fetch with no account left (her accounts deleted through the
//!   form). Deleting an account is none of the three things that remove the sentences, so they are
//!   still drawn until that fetch starts.
//! - « Until the inbox closes »: after Escape closes the inbox, the sentence is the name of no node,
//!   and the inbox opened again draws it nowhere.
//! - Settings › Comms: « Accounts: 2 » is a string of the tree, its white space flattened, while the
//!   Comms tab is shown; drawn either as that one text or, as Settings draws a row, as its key
//!   (« Accounts ») and its value (« 2 ») on the same row, the key to the left. « Gone »: no string of
//!   the tab holds « Set up / sync », « configured » or « not set up ». « Follows a change »: Settings
//!   stays open, is never reopened by the test, and its rows change once the form that added or
//!   deleted the account is closed.
//! - « Close » is « last »: the last button of the form's branch in the tree, in the list of
//!   accounts and in the adding view (the adding view is where something is typed for « keeping
//!   nothing typed » to mean anything). « A click »: the pointer's click at the centre of the drawn
//!   « Close » (`App::handle_click`).
//! - Ctrl+V reaches the shell as the window delivers it: `ModifiersChanged` sets `App::ctrl_down` and
//!   `App::mods`, then the key `v` with the text Windows gives for Ctrl+V (U+0016). Alt+F8 the same,
//!   with Alt. « At the end »: a paste after typed characters follows them.
//! - « Show or hide what is typed »: shown, the drawn field holds the password's text (a layout
//!   whose text is the password); hidden, no layout drawn is the password. Its tree never holds it.
//! - « The drawn hint under the field says « Alt+F8 to show » »: the password field's description
//!   holds « Alt+F8 to show », and is drawn whole, as one text, below the drawn label « Password »;
//!   in the adding view and in « Change password ».
//! - « Beside the password field »: the button « Show password » is drawn below the top of the drawn
//!   label « Password » and above the drawn group label « Where the password is kept ».
//! - The true authority is read in the form's branch of the tree: « Trusts {authority} » is a string
//!   of it (a label's value or name). Which line holds it is read by adding the accounts one by one.
//! - « After its first connection, the authority it was pinned to »: an authority kept for that
//!   server. The gate keeps it at the first connection that passes normal validation (LG4), which a
//!   test cannot reach without a TLS server on the real port; the same record is written when she
//!   trusts a new authority for that server (`ConsentKind::Authority`), and that path is the one the
//!   test takes. Its name is then the authority presented.
//! - « Every step on an account, also while the form is open »: her answer to a new authority for
//!   an account's server, given over the open form, is such a step; the form's line shows its
//!   authority without the form being closed.
//! - « A fetch refused is on its account's line at once »: with the form open, after a fetch the gate
//!   refuses, the form holds a string naming the account's server that it did not hold before the
//!   fetch (the step L4d tests' reading of « says why on its line »), and it is drawn.
//!
//! **Not held here, and why:**
//! - « Mail arrived », « Document made in … » and a gesture that could not be done, as the drawn
//!   sentence: they need mail fetched from a server; the drawn line is held with the two sentences a
//!   fetch says without one (a fetch the gate refuses, and CM22's « no longer kept here »). They go
//!   through the same line by the contract's words.
//! - What the gate names at a real first connection: the gate's own tests (`sovereign-comms`).
//! - A next fetch that says nothing while her accounts are still there (an account fetched with no
//!   new mail needs a mail server); the fetch with no account left holds the same removal.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use accesskit::{Action, ActionRequest, Live, NodeId, Role as AkRole, TreeId, TreeUpdate};
use accesskit_consumer::{common_filter, FilterResult, Node as CNode, Tree, TreeChangeHandler};
use sovereign_ai::docs_host::testing;
use sovereign_comms::gate::{AuthorityQuestion, ConsentKind, GateConfig, Resolver};
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::PiiKind;
use sovereign_db::GraphDB;
use sovereign_editor::host::ClipboardPrivacy;
use vello::kurbo::Rect;
use vello::peniko::Color;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::editor_v2::{use_test_system_clipboard, SystemClipboard};
use super::first_run_tests::{is_button, is_field, launch, profile, shut_runtime, CHILD_VAR, H, W};
use super::{App, WindowContent};

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= the contract's words

const TITLE: &str = "Email accounts";
const ADD_AN_ACCOUNT: &str = "Add an account";
const ADD: &str = "Add";
const ADDRESS: &str = "Address";
const SERVER: &str = "Mail server";
const PASSWORD: &str = "Password";
const GROUP: &str = "Where the password is kept";
const ON_DEVICE: &str = "On this device only (an app password you can revoke at your provider)";
const ON_ALL: &str = "On all my devices (encrypted, it travels with your other data)";
const CHANGE: &str = "Change password";
const DELETE_HERE: &str = "Delete on this device";
const DELETE: &str = "Delete";
const REFUSE: &str = "Refuse";
const CLOSE: &str = "Close";
const SHOW: &str = "Show password";
const HIDE: &str = "Hide password";
const HINT: &str = "Alt+F8 to show";
const REMOVED: &str = "The password is no longer kept here. Enter it again to fetch this account's mail.";
const FETCH_MAIL: &str = "Fetch mail";
const TRUSTS_GOOGLE: &str = "Trusts Google Trust Services";
const TRUSTS_LETS_ENCRYPT: &str = "Trusts Let's Encrypt";
const EMAIL_ACCOUNTS_ROW: &str = "Email accounts: press e";
const COMMS_TAB: &str = "Comms";

fn first_connection(server: &str) -> String {
    format!("At its first connection, Sovereign will trust the authority {server} presents, and name it here.")
}

fn trusts(authority: &str) -> String {
    format!("Trusts {authority}")
}

fn accounts_row(n: usize) -> String {
    if n == 0 {
        "Accounts: none".to_string()
    } else {
        format!("Accounts: {n}")
    }
}

/// The rows the Comms tab showed until v2.0.245, gone with mail on.
const OLD_ROWS: [&str; 3] = ["Set up / sync", "configured", "not set up"];

// ======================================================================= fixtures (invented)

const ALICE: &str = "alice@example.org";
const ALICE_SERVER: &str = "mail.example.org";
const BOB: &str = "bob@example.net";
const BOB_SERVER: &str = "imap.example.net";
const SECRET: &str = "Kx7-app-secret-word";
/// The providers the gate pins (LG4; `GateConfig::builtin`).
const GMAIL: &str = "imap.gmail.com";
const FASTMAIL: &str = "imap.fastmail.com";
/// An authority presented in a test's question (no such authority exists).
const ZEBRA: &str = "Zebra Test Root CA";

/// The names the gate's resolver was asked, in order.
#[derive(Clone, Default)]
struct Asked(Arc<Mutex<Vec<String>>>);

impl Asked {
    fn names(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
    fn count(&self, host: &str) -> usize {
        self.names().iter().filter(|n| n.eq_ignore_ascii_case(host)).count()
    }
}

/// A resolver that writes down each name asked and finds no address: the gate refuses there, so
/// every fetch fails, and nothing reaches a network.
struct Recording(Asked);

#[async_trait::async_trait]
impl Resolver for Recording {
    async fn resolve(&self, host: &str) -> std::io::Result<Vec<std::net::IpAddr>> {
        self.0 .0.lock().unwrap().push(host.to_string());
        Err(std::io::Error::new(std::io::ErrorKind::NotFound, "no address in this test"))
    }
}

/// A system clipboard of the test's own: it holds `text`, and nothing reaches hers.
struct FakeClipboard(Option<String>);

impl SystemClipboard for FakeClipboard {
    fn write_text(&mut self, text: &str, _privacy: ClipboardPrivacy) -> Result<(), String> {
        self.0 = Some(text.to_string());
        Ok(())
    }
    fn read_text(&mut self) -> Option<String> {
        self.0.clone()
    }
    fn change_count(&self) -> Option<u64> {
        None
    }
    fn clear(&mut self) -> Result<(), String> {
        self.0 = None;
        Ok(())
    }
}

/// The clipboard, as the test's own, holds `text`.
fn clipboard_holds(text: &str) {
    use_test_system_clipboard(Box::new(FakeClipboard(Some(text.to_string()))));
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

/// Frames until `cond`, for at most `secs` seconds.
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

/// A shell unlocked as the primary persona on an encrypted in-memory store (as the step L4c tests
/// unlock), mail switched on, its gate's resolver recording: the persona's mail host installed, no
/// window open. The clipboard is the test's own, empty.
fn unlocked_with_mail(tag: &str) -> (App, Asked) {
    use_test_system_clipboard(Box::new(FakeClipboard(None)));
    let mut app = App::new();
    app.test_view = Some((W, H));
    let store: Arc<EncryptedGraphDB> = app.rt.block_on(testing::encrypted_memory_store(tag));
    app.account_key = Some(testing::account_key());
    app.db = Some(store.clone() as Arc<dyn GraphDB>);
    app.persona = Some(sovereign_core::auth::PersonaKind::Primary);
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
    let asked = Asked::default();
    let a = asked.clone();
    app.mail_gate_config = Arc::new(move || GateConfig { resolver: Arc::new(Recording(a.clone())), ..GateConfig::builtin() });
    app.mail_switch = true;
    app.install_mail_host();
    assert!(app.mail_host_installed(), "setup: mail is on, the persona's mail host is installed");
    frames(&mut app, 2);
    (app, asked)
}

fn accounts(app: &App) -> Vec<sovereign_comms::mail::MailAccount> {
    app.mail_host.as_ref().expect("the mail host").accounts()
}

fn account_consents(app: &App) -> usize {
    app.mail_host
        .as_ref()
        .expect("the mail host")
        .consent_records()
        .into_iter()
        .filter(|r| matches!(r.kind, ConsentKind::Account { .. }))
        .count()
}

/// The persona's live stored-secret password records (the vault), by id.
fn vault_passwords(app: &App) -> Vec<String> {
    let db = app.db.clone().expect("a store");
    app.rt
        .block_on(db.list_pii_records(None, None, Some(true)))
        .unwrap_or_default()
        .into_iter()
        .filter(|r| r.stored_secret && r.deleted_at.is_none() && r.kind == PiiKind::Password)
        .filter_map(|r| r.id_string())
        .collect()
}

/// The account-wide password removed on another device: device sync brings the record emptied,
/// then deleted (as the step L4c tests remove it).
fn remove_password_elsewhere(app: &mut App) {
    assert!(until(app, 10, |a| vault_passwords(a).len() == 1), "setup: the password is in the vault");
    let id = vault_passwords(app).remove(0);
    let db = app.db.clone().unwrap();
    app.rt.block_on(async {
        db.update_pii_record_value(&id, "", "").await.unwrap();
        db.soft_delete_pii_record(&id).await.unwrap();
    });
    frames(app, 3);
}

// ======================================================================= what is drawn

fn flat(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Where the last frame drew `text` (SY4's record).
fn drawn(text: &str) -> Vec<Rect> {
    crate::a11y_bounds::drawn(text)
}

/// Stand-in for CM30's seam while the code does not give it (as in `cm30_close_icon_tests.rs`).
trait CloseIconSeam {
    fn close_icon_drawn(&self) -> Option<(Rect, Color, Color)> {
        panic!(
            "the seam `AccountForm::close_icon_drawn(&self) -> Option<(Rect, Color, Color)>` is not given yet: the close icon as \
             the last frame that drew the form drew it (its target, its lines' colour, the colour under its lines)"
        )
    }
}

impl CloseIconSeam for crate::account_form::AccountForm {}

/// A frame, then the target of « Close »'s icon as that frame drew it (CM30), `None` when it drew none.
fn close_icon_now(app: &mut App) -> Option<Rect> {
    frames(app, 1);
    app.comms_form.as_ref().and_then(|f| f.close_icon_drawn()).map(|(r, _, _)| r)
}

/// A frame, then where it drew `text`.
fn drawn_now(app: &mut App, text: &str) -> Vec<Rect> {
    frames(app, 1);
    drawn(text)
}

/// A row of Settings, « {key}: {value} », drawn in the last frame: as one text, or as its key and
/// its value on the same row, the key to the left.
fn row_drawn(line: &str) -> bool {
    if !drawn(line).is_empty() {
        return true;
    }
    let Some((key, value)) = line.split_once(": ") else { return false };
    let (keys, values) = (drawn(key), drawn(value));
    keys.iter().any(|k| values.iter().any(|v| k.y0 < v.y1 && v.y0 < k.y1 && k.x0 < v.x0))
}

fn overlaps(a: &Rect, b: &Rect) -> bool {
    a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1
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
    fn form(&self) -> Option<NodeId> {
        self.reachable().into_iter().find(|id| {
            matches!(self.role(*id), AkRole::Dialog | AkRole::AlertDialog)
                && self.node(*id).is_some_and(|n| n.is_modal())
                && self.spoken(*id) == TITLE
        })
    }
    fn dialog_named(&self, name: &str) -> Option<NodeId> {
        self.reachable()
            .into_iter()
            .find(|id| matches!(self.role(*id), AkRole::Dialog | AkRole::AlertDialog) && self.spoken(*id) == name)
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
    fn says(&self, scope: NodeId, text: &str) -> bool {
        self.strings(scope).iter().any(|s| s.contains(text))
    }
    fn says_flat(&self, scope: NodeId, text: &str) -> bool {
        let want = flat(text);
        self.strings(scope).iter().any(|s| flat(s) == want)
    }
    fn button(&self, scope: NodeId, name: &str) -> Option<NodeId> {
        self.under(scope).into_iter().find(|id| is_button(self.role(*id)) && self.spoken(*id) == name)
    }
    fn buttons(&self, scope: NodeId) -> Vec<(NodeId, String)> {
        self.under(scope).into_iter().filter(|id| is_button(self.role(*id))).map(|id| (id, self.spoken(id))).collect()
    }
    fn field(&self, scope: NodeId, name: &str) -> Option<NodeId> {
        self.under(scope).into_iter().find(|id| is_field(self.role(*id)) && self.spoken(*id) == name)
    }
    fn value(&self, id: NodeId) -> String {
        self.node(id).and_then(|n| n.value()).unwrap_or("").to_string()
    }
    /// The status regions (role `Status`, a live setting other than off), by their spoken names.
    fn statuses(&self) -> Vec<(NodeId, String)> {
        self.reachable()
            .into_iter()
            .filter(|id| self.role(*id) == AkRole::Status && self.node(*id).and_then(|n| n.live()).is_some_and(|l| l != Live::Off))
            .map(|id| (id, self.spoken(id)))
            .collect()
    }
    fn dump(&self) -> String {
        self.reachable()
            .iter()
            .map(|id| {
                let n = self.node(*id).unwrap();
                format!(
                    "{id:?} {:?} {:?} value={:?} desc={:?} live={:?}",
                    n.role(),
                    self.spoken(*id),
                    n.value(),
                    n.description(),
                    n.live()
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn form_of(app: &mut App) -> (T, NodeId) {
    let t = T::of(app);
    let f = t.form().unwrap_or_else(|| panic!("the form is in the tree, a dialog named « {TITLE} »:\n{}", t.dump()));
    (t, f)
}

// ======================================================================= pressing, as she does

fn act(app: &mut App, id: NodeId, action: Action) {
    app.a11y_action(ActionRequest { action, target_tree: TreeId::ROOT, target_node: id, data: None });
    frames(app, 2);
}

fn click_button(app: &mut App, name: &str) {
    let t = T::of(app);
    let id = t
        .reachable()
        .into_iter()
        .find(|id| is_button(t.role(*id)) && t.spoken(*id) == name)
        .unwrap_or_else(|| panic!("a button « {name} » is in the tree:\n{}", t.dump()));
    act(app, id, Action::Click);
}

fn click_radio(app: &mut App, name: &str) {
    let (t, f) = form_of(app);
    let id = t
        .under(f)
        .into_iter()
        .find(|id| t.role(*id) == AkRole::RadioButton && t.spoken(*id) == name)
        .unwrap_or_else(|| panic!("a radio button « {name} » in the form:\n{}", t.dump()));
    act(app, id, Action::Click);
}

/// The pointer's click at the centre of the last place the frame drew `text`.
fn pointer_click(app: &mut App, text: &str) {
    let at = drawn_now(app, text);
    let r = at.last().copied().unwrap_or_else(|| panic!("« {text} » is drawn, for the pointer to click it"));
    app.handle_click((r.x0 + r.x1) * 0.5, (r.y0 + r.y1) * 0.5);
    frames(app, 2);
}

fn press_key(app: &mut App, k: NamedKey) {
    app.key_pressed(&Key::Named(k), None, ModifiersState::empty());
    frames(app, 1);
}

fn type_text(app: &mut App, s: &str) {
    for c in s.chars() {
        let t = c.to_string();
        app.key_pressed(&Key::Character(t.as_str().into()), Some(&t), ModifiersState::empty());
    }
    frames(app, 1);
}

/// Ctrl+V as the window delivers it: `ModifiersChanged` (Ctrl down), the key with the text Windows
/// gives for it, then the modifiers released.
fn ctrl_v(app: &mut App) {
    app.ctrl_down = true;
    app.mods = ModifiersState::CONTROL;
    app.key_pressed(&Key::Character("v".into()), Some("\u{16}"), ModifiersState::CONTROL);
    app.ctrl_down = false;
    app.mods = ModifiersState::empty();
    frames(app, 1);
}

/// Alt+F8 as the window delivers it.
fn alt_f8(app: &mut App) {
    app.ctrl_down = false;
    app.mods = ModifiersState::ALT;
    app.key_pressed(&Key::Named(NamedKey::F8), None, ModifiersState::ALT);
    app.mods = ModifiersState::empty();
    frames(app, 1);
}

/// Tab until the focus is on the field `name`; at most 30 presses.
fn tab_to_field(app: &mut App, name: &str) {
    for _ in 0..30 {
        let t = T::of(app);
        if is_field(t.role(t.up.focus)) && t.spoken(t.up.focus) == name {
            return;
        }
        press_key(app, NamedKey::Tab);
    }
    panic!("Tab reaches the field « {name} »:\n{}", T::of(app).dump());
}

fn open_form(app: &mut App) {
    app.key_pressed(&Key::Character("e".into()), Some("e"), ModifiersState::empty());
    frames(app, 2);
    assert!(app.mail_account_form_open(), "`e` opens the account form while mail is on");
}

fn open_adding(app: &mut App) {
    if !app.mail_account_form_open() {
        open_form(app);
    }
    click_button(app, ADD_AN_ACCOUNT);
    let (t, f) = form_of(app);
    assert!(t.field(f, ADDRESS).is_some(), "« {ADD_AN_ACCOUNT} » shows the adding view:\n{}", t.dump());
}

fn fill(app: &mut App, address: &str, server: &str, password: &str) {
    tab_to_field(app, ADDRESS);
    type_text(app, address);
    tab_to_field(app, SERVER);
    type_text(app, server);
    tab_to_field(app, PASSWORD);
    type_text(app, password);
}

/// Adds an account through the form, as she does, and waits until the configuration holds it. The
/// form stays open, on its list.
fn add_account(app: &mut App, address: &str, server: &str, choice: &str) {
    let before = accounts(app).len();
    open_adding(app);
    fill(app, address, server, SECRET);
    click_radio(app, choice);
    click_button(app, ADD);
    assert!(until(app, 15, |a| accounts(a).len() > before), "setup: « {ADD} » adds the account {address}:\n{}", T::of(app).dump());
    frames(app, 3);
}

fn close_form(app: &mut App) {
    press_key(app, NamedKey::Escape);
    frames(app, 2);
    assert!(!app.mail_account_form_open(), "setup: Escape closes the form");
}

fn inbox_open(app: &App) -> bool {
    app.windows.iter().any(|w| matches!(w.content, WindowContent::Inbox(_)))
}

fn inbox_bounds(app: &App) -> Rect {
    app.windows.iter().find(|w| matches!(w.content, WindowContent::Inbox(_))).map(|w| w.bounds).expect("the inbox is open")
}

fn open_inbox(app: &mut App) {
    app.key_pressed(&Key::Character("i".into()), Some("i"), ModifiersState::empty());
    frames(app, 2);
    assert!(inbox_open(app), "`i` opens the inbox");
}

/// « Fetch mail » pressed by a screen reader's Click.
fn press_fetch_mail(app: &mut App) {
    click_button(app, FETCH_MAIL);
}

/// The status region whose name holds `text`, once it is there.
fn status_holding(app: &mut App, secs: u64, text: &str) -> Option<String> {
    let mut found = None;
    until(app, secs, |a| {
        let t = T::of(a);
        found = t.statuses().into_iter().map(|(_, s)| s).find(|s| s.contains(text));
        found.is_some()
    });
    found
}

/// The sentence is drawn once, as one text, inside the inbox and under « Fetch mail ».
fn assert_drawn_under_fetch_mail(app: &mut App, sentence: &str) {
    frames(app, 1);
    let bounds = inbox_bounds(app);
    let fetch: Vec<Rect> = drawn(FETCH_MAIL).into_iter().filter(|r| overlaps(r, &bounds)).collect();
    assert_eq!(fetch.len(), 1, "« {FETCH_MAIL} » is drawn once in the inbox {bounds:?}: {fetch:?}");
    let here: Vec<Rect> = drawn(sentence).into_iter().filter(|r| overlaps(r, &bounds)).collect();
    assert_eq!(here.len(), 1, "CM27: the sentence « {sentence} » is drawn once, as one line, in the inbox {bounds:?}: {here:?}");
    let s = here[0];
    assert!(
        bounds.contains(vello::kurbo::Point::new(s.x0, s.y0)),
        "CM27: the sentence starts inside the inbox {bounds:?}: {s:?}"
    );
    assert!(s.y0 >= fetch[0].y1 - 0.5, "CM27: the sentence is drawn under « {FETCH_MAIL} » ({:?}): {s:?}", fetch[0]);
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
    /// Frames for `secs` seconds.
    fn listen(&mut self, app: &mut App, secs: u64) {
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            self.frame(app);
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    fn heard(&self, text: &str) -> usize {
        self.said.iter().filter(|s| s.contains(text)).count()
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
    cm27_a_fetch_that_failed_is_drawn_under_fetch_mail_and_is_the_status_region_said_once,
    cm27_the_sentence_stays_with_no_timer_until_the_next_sentence_replaces_it,
    cm27_the_sentence_leaves_when_the_inbox_closes,
    cm27_one_fetch_that_says_two_sentences_keeps_both_each_a_status_and_a_line_in_the_order_said,
    cm27_the_next_fetch_removes_every_sentence_of_the_last_even_one_that_says_nothing,
    cm27_settings_comms_says_accounts_none_and_email_accounts_press_e,
    cm27_settings_comms_follows_an_account_added_or_deleted_while_it_is_open,
    cm26_close_is_last_drawn_and_in_the_tree_and_a_screen_readers_click_closes_keeping_nothing_typed,
    cm26_a_pointers_click_on_close_closes_keeping_nothing_typed,
    cm26_ctrl_v_pastes_the_clipboard_trimmed_into_each_field_at_the_end,
    cm26_show_password_is_drawn_beside_the_field_and_shows_and_hides_by_click_and_screen_reader,
    cm26_alt_f8_from_any_field_shows_and_hides_and_types_nothing,
    cm26_the_hint_alt_f8_to_show_is_drawn_under_the_field_and_is_its_description,
    cm26_a_pinned_providers_line_names_its_pinned_authority_from_the_moment_it_is_added,
    cm26_a_server_not_pinned_names_the_first_connection_sentence_then_its_authority,
    cm26_an_authority_trusted_over_the_open_form_shows_on_its_line_at_once,
    cm26_a_fetch_refused_while_the_form_is_open_shows_on_its_line_at_once,
);

mod scenarios {
    use super::*;

    // ------------------------------------------------------------------- CM27, the status drawn

    /// CM27: « What Sovereign says about mail is drawn in the inbox, on one line under « Fetch mail »:
    /// the last sentence said (… a fetch that failed …) […] it takes no focus. It is the sentence
    /// the status region reads once in the tree, so what a screen reader hears is also drawn ».
    pub(super) fn cm27_a_fetch_that_failed_is_drawn_under_fetch_mail_and_is_the_status_region_said_once() {
        let (mut app, asked) = unlocked_with_mail("mail-screens-drawn");
        add_account(&mut app, ALICE, ALICE_SERVER, ON_DEVICE);
        close_form(&mut app);
        open_inbox(&mut app);
        let mut ear = Ear::on(&mut app);
        let focus_before = T::of(&mut app).up.focus;
        press_fetch_mail(&mut app);
        assert!(until(&mut app, 15, |_| asked.count(ALICE_SERVER) >= 1), "setup: the fetch asks for the server, and the gate refuses");
        let sentence = status_holding(&mut app, 15, ALICE_SERVER)
            .unwrap_or_else(|| panic!("CM27: a fetch that failed is said in a status region naming its server:\n{}", T::of(&mut app).dump()));
        ear.listen(&mut app, 3);
        assert_drawn_under_fetch_mail(&mut app, &sentence);
        assert_eq!(ear.heard(&sentence), 1, "CM27: the status region reads it once: {:#?}", ear.said);
        let t = T::of(&mut app);
        let (status, _) = t.statuses().into_iter().find(|(_, s)| *s == sentence).expect("the status region");
        assert_eq!(t.up.focus, focus_before, "CM27: the sentence takes no focus");
        assert_ne!(t.up.focus, status, "CM27: the status region does not hold the focus");
        done(app);
    }

    /// CM27: « until the next sentence replaces it or the inbox closes. No timer removes it […], and
    /// stays to be read. » Read since 2026-12-02 by the ruling of that day: the sentence goes at the
    /// next fetch's start.
    pub(super) fn cm27_the_sentence_stays_with_no_timer_until_the_next_sentence_replaces_it() {
        let (mut app, asked) = unlocked_with_mail("mail-screens-stays");
        add_account(&mut app, ALICE, ALICE_SERVER, ON_ALL);
        close_form(&mut app);
        assert!(until(&mut app, 10, |a| vault_passwords(a).len() == 1), "setup: the password is in the vault");
        open_inbox(&mut app);
        let mut ear = Ear::on(&mut app);
        press_fetch_mail(&mut app);
        assert!(until(&mut app, 15, |_| asked.count(ALICE_SERVER) >= 1), "setup: the fetch asks for the server, and the gate refuses");
        let failed = status_holding(&mut app, 15, ALICE_SERVER)
            .unwrap_or_else(|| panic!("CM27: the failed fetch is said:\n{}", T::of(&mut app).dump()));
        assert_drawn_under_fetch_mail(&mut app, &failed);

        // No timer: more than the 12 seconds a sentence about mail stayed before v2.0.245.
        ear.listen(&mut app, 14);
        assert_drawn_under_fetch_mail(&mut app, &failed);
        let t = T::of(&mut app);
        assert!(
            t.statuses().iter().any(|(_, s)| *s == failed),
            "CM27: after 14 seconds the sentence is still the status region's, to be read:\n{}",
            t.dump()
        );
        assert_eq!(ear.heard(&failed), 1, "CM27: read once, not again while it stays: {:#?}", ear.said);

        // The next sentence: the password removed on another device, then a next fetch (CM22).
        // 2026-12-02: the earlier sentence goes because a next fetch began, not because one sentence
        // replaces another (the ruling of 2026-12-02 keeps every sentence of one fetch).
        remove_password_elsewhere(&mut app);
        press_fetch_mail(&mut app);
        assert!(status_holding(&mut app, 15, REMOVED).is_some(), "CM22: the next fetch says « {REMOVED} »:\n{}", T::of(&mut app).dump());
        ear.listen(&mut app, 2);
        assert_drawn_under_fetch_mail(&mut app, REMOVED);
        assert!(drawn_now(&mut app, &failed).is_empty(), "CM27: the next fetch's start removes « {failed} »: it is drawn no more");
        let t = T::of(&mut app);
        assert!(
            !t.statuses().iter().any(|(_, s)| s.contains(ALICE_SERVER)),
            "CM27: the earlier sentence is no status region's any more:\n{}",
            t.dump()
        );
        assert_eq!(ear.heard(REMOVED), 1, "CM27: the next sentence is read once: {:#?}", ear.said);
        done(app);
    }

    /// CM27: « until the next sentence replaces it or the inbox closes ».
    pub(super) fn cm27_the_sentence_leaves_when_the_inbox_closes() {
        let (mut app, asked) = unlocked_with_mail("mail-screens-leaves");
        add_account(&mut app, ALICE, ALICE_SERVER, ON_DEVICE);
        close_form(&mut app);
        open_inbox(&mut app);
        press_fetch_mail(&mut app);
        assert!(until(&mut app, 15, |_| asked.count(ALICE_SERVER) >= 1), "setup: the fetch asks for the server, and the gate refuses");
        let failed = status_holding(&mut app, 15, ALICE_SERVER)
            .unwrap_or_else(|| panic!("CM27: the failed fetch is said:\n{}", T::of(&mut app).dump()));
        assert_drawn_under_fetch_mail(&mut app, &failed);

        press_key(&mut app, NamedKey::Escape);
        frames(&mut app, 2);
        assert!(!inbox_open(&app), "setup: Escape closes the inbox");
        let t = T::of(&mut app);
        assert!(!t.reachable().iter().any(|id| t.spoken(*id) == failed), "CM27: the inbox closed, the sentence leaves the tree:\n{}", t.dump());
        assert!(drawn_now(&mut app, &failed).is_empty(), "CM27: and is drawn nowhere");

        open_inbox(&mut app);
        frames(&mut app, 3);
        assert!(drawn_now(&mut app, &failed).is_empty(), "CM27: the inbox opened again does not draw the earlier sentence");
        let t = T::of(&mut app);
        assert!(!t.reachable().iter().any(|id| t.spoken(*id) == failed), "CM27: nor is it in the tree:\n{}", t.dump());
        done(app);
    }

    /// The sentences of the status regions holding `texts`, in the tree's order, once all are there.
    fn statuses_holding(app: &mut App, secs: u64, texts: &[&str]) -> Vec<String> {
        let mut found = Vec::new();
        until(app, secs, |a| {
            let t = T::of(a);
            found = t.statuses().into_iter().map(|(_, s)| s).filter(|s| texts.iter().any(|x| s.contains(x))).collect();
            texts.iter().all(|x| found.iter().any(|s| s.contains(x)))
        });
        found
    }

    /// Each sentence drawn once, as one text, in the inbox, below « Fetch mail », each on its own line,
    /// from the top in the order given.
    fn assert_drawn_as_lines_in_order(app: &mut App, sentences: &[String]) {
        frames(app, 1);
        let bounds = inbox_bounds(app);
        let fetch: Vec<Rect> = drawn(FETCH_MAIL).into_iter().filter(|r| overlaps(r, &bounds)).collect();
        assert_eq!(fetch.len(), 1, "« {FETCH_MAIL} » is drawn once in the inbox: {fetch:?}");
        let mut previous: Option<Rect> = None;
        for s in sentences {
            let here: Vec<Rect> = drawn(s).into_iter().filter(|r| overlaps(r, &bounds)).collect();
            assert_eq!(here.len(), 1, "CM27: « {s} » is drawn once, on a line of its own, in the inbox: {here:?}");
            let r = here[0];
            assert!(r.y0 >= fetch[0].y1 - 0.5, "CM27: « {s} » is drawn under « {FETCH_MAIL} » ({:?}): {r:?}", fetch[0]);
            if let Some(p) = previous {
                assert!(r.y0 >= p.y1 - 0.5, "CM27: « {s} » is on its own line, after the sentence said before it ({p:?}): {r:?}");
            }
            previous = Some(r);
        }
    }

    /// CM27 with the ruling of 2026-12-02: every sentence one fetch says is kept, each its own status
    /// read once, each drawn on its own line under « Fetch mail », in the order said. Staged as the
    /// step L4d tests stage it: one account the gate refuses, one whose password this device no
    /// longer finds.
    pub(super) fn cm27_one_fetch_that_says_two_sentences_keeps_both_each_a_status_and_a_line_in_the_order_said() {
        let (mut app, asked) = unlocked_with_mail("mail-screens-two");
        add_account(&mut app, ALICE, ALICE_SERVER, ON_DEVICE);
        add_account(&mut app, BOB, BOB_SERVER, ON_ALL);
        close_form(&mut app);
        remove_password_elsewhere(&mut app);
        open_inbox(&mut app);
        let mut ear = Ear::on(&mut app);
        let focus_before = T::of(&mut app).up.focus;
        press_fetch_mail(&mut app);
        assert!(until(&mut app, 15, |_| asked.count(ALICE_SERVER) >= 1), "setup: the fetch asks for the server, and the gate refuses");
        let said = statuses_holding(&mut app, 15, &[ALICE_SERVER, REMOVED]);
        ear.listen(&mut app, 3);
        let t = T::of(&mut app);
        let said_now: Vec<String> = t
            .statuses()
            .into_iter()
            .map(|(_, s)| s)
            .filter(|s| s.contains(ALICE_SERVER) || s.contains(REMOVED))
            .collect();
        assert_eq!(said_now.len(), 2, "CM27: the fetch's two sentences are two status regions, both kept: {said:?}\n{}", t.dump());
        assert!(
            said_now.iter().any(|s| s.contains(ALICE_SERVER) && !s.contains(REMOVED)) && said_now.iter().any(|s| s == REMOVED),
            "CM27: each sentence is its own status, not joined to the other: {said_now:?}"
        );
        assert_drawn_as_lines_in_order(&mut app, &said_now);
        for s in &said_now {
            assert_eq!(ear.heard(s), 1, "CM27: « {s} » is read once: {:#?}", ear.said);
        }
        assert_eq!(T::of(&mut app).up.focus, focus_before, "CM27: the sentences take no focus");
        assert_eq!(asked.count(BOB_SERVER), 0, "setup: the account whose password is gone asks nothing of its server");
        done(app);
    }

    /// CM27 with the ruling of 2026-12-02: the sentences go at the start of the next fetch, also a
    /// fetch that says nothing; deleting an account does not remove them.
    pub(super) fn cm27_the_next_fetch_removes_every_sentence_of_the_last_even_one_that_says_nothing() {
        let (mut app, asked) = unlocked_with_mail("mail-screens-next-fetch");
        add_account(&mut app, ALICE, ALICE_SERVER, ON_DEVICE);
        add_account(&mut app, BOB, BOB_SERVER, ON_DEVICE);
        close_form(&mut app);
        open_inbox(&mut app);
        press_fetch_mail(&mut app);
        assert!(
            until(&mut app, 15, |_| asked.count(ALICE_SERVER) >= 1 && asked.count(BOB_SERVER) >= 1),
            "setup: the fetch asks for both servers, and the gate refuses both"
        );
        let said = statuses_holding(&mut app, 15, &[ALICE_SERVER, BOB_SERVER]);
        assert_eq!(said.len(), 2, "setup: the fetch says two sentences: {said:?}\n{}", T::of(&mut app).dump());
        assert_drawn_as_lines_in_order(&mut app, &said);

        // Her two accounts deleted through the form, over the inbox: the next fetch has nothing to say.
        open_form(&mut app);
        for left in [1usize, 0] {
            click_button(&mut app, DELETE_HERE);
            click_button(&mut app, DELETE);
            assert!(until(&mut app, 15, |a| accounts(a).len() == left), "setup: « {DELETE} » deletes an account");
        }
        if app.mail_account_form_open() {
            close_form(&mut app);
        }
        assert!(inbox_open(&app), "setup: the inbox stayed open");
        frames(&mut app, 3);
        assert_drawn_as_lines_in_order(&mut app, &said);

        let before = asked.names().len();
        press_fetch_mail(&mut app);
        frames(&mut app, 5);
        std::thread::sleep(Duration::from_millis(500));
        frames(&mut app, 5);
        assert_eq!(asked.names().len(), before, "setup: with no account, the fetch asks nothing and says nothing");
        for s in &said {
            assert!(drawn_now(&mut app, s).is_empty(), "CM27: the next fetch's start removes « {s} »: it is drawn no more");
        }
        let t = T::of(&mut app);
        assert!(
            !t.reachable().iter().any(|id| said.contains(&t.spoken(*id))),
            "CM27: and they are no node's name any more:\n{}",
            t.dump()
        );
        done(app);
    }

    // ------------------------------------------------------------------- CM27, Settings › Comms

    /// Opens Settings by `s` and shows its Comms tab, as a click on the tab does.
    fn settings_on_comms(app: &mut App) {
        app.key_pressed(&Key::Character("s".into()), Some("s"), ModifiersState::empty());
        frames(app, 2);
        let w = app
            .windows
            .iter_mut()
            .find(|w| matches!(w.content, WindowContent::Settings(_)))
            .expect("`s` opens Settings");
        if let WindowContent::Settings(set) = &mut w.content {
            let i = set.tabs.iter().position(|t| t == COMMS_TAB).expect("Settings has a Comms tab");
            set.set_active(i);
        }
        frames(app, 2);
    }

    fn settings_windows(app: &App) -> usize {
        app.windows.iter().filter(|w| matches!(w.content, WindowContent::Settings(_))).count()
    }

    /// The Comms tab's rows, as the tree gives them and as they are drawn.
    fn assert_comms_rows(app: &mut App, n: usize) {
        let t = T::of(app);
        let root = t.root();
        let row = accounts_row(n);
        assert!(t.says_flat(root, &row), "CM27: Settings › Comms says « {row} »:\n{}", t.dump());
        for other in [0, 1, 2].into_iter().filter(|k| *k != n) {
            assert!(!t.says_flat(root, &accounts_row(other)), "CM27: and not « {} »:\n{}", accounts_row(other), t.dump());
        }
        assert!(t.says_flat(root, EMAIL_ACCOUNTS_ROW), "CM27: Settings › Comms says « {EMAIL_ACCOUNTS_ROW} »:\n{}", t.dump());
        for old in OLD_ROWS {
            assert!(!t.says(root, old), "CM27: « {old} » is gone from Settings › Comms:\n{}", t.dump());
        }
        frames(app, 1);
        assert!(row_drawn(&row), "CM27: « {row} » is drawn");
        assert!(row_drawn(EMAIL_ACCOUNTS_ROW), "CM27: « {EMAIL_ACCOUNTS_ROW} » is drawn");
    }

    /// CM27: « Settings › Comms […], with mail switched on, shows how many accounts there are
    /// (« Accounts: 2 », « Accounts: none ») and « Email accounts: press e » ».
    pub(super) fn cm27_settings_comms_says_accounts_none_and_email_accounts_press_e() {
        let (mut app, _) = unlocked_with_mail("mail-screens-settings-none");
        settings_on_comms(&mut app);
        assert_comms_rows(&mut app, 0);
        done(app);
    }

    /// CM27: « and follows a change: an account added or deleted while Settings is open shows there
    /// at once. »
    pub(super) fn cm27_settings_comms_follows_an_account_added_or_deleted_while_it_is_open() {
        let (mut app, _) = unlocked_with_mail("mail-screens-settings-follows");
        settings_on_comms(&mut app);
        assert_comms_rows(&mut app, 0);

        add_account(&mut app, ALICE, ALICE_SERVER, ON_DEVICE);
        close_form(&mut app);
        assert_eq!(settings_windows(&app), 1, "setup: Settings stayed open, and was not opened again");
        assert_comms_rows(&mut app, 1);

        add_account(&mut app, BOB, BOB_SERVER, ON_DEVICE);
        close_form(&mut app);
        assert_comms_rows(&mut app, 2);

        open_form(&mut app);
        click_button(&mut app, DELETE_HERE);
        click_button(&mut app, DELETE);
        assert!(until(&mut app, 15, |a| accounts(a).len() == 1), "setup: « {DELETE} » deletes an account");
        if app.mail_account_form_open() {
            close_form(&mut app);
        }
        assert_eq!(settings_windows(&app), 1, "setup: Settings stayed open");
        assert_comms_rows(&mut app, 1);
        done(app);
    }

    // ------------------------------------------------------------------- CM26, « Close »

    /// « Close » is the last button of the form's branch, takes a screen reader's Click and Focus, and
    /// is drawn: since CM30, as its icon.
    fn assert_close_last(app: &mut App, view: &str) {
        let (t, f) = form_of(app);
        let buttons = t.buttons(f);
        let (id, name) = buttons.last().cloned().unwrap_or_else(|| panic!("the form has buttons:\n{}", t.dump()));
        assert_eq!(name, CLOSE, "CM26: « {CLOSE} » is last in the form ({view}): {:?}", buttons.iter().map(|(_, n)| n).collect::<Vec<_>>());
        let n = t.node(id).unwrap();
        assert!(n.supports_action(Action::Click) && n.supports_action(Action::Focus), "CM26: « {CLOSE} » takes Click and Focus ({view})");
        assert!(close_icon_now(app).is_some(), "CM26, with CM30: « {CLOSE} » is drawn, as its icon ({view})");
    }

    /// After the form closed: it opens again with nothing typed and nothing chosen.
    fn assert_nothing_kept(app: &mut App) {
        open_adding(app);
        let (t, f) = form_of(app);
        for name in [ADDRESS, SERVER] {
            let v = t.value(t.field(f, name).unwrap());
            assert!(v.is_empty(), "CM26: nothing typed is kept: « {name} » holds {v:?}");
        }
        let v = t.value(t.field(f, PASSWORD).unwrap());
        assert!(v.is_empty() || v == "0 characters", "CM26: nothing typed is kept: the password holds {v:?}");
        for r in t.under(f).into_iter().filter(|id| t.role(*id) == AkRole::RadioButton) {
            assert!(t.node(r).and_then(|n| n.toggled()) != Some(accesskit::Toggled::True), "CM26: nothing chosen is kept:\n{}", t.dump());
        }
    }

    /// CM26: « Last comes « Close », drawn and in the tree, which closes the form as Escape does,
    /// keeping nothing typed »; its tests: « « Close » drawn and in the tree, closing the form by […]
    /// a screen reader's Click, keeping nothing typed ».
    pub(super) fn cm26_close_is_last_drawn_and_in_the_tree_and_a_screen_readers_click_closes_keeping_nothing_typed() {
        let (mut app, _) = unlocked_with_mail("mail-screens-close-sr");
        open_form(&mut app);
        assert_close_last(&mut app, "no account");
        add_account(&mut app, ALICE, ALICE_SERVER, ON_DEVICE);
        assert_close_last(&mut app, "one account");
        open_adding(&mut app);
        assert_close_last(&mut app, "adding");
        fill(&mut app, BOB, BOB_SERVER, SECRET);
        click_radio(&mut app, ON_ALL);
        click_button(&mut app, CLOSE);
        assert!(!app.mail_account_form_open(), "CM26: a screen reader's Click on « {CLOSE} » closes the form");
        frames(&mut app, 3);
        assert_eq!(accounts(&app).len(), 1, "CM26: « {CLOSE} » adds nothing");
        assert_eq!(account_consents(&app), 1, "CM26: « {CLOSE} » writes no consent");
        assert_nothing_kept(&mut app);
        done(app);
    }

    /// CM26: « a pointer can leave the form too »; its tests: « closing the form by a click […],
    /// keeping nothing typed ».
    pub(super) fn cm26_a_pointers_click_on_close_closes_keeping_nothing_typed() {
        let (mut app, _) = unlocked_with_mail("mail-screens-close-pointer");
        open_adding(&mut app);
        fill(&mut app, ALICE, ALICE_SERVER, SECRET);
        click_radio(&mut app, ON_DEVICE);
        // Since CM30, « Close » is drawn as its icon: the pointer clicks the icon's centre.
        let r = close_icon_now(&mut app).unwrap_or_else(|| panic!("CM26, with CM30: « {CLOSE} »'s icon is drawn, for the pointer to click it"));
        app.handle_click((r.x0 + r.x1) * 0.5, (r.y0 + r.y1) * 0.5);
        frames(&mut app, 2);
        assert!(!app.mail_account_form_open(), "CM26: a click on « {CLOSE} » closes the form");
        frames(&mut app, 3);
        assert!(accounts(&app).is_empty() && account_consents(&app) == 0, "CM26: « {CLOSE} » adds nothing");
        assert_nothing_kept(&mut app);
        done(app);
    }

    // ------------------------------------------------------------------- CM26, the password field

    /// CM26: « Ctrl+V pastes the clipboard's text, trimmed, into the focused field, the password's
    /// included »; ch. 12: « a paste by Ctrl+V, trimmed, at the end ». What is pasted is what « Add »
    /// adds.
    pub(super) fn cm26_ctrl_v_pastes_the_clipboard_trimmed_into_each_field_at_the_end() {
        let (mut app, _) = unlocked_with_mail("mail-screens-paste");
        open_adding(&mut app);

        tab_to_field(&mut app, ADDRESS);
        type_text(&mut app, "al");
        clipboard_holds("  ice@example.org\r\n");
        ctrl_v(&mut app);
        let (t, f) = form_of(&mut app);
        assert_eq!(t.value(t.field(f, ADDRESS).unwrap()), ALICE, "CM26: Ctrl+V pastes the clipboard's text, trimmed, at the end of the address");

        tab_to_field(&mut app, SERVER);
        clipboard_holds("\t mail.example.org  ");
        ctrl_v(&mut app);
        let (t, f) = form_of(&mut app);
        assert_eq!(t.value(t.field(f, SERVER).unwrap()), ALICE_SERVER, "CM26: Ctrl+V pastes, trimmed, into the mail server");

        tab_to_field(&mut app, PASSWORD);
        clipboard_holds(&format!("  {SECRET}\n"));
        ctrl_v(&mut app);
        let (t, f) = form_of(&mut app);
        assert_eq!(
            t.value(t.field(f, PASSWORD).unwrap()),
            format!("{} characters", SECRET.chars().count()),
            "CM26: Ctrl+V pastes, trimmed, into the password, which the tree gives as its number of characters only"
        );
        let all: Vec<String> = t.reachable().iter().flat_map(|id| t.strings(*id)).collect();
        assert!(!all.iter().any(|s| s.contains(SECRET)), "CM26: the pasted password is nowhere in the tree:\n{}", t.dump());

        click_radio(&mut app, ON_DEVICE);
        click_button(&mut app, ADD);
        assert!(until(&mut app, 15, |a| accounts(a).len() == 1), "the account pasted is added:\n{}", T::of(&mut app).dump());
        let a = &accounts(&app)[0];
        assert_eq!(a.config.username, ALICE, "CM26: the address added is the one pasted, trimmed");
        assert_eq!(a.config.imap_host, ALICE_SERVER, "CM26: the server added is the one pasted, trimmed");
        done(app);
    }

    fn assert_hidden(app: &mut App) {
        let (t, f) = form_of(app);
        assert!(t.button(f, SHOW).is_some(), "CM26: hidden, the button is « {SHOW} »:\n{}", t.dump());
        assert!(t.button(f, HIDE).is_none(), "CM26: hidden, no « {HIDE} »:\n{}", t.dump());
        assert!(drawn_now(app, SECRET).is_empty(), "CM26: hidden, what is typed is not drawn");
        assert!(!drawn(SHOW).is_empty(), "CM26: « {SHOW} » is drawn");
        assert_length_only(app);
    }

    fn assert_shown(app: &mut App) {
        let (t, f) = form_of(app);
        assert!(t.button(f, HIDE).is_some(), "CM26: shown, the button is « {HIDE} »:\n{}", t.dump());
        assert!(t.button(f, SHOW).is_none(), "CM26: shown, no « {SHOW} »:\n{}", t.dump());
        assert!(!drawn_now(app, SECRET).is_empty(), "CM26: shown, what is typed is drawn");
        assert!(!drawn(HIDE).is_empty(), "CM26: « {HIDE} » is drawn");
        assert_length_only(app);
    }

    /// « Shown or hidden, the field exposes to the tree only its number of characters. »
    fn assert_length_only(app: &mut App) {
        let (t, f) = form_of(app);
        let id = t.field(f, PASSWORD).expect("the password field");
        assert_eq!(t.value(id), format!("{} characters", SECRET.chars().count()), "CM26: the field's value is its number of characters");
        let all: Vec<String> = t.reachable().iter().flat_map(|id| t.strings(*id)).collect();
        assert!(!all.iter().any(|s| s.contains(SECRET)), "CM26: what is typed is nowhere in the tree:\n{}", t.dump());
    }

    /// CM26: « a button beside the password field, « Show password » or « Hide password », drawn and
    /// in the tree, […] show or hide what is typed »; its tests: « « Show password » (a click, a
    /// screen reader's Click) […] show and hide it, the tree giving its number of characters only,
    /// shown or not ».
    pub(super) fn cm26_show_password_is_drawn_beside_the_field_and_shows_and_hides_by_click_and_screen_reader() {
        let (mut app, _) = unlocked_with_mail("mail-screens-show");
        open_adding(&mut app);
        tab_to_field(&mut app, PASSWORD);
        type_text(&mut app, SECRET);
        assert_hidden(&mut app);

        let (t, f) = form_of(&mut app);
        let show = t.button(f, SHOW).unwrap();
        let n = t.node(show).unwrap();
        assert!(n.supports_action(Action::Click) && n.supports_action(Action::Focus), "CM26: « {SHOW} » takes Click and Focus");
        frames(&mut app, 1);
        let (label, button, group) = (drawn(PASSWORD), drawn(SHOW), drawn(GROUP));
        assert!(!label.is_empty() && !button.is_empty() && !group.is_empty(), "the label, the button and the group's label are drawn");
        assert!(
            button[0].y0 >= label[0].y0 && button[0].y0 < group[0].y0,
            "CM26: « {SHOW} » is drawn beside the password field, between its label {:?} and the choices {:?}: {:?}",
            label[0],
            group[0],
            button[0]
        );

        act(&mut app, show, Action::Click);
        assert_shown(&mut app);
        click_button(&mut app, HIDE);
        assert_hidden(&mut app);
        pointer_click(&mut app, SHOW);
        assert_shown(&mut app);
        pointer_click(&mut app, HIDE);
        assert_hidden(&mut app);
        done(app);
    }

    /// CM26: « Alt+F8 from any field of the form, show or hide what is typed »; L4: it « types no
    /// character ».
    pub(super) fn cm26_alt_f8_from_any_field_shows_and_hides_and_types_nothing() {
        let (mut app, _) = unlocked_with_mail("mail-screens-alt-f8");
        open_adding(&mut app);
        fill(&mut app, ALICE, ALICE_SERVER, SECRET);
        assert_hidden(&mut app);
        let mut shown = false;
        for field in [ADDRESS, SERVER, PASSWORD, ADDRESS] {
            tab_to_field(&mut app, field);
            alt_f8(&mut app);
            shown = !shown;
            if shown {
                assert_shown(&mut app);
            } else {
                assert_hidden(&mut app);
            }
            let (t, f) = form_of(&mut app);
            assert_eq!(t.value(t.field(f, ADDRESS).unwrap()), ALICE, "CM26: Alt+F8 types nothing (from « {field} »)");
            assert_eq!(t.value(t.field(f, SERVER).unwrap()), ALICE_SERVER, "CM26: Alt+F8 types nothing (from « {field} »)");
            let focus = t.up.focus;
            assert!(is_field(t.role(focus)) && t.spoken(focus) == field, "Alt+F8 leaves the focus in « {field} »:\n{}", t.dump());
        }
        done(app);
    }

    fn assert_hint(app: &mut App, view: &str) {
        let (t, f) = form_of(app);
        let id = t.field(f, PASSWORD).unwrap_or_else(|| panic!("the password field ({view}):\n{}", t.dump()));
        let description = t.node(id).and_then(|n| n.description()).map(str::to_string).unwrap_or_default();
        assert!(description.contains(HINT), "CM26: the field's description holds « {HINT} » ({view}): {description:?}");
        assert!(t.button(f, SHOW).is_some(), "CM26: « {SHOW} » beside the field ({view}):\n{}", t.dump());
        frames(app, 1);
        let hint = drawn(&description);
        let label = drawn(PASSWORD);
        assert_eq!(hint.len(), 1, "CM26: the description is the drawn hint, whole, drawn once ({view}): {description:?} at {hint:?}");
        assert!(!label.is_empty(), "the label « {PASSWORD} » is drawn ({view})");
        assert!(hint[0].y0 > label[0].y0, "CM26: the hint is drawn under the field ({view}): hint {:?}, label {:?}", hint[0], label[0]);
    }

    /// CM26: « the drawn hint under the field says « Alt+F8 to show », and the field's description in
    /// the tree is that hint »; its tests: « its description the drawn hint ».
    pub(super) fn cm26_the_hint_alt_f8_to_show_is_drawn_under_the_field_and_is_its_description() {
        let (mut app, _) = unlocked_with_mail("mail-screens-hint");
        open_adding(&mut app);
        assert_hint(&mut app, "adding");
        close_form(&mut app);
        add_account(&mut app, ALICE, ALICE_SERVER, ON_DEVICE);
        click_button(&mut app, CHANGE);
        assert_hint(&mut app, "change password");
        done(app);
    }

    // ------------------------------------------------------------------- CM26, the true authority

    /// CM26: « for a provider the gate pins (LG4), its pinned authority (« Trusts Google Trust
    /// Services », « Trusts Let's Encrypt »), from the moment it is added; […] The first-connection
    /// sentence is never said of a pinned provider. »
    pub(super) fn cm26_a_pinned_providers_line_names_its_pinned_authority_from_the_moment_it_is_added() {
        let (mut app, asked) = unlocked_with_mail("mail-screens-pinned");
        open_adding(&mut app);
        tab_to_field(&mut app, SERVER);
        type_text(&mut app, GMAIL);
        frames(&mut app, 2);
        let (t, f) = form_of(&mut app);
        assert!(!t.says(f, &first_connection(GMAIL)), "CM26: before adding, no first-connection sentence for a pinned provider:\n{}", t.dump());
        close_form(&mut app);

        add_account(&mut app, ALICE, GMAIL, ON_DEVICE);
        let (t, f) = form_of(&mut app);
        assert!(t.says(f, TRUSTS_GOOGLE), "CM26: from the moment it is added, its line says « {TRUSTS_GOOGLE} »:\n{}", t.dump());
        assert!(!t.says(f, TRUSTS_LETS_ENCRYPT), "CM26: and not another provider's authority:\n{}", t.dump());
        assert!(!t.says(f, &first_connection(GMAIL)), "CM26: never the first-connection sentence:\n{}", t.dump());

        add_account(&mut app, BOB, FASTMAIL, ON_DEVICE);
        let (t, f) = form_of(&mut app);
        assert!(t.says(f, TRUSTS_LETS_ENCRYPT), "CM26: its line says « {TRUSTS_LETS_ENCRYPT} »:\n{}", t.dump());
        assert!(t.says(f, TRUSTS_GOOGLE), "CM26: the first line still says « {TRUSTS_GOOGLE} »:\n{}", t.dump());
        for server in [GMAIL, FASTMAIL] {
            assert!(!t.says(f, &first_connection(server)), "CM26: never the first-connection sentence for {server}:\n{}", t.dump());
        }
        close_form(&mut app);
        open_form(&mut app);
        let (t, f) = form_of(&mut app);
        assert!(t.says(f, TRUSTS_GOOGLE) && t.says(f, TRUSTS_LETS_ENCRYPT), "CM26: the form opened again says both:\n{}", t.dump());
        assert_eq!(asked.count(GMAIL) + asked.count(FASTMAIL), 0, "setup: nothing connected; the authorities are named before any connection");
        done(app);
    }

    fn question(server: &str) -> AuthorityQuestion {
        AuthorityQuestion::new(server.to_string(), ZEBRA.to_string(), vec!["ISRG Root X1".to_string()], vec![0x30, 0x03, 0x02, 0x01, 0x00])
    }

    /// Her answer to a new authority for `server`: the dialog's button that is not « Refuse ».
    fn trust(app: &mut App, server: &str) {
        app.mail_authority_question(question(server));
        frames(app, 2);
        let t = T::of(app);
        let d = t
            .dialog_named(&format!("{server} presented another authority"))
            .unwrap_or_else(|| panic!("setup: the new authority is asked:\n{}", t.dump()));
        let other = t
            .under(d)
            .into_iter()
            .find(|id| is_button(t.role(*id)) && t.spoken(*id) != REFUSE)
            .unwrap_or_else(|| panic!("setup: the button that trusts:\n{}", t.dump()));
        act(app, other, Action::Click);
        frames(app, 3);
    }

    /// CM26: « for a server the gate does not pin, before its first connection, « At its first
    /// connection, Sovereign will trust the authority {server} presents, and name it here. », and
    /// after it the authority it was pinned to (« Trusts {authority} »). »
    pub(super) fn cm26_a_server_not_pinned_names_the_first_connection_sentence_then_its_authority() {
        let (mut app, _) = unlocked_with_mail("mail-screens-not-pinned");
        add_account(&mut app, ALICE, ALICE_SERVER, ON_DEVICE);
        let (t, f) = form_of(&mut app);
        assert!(t.says(f, &first_connection(ALICE_SERVER)), "CM26: before its first connection, the sentence, whole:\n{}", t.dump());
        assert!(!t.strings(f).iter().any(|s| s.contains("Trusts ")), "CM26: no authority named before it is known:\n{}", t.dump());
        close_form(&mut app);

        trust(&mut app, ALICE_SERVER);
        if app.mail_account_form_open() {
            close_form(&mut app);
        }
        open_form(&mut app);
        let (t, f) = form_of(&mut app);
        assert!(t.says(f, &trusts(ZEBRA)), "CM26: once an authority is kept for it, its line says « {} »:\n{}", trusts(ZEBRA), t.dump());
        assert!(!t.says(f, &first_connection(ALICE_SERVER)), "CM26: and no longer the first-connection sentence:\n{}", t.dump());
        done(app);
    }

    // ------------------------------------------------------------------- CM26, the lines follow

    /// CM26: « they are read again after every fetch and every step on an account, also while the form
    /// is open ».
    pub(super) fn cm26_an_authority_trusted_over_the_open_form_shows_on_its_line_at_once() {
        let (mut app, _) = unlocked_with_mail("mail-screens-trust-open");
        add_account(&mut app, ALICE, ALICE_SERVER, ON_DEVICE);
        assert!(app.mail_account_form_open(), "setup: the form is open, on its list");
        trust(&mut app, ALICE_SERVER);
        assert!(app.mail_account_form_open(), "setup: the form is still open after her answer");
        let (t, f) = form_of(&mut app);
        assert!(t.says(f, &trusts(ZEBRA)), "CM26: the open form's line says « {} » at once:\n{}", trusts(ZEBRA), t.dump());
        assert!(!t.says(f, &first_connection(ALICE_SERVER)), "CM26: and no longer the first-connection sentence:\n{}", t.dump());
        done(app);
    }

    /// CM26: « so a fetch refused is on its account's line at once »; its tests: « a fetch refused
    /// while the form is open shows on its account's line ».
    pub(super) fn cm26_a_fetch_refused_while_the_form_is_open_shows_on_its_line_at_once() {
        let (mut app, asked) = unlocked_with_mail("mail-screens-fetch-open");
        add_account(&mut app, ALICE, ALICE_SERVER, ON_DEVICE);
        assert!(app.mail_account_form_open(), "setup: the form is open, on its list");
        let (t, f) = form_of(&mut app);
        let before = t.strings(f);
        app.fetch_mail();
        assert!(until(&mut app, 15, |_| asked.count(ALICE_SERVER) >= 1), "setup: the fetch asks for the server, and the gate refuses");
        let mut new: Option<String> = None;
        until(&mut app, 15, |a| {
            let t = T::of(a);
            let Some(f) = t.form() else { return false };
            new = t.strings(f).into_iter().find(|s| s.contains(ALICE_SERVER) && !before.contains(s));
            new.is_some()
        });
        assert!(app.mail_account_form_open(), "the form stayed open");
        let new = new.unwrap_or_else(|| panic!("CM26: the refused fetch is on its account's line, the form still open:\n{}", T::of(&mut app).dump()));
        assert!(!drawn_now(&mut app, &new).is_empty(), "CM26: and drawn there: « {new} »");
        done(app);
    }
}
