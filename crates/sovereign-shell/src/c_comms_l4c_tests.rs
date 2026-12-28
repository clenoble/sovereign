//! **C-COMMS in the native shell, step L4c: the account form** (spec ch. 13, *Email, read-only —
//! contract (C-COMMS)*, CM26, as of v2.0.206, with CM20, CM21, CM22 and CM24; ch. 02, LG2, LG4, LG5;
//! ch. 12, SQ1 to SQ5; plan `v0.0.14-scope.md`, « L4 in steps, for the chain », step 4). Behaviours
//! on a real, headless `App`, read and pressed through the accessibility tree, its actions and the
//! keys, as she reaches them. Nothing drives or captures the desktop.
//!
//! **Each test is one launch of this binary in a child process, on a temporary profile of its own**
//! (`SOVEREIGN_DATA_DIR`), as `clog_hosts_shell_tests` does: the accounts' configuration, the
//! passwords on the device and the gate's consents live in the persona's area of the data
//! directory, which in-process tests would share.
//!
//! **What is held here, with the contract's words** (CM26):
//! - « It opens by `e` on the canvas, as « Email setup » did, only while mail is switched on
//!   (CM23). » Its « off » side is L4a's test.
//! - « What it shows: the title « Email accounts », then one line per account (at most two, CM20):
//!   its address, its server, where its password is kept (« Password on this device » or « Password
//!   on all your devices »), and the authority its connection trusts, in words (LG4). Each line has
//!   two buttons, « Change password » and « Delete on this device ». « Add an account » is shown
//!   while she has fewer than two. »
//! - « Adding an account shows three fields, « Address », « Mail server » and « Password », with the
//!   port, 993, written beside the server and not asked (LG4: implicit TLS only), and the password's
//!   two choices (CM21) as two radio buttons in a group named « Where the password is kept »: « On
//!   this device only (an app password you can revoke at your provider) » and « On all my devices
//!   (encrypted, it travels with your other data) ». Neither is chosen when the form opens: it is her
//!   choice (CM21), so « Add » says « Choose where the password is kept » until one is chosen, and
//!   adds nothing. « Change password » and « Enter password » show the password field and the two
//!   choices for that account, the current choice chosen »
//! - « What the form says, in Sovereign's words, before she adds: for a server whose provider's
//!   identifier is not known, « Sovereign does not know how {server} checks senders, so all its mail
//!   will be in « Not recognized ». » (CM24); […] for a server on her own network, that it is not
//!   reached in v0.0.14 (LG5). » From v0.0.15 the sentence names no version: « {server} is on your own network.
//!   Sovereign does not reach mail servers there. » (Decision made by Claude Fable 5.2 (2026-12-11), based on
//!   principles set by the project owner (2026-11-14).)
//! - « Adding is her consent (LG2): the account's consent is written when she presses « Add », and
//!   only then. Nothing else writes a consent, a fetch included. »
//! - « A password removed elsewhere (CM22): the account's line says « The password is no longer
//!   kept here. Enter it again to fetch this account's mail. », with the button « Enter password ».
//!   A fetch of that account does not run in silence: it shows the same sentence once, as a notice
//!   that does not take the focus (CM19's kind), and nothing is asked of the server. »
//! - « Deleting on this device asks first, in a dialog of the kind of SQ1 (ch. 12): what goes on
//!   this device (CM22's list), and, when the password is kept on all her devices, « Its password is
//!   removed from all your devices; the others will ask for it again. ». Its buttons are « Cancel »
//!   and « Delete »; the focus starts on « Cancel ». »
//! - « A new authority (LG4) is a dialog of the kind of SQ1: the title « {server} presented another
//!   authority », the authority presented and the one expected, and the buttons « Refuse » and
//!   « Trust {authority} for {server} »; the focus starts on « Refuse », and Escape refuses. Nothing
//!   is fetched until she answers. »
//! - « In the accessibility tree: the form is a dialog named « Email accounts ». Its lines are labels
//!   spoken by their value (ch. 12, L1); each field is a text input named by its drawn label; the
//!   password field exposes only its number of characters, as the login's does; the two choices are
//!   radio buttons inside a group named as drawn, the chosen one checked; each button is named as
//!   drawn and takes a screen reader's Click and Focus; the sentence under « Add » and the form's
//!   status are a status region, read once when they change. The two dialogs are in the tree as SQ1
//!   asks, and on top, alone (SQ2). »
//! - « The keys: Tab and Shift+Tab move through the fields, the choices and the buttons, and stay
//!   inside the form; the arrow keys move between the two choices and Space chooses; Enter presses
//!   the focused button, and in a field presses « Add »; Escape closes the form, keeping nothing
//!   typed. A line of the form says its keys (SQ4). »
//!
//! **Tests that carry the contract's exact words** (a word changed in the contract changes them):
//! every constant below, under « The contract's words ». The project's other instance may still
//! change a word; each is in one place here.
//!
//! **Not held here, and why:**
//! - « Sovereign will trust {authority} for {server}. », « read at the first connection »: the form
//!   says it « before she adds », and before she adds nothing has connected, so no authority can be
//!   named (reported as a doubtful line).
//! - The authority « in words » on an account's line, and « Trust {authority} for {server} » as the
//!   second button's name: ch. 02 (LG, *What a screen reader and the keyboard reach*) names that
//!   button « Accept the new authority »; the two lines differ (reported). The tests find the second
//!   button as the dialog's button that is not « Refuse ».
//! - What « Change password » or « Enter password » saves, and « changing the choice moves the
//!   password »: the contract names no button that confirms them (reported).
//! - What the deletion dialog lists of CM22 in words, and where the form's focus starts: not given
//!   by the contract; the tests hold that the focus is inside the form.
//! - Which providers' identifiers are known (CM24): not in the contract; only an unknown one is
//!   held.
//! - LG7's account in the session log: `l4c_mends_shell_tests.rs`.
//!
//! **The seams** (the code supplies them; nothing else is assumed of it):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `App::mail_gate_config` | `pub(crate) mail_gate_config: Arc<dyn Fn() -> sovereign_comms::gate::GateConfig + Send + Sync>`, set by `App::new` to `GateConfig::builtin`; `install_mail_host` builds the persona's gate from it | the gate the host builds; a test gives one whose resolver writes down each server name asked, which is the first thing the gate does toward a server once it has let a request through its checks (LG2) |
//! | `MailHost::accounts` | `pub(crate) fn accounts(&self) -> Vec<sovereign_comms::mail::MailAccount>` | CM20: the persona's accounts' configuration, as the form adds and deletes them |
//! | `MailHost::consent_records` | `pub(crate) fn consent_records(&self) -> Vec<sovereign_comms::gate::ConsentRecord>` | LG2, LG6, CM26: the consents the persona gave, as the gate keeps them |
//! | `App::fetch_mail` | `pub(crate) fn fetch_mail(&mut self)`: a fetch of every account of the open persona, as the shell runs one; it returns at once, the fetch going on the runtime, and what it says reaches the frames | CM22, CM26: a fetch writes no consent; an account whose password is no longer found asks nothing of the server and says so once as a notice that takes no focus |
//! | `App::mail_authority_question` | `pub(crate) fn mail_authority_question(&mut self, question: sovereign_comms::gate::AuthorityQuestion)`: what the host does when the gate refuses a fetch with `Refusal::NewAuthority` | LG4, CM26: the dialog, and what her answer keeps |
//! | `AuthorityQuestion::new` | `pub fn new(server: String, presented: String, expected: Vec<String>, root_der: Vec<u8>) -> AuthorityQuestion` (`sovereign-comms`) | a test can put LG4's question to the host without a TLS server |
//! | `App::mail_account_form_open` | as L4a named it | whether the form is shown |
//!
//! `fetch_mail`'s refusal path calling `mail_authority_question` is read in the shell's sources
//! (last test), with the limits of such a reading.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong,
//! not edit it):
//! - « The form is a dialog »: a node of role `Dialog` or `AlertDialog`, modal, spoken « Email
//!   accounts ». A dialog « of the kind of SQ1 »: a modal `Dialog` or `AlertDialog`. « On top,
//!   alone »: while it is shown, the form's dialog is not in the tree.
//! - « Its lines »: an account's address, server and password words are each in a string of the
//!   form's branch (a label's value or name); one node or several.
//! - « The port, 993, written beside the server »: « 993 » is in a string of the form's branch, and
//!   no field is asked for it: the adding view has exactly three fields.
//! - « Neither is chosen »: neither radio button is `Toggled::True`.
//! - « A status region, read once when they change »: the sentence under « Add » is a node of role
//!   `Status` with a live setting other than off; from the moment the adding view opens, through two
//!   presses of « Add » with nothing chosen, it is announced once (by the Windows adapter's rule, as
//!   C-SAY's tests hear it), since it does not change.
//! - « It shows the same sentence once, as a notice that does not take the focus »: after one fetch,
//!   a node whose name holds the sentence appears with a live setting other than off; over the frames
//!   that follow it is announced once; the focus is where it was before the fetch, and not on it.
//! - « Nothing is asked of the server »: the gate's resolver is never asked for that server's name.
//!   For the fetch that writes no consent, the resolver being asked for its server is the proof that
//!   the fetch ran and passed the gate's consent check.
//! - « Nothing is fetched until she answers »: while the dialog is shown, a fetch asks nothing of that
//!   server.
//! - « Its password is kept on all her devices » in the store: adding with that choice makes one live
//!   stored-secret password record in the persona's vault (CM21: « a record of the personal-data
//!   vault, which travels »), the other choice none. « Removed elsewhere » is that record arriving
//!   emptied and deleted, as device sync applies a removal (CM22).
//! - « A line of the form says its keys »: a string of the form's branch names « Tab » and « Esc ».
//! - The fields are reached by Tab, the choices by a screen reader's Click (or, in the keys' test, by
//!   the arrows and Space).
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use accesskit::{Action, ActionRequest, Live, NodeId, Role as AkRole, Toggled, TreeId, TreeUpdate};
use accesskit_consumer::{common_filter, FilterResult, Node as CNode, Tree, TreeChangeHandler};
use sovereign_ai::docs_host::testing;
use sovereign_comms::gate::{AuthorityQuestion, ConsentKind, GateConfig, Resolver};
use sovereign_comms::mail::PasswordChoice;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::PiiKind;
use sovereign_db::GraphDB;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::first_run_tests::{is_button, is_field, launch, profile, shut_runtime, CHILD_VAR, H, W};
use super::App;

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
const PORT: &str = "993";
const GROUP: &str = "Where the password is kept";
pub(super) const ON_DEVICE: &str = "On this device only (an app password you can revoke at your provider)";
const ON_ALL: &str = "On all my devices (encrypted, it travels with your other data)";
const CHOOSE: &str = "Choose where the password is kept";
const LINE_DEVICE: &str = "Password on this device";
const LINE_ALL: &str = "Password on all your devices";
const CHANGE: &str = "Change password";
const DELETE_HERE: &str = "Delete on this device";
const REMOVED: &str = "The password is no longer kept here. Enter it again to fetch this account's mail.";
const ENTER_PASSWORD: &str = "Enter password";
const DELETE_EVERYWHERE: &str = "Its password is removed from all your devices; the others will ask for it again.";
const CANCEL: &str = "Cancel";
const DELETE: &str = "Delete";
const REFUSE: &str = "Refuse";

