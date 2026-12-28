//! **Every hand reaches what the pointer reaches, on the desktop** (spec ch. 12, *Every hand reaches
//! what the pointer reaches, on the desktop — contract (C-REACH)*, RH1 to RH4, v2.0.257; ch. 09, SW6's
//! last sentence). Decided by the project owner (2026-12-08): every small accessibility correction found
//! and still open goes into v0.0.15, first; the principle is hers of 2026-11-19, « L'accessibilité est de
//! base ». RH3's order: decision made by Claude Fable 5.2 (2026-12-04), based on principles set by the
//! project owner (2026-11-14).
//!
//! The contract's « Its tests » paragraph, line by line, and the tests that hold it:
//! - **RH1**, in each window and dialog it names, a screen reader's Click on each button does what the
//!   click on it does, and a Focus moves the focus:
//!   - « Empty the trash? »: `rh1_empty_the_trash_*`;
//!   - « Restore into… » (the trash's thread chooser): `rh1_restore_into_*`;
//!   - the chooser for the documents of a deleted thread: `rh1_orphan_chooser_*`;
//!   - the dialog that names a new thread: `rh1_new_thread_*`;
//!   - the dialogs that rename a lane or a device: `rh1_rename_lane_*`, `rh1_rename_device_*` (they
//!     draw no button: their field, and what the tree offers while they are open, are held);
//!   - the Devices window's « Rename this device » and « Rename {device} »: `rh1_devices_*`;
//!   - the general rule, « a node that carries Click changes something when clicked, or carries none »:
//!     `rh1_walk_*`, one test per window or dialog walked (the list is below).
//! - **RH2**, « Empty the trash? » by the keyboard: `rh2_*`.
//! - **RH3**, the status line's notice, each case of the order by a click and by a screen reader's
//!   Click, the notice carrying Click, and the window already open coming to the front: `rh3_*`.
//! - **RH4**, nothing else changes: held by RH1's tests, which compare a screen reader's Click with
//!   the click (or assert the click's own effect, as the existing tests hold it for the pointer), and by
//!   RH2's, which hold that the purge is still the one of ch. 03, *Empty trash empties what was shown*.
//!   No separate test.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - « A screen reader's Click » is `App::a11y_action` with `Action::Click` on the node; « a Focus »
//!   the same with `Action::Focus`. « The keyboard's focus » is the tree's focus, and, where the dialog
//!   has keys today, what Enter acts on next (the trash's confirmation, the two thread choosers).
//! - « Does what the click on it does »: where a pointer click can be aimed from an existing geometry
//!   seam (`trash_ui::modal_hit`, `NewThreadPrompt::layout`, `App::status_notice_rect`), the test makes
//!   two shells in the same state, clicks one with the pointer (`App::handle_click`) and the other with
//!   a screen reader, and compares what changed. Where no geometry seam exists (the orphan chooser's
//!   rows, the Devices window's buttons), the test asserts the click's effect as the existing tests hold
//!   it for the pointer (`orphans_ui::ThreadChooser::click`: a row moves into its thread, Cancel closes;
//!   `App::open_device_rename`: « what a Rename action of Settings → Devices does (a click on it) »).
//! - « Changes something » (RH1's general rule) is read from what a person can perceive and what the
//!   tests can read: the tree (each reachable node's role, spoken name, value, toggled, selected and
//!   disabled state, in order), its focus, the open windows in their order, and what is on top
//!   (`App::on_top`). A Click whose only effect is elsewhere (a write the tree does not show) would read
//!   as « changes nothing »; none of the windows walked has such a node today.
//! - A node marked disabled is not walked: it is said « unavailable », and a click on it does nothing
//!   either (the new thread's « Create » while the name is empty).
//! - RH2's « a line of the dialog says its keys »: a node inside the dialog, not a button, whose spoken
//!   name says « Tab », « Enter », « Space » and « Escape ». Its exact words are not given by the
//!   contract and are not asserted.
//! - RH2's « Enter at once purges nothing »: Enter presses « Cancel », which holds the focus, so the
//!   dialog closes and nothing is purged.
//! - RH3's « comes to the front with the focus »: the window is the top one of the shell's windows (the
//!   one the tree announces and the keys reach), open once; for the Alerts window, the tree's focus is
//!   also inside its own tree (its selected row, C-ALRT AL3). The personal-data and Devices windows
//!   have no node of their own that takes the focus today, so only their place on top is held.
//! - RH3's « the personal-data window » is the PII dashboard (`WindowKind::Pii`), where SW6's notice at
//!   login says the values wait.
//!
//! **What RH1's general walk covers, and what not.** Walked, each in a shell with two lanes and one
//! document: the workspace with no window; the Chat, Settings, Search, Models, personal-data, Devices
//! (one paired device), Alerts (one alert and one document of a deleted thread), Previous values and
//! Document windows; a notice; and the six dialogs RH1 names (« Empty the trash? », « Restore into… »,
//! the orphan chooser, the new-thread dialog, the lane rename and the device rename, the last over the
//! Devices window). **Not walked:** the Inbox (it needs a mail account), the Browser (its page is a
//! native web view, which cannot be built without a window), History (it opens for a document's
//! versions), the locked screens and lot B's windows (the pairing offer, the guardian enrolment, the
//! recovery wizard), the action confirmation, the injection and unsaved-edits prompts, the same-name
//! question, the window of what remains readable, the bubble-style picker, the right-click menu and the
//! account form: those already have contracts of their own that hold their Click (SQ1 to SQ11, C-LOG,
//! C-COMMS), and the picker's checked style would read as « changes nothing » under this test's
//! reading although its Click is taken.
//!
//! **Seams** (all exist; none is added): `App::build_a11y_tree`, `App::a11y_action`,
//! `App::key_pressed` (the whole key path, as `window_event` hands it a key), `App::handle_click`,
//! `App::build_scene`, `App::focus_or_toggle`, `App::refresh_trash`, `App::trash_row_action`,
//! `App::refresh_alerts`, `App::open_new_thread_prompt`, `App::open_lane_rename`,
//! `App::open_device_rename`, `App::open_doc_window`, `App::set_notice`, `App::on_top`,
//! `App::status_notice`, `App::status_notice_rect`; the fields `trash_modal`, `orphan_modal`,
//! `new_thread_prompt`, `lane_rename`, `device_rename`, `windows`, `lane_names`, `notice`,
//! `pii_waiting`, `older_peers`; `trash_ui::modal_hit`, `NewThreadPrompt::layout`;
//! `DocumentService::{trash, read, is_purged, raise_alert, orphans_of_deleted_threads}`,
//! `sovereign_docs::delete_thread_to_trash`, `EncryptedGraphDB::soft_delete_thread`; the fixtures
//! `lanes_tests::lanes` and `device_names_tests::{install_node, open_devices, peer_id, this_name}`.
//! Every shell runs on a fresh in-memory store, with `SOVEREIGN_DATA_DIR` set to a temporary folder by
//! `lanes_tests::lanes`.
//!
//! What a screen reader says of these nodes is « in the tree, not heard » until someone hears it with
//! Narrator on a build of v0.0.15 (RH4).
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::sync::atomic::{AtomicUsize, Ordering};

