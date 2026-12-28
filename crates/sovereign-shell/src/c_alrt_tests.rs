//! **The Alerts window, by every hand** (spec ch. 12, *The Alerts window, by every hand — contract
//! (C-ALRT)*, AL1 to AL8, v2.0.231). Decision made by Claude Fable 5.2 (2026-11-29, and for the keys
//! line held first, 2026-12-01), based on principles set by the project owner (2026-11-14): a step of
//! the accessibility lot (« L'accessibilité est de base », the project owner, 2026-11-19). Two
//! precisions given on 2026-12-01 by the same decision maker are held here too: Tab and Shift+Tab
//! leave the selection and the tree's focus where they are, and nothing behind the window moves (AL4);
//! the window opens on its first lines, so the sentences on refused changes are what she sees first,
//! under the keys line (AL6).
//!
//! What v2.0.231 fixes: the keys line is held at the top of the body, first on screen and in the tree;
//! under it the list scrolls, its first lines the sentences on refused changes, then the alerts, then
//! the two sections; a sentence on a list that could not be read sits in that list's place; the
//! window with nothing to show draws no keys line, only the sentences on refused changes, if any, and
//! its empty sentence.
//!
//! The contract's « Its tests » paragraph, one line each, and the test that holds it:
//! - AL1, the nodes in order for a full window: `alerts_window_is_in_the_tree_as_drawn_top_to_bottom`;
//!   a list that could not be read: `alerts_window_sentence_on_a_list_that_could_not_be_read_sits_in_that_list_place`;
//!   the empty window, without and with refused changes:
//!   `alerts_window_with_nothing_to_show_holds_the_sentence_it_draws`,
//!   `alerts_window_with_only_refused_changes_holds_them_then_its_empty_sentence_and_no_keys_line`;
//! - AL2, a Click on each kind of button on a row not selected:
//!   `alerts_a_screen_reader_click_on_an_alert_button_acts_on_its_own_row`,
//!   `alerts_a_screen_reader_click_on_a_deleted_thread_button_acts_on_its_own_document_or_group`;
//!   a Focus selects: `alerts_a_screen_reader_focus_selects_the_row_and_brings_it_into_view`;
//! - AL3, the tree's focus after Up and Down: `alerts_the_tree_focus_is_on_the_selected_row_and_follows_up_and_down`;
//!   and Up from the deleted threads' first document to the last alert (the decision owner,
//!   2026-12-01): `alerts_up_from_the_first_deleted_thread_document_selects_the_last_alert`;
//! - AL4: `alerts_the_keys_do_what_the_row_buttons_do`, and its one point that may be reversed by its
//!   decision maker, `alerts_tab_and_shift_tab_move_nothing_no_tab_stop_between_the_buttons`;
//! - AL5 and AL6: `alerts_down_to_the_last_alert_leaves_it_drawn_whole_inside_the_list`,
//!   `alerts_sentences_taller_than_the_window_leave_every_alert_in_reach_of_the_keys_and_the_wheel`
//!   (the keys line stays in view there, at every step of the keys and of the wheel),
//!   `alerts_no_key_acts_on_a_row_not_drawn_whole`, `alerts_the_window_opens_on_its_first_lines`;
//! - AL7: `alerts_a_refresh_keeps_the_selected_row_and_the_scroll`,
//!   `alerts_a_click_between_a_refresh_and_the_next_frame_acts_on_the_row_drawn_under_the_pointer`;
//! - AL8: `alerts_the_texts_drawn_and_their_order_on_screen_are_unchanged`, with the one change of order
//!   (the keys line above the sentences); what each action does is held with AL2 and AL4, the same
//!   effects as a click and a key;
//! - SQ9's list: `shell_a11y_tests.rs` names `alerts_window_is_in_the_tree_as_drawn_top_to_bottom`
//!   for `draw_alerts`.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - « The window … is named « Alerts ». In it »: a node that is not a label, said « Alerts », whose
//!   subtree holds the window's parts. The parts are read in tree order (depth first); containers
//!   (a list, a group) are not parts. A label inside a list item that says the item's own name or
//!   description is the item's, not a part of its own.
//! - « The alerts, a list »: each alert's list item has a list among its ancestors under the window.
//! - « Its buttons follow it »: the buttons met after the item and before the next item or label, as
//!   its children or as its siblings.
//! - A deleted thread holding one document draws its old name above it (« All of “Notes” ») with no
//!   button; the contract does not say whether that line is a label of the tree. Both are accepted.
//! - « Named as drawn »: the texts the window draws today (AL8), taken from the same functions the
//!   drawing takes them from (the keys line is `ALERTS_KEYS`, followed by `ORPHAN_KEYS` when documents
//!   wait; a group's label is « {label} ({n} documents) »).
//! - The section on documents that could not be read « as today »: its heading (a label that starts
//!   with the heading's words), its meaning, then one label per document that holds its line.
//! - « In its place »: the label comes where that list's nodes would come in AL1's order (the alerts'
//!   after the sentences on refused changes; the deleted threads' after the alerts; the unreadable
//!   documents' under their heading).
//! - « Held at the top of the body » (the keys line): drawn once, its top within 30 px of the body's
//!   top, nothing of the list drawn across it, at every step of the keys and the wheel.
//! - « Drawn whole » (AL5, AL6) is read from where the last frame drew the row's texts (the record
//!   SY4's bounds are taken from): the row runs from 8 px above its pill « Looks suspicious » to 10 px
//!   below its « Dismiss » (the outline is drawn 9 px above the pill's text and about 13 px below the
//!   buttons' text today, and AL8 keeps the drawing). The row is drawn whole when that span is inside
//!   the window's body below the keys line (AL5: the body less the keys line) and no sentence on a
//!   refused change is drawn across it.
//! - « Brings it into view »: drawn whole after the next frame.
//! - « The scroll is kept »: `AlertsPanel::scroll` holds the same value after a refresh whose content is
//!   no shorter where the selected row is.
//! - « Escape or A closes »: the window is no longer open.
//!
//! **Not held here, and why:** « the tree's focus and the drawn outline are always on the same row »
//! is held for the tree's half only (the focus is the selected row's item, and the outline is drawn on
//! the selected row, which no test can read from the scene); that the Click goes « through the same
//! function as the click and the key » is held by its effects, the same as the mouse's and the key's.
//! What a screen reader says of these nodes is « in the tree, not heard » until someone hears it.
//!
//! **Seams** (all exist; none is added):
//!
//! | Seam | What it is |
//! |---|---|
//! | `App::build_a11y_tree`, `App::a11y_action` | the tree the adapter receives, and a screen reader's Click and Focus |
//! | `App::key_pressed` | a key as `window_event` hands it (the whole key path) |
//! | `App::handle_click`, `App::wheel_turned`, `App::cursor`, `App::build_scene` | the mouse, the wheel, a frame |
//! | `App::refresh_alerts`, `App::change_refused`, `App::focus_or_toggle` | a refresh, a refused change said, the window opened |
//! | `a11y_bounds::drawn` | where the last frame drew a text (SY4's record) |
//! | `AlertsPanel::rows`, `selected_row`, `scroll`, `orphans`, `unreadable` | what the window lists, and her place in it |
//! | `DocumentService::raise_alert`, `dismiss_alert`, `has_alert`, `read`, `orphans_of_deleted_threads` | the alerts and documents, as the other tests make them |
//! | `item7_tests::{new_app, store_with_raw, legacy_row, make_undecryptable, unlock_into}` | a store with documents that could not be read |
//! | `EncryptedGraphDB::soft_delete_thread`, `SurrealGraphDB::put_store_record_sealed` | a thread deleted by another device; a list made unreadable at rest |
//!
//! Every test runs on a fresh in-memory store and a temporary data directory (`item7_tests::new_app`).
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::sync::Arc;

use accesskit::{Action, ActionRequest, Node, NodeId, Role, TreeId};
use sovereign_ai::docs_host::new_user_document;
use sovereign_core::auth::PersonaKind;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::Thread;
use sovereign_db::surreal::SurrealGraphDB;
use sovereign_db::traits::GraphDB;
use sovereign_crypto::device_key::DeviceKey;
use sovereign_crypto::index_key::IndexKey;
use sovereign_crypto::kek::Kek;
use sovereign_crypto::key_db::KeyDatabase;
use sovereign_crypto::master_key::MasterKey;
use sovereign_db::surreal::StorageMode;
use sovereign_docs::{
    DocumentService, IncomingAlert, COULD_NOT_CHECK_ALERTS, COULD_NOT_CHECK_ORPHANS, COULD_NOT_CHECK_UNREADABLE,
    UNREADABLE_HEADING, UNREADABLE_MEANING,
};
use vello::kurbo::Rect;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::first_run_tests::{shut_runtime, H, W};
use super::item7_tests::{legacy_row, make_undecryptable, new_app, store_with_raw, unlock_into};
use super::{App, WindowContent, WindowKind};
use crate::orphans::{OrphanAction, ACTIONS, HEADING as ORPHANS_HEADING, ORPHAN_KEYS};
use crate::orphans_ui::OrphanTarget;
use crate::panels::{AlertsPanel, ALERTS_KEYS, ALERT_ROW_H};

// The document service's suite's store that fails the reads it is told to, as
// `could_not_check_tests` uses it: a list of alerts or of deleted threads cannot be read when the
// read under it fails.
#[path = "../../sovereign-docs/tests/common/faulty.rs"]
#[allow(dead_code, clippy::all)]
mod faulty;
use faulty::FaultyDb;

/// The store read under the alerts (`DocumentService::alerts`).
const ALERTS_READ: &str = "list_documents_including_deleted";
/// The store read under the documents whose thread was deleted (its first read).
const ORPHANS_READ: &str = "list_threads_including_deleted";

// ── the contract's words ─────────────────────────────────────────────────────────────────────────

const WINDOW_NAME: &str = "Alerts";
const OPEN: &str = "Open the document";
const PREVIOUS: &str = "Open the previous version";
const DISMISS: &str = "Dismiss";
const PILL: &str = "Looks suspicious";
const EMPTY: &str = "No alerts. Changes from your devices apply on their own; one that looks suspicious shows up here.";
const FINDING: &str = "injected instructions in the new content";
const FROM_DEVICE: &str = "peer-phone-c8";

fn described(finding: &str) -> String {
    format!("Looks suspicious. Found: {finding}")
}

fn refused(device: &str) -> String {
    format!("A change from {device} was refused: it was numbered far beyond anything your devices have made. Nothing was applied.")
}