fn unknown_provider(server: &str) -> String {
    format!("Sovereign does not know how {server} checks senders, so all its mail will be in \u{ab} Not recognized \u{bb}.")
}

fn authority_title(server: &str) -> String {
    format!("{server} presented another authority")
}

/// LG5's own words for a server on her network, compared in lower case (« Sovereign does not reach mail servers
/// there. », no version since v0.0.15).
const NOT_REACHED: &str = "does not reach mail servers there";

// ======================================================================= fixtures

const ADA: &str = "ada@one.example";
const ADA_SERVER: &str = "imap.one.example";
const BERT: &str = "bert@two.example";
const BERT_SERVER: &str = "imap.two.example";
pub(super) const SECRET: &str = "Tr0ub4dor&3-app";

/// The names the gate's resolver was asked, in order.
#[derive(Clone, Default)]
pub(super) struct Asked(Arc<Mutex<Vec<String>>>);

impl Asked {
    pub(super) fn names(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
    pub(super) fn count(&self, host: &str) -> usize {
        self.names().iter().filter(|n| n.eq_ignore_ascii_case(host)).count()
    }
}

/// A resolver that writes down each name asked and finds no address: the gate refuses there, and
/// nothing reaches a network.
pub(super) struct Recording(pub(super) Asked);

#[async_trait::async_trait]
impl Resolver for Recording {
    async fn resolve(&self, host: &str) -> std::io::Result<Vec<std::net::IpAddr>> {
        self.0 .0.lock().unwrap().push(host.to_string());
        Err(std::io::Error::new(std::io::ErrorKind::NotFound, "no address in this test"))
    }
}

fn done(mut app: App) {
    shut_runtime(&mut app);
    std::mem::forget(app);
}

pub(super) fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.build_scene(W, H);
    }
}

