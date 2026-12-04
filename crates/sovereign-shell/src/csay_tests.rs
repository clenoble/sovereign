//! Spec ch. 12, *What appears is said, and the keyboard's last gaps on the screens that exist*
//! (C-SAY, SY1 to SY8; spec v2.0.164, v0.0.14). Decided by the project owner (2026-11-25), from
//! her passes with Narrator on v0.0.13's release candidate; three of its cases by delegation
//! (2026-11-26). Written before the code, by another author than the contract's and the code's:
//! whoever implements it makes these pass **without editing this file**; a test that looks wrong
//! is reported on the channel, not worked around.
//!
//! **SY4 (the bounds) is not in this file.** The contract builds it last, as its own part, with
//! its tests one per screen; they come in a file of their own.
//!
//! **How these tests hear.** A screen reader on Windows learns that something appeared from
//! AccessKit's Windows adapter, which raises a live-region event. The tests replay the adapter's
//! rule on the shell's own tree updates:
//! - each frame is laid out (`build_scene`), then its tree is built (`build_a11y_tree`), as
//!   `render` does, and the update is passed to `accesskit_consumer::Tree`, the state the adapter
//!   keeps (`accesskit_consumer` 0.35.0, the version `accesskit_windows` 0.32.1 uses, as in
//!   `Cargo.lock`);
//! - the change handler below raises an event as `accesskit_windows` 0.32.1 `adapter.rs` does
//!   (l. 211-231 for an added node, l. 238-281 for an updated one), read there and not assumed:
//!   only for a node the common filter includes, that has a name and a live setting other than
//!   off; when it is added, when its name changes, when its live setting changes, or when it was
//!   filtered out and is no longer;
//! - a node's name is the adapter's (`node.rs` l. 398-406): its value for a `Label`, its label
//!   otherwise (`accesskit_consumer::Node::label`, which follows `labelled_by`).
//!
//! **Readings chosen** (the contract leaves them open; reported with the tests):
//! - « Announced once » is counted per appearance: the events whose name is the line's words,
//!   over the frames that follow the change (`SETTLE` frames). Any other event in those frames is
//!   reported with the dump, and a test that holds « only what appears » fails on it.
//! - « None takes the focus » (SY1): the update's focus is the same node before and after the
//!   line appears.
//! - The chat's lines are put in its window as its own code puts them (`ChatPanel::msgs` and
//!   `pending`), as `labels_spoken_tests` does; a « line of the system » is not a role the
//!   chat's messages have today (`panels::Role` is `User` or `Assistant`), so it is not tested
//!   apart.
//! - An error of the locked screens is set where the forms keep it (`AuthForm::error`, the
//!   wizard's `error`), except the setup's password step, whose error is made by Next itself
//!   (SY1's line on Next).
//! - The password's strength: the strength's words are copied from `onboarding::strength_label`,
//!   which is private, as other tests copy the titles; the score is `strength_score`'s.
//! - Search's pause: the results are read when typing has paused for longer than half a second
//!   (`PAUSE_PLUS`), and nothing is said about them before (`frames` at once after a key).
//! - SY2's « every node of role Alert or Status has a live setting » is walked over every screen
//!   these tests build; the pairing offer and the password window are not built here (their
//!   lines are in SY2's walk only when the shell's own tests open them).
//! - SY5's title « once »: in the window's branch (the dialog and its descendants), the nodes
//!   whose name is the title, or holds it, are counted: one.
//! - SY6: winit sends a modifier's press as a key (`Key::Named(Shift)` …) through
//!   `window_event`, which calls `App::key_pressed` with the modifiers held; its release is not
//!   passed on. So Shift, then F10, are two calls of `key_pressed` with Shift held.
//! - SY7's « drawn with the focus outline when focused » and « inert while the form is busy
//!   unlocking » are not tested here: the first is a drawing, the second needs a derivation in
//!   flight. They are left to the release's pass.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use accesskit::{Action, ActionRequest, Live, NodeId, Role as AkRole, Toggled, TreeId, TreeUpdate};
use accesskit_consumer::{common_filter, FilterResult, Node as CNode, Tree, TreeChangeHandler};
use sovereign_ai::docs_host::testing;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::{Document, Thread};
use sovereign_db::GraphDB;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::first_run_tests::{launch, profile, shut_runtime, CHILD_VAR, H, W};
use super::{App, WindowContent, WindowKind};
use crate::onboarding::{OnboardingWizard, WizAction, STEP_DURESS, STEP_PASSWORD, STEP_SAMPLE};
use crate::panels::{AuthForm, ChatMsg, Role as ChatRole, SHOW_KEY};

// ======================================================================= shared

/// Frames read after a change, for what it raises.
const SETTLE: usize = 3;
/// Longer than Search's half-second pause.
const PAUSE_PLUS: Duration = Duration::from_millis(750);

const WIZ_PASSWORD: &str = "Wz!Csay-Pass-1x";
const WIZ_DURESS: &str = "Dz!Csay-Pass-2y";
const LOGIN_SECRET: &str = "Login!Csay-77";
const JOIN_PASSWORD: &str = "Join!Csay-Pass3";
const JOIN_DURESS: &str = "Join!Csay-Duress4";

const PASSWORD_NEEDS: &str = "Password needs 12+ characters with upper, lower, digit and symbol.";
const PASSWORDS_DONT_MATCH: &str = "Passwords don't match.";
const DURESS_NEEDS: &str = "Duress password needs 12+ characters with upper, lower, digit and symbol.";
const FORGOT: &str = "Forgot your password? Recover with guardians";

/// `onboarding::strength_label`'s words, by score (copied: the function is private).
fn strength_word(score: u8) -> &'static str {
    match score {
        0 => "",
        1 => "Very weak",
        2 => "Weak",
        3 => "Fair",
        4 => "Strong",
        _ => "Very strong",
    }
}

fn ensure_test_data_dir() {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        if let Some(d) = std::env::var_os("SOVEREIGN_DATA_DIR") {
            return d.into();
        }
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let d = std::env::temp_dir().join(format!("sov-csay-tests-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::env::set_var("SOVEREIGN_DATA_DIR", &d);
        d
    });
}

fn done(mut app: App) {
    shut_runtime(&mut app);
    std::mem::forget(app);
}

fn module() -> &'static str {
    module_path!()
}

/// A profile that holds an account (an `auth.store` file), so that the locked shell keeps the
/// login form at its next frame instead of putting the setup back (`App::ensure_wizard`). Only
/// its presence is read before a login is tried.
fn account_profile() -> tempfile::TempDir {
    let p = profile();
    let crypto = p.path().join("crypto");
    std::fs::create_dir_all(&crypto).unwrap();
    std::fs::write(crypto.join("auth.store"), b"").unwrap();
    p
}