/// Three devices whose changes were refused (each sentence two lines or more in a window 640 wide).
const REFUSED_FROM: [&str; 3] = ["Her laptop in the study", "Her phone with the blue case", "Her tablet in the kitchen"];

/// Ten more, for sentences taller than a small window.
const MANY_REFUSED: [&str; 10] = [
    "Her laptop in the study upstairs",
    "Her phone with the blue case",
    "Her tablet in the kitchen drawer",
    "The old desktop in the cellar",
    "Her second phone for travelling",
    "The reading tablet by the bed",
    "Her work laptop from the office",
    "The family computer in the hall",
    "Her watch with the green strap",
    "The spare laptop in the cupboard",
];

/// The window's places: 640 wide, 540 high (as round two); 360 high, for sentences taller than its
/// body; 160 high, too small for one row; and a large one, for the whole window.
const WINDOW: Rect = Rect::new(80.0, 60.0, 720.0, 600.0);
const SMALL: Rect = Rect::new(80.0, 60.0, 720.0, 420.0);
const TINY: Rect = Rect::new(80.0, 60.0, 720.0, 220.0);
const LARGE: Rect = Rect::new(60.0, 30.0, 1220.0, 770.0);

// ── the app ──────────────────────────────────────────────────────────────────────────────────────

fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.build_scene(W, H);
    }
}

struct Fx {
    app: App,
    raw: Arc<SurrealGraphDB>,
    store: Arc<EncryptedGraphDB>,
    thread: String,
    /// The failing store under it, for a list that could not be read.
    faulty: Option<Arc<FaultyDb>>,
}

impl Drop for Fx {
    fn drop(&mut self) {
        shut_runtime(&mut self.app);
    }
}

/// An unlocked workspace on a store of its own, `unreadable` of whose documents cannot be read (the
/// one-time conversion at the unlock lists them).
fn fx(tag: &str, unreadable: usize) -> Fx {
    let mut app = new_app();
    app.test_view = Some((W, H));
    let (raw, store) = app.rt.block_on(store_with_raw(&format!("c-alrt-{tag}")));
    let thread = app
        .rt
        .block_on(store.create_thread(Thread::new("Lane".into(), String::new())))
        .unwrap()
        .id_string()
        .unwrap();
    for i in 0..unreadable {
        app.rt.block_on(async {
            let id = legacy_row(&store, &thread, &format!("Unreadable {i}"), "body").await;
            make_undecryptable(&raw, &store, &id).await;
        });
    }
    unlock_into(&mut app, store.clone(), PersonaKind::Primary);
    Fx { app, raw, store, thread, faulty: None }
}

/// An unlocked workspace on an encrypted store over `FaultyDb` over an in-memory store, as
/// `could_not_check_tests` builds it.
fn faulty_fx(tag: &str) -> Fx {
    let mut app = new_app();
    app.test_view = Some((W, H));
    let (raw, faulty, store) = app.rt.block_on(async {
        let raw = Arc::new(SurrealGraphDB::new(StorageMode::Memory).await.expect("memory store"));
        raw.connect().await.expect("connect");
        raw.init_schema().await.expect("schema");
        let faulty = Arc::new(FaultyDb::new(raw.clone() as Arc<dyn GraphDB>));
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or_default();
        let dir = std::env::temp_dir();
        let kdb = |s: &str| {
            Arc::new(tokio::sync::RwLock::new(KeyDatabase::new(
                dir.join(format!("c-alrt-{}-{nanos}-{seq}-{tag}-{s}.db", std::process::id())),
            )))
        };
        let mk = MasterKey::generate();
        let store = Arc::new(EncryptedGraphDB::new(
            faulty.clone() as Arc<dyn GraphDB>,
            kdb("doc"),
            kdb("msg"),
            kdb("thr"),
            kdb("conv"),
            kdb("con"),
            kdb("shr"),
            Arc::new(Kek::generate()),
            Arc::new(IndexKey::generate()),
            Arc::new(DeviceKey::derive(&mk, "test-device").expect("device key")),
        ));
        (raw, faulty, store)
    });
    let thread = app
        .rt
        .block_on(store.create_thread(Thread::new("Lane".into(), String::new())))
        .unwrap()
        .id_string()
        .unwrap();
    unlock_into(&mut app, store.clone(), PersonaKind::Primary);
    Fx { app, raw, store, thread, faulty: Some(faulty) }
}

impl Fx {
    fn docs(&self) -> Arc<DocumentService> {
        self.app.docs.clone().expect("the workspace is unlocked")
    }

    fn doc_in(&mut self, title: &str, thread: &str) -> String {
        let docs = self.docs();
        self.app.rt.block_on(docs.create(new_user_document(title, thread, "text"))).expect("a document").id
    }

    /// An alert on a new document, with or without a previous version.
    fn alert(&mut self, title: &str, previous: Option<&str>) -> String {
        let thread = self.thread.clone();
        let id = self.doc_in(title, &thread);
        let docs = self.docs();
        self.app
            .rt
            .block_on(docs.raise_alert(IncomingAlert {
                id: id.clone(),
                device: FROM_DEVICE.into(),
                finding: FINDING.into(),
                previous_version: previous.map(str::to_string),
            }))
            .expect("the alert is raised");
        id
    }

    /// `n` alerts, every other one with a previous version.
    fn alerts(&mut self, n: usize) -> Vec<String> {
        (0..n).map(|i| self.alert(&format!("Watched note {i}"), (i % 2 == 0).then_some("commit:earlier"))).collect()
    }

    /// A thread named `name` holding documents titled `titles`, then deleted by another device: they
    /// wait for a decision. The thread's id and the documents'.
    fn deleted_thread(&mut self, name: &str, titles: &[&str]) -> (String, Vec<String>) {
        let t = self.app.rt.block_on(self.store.create_thread(Thread::new(name.into(), String::new()))).unwrap().id_string().unwrap();
        let ids: Vec<String> = titles.iter().map(|title| self.doc_in(title, &t)).collect();
        self.app.rt.block_on(self.store.soft_delete_thread(&t)).unwrap();
        (t, ids)
    }

    /// The Alerts window opened at `bounds`, after the alerts were read and `refused_from`'s changes
    /// said (as round two's fixture does).
    fn open(&mut self, bounds: Rect, refused_from: &[&str]) {
        self.app.load_workspace_now();
        self.app.refresh_alerts();
        frames(&mut self.app, 2);
        for d in refused_from {
            self.app.change_refused(d);
        }
        self.app.focus_or_toggle(WindowKind::Alerts);
        frames(&mut self.app, 2);
        let wi = self.window_index().expect("setup: the Alerts window is open");
        self.app.windows[wi].bounds = bounds;
        frames(&mut self.app, 3);
    }

    fn window_index(&self) -> Option<usize> {
        self.app.windows.iter().position(|w| matches!(w.content, WindowContent::Alerts(_)))
    }

    fn is_open(&self) -> bool {
        self.window_index().is_some()
    }

    fn panel(&self) -> &AlertsPanel {
        match &self.app.windows[self.window_index().expect("the Alerts window is open")].content {
            WindowContent::Alerts(ap) => ap,
            _ => unreachable!(),
        }
    }

    fn bounds(&self) -> Rect {
        self.app.windows[self.window_index().expect("the Alerts window is open")].bounds
    }

    fn body(&self) -> Rect {
        crate::panels::window_chrome(self.bounds()).2
    }

    fn has_alert(&self, id: &str) -> bool {
        let docs = self.docs();
        self.app.rt.block_on(docs.has_alert(id)).expect("the alert reads")
    }

    fn alerts_left(&self, ids: &[String]) -> Vec<String> {
        ids.iter().filter(|id| self.has_alert(id)).cloned().collect()
    }

    fn waiting(&self) -> Vec<String> {
        let docs = self.docs();
        self.app.rt.block_on(docs.orphans_of_deleted_threads()).expect("the waiting documents read").into_iter().map(|o| o.id).collect()
    }

    fn trashed(&self, id: &str) -> bool {
        let docs = self.docs();
        self.app.rt.block_on(docs.read(id)).map(|v| v.trashed_at.is_some()).unwrap_or(false)
    }

    /// The document windows open, by document id.
    fn open_docs(&self) -> Vec<String> {
        self.app
            .windows
            .iter()
            .filter_map(|w| match &w.content {
                WindowContent::Doc(d) => Some(d.doc_id.clone()),
                _ => None,
            })
            .collect()
    }

    /// The History windows open, by document id.
    fn histories(&self) -> Vec<String> {
        self.app
            .windows
            .iter()
            .filter_map(|w| match &w.content {
                WindowContent::History(h) => Some(h.doc_id.clone()),
                _ => None,
            })
            .collect()
    }

    /// Closes what an action opened over the Alerts window, leaving it on top.
    fn back_to_alerts(&mut self) {
        self.app.orphan_modal = None;
        self.app.new_thread_prompt = None;
        self.app.orphan_prompt_target = None;
        self.app.notice = None;
        while !matches!(self.app.windows.last().map(|w| &w.content), Some(WindowContent::Alerts(_)) | None) {
            self.app.windows.pop();
        }
        frames(&mut self.app, 2);
    }

    /// The row the keyboard acts on: an alert's document, or a waiting document (`orphan`).
    fn selected(&self) -> Option<(bool, String)> {
        let ap = self.panel();
        if let Some(l) = ap.orphans().selected_line() {
            return Some((true, l.id.clone()));
        }
        ap.selected_row().map(|r| (false, r.doc_id.clone()))
    }

    fn selected_alert(&self) -> Option<String> {
        self.panel().selected_row().map(|r| r.doc_id.clone())
    }

    fn notice_of(&self, doc: &str) -> String {
        self.panel().rows.iter().find(|r| r.doc_id == doc).unwrap_or_else(|| panic!("{doc} is listed")).notice()
    }

    fn click(&mut self, x: f64, y: f64) {
        self.app.cursor = (x, y);
        self.app.handle_click(x, y);
        frames(&mut self.app, 2);
    }

    fn key(&mut self, k: Key) {
        let text = match &k {
            Key::Character(c) => Some(c.to_string()),
            Key::Named(NamedKey::Enter) => Some("\r".to_string()),
            _ => None,
        };
        self.app.mods = ModifiersState::empty();
        self.app.key_pressed(&k, text.as_deref(), ModifiersState::empty());
        frames(&mut self.app, 1);
    }

