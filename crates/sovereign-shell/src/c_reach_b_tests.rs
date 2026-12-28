//! **Every hand reaches what the pointer reaches, on the desktop: the second part** (spec ch. 12, *Every
//! hand reaches what the pointer reaches, on the desktop — contract (C-REACH)*, RH5 to RH12, v2.0.259).
//! Decided by the project owner (2026-12-08): every small accessibility correction found and still open
//! goes into v0.0.15, first; the principle is hers of 2026-11-19, « L'accessibilité est de base ».
//!
//! The contract's « Its tests » paragraph for the second part, line by line, and the tests that hold it:
//! - **RH5**, the tab list, its tabs' names and the shown one selected, the tab panel's name:
//!   `rh5_the_tabs_are_a_tab_list_the_shown_one_selected_then_its_tab_panel`; the window still opens on
//!   « Profile »: `rh5_the_window_still_opens_on_profile`; Left, Right, Ctrl+Tab and Ctrl+Shift+Tab from
//!   each end: `rh5_left_and_right_*`, `rh5_ctrl_tab_*`; a tab shown by a key comes in as a click brings
//!   it: `rh5_a_tab_shown_by_a_key_comes_in_as_a_click_brings_it`; a screen reader's Click on a tab shows
//!   the rows a click shows: `rh5_a_screen_readers_click_on_a_tab_shows_the_rows_a_click_shows`; on a tab
//!   with no row that acts, Up and Down scroll as the wheel does:
//!   `rh5_on_a_tab_with_no_row_that_acts_up_and_down_scroll_as_the_wheel_does`.
//! - **RH6 to RH8 and RH10**, on each window (`rh6_*` Settings, `rh7_*` personal data, `rh8_*` models,
//!   `rh10_*` the search's results):
//!   - nothing chosen when the window opens, so a key at once acts on nothing, the first Down choosing
//!     the first row and the first Up the last: `*_when_*_opens_*`, `*_first_up_chooses_the_last_*`;
//!   - Up and Down move the choice and the tree's focus with it: `*_down_and_up_*`;
//!   - the chosen row kept whole in the view as drawn: `*_the_chosen_*_is_kept_whole_in_view`;
//!   - each key does what the click on the chosen row's button does: `*_do_what_*_click_*`;
//!   - a screen reader's Click on a button of a row that is not chosen acts on that row:
//!     `*_a_screen_readers_click_on_*_not_chosen_*`;
//!   - an action resolved by what its node stood for does nothing once that row is gone:
//!     `*_resolved_by_what_its_node_stood_for_*`;
//!   - the keys lines, the hints of RH6 and the line of RH10 as written: `rh6_the_keys_line_*`,
//!     `rh6_the_hints_say_what_the_row_does`, `rh7_the_keys_line_*`, `rh8_the_keys_line_*`,
//!     `rh10_the_line_above_the_results_*`;
//!   - a letter the window does not take still opens or closes its window: `*_a_letter_*`;
//!   - the tree's nodes each line names: `rh6_each_row_that_acts_is_a_button_*`,
//!     `rh7_each_record_is_a_list_item_*`, `rh8_each_model_is_a_list_item_*`,
//!     `rh10_the_results_are_a_list_box_*`.
//!   RH6's « after an action, the choice goes to the row that now stands at its place, else … to
//!   none »: `rh6_after_an_action_*`. RH8's « a model in use is still refused, with its notice »:
//!   `rh8_a_model_in_use_is_still_refused_with_its_notice`.
//! - **RH10**: Enter in the query still sends « search » and the query to the assistant:
//!   `rh10_enter_in_the_query_still_asks_the_assistant`; Enter on a chosen result opens its document:
//!   `rh10_enter_on_a_chosen_result_opens_its_document_as_a_click_does`; typing while a result is chosen
//!   types in the query: `rh10_typing_while_a_result_is_chosen_types_in_the_query`; a document no longer
//!   on the canvas gives its notice: `rh10_a_document_no_longer_on_the_canvas_gives_its_notice`.
//! - **RH9 and RH11**: Tab and Shift+Tab go through every button in the drawn order and around:
//!   `rh9_tab_and_shift_tab_*`, `rh11_tab_and_shift_tab_*`; Enter and Space on each do what its click
//!   does: `rh9_enter_and_space_*`, `rh11_enter_and_space_*`; in the browser, the focus on the field at
//!   first, typing and Enter there as before, a character typed on a button lands in the field:
//!   `rh9_the_address_*`, `rh9_typing_backspace_and_enter_*`, `rh9_a_character_typed_on_a_button_*`; in
//!   Devices, no button focused at first, so Enter then presses nothing:
//!   `rh11_no_button_holds_the_focus_when_devices_opens_so_enter_presses_nothing`; the nodes and their
//!   Click: `rh9_each_button_*`, `rh9_a_screen_readers_click_*`, `rh11_pair_sync_now_and_forget_*`,
//!   `rh11_a_screen_readers_click_*`.
//! - **Across RH5 to RH11, the walk of RH1 holds**: `walk_*`, one per window in a state where its rows
//!   or buttons are there (the first part's walk opened them nearly empty).
//! - **RH12**, nothing else changes: held by the tests that compare a key's effect, or a screen reader's
//!   Click, with the pointer's click on a twin shell in the same state (the same state after, read
//!   through the same seams), and by the letter tests (Escape and the letters keep their meaning).
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - « A screen reader's Click » is `App::a11y_action` with `Action::Click` on the node, as in the first
//!   part's tests. « A key » is `App::key_pressed`, the whole key path; Ctrl+Tab is Tab with Control held.
//! - **The chosen row** is read from the tree only: the node that holds the tree's focus (a Settings
//!   row's button, a record's or a model's list item, a result's option). No field of the code is read
//!   for it: the code has none yet.
//! - **« Does what the click does »**: two shells in the same state; one is clicked with the pointer
//!   (`App::handle_click`) where the window **draws** the row's button or key (SY4's record of where each
//!   text was drawn, `a11y_bounds::drawn`), or, for the browser and Devices, at the rectangles the drawing
//!   and the click already share (`browser_chrome`, `devices_pair_btn`, `devices_sync_btn`,
//!   `device_rename_this_btn`, `device_rename_btn`, `device_forget_btn`); the other takes the key or the
//!   screen reader's Click; then what each holds is compared, read through the store, the panel, the
//!   notice, the windows open, the tree's focus where a field opened, and, for Devices, the commands its
//!   node received.
//! - **« Kept whole in the view as drawn »**: the chosen row's own text (a document's title, a record's
//!   headline, a model's file name, a result's title) is drawn wholly inside the window's list: below
//!   the keys line or the tab bar where one is drawn, above the bottom of the window's body (for the
//!   search, inside its results area). The outline itself cannot be read from the scene, so it is not
//!   held here (as the Alerts window's tests say of AL3).
//! - **RH6's keys line** « under the tab bar … after it »: either one line holding the two sentences
//!   joined by a space, or the two sentences as two lines, one after the other; in the tree as in the
//!   drawing, under the tab bar and above the tab's first row.
//! - **RH6's hints**: the drawn value keeps today's words but for the hint (`{theme}  ·  toggles`,
//!   `{style}  ·  changes`, a document's line ending in « · restores », a deleted thread's document's in
//!   « · restore into a thread… »), and no « click to » is left.
//! - **RH6's « no row is chosen »**: no button inside the tab panel holds the tree's focus.
//! - **RH7's « each record is a list item named by its line, as the tree says it today »**: today's line
//!   is « {kind} — {headline} — {meta} — {state in words} »; the kind's heading « {kind}: {n} record(s) »
//!   stays a label. **RH8's**, « {file} — {size} MB » with « (router) » or « (reasoning) » after it.
//! - **RH5's « under « Settings » »**: one tab list named « Settings » in the tree; the tab panel comes
//!   after it in document order, and the rows that act are inside the tab panel.
//! - **RH9's « the focus starts on the address field »**: when the browser opens, the tree's focus is
//!   its text input « URL ». The tab order from the field is « Go », « Assess », « Save doc », « Back »,
//!   « Forward », « Reload », then the field again (the drawn order, around).
//! - **RH11's order**: « Pair a device… », « Sync now », « Rename this device », then for each paired
//!   device, in the order the window draws them, « Rename {device} » and « Forget {device} »; the first
//!   Tab from nothing focused goes to « Pair a device… », the first Shift+Tab to the last button.
//! - **RH1's walk across RH5 to RH11** reads « changes something » as the first part's walk does (the
//!   tree, its focus, the windows, what is on top), with two more things a click can change that the
//!   tree does not show: the commands the Devices window's node received (« Sync now »), and the
//!   addresses handed to the browser. **One consequence held, which the implementer may question**: a
//!   tab already shown, clicked, changes nothing, so under RH1's general rule it carries no Click.
//!
//! **Not covered, and why:**
//! - The browser's « Back », « Forward » and « Reload » act on its native web view, which the tests
//!   cannot build without a window: Enter and Space on them, and their Click, are compared with the
//!   pointer's on a twin (both change nothing the tests can read), and RH1's walk does not walk them.
//! - « Go » hands an address to the browser (`browser_requests_seen`); the address check answers later,
//!   on another thread, so its notice is not compared.
//! - RH6's « else to the last row that acts » is not reached by the Settings rows as they are: an action
//!   on a trash row leaves a row at its place or none at all; only the two other cases are held.
//! - The search's « first Up chooses the last »: RH10 gives Up in the results its own meaning (the
//!   first gives the keys back to the query) and says nothing of Up in the query; not held.
//! - A letter the search does not take: every character typed there goes to the query (RH10).
//! - What a screen reader says of these nodes is « in the tree, not heard » until someone hears it with
//!   Narrator on a build of v0.0.15 (RH12).
//! - The Search tests find a result's drawn title inside the results area; a canvas card under the
//!   window draws the same title, and is told apart only by where it is drawn.
//! - A Theme row's action toggles the palette, which is one for the whole test process, and saves the
//!   theme in a file every shell of the process reads when it starts. So the tests compare whether a
//!   shell's own theme changed, never which theme it has, and each shell puts the configuration's
//!   default theme back when it is dropped. Between a toggle and that drop, another test of the
//!   process that starts a shell reads the other theme.
//!
//! **Seams** (all exist; none is added): `App::build_a11y_tree`, `App::a11y_action`,
//! `App::key_pressed`, `App::handle_click`, `App::wheel_turned`, `App::build_scene`,
//! `App::focus_or_toggle`, `App::trash_row_action`, `App::toggle_theme`, `App::delete_pii`,
//! `App::load_workspace_now`; the fields `windows`, `notice`, `trash`, `trash_modal`, `theme_name`,
//! `bubble_picker`, `ai_config`, `browser_requests_seen`, `pairing_modal`, `device_rename`, `p2p`,
//! `cards`, `account_key`, `cursor`, `mods`, `ctrl_down`; the panels' `SettingsPanel::{tabs, active,
//! rows_src, scroll, set_active}`, `PiiPanel::rows`, `ModelsPanel::models`, `SearchPanel::results`,
//! `DevicesPanel::rows`, `BrowserPanel::{url, loaded_url, title, page_text, reliability}`;
//! `trash_ui::settings_rows`; `panels::{window_chrome, browser_chrome, search_split, devices_pair_btn,
//! devices_sync_btn, device_rename_this_btn, device_rename_btn, device_forget_btn, DEVICES_HEADER_H,
//! DEVICE_ROW_H}`; `a11y_bounds::drawn`; `p2p::P2pHandle::fake`; the fixtures `lanes_tests::lanes` and
//! `device_names_tests::{open_devices, peer_id, this_name}`. Every shell runs on a fresh in-memory
//! store, with `SOVEREIGN_DATA_DIR` set to a temporary folder by `lanes_tests::lanes`; the models'
//! files and the paired devices' store live in temporary folders of their own.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::any::Any;
use std::sync::atomic::{AtomicUsize, Ordering};

use accesskit::{Action, ActionRequest, Node, NodeId, Role, Toggled, TreeId, TreeUpdate};
use sovereign_ai::docs_host::new_user_document;
use sovereign_crypto::vault::EncryptedBlob;
use sovereign_db::schema::{PiiKind, PiiRecord, ReviewState, Thread};
use sovereign_db::traits::GraphDB;
use sovereign_p2p::pairing::{PairedDevice, PairingManager};
use sovereign_p2p::P2pCommand;
use vello::kurbo::{Point, Rect};
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::device_names_tests::{open_devices, peer_id, this_name};
use super::first_run_tests::shut_runtime;
use super::lanes_tests::{lanes, L, H, W};
use super::shell_a11y::OnTop;
use super::{App, WindowContent, WindowKind};
use crate::panels::{
    browser_chrome, device_forget_btn, device_rename_btn, device_rename_this_btn, devices_pair_btn, devices_sync_btn,
    search_split, window_chrome, DEVICES_HEADER_H, DEVICE_ROW_H,
};
use crate::trash_ui::TrashModal;

// ======================================================================= the contract's words

const SETTINGS: &str = "Settings";
const PROFILE: &str = "Profile";
const THEME: &str = "Theme";
const BUBBLE_STYLE: &str = "Bubble style";
const RESTORE_ALL: &str = "Restore all into a thread\u{2026}";
const EMPTY_TRASH: &str = "Empty trash";
const TAB_KEYS: &str = "Left and Right choose a tab. Escape closes.";
const ROW_KEYS: &str = "Up and Down choose a row, Enter does it.";
const SCROLL_KEYS: &str = "Up and Down scroll.";
const TOGGLES: &str = "toggles";
const CHANGES: &str = "changes";
const RESTORES: &str = "restores";
const RESTORE_INTO: &str = "restore into a thread\u{2026}";

const KEEP: &str = "Keep";
const DISMISS: &str = "Dismiss";
const DELETE: &str = "Delete";
const PII_KEYS: &str = "Up and Down choose a record. K keeps it, X dismisses it, Delete deletes it. Escape closes.";

const SET_ROUTER: &str = "Set as router model";
const SET_REASONING: &str = "Set as reasoning model";
const MODEL_KEYS: &str = "Up and Down choose a model. R sets it as the router model, Q as the reasoning model, Delete deletes its file. Escape closes.";

const URL: &str = "URL";
const BACK: &str = "Back";
const FORWARD: &str = "Forward";
const RELOAD: &str = "Reload";
const GO: &str = "Go";
const ASSESS: &str = "Assess";
const SAVE_DOC: &str = "Save doc";

const RESULTS: &str = "Results";
const SEARCH_LINE: &str = "Down chooses a result, Enter opens it.";

const PAIR: &str = "Pair a device\u{2026}";
const SYNC_NOW: &str = "Sync now";
const RENAME_THIS: &str = "Rename this device";

/// The document every shell holds, so that the canvas has a card.
const NOTE: &str = "Field note";

/// The drawn words of a row's buttons, which RH7 and RH8 keep (« Keep », « Dismiss », « Del »; « R »,
/// « Q », « Del »).
const DRAWN_DEL: &str = "Del";
const DRAWN_R: &str = "R";
const DRAWN_Q: &str = "Q";

const BUTTONS: [Role; 2] = [Role::Button, Role::DefaultButton];

/// A window small enough that its list scrolls.
const SMALL: Rect = Rect::new(80.0, 60.0, 720.0, 330.0);
/// A window large enough for its whole list.
const LARGE: Rect = Rect::new(60.0, 30.0, 1220.0, 740.0);

// ======================================================================= the shell

/// A shell with two lanes (« Thread 000 », « Thread 001 ») and one document in the first, and what
/// must live as long as it (a folder, a paired device's handle).
struct Fx {
    l: L,
    keep: Vec<Box<dyn Any>>,
    /// The commands the paired devices' node received, when the shell has one.
    node: Option<tokio::sync::mpsc::Receiver<P2pCommand>>,
    commands: usize,
    /// The theme the shell started in. The theme is saved in a file every shell of the process reads
    /// when it starts, and the palette is one per process: a test compares whether its own shell's
    /// theme changed, never which theme it has.
    theme: String,
}

impl Drop for Fx {
    fn drop(&mut self) {
        // Back to the configuration's default theme, saved, so that shells dropped in any order leave
        // the process's theme as it was before these tests.
        if self.l.app.theme_name != sovereign_core::config::AppConfig::default().ui.theme {
            self.l.app.toggle_theme();
        }
        shut_runtime(&mut self.l.app);
    }
}

fn fx(what: &str) -> Fx {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let mut l = lanes(&format!("c-reach-b-{what}-{n}"), 2);
    l.doc_in(0, NOTE);
    let theme = l.app.theme_name.clone();
    frames(&mut l.app, 2);
    Fx { l, keep: Vec::new(), node: None, commands: 0, theme }
}