/// Runs `scenario` of `child_entry` in a child process, on a profile that holds an account.
fn on_the_login_form(scenario: &str) {
    let p = account_profile();
    launch(module(), scenario, p.path());
}

/// Next on the setup's step, as a screen reader's Click on the Next node.
fn next_by_screen_reader(app: &mut App) {
    let up = tree_now(app);
    let next = find(&up, AkRole::DefaultButton, "Next")
        .unwrap_or_else(|| panic!("precondition: Next is in the tree\n{}", dump(&up)));
    sr(app, Action::Click, next);
}

/// Next on the setup's step, as a click on where it is drawn.
fn next_by_mouse(app: &mut App) {
    tree_now(app);
    let wiz = app.wizard.as_ref().expect("the setup is shown");
    let mut at = None;
    'scan: for y in (0..H as i32).step_by(4) {
        for x in (0..W as i32).step_by(4) {
            if wiz.hit_test(vello::kurbo::Point::new(x as f64, y as f64), W, H) == WizAction::Next {
                at = Some((x as f64, y as f64));
                break 'scan;
            }
        }
    }
    let (x, y) = at.expect("precondition: Next is drawn");
    app.handle_click(x, y);
}

// ------------------------------------------------------------- hearing, by the adapter's rule

/// One live-region event, as the Windows adapter would raise it.
#[derive(Debug, Clone, PartialEq)]
struct Said {
    name: String,
    role: AkRole,
    live: Live,
}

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
    said: Vec<Said>,
}

impl TreeChangeHandler for Events {
    fn node_added(&mut self, node: &CNode) {
        if common_filter(node) != FilterResult::Include {
            return;
        }
        if let Some(name) = adapter_name(node) {
            if node.live() != Live::Off {
                self.said.push(Said { name, role: node.role(), live: node.live() });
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
                self.said.push(Said { name, role: new.role(), live: new.live() });
            }
        }
    }
    fn focus_moved(&mut self, _old: Option<&CNode>, _new: Option<&CNode>) {}
    fn node_removed(&mut self, _node: &CNode) {}
}

/// The adapter's side of the shell: its tree, fed each frame.
struct Ear {
    tree: Tree,
    last: TreeUpdate,
}

impl Ear {
    /// Starts hearing at the shell's current frame (what it raises is not counted).
    fn on(app: &mut App) -> Ear {
        app.build_scene(W, H);
        let up = app.build_a11y_tree();
        let tree = Tree::new(up.clone(), true);
        Ear { tree, last: up }
    }
    /// `n` frames, and what they raise.
    fn frames(&mut self, app: &mut App, n: usize) -> Vec<Said> {
        let mut out = Vec::new();
        for _ in 0..n {
            app.build_scene(W, H);
            let up = app.build_a11y_tree();
            let mut ev = Events::default();
            self.tree.update_and_process_changes(up.clone(), &mut ev);
            self.last = up;
            out.extend(ev.said);
        }
        out
    }
    fn settle(&mut self, app: &mut App) -> Vec<Said> {
        self.frames(app, SETTLE)
    }
    fn focus(&self) -> NodeId {
        self.last.focus
    }
    fn dump(&self) -> String {
        self.last
            .nodes
            .iter()
            .map(|(id, n)| {
                let spoken = crate::a11y_spoken::spoken_name(&self.last.nodes, *id);
                let focus = if *id == self.last.focus { "  <- focus" } else { "" };
                format!("{id:?} {:?} {spoken:?} live={:?}{focus}", n.role(), n.live())
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// The events naming exactly `name`.
fn naming<'a>(said: &'a [Said], name: &str) -> Vec<&'a Said> {
    said.iter().filter(|s| s.name == name).collect()
}

/// `said` holds `name` once, with `live`, and nothing else.
fn assert_once_only(said: &[Said], name: &str, live: Live, what: &str, ear: &Ear) {
    let hits = naming(said, name);
    assert_eq!(hits.len(), 1, "{what}: « {name} » announced once; heard {said:#?}\n{}", ear.dump());
    assert_eq!(hits[0].live, live, "{what}: « {name} » announced {live:?}; heard {said:#?}");
    let others: Vec<_> = said.iter().filter(|s| s.name != name).collect();
    assert!(others.is_empty(), "{what}: only « {name} » is announced; also heard {others:#?}\n{}", ear.dump());
}

fn assert_silent(said: &[Said], what: &str, ear: &Ear) {
    assert!(said.is_empty(), "{what}: nothing is announced; heard {said:#?}\n{}", ear.dump());
}

// ------------------------------------------------------------- the tree, read once

fn tree_now(app: &mut App) -> TreeUpdate {
    app.build_scene(W, H);
    app.build_a11y_tree()
}

fn spoken(up: &TreeUpdate, id: NodeId) -> String {
    crate::a11y_spoken::spoken_name(&up.nodes, id)
}

fn find(up: &TreeUpdate, role: AkRole, name: &str) -> Option<NodeId> {
    up.nodes.iter().find(|(id, n)| n.role() == role && spoken(up, *id) == name).map(|(id, _)| *id)
}

fn node(up: &TreeUpdate, id: NodeId) -> Option<&accesskit::Node> {
    up.nodes.iter().find(|(i, _)| *i == id).map(|(_, n)| n)
}

fn descendants(up: &TreeUpdate, root: NodeId) -> Vec<NodeId> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        if out.contains(&id) {
            continue;
        }
        out.push(id);
        if let Some(n) = node(up, id) {
            stack.extend(n.children().iter().copied());
        }
    }
    out
}

fn dump(up: &TreeUpdate) -> String {
    up.nodes
        .iter()
        .map(|(id, n)| format!("{id:?} {:?} {:?} live={:?}", n.role(), spoken(up, *id), n.live()))
        .collect::<Vec<_>>()
        .join("\n")
}

fn sr(app: &mut App, action: Action, id: NodeId) {
    app.a11y_action(ActionRequest { action, target_tree: TreeId::ROOT, target_node: id, data: None });
}

/// A key as `window_event` hands it to the shell.
fn press(app: &mut App, key: Key, text: Option<&str>, mods: ModifiersState) {
    app.key_pressed(&key, text, mods);
}

fn named(app: &mut App, k: NamedKey) {
    let text = match k {
        NamedKey::Space => Some(" "),
        NamedKey::Enter => Some("\r"),
        _ => None,
    };
    press(app, Key::Named(k), text, ModifiersState::empty());
}

fn type_text(app: &mut App, s: &str) {
    for c in s.chars() {
        let t = c.to_string();
        press(app, Key::Character(t.as_str().into()), Some(&t), ModifiersState::empty());
    }
}

// ------------------------------------------------------------- the screens

fn unlocked() -> App {
    ensure_test_data_dir();
    let mut app = App::new();
    app.test_view = Some((W, H));
    app.wizard = None;
    app.locked = false;
    app.windows.clear();
    app
}