    fn shift_key(&mut self, k: Key) {
        self.app.mods = ModifiersState::SHIFT;
        self.app.key_pressed(&k, None, ModifiersState::SHIFT);
        self.app.mods = ModifiersState::empty();
        frames(&mut self.app, 1);
    }

    fn down(&mut self) {
        self.key(Key::Named(NamedKey::ArrowDown));
    }

    fn up(&mut self) {
        self.key(Key::Named(NamedKey::ArrowUp));
    }

    fn ch(&mut self, c: &str) {
        self.key(Key::Character(c.into()));
    }

    fn wheel_down(&mut self) {
        let body = self.body();
        // Over the middle of the body (the taskbar, at the bottom of the screen, takes the wheel).
        self.app.cursor = ((body.x0 + body.x1) * 0.5, (body.y0 + body.y1) * 0.5);
        self.app.wheel_turned(0.0, -1.0);
        frames(&mut self.app, 1);
    }

    fn tree(&mut self) -> T {
        frames(&mut self.app, 1);
        let up = self.app.build_a11y_tree();
        T { nodes: up.nodes, focus: up.focus }
    }

    fn act(&mut self, id: NodeId, action: Action) {
        self.app.a11y_action(ActionRequest { action, target_tree: TreeId::ROOT, target_node: id, data: None });
        frames(&mut self.app, 2);
    }

    // ── where the last frame drew things, inside the window ─────────────────────────────────

    fn drawn(&self, text: &str) -> Vec<Rect> {
        let b = self.bounds();
        crate::a11y_bounds::drawn(text)
            .into_iter()
            .filter(|r| {
                let (cx, cy) = ((r.x0 + r.x1) * 0.5, (r.y0 + r.y1) * 0.5);
                // Not the status line, drawn at the bottom of the screen.
                cx >= b.x0 && cx <= b.x1 && cy >= b.y0 - 400.0 && cy <= b.y1 + 400.0 && r.y0 < H - crate::canvas::STATUS_H
            })
            .collect()
    }

    /// The keys line as the window draws it (`AlertsPanel::ensure_shaped`): the alerts' keys, the
    /// deleted threads' keys after them when documents wait, those alone when no alert is listed.
    fn keys_text(&self) -> String {
        let ap = self.panel();
        match (ap.rows.is_empty(), ap.orphans().count() == 0) {
            (_, true) => ALERTS_KEYS.to_string(),
            (true, false) => ORPHAN_KEYS.to_string(),
            (false, false) => format!("{ALERTS_KEYS} {ORPHAN_KEYS}"),
        }
    }

    /// AL1, AL6: the keys line is held at the top of the body, drawn once there.
    fn keys_line_held(&self) -> Result<Rect, String> {
        let body = self.body();
        let at = self.drawn(&self.keys_text());
        match at.as_slice() {
            [r] if r.y0 >= body.y0 - 0.5 && r.y0 < body.y0 + 30.0 => Ok(*r),
            _ => Err(format!("the keys line is drawn once, at the top of the body ({body:?}): drawn at {at:?}")),
        }
    }

    /// The texts drawn at a fixed place or above the alerts that must never cross a row: the
    /// sentences on refused changes and the keys line, where they are drawn at least partly inside
    /// the body.
    fn not_rows(&self) -> Vec<Rect> {
        let body = self.body();
        let mut out = self.drawn(&self.keys_text());
        for s in self.panel_refused() {
            out.extend(self.drawn(&s));
        }
        out.retain(|r| r.y1 > body.y0 && r.y0 < body.y1);
        out
    }

    fn panel_refused(&self) -> Vec<String> {
        self.app.refused_changes.clone()
    }

    /// Where the alert on `doc` was drawn: from 8 px above its pill to 10 px below its « Dismiss ».
    fn row_span(&self, doc: &str) -> Option<(f64, f64)> {
        let notice = self.notice_of(doc);
        let n = self.drawn(&notice).into_iter().min_by(|a, b| a.y0.total_cmp(&b.y0))?;
        let pill = self.drawn(PILL).into_iter().filter(|p| p.y0 <= n.y0 && n.y0 - p.y0 < 40.0).max_by(|a, b| a.y0.total_cmp(&b.y0))?;
        let dismiss = self
            .drawn(DISMISS)
            .into_iter()
            .filter(|d| d.y0 > n.y0 && d.y0 - n.y0 < ALERT_ROW_H)
            .min_by(|a, b| a.y0.total_cmp(&b.y0))?;
        Some((pill.y0 - 8.0, dismiss.y1 + 10.0))
    }

    /// Whether the alert on `doc` was drawn whole by the last frame (the reading in the header).
    fn drawn_whole(&self, doc: &str) -> Result<(), String> {
        let body = self.body();
        let Some((top, bottom)) = self.row_span(doc) else {
            return Err(format!("the alert on {doc} is not drawn"));
        };
        if top < body.y0 || bottom > body.y1 {
            return Err(format!("the alert on {doc} runs {top:.1}..{bottom:.1}, outside the body {:.1}..{:.1}", body.y0, body.y1));
        }
        // AL5: the list is the body less the keys line held above it.
        if let Some(k) = self.drawn(&self.keys_text()).into_iter().find(|k| k.y0 < body.y0 + 30.0 && k.y1 > body.y0) {
            if top < k.y1 {
                return Err(format!("the alert on {doc} ({top:.1}..{bottom:.1}) starts above the bottom of the keys line ({k:?})"));
            }
        }
        if let Some(r) = self.not_rows().into_iter().find(|r| r.y0 < bottom && r.y1 > top) {
            return Err(format!("the alert on {doc} ({top:.1}..{bottom:.1}) is drawn under a sentence or the keys line ({r:?})"));
        }
        Ok(())
    }

    /// The alerts drawn whole by the last frame.
    fn whole(&self) -> Vec<String> {
        self.panel().rows.iter().map(|r| r.doc_id.clone()).filter(|d| self.drawn_whole(d).is_ok()).collect()
    }

    /// One alert's drawn « Dismiss », with its row's notice drawn above it.
    fn drawn_dismiss_of(&self, doc: &str) -> Option<Rect> {
        let notice = self.notice_of(doc);
        let n = self.drawn(&notice).into_iter().min_by(|a, b| a.y0.total_cmp(&b.y0))?;
        self.drawn(DISMISS).into_iter().filter(|d| d.y0 > n.y0 && d.y0 - n.y0 < ALERT_ROW_H).min_by(|a, b| a.y0.total_cmp(&b.y0))
    }
}

fn middle(r: Rect) -> (f64, f64) {
    ((r.x0 + r.x1) * 0.5, (r.y0 + r.y1) * 0.5)
}

// ── the tree, as a screen reader receives it ─────────────────────────────────────────────────────

struct T {
    nodes: Vec<(NodeId, Node)>,
    focus: NodeId,
}

#[derive(Debug, Clone)]
struct Part {
    id: NodeId,
    role: Role,
    name: String,
    description: String,
    in_list: bool,
}

const CONTAINERS: [Role; 6] = [Role::List, Role::Group, Role::GenericContainer, Role::Pane, Role::Window, Role::Dialog];

impl T {
    fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.iter().find(|(i, _)| *i == id).map(|(_, n)| n)
    }

    fn said(&self, id: NodeId) -> String {
        crate::a11y_spoken::spoken_name(&self.nodes, id)
    }

    fn dump(&self) -> String {
        self.nodes
            .iter()
            .map(|(i, n)| format!("{:?} {:?} {:?} children {:?}", i, n.role(), self.said(*i), n.children()))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The Alerts window's node: not a label, said « Alerts », holding its parts.
    fn window(&self) -> NodeId {
        self.nodes
            .iter()
            .find(|(i, n)| n.role() != Role::Label && !n.children().is_empty() && self.said(*i) == WINDOW_NAME)
            .map(|(i, _)| *i)
            .unwrap_or_else(|| {
                panic!(
                    "AL1: the Alerts window is a node named « Alerts » holding its parts (today « Alerts » is a label \
                     and the window's lines follow it as labels). The tree:\n{}",
                    self.dump()
                )
            })
    }

    /// The window's parts, in tree order (the reading in the header).
    fn parts(&self) -> Vec<Part> {
        let root = self.window();
        let mut out = Vec::new();
        self.walk(root, false, None, &mut out);
        out
    }

    fn walk(&self, id: NodeId, in_list: bool, item: Option<(&str, &str)>, out: &mut Vec<Part>) {
        let Some(n) = self.node(id) else { return };
        for c in n.children() {
            let Some(cn) = self.node(*c) else { continue };
            let role = cn.role();
            let name = self.said(*c);
            let description = cn.description().unwrap_or_default().to_string();
            let own_label = role == Role::Label && item.is_some_and(|(iname, idesc)| name == iname || name == idesc);
            if !CONTAINERS.contains(&role) && !own_label {
                out.push(Part { id: *c, role, name: name.clone(), description: description.clone(), in_list });
            }
            let child_in_list = in_list || role == Role::List;
            if role == Role::ListItem {
                self.walk(*c, child_in_list, Some((&name, &description)), out);
            } else {
                self.walk(*c, child_in_list, item, out);
            }
        }
    }

    /// The list item named `name`.
    fn item(&self, name: &str) -> NodeId {
        let parts = self.parts();
        parts
            .iter()
            .find(|p| p.role == Role::ListItem && p.name == name)
            .map(|p| p.id)
            .unwrap_or_else(|| panic!("a list item named « {name} » in the Alerts window: {:#?}", parts))
    }

    /// The buttons that follow the part named `name` (an item, or a group's label), up to the next
    /// item or label.
    fn buttons_after(&self, name: &str) -> Vec<(NodeId, String)> {
        let parts = self.parts();
        let at = parts
            .iter()
            .position(|p| matches!(p.role, Role::ListItem | Role::Label) && p.name == name)
            .unwrap_or_else(|| panic!("« {name} » is a part of the Alerts window: {:#?}", parts));
        parts[at + 1..]
            .iter()
            .take_while(|p| p.role == Role::Button)
            .map(|p| (p.id, p.name.clone()))
            .collect()
    }

    fn button_after(&self, name: &str, label: &str) -> NodeId {
        self.buttons_after(name)
            .into_iter()
            .find(|(_, l)| l == label)
            .map(|(i, _)| i)
            .unwrap_or_else(|| panic!("AL1: « {label} » follows « {name} » as a button: {:?}", self.buttons_after(name)))
    }
}