use accesskit::{Action, ActionRequest, Node, NodeId, Role, Toggled, TreeId, TreeUpdate};
use sovereign_ai::docs_host::new_user_document;
use sovereign_db::schema::Thread;
use sovereign_db::traits::GraphDB;
use sovereign_docs::IncomingAlert;
use vello::kurbo::{Point, Rect};
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::device_names_tests::{install_node, open_devices, peer_id, this_name};
use super::first_run_tests::shut_runtime;
use super::lanes_tests::{lanes, L, H, W};
use super::shell_a11y::OnTop;
use super::{App, WindowKind};
use crate::device_rename::RenameTarget;
use crate::orphans::OrphanAction;
use crate::trash_ui::{modal_hit, ModalHit, TrashModal, TrashRowAction};

// ======================================================================= the words drawn

const EMPTY_TITLE: &str = "Empty the trash?";
const EMPTY_TRASH: &str = "Empty trash";
const CANCEL: &str = "Cancel";
const CREATE: &str = "Create";
const THREAD_NAME: &str = "Thread name";
const RENAME_THIS: &str = "Rename this device";
const THIS_DEVICES_NAME: &str = "This device's name";
const PAIRED: &str = "Laptop";
const RENAME_PAIRED: &str = "Rename Laptop";
const NAME_OF_PAIRED: &str = "Name of Laptop";
/// The document every shell holds, so that the canvas has a card.
const NOTE: &str = "Field note";
const FROM_DEVICE: &str = "peer-phone-c-reach";
const FINDING: &str = "injected instructions in the new content";

const BUTTONS: [Role; 2] = [Role::Button, Role::DefaultButton];
const OPTIONS: [Role; 1] = [Role::ListBoxOption];
const FIELDS: [Role; 1] = [Role::TextInput];

// ======================================================================= the shell

/// A shell with two lanes (« Thread 000 », « Thread 001 ») and one document in the first, and what
/// must live as long as it (a paired device's handle, its folder).
struct Fx {
    l: L,
    keep: Vec<Box<dyn std::any::Any>>,
}

impl Drop for Fx {
    fn drop(&mut self) {
        shut_runtime(&mut self.l.app);
    }
}

fn fx(what: &str) -> Fx {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let mut l = lanes(&format!("c-reach-{what}-{n}"), 2);
    l.doc_in(0, NOTE);
    frames(&mut l.app, 2);
    Fx { l, keep: Vec::new() }
}

impl Fx {
    fn app(&mut self) -> &mut App {
        &mut self.l.app
    }

    fn trashed(&self, id: &str) -> bool {
        let docs = self.l.docs();
        self.l.app.rt.block_on(docs.read(id)).map(|v| v.trashed_at.is_some()).unwrap_or(false)
    }

    fn purged(&self, id: &str) -> bool {
        let docs = self.l.docs();
        self.l.app.rt.block_on(docs.is_purged(id)).expect("the purge reads")
    }

    fn thread_of(&self, id: &str) -> String {
        self.l.thread_of(id)
    }

    fn waiting(&self) -> Vec<String> {
        let docs = self.l.docs();
        self.l
            .app
            .rt
            .block_on(docs.orphans_of_deleted_threads())
            .expect("the waiting documents read")
            .into_iter()
            .map(|o| o.id)
            .collect()
    }

    fn trash(&mut self, id: &str) {
        let docs = self.l.docs();
        self.l.app.rt.block_on(docs.trash(id)).expect("trashed");
    }