/// An unlocked shell over a store with two lanes and `titles` in the first.
fn with_documents(tag: &str, titles: &[&str]) -> App {
    ensure_test_data_dir();
    let mut app = App::new();
    app.test_view = Some((W, H));
    let store: Arc<EncryptedGraphDB> = app.rt.block_on(testing::encrypted_memory_store(tag));
    let base = chrono::Utc::now() - chrono::Duration::hours(1);
    let mut threads = vec![];
    for (i, name) in ["Alpha", "Beta"].iter().enumerate() {
        let mut t = Thread::new((*name).to_string(), String::new());
        t.created_at = base + chrono::Duration::seconds(i as i64);
        threads.push(app.rt.block_on(store.create_thread(t)).unwrap().id_string().unwrap());
    }
    for title in titles {
        let d = Document::new((*title).to_string(), threads[0].clone(), true);
        app.rt.block_on(store.create_document(d)).unwrap();
    }
    app.account_key = Some(testing::account_key());
    app.db = Some(store.clone() as Arc<dyn GraphDB>);
    app.persona = Some(sovereign_core::auth::PersonaKind::Primary);
    app.install_document_service(store);
    if let Some(task) = app.migration_task.take() {
        let _ = app.rt.block_on(task);
    }
    app.wizard = None;
    app.locked = false;
    app.windows.clear();
    app.load_workspace_now();
    for _ in 0..3 {
        app.build_scene(W, H);
    }
    // The load converts the documents to the new format and says so in a notice; closed here,
    // as she closes it after reading it.
    app.notice = None;
    app.delete_notice = None;
    assert!(app.lane_labels.len() >= 2, "precondition: the two lanes have labels");
    app
}

fn wizard_at(step: usize, password: &str, confirm: &str) -> App {
    ensure_test_data_dir();
    let mut app = App::new();
    app.locked = true;
    app.test_view = Some((W, H));
    let mut w = OnboardingWizard::new("Designation-7".into(), false);
    w.nickname = "Ada".into();
    w.password = WIZ_PASSWORD.into();
    w.password_confirm = WIZ_PASSWORD.into();
    w.duress = WIZ_DURESS.into();
    w.duress_confirm = WIZ_DURESS.into();
    app.wizard = Some(w);
    while app.wizard.as_ref().unwrap().step < step {
        let from = app.wizard.as_ref().unwrap().step;
        app.handle_wiz_action(WizAction::Next);
        assert_eq!(app.wizard.as_ref().unwrap().step, from + 1, "setup: Next leaves step {from}");
    }
    let w = app.wizard.as_mut().unwrap();
    if step == STEP_PASSWORD {
        w.password = password.into();
        w.password_confirm = confirm.into();
    } else if step == STEP_DURESS {
        w.duress = password.into();
        w.duress_confirm = confirm.into();
    }
    w.error = None;
    app
}

fn login_screen(recovery: bool) -> App {
    ensure_test_data_dir();
    let mut app = App::new();
    app.locked = true;
    app.test_view = Some((W, H));
    app.wizard = None;
    let mut f = AuthForm::login();
    f.fields[0] = LOGIN_SECRET.into();
    app.auth_form = f;
    app.recovery_available = recovery;
    app
}

fn join_screen(recovery: bool) -> App {
    ensure_test_data_dir();
    let mut app = App::new();
    app.locked = true;
    app.test_view = Some((W, H));
    app.wizard = None;
    let mut f = AuthForm::join();
    f.fields[1] = "482913".into();
    f.fields[2] = JOIN_PASSWORD.into();
    f.fields[3] = JOIN_DURESS.into();
    app.auth_form = f;
    app.recovery_available = recovery;
    app
}

fn chat_mut(app: &mut App) -> &mut crate::panels::ChatPanel {
    match &mut app.windows.last_mut().expect("the chat is open").content {
        WindowContent::Chat(c) => c,
        _ => panic!("setup: the top window is the chat"),
    }
}

const USER_SAYS: &str = "What did I write about the garden?";
const ASSISTANT_SAYS: &str = "You wrote two notes about the garden last week.";
const ASSISTANT_REPLIES: &str = "The first one is called Spring planting.";

fn open_chat(app: &mut App) {
    app.focus_or_toggle(WindowKind::Chat);
    let c = chat_mut(app);
    c.msgs = vec![
        ChatMsg { role: ChatRole::User, text: USER_SAYS.into() },
        ChatMsg { role: ChatRole::Assistant, text: ASSISTANT_SAYS.into() },
    ];
    c.pending = false;
}

// ======================================================================= SY1

/// SY1, the trash's toast: announced once, polite, and the focus stays where it was.
#[test]
fn sy1_the_trash_toast_is_announced_once_polite_and_takes_no_focus() {
    let mut app = unlocked();
    let mut ear = Ear::on(&mut app);
    ear.settle(&mut app);
    let before = ear.focus();
    app.delete_notice = Some(crate::delete_notice::DeleteNotice::new("document:sy1toast".into(), Instant::now()));
    let text = app.delete_notice.as_ref().unwrap().text();
    let said = ear.settle(&mut app);
    assert_once_only(&said, &text, Live::Polite, "SY1, the trash's toast", &ear);
    assert_eq!(ear.focus(), before, "SY1: the toast takes no focus\n{}", ear.dump());
    done(app);
}

/// SY1, the chat: nothing when the window first shows its messages.
#[test]
fn sy1_the_chat_announces_nothing_when_it_first_shows_its_messages() {
    let mut app = unlocked();
    let mut ear = Ear::on(&mut app);
    ear.settle(&mut app);
    open_chat(&mut app);
    let said = ear.settle(&mut app);
    let about_messages: Vec<_> =
        said.iter().filter(|s| s.name.contains(ASSISTANT_SAYS) || s.name.contains(USER_SAYS)).collect();
    assert!(about_messages.is_empty(), "SY1: opening the chat announces none of its messages; heard {about_messages:#?}\n{}", ear.dump());
    done(app);
}

/// SY1, the chat: a new reply is announced once, « Assistant: » then its text, polite.
#[test]
fn sy1_a_new_reply_is_announced_once_with_assistant_before_its_text() {
    let mut app = unlocked();
    open_chat(&mut app);
    let mut ear = Ear::on(&mut app);
    ear.settle(&mut app);
    chat_mut(&mut app).msgs.push(ChatMsg { role: ChatRole::Assistant, text: ASSISTANT_REPLIES.into() });
    let said = ear.settle(&mut app);
    assert_once_only(&said, &format!("Assistant: {ASSISTANT_REPLIES}"), Live::Polite, "SY1, a new reply", &ear);
    done(app);
}