/// What the window holds, one part each.
#[derive(Debug)]
enum Want {
    Label(String),
    LabelStarting(String),
    LabelHolding(String),
    /// A label that may be there or not (a single document's deleted thread name).
    MaybeLabel(String),
    Item(String, String),
    Button(String),
}

fn matches(want: &Want, p: &Part) -> bool {
    match want {
        Want::Label(s) | Want::MaybeLabel(s) => p.role == Role::Label && p.name == *s,
        Want::LabelStarting(s) => p.role == Role::Label && p.name.starts_with(s.as_str()),
        Want::LabelHolding(s) => p.role == Role::Label && p.name.contains(s.as_str()),
        Want::Item(n, d) => p.role == Role::ListItem && p.name == *n && p.description == *d,
        Want::Button(s) => p.role == Role::Button && p.name == *s,
    }
}

/// The window's parts are `wants`, in order, nothing more.
fn assert_parts(parts: &[Part], wants: &[Want]) {
    let shown = || parts.iter().map(|p| format!("{:?} {:?} / {:?}", p.role, p.name, p.description)).collect::<Vec<_>>().join("\n");
    let mut i = 0;
    for w in wants {
        if let Want::MaybeLabel(_) = w {
            if parts.get(i).is_some_and(|p| matches(w, p)) {
                i += 1;
            }
            continue;
        }
        let p = parts.get(i).unwrap_or_else(|| panic!("AL1: the window ends before {w:?}; its parts:\n{}", shown()));
        assert!(matches(w, p), "AL1: part {i} is {:?} « {} » / « {} », where {w:?} is drawn; the parts:\n{}", p.role, p.name, p.description, shown());
        i += 1;
    }
    assert_eq!(i, parts.len(), "AL1: nothing more is in the window than what it draws; the parts:\n{}", shown());
}

// ══════════════════════════════════════════════════════════════════════════════════════════════════
// AL1
// ══════════════════════════════════════════════════════════════════════════════════════════════════

/// The full window: three refused changes, three alerts (two with a previous version), a deleted
/// thread of two documents and one of a single document, two documents that could not be read.
struct Full {
    f: Fx,
    alerts: Vec<String>,
    drafts: (String, Vec<String>),
    notes: (String, Vec<String>),
}

fn full(tag: &str, bounds: Rect) -> Full {
    let mut f = fx(tag, 2);
    let alerts = f.alerts(3);
    let drafts = f.deleted_thread("Old drafts", &["Alpha draft", "Beta draft"]);
    let notes = f.deleted_thread("Notes", &["Mine"]);
    f.open(bounds, &REFUSED_FROM);
    {
        let ap = f.panel();
        assert_eq!(ap.rows.len(), 3, "setup: three alerts listed");
        assert_eq!(ap.rows.iter().filter(|r| r.previous_version.is_some()).count(), 2, "setup: two with a previous version");
        assert_eq!(ap.orphans().count(), 3, "setup: three documents wait");
        assert_eq!(ap.orphans().groups().len(), 2, "setup: two deleted threads");
        assert_eq!(ap.unreadable().len(), 2, "setup: two documents could not be read");
    }
    Full { f, alerts, drafts, notes }
}

/// A group's button as the tree names it (C-READ RD5): « Move all of “{name}” to a thread… », « All of
/// “{name}” in a new thread… », « Trash all of “{name}” », `shown` being the thread's name as shown.
fn group_button(a: OrphanAction, shown: &str) -> String {
    match a {
        OrphanAction::MoveTo => format!("Move all of \u{201c}{shown}\u{201d} to a thread\u{2026}"),
        OrphanAction::NewThread => format!("All of \u{201c}{shown}\u{201d} in a new thread\u{2026}"),
        OrphanAction::Trash => format!("Trash all of \u{201c}{shown}\u{201d}"),
    }
}

/// The deleted thread's name as its group's row, « All of “{name}” », shows it.
fn shown_in_row(row: &str) -> &str {
    row.strip_prefix("All of \u{201c}")
        .and_then(|r| r.strip_suffix('\u{201d}'))
        .unwrap_or_else(|| panic!("setup: the group's row is « All of “{{name}}” »: {row:?}"))
}

/// What the window draws, top to bottom, as the tree must hold it (AL1 at v2.0.231): the keys line,
/// held first; then the list: the sentences on refused changes, the alerts or the sentence in their
/// place, the deleted threads' section or its sentence, the documents that could not be read (their
/// heading, then their meaning and lines, or the sentence).
fn wants_of(f: &Fx) -> Vec<Want> {
    let ap = f.panel();
    let said = |s: &str| ap.could_not_check().contains(&s);
    let mut w: Vec<Want> = vec![Want::Label(f.keys_text())];
    w.extend(f.app.refused_changes.iter().map(|s| Want::Label(s.clone())));
    if said(COULD_NOT_CHECK_ALERTS) {
        w.push(Want::Label(COULD_NOT_CHECK_ALERTS.into()));
    }
    for r in &ap.rows {
        w.push(Want::Item(r.notice(), described(&r.finding)));
        w.push(Want::Button(OPEN.into()));
        if r.previous_version.is_some() {
            w.push(Want::Button(PREVIOUS.into()));
        }
        w.push(Want::Button(DISMISS.into()));
    }
    let o = ap.orphans();
    if said(COULD_NOT_CHECK_ORPHANS) {
        w.push(Want::Label(COULD_NOT_CHECK_ORPHANS.into()));
    } else if o.count() > 0 {
        w.push(Want::Label(ORPHANS_HEADING.into()));
        for g in o.groups() {
            let n = g.ids.len();
            if n > 1 {
                w.push(Want::Label(format!("{} ({n} documents)", g.label)));
                for a in ACTIONS {
                    // In the tree a group's button now carries its thread's name, as its row shows it (C-READ RD5).
                    w.push(Want::Button(group_button(a, shown_in_row(&g.label))));
                }
            } else {
                w.push(Want::MaybeLabel(g.label.clone()));
            }
            for id in &g.ids {
                let l = o.lines().iter().find(|l| &l.id == id).expect("a group's document is a line");
                w.push(Want::Item(l.notice(), l.origin()));
                for a in ACTIONS {
                    w.push(Want::Button(a.label().into()));
                }
            }
        }
    }
    if said(COULD_NOT_CHECK_UNREADABLE) {
        w.push(Want::LabelStarting(UNREADABLE_HEADING.into()));
        w.push(Want::Label(COULD_NOT_CHECK_UNREADABLE.into()));
    } else if !ap.unreadable().is_empty() {
        w.push(Want::LabelStarting(UNREADABLE_HEADING.into()));
        w.push(Want::Label(UNREADABLE_MEANING.into()));
        for l in ap.unreadable() {
            w.push(Want::LabelHolding(l.text()));
        }
    }
    w
}

/// AL1: the window in the tree as drawn, top to bottom: the keys line, held first; then each sentence
/// on a refused change a label of its own; each alert a list item named by its notice and described « Looks
/// suspicious. Found: {finding} », its buttons after it (« Open the previous version » only where
/// it has one); the deleted threads' section, a group's label and its three « all » buttons, each
/// document a list item described by its origin with its three buttons; the documents that could
/// not be read as today.
#[test]
fn alerts_window_is_in_the_tree_as_drawn_top_to_bottom() {
    let mut x = full("al1-full", LARGE);
    let t = x.f.tree();
    let parts = t.parts();
    assert_parts(&parts, &wants_of(&x.f));
    for p in parts.iter().filter(|p| p.role == Role::ListItem) {
        if x.f.panel().rows.iter().any(|r| r.notice() == p.name) {
            assert!(p.in_list, "AL1: the alerts are a list: « {} » is a list item inside a list", p.name);
        }
    }
    // The window's name.
    assert_eq!(t.said(t.window()), WINDOW_NAME);
    let _ = (&mut x.alerts, &x.drafts, &x.notes);
}

/// AL1: a sentence on a list that could not be read is a label of its own, in that list's place: the
/// alerts' after the sentences on refused changes, the deleted threads' after the alerts, the
/// unreadable documents' under their heading.
#[test]
fn alerts_window_sentence_on_a_list_that_could_not_be_read_sits_in_that_list_place() {
    // The alerts could not be read.
    {
        let mut f = faulty_fx("al1-could-not-alerts");
        f.alerts(2);
        f.open(LARGE, &REFUSED_FROM);
        f.faulty.as_ref().unwrap().fail_named(&[ALERTS_READ]);
        f.app.refresh_alerts();
        frames(&mut f.app, 3);
        assert_eq!(f.panel().could_not_check(), &[COULD_NOT_CHECK_ALERTS], "setup: the alerts, and only they, could not be read");
        let t = f.tree();
        assert_parts(&t.parts(), &wants_of(&f));
    }
    // The documents whose thread was deleted could not be read.
    {
        let mut f = faulty_fx("al1-could-not-orphans");
        f.alerts(2);
        f.deleted_thread("Notes", &["Mine"]);
        f.open(LARGE, &REFUSED_FROM);
        f.faulty.as_ref().unwrap().fail_named(&[ORPHANS_READ]);
        f.app.refresh_alerts();
        frames(&mut f.app, 3);
        assert_eq!(f.panel().could_not_check(), &[COULD_NOT_CHECK_ORPHANS], "setup: the deleted threads, and only they, could not be read");
        assert_eq!(f.panel().rows.len(), 2, "setup: the alerts still read");
        let t = f.tree();
        assert_parts(&t.parts(), &wants_of(&f));
    }
    // The documents that could not be read could not be listed.
    {
        let mut f = fx("al1-could-not-unreadable", 0);
        f.alerts(2);
        f.open(LARGE, &REFUSED_FROM);
        f.app
            .rt
            .block_on(f.raw.put_store_record_sealed(sovereign_docs::unlock_migration::RECORD_KEY, "bm90LWEtcmVhbC1jaXBoZXJ0ZXh0", "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"))
            .expect("corrupt the record at rest");
        f.app.refresh_alerts();
        frames(&mut f.app, 3);
        assert_eq!(f.panel().could_not_check(), &[COULD_NOT_CHECK_UNREADABLE], "setup: that list, and only it, could not be read");
        let t = f.tree();
        assert_parts(&t.parts(), &wants_of(&f));
    }
}