    fn said(&self) -> Option<(String, String)> {
        self.l.app.notice.as_ref().map(|n| n.said.clone())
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

/// A key as `window_event` hands it: the whole key path, with Shift held or not.
fn key(app: &mut App, k: NamedKey, shift: bool) {
    let mods = if shift { ModifiersState::SHIFT } else { ModifiersState::empty() };
    let text = match k {
        NamedKey::Enter => Some("\r"),
        NamedKey::Space => Some(" "),
        _ => None,
    };
    app.mods = mods;
    app.key_pressed(&Key::Named(k), text, mods);
    app.mods = ModifiersState::empty();
    frames(app, 2);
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
    app.handle_click(p.x, p.y);
    frames(app, 2);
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

    /// The nodes reachable from the root, in document order (depth first), as a screen reader walks
    /// them.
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

    fn named(&self, roles: &[Role], name: &str) -> Vec<NodeId> {
        self.order().into_iter().filter(|id| self.role(*id).is_some_and(|r| roles.contains(&r)) && self.spoken(*id) == name).collect()
    }

    fn one(&self, roles: &[Role], name: &str) -> NodeId {
        let v = self.named(roles, name);
        assert_eq!(v.len(), 1, "one {roles:?} named « {name} » in the tree, found {}:\n{}", v.len(), self.dump());
        v[0]
    }

    /// The one reachable dialog whose name starts with `prefix`.
    fn dialog(&self, prefix: &str) -> NodeId {
        let v: Vec<NodeId> = self
            .order()
            .into_iter()
            .filter(|id| matches!(self.role(*id), Some(Role::Dialog | Role::AlertDialog)) && self.spoken(*id).starts_with(prefix))
            .collect();
        assert_eq!(v.len(), 1, "one dialog named « {prefix}… » in the tree, found {}:\n{}", v.len(), self.dump());
        v[0]
    }

    /// The node `name` of `roles` inside the dialog whose name starts with `dialog`.
    fn in_dialog(&self, dialog: &str, roles: &[Role], name: &str) -> NodeId {
        let d = self.dialog(dialog);
        let v: Vec<NodeId> = self
            .below(d)
            .into_iter()
            .filter(|id| self.role(*id).is_some_and(|r| roles.contains(&r)) && self.spoken(*id) == name)
            .collect();
        assert_eq!(v.len(), 1, "one {roles:?} named « {name} » inside « {dialog}… », found {}:\n{}", v.len(), self.dump());
        v[0]
    }

    fn focus(&self) -> NodeId {
        self.up.focus
    }

    fn focused_name(&self) -> String {
        self.spoken(self.up.focus)
    }

    fn focused_role(&self) -> Option<Role> {
        self.role(self.up.focus)
    }

    fn dump(&self) -> String {
        self.order()
            .into_iter()
            .map(|id| {
                let n = self.node(id).expect("reachable");
                let f = if id == self.up.focus { " <focus>" } else { "" };
                let click = if n.supports_action(Action::Click) { " [Click]" } else { "" };
                format!("{:?} {:?} {:?}{click}{f}", id, n.role(), self.spoken(id))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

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

fn count_of(app: &App, kind: WindowKind) -> usize {
    app.windows.iter().filter(|w| w.content.kind() == kind).count()
}

// ======================================================================= RH1 and RH2: the trash

/// Two documents moved to the trash, Settings opened (it reads the trash), and « Empty trash » asked:
/// « Empty the trash? » is open. The two shown documents' ids.
fn empty_trash_asked(f: &mut Fx) -> Vec<String> {
    let a = f.l.doc_in(0, "Old note A");
    let b = f.l.doc_in(1, "Old note B");
    f.trash(&a);
    f.trash(&b);
    f.app().focus_or_toggle(WindowKind::Settings);
    f.app().trash_row_action(TrashRowAction::EmptyTrash);
    assert!(
        matches!(f.l.app.trash_modal, Some(TrashModal::ConfirmEmpty { .. })),
        "setup: « Empty the trash? » is open"
    );
    frames(f.app(), 2);
    vec![a, b]
}

/// A document moved to the trash after the view was drawn: never shown, so never purged by it.
fn trashed_after_the_view(f: &mut Fx) -> String {
    let late = f.l.doc_in(0, "Late note");
    f.trash(&late);
    late
}

fn confirm_open(f: &Fx) -> bool {
    matches!(f.l.app.trash_modal, Some(TrashModal::ConfirmEmpty { .. }))
}

/// The point of a trash dialog where `want` is hit, found through the dialog's own hit-testing.
fn trash_point(f: &Fx, want: ModalHit) -> Point {
    let modal = f.l.app.trash_modal.as_ref().expect("a trash dialog is open");
    let mut y = 0.0;
    while y < H {
        let mut x = 0.0;
        while x < W {
            let p = Point::new(x, y);
            if modal_hit(modal, W, H, p) == want {
                return p;
            }
            x += 4.0;
        }
        y += 4.0;
    }
    panic!("no point of the trash dialog hits {want:?}");
}

/// RH1, RH4: a screen reader's Click on « Empty trash » does what the click on it does: the shown
/// documents purged, a document trashed after the view kept, the dialog closed, the same words said.
#[test]
fn rh1_empty_the_trash_a_screen_readers_click_on_empty_trash_does_what_the_click_does() {
    let mut clicked = fx("rh1-empty-click");
    let shown_c = empty_trash_asked(&mut clicked);
    let late_c = trashed_after_the_view(&mut clicked);
    let p = trash_point(&clicked, ModalHit::Confirm);
    click(clicked.app(), p);
    assert!(!confirm_open(&clicked), "setup: the click closes the dialog");
    assert!(shown_c.iter().all(|id| clicked.purged(id)), "setup: the click purges what was shown");

    let mut heard = fx("rh1-empty-sr");
    let shown = empty_trash_asked(&mut heard);
    let late = trashed_after_the_view(&mut heard);
    let t = T::of(heard.app());
    let b = t.in_dialog(EMPTY_TITLE, &BUTTONS, EMPTY_TRASH);
    sr(heard.app(), b, Action::Click);

    assert!(!confirm_open(&heard), "RH1: a screen reader's Click on « Empty trash » closes the dialog, as the click does");
    for id in &shown {
        assert!(heard.purged(id), "RH1: what was shown is purged, as the click purges it ({id})");
    }
    assert!(!heard.purged(&late) && heard.trashed(&late), "RH1, ch. 03: a document trashed after the view stays in the trash");
    assert!(!clicked.purged(&late_c), "setup: the click kept it too");
    assert_eq!(heard.said(), clicked.said(), "RH1, RH4: the same words are said after it as after the click");
}

/// RH1: a screen reader's Click on « Cancel » does what the click on it does: the dialog closes and
/// nothing is purged.
#[test]
fn rh1_empty_the_trash_a_screen_readers_click_on_cancel_does_what_the_click_does() {
    let mut clicked = fx("rh1-empty-cancel-click");
    empty_trash_asked(&mut clicked);
    let p = trash_point(&clicked, ModalHit::Cancel);
    click(clicked.app(), p);
    assert!(!confirm_open(&clicked), "setup: the click on Cancel closes the dialog");

    let mut heard = fx("rh1-empty-cancel-sr");
    let shown = empty_trash_asked(&mut heard);
    let t = T::of(heard.app());
    let b = t.in_dialog(EMPTY_TITLE, &BUTTONS, CANCEL);
    sr(heard.app(), b, Action::Click);
    assert!(!confirm_open(&heard), "RH1: a screen reader's Click on « Cancel » closes the dialog");
    for id in &shown {
        assert!(!heard.purged(id) && heard.trashed(id), "RH1: Cancel purges nothing ({id})");
    }
    assert_eq!(heard.said(), clicked.said(), "RH1, RH4: the same words after it as after the click");
}

/// RH1: a screen reader's Focus on « Empty trash » moves the keyboard's focus there: the tree's focus
/// is on it, and Enter then presses it. A Focus on « Cancel » brings it back.
#[test]
fn rh1_empty_the_trash_a_screen_readers_focus_moves_the_keyboards_focus() {
    let mut f = fx("rh1-empty-focus");
    let shown = empty_trash_asked(&mut f);
    let t = T::of(f.app());
    let empty = t.in_dialog(EMPTY_TITLE, &BUTTONS, EMPTY_TRASH);
    sr(f.app(), empty, Action::Focus);
    let t = T::of(f.app());
    assert_eq!(t.focused_name(), EMPTY_TRASH, "RH1: a Focus on « Empty trash » moves the focus there:\n{}", t.dump());
    let cancel = t.in_dialog(EMPTY_TITLE, &BUTTONS, CANCEL);
    sr(f.app(), cancel, Action::Focus);
    let t = T::of(f.app());
    assert_eq!(t.focused_name(), CANCEL, "RH1: a Focus on « Cancel » moves the focus back:\n{}", t.dump());
    let empty = t.in_dialog(EMPTY_TITLE, &BUTTONS, EMPTY_TRASH);
    sr(f.app(), empty, Action::Focus);
    key(f.app(), NamedKey::Enter, false);
    assert!(
        shown.iter().all(|id| f.purged(id)),
        "RH1, RH2: after a Focus on « Empty trash », Enter presses it: what was shown is purged"
    );
}

/// RH2: the focus starts on « Cancel » when « Empty the trash? » opens.
#[test]
fn rh2_the_focus_starts_on_cancel() {
    let mut f = fx("rh2-start");
    empty_trash_asked(&mut f);
    let t = T::of(f.app());
    let cancel = t.in_dialog(EMPTY_TITLE, &BUTTONS, CANCEL);
    assert_eq!(t.focus(), cancel, "RH2: the focus starts on « Cancel »:\n{}", t.dump());
}

/// RH2: Tab and Shift+Tab move between « Cancel » and « Empty trash » and stay inside the dialog; they
/// purge nothing and close nothing.
#[test]
fn rh2_tab_and_shift_tab_move_between_the_two_buttons_and_stay_inside() {
    let mut f = fx("rh2-tab");
    let shown = empty_trash_asked(&mut f);
    let steps: [(bool, &str); 6] =
        [(false, EMPTY_TRASH), (false, CANCEL), (false, EMPTY_TRASH), (true, CANCEL), (true, EMPTY_TRASH), (true, CANCEL)];
    for (i, (shift, want)) in steps.iter().enumerate() {
        key(f.app(), NamedKey::Tab, *shift);
        assert!(confirm_open(&f), "RH2: {} keeps the dialog open (step {i})", if *shift { "Shift+Tab" } else { "Tab" });
        let t = T::of(f.app());
        let d = t.dialog(EMPTY_TITLE);
        assert!(t.below(d).contains(&t.focus()), "RH2: the focus stays inside the dialog (step {i}):\n{}", t.dump());
        assert_eq!(
            (t.focused_role(), t.focused_name()),
            (Some(Role::Button), want.to_string()),
            "RH2: {} moves the focus to « {want} » (step {i}):\n{}",
            if *shift { "Shift+Tab" } else { "Tab" },
            t.dump()
        );
    }
    assert!(shown.iter().all(|id| !f.purged(id)), "RH2: moving the focus purges nothing");
}

/// RH2: Enter at once presses « Cancel », which holds the focus: nothing is purged, and the dialog
/// closes.
#[test]
fn rh2_enter_at_once_purges_nothing() {
    let mut f = fx("rh2-enter-at-once");
    let shown = empty_trash_asked(&mut f);
    key(f.app(), NamedKey::Enter, false);
    for id in &shown {
        assert!(!f.purged(id) && f.trashed(id), "RH2: a stray Enter purges nothing ({id})");
    }
    assert!(!confirm_open(&f), "RH2: Enter presses the focused button, « Cancel »: the dialog closes");
}

/// RH2: Space on « Cancel » cancels, as Enter does.
#[test]
fn rh2_space_on_cancel_cancels() {
    let mut f = fx("rh2-space-cancel");
    let shown = empty_trash_asked(&mut f);
    key(f.app(), NamedKey::Space, false);
    assert!(shown.iter().all(|id| !f.purged(id)), "RH2: Space on « Cancel » purges nothing");
    assert!(!confirm_open(&f), "RH2: Space presses the focused button, « Cancel »: the dialog closes");
}

/// RH2, ch. 03: Enter on « Empty trash » purges what was shown, and keeps a document trashed after the
/// view.
#[test]
fn rh2_enter_on_empty_trash_purges_what_was_shown() {
    let mut f = fx("rh2-enter-empty");
    let shown = empty_trash_asked(&mut f);
    let late = trashed_after_the_view(&mut f);
    key(f.app(), NamedKey::Tab, false);
    key(f.app(), NamedKey::Enter, false);
    for id in &shown {
        assert!(f.purged(id), "RH2: Enter on « Empty trash » purges what was shown ({id})");
    }
    assert!(!f.purged(&late) && f.trashed(&late), "RH2, ch. 03: a document trashed after the view stays in the trash");
    assert!(!confirm_open(&f), "RH2: the dialog closes");
}

/// RH2, ch. 03: Space on « Empty trash » purges what was shown, as Enter does.
#[test]
fn rh2_space_on_empty_trash_purges_what_was_shown() {
    let mut f = fx("rh2-space-empty");
    let shown = empty_trash_asked(&mut f);
    let late = trashed_after_the_view(&mut f);
    key(f.app(), NamedKey::Tab, false);
    key(f.app(), NamedKey::Space, false);
    for id in &shown {
        assert!(f.purged(id), "RH2: Space on « Empty trash » purges what was shown ({id})");
    }
    assert!(!f.purged(&late), "RH2, ch. 03: a document trashed after the view stays in the trash");
}

/// RH2: Escape cancels, whichever button holds the focus.
#[test]
fn rh2_escape_cancels_from_either_button() {
    let mut f = fx("rh2-escape");
    let shown = empty_trash_asked(&mut f);
    key(f.app(), NamedKey::Escape, false);
    assert!(!confirm_open(&f), "RH2: Escape cancels with the focus on « Cancel »");
    assert!(shown.iter().all(|id| !f.purged(id)), "RH2: Escape purges nothing");

    let mut g = fx("rh2-escape-on-empty");
    let shown = empty_trash_asked(&mut g);
    key(g.app(), NamedKey::Tab, false);
    key(g.app(), NamedKey::Escape, false);
    assert!(!confirm_open(&g), "RH2: Escape cancels with the focus on « Empty trash »");
    assert!(shown.iter().all(|id| !g.purged(id)), "RH2: Escape purges nothing, even from « Empty trash »");
}

/// RH2: a line of the dialog says its keys: Tab, Enter, Space and Escape.
#[test]
fn rh2_a_line_of_the_dialog_says_its_keys() {
    let mut f = fx("rh2-keys-line");
    empty_trash_asked(&mut f);
    let t = T::of(f.app());
    let d = t.dialog(EMPTY_TITLE);
    let says = |id: NodeId| {
        let s = t.spoken(id);
        ["Tab", "Enter", "Space", "Escape"].iter().all(|k| s.contains(k))
    };
    let lines: Vec<NodeId> =
        t.below(d).into_iter().filter(|id| !t.role(*id).is_some_and(|r| BUTTONS.contains(&r)) && *id != d && says(*id)).collect();
    assert!(
        !lines.is_empty(),
        "RH2: a line of « Empty the trash? » says its keys (Tab, Enter, Space, Escape):\n{}",
        t.dump()
    );
}

// ======================================================================= RH1: « Restore into… »

/// A thread « Gone » holding one document, deleted (its document goes to the trash and needs a
/// thread); Settings opened; the document's row clicked: the « Restore … into… » chooser is open, its
/// options the two live threads. The document's id.
fn restore_into_asked(f: &mut Fx) -> String {
    let store = f.l.store.clone();
    let gone = f.l.app.rt.block_on(store.create_thread(Thread::new("Gone".into(), String::new()))).unwrap().id_string().unwrap();
    let svc = f.l.docs();
    let id = f.l.app.rt.block_on(svc.create(new_user_document("Lost page", &gone, "text"))).unwrap().id;
    f.l.app.rt.block_on(sovereign_docs::delete_thread_to_trash(&svc, store.as_ref(), &gone)).expect("thread deleted");
    f.app().load_workspace_now();
    f.app().focus_or_toggle(WindowKind::Settings);
    f.app().trash_row_action(TrashRowAction::RestoreOne(id.clone()));
    assert!(matches!(f.l.app.trash_modal, Some(TrashModal::ChooseThread { .. })), "setup: the chooser is open");
    frames(f.app(), 2);
    id
}

fn chooser_open(f: &Fx) -> bool {
    matches!(f.l.app.trash_modal, Some(TrashModal::ChooseThread { .. }))
}

/// RH1, RH4: a screen reader's Click on a thread of « Restore into… » does what the click on its row
/// does: the document is restored into that thread, and the chooser closes.
#[test]
fn rh1_restore_into_a_screen_readers_click_on_a_thread_does_what_the_click_does() {
    let mut clicked = fx("rh1-restore-click");
    let doc_c = restore_into_asked(&mut clicked);
    let p = trash_point(&clicked, ModalHit::Thread(1));
    click(clicked.app(), p);
    assert!(!clicked.trashed(&doc_c), "setup: the click on the row restores");
    assert_eq!(clicked.thread_of(&doc_c), clicked.l.threads[1], "setup: into the row's thread");

    let mut heard = fx("rh1-restore-sr");
    let doc = restore_into_asked(&mut heard);
    let t = T::of(heard.app());
    let o = t.in_dialog("Restore", &OPTIONS, "Thread 001");
    sr(heard.app(), o, Action::Click);
    assert!(!heard.trashed(&doc), "RH1: a screen reader's Click on « Thread 001 » restores the document, as the click does");
    assert_eq!(heard.thread_of(&doc), heard.l.threads[1], "RH1: into the thread it names");
    assert!(!chooser_open(&heard), "RH1: the chooser closes, as after the click");
    assert_eq!(heard.said(), clicked.said(), "RH1, RH4: the same words after it as after the click");
}

/// RH1: a screen reader's Click on « Cancel » closes « Restore into… » and restores nothing.
#[test]
fn rh1_restore_into_a_screen_readers_click_on_cancel_does_what_the_click_does() {
    let mut clicked = fx("rh1-restore-cancel-click");
    restore_into_asked(&mut clicked);
    let p = trash_point(&clicked, ModalHit::Cancel);
    click(clicked.app(), p);
    assert!(!chooser_open(&clicked), "setup: the click on Cancel closes the chooser");

    let mut heard = fx("rh1-restore-cancel-sr");
    let doc = restore_into_asked(&mut heard);
    let t = T::of(heard.app());
    let b = t.in_dialog("Restore", &BUTTONS, CANCEL);
    sr(heard.app(), b, Action::Click);
    assert!(!chooser_open(&heard), "RH1: a screen reader's Click on « Cancel » closes the chooser");
    assert!(heard.trashed(&doc), "RH1: Cancel restores nothing");
}

/// RH1: a screen reader's Focus on a thread of « Restore into… » moves the keyboard's focus there: the
/// tree's focus is on it, and Enter restores into it. A Focus on « Cancel » moves the focus there.
#[test]
fn rh1_restore_into_a_screen_readers_focus_moves_the_keyboards_focus() {
    let mut f = fx("rh1-restore-focus");
    let doc = restore_into_asked(&mut f);
    let t = T::of(f.app());
    let cancel = t.in_dialog("Restore", &BUTTONS, CANCEL);
    sr(f.app(), cancel, Action::Focus);
    let t = T::of(f.app());
    assert_eq!(t.focused_name(), CANCEL, "RH1: a Focus on « Cancel » moves the focus there:\n{}", t.dump());

    let o = t.in_dialog("Restore", &OPTIONS, "Thread 001");
    sr(f.app(), o, Action::Focus);
    let t = T::of(f.app());
    assert_eq!(
        (t.focused_role(), t.focused_name()),
        (Some(Role::ListBoxOption), "Thread 001".to_string()),
        "RH1: a Focus on « Thread 001 » moves the focus there:\n{}",
        t.dump()
    );
    key(f.app(), NamedKey::Enter, false);
    assert!(!f.trashed(&doc), "RH1: Enter then restores (its key, unchanged by RH4)");
    assert_eq!(f.thread_of(&doc), f.l.threads[1], "RH1: into the thread the Focus chose");
}

// ======================================================================= RH1: the orphan chooser

/// A thread « Old drafts » holding one document, deleted by another device: the document waits for a
/// decision. The Alerts window opened, and its « Move to a thread… » pressed (by a screen reader, as
/// C-ALRT AL2 holds it): the chooser for the documents of a deleted thread is open. The document's id.
fn orphan_chooser_asked(f: &mut Fx) -> String {
    let store = f.l.store.clone();
    let t = f.l.app.rt.block_on(store.create_thread(Thread::new("Old drafts".into(), String::new()))).unwrap().id_string().unwrap();
    let docs = f.l.docs();
    let id = f.l.app.rt.block_on(docs.create(new_user_document("Draft one", &t, "text"))).unwrap().id;
    f.l.app.rt.block_on(store.soft_delete_thread(&t)).unwrap();
    f.app().load_workspace_now();
    f.app().refresh_alerts();
    f.app().focus_or_toggle(WindowKind::Alerts);
    frames(f.app(), 2);
    assert_eq!(f.waiting(), vec![id.clone()], "setup: the document waits");
    let tr = T::of(f.app());
    let b = tr.one(&BUTTONS, OrphanAction::MoveTo.label());
    sr(f.app(), b, Action::Click);
    assert!(f.l.app.orphan_modal.is_some(), "setup: « Move to a thread… » opens the chooser");
    id
}

/// RH1, RH4: a screen reader's Click on a thread of the orphan chooser does what the click on its row
/// does (`ThreadChooser::click`: a row moves into its thread): the document moves into that thread and
/// waits no more, and the chooser closes.
#[test]
fn rh1_orphan_chooser_a_screen_readers_click_on_a_thread_moves_into_it() {
    let mut f = fx("rh1-orphan-click");
    let doc = orphan_chooser_asked(&mut f);
    let t = T::of(f.app());
    let o = t.in_dialog("Move", &OPTIONS, "Thread 001");
    sr(f.app(), o, Action::Click);
    assert!(f.l.app.orphan_modal.is_none(), "RH1: the chooser closes, as after a click on a row");
    assert_eq!(f.thread_of(&doc), f.l.threads[1], "RH1: the document moves into the thread it names");
    assert!(f.waiting().is_empty(), "RH1: it waits no more");
}

/// RH1: a screen reader's Click on « Cancel » closes the orphan chooser, and the document still waits.
#[test]
fn rh1_orphan_chooser_a_screen_readers_click_on_cancel_closes_it() {
    let mut f = fx("rh1-orphan-cancel");
    let doc = orphan_chooser_asked(&mut f);
    let t = T::of(f.app());
    let b = t.in_dialog("Move", &BUTTONS, CANCEL);
    sr(f.app(), b, Action::Click);
    assert!(f.l.app.orphan_modal.is_none(), "RH1: a screen reader's Click on « Cancel » closes the chooser");
    assert_eq!(f.waiting(), vec![doc], "RH1: Cancel moves nothing");
}

/// RH1: a screen reader's Focus on a thread of the orphan chooser moves the keyboard's focus there (the
/// tree's focus, and Enter moves into it); a Focus on « Cancel » moves the focus there.
#[test]
fn rh1_orphan_chooser_a_screen_readers_focus_moves_the_keyboards_focus() {
    let mut f = fx("rh1-orphan-focus");
    let doc = orphan_chooser_asked(&mut f);
    let t = T::of(f.app());
    let cancel = t.in_dialog("Move", &BUTTONS, CANCEL);
    sr(f.app(), cancel, Action::Focus);
    let t = T::of(f.app());
    assert_eq!(t.focused_name(), CANCEL, "RH1: a Focus on « Cancel » moves the focus there:\n{}", t.dump());

    let o = t.in_dialog("Move", &OPTIONS, "Thread 001");
    sr(f.app(), o, Action::Focus);
    let t = T::of(f.app());
    assert_eq!(
        (t.focused_role(), t.focused_name()),
        (Some(Role::ListBoxOption), "Thread 001".to_string()),
        "RH1: a Focus on « Thread 001 » moves the focus there:\n{}",
        t.dump()
    );
    key(f.app(), NamedKey::Enter, false);
    assert_eq!(f.thread_of(&doc), f.l.threads[1], "RH1: Enter then moves into the thread the Focus chose");
}

// ======================================================================= RH1: the new thread

/// The new-thread dialog (*New lane*), the name « Garden » typed.
fn new_thread_asked(f: &mut Fx) {
    f.app().open_new_thread_prompt();
    frames(f.app(), 2);
    type_text(f.app(), "Garden");
    assert_eq!(f.l.app.new_thread_prompt.as_ref().map(|p| p.name()), Some("Garden".to_string()), "setup: the name is typed");
}

/// RH1, RH4: a screen reader's Click on « Create » does what the click on it does: the dialog closes
/// and the thread « Garden » is made, its lane shown.
#[test]
fn rh1_new_thread_a_screen_readers_click_on_create_does_what_the_click_does() {
    let mut clicked = fx("rh1-new-click");
    new_thread_asked(&mut clicked);
    let r: Rect = clicked.l.app.new_thread_prompt.as_mut().unwrap().layout(W, H).create;
    click(clicked.app(), r.center());
    assert!(clicked.l.app.new_thread_prompt.is_none(), "setup: the click on Create closes the dialog");
    assert!(clicked.l.app.lane_names.iter().any(|n| n == "Garden"), "setup: the click makes the lane");

    let mut heard = fx("rh1-new-sr");
    new_thread_asked(&mut heard);
    let t = T::of(heard.app());
    let b = t.one(&BUTTONS, CREATE);
    sr(heard.app(), b, Action::Click);
    assert!(heard.l.app.new_thread_prompt.is_none(), "RH1: a screen reader's Click on « Create » closes the dialog");
    assert_eq!(
        heard.l.app.lane_names.iter().filter(|n| *n == "Garden").count(),
        clicked.l.app.lane_names.iter().filter(|n| *n == "Garden").count(),
        "RH1: the thread is made, as by the click"
    );
    assert_eq!(heard.l.app.lane_names, clicked.l.app.lane_names, "RH1, RH4: the same lanes after it as after the click");
}

/// RH1: a screen reader's Focus on « Create » moves the keyboard's focus there; a Focus on the field
/// brings it back.
#[test]
fn rh1_new_thread_a_screen_readers_focus_moves_the_keyboards_focus() {
    let mut f = fx("rh1-new-focus");
    new_thread_asked(&mut f);
    let t = T::of(f.app());
    let b = t.one(&BUTTONS, CREATE);
    sr(f.app(), b, Action::Focus);
    let t = T::of(f.app());
    assert_eq!(t.focused_name(), CREATE, "RH1: a Focus on « Create » moves the focus there:\n{}", t.dump());
    let field = t.one(&FIELDS, THREAD_NAME);
    sr(f.app(), field, Action::Focus);
    let t = T::of(f.app());
    assert_eq!(
        (t.focused_role(), t.focused_name()),
        (Some(Role::TextInput), THREAD_NAME.to_string()),
        "RH1: a Focus on the field moves the focus back to it:\n{}",
        t.dump()
    );
}

// ======================================================================= RH1: the rename dialogs

/// The rename field over the first lane's label, as a double-click on it opens it.
fn lane_rename_asked(f: &mut Fx) {
    let thread = f.l.threads[0].clone();
    f.app().open_lane_rename(&thread);
    assert!(f.l.app.lane_rename.is_some(), "setup: the lane's rename field is open");
    frames(f.app(), 2);
}

/// Settings → Devices, one paired device (« Laptop »), open on top.
fn devices_open(f: &mut Fx) {
    let dir = tempfile::tempdir().unwrap();
    let (own, a) = (peer_id(), peer_id());
    let this = this_name(f.app());
    let node = install_node(f.app(), &own, &this, &[(&a, PAIRED)], dir.path());
    f.keep.push(Box::new(node));
    f.keep.push(Box::new(dir));
    open_devices(f.app());
    frames(f.app(), 2);
}

/// The Devices window, and this device's rename field over it.
fn device_rename_asked(f: &mut Fx) {
    devices_open(f);
    f.app().open_device_rename(RenameTarget::ThisDevice);
    assert!(f.l.app.device_rename.is_some(), "setup: the device's rename field is open");
    frames(f.app(), 2);
}

/// RH1: the lane's rename dialog draws no button; a screen reader's Focus on its field holds the
/// keyboard's focus there. (What else the tree offers while it is open is walked by
/// `rh1_walk_the_lane_rename`.)
#[test]
fn rh1_rename_lane_a_screen_readers_focus_on_its_field_holds_the_focus() {
    let mut f = fx("rh1-rename-lane-focus");
    lane_rename_asked(&mut f);
    let t = T::of(f.app());
    let field = t.one(&FIELDS, THREAD_NAME);
    sr(f.app(), field, Action::Focus);
    let t = T::of(f.app());
    assert_eq!(
        (t.focused_role(), t.focused_name()),
        (Some(Role::TextInput), THREAD_NAME.to_string()),
        "RH1: the focus is on the lane's rename field:\n{}",
        t.dump()
    );
}

/// RH1: the device's rename dialog draws no button; a screen reader's Focus on its field holds the
/// keyboard's focus there. (What else the tree offers while it is open is walked by
/// `rh1_walk_the_device_rename`.)
#[test]
fn rh1_rename_device_a_screen_readers_focus_on_its_field_holds_the_focus() {
    let mut f = fx("rh1-rename-device-focus");
    device_rename_asked(&mut f);
    let t = T::of(f.app());
    let field = t.one(&FIELDS, THIS_DEVICES_NAME);
    sr(f.app(), field, Action::Focus);
    let t = T::of(f.app());
    assert_eq!(
        (t.focused_role(), t.focused_name()),
        (Some(Role::TextInput), THIS_DEVICES_NAME.to_string()),
        "RH1: the focus is on the device's rename field:\n{}",
        t.dump()
    );
}

// ======================================================================= RH1: the Devices window

/// RH1, RH4: a screen reader's Click on « Rename this device » does what a click on it does
/// (`App::open_device_rename`): the field holding this device's name opens, with the focus.
#[test]
fn rh1_devices_a_screen_readers_click_on_rename_this_device_opens_its_field() {
    let mut f = fx("rh1-devices-this");
    devices_open(&mut f);
    let t = T::of(f.app());
    let b = t.one(&BUTTONS, RENAME_THIS);
    sr(f.app(), b, Action::Click);
    assert!(f.l.app.device_rename.is_some(), "RH1: a screen reader's Click on « Rename this device » opens the field");
    let t = T::of(f.app());
    assert_eq!(
        (t.focused_role(), t.focused_name()),
        (Some(Role::TextInput), THIS_DEVICES_NAME.to_string()),
        "RH1: the field for this device's name holds the focus, as after the click:\n{}",
        t.dump()
    );
}

/// RH1, RH4: a screen reader's Click on « Rename {device} » does what a click on it does: the field
/// holding the paired device's name opens, with the focus.
#[test]
fn rh1_devices_a_screen_readers_click_on_rename_a_paired_device_opens_its_field() {
    let mut f = fx("rh1-devices-paired");
    devices_open(&mut f);
    let t = T::of(f.app());
    let b = t.one(&BUTTONS, RENAME_PAIRED);
    sr(f.app(), b, Action::Click);
    assert!(f.l.app.device_rename.is_some(), "RH1: a screen reader's Click on « Rename Laptop » opens the field");
    let t = T::of(f.app());
    assert_eq!(
        (t.focused_role(), t.focused_name()),
        (Some(Role::TextInput), NAME_OF_PAIRED.to_string()),
        "RH1: the field for the paired device's name holds the focus:\n{}",
        t.dump()
    );
}

/// RH1: a screen reader's Focus on each Rename button of the Devices window moves the focus there.
#[test]
fn rh1_devices_a_screen_readers_focus_on_a_rename_button_moves_the_focus() {
    let mut f = fx("rh1-devices-focus");
    devices_open(&mut f);
    for name in [RENAME_THIS, RENAME_PAIRED] {
        let t = T::of(f.app());
        let b = t.one(&BUTTONS, name);
        sr(f.app(), b, Action::Focus);
        let t = T::of(f.app());
        assert_eq!(t.focus(), t.one(&BUTTONS, name), "RH1: a Focus on « {name} » moves the focus there:\n{}", t.dump());
        assert!(f.l.app.device_rename.is_none(), "RH1: a Focus opens nothing");
    }
}

// ======================================================================= RH1: the general walk

/// What a click can change, as the walk reads it (see the module's readings): every reachable node's
/// role, spoken name, value, toggled, selected and disabled state, in order; the focused node; the open
/// windows, in order; what is on top.
#[derive(PartialEq, Debug)]
struct Look {
    nodes: Vec<(Role, String, Option<String>, Option<Toggled>, Option<bool>, bool)>,
    focus: (Option<Role>, String),
    windows: Vec<&'static str>,
    on_top: OnTop,
}

fn look(app: &mut App) -> Look {
    let t = T::of(app);
    let nodes = t
        .order()
        .into_iter()
        .map(|id| {
            let n = t.node(id).expect("reachable");
            (n.role(), t.spoken(id), n.value().map(str::to_string), n.toggled(), n.is_selected(), n.is_disabled())
        })
        .collect();
    Look { nodes, focus: (t.focused_role(), t.focused_name()), windows: windows(app), on_top: app.on_top() }
}

/// A node of the walk, named so that a fresh shell in the same state finds it again: its role, its
/// spoken name, and which of the nodes of that role and name it is, in document order.
#[derive(Clone, Debug, PartialEq)]
struct Key3 {
    role: Role,
    name: String,
    nth: usize,
}

/// The reachable nodes that carry Click and are not disabled, in document order.
fn clickable(t: &T) -> Vec<Key3> {
    let mut out: Vec<Key3> = Vec::new();
    for id in t.order() {
        let n = t.node(id).expect("reachable");
        if !n.supports_action(Action::Click) || n.is_disabled() {
            continue;
        }
        let (role, name) = (n.role(), t.spoken(id));
        let nth = out.iter().filter(|k| k.role == role && k.name == name).count();
        out.push(Key3 { role, name, nth });
    }
    out
}

fn find_key(t: &T, k: &Key3) -> Option<NodeId> {
    t.order()
        .into_iter()
        .filter(|id| t.role(*id) == Some(k.role) && t.spoken(*id) == k.name)
        .nth(k.nth)
}

/// RH1's general rule over one window or dialog: every node of the tree that carries Click, clicked
/// by a screen reader, changes something. A shell in the state `build` makes is clicked node after
/// node; after a Click that changed something, a fresh shell in the same state takes the next one.
fn walk(what: &str, build: fn(&mut Fx)) {
    let fresh = |n: usize| {
        let mut f = fx(&format!("walk-{what}-{n}"));
        build(&mut f);
        frames(f.app(), 2);
        f
    };
    let mut rebuilt = 0;
    let mut f = fresh(rebuilt);
    let first = T::of(f.app());
    let keys = clickable(&first);
    let dump = first.dump();
    let mut idle: Vec<Key3> = Vec::new();
    let mut lost: Vec<Key3> = Vec::new();
    for k in keys {
        let before = look(f.app());
        let t = T::of(f.app());
        let Some(id) = find_key(&t, &k) else {
            lost.push(k);
            continue;
        };
        sr(f.app(), id, Action::Click);
        frames(f.app(), 2);
        let after = look(f.app());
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
        "RH1 ({what}): a node that carries Click changes something when clicked, or carries none; these change nothing:\n{}\n\nthe tree:\n{dump}",
        idle.iter().map(|k| format!("{:?} « {} » (#{})", k.role, k.name, k.nth)).collect::<Vec<_>>().join("\n")
    );
}

fn open(f: &mut Fx, kind: WindowKind) {
    f.app().focus_or_toggle(kind);
    assert_eq!(top_window(&f.l.app), Some(kind_name(kind)), "setup: the {} window opens on top", kind_name(kind));
}

/// An alert on a new document, read by the status line and the Alerts window.
fn an_alert(f: &mut Fx) -> String {
    let id = f.l.doc_in(1, "Watched note");
    let docs = f.l.docs();
    f.l.app
        .rt
        .block_on(docs.raise_alert(IncomingAlert {
            id: id.clone(),
            device: FROM_DEVICE.into(),
            finding: FINDING.into(),
            previous_version: None,
        }))
        .expect("the alert is raised");
    f.app().refresh_alerts();
    assert!(!f.l.app.alert_notices.is_empty(), "setup: the alert is read");
    id
}

/// A document of a thread deleted by another device, waiting.
fn a_waiting_document(f: &mut Fx) -> String {
    let store = f.l.store.clone();
    let t = f.l.app.rt.block_on(store.create_thread(Thread::new("Old drafts".into(), String::new()))).unwrap().id_string().unwrap();
    let docs = f.l.docs();
    let id = f.l.app.rt.block_on(docs.create(new_user_document("Draft one", &t, "text"))).unwrap().id;
    f.l.app.rt.block_on(store.soft_delete_thread(&t)).unwrap();
    f.app().load_workspace_now();
    f.app().refresh_alerts();
    id
}

#[test]
fn rh1_walk_the_workspace() {
    walk("workspace", |_| {});
}

#[test]
fn rh1_walk_the_chat_window() {
    walk("chat", |f| open(f, WindowKind::Chat));
}

#[test]
fn rh1_walk_the_settings_window() {
    walk("settings", |f| open(f, WindowKind::Settings));
}

#[test]
fn rh1_walk_the_search_window() {
    walk("search", |f| open(f, WindowKind::Search));
}

#[test]
fn rh1_walk_the_models_window() {
    walk("models", |f| open(f, WindowKind::Models));
}

#[test]
fn rh1_walk_the_personal_data_window() {
    walk("pii", |f| open(f, WindowKind::Pii));
}

#[test]
fn rh1_walk_the_devices_window() {
    walk("devices", devices_open);
}

#[test]
fn rh1_walk_the_alerts_window() {
    walk("alerts", |f| {
        an_alert(f);
        a_waiting_document(f);
        open(f, WindowKind::Alerts);
    });
}

#[test]
fn rh1_walk_the_previous_values_window() {
    walk("previous-values", |f| open(f, WindowKind::PreviousValues));
}

#[test]
fn rh1_walk_the_document_window() {
    walk("document", |f| {
        let i = f.l.app.cards.iter().position(|c| c.title == NOTE).expect("setup: the note's card");
        f.app().open_doc_window(i);
        assert_eq!(top_window(&f.l.app), Some("Doc"), "setup: the document's window opens");
    });
}

#[test]
fn rh1_walk_a_notice() {
    walk("notice", |f| {
        f.app().set_notice("Moved", "2 documents moved together.");
        assert_eq!(f.l.app.on_top(), OnTop::Notice, "setup: the notice is on top");
    });
}

#[test]
fn rh1_walk_empty_the_trash() {
    walk("empty-trash", |f| {
        empty_trash_asked(f);
    });
}

#[test]
fn rh1_walk_restore_into() {
    walk("restore-into", |f| {
        restore_into_asked(f);
    });
}

#[test]
fn rh1_walk_the_orphan_chooser() {
    walk("orphan-chooser", |f| {
        orphan_chooser_asked(f);
    });
}

#[test]
fn rh1_walk_the_new_thread_dialog() {
    walk("new-thread", new_thread_asked);
}

#[test]
fn rh1_walk_the_lane_rename() {
    walk("lane-rename", lane_rename_asked);
}

#[test]
fn rh1_walk_the_device_rename() {
    walk("device-rename", device_rename_asked);
}

// ======================================================================= RH3: the status line

/// What the status line holds, for each case of RH3's order.
#[derive(Clone, Copy, Debug)]
enum Line {
    AlertAlone,
    CountAlone,
    CountWithVersion,
    CountWithAlert,
    VersionAlone,
}

/// The window each case opens (RH3's order).
fn opens(line: Line) -> WindowKind {
    match line {
        Line::AlertAlone | Line::CountWithAlert => WindowKind::Alerts,
        Line::CountAlone | Line::CountWithVersion => WindowKind::Pii,
        Line::VersionAlone => WindowKind::Devices,
    }
}

/// The shell with the status line holding `line`: a real alert; the count of values to review (three
/// wait); a paired device that runs an older version.
fn status_holding(f: &mut Fx, line: Line) {
    if matches!(line, Line::AlertAlone | Line::CountWithAlert) {
        an_alert(f);
    }
    if matches!(line, Line::CountWithVersion | Line::VersionAlone) {
        f.l.app.older_peers = vec![(peer_id(), PAIRED.to_string())];
    }
    if matches!(line, Line::CountAlone | Line::CountWithVersion | Line::CountWithAlert) {
        f.l.app.pii_waiting = 3;
    }
    frames(f.app(), 2);
    let said = f.l.app.status_notice().map(|(s, _)| s).unwrap_or_default();
    let count = said.contains("personal data to review");
    let version = said.contains("older version");
    let alert = said.contains("look suspicious") || said.contains("looks suspicious") || said.contains("press A");
    let want = match line {
        Line::AlertAlone => alert && !count,
        Line::CountAlone => count && !alert && !version,
        Line::CountWithVersion => count && version && !alert,
        Line::CountWithAlert => count && alert,
        Line::VersionAlone => version && !count && !alert,
    };
    assert!(want, "setup ({line:?}): the status line holds what the case says: {said:?}");
}

/// How the notice is pressed.
#[derive(Clone, Copy, Debug)]
enum Hand {
    Pointer,
    ScreenReader,
}

/// The status line's notice node: an alert or a status, named by what the line says.
fn notice_node(t: &T, said: &str) -> NodeId {
    let v = t.named(&[Role::Alert, Role::Status], said);
    assert_eq!(v.len(), 1, "one notice node named by the status line « {said} », found {}:\n{}", v.len(), t.dump());
    v[0]
}

fn press_notice(f: &mut Fx, hand: Hand) {
    match hand {
        Hand::Pointer => {
            frames(f.app(), 2);
            let r = f.l.app.status_notice_rect.expect("the notice is drawn");
            click(f.app(), r.center());
        }
        Hand::ScreenReader => {
            let said = f.l.app.status_notice().map(|(s, _)| s).expect("the status line holds a notice");
            let t = T::of(f.app());
            let n = notice_node(&t, &said);
            sr(f.app(), n, Action::Click);
        }
    }
}

/// RH3: the notice opens the window its case names, by `hand`; that window is on top, open once.
fn rh3_opens(line: Line, hand: Hand) {
    let mut f = fx(&format!("rh3-{line:?}-{hand:?}"));
    status_holding(&mut f, line);
    let kind = opens(line);
    assert_eq!(count_of(&f.l.app, kind), 0, "setup: the {} window is not open", kind_name(kind));
    press_notice(&mut f, hand);
    assert_eq!(
        top_window(&f.l.app),
        Some(kind_name(kind)),
        "RH3 ({line:?}, {hand:?}): the notice opens the {} window, on top; windows: {:?}",
        kind_name(kind),
        windows(&f.l.app)
    );
    assert_eq!(count_of(&f.l.app, kind), 1, "RH3: once");
}

/// RH3: with the window the notice names already open under another, the notice brings it to the
/// front, open once, with the focus. What failed, if anything, for the case.
fn rh3_brings_to_front(line: Line, hand: Hand) -> Option<String> {
    let mut f = fx(&format!("rh3-front-{line:?}-{hand:?}"));
    status_holding(&mut f, line);
    let kind = opens(line);
    if kind == WindowKind::Devices {
        open_devices(f.app());
    } else {
        open(&mut f, kind);
    }
    open(&mut f, WindowKind::Settings);
    frames(f.app(), 2);
    press_notice(&mut f, hand);
    if top_window(&f.l.app) != Some(kind_name(kind)) {
        return Some(format!(
            "{line:?}: the {} window, already open, does not come to the front; windows: {:?}",
            kind_name(kind),
            windows(&f.l.app)
        ));
    }
    if count_of(&f.l.app, kind) != 1 {
        return Some(format!("{line:?}: the {} window is open {} times", kind_name(kind), count_of(&f.l.app, kind)));
    }
    if kind == WindowKind::Alerts {
        let t = T::of(f.app());
        let ns = t.focus().0 & !((1u64 << 32) - 1);
        if ns != crate::panels::ALERTS_NS {
            return Some(format!("{line:?}: the focus is not in the Alerts window:\n{}", t.dump()));
        }
    }
    None
}

fn rh3_brings_to_front_in_every_case(hand: Hand) {
    let failed: Vec<String> = [Line::AlertAlone, Line::CountAlone, Line::CountWithVersion, Line::CountWithAlert, Line::VersionAlone]
        .into_iter()
        .filter_map(|line| rh3_brings_to_front(line, hand))
        .collect();
    assert!(
        failed.is_empty(),
        "RH3 ({hand:?}): the window already open comes to the front with the focus; it does not in:\n{}",
        failed.join("\n")
    );
}

#[test]
fn rh3_an_alert_alone_opens_alerts_by_a_click() {
    rh3_opens(Line::AlertAlone, Hand::Pointer);
}

#[test]
fn rh3_an_alert_alone_opens_alerts_by_a_screen_readers_click() {
    rh3_opens(Line::AlertAlone, Hand::ScreenReader);
}

#[test]
fn rh3_the_count_alone_opens_the_personal_data_window_by_a_click() {
    rh3_opens(Line::CountAlone, Hand::Pointer);
}

#[test]
fn rh3_the_count_alone_opens_the_personal_data_window_by_a_screen_readers_click() {
    rh3_opens(Line::CountAlone, Hand::ScreenReader);
}

#[test]
fn rh3_the_count_with_a_devices_version_opens_the_personal_data_window_by_a_click() {
    rh3_opens(Line::CountWithVersion, Hand::Pointer);
}

#[test]
fn rh3_the_count_with_a_devices_version_opens_the_personal_data_window_by_a_screen_readers_click() {
    rh3_opens(Line::CountWithVersion, Hand::ScreenReader);
}

#[test]
fn rh3_the_count_with_an_alert_opens_alerts_by_a_click() {
    rh3_opens(Line::CountWithAlert, Hand::Pointer);
}

#[test]
fn rh3_the_count_with_an_alert_opens_alerts_by_a_screen_readers_click() {
    rh3_opens(Line::CountWithAlert, Hand::ScreenReader);
}

#[test]
fn rh3_a_devices_version_alone_opens_devices_by_a_click() {
    rh3_opens(Line::VersionAlone, Hand::Pointer);
}

#[test]
fn rh3_a_devices_version_alone_opens_devices_by_a_screen_readers_click() {
    rh3_opens(Line::VersionAlone, Hand::ScreenReader);
}

/// RH3: in the tree, the notice carries Click, in every case of the order.
#[test]
fn rh3_the_notice_carries_click_in_the_tree() {
    let mut missing = Vec::new();
    for line in [Line::AlertAlone, Line::CountAlone, Line::CountWithVersion, Line::CountWithAlert, Line::VersionAlone] {
        let mut f = fx(&format!("rh3-carries-{line:?}"));
        status_holding(&mut f, line);
        let said = f.l.app.status_notice().map(|(s, _)| s).expect("the status line holds a notice");
        let t = T::of(f.app());
        let n = notice_node(&t, &said);
        if !t.node(n).is_some_and(|n| n.supports_action(Action::Click)) {
            missing.push(format!("{line:?}: « {said} »"));
        }
    }
    assert!(missing.is_empty(), "RH3: the status line's notice carries Click in the tree; it does not in:\n{}", missing.join("\n"));
}

#[test]
fn rh3_the_window_already_open_comes_to_the_front_by_a_click() {
    rh3_brings_to_front_in_every_case(Hand::Pointer);
}

#[test]
fn rh3_the_window_already_open_comes_to_the_front_by_a_screen_readers_click() {
    rh3_brings_to_front_in_every_case(Hand::ScreenReader);
}