/// SY1, the chat: « Assistant is thinking » when a reply starts being awaited.
#[test]
fn sy1_assistant_is_thinking_is_announced_when_a_reply_is_awaited() {
    let mut app = unlocked();
    open_chat(&mut app);
    let mut ear = Ear::on(&mut app);
    ear.settle(&mut app);
    chat_mut(&mut app).pending = true;
    let said = ear.settle(&mut app);
    assert_once_only(&said, "Assistant is thinking", Live::Polite, "SY1, a reply awaited", &ear);
    done(app);
}

/// SY1, the chat: the person's own message is not announced again.
#[test]
fn sy1_the_persons_own_message_is_not_announced() {
    let mut app = unlocked();
    open_chat(&mut app);
    let mut ear = Ear::on(&mut app);
    ear.settle(&mut app);
    let mine = "And what about the orchard?";
    chat_mut(&mut app).msgs.push(ChatMsg { role: ChatRole::User, text: mine.into() });
    let said = ear.settle(&mut app);
    let hits: Vec<_> = said.iter().filter(|s| s.name.contains(mine)).collect();
    assert!(hits.is_empty(), "SY1: her own message is not announced; heard {hits:#?}\n{}", ear.dump());
    done(app);
}

/// SY1, the chat: nothing when its list is replaced.
#[test]
fn sy1_the_chat_announces_nothing_when_its_list_is_replaced() {
    let mut app = unlocked();
    open_chat(&mut app);
    let mut ear = Ear::on(&mut app);
    ear.settle(&mut app);
    chat_mut(&mut app).msgs = vec![
        ChatMsg { role: ChatRole::User, text: "An older question.".into() },
        ChatMsg { role: ChatRole::Assistant, text: "An older answer.".into() },
        ChatMsg { role: ChatRole::Assistant, text: "Another older answer.".into() },
    ];
    let said = ear.settle(&mut app);
    let hits: Vec<_> = said.iter().filter(|s| s.name.contains("older")).collect();
    assert!(hits.is_empty(), "SY1: a replaced list announces nothing; heard {hits:#?}\n{}", ear.dump());
    done(app);
}

/// SY1, an error of the locked screens: « Invalid password » on the login form, assertive, once.
#[test]
fn sy1_invalid_password_on_the_login_form_is_announced_assertive() {
    on_the_login_form("sy1_invalid_password");
}

fn sy1_invalid_password() {
    let mut app = login_screen(false);
    let mut ear = Ear::on(&mut app);
    ear.settle(&mut app);
    let before = ear.focus();
    app.auth_form.error = Some("Invalid password".into());
    let said = ear.settle(&mut app);
    assert_once_only(&said, "Invalid password", Live::Assertive, "SY1, the login form's error", &ear);
    assert_eq!(ear.focus(), before, "SY1: the error takes no focus\n{}", ear.dump());
    done(app);
}

/// SY1, an error the join form draws, assertive, once.
#[test]
fn sy1_an_error_of_the_join_form_is_announced_assertive() {
    let mut app = join_screen(false);
    let mut ear = Ear::on(&mut app);
    ear.settle(&mut app);
    let error = "The code is not valid. Check it on the other device.";
    app.auth_form.error = Some(error.into());
    let said = ear.settle(&mut app);
    assert_once_only(&said, error, Live::Assertive, "SY1, the join form's error", &ear);
    done(app);
}

/// SY1, an error a step of the setup draws (the duress step's, by Next), assertive, once.
#[test]
fn sy1_an_error_of_a_setup_step_is_announced_assertive() {
    let mut app = wizard_at(STEP_DURESS, "Dz!Csay-Pass-2y", "Dz!Csay-Other-3z");
    let mut ear = Ear::on(&mut app);
    ear.settle(&mut app);
    app.handle_wiz_action(WizAction::Next);
    assert_eq!(app.wizard.as_ref().unwrap().step, STEP_DURESS, "precondition: mismatched passwords do not advance");
    let error = app.wizard.as_ref().unwrap().error.clone().expect("the step sets its error");
    let said = ear.settle(&mut app);
    assert_once_only(&said, &error, Live::Assertive, "SY1, the setup step's error", &ear);
    done(app);
}

/// SY1, the password's strength: « Password strength: » then its word, polite, when the word
/// changes, not at every key.
#[test]
fn sy1_the_strength_is_announced_when_its_word_changes_not_at_every_key() {
    let mut app = wizard_at(STEP_PASSWORD, "", "");
    let mut ear = Ear::on(&mut app);
    ear.settle(&mut app);
    let target = "Aa1!aaaaaaaaaaaaaaZ9#";
    let mut typed = String::new();
    let mut last_word = "";
    let mut problems = Vec::new();
    for c in target.chars() {
        typed.push(c);
        app.wizard.as_mut().unwrap().password = typed.clone();
        let said = ear.settle(&mut app);
        let word = strength_word(crate::onboarding::strength_score(&typed));
        let strength: Vec<_> = said.iter().filter(|s| s.name.starts_with("Password strength:")).collect();
        let want = if word != last_word && !word.is_empty() { 1 } else { 0 };
        if strength.len() != want {
            problems.push(format!("after {} characters (word {word:?}, before {last_word:?}): heard {strength:?}", typed.chars().count()));
        } else if want == 1 {
            let expected = format!("Password strength: {word}");
            if strength[0].name != expected || strength[0].live != Live::Polite {
                problems.push(format!("after {} characters: heard {:?}, want {expected:?} polite", typed.chars().count(), strength[0]));
            }
        }
        last_word = word;
    }
    assert!(problems.is_empty(), "SY1, the strength: {}\n{}", problems.join("\n"), ear.dump());
    done(app);
}

/// SY1, Next on the password step that cannot advance, by Next's action: the error line is set
/// with what the password lacks, and said, assertive, once; the step stays.
#[test]
fn sy1_next_on_a_weak_password_sets_and_says_what_it_needs() {
    let mut app = wizard_at(STEP_PASSWORD, "short", "short");
    let mut ear = Ear::on(&mut app);
    ear.settle(&mut app);
    next_by_screen_reader(&mut app);
    let w = app.wizard.as_ref().unwrap();
    assert_eq!(w.step, STEP_PASSWORD, "Next does not advance on a weak password");
    assert_eq!(w.error.as_deref(), Some(PASSWORD_NEEDS), "the step's error line says what the password needs");
    let said = ear.settle(&mut app);
    assert_once_only(&said, PASSWORD_NEEDS, Live::Assertive, "SY1, Next on a weak password", &ear);
    done(app);
}