/// AL1: with nothing to show, the window holds one label, the sentence it draws, and draws no keys
/// line.
#[test]
fn alerts_window_with_nothing_to_show_holds_the_sentence_it_draws() {
    let mut f = fx("al1-empty", 0);
    f.open(WINDOW, &[]);
    assert!(!f.drawn(EMPTY).is_empty(), "setup: the empty window draws its sentence");
    assert!(f.drawn(ALERTS_KEYS).is_empty(), "AL1: the empty window draws no keys line");
    let t = f.tree();
    let parts = t.parts();
    assert_eq!(parts.len(), 1, "AL1: one label in the empty window: {parts:#?}");
    assert_eq!((parts[0].role, parts[0].name.as_str()), (Role::Label, EMPTY), "AL1: the sentence it draws");
}

/// AL1: with nothing but refused changes, the window holds their sentences, then its empty sentence,
/// and no keys line, on screen as in the tree; no row takes a key.
#[test]
fn alerts_window_with_only_refused_changes_holds_them_then_its_empty_sentence_and_no_keys_line() {
    let mut f = fx("al1-empty-refused", 0);
    f.open(WINDOW, &REFUSED_FROM);
    assert!(f.panel().rows.is_empty() && f.panel().orphans().count() == 0, "setup: nothing but refused changes");
    assert!(f.drawn(ALERTS_KEYS).is_empty(), "AL1: no keys line is drawn");
    let empty = f.drawn(EMPTY);
    assert_eq!(empty.len(), 1, "AL1: the empty sentence is drawn");
    for d in REFUSED_FROM {
        let r = f.drawn(&refused(d));
        assert_eq!(r.len(), 1, "AL1: the sentence on {d}'s change is drawn");
        assert!(r[0].y1 <= empty[0].y0 + 0.5, "AL1: the sentences on refused changes above the empty sentence");
    }
    let t = f.tree();
    let parts = t.parts();
    let mut wants: Vec<Want> = REFUSED_FROM.iter().map(|d| Want::Label(refused(d))).collect();
    wants.push(Want::Label(EMPTY.into()));
    assert_parts(&parts, &wants);
    let docs_before = f.open_docs().len();
    f.ch("d");
    f.key(Key::Named(NamedKey::Enter));
    assert!(f.is_open() && f.open_docs().len() == docs_before && f.histories().is_empty(), "AL1: no row takes a key");
}

// ══════════════════════════════════════════════════════════════════════════════════════════════════
// AL2
// ══════════════════════════════════════════════════════════════════════════════════════════════════

/// AL2: a screen reader's Click on an alert's button acts on that button's row, whichever row is
/// selected, as a click on it and its key do: « Dismiss » on the third alert dismisses the third
/// (and changes nothing in the document, AL8), « Open the document » on the second opens it, « Open
/// the previous version » opens that document's History.
#[test]
fn alerts_a_screen_reader_click_on_an_alert_button_acts_on_its_own_row() {
    let mut f = fx("al2-alerts", 0);
    let ids = f.alerts(5);
    f.open(LARGE, &REFUSED_FROM);
    let rows: Vec<(String, bool)> = f.panel().rows.iter().map(|r| (r.doc_id.clone(), r.previous_version.is_some())).collect();
    assert_eq!(f.selected_alert().as_deref(), Some(rows[0].0.as_str()), "setup: the first alert is selected");

    // « Dismiss » on the third.
    let third = rows[2].0.clone();
    let before = f.app.rt.block_on(f.docs().read(&third)).expect("the document reads");
    let t = f.tree();
    let b = t.button_after(&f.notice_of(&third), DISMISS);
    f.act(b, Action::Click);
    assert!(!f.has_alert(&third), "AL2: « Dismiss » on the third alert dismisses the third");
    assert_eq!(f.alerts_left(&ids).len(), 4, "AL2: and no other");
    let after = f.app.rt.block_on(f.docs().read(&third)).expect("the document reads");
    assert_eq!((before.title, before.modified_at), (after.title, after.modified_at), "AL8: a dismiss changes nothing in the document");

    // « Open the document » on the second, the first selected.
    f.app.refresh_alerts();
    frames(&mut f.app, 2);
    let second = rows[1].0.clone();
    assert_ne!(f.selected_alert().as_deref(), Some(second.as_str()), "setup: the second alert is not selected");
    let t = f.tree();
    let b = t.button_after(&f.notice_of(&second), OPEN);
    f.act(b, Action::Click);
    assert_eq!(f.open_docs(), vec![second.clone()], "AL2: « Open the document » on the second opens its document, and no other");
    f.back_to_alerts();

    // « Open the previous version » on a row that has one and is not selected.
    let (prev_doc, _) = rows.iter().skip(1).find(|(d, p)| *p && f.has_alert(d)).cloned().expect("setup: a row with a previous version, not the first");
    let selected = f.selected_alert();
    assert_ne!(selected.as_deref(), Some(prev_doc.as_str()), "setup: it is not selected");
    let t = f.tree();
    let b = t.button_after(&f.notice_of(&prev_doc), PREVIOUS);
    f.act(b, Action::Click);
    assert_eq!(f.histories(), vec![prev_doc.clone()], "AL2: « Open the previous version » opens that document's History, and no other");
    f.back_to_alerts();

    // The same function as the mouse and the key: a click on a drawn « Dismiss » and D on the
    // selected row each dismiss their own row, as the Click did.
    let left = f.alerts_left(&ids);
    let target = f.panel().rows.last().unwrap().doc_id.clone();
    let r = f.drawn_dismiss_of(&target).expect("setup: the last alert's « Dismiss » is drawn in the large window");
    let (x, y) = middle(r);
    f.click(x, y);
    assert!(!f.has_alert(&target), "AL2: a click on the drawn « Dismiss » dismisses its row");
    assert_eq!(f.alerts_left(&ids).len(), left.len() - 1, "AL2: one click, one alert");
    let sel = f.selected_alert().expect("an alert is selected");
    f.ch("d");
    assert!(!f.has_alert(&sel), "AL2: D dismisses the selected row");
    assert_eq!(f.alerts_left(&ids).len(), left.len() - 2, "AL2: one key, one alert");
}

/// AL2: a screen reader's Click on the deleted threads' buttons acts on its own document or group:
/// « Move to a thread… » asks where to for that document, « New thread… » asks the new thread's name
/// for it, « Trash » trashes it; the group's three do the same for all its documents.
#[test]
fn alerts_a_screen_reader_click_on_a_deleted_thread_button_acts_on_its_own_document_or_group() {
    let mut f = fx("al2-orphans", 0);
    f.alerts(1);
    let (drafts, dd) = f.deleted_thread("Old drafts", &["Alpha draft", "Beta draft"]);
    let (_notes, nd) = f.deleted_thread("Notes", &["Mine"]);
    f.open(LARGE, &[]);
    assert!(f.panel().orphans().selected_line().is_none(), "setup: an alert is selected, no document");
    let line_name = |f: &Fx, id: &str| f.panel().orphans().lines().iter().find(|l| l.id == id).expect("a line").notice();
    let group_name = |f: &Fx| {
        let g = f.panel().orphans().groups().into_iter().find(|g| g.thread_id == drafts).expect("the group");
        format!("{} ({} documents)", g.label, g.ids.len())
    };

    // One document's « Move to a thread… » and « New thread… »: the second document of the group.
    let beta = dd[1].clone();
    let t = f.tree();
    f.act(t.button_after(&line_name(&f, &beta), OrphanAction::MoveTo.label()), Action::Click);
    assert_eq!(
        f.app.orphan_modal.as_ref().map(|m| m.target.clone()),
        Some(OrphanTarget::One(beta.clone())),
        "AL2: « Move to a thread… » asks where to move that document"
    );
    f.back_to_alerts();
    let t = f.tree();
    f.act(t.button_after(&line_name(&f, &beta), OrphanAction::NewThread.label()), Action::Click);
    assert!(f.app.new_thread_prompt.is_some(), "AL2: « New thread… » asks the new thread's name");
    assert_eq!(f.app.orphan_prompt_target, Some(OrphanTarget::One(beta.clone())), "AL2: for that document");
    f.back_to_alerts();

    // The group's « Move all to a thread… » and « All in a new thread… ».
    let t = f.tree();
    // In the tree a group's button now carries its thread's name (C-READ RD5).
    f.act(t.button_after(&group_name(&f), &group_button(OrphanAction::MoveTo, "Old drafts")), Action::Click);
    assert_eq!(
        f.app.orphan_modal.as_ref().map(|m| m.target.clone()),
        Some(OrphanTarget::Group(drafts.clone())),
        "AL2: « Move all to a thread… » asks where to move the whole group"
    );
    f.back_to_alerts();
    let t = f.tree();
    // In the tree a group's button now carries its thread's name (C-READ RD5).
    f.act(t.button_after(&group_name(&f), &group_button(OrphanAction::NewThread, "Old drafts")), Action::Click);
    assert_eq!(f.app.orphan_prompt_target, Some(OrphanTarget::Group(drafts.clone())), "AL2: « All in a new thread… » for the group");
    f.back_to_alerts();

    // « Trash » on the single document of « Notes »: that one only.
    let mine = nd[0].clone();
    let t = f.tree();
    f.act(t.button_after(&line_name(&f, &mine), OrphanAction::Trash.label()), Action::Click);
    assert!(f.trashed(&mine), "AL2: « Trash » trashes its own document");
    assert!(!f.waiting().contains(&mine), "AL2: it no longer waits");
    for id in &dd {
        assert!(f.waiting().contains(id) && !f.trashed(id), "AL2: the group's documents are untouched ({id})");
    }
    f.back_to_alerts();

    // « Trash all » on the group.
    let t = f.tree();
    // In the tree a group's button now carries its thread's name (C-READ RD5).
    f.act(t.button_after(&group_name(&f), &group_button(OrphanAction::Trash, "Old drafts")), Action::Click);
    for id in &dd {
        assert!(f.trashed(id), "AL2: « Trash all » trashes each document of the group ({id})");
    }
    assert!(f.waiting().is_empty(), "AL2: nothing waits any more");
}