impl Fx {
    fn app(&mut self) -> &mut App {
        &mut self.l.app
    }

    fn trashed(&self, id: &str) -> bool {
        let docs = self.l.docs();
        self.l.app.rt.block_on(docs.read(id)).map(|v| v.trashed_at.is_some()).unwrap_or(false)
    }

    fn trash(&mut self, id: &str) {
        let docs = self.l.docs();
        self.l.app.rt.block_on(docs.trash(id)).expect("trashed");
    }

    fn said(&self) -> Option<(String, String)> {
        self.l.app.notice.as_ref().map(|n| n.said.clone())
    }

    /// The commands the node has received so far, counted once each.
    fn node_commands(&mut self) -> usize {
        if let Some(rx) = self.node.as_mut() {
            while rx.try_recv().is_ok() {
                self.commands += 1;
            }
        }
        self.commands
    }
}

fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.build_scene(W, H);
    }
}

/// A screen reader's action on `id`, then frames.
fn sr(app: &mut App, id: NodeId, action: Action) {
    app.a11y_action(ActionRequest { action, target_tree: TreeId::ROOT, target_node: id, data: None });
    frames(app, 2);
}

/// A key as `window_event` hands it, with `mods` held: the whole key path.
fn press(app: &mut App, k: Key, mods: ModifiersState) {
    let text: Option<String> = match &k {
        Key::Character(c) if !mods.control_key() => Some(c.to_string()),
        Key::Named(NamedKey::Enter) => Some("\r".to_string()),
        Key::Named(NamedKey::Space) => Some(" ".to_string()),
        _ => None,
    };
    app.mods = mods;
    app.ctrl_down = mods.control_key();
    app.key_pressed(&k, text.as_deref(), mods);
    app.mods = ModifiersState::empty();
    app.ctrl_down = false;
    frames(app, 2);
}

fn named(app: &mut App, k: NamedKey) {
    press(app, Key::Named(k), ModifiersState::empty());
}

fn down(app: &mut App) {
    named(app, NamedKey::ArrowDown);
}

fn up(app: &mut App) {
    named(app, NamedKey::ArrowUp);
}

fn enter(app: &mut App) {
    named(app, NamedKey::Enter);
}

fn space(app: &mut App) {
    named(app, NamedKey::Space);
}

fn tab(app: &mut App, shift: bool) {
    let mods = if shift { ModifiersState::SHIFT } else { ModifiersState::empty() };
    press(app, Key::Named(NamedKey::Tab), mods);
}

fn ctrl_tab(app: &mut App, shift: bool) {
    let mods = if shift { ModifiersState::CONTROL | ModifiersState::SHIFT } else { ModifiersState::CONTROL };
    press(app, Key::Named(NamedKey::Tab), mods);
}

fn letter(app: &mut App, c: &str) {
    press(app, Key::Character(c.into()), ModifiersState::empty());
}

fn type_text(app: &mut App, s: &str) {
    for c in s.chars() {
        let t = c.to_string();
        app.key_pressed(&Key::Character(t.as_str().into()), Some(&t), ModifiersState::empty());
    }
    frames(app, 2);
}

/// A pointer click at `p`, as the window's release does.
fn click(app: &mut App, p: Point) {
    app.cursor = (p.x, p.y);
    app.handle_click(p.x, p.y);
    frames(app, 2);
}

fn wheel(app: &mut App, lines_down: f64) {
    let body = top_body(app);
    app.cursor = ((body.x0 + body.x1) * 0.5, (body.y0 + body.y1) * 0.5);
    app.wheel_turned(0.0, -lines_down);
    frames(app, 2);
}

fn centre(r: Rect) -> Point {
    Point::new((r.x0 + r.x1) * 0.5, (r.y0 + r.y1) * 0.5)
}

/// `s` with each run of white space made one space, trimmed.
fn flat(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ======================================================================= the windows

fn kind_name(k: WindowKind) -> &'static str {
    match k {
        WindowKind::Doc => "Doc",
        WindowKind::Inbox => "Inbox",
        WindowKind::Chat => "Chat",
        WindowKind::Settings => "Settings",
        WindowKind::Search => "Search",
        WindowKind::History => "History",
        WindowKind::Models => "Models",
        WindowKind::Pii => "Pii",
        WindowKind::Browser => "Browser",
        WindowKind::Devices => "Devices",
        WindowKind::Alerts => "Alerts",
        WindowKind::PreviousValues => "PreviousValues",
    }
}

fn windows(app: &App) -> Vec<&'static str> {
    app.windows.iter().map(|w| kind_name(w.content.kind())).collect()
}

fn top_window(app: &App) -> Option<&'static str> {
    app.windows.last().map(|w| kind_name(w.content.kind()))
}

fn open(app: &mut App, kind: WindowKind) {
    app.focus_or_toggle(kind);
    frames(app, 2);
    assert_eq!(top_window(app), Some(kind_name(kind)), "setup: the {} window opens on top", kind_name(kind));
}

fn top_bounds(app: &App) -> Rect {
    app.windows.last().expect("a window is open").bounds
}

fn top_body(app: &App) -> Rect {
    window_chrome(top_bounds(app)).2
}

/// Places the window on top at `r`, then frames.
fn place(app: &mut App, r: Rect) {
    let i = app.windows.len() - 1;
    app.windows[i].bounds = r;
    frames(app, 3);
}

/// Where the last frame drew `text` inside the window on top (not the status line).
fn drawn(app: &App, text: &str) -> Vec<Rect> {
    let b = top_bounds(app);
    crate::a11y_bounds::drawn(text)
        .into_iter()
        .filter(|r| {
            let c = centre(*r);
            c.x >= b.x0 && c.x <= b.x1 && r.y0 < H - crate::canvas::STATUS_H
        })
        .collect()
}

/// Whether `text` was drawn wholly between `top` and `bottom` by the last frame.
fn drawn_between(app: &App, text: &str, top: f64, bottom: f64) -> Result<(), String> {
    let at = drawn(app, text);
    if at.iter().any(|r| r.y0 >= top - 0.5 && r.y1 <= bottom + 0.5) {
        Ok(())
    } else {
        Err(format!("« {text} » is not drawn wholly between {top:.1} and {bottom:.1}: drawn at {at:?}"))
    }
}

/// The open documents' windows, by document id.
fn open_docs(app: &App) -> Vec<String> {
    app.windows
        .iter()
        .filter_map(|w| match &w.content {
            WindowContent::Doc(d) => Some(d.doc_id.clone()),
            _ => None,
        })
        .collect()
}

// ======================================================================= the tree

/// The tree the shell gives the adapter, after two frames.
struct T {
    up: TreeUpdate,
}

impl T {
    fn of(app: &mut App) -> T {
        frames(app, 2);
        T { up: app.build_a11y_tree() }
    }

    fn node(&self, id: NodeId) -> Option<&Node> {
        self.up.nodes.iter().find(|(i, _)| *i == id).map(|(_, n)| n)
    }

    fn spoken(&self, id: NodeId) -> String {
        crate::a11y_spoken::spoken_name(&self.up.nodes, id)
    }

    fn role(&self, id: NodeId) -> Option<Role> {
        self.node(id).map(|n| n.role())
    }

    fn desc(&self, id: NodeId) -> String {
        self.node(id).and_then(|n| n.description()).unwrap_or_default().to_string()
    }

    fn selected(&self, id: NodeId) -> bool {
        self.node(id).and_then(|n| n.is_selected()) == Some(true)
    }

    fn clicks(&self, id: NodeId) -> bool {
        self.node(id).is_some_and(|n| n.supports_action(Action::Click))
    }

    /// The nodes reachable from the root, in document order.
    fn order(&self) -> Vec<NodeId> {
        let root = self.up.tree.as_ref().map(|t| t.root).unwrap_or(NodeId(0));
        self.below(root)
    }