/// SY1, Next on the password step by every hand: Enter, a click, and a screen reader's Click.
#[test]
fn sy1_next_on_a_weak_password_by_enter_a_click_or_a_screen_readers_click_sets_the_same_error() {
    for how in ["Enter", "a click", "a screen reader's Click"] {
        let mut app = wizard_at(STEP_PASSWORD, "short", "short");
        tree_now(&mut app);
        match how {
            // Enter on the step's first field moves to the confirmation (N2, kept by SY9); Enter there is Next.
            "Enter" => {
                named(&mut app, NamedKey::Enter);
                assert_eq!(app.wizard.as_ref().unwrap().error, None, "Enter on the first field only moves the focus");
                named(&mut app, NamedKey::Enter);
            }
            "a click" => next_by_mouse(&mut app),
            _ => next_by_screen_reader(&mut app),
        }
        let w = app.wizard.as_ref().unwrap();
        assert_eq!(w.step, STEP_PASSWORD, "{how}: Next does not advance on a weak password");
        assert_eq!(w.error.as_deref(), Some(PASSWORD_NEEDS), "{how}: the step's error line says what the password needs");
        done(app);
    }
}

/// SY1, Next on the password step: passwords that do not match; and a weak password that does
/// not match either says what it lacks first.
#[test]
fn sy1_next_says_passwords_dont_match_and_what_the_password_lacks_comes_first() {
    let mut app = wizard_at(STEP_PASSWORD, WIZ_PASSWORD, "Wz!Csay-Other-9q");
    next_by_screen_reader(&mut app);
    assert_eq!(app.wizard.as_ref().unwrap().step, STEP_PASSWORD);
    assert_eq!(app.wizard.as_ref().unwrap().error.as_deref(), Some(PASSWORDS_DONT_MATCH));
    done(app);

    let mut app = wizard_at(STEP_PASSWORD, "short", "other");
    next_by_screen_reader(&mut app);
    assert_eq!(app.wizard.as_ref().unwrap().step, STEP_PASSWORD);
    assert_eq!(app.wizard.as_ref().unwrap().error.as_deref(), Some(PASSWORD_NEEDS), "what the password lacks comes first");
    done(app);
}

/// SY1: the duress step's sentence takes the same form.
#[test]
fn sy1_the_duress_steps_sentence_takes_the_same_form() {
    let mut app = wizard_at(STEP_DURESS, "short", "short");
    app.handle_wiz_action(WizAction::Next);
    assert_eq!(app.wizard.as_ref().unwrap().step, STEP_DURESS);
    assert_eq!(app.wizard.as_ref().unwrap().error.as_deref(), Some(DURESS_NEEDS));
    done(app);
}

/// SY1, Search's number: nothing while typing; once typing has paused half a second, « N
/// results », « 1 result » or « No results », polite, once; also when the number is the one
/// last said.
#[test]
fn sy1_searchs_number_is_announced_once_typing_has_paused() {
    let mut app = with_documents("csay-search", &["Notes", "Notebook", "Plan"]);
    app.focus_or_toggle(WindowKind::Search);
    let mut ear = Ear::on(&mut app);
    ear.settle(&mut app);
    let results = |said: &[Said]| -> Vec<Said> {
        said.iter().filter(|s| s.name.ends_with(" results") || s.name.ends_with(" result") || s.name == "No results").cloned().collect()
    };

    let mut steps: Vec<(&str, &str)> = Vec::new();
    let mut problems = Vec::new();
    for (keys, want) in [("note", "2 results"), ("s", "1 result"), ("\u{8}s", "1 result"), ("zz", "No results")] {
        for c in keys.chars() {
            if c == '\u{8}' {
                named(&mut app, NamedKey::Backspace);
            } else {
                type_text(&mut app, &c.to_string());
            }
            let early = results(&ear.frames(&mut app, 1));
            if !early.is_empty() {
                problems.push(format!("typing {keys:?}: said before the pause: {early:?}"));
            }
        }
        std::thread::sleep(PAUSE_PLUS);
        let said = results(&ear.settle(&mut app));
        if said.len() != 1 || said[0].name != want || said[0].live != Live::Polite {
            problems.push(format!("after {keys:?} and a pause: want « {want} » polite once, heard {said:?}"));
        }
        let later = results(&ear.settle(&mut app));
        if !later.is_empty() {
            problems.push(format!("after {keys:?}: said again without a new change: {later:?}"));
        }
        steps.push((keys, want));
    }
    assert!(problems.is_empty(), "SY1, Search's number:\n{}\n{}", problems.join("\n"), ear.dump());
    done(app);
}

/// SY1, the status line's notice: polite for documents waiting, assertive for a suspicious
/// change, announced when it appears and when its text changes.
#[test]
fn sy1_the_status_lines_notice_is_announced_when_it_appears_or_changes() {
    let mut app = unlocked();
    let mut ear = Ear::on(&mut app);
    ear.settle(&mut app);

    app.orphan_count = 2;
    let (text, urgent) = app.status_notice().expect("precondition: documents waiting make a notice");
    assert!(!urgent);
    let said = ear.settle(&mut app);
    assert_once_only(&said, &text, Live::Polite, "SY1, documents waiting", &ear);

    app.orphan_count = 3;
    let (text, _) = app.status_notice().unwrap();
    let said = ear.settle(&mut app);
    assert_once_only(&said, &text, Live::Polite, "SY1, its text changes", &ear);

    app.alert_notices = vec!["A change from Laptop looks suspicious".into()];
    let (text, urgent) = app.status_notice().unwrap();
    assert!(urgent, "precondition: a suspicious change is urgent");
    let said = ear.settle(&mut app);
    assert_once_only(&said, &text, Live::Assertive, "SY1, a suspicious change", &ear);
    done(app);
}

// ======================================================================= SY2

/// SY2: a frame that draws the same thing again raises nothing, on every screen of SY1.
#[test]
fn sy2_frames_that_draw_the_same_thing_again_announce_nothing() {
    let mut screens: Vec<(&str, App)> = Vec::new();
    let mut toast = unlocked();
    toast.delete_notice = Some(crate::delete_notice::DeleteNotice::new("document:sy2toast".into(), Instant::now()));
    screens.push(("the toast", toast));
    let mut chat = unlocked();
    open_chat(&mut chat);
    chat_mut(&mut chat).pending = true;
    screens.push(("the chat, a reply awaited", chat));
    let mut wiz = wizard_at(STEP_PASSWORD, "short", "short");
    next_by_screen_reader(&mut wiz);
    screens.push(("the password step with its error", wiz));
    let mut status = unlocked();
    status.orphan_count = 2;
    screens.push(("the status line's notice", status));
    let mut notice = unlocked();
    notice.set_notice("Not deleted", "The document could not be moved to the trash.");
    screens.push(("a notice", notice));

    let mut problems = Vec::new();
    for (what, mut app) in screens {
        let mut ear = Ear::on(&mut app);
        ear.settle(&mut app);
        let said = ear.frames(&mut app, 6);
        if !said.is_empty() {
            problems.push(format!("{what}: heard {said:?}\n{}", ear.dump()));
        }
        done(app);
    }
    assert!(problems.is_empty(), "SY2: same frames, nothing said:\n{}", problems.join("\n\n"));
    on_the_login_form("sy2_login_same_frames");
}