/// AL2: a screen reader's Focus on an alert or a document selects it, as Up and Down do, and brings
/// it into view; Focus on a button selects its row.
#[test]
fn alerts_a_screen_reader_focus_selects_the_row_and_brings_it_into_view() {
    let mut f = fx("al2-focus", 0);
    f.alerts(8);
    let (_t, dd) = f.deleted_thread("Old drafts", &["Alpha draft", "Beta draft"]);
    f.open(WINDOW, &REFUSED_FROM);
    let rows: Vec<String> = f.panel().rows.iter().map(|r| r.doc_id.clone()).collect();
    let last = rows.last().unwrap().clone();
    assert!(f.drawn_whole(&last).is_err(), "setup: the last alert is not in view at the opening");

    // Focus on the last alert's item.
    let t = f.tree();
    f.act(t.item(&f.notice_of(&last)), Action::Focus);
    assert_eq!(f.selected(), Some((false, last.clone())), "AL2: a Focus on an alert selects it");
    if let Err(e) = f.drawn_whole(&last) {
        panic!("AL2: a Focus brings the alert into view: {e}");
    }

    // Focus on the third alert's « Dismiss »: its row selected, nothing dismissed.
    let third = rows[2].clone();
    let t = f.tree();
    f.act(t.button_after(&f.notice_of(&third), DISMISS), Action::Focus);
    assert_eq!(f.selected(), Some((false, third.clone())), "AL2: a Focus on a button selects its row");
    assert!(f.has_alert(&third), "AL2: a Focus presses nothing");

    // Focus on a document of the section, then on another document's button.
    let line_name = |f: &Fx, id: &str| f.panel().orphans().lines().iter().find(|l| l.id == id).expect("a line").notice();
    let t = f.tree();
    f.act(t.item(&line_name(&f, &dd[1])), Action::Focus);
    assert_eq!(f.selected(), Some((true, dd[1].clone())), "AL2: a Focus on a document selects it");
    let t = f.tree();
    f.act(t.button_after(&line_name(&f, &dd[0]), OrphanAction::Trash.label()), Action::Focus);
    assert_eq!(f.selected(), Some((true, dd[0].clone())), "AL2: a Focus on a document's button selects its document");
    assert!(f.waiting().contains(&dd[0]), "AL2: a Focus presses nothing");
}

// ══════════════════════════════════════════════════════════════════════════════════════════════════
// AL3
// ══════════════════════════════════════════════════════════════════════════════════════════════════

/// AL3: the selected row holds the tree's focus, an alert's item or a document's, and moves with Up
/// and Down.
#[test]
fn alerts_the_tree_focus_is_on_the_selected_row_and_follows_up_and_down() {
    let mut f = fx("al3-focus", 0);
    f.alerts(3);
    f.deleted_thread("Old drafts", &["Alpha draft", "Beta draft"]);
    f.open(WINDOW, &REFUSED_FROM);
    let expect_focus = |f: &mut Fx, step: &str| {
        let (orphan, id) = f.selected().expect("a row is selected");
        let name = if orphan {
            f.panel().orphans().lines().iter().find(|l| l.id == id).unwrap().notice()
        } else {
            f.notice_of(&id)
        };
        let t = f.tree();
        let item = t.item(&name);
        assert_eq!(t.focus, item, "AL3 ({step}): the tree's focus is the selected row's item « {name} », not « {} »", t.said(t.focus));
    };
    expect_focus(&mut f, "at the opening");
    for i in 0..4 {
        f.down();
        expect_focus(&mut f, &format!("after Down {}", i + 1));
    }
    assert!(f.selected().is_some_and(|(o, _)| o), "setup: Down reached the section's documents");
    for i in 0..4 {
        f.up();
        expect_focus(&mut f, &format!("after Up {}", i + 1));
    }
}

/// AL3, AL4 (the decision owner, 2026-12-01): Up from the first document of the deleted threads'
/// section selects the last alert, the one just above it, and the tree's focus is on its item; Up
/// again, the alert before it. With no alert above the section, Up from its first document stays on
/// it.
#[test]
fn alerts_up_from_the_first_deleted_thread_document_selects_the_last_alert() {
    let mut f = fx("al3-up-from-section", 0);
    f.alerts(4);
    f.deleted_thread("Old drafts", &["Alpha draft", "Beta draft"]);
    f.open(LARGE, &[]);
    let rows: Vec<String> = f.panel().rows.iter().map(|r| r.doc_id.clone()).collect();
    let first_doc = {
        let o = f.panel().orphans();
        o.rows()
            .into_iter()
            .find_map(|r| if let crate::orphans::SectionRow::Line(i) = r { Some(o.lines()[i].id.clone()) } else { None })
            .expect("setup: the section lists a document")
    };
    for _ in 0..rows.len() + 1 {
        if f.selected().is_some_and(|(o, _)| o) {
            break;
        }
        f.down();
    }
    assert_eq!(f.selected(), Some((true, first_doc.clone())), "setup: Down reached the section's first document");

    let n = rows.len();
    f.up();
    assert_eq!(f.selected(), Some((false, rows[n - 1].clone())), "Up from the section's first document selects the last alert");
    let t = f.tree();
    let item = t.item(&f.notice_of(&rows[n - 1]));
    assert_eq!(t.focus, item, "AL3: the tree's focus is on the last alert's item, not « {} »", t.said(t.focus));
    f.up();
    assert_eq!(f.selected(), Some((false, rows[n - 2].clone())), "Up again selects the alert before it");
    let t = f.tree();
    let item = t.item(&f.notice_of(&rows[n - 2]));
    assert_eq!(t.focus, item, "AL3: the tree's focus follows, not « {} »", t.said(t.focus));
    drop(f);

    // The control: no alert above the section.
    let mut f = fx("al3-up-from-section-alone", 0);
    f.deleted_thread("Old drafts", &["Alpha draft", "Beta draft"]);
    f.open(LARGE, &[]);
    let first_doc = {
        let o = f.panel().orphans();
        o.rows()
            .into_iter()
            .find_map(|r| if let crate::orphans::SectionRow::Line(i) = r { Some(o.lines()[i].id.clone()) } else { None })
            .expect("setup: the section lists a document")
    };
    if !f.selected().is_some_and(|(o, _)| o) {
        f.down();
    }
    assert_eq!(f.selected(), Some((true, first_doc.clone())), "setup: the section's first document is selected");
    f.up();
    assert_eq!(f.selected(), Some((true, first_doc)), "with no alert above the section, Up from its first document stays on it");
}

// ══════════════════════════════════════════════════════════════════════════════════════════════════
// AL4
// ══════════════════════════════════════════════════════════════════════════════════════════════════

/// AL4: the keys stay what they are, each doing what a click on the row's button does: Enter and O
/// open, V opens the previous version, D and Delete dismiss; on a document, M, N and T, with Shift
/// the whole deleted thread; Escape and A close.
#[test]
fn alerts_the_keys_do_what_the_row_buttons_do() {
    let mut f = fx("al4-keys", 0);
    let ids = f.alerts(4);
    let (drafts, dd) = f.deleted_thread("Old drafts", &["Alpha draft", "Beta draft"]);
    f.open(LARGE, &[]);
    let rows: Vec<(String, bool)> = f.panel().rows.iter().map(|r| (r.doc_id.clone(), r.previous_version.is_some())).collect();

    for (k, name) in [(Key::Named(NamedKey::Enter), "Enter"), (Key::Character("o".into()), "O")] {
        let sel = f.selected_alert().unwrap();
        f.key(k);
        assert_eq!(f.open_docs(), vec![sel.clone()], "AL4: {name} opens the selected alert's document");
        f.back_to_alerts();
    }
    // V on a row with a previous version.
    for _ in 0..rows.len() {
        if f.selected_alert().is_some_and(|s| rows.iter().any(|(d, p)| *d == s && *p)) {
            break;
        }
        f.down();
    }
    let sel = f.selected_alert().unwrap();
    f.ch("v");
    assert_eq!(f.histories(), vec![sel.clone()], "AL4: V opens the selected alert's previous version");
    f.back_to_alerts();
    // D and Delete.
    let sel = f.selected_alert().unwrap();
    f.ch("d");
    assert!(!f.has_alert(&sel), "AL4: D dismisses the selected alert");
    let sel = f.selected_alert().unwrap();
    f.key(Key::Named(NamedKey::Delete));
    assert!(!f.has_alert(&sel), "AL4: Delete dismisses the selected alert");
    assert_eq!(f.alerts_left(&ids).len(), 2, "AL4: one key, one alert");

    // On a document: M and N ask, T trashes it; Shift+M asks for the whole thread.
    for _ in 0..8 {
        if f.selected().is_some_and(|(o, _)| o) {
            break;
        }
        f.down();
    }
    let (orphan, doc) = f.selected().unwrap();
    assert!(orphan, "setup: Down reached the section's documents");
    f.ch("m");
    assert_eq!(f.app.orphan_modal.as_ref().map(|m| m.target.clone()), Some(OrphanTarget::One(doc.clone())), "AL4: M asks where to move it");
    f.back_to_alerts();
    f.ch("n");
    assert_eq!(f.app.orphan_prompt_target, Some(OrphanTarget::One(doc.clone())), "AL4: N asks a new thread for it");
    f.back_to_alerts();
    f.shift_key(Key::Character("M".into()));
    assert_eq!(f.app.orphan_modal.as_ref().map(|m| m.target.clone()), Some(OrphanTarget::Group(drafts.clone())), "AL4: Shift+M asks for the whole deleted thread");
    f.back_to_alerts();
    f.ch("t");
    assert!(f.trashed(&doc), "AL4: T trashes it");
    assert!(dd.iter().any(|d| d != &doc && !f.trashed(d)), "AL4: and only it");
    f.back_to_alerts();

    f.key(Key::Named(NamedKey::Escape));
    assert!(!f.is_open(), "AL4: Escape closes the window");
    f.app.focus_or_toggle(WindowKind::Alerts);
    frames(&mut f.app, 2);
    assert!(f.is_open(), "setup: the window opens again");
    f.ch("a");
    assert!(!f.is_open(), "AL4: A closes the window");
}