/// Frames until `cond`, for at most `secs` seconds.
pub(super) fn until(app: &mut App, secs: u64, mut cond: impl FnMut(&mut App) -> bool) -> bool {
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

/// A shell unlocked as the primary persona on an encrypted in-memory store (as the L4a tests
/// unlock), mail switched on, its gate's resolver recording: the persona's mail host installed.
fn unlocked_with_mail(tag: &str) -> (App, Asked) {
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

fn account_consents(app: &App) -> Vec<(String, u16)> {
    app.mail_host
        .as_ref()
        .expect("the mail host")
        .consent_records()
        .into_iter()
        .filter_map(|r| match r.kind {
            ConsentKind::Account { server } => Some((server.host, server.port)),
            _ => None,
        })
        .collect()
}

fn authority_consents(app: &App) -> Vec<String> {
    app.mail_host
        .as_ref()
        .expect("the mail host")
        .consent_records()
        .into_iter()
        .filter_map(|r| match r.kind {
            ConsentKind::Authority { host, .. } => Some(host),
            _ => None,
        })
        .collect()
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
    /// `from` and every node under it, in document order.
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
    fn is_dialog(&self, id: NodeId) -> bool {
        matches!(self.role(id), AkRole::Dialog | AkRole::AlertDialog) && self.node(id).is_some_and(|n| n.is_modal())
    }
    /// The modal dialogs in the tree, by their spoken names.
    fn dialogs(&self) -> Vec<(NodeId, String)> {
        self.reachable().into_iter().filter(|id| self.is_dialog(*id)).map(|id| (id, self.spoken(id))).collect()
    }
    fn dialog_named(&self, name: &str) -> Option<NodeId> {
        self.dialogs().into_iter().find(|(_, n)| n == name).map(|(id, _)| id)
    }
    fn form(&self) -> Option<NodeId> {
        self.dialog_named(TITLE)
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
    fn button(&self, scope: NodeId, name: &str) -> Option<NodeId> {
        self.under(scope).into_iter().find(|id| is_button(self.role(*id)) && self.spoken(*id) == name)
    }
    fn buttons(&self, scope: NodeId) -> Vec<String> {
        self.under(scope).into_iter().filter(|id| is_button(self.role(*id))).map(|id| self.spoken(id)).collect()
    }
    fn fields(&self, scope: NodeId) -> Vec<NodeId> {
        self.under(scope).into_iter().filter(|id| is_field(self.role(*id))).collect()
    }
    fn field(&self, scope: NodeId, name: &str) -> Option<NodeId> {
        self.fields(scope).into_iter().find(|id| self.spoken(*id) == name)
    }
    fn radios(&self, scope: NodeId) -> Vec<NodeId> {
        self.under(scope).into_iter().filter(|id| self.role(*id) == AkRole::RadioButton).collect()
    }
    fn radio(&self, scope: NodeId, name: &str) -> Option<NodeId> {
        self.radios(scope).into_iter().find(|id| self.spoken(*id) == name)
    }
    fn checked(&self, id: NodeId) -> bool {
        self.node(id).and_then(|n| n.toggled()) == Some(Toggled::True)
    }
    fn dump(&self) -> String {
        self.reachable()
            .iter()
            .map(|id| {
                let n = self.node(*id).unwrap();
                format!("{id:?} {:?} {:?} value={:?} toggled={:?} live={:?}", n.role(), self.spoken(*id), n.value(), n.toggled(), n.live())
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
    let id = t.radio(f, name).unwrap_or_else(|| panic!("a radio button « {name} » in the form:\n{}", t.dump()));
    act(app, id, Action::Click);
}

fn press_key(app: &mut App, k: NamedKey) {
    let text = match k {
        NamedKey::Space => Some(" "),
        _ => None,
    };
    app.key_pressed(&Key::Named(k), text, ModifiersState::empty());
    frames(app, 1);
}

fn shift_tab(app: &mut App) {
    app.key_pressed(&Key::Named(NamedKey::Tab), None, ModifiersState::SHIFT);
    frames(app, 1);
}

fn type_text(app: &mut App, s: &str) {
    for c in s.chars() {
        let t = c.to_string();
        app.key_pressed(&Key::Character(t.as_str().into()), Some(&t), ModifiersState::empty());
    }
    frames(app, 1);
}

/// Tab until the focus is on the node `pred` accepts; at most 30 presses.
fn tab_to(app: &mut App, what: &str, pred: impl Fn(&T, NodeId) -> bool) {
    for _ in 0..30 {
        let t = T::of(app);
        if pred(&t, t.up.focus) {
            return;
        }
        press_key(app, NamedKey::Tab);
    }
    let t = T::of(app);
    panic!("Tab reaches {what}:\n{}", t.dump());
}

fn tab_to_field(app: &mut App, name: &str) {
    tab_to(app, &format!("the field « {name} »"), |t, id| is_field(t.role(id)) && t.spoken(id) == name);
}

fn open_form(app: &mut App) {
    app.key_pressed(&Key::Character("e".into()), Some("e"), ModifiersState::empty());
    frames(app, 2);
    assert!(app.mail_account_form_open(), "`e` on the canvas opens the account form while mail is on");
}

/// The form open, its adding view shown.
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

/// Adds an account through the form, as she does, and waits until the configuration holds it.
pub(super) fn add_account(app: &mut App, address: &str, server: &str, choice: &str) {
    let before = accounts(app).len();
    open_adding(app);
    fill(app, address, server, SECRET);
    click_radio(app, choice);
    click_button(app, ADD);
    assert!(
        until(app, 15, |a| accounts(a).len() > before),
        "setup: « {ADD} » adds the account {address}:\n{}",
        T::of(app).dump()
    );
    frames(app, 3);
}

pub(super) fn close_form(app: &mut App) {
    press_key(app, NamedKey::Escape);
    frames(app, 2);
    assert!(!app.mail_account_form_open(), "setup: Escape closes the form");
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
            if new.live() != Live::Off
                && (new.live() != old.live() || old_was_filtered_out || new_name != adapter_name(old))
            {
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
    cm26_e_opens_a_dialog_named_email_accounts_that_says_its_keys,
    cm26_adding_shows_three_fields_the_port_written_and_two_choices_neither_chosen,
    cm26_add_with_no_choice_adds_nothing_and_says_why_once,
    cm26_a_consent_exists_after_add_and_none_before,
    cm26_on_all_my_devices_keeps_the_password_in_the_vault_and_the_line_says_so,
    cm26_two_accounts_and_add_an_account_is_no_longer_shown,
    cm26_a_fetch_writes_no_consent_in_this_session_or_the_next,
    cm26_an_unknown_provider_is_said_before_adding,
    cm26_a_server_on_her_own_network_is_said_not_reached,
    cm26_the_password_field_exposes_only_its_length,
    cm26_a_password_removed_elsewhere_asks_again_and_a_fetch_asks_nothing_of_the_server,
    cm26_change_and_enter_password_show_the_field_and_the_choices_the_current_one_chosen,
    cm26_deleting_asks_first_in_a_dialog_on_top_alone_with_the_focus_on_cancel,
    cm26_deleting_an_account_kept_on_all_devices_says_so_and_delete_removes_it,
    cm26_a_new_authority_is_a_dialog_with_the_focus_on_refuse_and_escape_refuses,
    cm26_a_new_authority_is_refused_by_its_focused_button_and_trusted_by_the_other,
    cm26_nothing_is_fetched_while_a_new_authority_waits_for_her,
    cm26_tab_and_shift_tab_move_through_fields_choices_and_buttons_and_stay_inside,
    cm26_the_arrows_move_between_the_choices_and_space_chooses,
    cm26_enter_presses_the_focused_button_and_in_a_field_presses_add,
    cm26_escape_closes_the_form_keeping_nothing_typed,
    cm26_each_button_takes_a_screen_readers_focus_and_click,
);

mod scenarios {
    use super::*;

    /// CM26: « It opens by `e` on the canvas […] only while mail is switched on »; « the form is a
    /// dialog named « Email accounts » »; « the title « Email accounts » »; « « Add an account » is
    /// shown while she has fewer than two »; « A line of the form says its keys (SQ4) ».
    pub(super) fn cm26_e_opens_a_dialog_named_email_accounts_that_says_its_keys() {
        let (mut app, _) = unlocked_with_mail("l4c-open");
        open_form(&mut app);
        let (t, f) = form_of(&mut app);
        assert!(t.says(f, TITLE), "the form's title is « {TITLE} »:\n{}", t.dump());
        assert!(t.button(f, ADD_AN_ACCOUNT).is_some(), "no account yet: « {ADD_AN_ACCOUNT} » is shown:\n{}", t.dump());
        assert!(t.under(f).contains(&t.up.focus), "the focus is inside the form:\n{}", t.dump());
        let strings = t.strings(f);
        assert!(
            strings.iter().any(|s| s.contains("Tab") && s.contains("Esc")),
            "a line of the form says its keys (Tab, Escape):\n{}",
            t.dump()
        );
        done(app);
    }

    /// CM26: « Adding an account shows three fields, « Address », « Mail server » and « Password »,
    /// with the port, 993, written beside the server and not asked […], and the password's two
    /// choices (CM21) as two radio buttons in a group named « Where the password is kept » […].
    /// Neither is chosen when the form opens »; the sentence under « Add » is a status region.
    pub(super) fn cm26_adding_shows_three_fields_the_port_written_and_two_choices_neither_chosen() {
        let (mut app, _) = unlocked_with_mail("l4c-adding");
        open_adding(&mut app);
        let (t, f) = form_of(&mut app);
        let names: Vec<String> = t.fields(f).iter().map(|id| t.spoken(*id)).collect();
        assert_eq!(names, vec![ADDRESS.to_string(), SERVER.into(), PASSWORD.into()], "three fields, named as drawn, in order:\n{}", t.dump());
        assert!(t.says(f, PORT), "the port, 993, is written:\n{}", t.dump());
        let group = t
            .under(f)
            .into_iter()
            .find(|id| t.role(*id) == AkRole::RadioGroup)
            .unwrap_or_else(|| panic!("the choices are in a radio group:\n{}", t.dump()));
        assert_eq!(t.spoken(group), GROUP, "the group is named as drawn");
        let in_group: Vec<String> = t.radios(group).iter().map(|id| t.spoken(*id)).collect();
        assert_eq!(in_group, vec![ON_DEVICE.to_string(), ON_ALL.into()], "two radio buttons inside the group, named as drawn");
        for id in t.radios(group) {
            assert!(!t.checked(id), "neither is chosen when the form opens: « {} »\n{}", t.spoken(id), t.dump());
        }
        assert!(t.button(f, ADD).is_some(), "the button « {ADD} »:\n{}", t.dump());
        let status = t
            .under(f)
            .into_iter()
            .find(|id| t.spoken(*id).contains(CHOOSE))
            .unwrap_or_else(|| panic!("« {ADD} » says « {CHOOSE} » until a choice is made:\n{}", t.dump()));
        assert_eq!(t.role(status), AkRole::Status, "the sentence under « {ADD} » is a status region");
        assert!(
            t.node(status).and_then(|n| n.live()).is_some_and(|l| l != Live::Off),
            "the status region has a live setting, so it is read:\n{}",
            t.dump()
        );
        done(app);
    }

    /// CM26: « « Add » says « Choose where the password is kept » until one is chosen, and adds
    /// nothing »; its tests: « « Add » with no choice adds nothing and says why »; the status region
    /// is « read once when they change ».
    pub(super) fn cm26_add_with_no_choice_adds_nothing_and_says_why_once() {
        let (mut app, _) = unlocked_with_mail("l4c-no-choice");
        open_form(&mut app);
        let mut ear = Ear::on(&mut app);
        click_button(&mut app, ADD_AN_ACCOUNT);
        for _ in 0..3 {
            ear.frame(&mut app);
        }
        fill(&mut app, ADA, ADA_SERVER, SECRET);
        for _ in 0..2 {
            click_button(&mut app, ADD);
            for _ in 0..5 {
                ear.frame(&mut app);
            }
        }
        std::thread::sleep(Duration::from_millis(300));
        frames(&mut app, 3);
        assert!(accounts(&app).is_empty(), "« {ADD} » with no choice adds no account");
        assert!(account_consents(&app).is_empty(), "« {ADD} » with no choice writes no consent");
        assert!(vault_passwords(&app).is_empty(), "« {ADD} » with no choice keeps no password");
        let (t, f) = form_of(&mut app);
        assert!(t.says(f, CHOOSE), "it says why:\n{}", t.dump());
        assert_eq!(ear.heard(CHOOSE), 1, "the sentence is read once, unchanged by the presses: {:#?}", ear.said);
        click_radio(&mut app, ON_DEVICE);
        let (t, f) = form_of(&mut app);
        assert!(!t.says(f, CHOOSE), "once a choice is made, « {ADD} » no longer says « {CHOOSE} »:\n{}", t.dump());
        done(app);
    }

    /// CM26: « Adding is her consent (LG2): the account's consent is written when she presses
    /// « Add », and only then »; its tests: « a consent exists after « Add » and none before ». And
    /// the line it shows: address, server, where the password is kept, two buttons; the port is
    /// 993 (LG4). CM21: the per-device choice keeps nothing in the vault.
    pub(super) fn cm26_a_consent_exists_after_add_and_none_before() {
        let (mut app, _) = unlocked_with_mail("l4c-consent");
        open_adding(&mut app);
        fill(&mut app, ADA, ADA_SERVER, SECRET);
        click_radio(&mut app, ON_DEVICE);
        std::thread::sleep(Duration::from_millis(200));
        frames(&mut app, 3);
        assert!(account_consents(&app).is_empty(), "before « {ADD} »: no consent, though every field is filled and chosen");
        assert!(accounts(&app).is_empty(), "before « {ADD} »: no account");
        click_button(&mut app, ADD);
        assert!(until(&mut app, 15, |a| !accounts(a).is_empty()), "« {ADD} » adds the account");
        frames(&mut app, 3);
        assert_eq!(
            account_consents(&app),
            vec![(ADA_SERVER.to_string(), 993)],
            "after « {ADD} »: one consent, for the account's server on port 993"
        );
        let a = accounts(&app);
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].password, PasswordChoice::PerDevice, "her choice is the account's (CM21)");
        assert!(vault_passwords(&app).is_empty(), "a password on this device only is not a record of the vault (CM21)");
        let (t, f) = form_of(&mut app);
        for fact in [ADA, ADA_SERVER, LINE_DEVICE] {
            assert!(t.says(f, fact), "the account's line says « {fact} »:\n{}", t.dump());
        }
        for b in [CHANGE, DELETE_HERE, ADD_AN_ACCOUNT] {
            assert!(t.button(f, b).is_some(), "the button « {b} »:\n{}", t.dump());
        }
        done(app);
    }

    /// CM21, CM26: « On all my devices » keeps one password account-wide, a record of the vault,
    /// and the line says « Password on all your devices ».
    pub(super) fn cm26_on_all_my_devices_keeps_the_password_in_the_vault_and_the_line_says_so() {
        let (mut app, _) = unlocked_with_mail("l4c-all");
        add_account(&mut app, ADA, ADA_SERVER, ON_ALL);
        assert_eq!(accounts(&app)[0].password, PasswordChoice::AccountWide, "her choice is the account's (CM21)");
        assert!(
            until(&mut app, 10, |a| vault_passwords(a).len() == 1),
            "the account-wide password is one live record of the persona's vault: {:?}",
            vault_passwords(&app)
        );
        let (t, f) = form_of(&mut app);
        assert!(t.says(f, LINE_ALL), "the line says « {LINE_ALL} »:\n{}", t.dump());
        assert!(!t.says(f, LINE_DEVICE), "and not « {LINE_DEVICE} »:\n{}", t.dump());
        done(app);
    }

    /// CM20, CM26: two accounts, one line each, and « Add an account » « is shown while she has
    /// fewer than two ».
    pub(super) fn cm26_two_accounts_and_add_an_account_is_no_longer_shown() {
        let (mut app, _) = unlocked_with_mail("l4c-two");
        add_account(&mut app, ADA, ADA_SERVER, ON_DEVICE);
        let (t, f) = form_of(&mut app);
        assert!(t.button(f, ADD_AN_ACCOUNT).is_some(), "one account: « {ADD_AN_ACCOUNT} » is still shown:\n{}", t.dump());
        add_account(&mut app, BERT, BERT_SERVER, ON_ALL);
        let (t, f) = form_of(&mut app);
        assert!(t.button(f, ADD_AN_ACCOUNT).is_none(), "two accounts: « {ADD_AN_ACCOUNT} » is not shown:\n{}", t.dump());
        for fact in [ADA, ADA_SERVER, LINE_DEVICE, BERT, BERT_SERVER, LINE_ALL] {
            assert!(t.says(f, fact), "the lines say « {fact} »:\n{}", t.dump());
        }
        let deletes = t.buttons(f).iter().filter(|b| *b == DELETE_HERE).count();
        assert_eq!(deletes, 2, "each line has its « {DELETE_HERE} »:\n{}", t.dump());
        assert_eq!(account_consents(&app).len(), 2, "one consent per account added");
        done(app);
    }

    /// CM26: « Nothing else writes a consent, a fetch included »; its tests: « a fetch writes none ».
    /// In the session of the « Add », and in the next one (the host installed again, as after a new
    /// login), where the account and its consent are read back.
    pub(super) fn cm26_a_fetch_writes_no_consent_in_this_session_or_the_next() {
        let (mut app, asked) = unlocked_with_mail("l4c-fetch");
        add_account(&mut app, ADA, ADA_SERVER, ON_DEVICE);
        close_form(&mut app);
        assert_eq!(account_consents(&app).len(), 1, "precondition: the « {ADD} » wrote one consent");
        assert_eq!(asked.count(ADA_SERVER), 0, "precondition: adding asked nothing of the server: {:?}", asked.names());

        app.fetch_mail();
        assert!(
            until(&mut app, 15, |_| asked.count(ADA_SERVER) >= 1),
            "the fetch passed the gate's consent check and asked for the server: {:?}",
            asked.names()
        );
        frames(&mut app, 5);
        assert_eq!(account_consents(&app).len(), 1, "a fetch writes no consent");

        // The next session.
        app.install_mail_host();
        frames(&mut app, 3);
        assert_eq!(accounts(&app).len(), 1, "the account is kept for the next session (CM20)");
        assert_eq!(account_consents(&app).len(), 1, "and its consent (LG6)");
        let before = asked.count(ADA_SERVER);
        app.fetch_mail();
        assert!(
            until(&mut app, 15, |_| asked.count(ADA_SERVER) > before),
            "in the next session, the fetch finds the consent she gave and asks for the server: {:?}",
            asked.names()
        );
        frames(&mut app, 5);
        assert_eq!(account_consents(&app).len(), 1, "a fetch in the next session writes no consent either");
        done(app);
    }

    /// CM26 (CM24): « for a server whose provider's identifier is not known, « Sovereign does not
    /// know how {server} checks senders, so all its mail will be in « Not recognized ». » », before
    /// she adds.
    pub(super) fn cm26_an_unknown_provider_is_said_before_adding() {
        let (mut app, _) = unlocked_with_mail("l4c-unknown");
        open_adding(&mut app);
        tab_to_field(&mut app, SERVER);
        type_text(&mut app, ADA_SERVER);
        frames(&mut app, 2);
        let (t, f) = form_of(&mut app);
        assert!(t.says(f, &unknown_provider(ADA_SERVER)), "the sentence, whole, before she adds:\n{}", t.dump());
        assert!(accounts(&app).is_empty() && account_consents(&app).is_empty(), "nothing is added by typing");
        done(app);
    }

    /// CM26 (LG5): « for a server on her own network », « Sovereign does not reach mail servers there ». A
    /// private address says it; a public name does not.
    pub(super) fn cm26_a_server_on_her_own_network_is_said_not_reached() {
        let (mut app, _) = unlocked_with_mail("l4c-own-network");
        open_adding(&mut app);
        tab_to_field(&mut app, SERVER);
        type_text(&mut app, ADA_SERVER);
        frames(&mut app, 2);
        let (t, f) = form_of(&mut app);
        assert!(
            !t.strings(f).iter().any(|s| s.to_lowercase().contains(NOT_REACHED)),
            "the control: a public name is not said « {NOT_REACHED} »:\n{}",
            t.dump()
        );
        close_form(&mut app);
        open_adding(&mut app);
        tab_to_field(&mut app, SERVER);
        type_text(&mut app, "192.168.1.20");
        frames(&mut app, 2);
        let (t, f) = form_of(&mut app);
        assert!(
            t.strings(f).iter().any(|s| s.to_lowercase().contains(NOT_REACHED)),
            "a server on her own network is said « {NOT_REACHED} » before she adds:\n{}",
            t.dump()
        );
        done(app);
    }

    /// CM26: « the password field exposes only its number of characters, as the login's does ».
    pub(super) fn cm26_the_password_field_exposes_only_its_length() {
        let (mut app, _) = unlocked_with_mail("l4c-length");
        open_adding(&mut app);
        tab_to_field(&mut app, PASSWORD);
        type_text(&mut app, SECRET);
        let (t, f) = form_of(&mut app);
        let id = t.field(f, PASSWORD).unwrap();
        assert_eq!(
            t.node(id).and_then(|n| n.value()),
            Some(format!("{} characters", SECRET.chars().count()).as_str()),
            "the password field's value is its length only"
        );
        let all: Vec<String> = t.reachable().iter().flat_map(|id| t.strings(*id)).collect();
        assert!(!all.iter().any(|s| s.contains(SECRET)), "the password is nowhere in the tree:\n{}", t.dump());
        done(app);
    }

    /// CM26 (CM22): « A password removed elsewhere: the account's line says « The password is no
    /// longer kept here. Enter it again to fetch this account's mail. », with the button « Enter
    /// password ». A fetch of that account does not run in silence: it shows the same sentence once,
    /// as a notice that does not take the focus (CM19's kind), and nothing is asked of the server. »
    pub(super) fn cm26_a_password_removed_elsewhere_asks_again_and_a_fetch_asks_nothing_of_the_server() {
        let (mut app, asked) = unlocked_with_mail("l4c-removed");
        add_account(&mut app, ADA, ADA_SERVER, ON_ALL);
        close_form(&mut app);
        assert!(until(&mut app, 10, |a| vault_passwords(a).len() == 1), "precondition: the password is in the vault");
        // Removed on another device: device sync brings the record emptied, then deleted.
        let id = vault_passwords(&app).remove(0);
        let db = app.db.clone().unwrap();
        app.rt.block_on(async {
            db.update_pii_record_value(&id, "", "").await.unwrap();
            db.soft_delete_pii_record(&id).await.unwrap();
        });
        frames(&mut app, 3);

        open_form(&mut app);
        let (t, f) = form_of(&mut app);
        assert!(t.says(f, REMOVED), "the account's line says the sentence, whole:\n{}", t.dump());
        assert!(t.button(f, ENTER_PASSWORD).is_some(), "with the button « {ENTER_PASSWORD} »:\n{}", t.dump());
        close_form(&mut app);

        let mut ear = Ear::on(&mut app);
        for _ in 0..3 {
            ear.frame(&mut app);
        }
        let focus_before = T::of(&mut app).up.focus;
        app.fetch_mail();
        let end = Instant::now() + Duration::from_secs(3);
        while Instant::now() < end {
            ear.frame(&mut app);
            std::thread::sleep(Duration::from_millis(15));
        }
        let t = T::of(&mut app);
        let notice = t
            .reachable()
            .into_iter()
            .find(|id| t.spoken(*id).contains(REMOVED))
            .unwrap_or_else(|| panic!("the fetch shows the sentence as a notice:\n{}", t.dump()));
        assert!(
            t.node(notice).and_then(|n| n.live()).is_some_and(|l| l != Live::Off),
            "the notice is a live region, so it is said:\n{}",
            t.dump()
        );
        assert_eq!(ear.heard(REMOVED), 1, "the sentence is said once: {:#?}", ear.said);
        assert_eq!(t.up.focus, focus_before, "the notice does not take the focus");
        assert_ne!(t.up.focus, notice, "the notice does not hold the focus");
        assert_eq!(asked.count(ADA_SERVER), 0, "nothing is asked of the server: {:?}", asked.names());
        assert_eq!(account_consents(&app).len(), 1, "and no consent is written");
        done(app);
    }

    /// CM26: « « Change password » and « Enter password » show the password field and the two
    /// choices for that account, the current choice chosen ».
    pub(super) fn cm26_change_and_enter_password_show_the_field_and_the_choices_the_current_one_chosen() {
        let (mut app, _) = unlocked_with_mail("l4c-change");
        add_account(&mut app, ADA, ADA_SERVER, ON_DEVICE);
        click_button(&mut app, CHANGE);
        let (t, f) = form_of(&mut app);
        assert!(t.field(f, PASSWORD).is_some(), "« {CHANGE} » shows the password field:\n{}", t.dump());
        let (dev, all) = (t.radio(f, ON_DEVICE), t.radio(f, ON_ALL));
        let (dev, all) = (dev.unwrap_or_else(|| panic!("the two choices:\n{}", t.dump())), all.unwrap());
        assert!(t.checked(dev) && !t.checked(all), "the current choice, on this device, is the one chosen:\n{}", t.dump());
        close_form(&mut app);

        // Another account, its password kept on all her devices, then removed elsewhere.
        add_account(&mut app, BERT, BERT_SERVER, ON_ALL);
        close_form(&mut app);
        assert!(until(&mut app, 10, |a| vault_passwords(a).len() == 1), "precondition: the password is in the vault");
        let id = vault_passwords(&app).remove(0);
        let db = app.db.clone().unwrap();
        app.rt.block_on(async {
            db.update_pii_record_value(&id, "", "").await.unwrap();
            db.soft_delete_pii_record(&id).await.unwrap();
        });
        open_form(&mut app);
        click_button(&mut app, ENTER_PASSWORD);
        let (t, f) = form_of(&mut app);
        assert!(t.field(f, PASSWORD).is_some(), "« {ENTER_PASSWORD} » shows the password field:\n{}", t.dump());
        let (dev, all) = (t.radio(f, ON_DEVICE).unwrap(), t.radio(f, ON_ALL).unwrap());
        assert!(t.checked(all) && !t.checked(dev), "the current choice, on all her devices, is the one chosen:\n{}", t.dump());
        done(app);
    }

    /// CM26: « Deleting on this device asks first, in a dialog of the kind of SQ1 […]. Its buttons
    /// are « Cancel » and « Delete »; the focus starts on « Cancel ». »; « The two dialogs are in the
    /// tree as SQ1 asks, and on top, alone (SQ2) »; SQ4's Tab stays inside. A per-device password:
    /// no sentence on every device. « Cancel » deletes nothing.
    pub(super) fn cm26_deleting_asks_first_in_a_dialog_on_top_alone_with_the_focus_on_cancel() {
        let (mut app, _) = unlocked_with_mail("l4c-delete-ask");
        add_account(&mut app, ADA, ADA_SERVER, ON_DEVICE);
        click_button(&mut app, DELETE_HERE);
        let t = T::of(&mut app);
        assert!(t.form().is_none(), "the dialog is on top, alone: the form leaves the tree:\n{}", t.dump());
        let dialogs = t.dialogs();
        assert_eq!(dialogs.len(), 1, "one dialog in the tree: {dialogs:?}\n{}", t.dump());
        let d = dialogs[0].0;
        assert_eq!(t.buttons(d), vec![CANCEL.to_string(), DELETE.into()], "its buttons are « {CANCEL} » and « {DELETE} »");
        assert_eq!(t.spoken(t.up.focus), CANCEL, "the focus starts on « {CANCEL} »:\n{}", t.dump());
        assert!(!t.says(d, DELETE_EVERYWHERE), "a per-device password: no sentence on every device:\n{}", t.dump());
        press_key(&mut app, NamedKey::Tab);
        assert_eq!(T::of(&mut app).spoken(T::of(&mut app).up.focus), DELETE, "Tab moves to « {DELETE} »");
        press_key(&mut app, NamedKey::Tab);
        assert_eq!(T::of(&mut app).spoken(T::of(&mut app).up.focus), CANCEL, "and stays inside the dialog");
        click_button(&mut app, CANCEL);
        frames(&mut app, 3);
        assert_eq!(accounts(&app).len(), 1, "« {CANCEL} » deletes nothing");
        assert_eq!(account_consents(&app).len(), 1, "« {CANCEL} » deletes no consent");
        done(app);
    }

    /// CM26: « when the password is kept on all her devices, « Its password is removed from all
    /// your devices; the others will ask for it again. » »; its tests: « the deletion's sentence on
    /// every device present only for a password kept on all of them ». « Delete » removes the
    /// account on this device (CM22), its account-wide password everywhere, and its consent (LG6).
    pub(super) fn cm26_deleting_an_account_kept_on_all_devices_says_so_and_delete_removes_it() {
        let (mut app, _) = unlocked_with_mail("l4c-delete-all");
        add_account(&mut app, ADA, ADA_SERVER, ON_ALL);
        assert!(until(&mut app, 10, |a| vault_passwords(a).len() == 1), "precondition: the password is in the vault");
        click_button(&mut app, DELETE_HERE);
        let t = T::of(&mut app);
        let d = t.dialogs().first().map(|(id, _)| *id).unwrap_or_else(|| panic!("a dialog:\n{}", t.dump()));
        assert!(t.says(d, DELETE_EVERYWHERE), "the sentence on every device, whole:\n{}", t.dump());
        assert_eq!(t.spoken(t.up.focus), CANCEL, "the focus starts on « {CANCEL} »");
        click_button(&mut app, DELETE);
        assert!(until(&mut app, 15, |a| accounts(a).is_empty()), "« {DELETE} » removes the account on this device");
        assert!(until(&mut app, 10, |a| vault_passwords(a).is_empty()), "its account-wide password is removed: {:?}", vault_passwords(&app));
        assert!(account_consents(&app).is_empty(), "its consent is deleted with the account (LG6)");
        if app.mail_account_form_open() {
            let (t, f) = form_of(&mut app);
            assert!(!t.says(f, ADA), "its line is gone:\n{}", t.dump());
        }
        done(app);
    }

    fn question(server: &str) -> AuthorityQuestion {
        AuthorityQuestion::new(
            server.to_string(),
            "Zebra Test Root CA".to_string(),
            vec!["ISRG Root X1".to_string(), "ISRG Root X2".to_string()],
            vec![0x30, 0x03, 0x02, 0x01, 0x00],
        )
    }

    /// CM26 (LG4): « A new authority is a dialog of the kind of SQ1: the title « {server} presented
    /// another authority », the authority presented and the one expected, and the buttons « Refuse »
    /// and […]; the focus starts on « Refuse », and Escape refuses »; its tests: « the new
    /// authority's dialog refuses by Escape ». A refusal keeps no authority.
    pub(super) fn cm26_a_new_authority_is_a_dialog_with_the_focus_on_refuse_and_escape_refuses() {
        let (mut app, _) = unlocked_with_mail("l4c-authority-escape");
        add_account(&mut app, ADA, ADA_SERVER, ON_DEVICE);
        close_form(&mut app);
        app.mail_authority_question(question(ADA_SERVER));
        frames(&mut app, 2);
        let t = T::of(&mut app);
        let d = t
            .dialog_named(&authority_title(ADA_SERVER))
            .unwrap_or_else(|| panic!("a dialog named « {} »:\n{}", authority_title(ADA_SERVER), t.dump()));
        assert_eq!(t.dialogs().len(), 1, "on top, alone:\n{}", t.dump());
        assert!(t.says(d, "Zebra Test Root CA"), "the authority presented:\n{}", t.dump());
        assert!(t.says(d, "ISRG Root X1"), "the one expected:\n{}", t.dump());
        assert_eq!(t.buttons(d).len(), 2, "two buttons:\n{}", t.dump());
        assert!(t.button(d, REFUSE).is_some(), "« {REFUSE} »:\n{}", t.dump());
        assert_eq!(t.spoken(t.up.focus), REFUSE, "the focus starts on « {REFUSE} »:\n{}", t.dump());
        press_key(&mut app, NamedKey::Escape);
        frames(&mut app, 3);
        let t = T::of(&mut app);
        assert!(t.dialog_named(&authority_title(ADA_SERVER)).is_none(), "Escape answers it:\n{}", t.dump());
        assert!(authority_consents(&app).is_empty(), "Escape refuses: no authority is kept");
        done(app);
    }

    /// CM26: its tests: « the new authority's dialog refuses […] by its focused button »; the other
    /// button keeps the authority presented for that server, a consent under her persona (LG4, LG6).
    pub(super) fn cm26_a_new_authority_is_refused_by_its_focused_button_and_trusted_by_the_other() {
        let (mut app, _) = unlocked_with_mail("l4c-authority-buttons");
        add_account(&mut app, ADA, ADA_SERVER, ON_DEVICE);
        close_form(&mut app);
        app.mail_authority_question(question(ADA_SERVER));
        frames(&mut app, 2);
        press_key(&mut app, NamedKey::Enter);
        frames(&mut app, 3);
        let t = T::of(&mut app);
        assert!(t.dialog_named(&authority_title(ADA_SERVER)).is_none(), "Enter presses the focused button:\n{}", t.dump());
        assert!(authority_consents(&app).is_empty(), "the focused button refuses: no authority is kept");

        app.mail_authority_question(question(ADA_SERVER));
        frames(&mut app, 2);
        let t = T::of(&mut app);
        let d = t.dialog_named(&authority_title(ADA_SERVER)).unwrap_or_else(|| panic!("asked again:\n{}", t.dump()));
        let other = t
            .under(d)
            .into_iter()
            .find(|id| is_button(t.role(*id)) && t.spoken(*id) != REFUSE)
            .unwrap_or_else(|| panic!("the button that trusts:\n{}", t.dump()));
        act(&mut app, other, Action::Click);
        frames(&mut app, 3);
        assert!(
            until(&mut app, 5, |a| authority_consents(a).iter().any(|h| h.eq_ignore_ascii_case(ADA_SERVER))),
            "trusting keeps the authority for that server: {:?}",
            authority_consents(&app)
        );
        done(app);
    }

    /// CM26 (LG4): « Nothing is fetched until she answers. »
    pub(super) fn cm26_nothing_is_fetched_while_a_new_authority_waits_for_her() {
        let (mut app, asked) = unlocked_with_mail("l4c-authority-waits");
        add_account(&mut app, ADA, ADA_SERVER, ON_DEVICE);
        close_form(&mut app);
        app.mail_authority_question(question(ADA_SERVER));
        frames(&mut app, 2);
        assert!(T::of(&mut app).dialog_named(&authority_title(ADA_SERVER)).is_some(), "precondition: the question is shown");
        app.fetch_mail();
        let end = Instant::now() + Duration::from_secs(2);
        while Instant::now() < end {
            frames(&mut app, 1);
            std::thread::sleep(Duration::from_millis(15));
        }
        assert_eq!(asked.count(ADA_SERVER), 0, "nothing is asked of that server until she answers: {:?}", asked.names());
        done(app);
    }

    /// CM26: « Tab and Shift+Tab move through the fields, the choices and the buttons, and stay
    /// inside the form ».
    pub(super) fn cm26_tab_and_shift_tab_move_through_fields_choices_and_buttons_and_stay_inside() {
        let (mut app, _) = unlocked_with_mail("l4c-tab");
        open_adding(&mut app);
        let (t, f) = form_of(&mut app);
        let inside = t.under(f);
        let start = t.up.focus;
        let mut forward = vec![start];
        for _ in 0..30 {
            press_key(&mut app, NamedKey::Tab);
            let t = T::of(&mut app);
            assert!(t.form() == Some(f) && inside.contains(&t.up.focus), "Tab stays inside the form:\n{}", t.dump());
            if t.up.focus == start {
                break;
            }
            forward.push(t.up.focus);
        }
        assert_eq!(T::of(&mut app).up.focus, start, "Tab comes back where it started: {forward:?}");
        let t = T::of(&mut app);
        let names: Vec<(AkRole, String)> = forward.iter().map(|id| (t.role(*id), t.spoken(*id))).collect();
        for field in [ADDRESS, SERVER, PASSWORD] {
            assert!(names.iter().any(|(r, n)| is_field(*r) && n == field), "Tab reaches the field « {field} »: {names:?}");
        }
        assert!(names.iter().any(|(r, _)| *r == AkRole::RadioButton), "Tab reaches the choices: {names:?}");
        assert!(names.iter().any(|(r, n)| is_button(*r) && n == ADD), "Tab reaches « {ADD} »: {names:?}");

        let mut backward = vec![start];
        for _ in 0..forward.len() - 1 {
            shift_tab(&mut app);
            let t = T::of(&mut app);
            assert!(inside.contains(&t.up.focus), "Shift+Tab stays inside the form:\n{}", t.dump());
            backward.push(t.up.focus);
        }
        let mut expected = vec![start];
        expected.extend(forward[1..].iter().rev());
        assert_eq!(backward, expected, "Shift+Tab goes back through the same stops");
        done(app);
    }

    /// CM26: « the arrow keys move between the two choices and Space chooses ».
    pub(super) fn cm26_the_arrows_move_between_the_choices_and_space_chooses() {
        let (mut app, _) = unlocked_with_mail("l4c-arrows");
        open_adding(&mut app);
        tab_to(&mut app, "a choice", |t, id| t.role(id) == AkRole::RadioButton);
        let t = T::of(&mut app);
        let first = t.up.focus;
        let first_name = t.spoken(first);
        press_key(&mut app, NamedKey::ArrowDown);
        let t = T::of(&mut app);
        let second = t.up.focus;
        assert!(second != first && t.role(second) == AkRole::RadioButton, "the arrow moves to the other choice:\n{}", t.dump());
        let second_name = t.spoken(second);
        assert_ne!(first_name, second_name);
        press_key(&mut app, NamedKey::Space);
        let (t, f) = form_of(&mut app);
        let (s, o) = (t.radio(f, &second_name).unwrap(), t.radio(f, &first_name).unwrap());
        assert!(t.checked(s), "Space chooses the focused choice:\n{}", t.dump());
        assert!(!t.checked(o), "and only it:\n{}", t.dump());
        press_key(&mut app, NamedKey::ArrowUp);
        let t = T::of(&mut app);
        assert_eq!(t.spoken(t.up.focus), first_name, "the arrow moves back:\n{}", t.dump());
        done(app);
    }

    /// CM26: « Enter presses the focused button, and in a field presses « Add » ».
    pub(super) fn cm26_enter_presses_the_focused_button_and_in_a_field_presses_add() {
        let (mut app, _) = unlocked_with_mail("l4c-enter");
        open_form(&mut app);
        tab_to(&mut app, &format!("« {ADD_AN_ACCOUNT} »"), |t, id| is_button(t.role(id)) && t.spoken(id) == ADD_AN_ACCOUNT);
        press_key(&mut app, NamedKey::Enter);
        let (t, f) = form_of(&mut app);
        assert!(t.field(f, ADDRESS).is_some(), "Enter on « {ADD_AN_ACCOUNT} » presses it:\n{}", t.dump());
        fill(&mut app, ADA, ADA_SERVER, SECRET);
        click_radio(&mut app, ON_DEVICE);
        tab_to_field(&mut app, SERVER);
        press_key(&mut app, NamedKey::Enter);
        assert!(until(&mut app, 15, |a| accounts(a).len() == 1), "Enter in a field presses « {ADD} »: the account is added");
        assert_eq!(account_consents(&app).len(), 1, "with its consent");
        done(app);
    }

    /// CM26: « Escape closes the form, keeping nothing typed ».
    pub(super) fn cm26_escape_closes_the_form_keeping_nothing_typed() {
        let (mut app, _) = unlocked_with_mail("l4c-escape");
        open_adding(&mut app);
        fill(&mut app, ADA, ADA_SERVER, SECRET);
        click_radio(&mut app, ON_ALL);
        press_key(&mut app, NamedKey::Escape);
        frames(&mut app, 2);
        assert!(!app.mail_account_form_open(), "Escape closes the form");
        assert!(accounts(&app).is_empty() && account_consents(&app).is_empty(), "Escape adds nothing");
        open_adding(&mut app);
        let (t, f) = form_of(&mut app);
        for name in [ADDRESS, SERVER] {
            let id = t.field(f, name).unwrap();
            let v = t.node(id).and_then(|n| n.value()).unwrap_or("");
            assert!(v.is_empty(), "nothing typed is kept: « {name} » holds {v:?}");
        }
        let id = t.field(f, PASSWORD).unwrap();
        let v = t.node(id).and_then(|n| n.value()).unwrap_or("");
        assert!(v.is_empty() || v == "0 characters", "nothing typed is kept: the password holds {v:?}");
        for r in t.radios(f) {
            assert!(!t.checked(r), "nothing chosen is kept:\n{}", t.dump());
        }
        done(app);
    }

    /// CM26: « each button is named as drawn and takes a screen reader's Click and Focus ».
    pub(super) fn cm26_each_button_takes_a_screen_readers_focus_and_click() {
        let (mut app, _) = unlocked_with_mail("l4c-sr");
        add_account(&mut app, ADA, ADA_SERVER, ON_DEVICE);
        let (t, f) = form_of(&mut app);
        for name in [ADD_AN_ACCOUNT, CHANGE, DELETE_HERE] {
            let id = t.button(f, name).unwrap_or_else(|| panic!("« {name} »:\n{}", t.dump()));
            let n = t.node(id).unwrap();
            assert!(n.supports_action(Action::Click) && n.supports_action(Action::Focus), "« {name} » takes Click and Focus");
        }
        let id = t.button(f, ADD_AN_ACCOUNT).unwrap();
        act(&mut app, id, Action::Focus);
        let t = T::of(&mut app);
        assert_eq!(t.up.focus, id, "a screen reader's Focus puts the focus on « {ADD_AN_ACCOUNT} »:\n{}", t.dump());
        act(&mut app, id, Action::Click);
        let (t, f) = form_of(&mut app);
        assert!(t.field(f, ADDRESS).is_some(), "a screen reader's Click presses it:\n{}", t.dump());
        let add = t.button(f, ADD).unwrap();
        let n = t.node(add).unwrap();
        assert!(n.supports_action(Action::Click) && n.supports_action(Action::Focus), "« {ADD} » takes Click and Focus");
        for r in t.radios(f) {
            assert!(t.node(r).unwrap().supports_action(Action::Click), "a choice takes a screen reader's Click");
        }
        done(app);
    }
}

// ======================================================================= read in the source

/// Every source file of the shell that is not a test.
fn shell_sources() -> String {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = String::new();
    let mut stack = vec![dir];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs")
                && !p.file_stem().is_some_and(|s| s.to_string_lossy().ends_with("_tests"))
            {
                out.push_str(&std::fs::read_to_string(&p).unwrap());
            }
        }
    }
    out
}

/// LG4, CM26: a fetch the gate refuses with a new authority shows her the dialog. Read in the
/// source: the shell names the refusal and calls `mail_authority_question` outside its own
/// definition. Its limits: it reads names, not that the code runs.
#[test]
fn cm26_a_fetch_refused_for_a_new_authority_shows_the_dialog_read_in_the_source() {
    let all = shell_sources();
    assert!(all.contains("NewAuthority"), "the shell names the gate's refusal for a new authority");
    let calls = all.matches("mail_authority_question(").count();
    let defs = all.matches("fn mail_authority_question(").count();
    assert_eq!(defs, 1, "one definition of `mail_authority_question`");
    assert!(calls > defs, "the shell calls `mail_authority_question` where a fetch is refused");
}