fn sy2_login_same_frames() {
    let mut app = login_screen(true);
    app.auth_form.error = Some("Invalid password".into());
    let mut ear = Ear::on(&mut app);
    ear.settle(&mut app);
    let said = ear.frames(&mut app, 6);
    assert_silent(&said, "SY2, the login form with its error", &ear);
    done(app);
}

/// The (role, spoken name) of each node, with its id.
fn ids_by_what(up: &TreeUpdate) -> Vec<((AkRole, String), NodeId)> {
    up.nodes.iter().map(|(id, n)| ((n.role(), spoken(up, *id)), *id)).collect()
}

/// Every node of `before` whose (role, name) is still there once, with the same id.
fn renamed(before: &TreeUpdate, after: &TreeUpdate) -> Vec<String> {
    let after_ids = ids_by_what(after);
    let mut out = Vec::new();
    for ((role, name), id) in ids_by_what(before) {
        if name.is_empty() || role == AkRole::Window {
            continue;
        }
        let same: Vec<NodeId> = after_ids.iter().filter(|((r, n), _)| *r == role && *n == name).map(|(_, i)| *i).collect();
        if same.len() == 1 && same[0] != id {
            out.push(format!("{role:?} « {name} » was {id:?}, is {:?}", same[0]));
        }
    }
    out
}

/// SY2: a line that appears renames no node after it: the status line's notice over the chat,
/// « Assistant is thinking » before the chat's field, the strength line on the password step.
#[test]
fn sy2_a_line_that_appears_keeps_every_other_nodes_id() {
    let mut problems = Vec::new();

    let mut app = unlocked();
    open_chat(&mut app);
    let before = tree_now(&mut app);
    app.orphan_count = 2;
    let after = tree_now(&mut app);
    problems.extend(renamed(&before, &after).into_iter().map(|p| format!("the status line's notice: {p}")));
    chat_mut(&mut app).pending = true;
    let thinking = tree_now(&mut app);
    problems.extend(renamed(&after, &thinking).into_iter().map(|p| format!("« Assistant is thinking »: {p}")));
    done(app);

    let mut app = wizard_at(STEP_PASSWORD, "", "");
    let before = tree_now(&mut app);
    app.wizard.as_mut().unwrap().password = "A".into();
    let after = tree_now(&mut app);
    problems.extend(renamed(&before, &after).into_iter().map(|p| format!("the strength line: {p}")));
    done(app);

    assert!(problems.is_empty(), "SY2: a node keeps its id while what it says is unchanged:\n{}", problems.join("\n"));
}

/// SY2: a line that appears is the only thing announced (the nodes after it say nothing).
#[test]
fn sy2_only_what_appears_is_announced() {
    let mut app = unlocked();
    open_chat(&mut app);
    chat_mut(&mut app).pending = true;
    let mut ear = Ear::on(&mut app);
    ear.settle(&mut app);
    app.orphan_count = 2;
    let (text, _) = app.status_notice().unwrap();
    let said = ear.settle(&mut app);
    assert_once_only(&said, &text, Live::Polite, "SY2, a notice over the chat", &ear);
    done(app);
}

/// SY2: every node of role Alert or Status in the shell's tree has a live setting, on every
/// screen these tests build.
#[test]
fn sy2_every_alert_or_status_node_has_a_live_setting() {
    let mut screens: Vec<(&str, App)> = Vec::new();
    let mut join = join_screen(false);
    join.auth_form.error = Some("The code is not valid.".into());
    screens.push(("the join form's error", join));
    let mut wiz = wizard_at(STEP_DURESS, "Dz!Csay-Pass-2y", "Dz!Csay-Other-3z");
    wiz.handle_wiz_action(WizAction::Next);
    screens.push(("a setup step's error", wiz));
    let mut status = unlocked();
    status.orphan_count = 2;
    screens.push(("the status line, polite", status));
    let mut alert = unlocked();
    alert.alert_notices = vec!["A change from Laptop looks suspicious".into()];
    screens.push(("the status line, a suspicious change", alert));
    let mut toast = unlocked();
    toast.delete_notice = Some(crate::delete_notice::DeleteNotice::new("document:sy2live".into(), Instant::now()));
    screens.push(("the toast", toast));

    let mut problems = Vec::new();
    let mut seen = 0;
    for (what, mut app) in screens {
        let up = tree_now(&mut app);
        for (id, n) in &up.nodes {
            if matches!(n.role(), AkRole::Alert | AkRole::Status) {
                seen += 1;
                if n.live().unwrap_or(Live::Off) == Live::Off {
                    problems.push(format!("{what}: {:?} « {} » has no live setting", n.role(), spoken(&up, *id)));
                }
            }
        }
        done(app);
    }
    assert!(seen >= 5, "precondition: the screens hold their Alert and Status nodes ({seen} seen)");
    assert!(problems.is_empty(), "SY2:\n{}", problems.join("\n"));
    on_the_login_form("sy2_login_live");
}

fn sy2_login_live() {
    let mut app = login_screen(true);
    app.auth_form.error = Some("Invalid password".into());
    let up = tree_now(&mut app);
    let alerts: Vec<_> = up.nodes.iter().filter(|(_, n)| matches!(n.role(), AkRole::Alert | AkRole::Status)).collect();
    assert!(!alerts.is_empty(), "precondition: the login form's error is in the tree\n{}", dump(&up));
    for (id, n) in alerts {
        assert_ne!(n.live().unwrap_or(Live::Off), Live::Off, "SY2: the login form's {:?} « {} » has a live setting", n.role(), spoken(&up, *id));
    }
    done(app);
}

// ======================================================================= SY3

/// SY3: the setup's checkbox is named by its drawn label, says its state, and a screen reader's
/// Click or Space toggles it, the new state in the tree at the next frame.
#[test]
fn sy3_the_checkbox_says_its_state_and_toggles() {
    let mut app = wizard_at(STEP_SAMPLE, "", "");
    let up = tree_now(&mut app);
    let boxes: Vec<NodeId> = up.nodes.iter().filter(|(_, n)| n.role() == AkRole::CheckBox).map(|(id, _)| *id).collect();
    assert_eq!(boxes.len(), 1, "one checkbox on the sample step\n{}", dump(&up));
    let id = boxes[0];
    assert_eq!(spoken(&up, id), "Load sample data", "its name is its drawn label, without the state");
    let state = |app: &App| if app.wizard.as_ref().unwrap().seed_sample { Toggled::True } else { Toggled::False };
    assert_eq!(node(&up, id).unwrap().toggled(), Some(state(&app)), "it says its state");

    let before = app.wizard.as_ref().unwrap().seed_sample;
    sr(&mut app, Action::Click, id);
    let up = tree_now(&mut app);
    assert_ne!(app.wizard.as_ref().unwrap().seed_sample, before, "a screen reader's Click toggles it");
    let id = find(&up, AkRole::CheckBox, "Load sample data").expect("still in the tree, by the same name");
    assert_eq!(node(&up, id).unwrap().toggled(), Some(state(&app)), "the new state at the next frame");

    sr(&mut app, Action::Focus, id);
    let before = app.wizard.as_ref().unwrap().seed_sample;
    named(&mut app, NamedKey::Space);
    let up = tree_now(&mut app);
    assert_ne!(app.wizard.as_ref().unwrap().seed_sample, before, "Space toggles it");
    let id = find(&up, AkRole::CheckBox, "Load sample data").expect("still in the tree");
    assert_eq!(node(&up, id).unwrap().toggled(), Some(state(&app)));
    done(app);
}