    /// `root` and every node under it, in document order.
    fn below(&self, root: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut stack = vec![root];
        let mut seen = std::collections::HashSet::new();
        while let Some(id) = stack.pop() {
            if !seen.insert(id) {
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

    fn of_role(&self, role: Role) -> Vec<NodeId> {
        self.order().into_iter().filter(|id| self.role(*id) == Some(role)).collect()
    }

    fn named(&self, roles: &[Role], name: &str) -> Vec<NodeId> {
        self.order().into_iter().filter(|id| self.role(*id).is_some_and(|r| roles.contains(&r)) && self.spoken(*id) == name).collect()
    }

    fn one(&self, roles: &[Role], name: &str) -> NodeId {
        let v = self.named(roles, name);
        assert_eq!(v.len(), 1, "one {roles:?} named « {name} » in the tree, found {}:\n{}", v.len(), self.dump());
        v[0]
    }

    /// The nodes named `name` of `roles` under `root`.
    fn under(&self, root: NodeId, roles: &[Role], name: &str) -> Vec<NodeId> {
        self.below(root)
            .into_iter()
            .filter(|id| self.role(*id).is_some_and(|r| roles.contains(&r)) && self.spoken(*id) == name)
            .collect()
    }

    fn focus(&self) -> NodeId {
        self.up.focus
    }

    fn focused(&self) -> (Option<Role>, String) {
        (self.role(self.up.focus), self.spoken(self.up.focus))
    }

    /// The spoken names of the reachable nodes that are not buttons, in document order: the lines.
    fn lines(&self) -> Vec<String> {
        self.order()
            .into_iter()
            .filter(|id| !self.role(*id).is_some_and(|r| BUTTONS.contains(&r)))
            .map(|id| self.spoken(id))
            .collect()
    }

    /// Where `first` then `second` are said: as one line holding both, joined by a space, or as two
    /// lines one after the other. The place of the (first) line in `lines()`.
    fn says_in_order(&self, first: &str, second: &str) -> Option<usize> {
        let lines = self.lines();
        let joined = format!("{first} {second}");
        if let Some(i) = lines.iter().position(|l| *l == joined) {
            return Some(i);
        }
        lines.windows(2).position(|w| w[0] == first && w[1] == second)
    }

    fn says(&self, line: &str) -> bool {
        self.lines().iter().any(|l| l == line)
    }

    fn dump(&self) -> String {
        self.order()
            .into_iter()
            .map(|id| {
                let n = self.node(id).expect("reachable");
                let f = if id == self.up.focus { " <focus>" } else { "" };
                let click = if n.supports_action(Action::Click) { " [Click]" } else { "" };
                let sel = if n.is_selected() == Some(true) { " [selected]" } else { "" };
                let d = n.description().map(|d| format!(" / {d:?}")).unwrap_or_default();
                format!("{:?} {:?} {:?}{d}{click}{sel}{f}", id, n.role(), self.spoken(id))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

// ======================================================================= Settings: the fixtures

fn settings(app: &App) -> &crate::panels::SettingsPanel {
    match app.windows.iter().rev().find_map(|w| match &w.content {
        WindowContent::Settings(s) => Some(s),
        _ => None,
    }) {
        Some(s) => s,
        None => panic!("the Settings window is open"),
    }
}

fn settings_mut(app: &mut App) -> &mut crate::panels::SettingsPanel {
    match app.windows.iter_mut().rev().find_map(|w| match &mut w.content {
        WindowContent::Settings(s) => Some(s),
        _ => None,
    }) {
        Some(s) => s,
        None => panic!("the Settings window is open"),
    }
}

fn shown_tab(app: &App) -> String {
    let s = settings(app);
    s.tabs[s.active].clone()
}

fn tab_index(app: &App, starts: &str) -> usize {
    settings(app).tabs.iter().position(|t| t.starts_with(starts)).unwrap_or_else(|| panic!("a tab « {starts}… »"))
}

/// Settings open, on top, at `bounds`.
fn settings_open(f: &mut Fx, bounds: Rect) {
    open(f.app(), WindowKind::Settings);
    place(f.app(), bounds);
}

/// Shows the tab whose label starts with `starts`, as a setup step (not by the keys under test).
fn show_tab(f: &mut Fx, starts: &str) {
    let i = tab_index(&f.l.app, starts);
    settings_mut(f.app()).set_active(i);
    frames(f.app(), 3);
}

/// `titles` made as documents and moved to the trash, one after the other (in the first lane).
fn trashed(f: &mut Fx, titles: &[&str]) -> Vec<String> {
    let ids: Vec<String> = titles.iter().map(|t| f.l.doc_in(0, t)).collect();
    for id in &ids {
        f.trash(id);
    }
    ids
}

/// A thread « Gone » holding « Lost page », deleted: its document is in the trash and needs a thread.
fn a_deleted_thread(f: &mut Fx) -> String {
    let store = f.l.store.clone();
    let gone = f.l.app.rt.block_on(store.create_thread(Thread::new("Gone".into(), String::new()))).unwrap().id_string().unwrap();
    let svc = f.l.docs();
    let id = f.l.app.rt.block_on(svc.create(new_user_document("Lost page", &gone, "text"))).unwrap().id;
    f.l.app.rt.block_on(sovereign_docs::delete_thread_to_trash(&svc, store.as_ref(), &gone)).expect("thread deleted");
    f.app().load_workspace_now();
    id
}

/// The keys of the shown tab's rows that act, in the drawn order, as `trash_ui::settings_rows` says
/// what a click on each does (the trash's tab), or « Theme » and « Bubble style » (Profile).
fn acting_rows(app: &App) -> Vec<String> {
    let s = settings(app);
    let shown = &s.tabs[s.active];
    if shown == PROFILE {
        return vec![THEME.to_string(), BUBBLE_STYLE.to_string()];
    }
    if shown.starts_with("Trash") {
        let (rows, acts) = crate::trash_ui::settings_rows(app.trash.as_ref());
        return rows.into_iter().zip(acts).filter(|(_, a)| a.is_some()).map(|((_, k, _), _)| k).collect();
    }
    Vec::new()
}

/// The drawn value of the shown tab's row keyed `key`.
fn row_value(app: &App, key: &str) -> String {
    settings(app)
        .rows_src
        .iter()
        .find(|(h, k, _)| !*h && k == key)
        .map(|(_, _, v)| v.clone())
        .unwrap_or_else(|| panic!("a row « {key} » on the shown tab"))
}

/// The one tab panel in the tree.
fn tab_panel(t: &T) -> NodeId {
    let v = t.of_role(Role::TabPanel);
    assert_eq!(v.len(), 1, "RH5: one tab panel in the tree, found {}:\n{}", v.len(), t.dump());
    v[0]
}

/// The row button named `key` inside the tab panel.
fn row_button(t: &T, key: &str) -> NodeId {
    let p = tab_panel(t);
    let v = t.under(p, &BUTTONS, key);
    assert_eq!(v.len(), 1, "RH6: one button « {key} » inside the tab panel, found {}:\n{}", v.len(), t.dump());
    v[0]
}

/// The row whose button holds the tree's focus inside the tab panel, if any.
fn chosen_row(t: &T) -> Option<String> {
    let panels = t.of_role(Role::TabPanel);
    let f = t.focus();
    let inside = panels.iter().any(|p| t.below(*p).contains(&f));
    (inside && t.role(f).is_some_and(|r| BUTTONS.contains(&r))).then(|| t.spoken(f))
}

/// Where the list of Settings rows starts: under the tab bar, and under the keys line where one is
/// drawn.
fn settings_list_top(app: &App) -> f64 {
    let mut top = drawn(app, PROFILE).iter().map(|r| r.y1).fold(top_body(app).y0, f64::max);
    for line in [TAB_KEYS.to_string(), ROW_KEYS.to_string(), SCROLL_KEYS.to_string(), format!("{TAB_KEYS} {ROW_KEYS}"), format!("{TAB_KEYS} {SCROLL_KEYS}")] {
        for r in drawn(app, &line) {
            top = top.max(r.y1);
        }
    }
    top
}

/// What a Settings action leaves, read through the same seams for both hands: whether the shell's
/// theme changed, the picker, the trash (which documents are still in it), the trash's dialog, the
/// notice, the windows.
fn settings_state(f: &Fx, ids: &[String]) -> String {
    // The twins are two stores: a target is said by its kind and the dialog's title, never by an id.
    let modal = match &f.l.app.trash_modal {
        Some(TrashModal::ChooseThread { target, title, .. }) => {
            let kind = match target {
                crate::trash_ui::RestoreTarget::One(_) => "one",
                crate::trash_ui::RestoreTarget::Group(_) => "group",
            };
            format!("choose {kind} {title:?}")
        }
        Some(TrashModal::ConfirmEmpty { count }) => format!("confirm empty {count}"),
        None => "no dialog".into(),
    };
    let still: Vec<bool> = ids.iter().map(|id| f.trashed(id)).collect();
    format!(
        "theme changed {}; picker {}; trashed {:?}; {modal}; notice {:?}; windows {:?}",
        f.l.app.theme_name != f.theme,
        f.l.app.bubble_picker,
        still,
        f.said(),
        windows(&f.l.app)
    )
}

// ======================================================================= RH5

/// RH5: the tabs are a tab list named « Settings », each tab named as drawn (« Trash (N) » with its
/// count), the shown one selected; then a tab panel named by the shown tab, holding its rows.
#[test]
fn rh5_the_tabs_are_a_tab_list_the_shown_one_selected_then_its_tab_panel() {
    let mut f = fx("rh5-list");
    trashed(&mut f, &["Old note A", "Old note B"]);
    settings_open(&mut f, LARGE);
    let drawn_tabs = settings(&f.l.app).tabs.clone();
    assert!(drawn_tabs.iter().any(|t| t == "Trash (2)"), "setup: the trash's tab is drawn with its count: {drawn_tabs:?}");
    for shown in [PROFILE, "Trash"] {
        show_tab(&mut f, shown);
        let t = T::of(f.app());
        let lists = t.named(&[Role::TabList], SETTINGS);
        assert_eq!(lists.len(), 1, "RH5: one tab list named « Settings », found {}:\n{}", lists.len(), t.dump());
        let tabs: Vec<NodeId> = t.below(lists[0]).into_iter().filter(|id| t.role(*id) == Some(Role::Tab)).collect();
        let names: Vec<String> = tabs.iter().map(|id| t.spoken(*id)).collect();
        assert_eq!(names, drawn_tabs, "RH5: each tab a tab node named as drawn, in order:\n{}", t.dump());
        let selected: Vec<String> = tabs.iter().filter(|id| t.selected(**id)).map(|id| t.spoken(*id)).collect();
        assert_eq!(selected, vec![shown_tab(&f.l.app)], "RH5: the shown tab, and it alone, is selected:\n{}", t.dump());
        let panel = tab_panel(&t);
        assert_eq!(t.spoken(panel), shown_tab(&f.l.app), "RH5: the tab panel is named by the shown tab:\n{}", t.dump());
        let order = t.order();
        let at = |id: NodeId| order.iter().position(|i| *i == id).unwrap();
        assert!(at(panel) > at(lists[0]), "RH5: the tab panel comes after the tab list:\n{}", t.dump());
        let first_acting = acting_rows(&f.l.app).into_iter().next().expect("setup: the tab has a row that acts");
        assert_eq!(
            t.under(panel, &BUTTONS, &first_acting).len(),
            1,
            "RH5, RH6: the tab panel holds its rows (« {first_acting} »):\n{}",
            t.dump()
        );
    }
}

/// RH5: the window still opens on « Profile », in the drawing and in the tree.
#[test]
fn rh5_the_window_still_opens_on_profile() {
    let mut f = fx("rh5-opens");
    settings_open(&mut f, LARGE);
    assert_eq!(shown_tab(&f.l.app), PROFILE, "RH5: Settings opens on « Profile »");
    let t = T::of(f.app());
    let selected: Vec<String> = t.of_role(Role::Tab).into_iter().filter(|id| t.selected(*id)).map(|id| t.spoken(id)).collect();
    assert_eq!(selected, vec![PROFILE.to_string()], "RH5: the selected tab in the tree is « Profile »:\n{}", t.dump());
}

/// The tab the tree says is selected.
fn selected_tab(app: &mut App) -> Option<String> {
    let t = T::of(app);
    t.of_role(Role::Tab).into_iter().find(|id| t.selected(*id)).map(|id| t.spoken(id))
}

/// RH5: from `start`, the key `step` shows the tab `want` (an index), in the panel and in the tree,
/// at the top of its rows.
fn rh5_step(f: &mut Fx, step: &dyn Fn(&mut App), what: &str, want: usize) {
    step(f.app());
    let s = settings(&f.l.app);
    assert_eq!(s.active, want, "RH5: {what} shows tab {want} (« {} »); it shows « {} »", s.tabs[want], s.tabs[s.active]);
    assert_eq!(s.scroll, 0.0, "RH5: a tab shown by a key comes in at the top of its rows ({what})");
    let name = s.tabs[want].clone();
    assert_eq!(selected_tab(f.app()), Some(name), "RH5: the tree selects the tab shown ({what})");
}

/// RH5: Left and Right show the previous and the next tab, from the last to the first and back.
#[test]
fn rh5_left_and_right_show_the_previous_and_next_tab_around() {
    let mut f = fx("rh5-left-right");
    settings_open(&mut f, LARGE);
    let n = settings(&f.l.app).tabs.len();
    rh5_step(&mut f, &|a| named(a, NamedKey::ArrowLeft), "Left on the first tab", n - 1);
    rh5_step(&mut f, &|a| named(a, NamedKey::ArrowRight), "Right on the last tab", 0);
    rh5_step(&mut f, &|a| named(a, NamedKey::ArrowRight), "Right", 1);
    rh5_step(&mut f, &|a| named(a, NamedKey::ArrowLeft), "Left", 0);
}

/// RH5: Ctrl+Tab and Ctrl+Shift+Tab show the next and the previous tab, from the last to the first
/// and back.
#[test]
fn rh5_ctrl_tab_and_ctrl_shift_tab_show_the_next_and_previous_tab_around() {
    let mut f = fx("rh5-ctrl-tab");
    settings_open(&mut f, LARGE);
    let n = settings(&f.l.app).tabs.len();
    rh5_step(&mut f, &|a| ctrl_tab(a, true), "Ctrl+Shift+Tab on the first tab", n - 1);
    rh5_step(&mut f, &|a| ctrl_tab(a, false), "Ctrl+Tab on the last tab", 0);
    rh5_step(&mut f, &|a| ctrl_tab(a, false), "Ctrl+Tab", 1);
    rh5_step(&mut f, &|a| ctrl_tab(a, true), "Ctrl+Shift+Tab", 0);
}

/// The tab panel's contents as the tree says them: each node's role and name, in order.
fn panel_contents(t: &T) -> Vec<(Option<Role>, String)> {
    let p = tab_panel(t);
    t.below(p).into_iter().skip(1).map(|id| (t.role(id), t.spoken(id))).collect()
}

/// The drawn tab label's centre.
fn tab_point(app: &App, label: &str) -> Point {
    let at = drawn(app, label);
    assert!(!at.is_empty(), "setup: the tab « {label} » is drawn");
    centre(at[0])
}

/// RH5: a tab shown by a key comes in as a click brings it: the same tab, at the top of its rows, the
/// same rows. The tab before it was scrolled first.
#[test]
fn rh5_a_tab_shown_by_a_key_comes_in_as_a_click_brings_it() {
    let build = |what: &str| {
        let mut f = fx(what);
        trashed(&mut f, &["Old note A"]);
        settings_open(&mut f, SMALL);
        wheel(f.app(), 3.0);
        assert!(settings(&f.l.app).scroll > 0.0, "setup: « Profile » is scrolled");
        f
    };
    let mut clicked = build("rh5-click-twin");
    let ai = settings(&clicked.l.app).tabs[1].clone();
    let p = tab_point(&clicked.l.app, &ai);
    click(clicked.app(), p);
    assert_eq!(shown_tab(&clicked.l.app), ai, "setup: a click on « {ai} » shows it");

    let mut keyed = build("rh5-key-twin");
    named(keyed.app(), NamedKey::ArrowRight);
    assert_eq!(shown_tab(&keyed.l.app), ai, "RH5: Right shows « {ai} », as the click does");
    assert_eq!(settings(&keyed.l.app).scroll, settings(&clicked.l.app).scroll, "RH5: at the top of its rows, as the click brings it");
    let (tk, tc) = (T::of(keyed.app()), T::of(clicked.app()));
    assert_eq!(panel_contents(&tk), panel_contents(&tc), "RH5: the same rows in the tree as after the click");
}

/// RH5: a screen reader's Click on a tab shows the rows a click on it shows, for a tab with no row
/// that acts and for the trash's.
#[test]
fn rh5_a_screen_readers_click_on_a_tab_shows_the_rows_a_click_shows() {
    for starts in ["Security", "Trash"] {
        let build = |what: &str| {
            let mut f = fx(what);
            trashed(&mut f, &["Old note A", "Old note B"]);
            settings_open(&mut f, LARGE);
            f
        };
        let mut clicked = build(&format!("rh5-sr-click-{starts}"));
        let label = settings(&clicked.l.app).tabs[tab_index(&clicked.l.app, starts)].clone();
        let p = tab_point(&clicked.l.app, &label);
        click(clicked.app(), p);
        assert_eq!(shown_tab(&clicked.l.app), label, "setup: the click shows « {label} »");

        let mut heard = build(&format!("rh5-sr-heard-{starts}"));
        let t = T::of(heard.app());
        let tabs = t.named(&[Role::Tab], &label);
        assert_eq!(tabs.len(), 1, "RH5: one tab « {label} » in the tree:\n{}", t.dump());
        assert!(t.clicks(tabs[0]), "RH5: the tab « {label} », not shown, carries Click:\n{}", t.dump());
        sr(heard.app(), tabs[0], Action::Click);
        assert_eq!(shown_tab(&heard.l.app), label, "RH5: a screen reader's Click on « {label} » shows it");
        let (th, tc) = (T::of(heard.app()), T::of(clicked.app()));
        assert_eq!(panel_contents(&th), panel_contents(&tc), "RH5: the rows a click shows, for « {label} »");
        assert_eq!(selected_tab(heard.app()), Some(label.clone()), "RH5: the tree selects « {label} »");
    }
}

/// RH5: on a tab with no row that acts (« AI »), Up and Down scroll its rows as the wheel does: Down
/// goes as far as the wheel goes, its last row then drawn whole; Up comes back to its top.
#[test]
fn rh5_on_a_tab_with_no_row_that_acts_up_and_down_scroll_as_the_wheel_does() {
    let build = |what: &str| {
        let mut f = fx(what);
        settings_open(&mut f, SMALL);
        show_tab(&mut f, "AI");
        assert!(acting_rows(&f.l.app).is_empty(), "setup: « AI » has no row that acts");
        f
    };
    let mut wheeled = build("rh5-scroll-wheel");
    for _ in 0..20 {
        wheel(wheeled.app(), 1.0);
    }
    let wheel_end = settings(&wheeled.l.app).scroll;
    assert!(wheel_end > 0.0, "setup: the wheel scrolls « AI » in a small window");

    let mut keyed = build("rh5-scroll-keys");
    let mut last = settings(&keyed.l.app).scroll;
    let mut moved = false;
    for _ in 0..40 {
        down(keyed.app());
        let now = settings(&keyed.l.app).scroll;
        assert!(now >= last, "RH5: Down scrolls the rows down, never up ({last} then {now})");
        moved |= now > last;
        last = now;
    }
    assert!(moved, "RH5: Down scrolls the rows of a tab with no row that acts");
    assert!(
        (last - wheel_end).abs() < 0.5,
        "RH5: Down reaches the end the wheel reaches (keys {last}, wheel {wheel_end})"
    );
    let (top, bottom) = (settings_list_top(&keyed.l.app), top_body(&keyed.l.app).y1);
    if let Err(e) = drawn_between(&keyed.l.app, "Models & trust", top, bottom) {
        panic!("RH5: after Down to the end, the tab's last row is reached: {e}");
    }
    for _ in 0..40 {
        up(keyed.app());
    }
    assert_eq!(settings(&keyed.l.app).scroll, 0.0, "RH5: Up comes back to the top of the rows");
}

// ======================================================================= RH6

/// RH6 and the two patterns: when Settings opens, no row is chosen, so Enter and Space at once act on
/// nothing.
#[test]
fn rh6_when_settings_opens_no_row_is_chosen_and_a_key_at_once_acts_on_nothing() {
    let mut f = fx("rh6-opens");
    settings_open(&mut f, LARGE);
    let t = T::of(f.app());
    assert_eq!(chosen_row(&t), None, "RH6: no row holds the focus when Settings opens:\n{}", t.dump());
    let theme = f.l.app.theme_name.clone();
    enter(f.app());
    space(f.app());
    assert_eq!(f.l.app.theme_name, theme, "RH6: Enter and Space at once change no theme");
    assert!(!f.l.app.bubble_picker, "RH6: Enter and Space at once open no picker");
    assert_eq!(top_window(&f.l.app), Some("Settings"), "RH6: Settings stays open");
}

/// RH6: on a tab just shown, Down chooses the first row that acts and moves the tree's focus to it;
/// Down and Up move among the rows that act.
#[test]
fn rh6_down_and_up_choose_among_the_profile_rows_that_act_and_the_focus_follows() {
    let mut f = fx("rh6-down-up");
    settings_open(&mut f, LARGE);
    for (step, want) in [("Down", THEME), ("Down", BUBBLE_STYLE), ("Up", THEME)] {
        if step == "Down" {
            down(f.app());
        } else {
            up(f.app());
        }
        let t = T::of(f.app());
        assert_eq!(chosen_row(&t).as_deref(), Some(want), "RH6: after {step}, « {want} » holds the focus:\n{}", t.dump());
    }
}

/// RH6 and the two patterns: the first Up on a tab just shown chooses its last row that acts.
#[test]
fn rh6_the_first_up_chooses_the_last_row_that_acts() {
    let mut f = fx("rh6-first-up");
    settings_open(&mut f, LARGE);
    up(f.app());
    let t = T::of(f.app());
    assert_eq!(chosen_row(&t).as_deref(), Some(BUBBLE_STYLE), "RH6: the first Up chooses the last row:\n{}", t.dump());
}

/// The point where Settings draws the row keyed `key` (its key's text).
fn row_point(app: &App, key: &str) -> Point {
    let (top, bottom) = (settings_list_top(app), top_body(app).y1);
    let at: Vec<Rect> = drawn(app, key).into_iter().filter(|r| r.y0 >= top - 0.5 && r.y1 <= bottom + 0.5).collect();
    assert!(!at.is_empty(), "setup: the row « {key} » is drawn in the list: {:?}", drawn(app, key));
    centre(at[0])
}

/// Chooses the row keyed `key` by Down from nothing chosen, on the shown tab.
fn choose_row(f: &mut Fx, key: &str) {
    let rows = acting_rows(&f.l.app);
    let at = rows.iter().position(|r| r == key).unwrap_or_else(|| panic!("setup: « {key} » acts, among {rows:?}"));
    for _ in 0..=at {
        down(f.app());
    }
}

/// RH6, RH12: Enter and Space on « Theme » do what a click on it does.
#[test]
fn rh6_enter_and_space_on_theme_do_what_a_click_on_it_does() {
    let mut clicked = fx("rh6-theme-click");
    settings_open(&mut clicked, LARGE);
    let before = clicked.l.app.theme_name.clone();
    let p = row_point(&clicked.l.app, THEME);
    click(clicked.app(), p);
    assert_ne!(clicked.l.app.theme_name, before, "setup: a click on « Theme » toggles the theme");
    let want = settings_state(&clicked, &[]);

    for (k, which) in [("Enter", true), ("Space", false)] {
        let mut keyed = fx(&format!("rh6-theme-{k}"));
        settings_open(&mut keyed, LARGE);
        choose_row(&mut keyed, THEME);
        if which {
            enter(keyed.app());
        } else {
            space(keyed.app());
        }
        assert_eq!(settings_state(&keyed, &[]), want, "RH6, RH12: {k} on « Theme » does what a click on it does");
    }
}

/// RH6, RH12: Enter on « Bubble style » opens its picker, as a click on it does.
#[test]
fn rh6_enter_on_bubble_style_does_what_a_click_on_it_does() {
    let mut clicked = fx("rh6-bubble-click");
    settings_open(&mut clicked, LARGE);
    let p = row_point(&clicked.l.app, BUBBLE_STYLE);
    click(clicked.app(), p);
    assert!(clicked.l.app.bubble_picker, "setup: a click on « Bubble style » opens the picker");

    let mut keyed = fx("rh6-bubble-enter");
    settings_open(&mut keyed, LARGE);
    choose_row(&mut keyed, BUBBLE_STYLE);
    enter(keyed.app());
    assert_eq!(settings_state(&keyed, &[]), settings_state(&clicked, &[]), "RH6: Enter on « Bubble style » does what the click does");
    assert_eq!(keyed.l.app.on_top(), OnTop::BubblePicker, "RH6: the picker is on top");
}

/// The trash's tab with a deleted thread's document and three documents of live threads, Settings at
/// `bounds`. The ids: the deleted thread's document first.
fn trash_tab(f: &mut Fx, bounds: Rect) -> Vec<String> {
    let lost = a_deleted_thread(f);
    let mut ids = vec![lost];
    ids.extend(trashed(f, &["Old note A", "Old note B", "Old note C"]));
    settings_open(f, bounds);
    show_tab(f, "Trash");
    ids
}

/// RH6: on the trash's tab, Down goes through each row that acts, in the drawn order, and the tree's
/// focus follows.
#[test]
fn rh6_on_the_trash_tab_the_keys_reach_each_row_that_acts_in_order() {
    let mut f = fx("rh6-trash-order");
    trash_tab(&mut f, LARGE);
    let rows = acting_rows(&f.l.app);
    assert!(rows.len() >= 5, "setup: restore all, four documents and « Empty trash »: {rows:?}");
    for (i, want) in rows.iter().enumerate() {
        down(f.app());
        let t = T::of(f.app());
        assert_eq!(chosen_row(&t).as_deref(), Some(want.as_str()), "RH6: Down {} chooses « {want} »:\n{}", i + 1, t.dump());
    }
    for want in rows.iter().rev().skip(1) {
        up(f.app());
        let t = T::of(f.app());
        assert_eq!(chosen_row(&t).as_deref(), Some(want.as_str()), "RH6: Up chooses « {want} »:\n{}", t.dump());
    }
}

/// RH6, RH12: Enter on each kind of row of the trash's tab does what a click on the row does: a
/// document of a live thread is restored, a deleted thread's document opens the chooser, « Restore all
/// into a thread… » opens it for the thread, « Empty trash » asks.
#[test]
fn rh6_enter_on_each_kind_of_trash_row_does_what_a_click_on_it_does() {
    let probe = {
        let mut f = fx("rh6-trash-probe");
        trash_tab(&mut f, LARGE);
        acting_rows(&f.l.app)
    };
    let kinds: Vec<String> = ["Old note B", "Lost page", RESTORE_ALL, EMPTY_TRASH]
        .iter()
        .map(|k| probe.iter().find(|r| r.as_str() == *k).cloned().unwrap_or_else(|| panic!("setup: « {k} » acts: {probe:?}")))
        .collect();
    for key in kinds {
        let mut clicked = fx("rh6-trash-click");
        let ids_c = trash_tab(&mut clicked, LARGE);
        let p = row_point(&clicked.l.app, &key);
        click(clicked.app(), p);
        let want = settings_state(&clicked, &ids_c);
        assert_ne!(want, {
            let mut idle = fx("rh6-trash-idle");
            let ids_i = trash_tab(&mut idle, LARGE);
            settings_state(&idle, &ids_i)
        }, "setup: a click on « {key} » does something");

        let mut keyed = fx("rh6-trash-enter");
        let ids_k = trash_tab(&mut keyed, LARGE);
        choose_row(&mut keyed, &key);
        enter(keyed.app());
        assert_eq!(settings_state(&keyed, &ids_k), want, "RH6, RH12: Enter on « {key} » does what the click on it does");
    }
}

/// RH6: after an action, the choice goes to the row that now stands at its place: B restored, C is
/// chosen, and Enter restores C.
#[test]
fn rh6_after_an_action_the_choice_goes_to_the_row_now_at_its_place() {
    let mut f = fx("rh6-after");
    let ids = trashed(&mut f, &["Old note A", "Old note B", "Old note C"]);
    settings_open(&mut f, LARGE);
    show_tab(&mut f, "Trash");
    let rows = acting_rows(&f.l.app);
    let docs: Vec<String> = rows.iter().filter(|r| r.starts_with("Old note")).cloned().collect();
    assert_eq!(docs.len(), 3, "setup: three documents: {rows:?}");
    let (second, third) = (docs[1].clone(), docs[2].clone());
    choose_row(&mut f, &second);
    enter(f.app());
    let id_of = |title: &str| ids[["Old note A", "Old note B", "Old note C"].iter().position(|t| *t == title).unwrap()].clone();
    assert!(!f.trashed(&id_of(&second)), "RH6: Enter on the chosen row restores « {second} »");
    let t = T::of(f.app());
    assert_eq!(chosen_row(&t).as_deref(), Some(third.as_str()), "RH6: the choice goes to the row now at its place:\n{}", t.dump());
    enter(f.app());
    assert!(!f.trashed(&id_of(&third)), "RH6: Enter then restores « {third} »");
}

/// RH6: after an action that leaves no row that acts, the choice goes to none: Enter then does
/// nothing.
#[test]
fn rh6_after_an_action_that_leaves_no_row_that_acts_the_choice_goes_to_none() {
    let mut f = fx("rh6-after-none");
    let ids = trashed(&mut f, &["Old note A"]);
    settings_open(&mut f, LARGE);
    show_tab(&mut f, "Trash");
    choose_row(&mut f, "Old note A");
    enter(f.app());
    assert!(!f.trashed(&ids[0]), "RH6: Enter on the chosen row restores the only document");
    assert!(acting_rows(&f.l.app).is_empty(), "setup: no row acts any more");
    let t = T::of(f.app());
    assert_eq!(chosen_row(&t), None, "RH6: no row holds the focus:\n{}", t.dump());
    enter(f.app());
    assert!(f.l.app.trash_modal.is_none() && f.l.app.notice.is_none(), "RH6: Enter then does nothing");
}

/// RH6: a screen reader's Click on a row that is not chosen acts on that row, as a click on it does.
#[test]
fn rh6_a_screen_readers_click_on_a_row_not_chosen_acts_on_that_row() {
    let mut clicked = fx("rh6-sr-click");
    let ids_c = trash_tab(&mut clicked, LARGE);
    let p = row_point(&clicked.l.app, "Old note C");
    click(clicked.app(), p);
    let want = settings_state(&clicked, &ids_c);

    let mut heard = fx("rh6-sr-heard");
    let ids = trash_tab(&mut heard, LARGE);
    choose_row(&mut heard, "Old note A");
    let t = T::of(heard.app());
    let c = row_button(&t, "Old note C");
    sr(heard.app(), c, Action::Click);
    assert!(heard.trashed(&ids[1]), "RH6: the chosen row (« Old note A ») is not restored");
    assert_eq!(settings_state(&heard, &ids), want, "RH6: a screen reader's Click on « Old note C » restores it, as a click does");
}

/// RH6, AL2: a screen reader's action is resolved by what its node stood for: once « Old note B » is
/// restored, a Click on its node from the tree given before does nothing, whatever row now stands
/// where it was.
#[test]
fn rh6_an_action_resolved_by_what_its_node_stood_for_does_nothing_once_its_row_is_gone() {
    let mut f = fx("rh6-stale");
    let ids = trash_tab(&mut f, LARGE);
    let before = T::of(f.app());
    let b = row_button(&before, "Old note B");
    f.app().trash_row_action(crate::trash_ui::TrashRowAction::RestoreOne(ids[2].clone()));
    frames(f.app(), 2);
    assert!(!f.trashed(&ids[2]), "setup: « Old note B » is restored by another way");
    let state = settings_state(&f, &ids);
    sr(f.app(), b, Action::Click);
    assert_eq!(settings_state(&f, &ids), state, "RH6, AL2: a Click on the gone row's node does nothing");
}

/// RH6: each row that acts is a button named by its drawn key, described by its drawn value, inside
/// the tab panel; on « Profile » and on the trash's tab.
#[test]
fn rh6_each_row_that_acts_is_a_button_named_by_its_key_described_by_its_value() {
    let mut f = fx("rh6-buttons");
    trash_tab(&mut f, LARGE);
    for starts in [PROFILE, "Trash"] {
        show_tab(&mut f, starts);
        let t = T::of(f.app());
        for key in acting_rows(&f.l.app) {
            let b = row_button(&t, &key);
            // Compared with its white space flattened, as the tree's names are.
            assert_eq!(
                flat(&t.desc(b)),
                flat(&row_value(&f.l.app, &key)),
                "RH6: « {key} » is described by its drawn value:\n{}",
                t.dump()
            );
            assert!(t.clicks(b), "RH6: « {key} » carries Click");
        }
    }
}

/// RH6: the hints say what the row does, not which hand does it: « toggles », « changes »,
/// « restores »; « restore into a thread… » unchanged; drawn so, and no « click to » left.
#[test]
fn rh6_the_hints_say_what_the_row_does() {
    let mut f = fx("rh6-hints");
    trash_tab(&mut f, LARGE);
    let theme = f.l.app.theme_name.clone();
    let style = f.l.app.bubble_style.label().to_string();
    show_tab(&mut f, PROFILE);
    let wants = [(THEME.to_string(), format!("{theme}  \u{00b7}  {TOGGLES}")), (BUBBLE_STYLE.to_string(), format!("{style}  \u{00b7}  {CHANGES}"))];
    for (key, want) in &wants {
        assert_eq!(&row_value(&f.l.app, key), want, "RH6: « {key} »'s hint");
        assert!(!drawn(&f.l.app, want).is_empty(), "RH6: « {want} » is drawn");
    }
    show_tab(&mut f, "Trash");
    for (key, ends) in [("Old note A", format!(" \u{00b7} {RESTORES}")), ("Lost page", format!(" \u{00b7} {RESTORE_INTO}"))] {
        let v = row_value(&f.l.app, key);
        assert!(v.ends_with(&ends), "RH6: « {key} »'s value ends with « {ends} »: {v:?}");
        assert!(!drawn(&f.l.app, &v).is_empty(), "RH6: « {v} » is drawn");
    }
    for starts in [PROFILE, "Trash"] {
        show_tab(&mut f, starts);
        let left: Vec<String> = settings(&f.l.app).rows_src.iter().map(|(_, _, v)| v.clone()).filter(|v| v.contains("click to")).collect();
        assert!(left.is_empty(), "RH6: no « click to » left on « {starts} »: {left:?}");
    }
}

/// RH6: a keys line under the tab bar, on every tab: the tab keys, then the rows' keys on a tab with a
/// row that acts, else the scroll keys; in the tree and drawn, under the tab bar, above the first row.
#[test]
fn rh6_the_keys_line_under_the_tab_bar_on_every_tab() {
    let mut f = fx("rh6-keys-line");
    trashed(&mut f, &["Old note A"]);
    settings_open(&mut f, LARGE);
    let n = settings(&f.l.app).tabs.len();
    let mut wrong = Vec::new();
    for i in 0..n {
        settings_mut(f.app()).set_active(i);
        frames(f.app(), 3);
        let shown = shown_tab(&f.l.app);
        let second = if acting_rows(&f.l.app).is_empty() { SCROLL_KEYS } else { ROW_KEYS };
        let t = T::of(f.app());
        if t.says_in_order(TAB_KEYS, second).is_none() {
            wrong.push(format!("« {shown} »: the tree does not say « {TAB_KEYS} » then « {second} »"));
            continue;
        }
        let joined = format!("{TAB_KEYS} {second}");
        let at: Vec<Rect> = if drawn(&f.l.app, &joined).is_empty() {
            let (a, b) = (drawn(&f.l.app, TAB_KEYS), drawn(&f.l.app, second));
            if a.is_empty() || b.is_empty() || b[0].y0 < a[0].y0 {
                wrong.push(format!("« {shown} »: the keys line is not drawn, « {TAB_KEYS} » then « {second} »"));
                continue;
            }
            vec![a[0], b[0]]
        } else {
            drawn(&f.l.app, &joined)
        };
        let tab_bottom = drawn(&f.l.app, PROFILE).iter().map(|r| r.y1).fold(f64::MIN, f64::max);
        let first_row = settings(&f.l.app).rows_src.first().map(|(_, k, _)| k.clone()).unwrap_or_default();
        let row_top = drawn(&f.l.app, &first_row).iter().map(|r| r.y0).fold(f64::MAX, f64::min);
        if at.iter().any(|r| r.y0 < tab_bottom || r.y1 > row_top + 0.5) {
            wrong.push(format!("« {shown} »: the keys line ({at:?}) is not under the tab bar ({tab_bottom:.1}) and above the first row ({row_top:.1})"));
        }
    }
    assert!(wrong.is_empty(), "RH6: the keys line under the tab bar, on every tab:\n{}", wrong.join("\n"));
}

/// RH6 and the two patterns: in a small window, Down to the last document of the trash, then Up back
/// to the first, keep the chosen row drawn whole in the list.
#[test]
fn rh6_the_chosen_row_is_kept_whole_in_view() {
    let mut f = fx("rh6-whole");
    let titles: Vec<String> = (1..=14).map(|i| format!("Old note {i:02}")).collect();
    let refs: Vec<&str> = titles.iter().map(String::as_str).collect();
    trashed(&mut f, &refs);
    settings_open(&mut f, SMALL);
    show_tab(&mut f, "Trash");
    let rows = acting_rows(&f.l.app);
    let mut steps: Vec<(bool, String)> = rows.iter().map(|r| (true, r.clone())).collect();
    steps.extend(rows.iter().rev().skip(1).map(|r| (false, r.clone())));
    for (i, (is_down, want)) in steps.iter().enumerate() {
        if *is_down {
            down(f.app());
        } else {
            up(f.app());
        }
        let (top, bottom) = (settings_list_top(&f.l.app), top_body(&f.l.app).y1);
        if let Err(e) = drawn_between(&f.l.app, want, top, bottom) {
            panic!("RH6: the chosen row is drawn whole after step {i} ({}): {e}", if *is_down { "Down" } else { "Up" });
        }
    }
}

/// RH6, RH12: a letter Settings does not take keeps its meaning: M opens the models' window over it,
/// S closes Settings, and Escape still closes it.
#[test]
fn rh6_a_letter_settings_does_not_take_still_opens_or_closes_its_window() {
    let mut f = fx("rh6-letters-m");
    settings_open(&mut f, LARGE);
    letter(f.app(), "m");
    assert_eq!(top_window(&f.l.app), Some("Models"), "RH6: M still opens the models' window: {:?}", windows(&f.l.app));

    let mut g = fx("rh6-letters-s");
    settings_open(&mut g, LARGE);
    down(g.app());
    letter(g.app(), "s");
    assert!(!windows(&g.l.app).contains(&"Settings"), "RH6: S still closes Settings: {:?}", windows(&g.l.app));

    let mut h = fx("rh6-letters-escape");
    settings_open(&mut h, LARGE);
    down(h.app());
    named(h.app(), NamedKey::Escape);
    assert!(!windows(&h.l.app).contains(&"Settings"), "RH12: Escape still closes Settings: {:?}", windows(&h.l.app));
}

// ======================================================================= RH7: the personal data

const KINDS: [PiiKind; 9] = [
    PiiKind::Email,
    PiiKind::Phone,
    PiiKind::Iban,
    PiiKind::Passport,
    PiiKind::Ssn,
    PiiKind::CreditCard,
    PiiKind::Ipv4,
    PiiKind::Avs,
    PiiKind::Dob,
];

/// `n` suspected values, one of each kind (so each row draws its own headline), sealed with the
/// session's account key as a sweep seals them.
fn pii_records(f: &mut Fx, n: usize) -> Vec<String> {
    let key = f.l.app.account_key.clone().expect("the session's account key");
    let store = f.l.store.clone();
    (0..n)
        .map(|i| {
            let (enc, nonce) = EncryptedBlob::encrypt_str(&format!("value-{i}"), &key).expect("sealed").into_pair();
            let rec = PiiRecord {
                id: None,
                kind: KINDS[i].clone(),
                value_encrypted: enc,
                value_nonce: nonce,
                label: None,
                entity_id: None,
                stored_secret: false,
                confidence: 0.9,
                sources: vec![],
                discovered_at: chrono::Utc::now(),
                last_revealed_at: None,
                use_count: 0,
                review_state: ReviewState::Unreviewed,
                review_stamp: None,
                deleted_at: None,
            };
            f.l.app.rt.block_on(store.create_pii_record(rec)).expect("a record").id_string().expect("its id")
        })
        .collect()
}

fn pii_panel(app: &App) -> &crate::panels::PiiPanel {
    match app.windows.iter().rev().find_map(|w| match &w.content {
        WindowContent::Pii(p) => Some(p),
        _ => None,
    }) {
        Some(p) => p,
        None => panic!("the personal-data window is open"),
    }
}

/// The personal-data window with `n` records, on top at `bounds`. The records' ids in the drawn order
/// (the twins are two stores: their states are compared in this order, never by id).
fn pii_open(f: &mut Fx, n: usize, bounds: Rect) -> Vec<String> {
    pii_records(f, n);
    open(f.app(), WindowKind::Pii);
    place(f.app(), bounds);
    assert_eq!(pii_panel(&f.l.app).rows.len(), n, "setup: the window lists the {n} records");
    pii_panel(&f.l.app).rows.iter().map(|r| r.id.clone()).collect()
}

/// A record's line, as the tree says it today (RH7).
fn pii_line(r: &crate::panels::PiiRow) -> String {
    format!("{} \u{2014} {} \u{2014} {} \u{2014} {}", r.kind, r.headline, r.meta, sovereign_ai::pii::review::state_words(&r.review))
}

/// The records' lines and ids, in the drawn order.
fn pii_rows(app: &App) -> Vec<(String, String, String)> {
    pii_panel(app).rows.iter().map(|r| (r.id.clone(), pii_line(r), r.headline.clone())).collect()
}

/// What each record is now, read from the store: its state, or gone.
fn pii_state(f: &Fx, ids: &[String]) -> String {
    let store = f.l.store.clone();
    let states: Vec<String> = ids
        .iter()
        .map(|id| match f.l.app.rt.block_on(store.get_pii_record(id)) {
            Ok(r) if r.deleted_at.is_some() => "deleted".to_string(),
            Ok(r) => format!("{:?}", r.review_state),
            Err(_) => "gone".to_string(),
        })
        .collect();
    format!("{states:?}; notice {:?}; windows {:?}", f.l.app.notice.as_ref().map(|n| n.said.clone()), windows(&f.l.app))
}

/// The list item that holds the tree's focus, if any.
fn focused_item(t: &T) -> Option<String> {
    (t.role(t.focus()) == Some(Role::ListItem)).then(|| t.spoken(t.focus()))
}

/// The buttons that follow the list item named `item`, up to the next list item (its children or its
/// siblings).
/// The buttons that follow the list item `item`, up to the next list item or the end of the nodes its
/// window holds: RH7 and RH8 say « a list item […], then its three buttons », inside the item or beside
/// it. The scan stays under the item's parent, so what the tree gives after the window (the lanes'
/// labels) is not read as the last row's buttons.
fn buttons_after(t: &T, item: &str) -> Vec<(NodeId, String)> {
    let order = t.order();
    let Some(item_id) = order.iter().copied().find(|id| t.role(*id) == Some(Role::ListItem) && t.spoken(*id) == item) else {
        return Vec::new();
    };
    let parent = order.iter().copied().find(|p| t.node(*p).is_some_and(|n| n.children().contains(&item_id)));
    let scope = match parent {
        Some(p) => t.below(p),
        None => order,
    };
    let Some(at) = scope.iter().position(|id| *id == item_id) else {
        return Vec::new();
    };
    scope[at + 1..]
        .iter()
        .take_while(|id| t.role(**id) != Some(Role::ListItem))
        .filter(|id| t.role(**id).is_some_and(|r| BUTTONS.contains(&r)))
        .map(|id| (*id, t.spoken(*id)))
        .collect()
}

fn button_after(t: &T, item: &str, name: &str) -> NodeId {
    buttons_after(t, item)
        .into_iter()
        .find(|(_, n)| n == name)
        .map(|(id, _)| id)
        .unwrap_or_else(|| panic!("« {name} » follows the list item « {item} » as a button:\n{}", t.dump()))
}

/// Where the window draws the button `drawn_label` of the row whose own text `row_text` is drawn at
/// its top (a record's headline, a model's file name).
fn row_button_point(app: &App, row_text: &str, drawn_label: &str) -> Point {
    let body = top_body(app);
    let row = drawn(app, row_text)
        .into_iter()
        .find(|r| r.y0 >= body.y0 - 0.5 && r.y1 <= body.y1 + 0.5)
        .unwrap_or_else(|| panic!("setup: « {row_text} » is drawn in the body"));
    let b = drawn(app, drawn_label)
        .into_iter()
        .find(|b| {
            let c = centre(*b);
            c.y >= row.y0 - 6.0 && c.y <= row.y0 + 40.0
        })
        .unwrap_or_else(|| panic!("setup: « {drawn_label} » is drawn on the row of « {row_text} »"));
    centre(b)
}

/// The list's top: under the keys line where one is drawn, else the body's top.
fn list_top(app: &App, keys: &str) -> f64 {
    drawn(app, keys).iter().map(|r| r.y1).fold(top_body(app).y0, f64::max)
}

/// RH7 and the two patterns: when the window opens no record is chosen, so K, X and Delete at once act
/// on nothing.
#[test]
fn rh7_when_the_personal_data_window_opens_no_record_is_chosen_and_a_key_at_once_acts_on_nothing() {
    let mut f = fx("rh7-opens");
    let ids = pii_open(&mut f, 3, LARGE);
    let t = T::of(f.app());
    assert_eq!(focused_item(&t), None, "RH7: no record holds the focus when the window opens:\n{}", t.dump());
    let before = pii_state(&f, &ids);
    letter(f.app(), "k");
    letter(f.app(), "x");
    named(f.app(), NamedKey::Delete);
    assert_eq!(pii_state(&f, &ids), before, "RH7: K, X and Delete at once act on nothing");
}

/// RH7: the first Down chooses the first record, Down and Up move the choice, and the tree's focus is
/// on the chosen record's list item.
#[test]
fn rh7_down_and_up_choose_a_record_and_the_tree_focus_follows() {
    let mut f = fx("rh7-down-up");
    pii_open(&mut f, 3, LARGE);
    let rows = pii_rows(&f.l.app);
    for (step, want) in [("Down", 0), ("Down", 1), ("Down", 2), ("Up", 1), ("Up", 0)] {
        if step == "Down" {
            down(f.app());
        } else {
            up(f.app());
        }
        let t = T::of(f.app());
        assert_eq!(focused_item(&t).as_deref(), Some(rows[want].1.as_str()), "RH7: after {step}, record {want} holds the focus:\n{}", t.dump());
    }
}

/// RH7 and the two patterns: the first Up chooses the last record.
#[test]
fn rh7_the_first_up_chooses_the_last_record() {
    let mut f = fx("rh7-first-up");
    pii_open(&mut f, 3, LARGE);
    let rows = pii_rows(&f.l.app);
    up(f.app());
    let t = T::of(f.app());
    assert_eq!(focused_item(&t).as_deref(), Some(rows[2].1.as_str()), "RH7: the first Up chooses the last record:\n{}", t.dump());
}

/// RH7, RH12: K, X and Delete do what the click on the chosen record's button does (« Keep »,
/// « Dismiss », « Del »).
#[test]
fn rh7_k_x_and_delete_do_what_the_click_on_the_chosen_records_button_does() {
    for (key, drawn_label) in [("k", KEEP), ("x", DISMISS), ("Delete", DRAWN_DEL)] {
        let mut clicked = fx(&format!("rh7-click-{key}"));
        let ids = pii_open(&mut clicked, 3, LARGE);
        let headline = pii_rows(&clicked.l.app)[1].2.clone();
        let p = row_button_point(&clicked.l.app, &headline, drawn_label);
        let idle = pii_state(&clicked, &ids);
        click(clicked.app(), p);
        let want = pii_state(&clicked, &ids);
        assert_ne!(want, idle, "setup: a click on « {drawn_label} » of the second record does something");

        let mut keyed = fx(&format!("rh7-key-{key}"));
        let ids_k = pii_open(&mut keyed, 3, LARGE);
        down(keyed.app());
        down(keyed.app());
        if key == "Delete" {
            named(keyed.app(), NamedKey::Delete);
        } else {
            letter(keyed.app(), key);
        }
        assert_eq!(pii_state(&keyed, &ids_k), want, "RH7, RH12: {key} does what the click on « {drawn_label} » does");
    }
}

/// RH7: each kind's heading stays a label; each record is a list item named by its line, then its
/// three buttons, « Keep », « Dismiss » and « Delete », each carrying Click.
#[test]
fn rh7_each_record_is_a_list_item_then_its_three_buttons() {
    let mut f = fx("rh7-tree");
    pii_open(&mut f, 3, LARGE);
    let t = T::of(f.app());
    for r in &pii_panel(&f.l.app).rows {
        let heading = format!("{}: 1 record", r.kind);
        assert!(!t.named(&[Role::Label], &heading).is_empty(), "RH7: the heading « {heading} » stays a label:\n{}", t.dump());
        let line = pii_line(r);
        assert_eq!(t.named(&[Role::ListItem], &line).len(), 1, "RH7: the record is a list item « {line} »:\n{}", t.dump());
        let names: Vec<String> = buttons_after(&t, &line).into_iter().map(|(_, n)| n).collect();
        assert_eq!(names, vec![KEEP, DISMISS, DELETE], "RH7: its three buttons follow it:\n{}", t.dump());
        for (id, n) in buttons_after(&t, &line) {
            assert!(t.clicks(id), "RH7: « {n} » carries Click");
        }
    }
}

/// RH7: a screen reader's Click on a button of a record that is not chosen acts on that record, as a
/// click on it does.
#[test]
fn rh7_a_screen_readers_click_on_a_button_of_a_record_not_chosen_acts_on_that_record() {
    for (name, drawn_label) in [(KEEP, KEEP), (DISMISS, DISMISS), (DELETE, DRAWN_DEL)] {
        let mut clicked = fx("rh7-sr-click");
        let ids = pii_open(&mut clicked, 3, LARGE);
        let headline = pii_rows(&clicked.l.app)[2].2.clone();
        let p = row_button_point(&clicked.l.app, &headline, drawn_label);
        click(clicked.app(), p);
        let want = pii_state(&clicked, &ids);

        let mut heard = fx("rh7-sr-heard");
        let ids_h = pii_open(&mut heard, 3, LARGE);
        down(heard.app());
        let line = pii_rows(&heard.l.app)[2].1.clone();
        let t = T::of(heard.app());
        let b = button_after(&t, &line, name);
        sr(heard.app(), b, Action::Click);
        assert_eq!(pii_state(&heard, &ids_h), want, "RH7: a screen reader's Click on « {name} » of the third record acts on it");
    }
}

/// RH7, AL2: once a record is gone, a Click on its button's node from the tree given before does
/// nothing, whatever record now stands where it was.
#[test]
fn rh7_an_action_resolved_by_what_its_node_stood_for_does_nothing_once_its_record_is_gone() {
    let mut f = fx("rh7-stale");
    let ids = pii_open(&mut f, 3, LARGE);
    let rows = pii_rows(&f.l.app);
    let before = T::of(f.app());
    let keep = button_after(&before, &rows[1].1, KEEP);
    f.app().delete_pii(&rows[1].0);
    frames(f.app(), 2);
    let state = pii_state(&f, &ids);
    sr(f.app(), keep, Action::Click);
    assert_eq!(pii_state(&f, &ids), state, "RH7, AL2: a Click on a gone record's « Keep » does nothing");
}

/// RH7: the keys line at the top of the body, as written, in the tree and drawn; with no record, no
/// keys line.
#[test]
fn rh7_the_keys_line_at_the_top_of_the_body_and_none_without_a_record() {
    let mut f = fx("rh7-keys");
    pii_open(&mut f, 2, LARGE);
    let t = T::of(f.app());
    assert!(t.says(PII_KEYS), "RH7: the tree says « {PII_KEYS} »:\n{}", t.dump());
    let at = drawn(&f.l.app, PII_KEYS);
    let body = top_body(&f.l.app);
    assert!(
        at.len() == 1 && at[0].y0 >= body.y0 - 0.5 && at[0].y0 < body.y0 + 30.0,
        "RH7: the keys line is drawn once, at the top of the body ({body:?}): {at:?}"
    );
    let first = pii_rows(&f.l.app)[0].2.clone();
    let row_top = drawn(&f.l.app, &first).iter().map(|r| r.y0).fold(f64::MAX, f64::min);
    assert!(at[0].y1 <= row_top + 0.5, "RH7: the keys line is above the first record");

    let mut g = fx("rh7-keys-none");
    open(g.app(), WindowKind::Pii);
    let t = T::of(g.app());
    assert!(!t.says(PII_KEYS), "RH7: with no record, no keys line in the tree");
    assert!(drawn(&g.l.app, PII_KEYS).is_empty(), "RH7: with no record, no keys line drawn");
}

/// RH7 and the two patterns: in a small window, Down to the last record and Up back keep the chosen
/// record drawn whole in the list.
#[test]
fn rh7_the_chosen_record_is_kept_whole_in_view() {
    let mut f = fx("rh7-whole");
    pii_open(&mut f, KINDS.len(), SMALL);
    let rows = pii_rows(&f.l.app);
    let mut steps: Vec<(bool, usize)> = (0..rows.len()).map(|i| (true, i)).collect();
    steps.extend((0..rows.len() - 1).rev().map(|i| (false, i)));
    for (is_down, i) in steps {
        if is_down {
            down(f.app());
        } else {
            up(f.app());
        }
        let (top, bottom) = (list_top(&f.l.app, PII_KEYS), top_body(&f.l.app).y1);
        if let Err(e) = drawn_between(&f.l.app, &rows[i].2, top, bottom) {
            panic!("RH7: the chosen record {i} is drawn whole: {e}");
        }
    }
}

/// RH7, RH12: a letter the window does not take keeps its meaning: M opens the models' window, P closes
/// the personal-data window, Escape still closes it.
#[test]
fn rh7_a_letter_the_window_does_not_take_still_opens_or_closes_its_window() {
    let mut f = fx("rh7-letters-m");
    pii_open(&mut f, 2, LARGE);
    down(f.app());
    letter(f.app(), "m");
    assert_eq!(top_window(&f.l.app), Some("Models"), "RH7: M still opens the models' window: {:?}", windows(&f.l.app));

    let mut g = fx("rh7-letters-p");
    pii_open(&mut g, 2, LARGE);
    down(g.app());
    letter(g.app(), "p");
    assert!(!windows(&g.l.app).contains(&"Pii"), "RH7: P still closes the window: {:?}", windows(&g.l.app));

    let mut h = fx("rh7-letters-escape");
    pii_open(&mut h, 2, LARGE);
    down(h.app());
    named(h.app(), NamedKey::Escape);
    assert!(!windows(&h.l.app).contains(&"Pii"), "RH12: Escape still closes it: {:?}", windows(&h.l.app));
}

// ======================================================================= RH8: the models

const MODEL_FILES: [&str; 8] = [
    "alpha-router.gguf",
    "bravo-reasoning.gguf",
    "charlie-small.gguf",
    "delta-medium.gguf",
    "echo-large.gguf",
    "foxtrot-tiny.gguf",
    "golf-chat.gguf",
    "hotel-code.gguf",
];

/// The models' window over a folder of `n` model files, the first set as the router model and the
/// second as the reasoning model, on top at `bounds`.
fn models_open(f: &mut Fx, n: usize, bounds: Rect) {
    let dir = tempfile::tempdir().expect("a folder for the models");
    for name in MODEL_FILES.iter().take(n) {
        std::fs::write(dir.path().join(name), b"not a real model").expect("a model file");
    }
    f.l.app.ai_config.model_dir = dir.path().to_string_lossy().to_string();
    f.l.app.ai_config.router_model = MODEL_FILES[0].to_string();
    f.l.app.ai_config.reasoning_model = MODEL_FILES[1].to_string();
    f.keep.push(Box::new(dir));
    open(f.app(), WindowKind::Models);
    place(f.app(), bounds);
}

fn models_panel(app: &App) -> &crate::panels::ModelsPanel {
    match app.windows.iter().rev().find_map(|w| match &w.content {
        WindowContent::Models(p) => Some(p),
        _ => None,
    }) {
        Some(p) => p,
        None => panic!("the models' window is open"),
    }
}

/// A model's line, as the tree says it today (RH8).
fn model_line(m: &crate::panels::ModelRow) -> String {
    let role = if m.is_router {
        " (router)"
    } else if m.is_reasoning {
        " (reasoning)"
    } else {
        ""
    };
    format!("{} \u{2014} {:.0} MB{role}", m.filename, m.size_mb)
}

/// The models' lines and file names, in the drawn order.
fn model_rows(app: &App) -> Vec<(String, String)> {
    models_panel(app).models.iter().map(|m| (m.filename.clone(), model_line(m))).collect()
}

/// What the models are now: the router and reasoning models, the files left, the notice, the windows.
fn models_state(f: &Fx) -> String {
    let dir = std::path::PathBuf::from(&f.l.app.ai_config.model_dir);
    let mut files: Vec<String> = std::fs::read_dir(&dir)
        .map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect())
        .unwrap_or_default();
    files.sort();
    format!(
        "router {:?}; reasoning {:?}; files {files:?}; notice {:?}; windows {:?}",
        f.l.app.ai_config.router_model,
        f.l.app.ai_config.reasoning_model,
        f.said(),
        windows(&f.l.app)
    )
}

/// RH8 and the two patterns: when the window opens no model is chosen, so R, Q and Delete at once act
/// on nothing.
#[test]
fn rh8_when_the_models_window_opens_no_model_is_chosen_and_a_key_at_once_acts_on_nothing() {
    let mut f = fx("rh8-opens");
    models_open(&mut f, 4, LARGE);
    let t = T::of(f.app());
    assert_eq!(focused_item(&t), None, "RH8: no model holds the focus when the window opens:\n{}", t.dump());
    let before = models_state(&f);
    letter(f.app(), "r");
    letter(f.app(), "q");
    named(f.app(), NamedKey::Delete);
    assert_eq!(models_state(&f), before, "RH8: R, Q and Delete at once act on nothing");
}

/// RH8: the first Down chooses the first model, Down and Up move the choice, the tree's focus follows.
#[test]
fn rh8_down_and_up_choose_a_model_and_the_tree_focus_follows() {
    let mut f = fx("rh8-down-up");
    models_open(&mut f, 4, LARGE);
    let rows = model_rows(&f.l.app);
    for (step, want) in [("Down", 0), ("Down", 1), ("Down", 2), ("Up", 1), ("Up", 0)] {
        if step == "Down" {
            down(f.app());
        } else {
            up(f.app());
        }
        let t = T::of(f.app());
        assert_eq!(focused_item(&t).as_deref(), Some(rows[want].1.as_str()), "RH8: after {step}, model {want} holds the focus:\n{}", t.dump());
    }
}

/// RH8 and the two patterns: the first Up chooses the last model.
#[test]
fn rh8_the_first_up_chooses_the_last_model() {
    let mut f = fx("rh8-first-up");
    models_open(&mut f, 4, LARGE);
    let rows = model_rows(&f.l.app);
    up(f.app());
    let t = T::of(f.app());
    assert_eq!(focused_item(&t).as_deref(), Some(rows[3].1.as_str()), "RH8: the first Up chooses the last model:\n{}", t.dump());
}

/// RH8, RH12: R, Q and Delete do what the click on the chosen model's « R », « Q » and « Del » does.
#[test]
fn rh8_r_q_and_delete_do_what_the_click_on_the_chosen_models_button_does() {
    for (key, drawn_label) in [("r", DRAWN_R), ("q", DRAWN_Q), ("Delete", DRAWN_DEL)] {
        let mut clicked = fx(&format!("rh8-click-{key}"));
        models_open(&mut clicked, 4, LARGE);
        let third = model_rows(&clicked.l.app)[2].0.clone();
        let idle = models_state(&clicked);
        let p = row_button_point(&clicked.l.app, &third, drawn_label);
        click(clicked.app(), p);
        let want = models_state(&clicked);
        assert_ne!(want, idle, "setup: a click on « {drawn_label} » of « {third} » does something");

        let mut keyed = fx(&format!("rh8-key-{key}"));
        models_open(&mut keyed, 4, LARGE);
        for _ in 0..3 {
            down(keyed.app());
        }
        if key == "Delete" {
            named(keyed.app(), NamedKey::Delete);
        } else {
            letter(keyed.app(), key);
        }
        // The folders differ; what they hold is compared.
        let norm = |s: String, f: &Fx| s.replace(&f.l.app.ai_config.model_dir, "<dir>");
        assert_eq!(norm(models_state(&keyed), &keyed), norm(want, &clicked), "RH8, RH12: {key} does what the click on « {drawn_label} » does");
    }
}

/// RH8, RH12: a model in use is still refused, with its notice, by the key as by the click.
#[test]
fn rh8_a_model_in_use_is_still_refused_with_its_notice() {
    let mut clicked = fx("rh8-in-use-click");
    models_open(&mut clicked, 4, LARGE);
    let router = model_rows(&clicked.l.app)[0].0.clone();
    assert_eq!(router, MODEL_FILES[0], "setup: the first model is the router model");
    let p = row_button_point(&clicked.l.app, &router, DRAWN_DEL);
    click(clicked.app(), p);
    assert!(clicked.said().is_some(), "setup: the click is refused with a notice");

    let mut keyed = fx("rh8-in-use-key");
    models_open(&mut keyed, 4, LARGE);
    down(keyed.app());
    named(keyed.app(), NamedKey::Delete);
    assert!(
        std::path::Path::new(&keyed.l.app.ai_config.model_dir).join(&router).exists(),
        "RH8: Delete on the model in use is refused: its file stays"
    );
    assert_eq!(keyed.said(), clicked.said(), "RH8: with the notice the click gives");
}

/// RH8: each model is a list item named by its line, then its three buttons, « Set as router model »,
/// « Set as reasoning model » and « Delete », each carrying Click.
#[test]
fn rh8_each_model_is_a_list_item_then_its_three_buttons() {
    let mut f = fx("rh8-tree");
    models_open(&mut f, 3, LARGE);
    let t = T::of(f.app());
    for (_, line) in model_rows(&f.l.app) {
        assert_eq!(t.named(&[Role::ListItem], &line).len(), 1, "RH8: the model is a list item « {line} »:\n{}", t.dump());
        let found = buttons_after(&t, &line);
        let names: Vec<String> = found.iter().map(|(_, n)| n.clone()).collect();
        assert_eq!(names, vec![SET_ROUTER, SET_REASONING, DELETE], "RH8: its three buttons follow it:\n{}", t.dump());
        assert!(found.iter().all(|(id, _)| t.clicks(*id)), "RH8: each carries Click");
    }
}

/// RH8: a screen reader's Click on a button of a model that is not chosen acts on that model, as a
/// click on it does.
#[test]
fn rh8_a_screen_readers_click_on_a_button_of_a_model_not_chosen_acts_on_that_model() {
    for (name, drawn_label) in [(SET_ROUTER, DRAWN_R), (SET_REASONING, DRAWN_Q), (DELETE, DRAWN_DEL)] {
        let mut clicked = fx("rh8-sr-click");
        models_open(&mut clicked, 4, LARGE);
        let fourth = model_rows(&clicked.l.app)[3].0.clone();
        let p = row_button_point(&clicked.l.app, &fourth, drawn_label);
        click(clicked.app(), p);
        let want = models_state(&clicked).replace(&clicked.l.app.ai_config.model_dir, "<dir>");

        let mut heard = fx("rh8-sr-heard");
        models_open(&mut heard, 4, LARGE);
        down(heard.app());
        let line = model_rows(&heard.l.app)[3].1.clone();
        let t = T::of(heard.app());
        let b = button_after(&t, &line, name);
        sr(heard.app(), b, Action::Click);
        let got = models_state(&heard).replace(&heard.l.app.ai_config.model_dir, "<dir>");
        assert_eq!(got, want, "RH8: a screen reader's Click on « {name} » of the fourth model acts on it");
    }
}

/// RH8, AL2: once a model's file is gone, a Click on its button's node from the tree given before does
/// nothing, whatever model now stands where it was.
#[test]
fn rh8_an_action_resolved_by_what_its_node_stood_for_does_nothing_once_its_model_is_gone() {
    let mut f = fx("rh8-stale");
    models_open(&mut f, 4, LARGE);
    let rows = model_rows(&f.l.app);
    let before = T::of(f.app());
    let router = button_after(&before, &rows[2].1, SET_ROUTER);
    f.app().delete_model(&rows[2].0);
    frames(f.app(), 2);
    f.l.app.notice = None;
    frames(f.app(), 2);
    let state = models_state(&f);
    sr(f.app(), router, Action::Click);
    assert_eq!(models_state(&f), state, "RH8, AL2: a Click on a gone model's « Set as router model » does nothing");
}

/// RH8: the keys line at the top of the body, as written, in the tree and drawn; with no model, no
/// keys line.
#[test]
fn rh8_the_keys_line_at_the_top_of_the_body_and_none_without_a_model() {
    let mut f = fx("rh8-keys");
    models_open(&mut f, 2, LARGE);
    let t = T::of(f.app());
    assert!(t.says(MODEL_KEYS), "RH8: the tree says « {MODEL_KEYS} »:\n{}", t.dump());
    let at = drawn(&f.l.app, MODEL_KEYS);
    let body = top_body(&f.l.app);
    assert!(
        at.len() == 1 && at[0].y0 >= body.y0 - 0.5 && at[0].y0 < body.y0 + 30.0,
        "RH8: the keys line is drawn once, at the top of the body ({body:?}): {at:?}"
    );

    let mut g = fx("rh8-keys-none");
    models_open(&mut g, 0, LARGE);
    let t = T::of(g.app());
    assert!(!t.says(MODEL_KEYS), "RH8: with no model, no keys line in the tree");
    assert!(drawn(&g.l.app, MODEL_KEYS).is_empty(), "RH8: with no model, no keys line drawn");
}

/// RH8 and the two patterns: in a small window, Down to the last model and Up back keep the chosen
/// model drawn whole in the list.
#[test]
fn rh8_the_chosen_model_is_kept_whole_in_view() {
    let mut f = fx("rh8-whole");
    models_open(&mut f, MODEL_FILES.len(), SMALL);
    let rows = model_rows(&f.l.app);
    let mut steps: Vec<(bool, usize)> = (0..rows.len()).map(|i| (true, i)).collect();
    steps.extend((0..rows.len() - 1).rev().map(|i| (false, i)));
    for (is_down, i) in steps {
        if is_down {
            down(f.app());
        } else {
            up(f.app());
        }
        let (top, bottom) = (list_top(&f.l.app, MODEL_KEYS), top_body(&f.l.app).y1);
        if let Err(e) = drawn_between(&f.l.app, &rows[i].0, top, bottom) {
            panic!("RH8: the chosen model {i} is drawn whole: {e}");
        }
    }
}

/// RH8, RH12: a letter the window does not take keeps its meaning: S opens Settings, M closes the
/// models' window, Escape still closes it.
#[test]
fn rh8_a_letter_the_window_does_not_take_still_opens_or_closes_its_window() {
    let mut f = fx("rh8-letters-s");
    models_open(&mut f, 2, LARGE);
    down(f.app());
    letter(f.app(), "s");
    assert_eq!(top_window(&f.l.app), Some("Settings"), "RH8: S still opens Settings: {:?}", windows(&f.l.app));

    let mut g = fx("rh8-letters-m");
    models_open(&mut g, 2, LARGE);
    down(g.app());
    letter(g.app(), "m");
    assert!(!windows(&g.l.app).contains(&"Models"), "RH8: M still closes the window: {:?}", windows(&g.l.app));

    let mut h = fx("rh8-letters-escape");
    models_open(&mut h, 2, LARGE);
    down(h.app());
    named(h.app(), NamedKey::Escape);
    assert!(!windows(&h.l.app).contains(&"Models"), "RH12: Escape still closes it: {:?}", windows(&h.l.app));
}

// ======================================================================= RH9: the browser

const PAGE_TITLE: &str = "A page worth keeping";
const PAGE_URL: &str = "https://example.org/a-page";
const PAGE_TEXT: &str = "The page's own text.";
/// An address the shell hands to the browser without asking a name server (an address, not a name).
const TYPED: &str = "127.0.0.1/rh9";

fn browser(app: &App) -> &crate::panels::BrowserPanel {
    match app.windows.iter().rev().find_map(|w| match &w.content {
        WindowContent::Browser(b) => Some(b),
        _ => None,
    }) {
        Some(b) => b,
        None => panic!("the browser is open"),
    }
}

fn browser_mut(app: &mut App) -> &mut crate::panels::BrowserPanel {
    match app.windows.iter_mut().rev().find_map(|w| match &mut w.content {
        WindowContent::Browser(b) => Some(b),
        _ => None,
    }) {
        Some(b) => b,
        None => panic!("the browser is open"),
    }
}

/// The browser open on top, its address « 127.0.0.1/rh9 »; with a page captured when `page`.
fn browser_open(f: &mut Fx, page: bool) {
    open(f.app(), WindowKind::Browser);
    place(f.app(), LARGE);
    let b = browser_mut(f.app());
    b.url = TYPED.to_string();
    if page {
        b.title = PAGE_TITLE.to_string();
        b.loaded_url = PAGE_URL.to_string();
        b.page_text = PAGE_TEXT.to_string();
    }
    frames(f.app(), 2);
}

/// What the browser holds after an action: its address, its page, its reliability, the addresses
/// handed to it, the notice (unless `with_notice` is false), the documents saved from it, the windows.
fn browser_state(f: &Fx, with_notice: bool) -> String {
    let b = browser(&f.l.app);
    let saved = f.l.documents_titled(PAGE_TITLE).len();
    format!(
        "url {:?}; loaded {:?}; title {:?}; reliability {:?}; assessing {}; handed {:?}; notice {:?}; saved {saved}; windows {:?}",
        b.url,
        b.loaded_url,
        b.title,
        b.reliability,
        b.assessing,
        f.l.app.browser_requests_seen,
        if with_notice { f.said() } else { None },
        windows(&f.l.app)
    )
}

/// The browser's controls in the drawn order, by the tree's names.
const BROWSER_ORDER: [&str; 7] = [BACK, FORWARD, RELOAD, URL, GO, ASSESS, SAVE_DOC];

/// The control that holds the tree's focus: a button by its name, or the address field as « URL ».
fn browser_focus(app: &mut App) -> String {
    let t = T::of(app);
    t.spoken(t.focus())
}

/// RH9: the address is a text input named « URL » holding its text, and it holds the focus when the
/// browser opens.
#[test]
fn rh9_the_address_is_a_text_input_named_url_holding_its_text_and_holds_the_focus_at_first() {
    let mut f = fx("rh9-field");
    browser_open(&mut f, false);
    let t = T::of(f.app());
    let field = t.one(&[Role::TextInput], URL);
    let value = t.node(field).and_then(|n| n.value()).unwrap_or_default().to_string();
    assert_eq!(value, TYPED, "RH9: the field holds its text:\n{}", t.dump());
    assert_eq!(t.focus(), field, "RH9: the focus starts on the address field:\n{}", t.dump());
}

/// RH9: each button is a button named « Back », « Forward », « Reload », « Go », « Assess » and
/// « Save doc », carrying Click; the page's title and its reliability stay labels.
#[test]
fn rh9_each_button_is_in_the_tree_by_its_name_and_the_title_and_reliability_stay_labels() {
    let mut f = fx("rh9-tree");
    browser_open(&mut f, true);
    browser_mut(f.app()).reliability = Some("Factual \u{00b7} 4.2 / 5".to_string());
    let t = T::of(f.app());
    for name in [BACK, FORWARD, RELOAD, GO, ASSESS, SAVE_DOC] {
        let b = t.one(&BUTTONS, name);
        assert!(t.clicks(b), "RH9: « {name} » carries Click");
    }
    let labels: Vec<String> = t.of_role(Role::Label).into_iter().map(|id| t.spoken(id)).collect();
    assert!(labels.iter().any(|l| l.contains(PAGE_TITLE)), "RH9: the page's title stays a label: {labels:?}");
    assert!(labels.iter().any(|l| l.contains("Factual \u{00b7} 4.2 / 5")), "RH9: its reliability stays a label: {labels:?}");
}

/// RH9: Tab and Shift+Tab go through every control in the drawn order, and around, starting from the
/// address field.
#[test]
fn rh9_tab_and_shift_tab_go_through_every_control_in_the_drawn_order_and_around() {
    let mut f = fx("rh9-tab");
    browser_open(&mut f, false);
    let from = BROWSER_ORDER.iter().position(|c| *c == URL).unwrap();
    let n = BROWSER_ORDER.len();
    for step in 1..=n {
        tab(f.app(), false);
        let want = BROWSER_ORDER[(from + step) % n];
        assert_eq!(browser_focus(f.app()), want, "RH9: Tab {step} from the field moves the focus to « {want} »");
    }
    for step in 1..=n {
        tab(f.app(), true);
        let want = BROWSER_ORDER[(from + n - step % n) % n];
        assert_eq!(browser_focus(f.app()), want, "RH9: Shift+Tab {step} moves the focus to « {want} »");
    }
    assert_eq!(top_window(&f.l.app), Some("Browser"), "RH9: the browser stays open");
}

/// Moves the focus from the field to `name` by Tab.
fn tab_to(f: &mut Fx, name: &str) {
    for _ in 0..BROWSER_ORDER.len() {
        if browser_focus(f.app()) == name {
            return;
        }
        tab(f.app(), false);
    }
    panic!("RH9: Tab reaches « {name} »");
}

/// The pointer's place for each of the browser's buttons, as the drawing and the click share it.
fn browser_point(app: &App, name: &str) -> Point {
    let c = browser_chrome(top_bounds(app));
    centre(match name {
        BACK => c.back,
        FORWARD => c.forward,
        RELOAD => c.reload,
        GO => c.go,
        ASSESS => c.assess,
        SAVE_DOC => c.save,
        other => panic!("no button « {other} »"),
    })
}

/// Whether the button's state is compared with the notice: « Go »'s notice comes later, from another
/// thread.
fn with_notice(name: &str) -> bool {
    name != GO
}

/// The browser for `name`'s test: a captured page for « Save doc », none for « Assess » (its notice says
/// there is no text yet, and no model is started).
fn browser_for(f: &mut Fx, name: &str) {
    browser_open(f, name == SAVE_DOC);
}

/// RH9, RH12: Enter and Space on each button do what its click does.
#[test]
fn rh9_enter_and_space_on_each_button_do_what_its_click_does() {
    for name in [GO, ASSESS, SAVE_DOC, BACK, FORWARD, RELOAD] {
        let mut clicked = fx("rh9-click");
        browser_for(&mut clicked, name);
        let p = browser_point(&clicked.l.app, name);
        click(clicked.app(), p);
        let want = browser_state(&clicked, with_notice(name));
        for (k, is_enter) in [("Enter", true), ("Space", false)] {
            let mut keyed = fx("rh9-key");
            browser_for(&mut keyed, name);
            tab_to(&mut keyed, name);
            if is_enter {
                enter(keyed.app());
            } else {
                space(keyed.app());
            }
            assert_eq!(browser_state(&keyed, with_notice(name)), want, "RH9, RH12: {k} on « {name} » does what its click does");
        }
    }
}

/// RH9, RH12: a screen reader's Click on each button does what its click does.
#[test]
fn rh9_a_screen_readers_click_on_each_button_does_what_its_click_does() {
    for name in [GO, ASSESS, SAVE_DOC, BACK, FORWARD, RELOAD] {
        let mut clicked = fx("rh9-sr-click");
        browser_for(&mut clicked, name);
        let p = browser_point(&clicked.l.app, name);
        click(clicked.app(), p);
        let want = browser_state(&clicked, with_notice(name));

        let mut heard = fx("rh9-sr-heard");
        browser_for(&mut heard, name);
        let t = T::of(heard.app());
        let b = t.one(&BUTTONS, name);
        sr(heard.app(), b, Action::Click);
        assert_eq!(browser_state(&heard, with_notice(name)), want, "RH9: a screen reader's Click on « {name} » does what its click does");
    }
}

/// RH9, RH12: while the field holds the focus, typing, Backspace and Enter do what they did: the text
/// grows and shrinks, and Enter hands the address to the browser.
#[test]
fn rh9_typing_backspace_and_enter_in_the_field_do_what_they_did() {
    let mut f = fx("rh9-typing");
    browser_open(&mut f, false);
    type_text(f.app(), "xy");
    assert_eq!(browser(&f.l.app).url, format!("{TYPED}xy"), "RH9: typing in the field adds to the address");
    named(f.app(), NamedKey::Backspace);
    named(f.app(), NamedKey::Backspace);
    assert_eq!(browser(&f.l.app).url, TYPED, "RH9: Backspace takes from it");
    enter(f.app());
    assert_eq!(f.l.app.browser_requests_seen, vec![format!("https://{TYPED}")], "RH9: Enter in the field hands the address over");
}

/// RH9: a character typed while a button holds the focus goes to the address field, which takes the
/// focus back.
#[test]
fn rh9_a_character_typed_on_a_button_lands_in_the_field_which_takes_the_focus_back() {
    let mut f = fx("rh9-type-on-button");
    browser_open(&mut f, false);
    tab_to(&mut f, ASSESS);
    type_text(f.app(), "z");
    assert_eq!(browser(&f.l.app).url, format!("{TYPED}z"), "RH9: the character lands in the field");
    assert_eq!(browser_focus(f.app()), URL, "RH9: the field takes the focus back");
    assert!(f.said().is_none(), "RH9: the character pressed nothing");
}

// ======================================================================= RH10: the search's results

fn search(app: &App) -> &crate::panels::SearchPanel {
    match app.windows.iter().rev().find_map(|w| match &w.content {
        WindowContent::Search(s) => Some(s),
        _ => None,
    }) {
        Some(s) => s,
        None => panic!("the search is open"),
    }
}

/// `n` documents titled « Garden 01 »…, the search open at `bounds` with « garden » typed. The
/// results' (id, title) in the drawn order, and the query's node as the tree first gave it (its role
/// and name).
fn search_with(f: &mut Fx, n: usize, bounds: Rect) -> (Vec<(String, String)>, (Option<Role>, String)) {
    for i in 1..=n {
        f.l.doc_in(i % 2, &format!("Garden {i:02}"));
    }
    open(f.app(), WindowKind::Search);
    place(f.app(), bounds);
    let q = T::of(f.app()).focused();
    type_text(f.app(), "garden");
    let results = search(&f.l.app).results.clone();
    assert_eq!(results.len(), n, "setup: « garden » finds the {n} documents");
    (results, q)
}

/// The option that holds the tree's focus, if any, and whether it is selected.
fn focused_option(t: &T) -> Option<(String, bool)> {
    (t.role(t.focus()) == Some(Role::ListBoxOption)).then(|| (t.spoken(t.focus()), t.selected(t.focus())))
}

/// RH10: Down in the query chooses the first result; Up and Down move among the results; Up on the
/// first gives the keys back to the query. The chosen one is selected and holds the focus; with none
/// chosen the query holds it.
#[test]
fn rh10_down_in_the_query_chooses_the_first_result_and_up_on_the_first_gives_the_keys_back() {
    let mut f = fx("rh10-down-up");
    let (results, q) = search_with(&mut f, 3, LARGE);
    let t = T::of(f.app());
    assert_eq!(t.focused(), q, "RH10: with none chosen, the query holds the focus:\n{}", t.dump());
    for (step, want) in [("Down", 0), ("Down", 1), ("Down", 2), ("Up", 1), ("Up", 0)] {
        if step == "Down" {
            down(f.app());
        } else {
            up(f.app());
        }
        let t = T::of(f.app());
        assert_eq!(
            focused_option(&t),
            Some((results[want].1.clone(), true)),
            "RH10: after {step}, « {} » is chosen, selected and focused:\n{}",
            results[want].1,
            t.dump()
        );
    }
    up(f.app());
    let t = T::of(f.app());
    assert_eq!(t.focused(), q, "RH10: Up on the first result gives the keys back to the query:\n{}", t.dump());
    assert!(t.of_role(Role::ListBoxOption).iter().all(|id| !t.selected(*id)), "RH10: no result is selected then");
}

/// The point where the search draws the result titled `title`, inside its results area.
fn result_point(app: &App, title: &str) -> Point {
    let area = search_split(top_body(app)).1;
    let at = drawn(app, title)
        .into_iter()
        .find(|r| r.y0 >= area.y0 - 0.5 && r.y1 <= area.y1 + 0.5 && r.x0 >= area.x0 - 0.5 && r.x1 <= area.x1 + 0.5)
        .unwrap_or_else(|| panic!("setup: the result « {title} » is drawn in the results"));
    centre(at)
}

/// What a search action leaves: the documents' windows open (by title: the twins are two stores), the
/// windows, the notice.
fn search_state(f: &Fx) -> String {
    let titles: Vec<String> = open_docs(&f.l.app)
        .into_iter()
        .map(|id| f.l.app.cards.iter().find(|c| c.id == id).map(|c| c.title.clone()).unwrap_or(id))
        .collect();
    format!("docs {titles:?}; windows {:?}; notice {:?}", windows(&f.l.app), f.said())
}

/// RH10, RH12: Enter on a chosen result opens its document, as a click on it does.
#[test]
fn rh10_enter_on_a_chosen_result_opens_its_document_as_a_click_does() {
    let mut clicked = fx("rh10-enter-click");
    let (results, _) = search_with(&mut clicked, 3, LARGE);
    let p = result_point(&clicked.l.app, &results[1].1);
    click(clicked.app(), p);
    assert_eq!(open_docs(&clicked.l.app), vec![results[1].0.clone()], "setup: the click opens the second result");

    let mut keyed = fx("rh10-enter-key");
    search_with(&mut keyed, 3, LARGE);
    down(keyed.app());
    down(keyed.app());
    enter(keyed.app());
    assert_eq!(search_state(&keyed), search_state(&clicked), "RH10, RH12: Enter on the chosen result opens it, as the click does");
}

/// RH10: typing while a result is chosen types in the query, and the choice goes back to it.
#[test]
fn rh10_typing_while_a_result_is_chosen_types_in_the_query() {
    let mut f = fx("rh10-typing");
    let (_, q) = search_with(&mut f, 3, LARGE);
    down(f.app());
    type_text(f.app(), " 0");
    assert_eq!(search(&f.l.app).query.text(), "garden 0", "RH10: the characters go to the query");
    let t = T::of(f.app());
    assert_eq!(t.focused(), q, "RH10: the query holds the focus again:\n{}", t.dump());
    assert!(open_docs(&f.l.app).is_empty(), "RH10: typing opens nothing");
}

/// RH10, SH8: Enter in the query still asks the assistant: « search » and the query, in the Chat.
#[test]
fn rh10_enter_in_the_query_still_asks_the_assistant() {
    let mut f = fx("rh10-sh8");
    search_with(&mut f, 3, LARGE);
    enter(f.app());
    let mine: Vec<String> = f
        .l
        .app
        .windows
        .iter()
        .filter_map(|w| match &w.content {
            WindowContent::Chat(c) => Some(c.msgs.iter().filter(|m| m.role == crate::panels::Role::User).map(|m| m.text.clone()).collect::<Vec<_>>()),
            _ => None,
        })
        .flatten()
        .collect();
    assert_eq!(mine, vec!["search garden".to_string()], "RH10, SH8: Enter in the query sends « search » and the query");
    assert!(open_docs(&f.l.app).is_empty(), "RH10: Enter in the query opens no result");
}

/// RH10: the results are a list box named « Results », each result an option named by its title,
/// carrying Click.
#[test]
fn rh10_the_results_are_a_list_box_named_results_each_an_option_named_by_its_title() {
    let mut f = fx("rh10-tree");
    let (results, _) = search_with(&mut f, 3, LARGE);
    let t = T::of(f.app());
    let boxes = t.named(&[Role::ListBox], RESULTS);
    assert_eq!(boxes.len(), 1, "RH10: one list box « Results »:\n{}", t.dump());
    let options: Vec<NodeId> = t.below(boxes[0]).into_iter().filter(|id| t.role(*id) == Some(Role::ListBoxOption)).collect();
    let names: Vec<String> = options.iter().map(|id| t.spoken(*id)).collect();
    let titles: Vec<String> = results.iter().map(|(_, title)| title.clone()).collect();
    assert_eq!(names, titles, "RH10: each result an option named by its title, in order:\n{}", t.dump());
    assert!(options.iter().all(|id| t.clicks(*id)), "RH10: each option carries Click");
}

/// RH10: a screen reader's Click on a result that is not chosen opens it, as a click on it does.
#[test]
fn rh10_a_screen_readers_click_on_a_result_not_chosen_opens_it() {
    let mut clicked = fx("rh10-sr-click");
    let (results, _) = search_with(&mut clicked, 3, LARGE);
    let p = result_point(&clicked.l.app, &results[2].1);
    click(clicked.app(), p);

    let mut heard = fx("rh10-sr-heard");
    let (results_h, _) = search_with(&mut heard, 3, LARGE);
    down(heard.app());
    let t = T::of(heard.app());
    let o = t.one(&[Role::ListBoxOption], &results_h[2].1);
    sr(heard.app(), o, Action::Click);
    assert_eq!(open_docs(&heard.l.app), vec![results_h[2].0.clone()], "RH10: the Click opens the third result, not the chosen one");
    assert_eq!(search_state(&heard), search_state(&clicked), "RH10: as the click does");
}

/// RH10, AL2: once a result has left the list, a Click on its option from the tree given before opens
/// nothing, whatever result now stands where it was.
#[test]
fn rh10_an_action_resolved_by_what_its_node_stood_for_does_nothing_once_its_result_is_gone() {
    let mut f = fx("rh10-stale");
    let (results, _) = search_with(&mut f, 3, LARGE);
    let before = T::of(f.app());
    let first = before.one(&[Role::ListBoxOption], &results[0].1);
    // The query narrowed to the second result's title: the first leaves the list.
    let second = results[1].1.to_lowercase();
    type_text(f.app(), &second["garden".len()..]);
    let now: Vec<String> = search(&f.l.app).results.iter().map(|(_, t)| t.clone()).collect();
    assert!(!now.contains(&results[0].1) && !now.is_empty(), "setup: « {} » left the list: {now:?}", results[0].1);
    let state = search_state(&f);
    sr(f.app(), first, Action::Click);
    assert_eq!(search_state(&f), state, "RH10, AL2: a Click on a gone result opens nothing");
}

/// RH10: while there are results, a line above them says « Down chooses a result, Enter opens it. »,
/// in the tree and drawn; with none, no line.
#[test]
fn rh10_the_line_above_the_results_while_there_are_results() {
    let mut f = fx("rh10-line");
    let (results, _) = search_with(&mut f, 3, LARGE);
    let t = T::of(f.app());
    let line_at = t.lines().iter().position(|l| l == SEARCH_LINE);
    let list_at = t.lines().iter().position(|l| l == RESULTS || *l == results[0].1);
    assert!(line_at.is_some(), "RH10: the tree says « {SEARCH_LINE} »:\n{}", t.dump());
    assert!(list_at.map_or(true, |l| line_at.unwrap() < l),"RH10: the line comes before the results:\n{}", t.dump());
    let at = drawn(&f.l.app, SEARCH_LINE);
    let first = result_point(&f.l.app, &results[0].1);
    assert!(at.len() == 1 && at[0].y1 <= first.y, "RH10: the line is drawn once, above the results: {at:?}");

    let mut g = fx("rh10-line-none");
    open(g.app(), WindowKind::Search);
    type_text(g.app(), "nothing called this");
    assert!(search(&g.l.app).results.is_empty(), "setup: no result");
    let t = T::of(g.app());
    assert!(!t.says(SEARCH_LINE), "RH10: with no result, no line in the tree");
    assert!(drawn(&g.l.app, SEARCH_LINE).is_empty(), "RH10: with no result, no line drawn");
}

/// RH10 and the two patterns: in a small window, Down to the last result and Up back keep the chosen
/// result drawn whole in the results.
#[test]
fn rh10_the_chosen_result_is_kept_whole_in_view() {
    let mut f = fx("rh10-whole");
    let (results, _) = search_with(&mut f, 14, SMALL);
    let mut steps: Vec<(bool, usize)> = (0..results.len()).map(|i| (true, i)).collect();
    steps.extend((0..results.len() - 1).rev().map(|i| (false, i)));
    for (is_down, i) in steps {
        if is_down {
            down(f.app());
        } else {
            up(f.app());
        }
        let area = search_split(top_body(&f.l.app)).1;
        let top = drawn(&f.l.app, SEARCH_LINE).iter().map(|r| r.y1).fold(area.y0, f64::max);
        if let Err(e) = drawn_between(&f.l.app, &results[i].1, top, area.y1) {
            panic!("RH10: the chosen result {i} is drawn whole in the results: {e}");
        }
    }
}

/// RH10, RH12: Enter on a chosen result whose document is no longer on the canvas gives its notice, as
/// a click on it does.
#[test]
fn rh10_a_document_no_longer_on_the_canvas_gives_its_notice() {
    let build = |what: &str| {
        let mut f = fx(what);
        let (results, _) = search_with(&mut f, 3, LARGE);
        f.trash(&results[0].0);
        f.app().load_workspace_now();
        frames(f.app(), 2);
        assert!(!f.l.app.cards.iter().any(|c| c.id == results[0].0), "setup: the first result is no longer on the canvas");
        (f, results)
    };
    let (mut clicked, results) = build("rh10-gone-click");
    let p = result_point(&clicked.l.app, &results[0].1);
    click(clicked.app(), p);
    assert!(clicked.said().is_some(), "setup: the click gives a notice");

    let (mut keyed, _) = build("rh10-gone-key");
    down(keyed.app());
    enter(keyed.app());
    assert_eq!(search_state(&keyed), search_state(&clicked), "RH10: Enter gives the notice the click gives");
}

// ======================================================================= RH11: Devices

const PAIRED: [&str; 2] = ["Laptop", "Phone"];

/// Settings → Devices on top, with the paired devices `names`, through a node of the shell's own fake
/// whose commands the test reads.
fn devices_with(f: &mut Fx, names: &[&str]) {
    let dir = tempfile::tempdir().expect("a folder for the paired devices");
    let own = peer_id();
    let this = this_name(f.app());
    let mut pm = PairingManager::new(dir.path().join("paired_devices.json"));
    for (i, n) in names.iter().enumerate() {
        pm.add_device(PairedDevice::with_key(peer_id(), (*n).into(), [i as u8 + 1; 32]));
    }
    let (h, rx) = crate::p2p::P2pHandle::fake(&own, &this, pm, [9u8; 32]);
    f.l.app.p2p = Some(h);
    f.node = Some(rx);
    f.keep.push(Box::new(dir));
    open_devices(f.app());
    place(f.app(), LARGE);
}

fn devices_rows(app: &App) -> Vec<String> {
    app.windows
        .iter()
        .rev()
        .find_map(|w| match &w.content {
            WindowContent::Devices(d) => Some(d.rows.iter().map(|r| r.name.clone()).collect()),
            _ => None,
        })
        .unwrap_or_default()
}

/// The Devices window's buttons in the drawn order, by the tree's names.
fn devices_order(app: &App) -> Vec<String> {
    let mut v = vec![PAIR.to_string(), SYNC_NOW.to_string(), RENAME_THIS.to_string()];
    for n in devices_rows(app) {
        v.push(format!("Rename {n}"));
        v.push(format!("Forget {n}"));
    }
    v
}

/// The button that holds the tree's focus, if a button does.
fn focused_button(app: &mut App) -> Option<String> {
    let t = T::of(app);
    t.role(t.focus()).is_some_and(|r| BUTTONS.contains(&r)).then(|| t.spoken(t.focus()))
}

/// What a Devices action leaves: the pairing window, the rename field (by the name the tree gives it),
/// the notice, the paired devices listed, the commands the node received, the windows.
fn devices_state(f: &mut Fx) -> String {
    let rename = if f.l.app.device_rename.is_some() {
        let t = T::of(f.app());
        Some(t.focused())
    } else {
        None
    };
    let commands = f.node_commands();
    format!(
        "pairing {}; rename {rename:?}; notice {:?}; rows {:?}; commands {commands}; windows {:?}",
        f.l.app.pairing_modal.is_some(),
        f.said(),
        devices_rows(&f.l.app),
        windows(&f.l.app)
    )
}

/// The pointer's place for the Devices button named `name`, at the rectangles the drawing and the
/// click share.
fn devices_point(app: &App, name: &str) -> Point {
    let body = top_body(app);
    if name == PAIR {
        return centre(devices_pair_btn(body));
    }
    if name == SYNC_NOW {
        return centre(devices_sync_btn(body));
    }
    if name == RENAME_THIS {
        return centre(device_rename_this_btn(body));
    }
    let rows = devices_rows(app);
    let (forget, device) = match name.strip_prefix("Forget ") {
        Some(d) => (true, d.to_string()),
        None => (false, name.strip_prefix("Rename ").expect("a row's button").to_string()),
    };
    let idx = rows.iter().position(|r| *r == device).expect("the device is listed") as f64;
    let top = body.y0 + DEVICES_HEADER_H + idx * DEVICE_ROW_H;
    let row = Rect::new(body.x0, top, body.x1, top + DEVICE_ROW_H);
    centre(if forget { device_forget_btn(row) } else { device_rename_btn(row) })
}

/// RH11: when Devices opens, no button holds the focus, so Enter presses nothing.
#[test]
fn rh11_no_button_holds_the_focus_when_devices_opens_so_enter_presses_nothing() {
    let mut f = fx("rh11-opens");
    devices_with(&mut f, &PAIRED);
    assert_eq!(focused_button(f.app()), None, "RH11: no button holds the focus when Devices opens");
    let before = devices_state(&mut f);
    enter(f.app());
    assert_eq!(devices_state(&mut f), before, "RH11: Enter then presses nothing");
}

/// RH11: Tab and Shift+Tab go through every button in the drawn order, and around.
#[test]
fn rh11_tab_and_shift_tab_go_through_every_button_in_the_drawn_order_and_around() {
    let mut f = fx("rh11-tab");
    devices_with(&mut f, &PAIRED);
    let order = devices_order(&f.l.app);
    let n = order.len();
    for step in 0..=n {
        tab(f.app(), false);
        let want = &order[step % n];
        assert_eq!(focused_button(f.app()).as_deref(), Some(want.as_str()), "RH11: Tab {} moves the focus to « {want} »", step + 1);
    }
    let mut g = fx("rh11-shift-tab");
    devices_with(&mut g, &PAIRED);
    for step in 0..=n {
        tab(g.app(), true);
        let want = &order[(n - 1 - step % n) % n];
        assert_eq!(focused_button(g.app()).as_deref(), Some(want.as_str()), "RH11: Shift+Tab {} moves the focus to « {want} »", step + 1);
    }
    assert!(f.l.app.device_rename.is_none() && f.l.app.pairing_modal.is_none(), "RH11: moving the focus presses nothing");
}

/// RH11, RH12: Enter and Space on each button do what its click does.
#[test]
fn rh11_enter_and_space_on_each_button_do_what_its_click_does() {
    let order = {
        let mut f = fx("rh11-order");
        devices_with(&mut f, &PAIRED);
        devices_order(&f.l.app)
    };
    for (i, name) in order.iter().enumerate() {
        let mut clicked = fx("rh11-click");
        devices_with(&mut clicked, &PAIRED);
        let p = devices_point(&clicked.l.app, name);
        click(clicked.app(), p);
        let want = devices_state(&mut clicked);
        for (k, is_enter) in [("Enter", true), ("Space", false)] {
            let mut keyed = fx("rh11-key");
            devices_with(&mut keyed, &PAIRED);
            for _ in 0..=i {
                tab(keyed.app(), false);
            }
            if is_enter {
                enter(keyed.app());
            } else {
                space(keyed.app());
            }
            assert_eq!(devices_state(&mut keyed), want, "RH11, RH12: {k} on « {name} » does what its click does");
        }
    }
}

/// RH11: « Pair a device… », « Sync now » and « Forget {device} » are buttons beside the rename
/// buttons, each carrying Click.
#[test]
fn rh11_pair_sync_now_and_forget_are_buttons_beside_the_rename_buttons() {
    let mut f = fx("rh11-tree");
    devices_with(&mut f, &PAIRED);
    let t = T::of(f.app());
    for name in devices_order(&f.l.app) {
        let b = t.one(&BUTTONS, &name);
        assert!(t.clicks(b), "RH11: « {name} » carries Click");
    }
}

/// RH11, RH12: a screen reader's Click on « Pair a device… », « Sync now » and « Forget {device} »
/// does what its click does.
#[test]
fn rh11_a_screen_readers_click_on_each_button_does_what_its_click_does() {
    for name in [PAIR.to_string(), SYNC_NOW.to_string(), format!("Forget {}", PAIRED[1])] {
        let mut clicked = fx("rh11-sr-click");
        devices_with(&mut clicked, &PAIRED);
        let p = devices_point(&clicked.l.app, &name);
        click(clicked.app(), p);
        let want = devices_state(&mut clicked);

        let mut heard = fx("rh11-sr-heard");
        devices_with(&mut heard, &PAIRED);
        let t = T::of(heard.app());
        let b = t.one(&BUTTONS, &name);
        sr(heard.app(), b, Action::Click);
        assert_eq!(devices_state(&mut heard), want, "RH11: a screen reader's Click on « {name} » does what its click does");
    }
}

// ======================================================================= RH1's walk, across RH5 to RH11

/// What a click can change, as the walk reads it: every reachable node's role, spoken name, value,
/// toggled, selected and disabled state, in order; the focused node; the open windows; what is on top;
/// and the two things the tree does not show (the node's commands, the addresses handed to the
/// browser).
#[derive(PartialEq, Debug)]
struct Look {
    nodes: Vec<(Role, String, Option<String>, Option<Toggled>, Option<bool>, bool)>,
    focus: (Option<Role>, String),
    windows: Vec<&'static str>,
    on_top: OnTop,
    commands: usize,
    handed: usize,
}

fn look(f: &mut Fx) -> Look {
    let commands = f.node_commands();
    let t = T::of(f.app());
    let nodes = t
        .order()
        .into_iter()
        .map(|id| {
            let n = t.node(id).expect("reachable");
            (n.role(), t.spoken(id), n.value().map(str::to_string), n.toggled(), n.is_selected(), n.is_disabled())
        })
        .collect();
    Look {
        nodes,
        focus: t.focused(),
        windows: windows(&f.l.app),
        on_top: f.l.app.on_top(),
        commands,
        handed: f.l.app.browser_requests_seen.len(),
    }
}

/// A node of the walk, named so that a fresh shell in the same state finds it again.
#[derive(Clone, Debug, PartialEq)]
struct Key3 {
    role: Role,
    name: String,
    nth: usize,
}

fn clickable(t: &T, skip: &[&str]) -> Vec<Key3> {
    let mut out: Vec<Key3> = Vec::new();
    for id in t.order() {
        let n = t.node(id).expect("reachable");
        if !n.supports_action(Action::Click) || n.is_disabled() {
            continue;
        }
        let (role, name) = (n.role(), t.spoken(id));
        if skip.contains(&name.as_str()) {
            continue;
        }
        let nth = out.iter().filter(|k| k.role == role && k.name == name).count();
        out.push(Key3 { role, name, nth });
    }
    out
}

fn find_key(t: &T, k: &Key3) -> Option<NodeId> {
    t.order().into_iter().filter(|id| t.role(*id) == Some(k.role) && t.spoken(*id) == k.name).nth(k.nth)
}

/// RH1's general rule over one window: every node that carries Click (but those named in `skip`),
/// clicked by a screen reader, changes something; after a Click that changed something, a fresh shell
/// in the same state takes the next one.
fn walk(what: &str, build: fn(&mut Fx), skip: &[&str]) {
    let fresh = |n: usize| {
        let mut f = fx(&format!("walk-b-{what}-{n}"));
        build(&mut f);
        frames(f.app(), 2);
        f
    };
    let mut rebuilt = 0;
    let mut f = fresh(rebuilt);
    let first = T::of(f.app());
    let keys = clickable(&first, skip);
    let dump = first.dump();
    let mut idle: Vec<Key3> = Vec::new();
    let mut lost: Vec<Key3> = Vec::new();
    for k in keys {
        let before = look(&mut f);
        let t = T::of(f.app());
        let Some(id) = find_key(&t, &k) else {
            lost.push(k);
            continue;
        };
        sr(f.app(), id, Action::Click);
        let after = look(&mut f);
        if after == before {
            idle.push(k);
        } else {
            rebuilt += 1;
            f = fresh(rebuilt);
        }
    }
    assert!(lost.is_empty(), "setup ({what}): a fresh shell in the same state lacks these nodes: {lost:?}\n{dump}");
    assert!(
        idle.is_empty(),
        "RH1 across RH5 to RH11 ({what}): a node that carries Click changes something when clicked, or carries none; these change nothing:\n{}\n\nthe tree:\n{dump}",
        idle.iter().map(|k| format!("{:?} « {} » (#{})", k.role, k.name, k.nth)).collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn walk_settings_on_profile() {
    walk("settings-profile", |f| settings_open(f, LARGE), &[]);
}

#[test]
fn walk_settings_on_the_trash() {
    walk(
        "settings-trash",
        |f| {
            trash_tab(f, LARGE);
        },
        &[],
    );
}

#[test]
fn walk_the_personal_data_window_with_records() {
    walk(
        "pii",
        |f| {
            pii_open(f, 3, LARGE);
        },
        &[],
    );
}

#[test]
fn walk_the_models_window_with_models() {
    walk("models", |f| models_open(f, 3, LARGE), &[]);
}

#[test]
fn walk_the_search_with_results() {
    walk(
        "search",
        |f| {
            search_with(f, 3, LARGE);
        },
        &[],
    );
}

#[test]
fn walk_devices_with_two_paired_devices() {
    walk("devices", |f| devices_with(f, &PAIRED), &[]);
}

/// The browser's « Back », « Forward » and « Reload » act on its native web view, which the tests
/// cannot build: they are not walked (see the module's « Not covered »).
#[test]
fn walk_the_browser_with_a_page() {
    walk("browser", |f| browser_open(f, true), &[BACK, FORWARD, RELOAD]);
}

// ======================================================================= AL2 across a tree given again

// RH5 to RH11, AL2: « an action is resolved by what its node stood for in the tree last given … and does nothing if
// that is gone ». While a screen reader runs, the shell gives a new tree at every frame, and the adapter keeps the
// node it was given until the next one names it again. These tests give the tree again, as a running screen reader
// receives it, between the gesture that removes a row and the action on the gone row's node: the action must still
// do nothing, whatever row now stands at the gone row's place. Written for v0.0.15's audit (2026-12-18), where the
// tests above give no tree between the two (their frames draw only) and so could not see an id that, rebuilt, names
// the next row.

#[test]
fn rh11_al2_forget_pressed_twice_by_one_node_with_the_tree_given_between_forgets_one_device() {
    let mut f = fx("rh11-forget-twice");
    devices_with(&mut f, &PAIRED);
    let t = T::of(f.app());
    let name = format!("Forget {}", PAIRED[0]);
    let forget = t.one(&BUTTONS, &name);
    sr(f.app(), forget, Action::Click);
    let rows = devices_rows(&f.l.app);
    assert!(
        !rows.iter().any(|r| r == PAIRED[0]) && rows.iter().any(|r| r == PAIRED[1]),
        "setup: a screen reader's Click on « {name} » forgets {} alone: {rows:?}",
        PAIRED[0]
    );
    let _given_again = T::of(f.app());
    let state = devices_state(&mut f);
    sr(f.app(), forget, Action::Click);
    assert_eq!(
        devices_state(&mut f),
        state,
        "RH11, AL2: a second Click on « {name} »'s node, the tree given again between, does nothing; « {} » stays paired",
        PAIRED[1]
    );
}

#[test]
fn rh7_al2_a_gone_records_node_does_nothing_with_the_tree_given_again() {
    let mut f = fx("rh7-stale-given");
    let ids = pii_open(&mut f, 3, LARGE);
    let rows = pii_rows(&f.l.app);
    let before = T::of(f.app());
    let keep = button_after(&before, &rows[1].1, KEEP);
    f.app().delete_pii(&rows[1].0);
    frames(f.app(), 2);
    let _given_again = T::of(f.app());
    let state = pii_state(&f, &ids);
    sr(f.app(), keep, Action::Click);
    assert_eq!(pii_state(&f, &ids), state, "RH7, AL2: a Click on a gone record's « Keep », the tree given again, does nothing to the record now in its place");
}

#[test]
fn rh6_al2_a_gone_rows_node_does_nothing_with_the_tree_given_again() {
    let mut f = fx("rh6-stale-given");
    let ids = trash_tab(&mut f, LARGE);
    let before = T::of(f.app());
    let b = row_button(&before, "Old note B");
    f.app().trash_row_action(crate::trash_ui::TrashRowAction::RestoreOne(ids[2].clone()));
    frames(f.app(), 2);
    assert!(!f.trashed(&ids[2]), "setup: « Old note B » is restored by another way");
    let _given_again = T::of(f.app());
    let state = settings_state(&f, &ids);
    sr(f.app(), b, Action::Click);
    assert_eq!(settings_state(&f, &ids), state, "RH6, AL2: a Click on the gone row's node, the tree given again, restores nothing else");
}

#[test]
fn rh8_al2_a_gone_models_node_does_nothing_with_the_tree_given_again() {
    let mut f = fx("rh8-stale-given");
    models_open(&mut f, 4, LARGE);
    let rows = model_rows(&f.l.app);
    let before = T::of(f.app());
    let router = button_after(&before, &rows[2].1, SET_ROUTER);
    f.app().delete_model(&rows[2].0);
    frames(f.app(), 2);
    f.l.app.notice = None;
    frames(f.app(), 2);
    let _given_again = T::of(f.app());
    let state = models_state(&f);
    sr(f.app(), router, Action::Click);
    assert_eq!(models_state(&f), state, "RH8, AL2: a Click on a gone model's « Set as router model », the tree given again, does nothing to the model now in its place");
}

#[test]
fn rh10_al2_a_gone_results_node_opens_nothing_with_the_tree_given_again() {
    let mut f = fx("rh10-stale-given");
    let (results, _) = search_with(&mut f, 3, LARGE);
    let before = T::of(f.app());
    let first = before.one(&[Role::ListBoxOption], &results[0].1);
    let second = results[1].1.to_lowercase();
    type_text(f.app(), &second["garden".len()..]);
    let now: Vec<String> = search(&f.l.app).results.iter().map(|(_, t)| t.clone()).collect();
    assert!(!now.contains(&results[0].1) && !now.is_empty(), "setup: « {} » left the list: {now:?}", results[0].1);
    let _given_again = T::of(f.app());
    let state = search_state(&f);
    sr(f.app(), first, Action::Click);
    assert_eq!(search_state(&f), state, "RH10, AL2: a Click on a gone result, the tree given again, opens nothing");
}