/// AL4: no Tab stop between the buttons (as written at v2.0.229, kept by its decision maker on
/// 2026-12-01): Tab and Shift+Tab leave the selection and the tree's focus where they are, and
/// nothing behind the window moves, a document window open behind it included. This is the point of
/// AL4 its decision maker may reverse; it is held here alone.
#[test]
fn alerts_tab_and_shift_tab_move_nothing_no_tab_stop_between_the_buttons() {
    let mut f = fx("al4-tab", 0);
    let behind = {
        let t = f.thread.clone();
        f.doc_in("Behind the window", &t)
    };
    f.alerts(3);
    f.app.load_workspace_now();
    let ci = f.app.cards.iter().position(|c| c.id == behind).expect("setup: its card");
    f.app.open_doc_window(ci);
    frames(&mut f.app, 2);
    f.open(WINDOW, &[]);
    f.down();
    let doc_before = f.app.rt.block_on(f.docs().read(&behind)).expect("reads");
    let windows = |f: &Fx| {
        f.app
            .windows
            .iter()
            .map(|w| match &w.content {
                WindowContent::Doc(d) => format!("doc {} {:?}", d.doc_id, w.bounds),
                WindowContent::Alerts(_) => format!("alerts {:?}", w.bounds),
                _ => format!("other {:?}", w.bounds),
            })
            .collect::<Vec<_>>()
    };
    let before = (f.selected(), f.panel().scroll, windows(&f));
    let focus_before = {
        let t = f.tree();
        (t.focus, t.said(t.focus))
    };
    for (shift, name) in [(false, "Tab"), (true, "Shift+Tab"), (false, "Tab"), (false, "Tab"), (true, "Shift+Tab")] {
        if shift {
            f.shift_key(Key::Named(NamedKey::Tab));
        } else {
            f.key(Key::Named(NamedKey::Tab));
        }
        assert_eq!((f.selected(), f.panel().scroll, windows(&f)), before, "AL4: {name} moves neither the selection nor any window");
        let t = f.tree();
        assert_eq!((t.focus, t.said(t.focus)), focus_before, "AL4: {name} leaves the tree's focus where it is");
    }
    let doc_after = f.app.rt.block_on(f.docs().read(&behind)).expect("reads");
    assert_eq!((doc_before.title, doc_before.modified_at), (doc_after.title, doc_after.modified_at), "AL4: the document behind is untouched");
    // The focus held through all this is the selected row's item (AL3), not a button.
    let t = f.tree();
    assert_eq!(t.node(t.focus).map(|n| n.role()), Some(Role::ListItem), "AL4: no button holds the focus: {}", t.said(t.focus));
}

// ══════════════════════════════════════════════════════════════════════════════════════════════════
// AL5, AL6
// ══════════════════════════════════════════════════════════════════════════════════════════════════

/// AL5: with three sentences of two lines, Down to the last alert leaves it and its outline wholly
/// inside the drawn list at every step; the same height for the drawing, the click and the keys (a
/// click on its drawn « Dismiss » and D both act on it).
#[test]
fn alerts_down_to_the_last_alert_leaves_it_drawn_whole_inside_the_list() {
    let mut f = fx("al5-down", 0);
    let ids = f.alerts(6);
    f.open(WINDOW, &REFUSED_FROM);
    let two_lines = REFUSED_FROM.iter().all(|d| f.drawn(&refused(d)).first().is_some_and(|r| r.height() > 25.0));
    assert!(two_lines, "setup: each sentence is drawn on two lines or more");
    let n = f.panel().rows.len();
    for step in 1..n {
        f.down();
        let sel = f.selected_alert().expect("an alert is selected");
        if let Err(e) = f.drawn_whole(&sel) {
            panic!("AL5: after Down {step}, the selected alert is drawn whole: {e}");
        }
    }
    let last = f.panel().rows.last().unwrap().doc_id.clone();
    assert_eq!(f.selected_alert().as_deref(), Some(last.as_str()), "setup: Down reached the last alert");
    let (x, y) = middle(f.drawn_dismiss_of(&last).expect("its « Dismiss » is drawn"));
    let before_click = f.alerts_left(&ids);
    f.click(x, y);
    assert!(!f.has_alert(&last), "AL5: a click on the drawn « Dismiss » of the row the keys chose dismisses it");
    assert_eq!(f.alerts_left(&ids).len(), before_click.len() - 1);
    let sel = f.selected_alert().expect("an alert is selected");
    if let Err(e) = f.drawn_whole(&sel) {
        panic!("AL5: after the dismiss, the selected alert is drawn whole: {e}");
    }
    f.ch("d");
    assert!(!f.has_alert(&sel), "AL5: D dismisses the row drawn whole and chosen");
    assert_eq!(f.alerts_left(&ids).len(), before_click.len() - 2);
}

/// AL6: with sentences on refused changes taller than the window's body, the keys and the wheel
/// still reach each alert, drawn whole; the sentences are no longer held at the top of the body.
#[test]
fn alerts_sentences_taller_than_the_window_leave_every_alert_in_reach_of_the_keys_and_the_wheel() {
    let mut f = fx("al6-tall", 0);
    f.alerts(4);
    f.open(SMALL, &MANY_REFUSED);
    let body = f.body();
    let keys = f.keys_line_held().unwrap_or_else(|e| panic!("AL6: at the opening, {e}"));
    let first = f.drawn(&refused(MANY_REFUSED[0])).into_iter().next().expect("setup: the first sentence is drawn");
    assert!(
        first.y0 >= keys.y1 - 0.5 && first.y0 < keys.y1 + 30.0,
        "AL6: the window opens on its first sentence, under the keys line ({keys:?}): {first:?}"
    );
    let notices_in_body = f.panel().rows.iter().filter(|r| f.drawn(&r.notice()).iter().any(|n| n.y0 < body.y1 && n.y1 > body.y0)).count();
    assert_eq!(notices_in_body, 0, "setup: at the opening, the sentences fill the body; no alert is drawn in it");
    let rows: Vec<String> = f.panel().rows.iter().map(|r| r.doc_id.clone()).collect();

    // The keys: Down to the last, Up to the first, each drawn whole.
    for step in 1..rows.len() {
        f.down();
        let sel = f.selected_alert().unwrap();
        if let Err(e) = f.drawn_whole(&sel) {
            panic!("AL6: after Down {step}, the keys reach the alert, drawn whole: {e}");
        }
        if let Err(e) = f.keys_line_held() {
            panic!("AL6: after Down {step}, the keys line stays in view: {e}");
        }
    }
    for step in 1..rows.len() {
        f.up();
        let sel = f.selected_alert().unwrap();
        if let Err(e) = f.drawn_whole(&sel) {
            panic!("AL6: after Up {step}, the keys reach the alert, drawn whole: {e}");
        }
        if let Err(e) = f.keys_line_held() {
            panic!("AL6: after Up {step}, the keys line stays in view: {e}");
        }
    }
    assert_eq!(f.selected_alert().as_deref(), Some(rows[0].as_str()), "AL6: Up reaches the first alert");

    // The wheel: from the top, down to the end, each alert drawn whole at some point.
    f.app.focus_or_toggle(WindowKind::Alerts);
    frames(&mut f.app, 1);
    f.open(SMALL, &[]);
    let mut seen: Vec<String> = Vec::new();
    for turn in 0..80 {
        for d in f.whole() {
            if !seen.contains(&d) {
                seen.push(d);
            }
        }
        if let Err(e) = f.keys_line_held() {
            panic!("AL6: after {turn} turns of the wheel, the keys line stays in view: {e}");
        }
        f.wheel_down();
    }
    for d in f.whole() {
        if !seen.contains(&d) {
            seen.push(d);
        }
    }
    let missed: Vec<&String> = rows.iter().filter(|d| !seen.contains(d)).collect();
    assert!(missed.is_empty(), "AL6: the wheel reaches every alert, drawn whole; never reached: {missed:?}");
}

/// AL6: a key acts only on a row drawn whole when it is taken: in a window opened with sentences that
/// fill its body, and in a window too small for one row, the keys that act on a row do nothing.
#[test]
fn alerts_no_key_acts_on_a_row_not_drawn_whole() {
    let mut f = fx("al6-no-key", 0);
    let ids = f.alerts(3);

    // Sentences filling the body: the selected alert is not drawn at the opening.
    f.open(SMALL, &MANY_REFUSED);
    let sel = f.selected_alert().expect("an alert is selected");
    assert!(f.drawn_whole(&sel).is_err(), "setup: at the opening the selected alert is not drawn whole");
    for (k, name) in [(Key::Character("d".into()), "D"), (Key::Named(NamedKey::Delete), "Delete")] {
        f.key(k);
        assert_eq!(f.alerts_left(&ids).len(), 3, "AL6: {name} dismisses nothing while the selected alert is not drawn whole");
    }
    for (k, name) in [(Key::Named(NamedKey::Enter), "Enter"), (Key::Character("o".into()), "O"), (Key::Character("v".into()), "V")] {
        f.key(k);
        assert!(f.open_docs().is_empty() && f.histories().is_empty(), "AL6: {name} opens nothing while the selected alert is not drawn whole");
        f.back_to_alerts();
    }

    // A window too small for one row, with no sentence in it.
    drop(f);
    let mut f = fx("al6-no-key-tiny", 0);
    let ids = f.alerts(3);
    f.open(TINY, &[]);
    assert!(f.whole().is_empty(), "setup: the window is too small to draw one alert whole");
    for _ in 0..2 {
        f.down();
        assert!(f.whole().is_empty(), "setup: still no alert drawn whole");
        for (k, name) in [(Key::Character("d".into()), "D"), (Key::Named(NamedKey::Delete), "Delete")] {
            f.key(k);
            assert_eq!(f.alerts_left(&ids).len(), 3, "AL6: {name} dismisses nothing in a window too small for one row");
        }
        for (k, name) in [(Key::Named(NamedKey::Enter), "Enter"), (Key::Character("o".into()), "O"), (Key::Character("v".into()), "V")] {
            f.key(k);
            assert!(f.open_docs().is_empty() && f.histories().is_empty(), "AL6: {name} opens nothing in a window too small for one row");
            f.back_to_alerts();
        }
    }
}

/// AL6, as its decision maker precised it (2026-12-01): the window opens on its first lines, so the
/// sentences on refused changes are what she sees first: its scroll at the top, the first sentence
/// drawn at the top of the body. Also after she scrolled, closed it and opens it again.
#[test]
fn alerts_the_window_opens_on_its_first_lines() {
    let mut f = fx("al6-opens", 0);
    f.alerts(8);
    f.open(WINDOW, &REFUSED_FROM);
    let check = |f: &Fx, when: &str| {
        assert_eq!(f.panel().scroll, 0.0, "AL6: the window opens with its scroll at the top ({when})");
        let keys = f.keys_line_held().unwrap_or_else(|e| panic!("AL6 ({when}): {e}"));
        let first = f.drawn(&refused(REFUSED_FROM[0])).into_iter().next().unwrap_or_else(|| panic!("AL6: the first sentence is drawn ({when})"));
        assert!(
            first.y0 >= keys.y1 - 0.5 && first.y0 < keys.y1 + 30.0,
            "AL6: the first sentence is the first line of the list, right under the keys line ({when}): {first:?}, keys line {keys:?}"
        );
    };
    check(&f, "first opening");
    for _ in 0..6 {
        f.down();
    }
    for _ in 0..5 {
        f.wheel_down();
    }
    assert!(f.panel().scroll > 0.0, "setup: the list was scrolled");
    f.ch("a");
    assert!(!f.is_open(), "setup: closed");
    f.app.focus_or_toggle(WindowKind::Alerts);
    frames(&mut f.app, 2);
    let wi = f.window_index().expect("setup: open again");
    f.app.windows[wi].bounds = WINDOW;
    frames(&mut f.app, 3);
    check(&f, "opened again");
}