// ======================================================================= SY5

/// SY5: a notice's title is the name of one node of its branch, and in the frame that adds it
/// the focus is already on the notice.
#[test]
fn sy5_a_notice_says_its_title_once_and_holds_the_focus_from_its_first_frame() {
    let mut app = unlocked();
    tree_now(&mut app);
    let title = "Not deleted";
    app.set_notice(title, "The document could not be moved to the trash.");
    let up = tree_now(&mut app);
    let dialog = up
        .nodes
        .iter()
        .find(|(_, n)| n.role() == AkRole::AlertDialog)
        .map(|(id, _)| *id)
        .unwrap_or_else(|| panic!("the notice is an alert dialog\n{}", dump(&up)));
    let with_title: Vec<String> = descendants(&up, dialog)
        .into_iter()
        .map(|id| spoken(&up, id))
        .filter(|s| s.contains(title))
        .collect();
    assert_eq!(with_title.len(), 1, "SY5: the title is the name of one node of the notice: {with_title:?}\n{}", dump(&up));
    assert!(descendants(&up, dialog).contains(&up.focus), "SY5: in the frame that adds it, the focus is in the notice\n{}", dump(&up));
    done(app);
}

// ======================================================================= SY6

fn label_focused(app: &mut App, lane: &str) -> NodeId {
    let up = tree_now(app);
    let id = up
        .nodes
        .iter()
        .find(|(id, _)| {
            let s = spoken(&up, *id);
            s.contains(lane) && s.to_lowercase().contains("rename")
        })
        .map(|(id, _)| *id)
        .unwrap_or_else(|| panic!("precondition: lane « {lane} » has its label in the tree\n{}", dump(&up)));
    sr(app, Action::Focus, id);
    let up = tree_now(app);
    assert_eq!(up.focus, id, "precondition: a screen reader's Focus puts the focus on the label");
    id
}

/// SY6: Shift+F10 on a lane's label, the keys as a person presses them, opens its menu.
#[test]
fn sy6_shift_then_f10_on_a_lanes_label_opens_its_menu() {
    let mut app = with_documents("csay-shift-f10", &["Notes"]);
    label_focused(&mut app, "Alpha");
    press(&mut app, Key::Named(NamedKey::Shift), None, ModifiersState::SHIFT);
    tree_now(&mut app);
    press(&mut app, Key::Named(NamedKey::F10), None, ModifiersState::SHIFT);
    tree_now(&mut app);
    assert!(app.ctx_menu.is_some(), "SY6: Shift down, then F10, opens the lane's menu");
    done(app);
}

/// SY6: a modifier pressed alone moves no focus.
#[test]
fn sy6_a_modifier_alone_moves_no_focus() {
    let mut problems = Vec::new();
    for (k, mods) in [
        (NamedKey::Shift, ModifiersState::SHIFT),
        (NamedKey::Control, ModifiersState::CONTROL),
        (NamedKey::Alt, ModifiersState::ALT),
        (NamedKey::Super, ModifiersState::SUPER),
    ] {
        let mut app = with_documents("csay-modifier-focus", &["Notes"]);
        let id = label_focused(&mut app, "Alpha");
        press(&mut app, Key::Named(k), None, mods);
        let up = tree_now(&mut app);
        if up.focus != id {
            problems.push(format!("{k:?} alone moved the focus from {id:?} to {:?} ({:?})", up.focus, spoken(&up, up.focus)));
        }
        done(app);
    }
    assert!(problems.is_empty(), "SY6:\n{}", problems.join("\n"));
}

/// SY6: a modifier pressed alone types nothing and closes nothing.
#[test]
fn sy6_a_modifier_alone_types_nothing_and_closes_nothing() {
    let mut problems = Vec::new();
    for (k, mods) in [
        (NamedKey::Shift, ModifiersState::SHIFT),
        (NamedKey::Control, ModifiersState::CONTROL),
        (NamedKey::Alt, ModifiersState::ALT),
        (NamedKey::Super, ModifiersState::SUPER),
    ] {
        let mut app = with_documents("csay-modifier-type", &["Notes"]);
        app.focus_or_toggle(WindowKind::Search);
        tree_now(&mut app);
        type_text(&mut app, "no");
        press(&mut app, Key::Named(k), None, mods);
        tree_now(&mut app);
        match app.windows.last().map(|w| &w.content) {
            Some(WindowContent::Search(sp)) if sp.query.text() == "no" => {}
            Some(WindowContent::Search(sp)) => problems.push(format!("{k:?} alone changed Search's text to {:?}", sp.query.text())),
            _ => problems.push(format!("{k:?} alone closed Search")),
        }
        app.set_notice("Not deleted", "The document could not be moved to the trash.");
        tree_now(&mut app);
        press(&mut app, Key::Named(k), None, mods);
        tree_now(&mut app);
        if app.notice.is_none() {
            problems.push(format!("{k:?} alone closed a notice"));
        }
        done(app);
    }
    assert!(problems.is_empty(), "SY6:\n{}", problems.join("\n"));
}

// ======================================================================= SY7

/// The spoken name of the focus where it starts, then after each Tab, `n` times.
fn tab_stops(app: &mut App, n: usize) -> Vec<String> {
    let up = tree_now(app);
    let mut out = vec![spoken(&up, up.focus)];
    for _ in 0..n {
        named(app, NamedKey::Tab);
        let up = tree_now(app);
        out.push(spoken(&up, up.focus));
    }
    out
}

/// SY7: the link is a stop of Tab, after the form's fields.
#[test]
fn sy7_tab_reaches_the_recovery_link_after_the_fields() {
    on_the_login_form("sy7_tab_reaches_the_recovery_link_after_the_fields");
}

fn sy7_tab_reaches_the_recovery_link_after_the_fields_in_child() {
    let mut app = login_screen(true);
    tree_now(&mut app);
    let stops = tab_stops(&mut app, 6);
    let at = stops.iter().position(|s| s == FORGOT);
    assert!(at.is_some(), "SY7: Tab reaches « {FORGOT} »; stops: {stops:?}");
    let field = stops.iter().position(|s| s.starts_with("Password"));
    assert!(field.is_some_and(|f| f < at.unwrap()), "SY7: the link comes after the field, from where the focus starts; stops: {stops:?}");
    done(app);
}

fn focus_link_by_tab(app: &mut App) {
    for _ in 0..8 {
        named(app, NamedKey::Tab);
        let up = tree_now(app);
        if spoken(&up, up.focus) == FORGOT {
            return;
        }
    }
    panic!("precondition: Tab reaches the link");
}

/// SY7: Enter or Space on the link opens the recovery wizard.
#[test]
fn sy7_enter_or_space_on_the_link_opens_the_recovery_wizard() {
    on_the_login_form("sy7_enter_or_space_on_the_link_opens_the_recovery_wizard");
}

fn sy7_enter_or_space_on_the_link_opens_the_recovery_wizard_in_child() {
    for k in [NamedKey::Enter, NamedKey::Space] {
        let mut app = login_screen(true);
        tree_now(&mut app);
        focus_link_by_tab(&mut app);
        named(&mut app, k);
        tree_now(&mut app);
        assert!(app.recovery_wizard.is_some(), "SY7: {k:?} on the link opens the recovery wizard");
        done(app);
    }
}

/// SY7: a screen reader's Click opens the wizard; its Focus puts the focus on the link.
#[test]
fn sy7_a_screen_readers_click_opens_it_and_its_focus_lands_on_it() {
    on_the_login_form("sy7_a_screen_readers_click_opens_it_and_its_focus_lands_on_it");
}

fn sy7_a_screen_readers_click_opens_it_and_its_focus_lands_on_it_in_child() {
    let mut app = login_screen(true);
    let up = tree_now(&mut app);
    let link = find(&up, AkRole::Button, FORGOT).or_else(|| find(&up, AkRole::Link, FORGOT));
    let link = link.unwrap_or_else(|| panic!("precondition: the link is in the tree\n{}", dump(&up)));
    sr(&mut app, Action::Focus, link);
    let up = tree_now(&mut app);
    assert_eq!(spoken(&up, up.focus), FORGOT, "SY7: a screen reader's Focus puts the focus on the link\n{}", dump(&up));
    done(app);

    let mut app = login_screen(true);
    let up = tree_now(&mut app);
    let link = find(&up, AkRole::Button, FORGOT).or_else(|| find(&up, AkRole::Link, FORGOT)).unwrap();
    sr(&mut app, Action::Click, link);
    tree_now(&mut app);
    assert!(app.recovery_wizard.is_some(), "SY7: a screen reader's Click on the link opens the recovery wizard");
    done(app);
}

/// SY7: the link is there only where it is drawn: not when the device cannot recover, not on
/// the join form.
#[test]
fn sy7_the_link_is_only_where_it_is_drawn() {
    on_the_login_form("sy7_the_link_is_only_where_it_is_drawn");
}

fn sy7_the_link_is_only_where_it_is_drawn_in_child() {
    for (what, mut app) in [("no recovery on this device", login_screen(false)), ("the join form", join_screen(true))] {
        let up = tree_now(&mut app);
        let any = up.nodes.iter().any(|(id, _)| spoken(&up, *id) == FORGOT);
        assert!(!any, "SY7, {what}: no link in the tree\n{}", dump(&up));
        let stops = tab_stops(&mut app, 8);
        assert!(!stops.iter().any(|s| s == FORGOT), "SY7, {what}: Tab does not reach a link; stops {stops:?}");
        done(app);
    }
}

// ======================================================================= SY8

/// SY8: each secret field of the login and join forms is named by its drawn label, then the
/// key; it still exposes its length only, and keeps its description.
#[test]
fn sy8_each_secret_field_of_the_login_and_join_forms_says_its_key_in_its_name() {
    on_the_login_form("sy8_each_secret_field_of_the_login_and_join_forms_says_its_key_in_its_name");
}

fn sy8_each_secret_field_of_the_login_and_join_forms_says_its_key_in_its_name_in_child() {
    let mut problems = Vec::new();
    for (what, mut app) in [("the login form", login_screen(false)), ("the join form", join_screen(false))] {
        let labels: Vec<&str> = app.auth_form.labels.clone();
        let masked: Vec<bool> = (0..labels.len()).map(|i| app.auth_form.is_masked(i)).collect();
        let up = tree_now(&mut app);
        let fields: Vec<NodeId> =
            up.nodes.iter().filter(|(_, n)| n.role() == AkRole::PasswordInput).map(|(id, _)| *id).collect();
        let want: Vec<String> = labels
            .iter()
            .zip(&masked)
            .filter(|(_, m)| **m)
            .map(|(l, _)| format!("{l}, {SHOW_KEY} to show"))
            .collect();
        let got: Vec<String> = fields.iter().map(|id| spoken(&up, *id)).collect();
        if got != want {
            problems.push(format!("{what}: secret fields named {got:?}, want {want:?}"));
        }
        for id in &fields {
            let n = node(&up, *id).unwrap();
            let v = n.value().unwrap_or_default();
            if !(v.is_empty() || v.ends_with(" characters")) {
                problems.push(format!("{what}: a secret field exposes {v:?}"));
            }
            if n.description().map_or(true, |d| !d.contains(SHOW_KEY)) {
                problems.push(format!("{what}: {:?} lost its description with the key", spoken(&up, *id)));
            }
        }
        done(app);
    }
    assert!(problems.is_empty(), "SY8:\n{}", problems.join("\n"));
}

// ======================================================================= the child

/// One scenario on the login form, on the profile of `SOVEREIGN_DATA_DIR` (set by the parent, with
/// an account). Ignored in ordinary runs.
#[test]
#[ignore = "a scenario, run by its parent test in a child process on a profile of its own"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    match scenario.as_str() {
        "sy1_invalid_password" => sy1_invalid_password(),
        "sy2_login_same_frames" => sy2_login_same_frames(),
        "sy2_login_live" => sy2_login_live(),
        "sy7_tab_reaches_the_recovery_link_after_the_fields" => sy7_tab_reaches_the_recovery_link_after_the_fields_in_child(),
        "sy7_enter_or_space_on_the_link_opens_the_recovery_wizard" => sy7_enter_or_space_on_the_link_opens_the_recovery_wizard_in_child(),
        "sy7_a_screen_readers_click_opens_it_and_its_focus_lands_on_it" => sy7_a_screen_readers_click_opens_it_and_its_focus_lands_on_it_in_child(),
        "sy7_the_link_is_only_where_it_is_drawn" => sy7_the_link_is_only_where_it_is_drawn_in_child(),
        "sy8_each_secret_field_of_the_login_and_join_forms_says_its_key_in_its_name" => sy8_each_secret_field_of_the_login_and_join_forms_says_its_key_in_its_name_in_child(),
        other => panic!("unknown scenario {other}"),
    }
}