// ══════════════════════════════════════════════════════════════════════════════════════════════════
// AL7
// ══════════════════════════════════════════════════════════════════════════════════════════════════

/// AL7: a refresh while the window is open (a new alert, a refused change, a dismiss elsewhere)
/// keeps the selected row and the scroll; when the selected alert is gone, the one now in its place
/// is selected.
#[test]
fn alerts_a_refresh_keeps_the_selected_row_and_the_scroll() {
    let mut f = fx("al7-refresh", 0);
    let ids = f.alerts(10);
    f.open(WINDOW, &REFUSED_FROM);
    for _ in 0..4 {
        f.down();
    }
    let sel = f.selected_alert().unwrap();
    let scroll = f.panel().scroll;
    assert!(scroll > 0.0, "setup: the list is scrolled ({scroll})");

    // A new alert.
    f.alert("Arrived later", None);
    f.app.refresh_alerts();
    frames(&mut f.app, 2);
    assert_eq!(f.selected_alert().as_deref(), Some(sel.as_str()), "AL7: a new alert keeps the selected row");
    assert_eq!(f.panel().scroll, scroll, "AL7: a new alert keeps the scroll");

    // A refused change said.
    f.app.change_refused("Her watch with the green strap");
    frames(&mut f.app, 2);
    assert_eq!(f.selected_alert().as_deref(), Some(sel.as_str()), "AL7: a refused change keeps the selected row");
    assert_eq!(f.panel().scroll, scroll, "AL7: a refused change keeps the scroll");

    // Another alert dismissed elsewhere (the last one, far from her place).
    let other = f.panel().rows.last().unwrap().doc_id.clone();
    assert_ne!(other, sel);
    f.app.rt.block_on(f.docs().dismiss_alert(&other)).unwrap();
    f.app.refresh_alerts();
    frames(&mut f.app, 2);
    assert_eq!(f.selected_alert().as_deref(), Some(sel.as_str()), "AL7: a dismiss elsewhere keeps the selected row");
    assert_eq!(f.panel().scroll, scroll, "AL7: a dismiss elsewhere keeps the scroll");

    // The selected alert itself dismissed elsewhere: the one now in its place.
    let at = f.panel().rows.iter().position(|r| r.doc_id == sel).unwrap();
    let next = f.panel().rows[at + 1].doc_id.clone();
    f.app.rt.block_on(f.docs().dismiss_alert(&sel)).unwrap();
    f.app.refresh_alerts();
    frames(&mut f.app, 2);
    assert_eq!(f.selected_alert().as_deref(), Some(next.as_str()), "AL7: the selected alert gone, the one now in its place is selected");
    assert_eq!(f.panel().scroll, scroll, "AL7: and the scroll is kept");
    let _ = ids;
}

/// AL7: a click taken between a refresh and the next frame acts on the row drawn under the pointer,
/// and a key taken then acts on the row selected as last drawn.
#[test]
fn alerts_a_click_between_a_refresh_and_the_next_frame_acts_on_the_row_drawn_under_the_pointer() {
    let mut f = fx("al7-click", 0);
    let ids = f.alerts(6);
    f.open(WINDOW, &REFUSED_FROM);
    let target = f.panel().rows[1].doc_id.clone();
    let r = f.drawn_dismiss_of(&target).expect("setup: the second alert's « Dismiss » is drawn");
    let (x, y) = middle(r);
    // A refused change said, read again, and no frame before the click.
    f.app.change_refused("Her watch with the green strap");
    f.app.cursor = (x, y);
    f.app.handle_click(x, y);
    frames(&mut f.app, 2);
    assert!(!f.has_alert(&target), "AL7: the click dismisses the alert drawn under the pointer ({target})");
    assert_eq!(f.alerts_left(&ids).len(), 5, "AL7: and no other: {:?}", f.alerts_left(&ids));

    // A key between a refresh and the next frame: on the row selected as last drawn.
    f.click_notice_of(1);
    let sel = f.selected_alert().unwrap();
    assert!(f.drawn_whole(&sel).is_ok(), "setup: the selected alert is drawn whole");
    f.app.change_refused("The spare laptop in the cupboard");
    f.app.key_pressed(&Key::Character("d".into()), Some("d"), ModifiersState::empty());
    frames(&mut f.app, 2);
    assert!(!f.has_alert(&sel), "AL7: D taken before the next frame dismisses the row selected as last drawn");
    assert_eq!(f.alerts_left(&ids).len(), 4, "AL7: and no other");
}

impl Fx {
    /// A click on the notice of the alert listed `k`-th, as drawn.
    fn click_notice_of(&mut self, k: usize) {
        let doc = self.panel().rows[k].doc_id.clone();
        let n = self.drawn(&self.notice_of(&doc)).into_iter().next().expect("setup: the notice is drawn");
        let (x, y) = middle(n);
        self.click(x, y);
        assert_eq!(self.selected_alert().as_deref(), Some(doc.as_str()), "setup: the click chose that alert");
    }
}

// ══════════════════════════════════════════════════════════════════════════════════════════════════
// AL8
// ══════════════════════════════════════════════════════════════════════════════════════════════════

/// AL8: the texts drawn are the same, and the window's parts keep their order on screen but for the
/// one change v2.0.231 names: the keys line, then the sentences on refused changes, the alerts, the
/// deleted threads' section, the documents that could not be read.
#[test]
fn alerts_the_texts_drawn_and_their_order_on_screen_are_unchanged() {
    let mut x = full("al8-texts", LARGE);
    let f = &mut x.f;
    let rows: Vec<(String, String, bool)> = f.panel().rows.iter().map(|r| (r.notice(), r.finding.clone(), r.previous_version.is_some())).collect();
    let low = |rs: Vec<Rect>| rs.into_iter().map(|r| r.y0).fold(f64::INFINITY, f64::min);
    let high = |rs: Vec<Rect>| rs.into_iter().map(|r| r.y1).fold(f64::NEG_INFINITY, f64::max);

    // At the top.
    for d in REFUSED_FROM {
        assert_eq!(f.drawn(&refused(d)).len(), 1, "AL8: the sentence on {d}'s change is drawn once");
    }
    let keys = f.drawn(&f.keys_text());
    assert_eq!(keys.len(), 1, "AL8: the keys line is drawn as it was");
    for (notice, finding, _) in &rows {
        assert_eq!(f.drawn(notice).len(), 1, "AL8: the notice « {notice} » is drawn");
        assert!(!f.drawn(&format!("Found: {finding}")).is_empty(), "AL8: « Found: {finding} » is drawn");
    }
    assert_eq!(f.drawn(OPEN).len(), rows.len(), "AL8: « Open the document » on each alert");
    assert_eq!(f.drawn(PREVIOUS).len(), rows.iter().filter(|r| r.2).count(), "AL8: « Open the previous version » where there is one");
    assert_eq!(f.drawn(DISMISS).len(), rows.len(), "AL8: « Dismiss » on each alert");
    let sentences_top = low(REFUSED_FROM.iter().flat_map(|d| f.drawn(&refused(d))).collect());
    let sentences_bottom = high(REFUSED_FROM.iter().flat_map(|d| f.drawn(&refused(d))).collect());
    let first_notice = low(rows.iter().flat_map(|(n, _, _)| f.drawn(n)).collect());
    assert!(keys[0].y1 <= sentences_top + 0.5, "AL8: the keys line above the sentences on refused changes (the one change of order)");
    assert!(sentences_bottom <= first_notice + 0.5, "AL8: the sentences on refused changes above the alerts");

    // Down to the end, the sections, the keys line still held at the top.
    for _ in 0..60 {
        f.wheel_down();
    }
    if let Err(e) = f.keys_line_held() {
        panic!("AL6: scrolled to the end, the keys line stays held: {e}");
    }
    let heading = f.drawn(ORPHANS_HEADING);
    assert_eq!(heading.len(), 1, "AL8: the deleted threads' heading is drawn");
    let groups = f.panel().orphans().groups();
    let g = groups.iter().find(|g| g.ids.len() > 1).expect("setup: the group");
    assert_eq!(f.drawn(&format!("{} ({} documents)", g.label, g.ids.len())).len(), 1, "AL8: the group's label is drawn");
    let lines: Vec<(String, String)> = f.panel().orphans().lines().iter().map(|l| (l.notice(), l.origin())).collect();
    let mut drawn_lines = Vec::new();
    for (n, o) in &lines {
        let at = f.drawn(n);
        assert!(at.len() <= 1, "AL8: « {n} » is drawn once at most");
        if let Some(r) = at.first() {
            assert!(!f.drawn(o).is_empty(), "AL8: « {o} » is drawn with its document");
            drawn_lines.push(*r);
        }
    }
    // The documents whose row is drawn whole (the notice is drawn 8 px below the row's top).
    let body = f.body();
    drawn_lines.retain(|r| r.y0 - 8.0 >= body.y0 && r.y0 - 8.0 + crate::orphans::LINE_H <= body.y1);
    assert!(!drawn_lines.is_empty(), "AL8: the section's documents are drawn, scrolled to the end");
    for a in ACTIONS {
        assert_eq!(f.drawn(a.group_label()).len(), 1, "AL8: « {} » is drawn once", a.group_label());
        for r in &drawn_lines {
            let below = f.drawn(a.label()).into_iter().filter(|b| b.y0 > r.y0 && b.y0 - r.y0 < crate::orphans::LINE_H).count();
            assert_eq!(below, 1, "AL8: « {} » is drawn on each document drawn ({r:?})", a.label());
        }
    }
    let unreadable = f.drawn(UNREADABLE_HEADING);
    assert_eq!(unreadable.len(), 1, "AL8: the heading of the documents that could not be read is drawn");
    assert!(!f.drawn(UNREADABLE_MEANING).is_empty(), "AL8: its meaning is drawn");
    for l in f.panel().unreadable().to_vec() {
        assert!(!f.drawn(&l.text()).is_empty(), "AL8: « {} » is drawn", l.text());
    }
    assert!(heading[0].y1 <= unreadable[0].y0, "AL8: the deleted threads' section above the documents that could not be read");
}
