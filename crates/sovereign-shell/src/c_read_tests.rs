//! **What is drawn and said reads whole, on the desktop** (spec ch. 12, *What is drawn and said reads whole, on
//! the desktop — contract (C-READ)*, RD1 to RD7, v2.0.261). Decided by the project owner for v0.0.15
//! (2026-12-08); the cut of a received title, the bubble's shade and AL7's rule for every hand are decisions made
//! by Claude Fable 5.2 (2026-12-08), based on principles set by the project owner (2026-11-14).
//!
//! The contract's « Its tests » paragraph, line by line, and the tests that hold it:
//! - **RD1**, « for every notice a test can make fail through a seam, the notice holds the sentence and not a
//!   marked error text the seam gives »: `rd1_seam_*`, one per notice reached (a previous value that cannot be
//!   removed from the list, a personal-data record that cannot be deleted, a pin that cannot be saved, a version
//!   that cannot be restored, a model file that cannot be deleted). « For the others, a scan of the shell's
//!   source finds no error value formatted into a notice's text, with the list of what it read »:
//!   `rd1_scan_no_error_value_is_formatted_into_a_notices_text`.
//! - **RD2**, « in an open document, the title's, the text's and each run's bounds lie where the text is drawn,
//!   at two UI scales »: `rd2_a_documents_title_text_and_runs_carry_bounds_where_they_are_drawn_at_two_ui_scales`;
//!   « a run scrolled out has bounds outside the window »: `rd2_a_run_scrolled_out_has_bounds_outside_the_window`.
//! - **RD3**, « in each window named, « scroll into view » on a node out of view brings it wholly in, and changes
//!   neither the choice nor the focus »: `rd3_scroll_into_view_in_*`, one per window reached; « a Focus on a row of
//!   C-REACH's windows brings it in »: `rd3_a_focus_on_a_row_of_*_brings_it_wholly_into_view`.
//! - **RD4**, « the ratios computed from the palette, as seen over what is under them, in both themes »:
//!   `rd4_the_scrollbars_thumb_*`, `rd4_each_bubble_styles_ring_*`, the ring's breathing
//!   (`rd4_the_ring_is_drawn_opaque_at_rest_and_through_its_breathing`), and the shade rule,
//!   `rd4_a_style_that_reached_3_to_1_keeps_its_colour_and_one_that_did_not_keeps_its_hue`. The art inside the ring is
//!   not held: it keeps its look (decided by the project owner, 2026-12-09).
//! - **RD5**, « a title with a line break, a direction override and 120 characters, in the drawn row and the name »:
//!   `rd5_a_received_title_with_a_break_an_override_and_120_characters_stays_inside_its_sentence`; the count made
//!   exact (2026-12-08): `rd5_a_title_of_exactly_80_shown_characters_is_not_cut`,
//!   `rd5_a_mark_that_straddles_the_80th_character_is_left_out_whole`; the device's name shown as the title is
//!   (2026-12-09): `rd5_a_paired_devices_name_with_a_break_an_override_and_120_characters_is_shown_as_the_title_is`;
//!   « one whose 80th character carries an accent or is an emoji »: `rd5_the_cut_never_splits_*`; « « Trash all »
//!   with a document added between a frame and the click »: `rd5_trash_all_*`; « a key pressed after a refresh that
//!   moved the selection, before the next frame, does nothing »:
//!   `rd5_a_key_after_a_refresh_that_moved_the_selection_waits_for_the_frame_that_outlines_the_new_row`.
//! - **RD6**, « the nodes, roles, names and focus, in order »: `rd6_history_*_nodes_*`,
//!   `rd6_previous_values_*_nodes_*`; « Click on each button of a row that is not chosen acts on that row »:
//!   `rd6_*_a_screen_readers_click_*`; « an action on a row gone does nothing »:
//!   `rd6_previous_values_an_action_on_a_row_gone_does_nothing`; « History's keys line and its scroll »:
//!   `rd6_history_draws_and_says_its_keys_line_at_the_top_of_its_body`,
//!   `rd6_history_up_and_down_keep_the_chosen_version_wholly_in_view`; a Focus chooses the row and brings it into
//!   view: `rd6_*_a_focus_chooses_*`.
//! - **RD7**, nothing else changes: held by the tests that compare a screen reader's action with a key twin in the
//!   same state (RD6), by the pointer's click in RD5 (« Trash all », the click resolved against what was drawn), and
//!   by RD3's « neither the choice nor the focus ».
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not edit it):
//! - « A screen reader's action » is `App::a11y_action` with the action on the node of the tree last given;
//!   « scroll into view » is AccessKit's `Action::ScrollIntoView`. « A key » is `App::key_pressed`, the whole key
//!   path.
//! - RD1's « marked error text »: the seam's own error words. The store's seam is the document service suite's
//!   `FaultyDb`, whose errors read « injected read failure at {method} »: the marker is « injected read failure ».
//!   The model file's seam is the file system: a directory where the file is expected, and the marker is the text of
//!   the system's own error for that removal, read by the test. The marker is looked for in the notice as said, in
//!   every text the next frame draws, and in every name of the tree.
//! - RD1's « the sentence »: where the notice had a sentence before its error (« The record couldn't be deleted »,
//!   « The item could not be removed from the list », « The pin couldn't be saved »), it is kept; where it had none,
//!   the words the contract gives in quotation marks (« The model file couldn't be deleted. »). For the version that
//!   cannot be restored the failure can take several of the document service's sentences, so only the marker is
//!   held there.
//! - RD1's scan: the production files of `crates/sovereign-shell/src` (every `.rs` file whose name does not end in
//!   `tests.rs`, with its `#[cfg(test)] mod … { … }` blocks taken out), each call that sets a notice: the shell's
//!   `set_notice(`, a window's own `set_notice(` (Previous values), and the inbox's said sentences,
//!   `mail_say(` and `mail_gesture_say(` (the inbox's notice line, CM27). A site is listed when its arguments
//!   format an error into the text: a placeholder `{e}`, `{err}`, `{error}`, `{…_err}`, `{…_error(s)}`, or any
//!   `{…:?}`; or the code passes such a value. A value the nearest binding before the call binds with `Err(…)`,
//!   passed bare or through a method (`e.to_string()`), not through a field (`e.target`), is followed to the helper
//!   that produced it (the function whose `Result` the `Err` came from, found by its name in the shell's sources,
//!   `sovereign-docs` and `sovereign-ai`'s `docs_host.rs`, among the functions of that name whose error is text):
//!   every `Err` the helper makes (`Err(…)`, `map_err`, `ok_or(_else)`, a `?` on another helper, its tail and its
//!   `return`s) is read with the same patterns, through blocks (their tail: what a block writes to the log is not
//!   the notice's), `match` arms, conversions (`.into()`, `.to_string()`) and other helpers, at most four deep. The
//!   site passes when every one is a sentence; it is listed with the helper and the line that formats an error, or
//!   with « not followed » and why, when a helper or an expression cannot be read (a reading of this file's author,
//!   2026-12-09: a site that passes a sentence its helper made shows no error's text). The documents'
//!   fallback, `doc_error_message` in `sovereign-ai`, is read as one more site: it is listed while its sentences
//!   format the error it was given (`{other}`). The shell's own sentence « Won't load this address. » and the reason the
//!   address check gives is allowed by its exact site.
//! - RD2's « where the text is drawn »: the document's text is painted by the editor into a scene of its own, with no
//!   record of where each text is drawn; where a run is drawn is read from the editor's caret placed inside it
//!   (`Editor::caret_rect`, in the editor's coordinates, moved by the editor's area, `EditorPane::editor_rect`). The
//!   bounds are read as a screen reader's adapter reads them: the shell's tree, then the editor's updates, given to
//!   `accesskit_consumer` (as SY4's tests do), each node's `bounding_box()` in physical pixels. « Lie where the text
//!   is drawn »: the caret's centre is inside the node's box (1 px allowed), and a run's box is no taller than three
//!   caret heights (a line, not the page). The two UI scales: 1.0 and 1.5, display scale 1.0, on a view of
//!   1280×800 physical pixels.
//! - RD2's « a run scrolled out has bounds where it would be drawn, outside the window »: the document's last line,
//!   below the window when it opens at the top: its box exists and does not meet the window's rectangle.
//! - RD3's « wholly in view »: the text the window draws for that node (a row's own text, as C-REACH's tests read
//!   « kept whole in the view as drawn ») is drawn wholly inside the part of the window its list is drawn in: under
//!   a keys line where one is held, above the History's action bar or the Chat's composer, inside the search's
//!   results. For a document, the run's box lies inside the editor's area; for the locked screens' card, inside the
//!   view. « Changes neither the choice nor the focus »: the tree's focus (its role and spoken name) and the window's
//!   chosen row, read from its panel, are the same after. « Each node of the scrolled part carries « scroll into
//!   view » »: each row's node (its list item, or the button a Settings or Devices row is) carries it.
//! - RD3's Focus on a row of C-REACH's windows: the row's own text drawn wholly inside the list after the Focus.
//! - RD4's surfaces for the scrollbar: the window's panel (`panel`), the raised surface (`surface`) and the dialog
//!   (`modal`), the three the contract's readings name (3.15:1, 2.78:1, 2.13:1 in the dark theme). « The canvas
//!   behind » the bubble: the canvas's own backgrounds, `base`, `lane_even` and `lane_odd`, in each theme. The
//!   lanes' tinted bands (PL4) are not judged here. « As seen »: the colour at its drawing's alpha, times its own
//!   alpha, blended in sRGB over what is under it, as the renderer does (C-PAL's tests' compositing). RD4 asks the
//!   ring drawn opaque, at rest and while the assistant thinks (its breathing shown by its width): so the ring's
//!   ratio is read at alpha 1. Whether the drawing really strokes it opaque at every moment of its breath is read by
//!   `rd4_the_ring_is_drawn_opaque_at_rest_and_through_its_breathing`, through `panels::bubble_ring`, the ring
//!   `App::draw_bubble` strokes. Through v0.0.14 the ring was stroked at 0.5 at rest and breathed down to 0.35.
//! - RD4's colour of a style « for each theme »: the shell has one colour per style today,
//!   `panels::bubble_style_color(style)`, read here for both themes through one function of this file,
//!   `style_colour`, which reads `panels::bubble_style_color_in(style, &Palette)`: a style's colour in a theme.
//! - RD4's ring as drawn: `panels::bubble_ring(style, &Palette, breath)` gives the ring `App::draw_bubble` strokes
//!   (its colour, alpha and width), at rest (`None`) and at a moment of the thinking breath (`Some(0.0..=1.0)`).
//!   That the drawing strokes exactly what it gives is the implementer's statement, read in the host at the second
//!   run; a test cannot read the stroke itself.
//! - RD4's shade rule: « nearest » cannot be asserted from outside; the tests hold that a style which reaches 3:1 as
//!   seen today, in a theme, keeps today's colour in that theme, and that one which does not keeps its hue (HSV hue
//!   within 3°) while the other tests hold the ratio it reaches.
//! - RD5's « a title longer than 80 characters is cut there, with « … » », with the count made exact by a
//!   decision made by Claude Fable 5.2 (2026-12-08), based on principles set by the project owner (2026-11-14) (« the cut is made on the title as shown, after the marks. It keeps at most 80 characters as a
//!   reader counts them (a letter with its accents is one; a mark counts for the characters it shows), then « … »,
//!   which is not one of the 80. The cut falls neither inside a character nor inside a mark: a mark that would be
//!   cut is left out whole. »): the title is read between the sentence's quotation marks; what is shown before « … »
//!   holds at most 80 grapheme clusters counted on the marked text (a mark « [U+202E] » counts 8), « … » ends it and
//!   is not counted, and no mark is cut (no « [U+20 » left open at the end). The cut keeps as many as fit: where
//!   every character after the mark is one letter, it keeps 80. A title of exactly 80 shown characters is not cut;
//!   one where a mark straddles the 80th character keeps what comes before the mark, and the mark is left out whole.
//!   « Shown as marks, as mail shows a sender's (CM19b) »: the character itself is in neither the drawn row nor the
//!   name, the words on each side are, and something stands between them, as CM25's tests read it; a line break is a
//!   space.
//! - RD5's device: a decision made by Claude Fable 5.2 (2026-12-09), based on principles set by the project owner (2026-11-14),
//!   « the device's name is shown as the title is: its marks, and the cut
//!   of [RD5's count] »: a paired device whose name holds a line break, a U+202E and 120 characters, read between
//!   « A change from » and « to “ » in the drawn row and its node's name, as the title is.
//! - RD5's « the cut never falls inside a character »: what is shown before « … » is the title up to a boundary
//!   between grapheme clusters (`unicode-segmentation`).
//! - RD5's « Trash all »: a thread holding two documents, deleted by another hand; a frame draws its group; a third
//!   document arrives in that thread and the window is refreshed (AL7), with no frame; then the click on the drawn
//!   « Trash all », by the pointer and, in another test, by a screen reader's Click on the node of the tree given
//!   before. The two drawn are trashed, the third is not.
//! - RD5's key: three alerts, the second chosen and drawn outlined; another hand dismisses it and the window is
//!   refreshed, which moves the selection to the row now at its place; « D » before any frame dismisses nothing;
//!   after a frame, « D » dismisses the row now outlined.
//! - RD6's « named by its line as the tree says it today »: a version's line is « {when} — {message} », as
//!   `HistoryPanel::a11y_lines` says it; a previous value's line, today « Item {i} of {n}[, selected]: {label},
//!   replaced by a sync from {device} on {when}. Actions: … », is held by its words that name the row: the list
//!   item's name holds « {label}, replaced by a sync from {device} on {when} » (whether « Item i of n », « selected »
//!   and « Actions » stay in the name is left to the implementer: a list item says its place and its state itself).
//! - RD6's « its buttons follow it »: inside the list item or after it, before the next list item, under the item's
//!   parent (as C-REACH's tests read RH7). History offers « Use this version » for each version that can be read.
//! - RD6's « Click … acts on that row »: compared with a key twin in the same state (History: Down to the version,
//!   Enter; Previous values: Down to the item, R or X), read through the store (the document's text, the previous
//!   values still listed), the notices and the windows.
//!
//! **Not covered, and why:**
//! - RD3 in the inbox: it needs a mail account and its engine; no window of the inbox is opened here.
//! - RD6's « an action on a row gone does nothing » for History: a version cannot be made to leave a document's
//!   history by another hand through an existing seam; held for Previous values only.
//! - RD1's notices that no seam can make fail here (the skill's, the pairing's, the guardian's, the theme's file,
//!   the device's name, the setup's list…): held by the scan only. The editor's own notices (`collect_notices`,
//!   said as « Not saved ») pass through a variable the scan cannot follow.
//! - What a screen reader says of all this, and whether Narrator asks for « scroll into view » at all, is « in the
//!   tree, not heard » until someone hears it (RD7).
//!
//! **Seams** (all exist; none is added): `App::build_a11y_tree`, `App::a11y_frame_updates`, `App::a11y_action`,
//! `App::key_pressed`, `App::handle_click`, `App::build_scene`, `App::focus_or_toggle`, `App::open_doc_window`,
//! `App::open_history`, `App::refresh_alerts`, `App::refresh_previous_values`, `App::delete_pii`, `App::toggle_pin`,
//! `App::delete_model`, `App::load_workspace_now`; the fields `windows`, `notice`, `cam`, `scale`, `ui_scale`,
//! `test_view`, `locked`, `wizard`, `auth_form`, `ai_config`, `p2p`, `db`, `docs`, `account_key`; the panels'
//! `chosen`, `selected`, `rows`, `results`, `models`, `msgs`, `commits`, `drawn_message`, `offers_restore`,
//! `selected_row`, `orphans`; `EditorPane::{editor, editor_rect}`, `Editor::{caret_rect, set_selection,
//! focus_title, set_title_selection, selection, scroll_offset, document}`; `a11y_bounds::drawn`,
//! `text::take_drawn`; `panels::{window_chrome, search_split, bubble_style_color, HIST_ACTION_H, ALERTS_KEYS,
//! PREVIOUS_KEYS, CHAT_INPUT_H}`; `theme::Palette::{dark, light}`; `DocumentService::{create, save, trash, read,
//! raise_alert, dismiss_alert, has_alert}`; `GraphDB::{commit_document, stash_row_recovery, resolve_row_recovery,
//! list_pending_row_recoveries, soft_delete_thread, create_pii_record}`; the document service suite's `FaultyDb`;
//! the fixtures `lanes_tests::lanes`, `device_names_tests::{open_devices, peer_id, this_name}`,
//! `first_run_tests::shut_runtime`, `p2p::P2pHandle::fake`. Every shell runs on a fresh in-memory store, with
//! `SOVEREIGN_DATA_DIR` set to a temporary folder.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A
//! test that looks wrong is reported, not worked around.

#![allow(dead_code)]

use std::any::Any;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

use accesskit::{Action, ActionRequest, Node, NodeId, Role, TreeId, TreeUpdate};
use sovereign_ai::docs_host::{new_user_document, testing};
use sovereign_core::profile::BubbleStyle;
use sovereign_crypto::device_key::DeviceKey;
use sovereign_crypto::index_key::IndexKey;
use sovereign_crypto::kek::Kek;
use sovereign_crypto::key_db::KeyDatabase;
use sovereign_crypto::master_key::MasterKey;
use sovereign_crypto::vault::EncryptedBlob;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::{PiiKind, PiiRecord, ReviewState, Thread};
use sovereign_db::surreal::{StorageMode, SurrealGraphDB};
use sovereign_db::traits::GraphDB;
use sovereign_docs::{Edit, EditContent, IncomingAlert, Origin};
use sovereign_p2p::pairing::{PairedDevice, PairingManager};
use unicode_segmentation::UnicodeSegmentation;
use vello::kurbo::{Point, Rect};
use vello::peniko::Color;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::device_names_tests::{open_devices, peer_id, this_name};
use super::first_run_tests::shut_runtime;
use super::lanes_tests::{lanes, L, H, W};
use super::{App, WindowContent, WindowKind};
use crate::panels::{search_split, window_chrome};
use crate::theme::Palette;

#[path = "../../sovereign-docs/tests/common/faulty.rs"]
#[allow(dead_code, clippy::all)]
mod faulty;
use faulty::FaultyDb;

// ======================================================================= the contract's words

/// RD6: the History's keys line, as written.
const HISTORY_KEYS: &str = "Up and Down choose a version, Enter uses it. Escape closes.";
const USE_THIS_VERSION: &str = "Use this version";
const RESTORE: &str = "Restore";
const REMOVE_FROM_LIST: &str = "Remove from list";
/// RD5: the cut's mark.
const ELLIPSIS: char = '\u{2026}';
/// RD5: the group's button, as drawn (C-ALRT).
const TRASH_ALL: &str = "Trash all";
/// RD1: the words the contract gives for the model file's notice.
const MODEL_NOT_DELETED: &str = "The model file couldn't be deleted.";

/// The words other contracts give and these tests read (C-REACH, C-ALRT).
const TAB_KEYS: &str = "Left and Right choose a tab. Escape closes.";
const ROW_KEYS: &str = "Up and Down choose a row, Enter does it.";
const SCROLL_KEYS: &str = "Up and Down scroll.";
const PROFILE: &str = "Profile";
const PII_KEYS: &str = "Up and Down choose a record. K keeps it, X dismisses it, Delete deletes it. Escape closes.";
const MODEL_KEYS: &str = "Up and Down choose a model. R sets it as the router model, Q as the reasoning model, Delete deletes its file. Escape closes.";
const SEARCH_LINE: &str = "Down chooses a result, Enter opens it.";

const BUTTONS: [Role; 2] = [Role::Button, Role::DefaultButton];

/// The device and the finding of the alerts these tests raise.
const FROM_DEVICE: &str = "peer-phone-c8";
const FINDING: &str = "injected instructions in the new content";

/// A window small enough that its list scrolls, and one large enough for its whole list.
const SMALL: Rect = Rect::new(80.0, 60.0, 720.0, 330.0);
const LARGE: Rect = Rect::new(60.0, 30.0, 1220.0, 740.0);

// ======================================================================= the shell

/// A shell with two lanes and one document, and what must live as long as it.
struct Fx {
    l: L,
    keep: Vec<Box<dyn Any>>,
}

impl Drop for Fx {
    fn drop(&mut self) {
        // The theme is saved in a file every shell of the process reads: put the default back.
        if self.l.app.theme_name != sovereign_core::config::AppConfig::default().ui.theme {
            self.l.app.toggle_theme();
        }
        shut_runtime(&mut self.l.app);
    }
}

fn fx(what: &str) -> Fx {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let mut l = lanes(&format!("c-read-{what}-{n}"), 2);
    l.doc_in(0, "Field note");
    frames(&mut l.app, 2);
    Fx { l, keep: Vec::new() }
}

impl Fx {
    fn app(&mut self) -> &mut App {
        &mut self.l.app
    }

    fn said(&self) -> Option<(String, String)> {
        self.l.app.notice.as_ref().map(|n| n.said.clone())
    }

    fn trashed(&self, id: &str) -> bool {
        let docs = self.l.docs();
        self.l.app.rt.block_on(docs.read(id)).map(|v| v.trashed_at.is_some()).unwrap_or(false)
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

/// A key as `window_event` hands it: the whole key path; then frames.
fn press(app: &mut App, k: Key, mods: ModifiersState) {
    key_only(app, k, mods);
    frames(app, 2);
}

/// A key as `window_event` hands it, and no frame after.
fn key_only(app: &mut App, k: Key, mods: ModifiersState) {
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

fn letter(app: &mut App, c: &str) {
    press(app, Key::Character(c.into()), ModifiersState::empty());
}

/// A pointer click at `p`, as the window's release does; then frames.
fn click(app: &mut App, p: Point) {
    app.cursor = (p.x, p.y);
    app.handle_click(p.x, p.y);
    frames(app, 2);
}

fn centre(r: Rect) -> Point {
    Point::new((r.x0 + r.x1) * 0.5, (r.y0 + r.y1) * 0.5)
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

fn top_kind(app: &App) -> Option<WindowKind> {
    app.windows.last().map(|w| w.content.kind())
}

fn open(app: &mut App, kind: WindowKind) {
    app.focus_or_toggle(kind);
    frames(app, 2);
    assert!(top_kind(app) == Some(kind), "setup: the window opens on top");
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

/// The top of a list held under `lines` where one of them is drawn, else the body's top.
fn under(app: &App, lines: &[&str]) -> f64 {
    let mut top = top_body(app).y0;
    for l in lines {
        for r in drawn(app, l) {
            top = top.max(r.y1);
        }
    }
    top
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

    fn carries(&self, id: NodeId, a: Action) -> bool {
        self.node(id).is_some_and(|n| n.supports_action(a))
    }

    fn order(&self) -> Vec<NodeId> {
        let root = self.up.tree.as_ref().map(|t| t.root).unwrap_or(NodeId(0));
        self.below(root)
    }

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

    fn focus(&self) -> NodeId {
        self.up.focus
    }

    fn focused(&self) -> (Option<Role>, String) {
        (self.role(self.up.focus), self.spoken(self.up.focus))
    }

    /// The first reachable node of `role` (any role when `None`) whose spoken name is `name`, or holds it when
    /// `holds`.
    fn find(&self, role: Option<Role>, name: &str, holds: bool) -> Option<NodeId> {
        self.order().into_iter().find(|id| {
            let s = self.spoken(*id);
            role.is_none_or(|r| self.role(*id) == Some(r)) && if holds { s.contains(name) } else { s == name }
        })
    }

    /// The list items reachable, in document order.
    fn items(&self) -> Vec<NodeId> {
        self.order().into_iter().filter(|id| self.role(*id) == Some(Role::ListItem)).collect()
    }

    /// The buttons that follow the list item `item`, inside it or beside it, up to the next list item, under the
    /// item's parent.
    fn buttons_after(&self, item: NodeId) -> Vec<(NodeId, String)> {
        let order = self.order();
        let parent = order.iter().copied().find(|p| self.node(*p).is_some_and(|n| n.children().contains(&item)));
        let scope = match parent {
            Some(p) => self.below(p),
            None => order,
        };
        let Some(at) = scope.iter().position(|id| *id == item) else { return Vec::new() };
        scope[at + 1..]
            .iter()
            .take_while(|id| self.role(**id) != Some(Role::ListItem))
            .filter(|id| self.role(**id).is_some_and(|r| BUTTONS.contains(&r)))
            .map(|id| (*id, self.spoken(*id)))
            .collect()
    }

    fn says(&self, line: &str) -> bool {
        self.order().into_iter().any(|id| self.spoken(id) == line)
    }

    fn dump(&self) -> String {
        self.order()
            .into_iter()
            .map(|id| {
                let n = self.node(id).expect("reachable");
                let f = if id == self.up.focus { " <focus>" } else { "" };
                let sv = if n.supports_action(Action::ScrollIntoView) { " [ScrollIntoView]" } else { "" };
                let click = if n.supports_action(Action::Click) { " [Click]" } else { "" };
                format!("{:?} {:?} {:?}{click}{sv}{f}", id, n.role(), self.spoken(id))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

// ======================================================================= RD1: the scan

/// Identifiers that name an error by their own name.
fn error_named(name: &str) -> bool {
    matches!(name, "e" | "err" | "error" | "errs" | "errors")
        || name.ends_with("_err")
        || name.ends_with("_error")
        || name.ends_with("_errors")
        || name.ends_with("_errs")
}

/// The index just past the literal, comment or code token starting at `i`, or `None` when `i` starts none of
/// them (so the caller moves one character on).
fn skip_literal(b: &[u8], i: usize) -> Option<usize> {
    let n = b.len();
    if b[i] == b'/' && i + 1 < n && b[i + 1] == b'/' {
        let mut j = i;
        while j < n && b[j] != b'\n' {
            j += 1;
        }
        return Some(j);
    }
    if b[i] == b'/' && i + 1 < n && b[i + 1] == b'*' {
        let mut j = i + 2;
        while j + 1 < n && !(b[j] == b'*' && b[j + 1] == b'/') {
            j += 1;
        }
        return Some((j + 2).min(n));
    }
    // A raw string: r"…", r#"…"#, br"…".
    let raw_start = if b[i] == b'r' { Some(i + 1) } else if b[i] == b'b' && i + 1 < n && b[i + 1] == b'r' { Some(i + 2) } else { None };
    if let Some(mut j) = raw_start {
        let prev_ident = i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
        if !prev_ident {
            let mut hashes = 0;
            while j < n && b[j] == b'#' {
                hashes += 1;
                j += 1;
            }
            if j < n && b[j] == b'"' {
                j += 1;
                loop {
                    if j >= n {
                        return Some(n);
                    }
                    if b[j] == b'"' && (0..hashes).all(|k| j + 1 + k < n && b[j + 1 + k] == b'#') {
                        return Some(j + 1 + hashes);
                    }
                    j += 1;
                }
            }
        }
    }
    if b[i] == b'"' {
        let mut j = i + 1;
        while j < n && b[j] != b'"' {
            if b[j] == b'\\' {
                j += 1;
            }
            j += 1;
        }
        return Some((j + 1).min(n));
    }
    if b[i] == b'\'' {
        // A char literal ('a', '\n', '\u{2026}'), not a lifetime.
        if i + 2 < n && b[i + 1] == b'\\' {
            let mut j = i + 2;
            while j < n && b[j] != b'\'' {
                j += 1;
            }
            return Some((j + 1).min(n));
        }
        // One character, which may take several bytes (at most four are decoded: a whole file is scanned byte by
        // byte, and a lifetime must not cost the rest of the file).
        let piece = &b[i + 1..(i + 5).min(n)];
        let rest = match std::str::from_utf8(piece) {
            Ok(s) => s,
            Err(e) => std::str::from_utf8(&piece[..e.valid_up_to()]).ok()?,
        };
        let c = rest.chars().next()?;
        let after = i + 1 + c.len_utf8();
        if after < n && b[after] == b'\'' {
            return Some(after + 1);
        }
    }
    None
}

/// The index of the bracket that closes the one at `open` (`(` or `{`), literals and comments skipped.
fn closing(src: &str, open: usize) -> usize {
    let b = src.as_bytes();
    let (o, c) = (b[open], if b[open] == b'(' { b')' } else { b'}' });
    let mut depth = 0usize;
    let mut i = open;
    while i < b.len() {
        if let Some(j) = skip_literal(b, i) {
            i = j;
            continue;
        }
        if b[i] == o {
            depth += 1;
        } else if b[i] == c {
            depth -= 1;
            if depth == 0 {
                return i;
            }
        }
        i += 1;
    }
    b.len()
}

/// `src` with its `#[cfg(test)] mod … { … }` blocks blanked (newlines kept, so lines keep their numbers).
fn without_test_modules(src: &str) -> String {
    let mut out = src.to_string();
    let mut from = 0;
    while let Some(at) = out[from..].find("#[cfg(test)]").map(|a| a + from) {
        let after = at + "#[cfg(test)]".len();
        let rest = out[after..].trim_start();
        let is_mod = rest.starts_with("mod ") || rest.starts_with("pub(crate) mod ") || rest.starts_with("pub mod ");
        let brace = out[after..].find('{').map(|b| b + after);
        let semi = out[after..].find(';').map(|s| s + after);
        match (is_mod, brace) {
            (true, Some(b)) if semi.is_none_or(|s| s > b) => {
                let end = closing(&out, b).min(out.len() - 1);
                let blanked: String = out[at..=end].chars().map(|c| if c == '\n' { '\n' } else { ' ' }).collect();
                out.replace_range(at..=end, &blanked);
                from = at + blanked.len();
            }
            _ => from = after,
        }
    }
    out
}

/// The string literals of `args`, and `args` with every literal and comment blanked.
fn split_literals(args: &str) -> (Vec<String>, String) {
    let b = args.as_bytes();
    let mut lits = Vec::new();
    let mut code = String::with_capacity(args.len());
    let mut i = 0;
    while i < b.len() {
        if let Some(j) = skip_literal(b, i) {
            let piece = &args[i..j];
            if piece.contains('"') && !piece.starts_with("//") && !piece.starts_with("/*") {
                lits.push(piece.to_string());
            }
            code.extend(std::iter::repeat_n(' ', piece.chars().count()));
            i = j;
            continue;
        }
        let c = args[i..].chars().next().expect("a character");
        code.push(c);
        i += c.len_utf8();
    }
    (lits, code)
}

/// The placeholders of a format string, `{name:spec}` (escaped braces left out), as (name, spec).
fn placeholders(lit: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let chars: Vec<char> = lit.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '{' {
            if i + 1 < chars.len() && chars[i + 1] == '{' {
                i += 2;
                continue;
            }
            let mut j = i + 1;
            while j < chars.len() && chars[j] != '}' {
                j += 1;
            }
            let inner: String = chars[i + 1..j.min(chars.len())].iter().collect();
            let (name, spec) = match inner.split_once(':') {
                Some((n, s)) => (n.trim().to_string(), s.to_string()),
                None => (inner.trim().to_string(), String::new()),
            };
            out.push((name, spec));
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

/// The identifiers of `code`, with what follows each: `.` then a name and `(` (a method), `.` then a name (a
/// field), or nothing of the kind.
fn identifiers(code: &str) -> Vec<(String, &'static str)> {
    let b = code.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_alphabetic() || c == b'_' {
            let prev = if i > 0 { b[i - 1] } else { b' ' };
            let mut j = i;
            while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_') {
                j += 1;
            }
            let name = code[i..j].to_string();
            // A name after `.` or `::` is a member or a path's tail, not a binding.
            let member = prev == b'.' || (prev == b':' && i >= 2 && b[i - 2] == b':');
            if !member {
                let mut k = j;
                while k < b.len() && b[k] == b' ' {
                    k += 1;
                }
                let then = if k < b.len() && b[k] == b'.' {
                    let mut m = k + 1;
                    while m < b.len() && (b[m].is_ascii_alphanumeric() || b[m] == b'_') {
                        m += 1;
                    }
                    if m < b.len() && b[m] == b'(' {
                        "method"
                    } else {
                        "field"
                    }
                } else {
                    ""
                };
                out.push((name, then));
            }
            i = j;
        } else if c.is_ascii_digit() {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    out
}

/// Whether the nearest binding of `name` before `at` in `src` (within the 60 lines before) is `Err(name…`.
fn bound_by_err(src: &str, at: usize, name: &str) -> bool {
    nearest_binding(src, at, name).is_some_and(|(_, e)| e)
}

/// The nearest binding of `name` before `at` in `src` (within the 60 lines before): where the name stands in it,
/// and whether it is `Err(name…`.
fn nearest_binding(src: &str, at: usize, name: &str) -> Option<(usize, bool)> {
    let start = src[..at].char_indices().rev().filter(|(_, c)| *c == '\n').nth(60).map(|(i, _)| i).unwrap_or(0);
    let window = &src[start..at];
    // Every place `name` is bound: a pattern or a `let`. The last one wins.
    let mut best: Option<(usize, bool)> = None;
    let b = window.as_bytes();
    let mut from = 0;
    while let Some(p) = window[from..].find(name).map(|p| p + from) {
        from = p + name.len();
        let before = if p > 0 { b[p - 1] } else { b' ' };
        let after = if p + name.len() < b.len() { b[p + name.len()] } else { b' ' };
        if before.is_ascii_alphanumeric() || before == b'_' || after.is_ascii_alphanumeric() || after == b'_' {
            continue;
        }
        let head = window[..p].trim_end();
        let tail = window[p + name.len()..].trim_start();
        let is_err = head.ends_with("Err(") || head.ends_with("Err(ref") || head.ends_with("Err(mut");
        let is_pattern = is_err
            || head.ends_with("Ok(")
            || head.ends_with("Some(")
            || head.ends_with("let")
            || head.ends_with("let mut")
            || head.ends_with('|')
            || ((head.ends_with('(') || head.ends_with(',')) && (tail.starts_with(')') || tail.starts_with(',')) && !head.ends_with("!("));
        if is_pattern {
            best = Some((start + p, is_err));
        }
    }
    best
}

/// One place a notice is set: its file, line, the call's text, why it is listed (empty: not listed), and the
/// helpers the scan followed from it.
struct Site {
    file: String,
    line: usize,
    call: String,
    why: Vec<String>,
    followed: Vec<String>,
}

/// The calls that set a notice's text.
const NOTICE_CALLS: [&str; 3] = ["set_notice(", "mail_say(", "mail_gesture_say("];

/// A site allowed by its exact place, with its reason: a sentence that is the shell's own, not an error's.
/// RD1: « A sentence that is the shell's own, not an error's (« Won't load this address. » and the reason the
/// address check gives), stays as it is. »
const ALLOWED: [&str; 1] = ["Won't load this address."];

/// The notice sites of the file `ctx[fi]`; a value bound by `Err(..)` is followed into the files of `ctx`.
fn notice_sites(ctx: &[Src], fi: usize) -> Vec<Site> {
    let file = ctx[fi].file.as_str();
    let code = ctx[fi].text.clone();
    let mut out = Vec::new();
    for call in NOTICE_CALLS {
        let mut from = 0;
        while let Some(at) = code[from..].find(call).map(|a| a + from) {
            from = at + call.len();
            // A whole name: not `foo_set_notice(`, and not a definition `fn set_notice(`.
            let before = code[..at].chars().last().unwrap_or(' ');
            if before.is_ascii_alphanumeric() || before == '_' || code[..at].trim_end().ends_with("fn") {
                continue;
            }
            let open = at + call.len() - 1;
            let close = closing(&code, open);
            let args = &code[open + 1..close.min(code.len())];
            let line = code[..at].matches('\n').count() + 1;
            let mut why = Vec::new();
            let mut followed = Vec::new();
            if ALLOWED.iter().any(|a| args.contains(a)) {
                out.push(Site { file: file.to_string(), line, call: flat_line(&code[at..=close.min(code.len() - 1)]), why, followed });
                continue;
            }
            let (lits, rest) = split_literals(args);
            // The documents' fallback is judged in its own function (`doc_error_message`).
            let mut rest = rest;
            while let Some(p) = rest.find("doc_error_message(") {
                let o = p + "doc_error_message(".len() - 1;
                let c = closing(&rest, o).min(rest.len() - 1);
                let blank: String = rest[p..=c].chars().map(|_| ' ').collect();
                rest.replace_range(p..=c, &blank);
            }
            for lit in &lits {
                for (name, spec) in placeholders(lit) {
                    if error_named(&name) {
                        why.push(format!("the placeholder {{{name}}}"));
                    } else if spec.contains('?') {
                        why.push(format!("the placeholder {{{name}:{spec}}} (an error's Debug form)"));
                    } else if !name.is_empty() && !name.chars().next().is_some_and(|c| c.is_ascii_digit()) && bound_by_err(&code, at, &name) {
                        let f = follow_err_value(ctx, fi, at, &name);
                        followed.extend(f.read);
                        if !f.why.is_empty() {
                            why.push(format!("the placeholder {{{name}}}, bound by Err({name}): {}", f.why.join("; ")));
                        }
                    }
                }
            }
            for (name, then) in identifiers(&rest) {
                if then == "field" {
                    continue;
                }
                let through = if then == "method" { " through a method" } else { "" };
                if name.chars().all(|c| c.is_ascii_lowercase() || c == '_') && bound_by_err(&code, at, &name) {
                    // A value bound by `Err(..)`: followed to the helper that produced it, whose `Err` sentences are
                    // read.
                    let f = follow_err_value(ctx, fi, at, &name);
                    followed.extend(f.read);
                    if !f.why.is_empty() {
                        why.push(format!("the value `{name}`{through}, bound by Err({name}): {}", f.why.join("; ")));
                    }
                } else if error_named(&name) && name != "e" {
                    why.push(format!("the value `{name}`{through}"));
                }
            }
            why.dedup();
            followed.dedup();
            out.push(Site { file: file.to_string(), line, call: flat_line(&code[at..=close.min(code.len() - 1)]), why, followed });
        }
    }
    out
}

// ---- RD1's scan: a value bound by `Err(..)`, followed to the helper that produced it

/// A source file the scan reads: its path, its text with the `#[cfg(test)]` modules blanked, and the same text with
/// every literal and comment blanked too, byte for byte, so that the two share their offsets.
struct Src {
    file: String,
    text: String,
    code: String,
}

impl Src {
    fn new(file: &str, src: &str) -> Src {
        let text = without_test_modules(src);
        let code = blank_literals(&text);
        Src { file: file.to_string(), text, code }
    }

    fn at(&self, i: usize) -> String {
        format!("{}:{}", self.file, self.text[..i.min(self.text.len())].matches('\n').count() + 1)
    }
}

/// `s` with its literals and comments blanked, byte for byte (line breaks kept).
fn blank_literals(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if let Some(j) = skip_literal(b, i) {
            out.extend(b[i..j].iter().map(|c| if *c == b'\n' { b'\n' } else { b' ' }));
            i = j;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).expect("blanking keeps the text whole")
}

fn ident_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// `(s, e)` without the white space at either end.
fn trimmed(code: &str, mut s: usize, mut e: usize) -> (usize, usize) {
    let b = code.as_bytes();
    while s < e && b[s].is_ascii_whitespace() {
        s += 1;
    }
    while e > s && b[e - 1].is_ascii_whitespace() {
        e -= 1;
    }
    (s, e)
}

/// The bracket that opens the one closing at `close`, in blanked code.
fn opening(code: &str, close: usize) -> Option<usize> {
    let b = code.as_bytes();
    let mut depth = 0i32;
    let mut i = close + 1;
    while i > 0 {
        i -= 1;
        match b[i] {
            b')' | b']' | b'}' => depth += 1,
            b'(' | b'[' | b'{' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// The first `{` after `from` and before `end` outside any parenthesis or bracket.
fn brace_at_depth0(code: &str, from: usize, end: usize) -> Option<usize> {
    let b = code.as_bytes();
    let mut depth = 0i32;
    for (i, c) in b.iter().enumerate().take(end).skip(from) {
        match c {
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth -= 1,
            b'{' if depth == 0 => return Some(i),
            _ => {}
        }
    }
    None
}

/// Whether the word `w` stands at `i` in `code`, whole.
fn word_at(code: &str, i: usize, w: &str) -> bool {
    let b = code.as_bytes();
    code[i..].starts_with(w) && (i == 0 || !ident_byte(b[i - 1])) && b.get(i + w.len()).is_none_or(|c| !ident_byte(*c))
}

/// The tail expression of the block whose braces are at `open` and `close`: what the block gives.
fn block_tail(code: &str, open: usize, close: usize) -> Option<(usize, usize)> {
    let b = code.as_bytes();
    let mut depth = 0i32;
    let mut st = open + 1;
    let mut i = open + 1;
    while i < close {
        match b[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' => depth -= 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    // A block ends a statement unless the expression goes on (`.`, `?`, `else`), or unless it is the
                    // last thing in the block (then it is the block's tail: an `if`, a `match`).
                    let (n, _) = trimmed(code, i + 1, close);
                    let goes_on = n < close && (b[n] == b'.' || b[n] == b'?' || word_at(code, n, "else"));
                    if !goes_on && n < close {
                        st = i + 1;
                    }
                }
            }
            b';' if depth == 0 => st = i + 1,
            _ => {}
        }
        i += 1;
    }
    let (s, e) = trimmed(code, st, close);
    (s < e).then_some((s, e))
}

/// The arms of the `match` at `s`: each arm's body.
fn match_arms(code: &str, s: usize, e: usize) -> Option<Vec<(usize, usize)>> {
    let b = code.as_bytes();
    let open = brace_at_depth0(code, s + "match".len(), e)?;
    let close = closing(code, open);
    let mut arms = Vec::new();
    let mut pos = open + 1;
    loop {
        let (p, _) = trimmed(code, pos, close);
        if p >= close {
            break;
        }
        // The arm's arrow, outside the pattern's brackets.
        let mut depth = 0i32;
        let mut arrow = None;
        let mut i = p;
        while i + 1 < close {
            match b[i] {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth -= 1,
                b'=' if depth == 0 && b[i + 1] == b'>' => {
                    arrow = Some(i);
                    break;
                }
                _ => {}
            }
            i += 1;
        }
        let arrow = arrow?;
        let (bs, _) = trimmed(code, arrow + 2, close);
        if bs >= close {
            break;
        }
        let be;
        if b[bs] == b'{' {
            be = closing(code, bs) + 1;
            pos = be;
            let (n, _) = trimmed(code, pos, close);
            if n < close && b[n] == b',' {
                pos = n + 1;
            }
        } else {
            let mut depth = 0i32;
            let mut j = bs;
            while j < close {
                match b[j] {
                    b'(' | b'[' | b'{' => depth += 1,
                    b')' | b']' | b'}' => depth -= 1,
                    b',' if depth == 0 => break,
                    _ => {}
                }
                j += 1;
            }
            be = j;
            pos = (j + 1).min(close);
        }
        arms.push(trimmed(code, bs, be));
    }
    Some(arms)
}

/// The blocks of an `if … { } else if … { } else { }` at `s`: each branch's braces.
fn if_blocks(code: &str, s: usize, e: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut from = s;
    while let Some(open) = brace_at_depth0(code, from, e) {
        let close = closing(code, open);
        out.push((open, close));
        from = close + 1;
    }
    out
}

/// A call ending at `e` (its `)` at `e - 1`): its name, its receiver (for a method) and its arguments.
fn call_parts(code: &str, s: usize, e: usize) -> Option<(String, Option<(usize, usize)>, (usize, usize))> {
    let b = code.as_bytes();
    let o = opening(code, e - 1)?;
    if o < s {
        return None;
    }
    let mut ns = o;
    while ns > s && ident_byte(b[ns - 1]) {
        ns -= 1;
    }
    // A macro call, `name!(…)`.
    let bang = ns == o && o > s && b[o - 1] == b'!';
    if bang {
        ns = o - 1;
        while ns > s && ident_byte(b[ns - 1]) {
            ns -= 1;
        }
    }
    let name = code[ns..o].trim_end_matches('!').to_string();
    if name.is_empty() {
        return None;
    }
    let (_, before) = trimmed(code, s, ns);
    let receiver = (before > s && b[before - 1] == b'.').then(|| trimmed(code, s, before - 1));
    Some((name, receiver, (o + 1, e - 1)))
}

/// The start of the expression that ends at `end` (a `?` follows it), not before `floor`.
fn expr_start(code: &str, end: usize, floor: usize) -> usize {
    let b = code.as_bytes();
    let mut i = end;
    while i > floor {
        let c = b[i - 1];
        match c {
            b')' | b']' => match opening(code, i - 1) {
                Some(o) if o >= floor => i = o,
                _ => return i,
            },
            b'}' => {
                let (n, _) = trimmed(code, i, end);
                let goes_on = n < end && (b[n] == b'.' || b[n] == b'?');
                match opening(code, i - 1) {
                    Some(o) if goes_on && o >= floor => i = o,
                    _ => return i,
                }
            }
            b';' | b'{' | b'(' | b'[' | b',' | b'=' | b'|' => return i,
            _ if ident_byte(c) => {
                let mut ws = i - 1;
                while ws > floor && ident_byte(b[ws - 1]) {
                    ws -= 1;
                }
                if ["return", "let", "in", "else", "match", "if"].contains(&&code[ws..i]) {
                    return i;
                }
                i = ws;
            }
            _ => i -= 1,
        }
    }
    floor
}

/// The nearest `let name = …;` before `at`: its expression.
fn let_value(code: &str, at: usize, name: &str) -> Option<(usize, usize)> {
    let b = code.as_bytes();
    let mut from = at;
    while let Some(l) = code[..from].rfind("let ") {
        from = l;
        if l > 0 && ident_byte(b[l - 1]) {
            continue;
        }
        let rest = code[l + 4..].trim_start();
        let rest = rest.strip_prefix("mut ").map(str::trim_start).unwrap_or(rest);
        let Some(after) = rest.strip_prefix(name) else { continue };
        if after.as_bytes().first().is_some_and(|c| ident_byte(*c)) {
            continue;
        }
        let after = after.trim_start();
        let after = match after.strip_prefix(':') {
            // A type: up to the `=`.
            Some(t) => &t[t.find('=')?..],
            None => after,
        };
        if !after.starts_with('=') || after.starts_with("==") {
            return None;
        }
        let s = code.len() - after.len() + 1;
        let mut depth = 0i32;
        let mut j = s;
        while j < b.len() {
            match b[j] {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth -= 1,
                b';' if depth == 0 => break,
                _ => {}
            }
            j += 1;
        }
        return Some(trimmed(code, s, j));
    }
    None
}

/// The expression of the `let` that binds `name` at `at`, when the nearest binding of `name` is a `let`.
fn let_bound(code: &str, at: usize, name: &str) -> Option<(usize, usize)> {
    let (p, is_err) = nearest_binding(code, at, name)?;
    let head = code[..p].trim_end();
    if is_err || !(head.ends_with("let") || head.ends_with("let mut")) {
        return None;
    }
    let_value(code, p + name.len(), name)
}

/// The innermost `match` whose arms hold `p`: its scrutinee.
fn enclosing_match(code: &str, p: usize) -> Option<(usize, usize)> {
    let mut from = p;
    while let Some(m) = code[..from].rfind("match") {
        from = m;
        if !word_at(code, m, "match") {
            continue;
        }
        if let Some(open) = brace_at_depth0(code, m + 5, p) {
            if closing(code, open) > p {
                return Some(trimmed(code, m + 5, open));
            }
        }
    }
    None
}

/// The error type of the first `Result<…>` in `ty`.
fn result_error_type(ty: &str) -> Option<String> {
    let at = ty.find("Result<")? + "Result<".len();
    let b = ty.as_bytes();
    let mut depth = 0i32;
    let mut last = at;
    for (i, c) in b.iter().enumerate().skip(at) {
        match c {
            b'<' | b'(' => depth += 1,
            b'>' | b')' if depth == 0 => return Some(ty[last..i].trim().to_string()),
            b'>' | b')' => depth -= 1,
            b',' if depth == 0 => last = i + 1,
            _ => {}
        }
    }
    None
}

/// Text: `String` or a `&str`.
fn is_text_type(t: &str) -> bool {
    let t = t.trim();
    t == "String" || (t.starts_with('&') && t.ends_with("str")) || (t.starts_with("Cow<") && t.ends_with("str>"))
}

/// What following found: the helpers read, and why the value may not be a sentence (empty: it is one).
#[derive(Default)]
struct Followed {
    read: Vec<String>,
    why: Vec<String>,
}

/// How deep the scan follows helpers into helpers.
const FOLLOW_DEPTH: usize = 4;

/// What a helper must give to be followed: its result, whose error is text, or a sentence.
#[derive(Clone, Copy, PartialEq)]
enum Gives {
    ErrorText,
    Sentence,
}

struct Follow<'a> {
    ctx: &'a [Src],
    out: Followed,
    seen: std::collections::HashSet<(usize, usize)>,
}

/// Follows the value `name`, bound by `Err(name)` before `at` in `ctx[fi]`, to the helper that produced it.
fn follow_err_value(ctx: &[Src], fi: usize, at: usize, name: &str) -> Followed {
    let mut f = Follow { ctx, out: Followed::default(), seen: Default::default() };
    match nearest_binding(&ctx[fi].code, at, name) {
        Some((p, true)) => f.err_bound(fi, p, name, 0),
        _ => f.out.why.push(format!("not followed: its binding `Err({name})` before {} was not found", ctx[fi].at(at))),
    }
    f.out.why.dedup();
    f.out
}

impl Follow<'_> {
    fn not_followed(&mut self, fi: usize, s: usize, e: usize, why: &str) {
        let src = &self.ctx[fi];
        let expr = flat_line(&src.text[s..e.max(s)]);
        self.out.why.push(format!("not followed: {why} « {expr} » at {}", src.at(s)));
    }

    /// The value bound by the `Err(name)` pattern at `p`: the `Result` it came from.
    fn err_bound(&mut self, fi: usize, p: usize, name: &str, depth: usize) {
        let ctx = self.ctx;
        let code = ctx[fi].code.as_str();
        let b = code.as_bytes();
        let Some(o) = code[..p].rfind("Err(").map(|i| i + 3) else {
            return self.not_followed(fi, p, p + name.len(), "no `Err(` before");
        };
        let c = closing(code, o);
        let (n, _) = trimmed(code, c + 1, code.len());
        let arm = code[n..].starts_with("=>") || b.get(n) == Some(&b'|') || word_at(code, n, "if");
        let scrutinee = if arm {
            enclosing_match(code, p)
        } else if b.get(n) == Some(&b'=') && b.get(n + 1) != Some(&b'=') {
            // `if let Err(x) = …{` or `let Err(x) = … else {`.
            let end = brace_at_depth0(code, n + 1, code.len()).unwrap_or(code.len());
            let end = code[n + 1..end].find(" else").map(|e| n + 1 + e).unwrap_or(end);
            Some(trimmed(code, n + 1, end))
        } else {
            None
        };
        match scrutinee {
            Some((s, e)) => self.producer(fi, s, e, depth),
            None => self.not_followed(fi, o - 3, c + 1, "a pattern the scan does not read"),
        }
    }

    /// A `Result`-valued expression: where its `Err` comes from.
    fn producer(&mut self, fi: usize, s: usize, e: usize, depth: usize) {
        let ctx = self.ctx;
        let code = ctx[fi].code.as_str();
        let b = code.as_bytes();
        let (mut s, mut e) = trimmed(code, s, e);
        loop {
            let t = &code[s..e];
            if let Some(r) = t.strip_suffix(".await") {
                (s, e) = trimmed(code, s, s + r.len());
            } else if t.starts_with('&') {
                (s, e) = trimmed(code, s + 1, e);
            } else if word_at(code, s, "async") {
                let r = t["async".len()..].trim_start();
                let r = r.strip_prefix("move").unwrap_or(r);
                (s, e) = trimmed(code, e - r.len(), e);
            } else {
                break;
            }
        }
        if s >= e {
            return;
        }
        let t = &code[s..e];
        if word_at(code, s, "match") {
            match match_arms(code, s, e) {
                Some(arms) => arms.into_iter().for_each(|(a, z)| self.producer(fi, a, z, depth)),
                None => self.not_followed(fi, s, e, "a `match` the scan does not read"),
            }
        } else if word_at(code, s, "if") {
            for (open, close) in if_blocks(code, s, e) {
                if let Some((a, z)) = block_tail(code, open, close) {
                    self.producer(fi, a, z, depth);
                }
            }
        } else if b[s] == b'{' && closing(code, s) + 1 == e {
            if let Some((a, z)) = block_tail(code, s, e - 1) {
                self.producer(fi, a, z, depth);
            }
        } else if t.bytes().all(ident_byte) {
            match let_bound(code, s, t) {
                Some((a, z)) => self.producer(fi, a, z, depth),
                None => self.not_followed(fi, s, e, "a value no `let` before binds"),
            }
        } else if b[e - 1] == b')' {
            let Some((name, receiver, (a, z))) = call_parts(code, s, e) else {
                return self.not_followed(fi, s, e, "an expression the scan does not read");
            };
            match name.as_str() {
                "Ok" | "Some" => {}
                "Err" => self.value(fi, a, z, depth),
                "map_err" | "ok_or_else" => self.closure_value(fi, a, z, depth),
                "ok_or" => self.value(fi, a, z, depth),
                "map" | "as_ref" | "as_deref" | "into" => match receiver {
                    Some((ra, rz)) => self.producer(fi, ra, rz, depth),
                    None => self.not_followed(fi, s, e, "a call without its receiver"),
                },
                "block_on" | "pin" => self.producer(fi, a, z, depth),
                _ => self.helper(fi, s, &name, Gives::ErrorText, depth),
            }
        } else {
            self.not_followed(fi, s, e, "an expression the scan does not read");
        }
    }

    /// The closure (or function) given to `map_err` or `ok_or_else`: the value it gives.
    fn closure_value(&mut self, fi: usize, s: usize, e: usize, depth: usize) {
        let ctx = self.ctx;
        let code = ctx[fi].code.as_str();
        let (s, e) = trimmed(code, s, e);
        let t = &code[s..e];
        let t2 = t.strip_prefix("move").map(str::trim_start).unwrap_or(t);
        let s2 = e - t2.len();
        if let Some(params) = t2.strip_prefix('|') {
            match params.find('|') {
                Some(bar) => self.value(fi, s2 + 1 + bar + 1, e, depth),
                None => self.not_followed(fi, s, e, "a closure the scan does not read"),
            }
        } else if t.bytes().all(|c| ident_byte(c) || c == b':') {
            // A function by its path: what it gives for the error.
            let name = t.rsplit("::").next().unwrap_or(t).to_string();
            if name == "doc_error_message" {
                self.out.read.push("doc_error_message (judged in its own function)".into());
            } else {
                self.helper(fi, s, &name, Gives::Sentence, depth);
            }
        } else {
            self.not_followed(fi, s, e, "a closure the scan does not read");
        }
    }

    /// A value that becomes the notice's text, or the error's: a sentence, or an error's own text.
    fn value(&mut self, fi: usize, s: usize, e: usize, depth: usize) {
        let ctx = self.ctx;
        let src = &ctx[fi];
        let (code, text) = (src.code.as_str(), src.text.as_str());
        let b = code.as_bytes();
        let (mut s, mut e) = trimmed(code, s, e);
        loop {
            let t = &code[s..e];
            let conv = [".to_string()", ".into()", ".to_owned()", ".clone()", ".as_str()", ".as_ref()"]
                .iter()
                .find(|c| t.ends_with(**c));
            if let Some(c) = conv {
                (s, e) = trimmed(code, s, e - c.len());
            } else if t.starts_with('&') || t.starts_with('*') {
                (s, e) = trimmed(code, s + 1, e);
            } else if t.starts_with("String::from(") && t.ends_with(')') {
                (s, e) = trimmed(code, s + "String::from(".len(), e - 1);
            } else {
                break;
            }
        }
        if s >= e {
            return;
        }
        let t = &code[s..e];
        // A sentence: one literal.
        if skip_literal(text.as_bytes(), s) == Some(e) && text[s..e].contains('"') {
            return;
        }
        if word_at(code, s, "match") {
            match match_arms(code, s, e) {
                Some(arms) => arms.into_iter().for_each(|(a, z)| self.value(fi, a, z, depth)),
                None => self.not_followed(fi, s, e, "a `match` the scan does not read"),
            }
        } else if word_at(code, s, "if") {
            for (open, close) in if_blocks(code, s, e) {
                if let Some((a, z)) = block_tail(code, open, close) {
                    self.value(fi, a, z, depth);
                }
            }
        } else if b[s] == b'{' && closing(code, s) + 1 == e {
            // A block gives its tail; what its statements write to the log is not the notice's.
            match block_tail(code, s, e - 1) {
                Some((a, z)) => self.value(fi, a, z, depth),
                None => self.not_followed(fi, s, e, "a block that gives no value"),
            }
        } else if t.bytes().all(ident_byte) {
            match (nearest_binding(code, s, t), let_bound(code, s, t)) {
                (Some((p, true)), _) => self.err_bound(fi, p, t, depth),
                (_, Some((a, z))) => self.value(fi, a, z, depth),
                _ if error_named(t) => self.out.why.push(format!("the value `{t}` at {}", src.at(s))),
                _ => self.not_followed(fi, s, e, "a value bound by nothing the scan reads"),
            }
        } else if b[e - 1] == b')' {
            let Some((name, _, (a, z))) = call_parts(code, s, e) else {
                return self.not_followed(fi, s, e, "an expression the scan does not read");
            };
            if name == "format" {
                self.format_args(fi, s, a, z, depth);
            } else if name == "doc_error_message" {
                self.out.read.push("doc_error_message (judged in its own function)".into());
            } else {
                self.helper(fi, s, &name, Gives::Sentence, depth);
            }
        } else {
            self.not_followed(fi, s, e, "an expression the scan does not read");
        }
    }

    /// A `format!` that makes the value: the same patterns as at a notice's own site.
    fn format_args(&mut self, fi: usize, at: usize, a: usize, z: usize, depth: usize) {
        let ctx = self.ctx;
        let src = &ctx[fi];
        let (lits, rest) = split_literals(&src.text[a..z]);
        let mut why = Vec::new();
        let mut follow = Vec::new();
        for lit in &lits {
            for (name, spec) in placeholders(lit) {
                if error_named(&name) {
                    why.push(format!("formats the placeholder {{{name}}} at {}", src.at(at)));
                } else if spec.contains('?') {
                    why.push(format!("formats the placeholder {{{name}:{spec}}} (an error's Debug form) at {}", src.at(at)));
                } else if !name.is_empty() && !name.starts_with(|c: char| c.is_ascii_digit()) && bound_by_err(&src.code, at, &name) {
                    follow.push(name);
                }
            }
        }
        for (name, then) in identifiers(&rest) {
            if then == "field" {
                continue;
            }
            if name.chars().all(|c| c.is_ascii_lowercase() || c == '_') && bound_by_err(&src.code, at, &name) {
                follow.push(name);
            } else if error_named(&name) && name != "e" {
                why.push(format!("formats the value `{name}` at {}", src.at(at)));
            }
        }
        self.out.why.extend(why);
        for name in follow {
            if let Some((p, true)) = nearest_binding(&ctx[fi].code, at, &name) {
                self.err_bound(fi, p, &name, depth);
            }
        }
    }

    /// The helper `name`, called at `at` in `ctx[fi]`: every function of that name the sources hold that gives
    /// what is asked, read.
    fn helper(&mut self, fi: usize, at: usize, name: &str, gives: Gives, depth: usize) {
        if depth >= FOLLOW_DEPTH {
            let w = format!("not followed: `{name}` at {} is deeper than {FOLLOW_DEPTH} helpers", self.ctx[fi].at(at));
            self.out.why.push(w);
            return;
        }
        let found = self.find_fns(name, gives);
        if found.is_empty() {
            let what = match gives {
                Gives::ErrorText => "whose error is text",
                Gives::Sentence => "that gives text",
            };
            let w = format!("not followed: no function `{name}` {what} in the sources read (called at {})", self.ctx[fi].at(at));
            self.out.why.push(w);
            return;
        }
        for (hf, fn_at, open, close) in found {
            if !self.seen.insert((hf, fn_at)) {
                continue;
            }
            self.out.read.push(format!("{name} ({})", self.ctx[hf].at(fn_at)));
            match gives {
                Gives::ErrorText => self.read_error_fn(hf, open, close, depth + 1),
                Gives::Sentence => self.read_sentence_fn(hf, open, close, depth + 1),
            }
        }
    }

    /// Every function named `name` with a body, whose result's error is text, or which gives text: (file, where
    /// `fn` stands, its body's braces).
    fn find_fns(&self, name: &str, gives: Gives) -> Vec<(usize, usize, usize, usize)> {
        let mut out = Vec::new();
        let pat = format!("fn {name}");
        for (fi, src) in self.ctx.iter().enumerate() {
            let code = src.code.as_str();
            let b = code.as_bytes();
            let mut from = 0;
            while let Some(at) = code[from..].find(&pat).map(|a| a + from) {
                from = at + pat.len();
                if !word_at(code, at, "fn") || b.get(at + pat.len()).is_some_and(|c| ident_byte(*c)) {
                    continue;
                }
                // The signature, up to its body (or a `;`: a declaration, no body).
                let mut depth = 0i32;
                let mut j = at;
                let mut open = None;
                while j < b.len() {
                    match b[j] {
                        b'(' | b'[' => depth += 1,
                        b')' | b']' => depth -= 1,
                        b'{' if depth == 0 => {
                            open = Some(j);
                            break;
                        }
                        b';' if depth == 0 => break,
                        _ => {}
                    }
                    j += 1;
                }
                let Some(open) = open else { continue };
                let sig = &code[at..open];
                let Some(arrow) = return_arrow(sig) else { continue };
                let ret = sig[arrow + 2..].split(" where ").next().unwrap_or("").trim().to_string();
                let ok = match gives {
                    Gives::ErrorText => result_error_type(&self.with_aliases(&ret)).is_some_and(|t| is_text_type(&t)),
                    Gives::Sentence => is_text_type(&ret),
                };
                if ok {
                    out.push((fi, at, open, closing(code, open)));
                }
            }
        }
        out
    }

    /// `ty` followed by the definition of each type alias it names that the sources hold.
    fn with_aliases(&self, ty: &str) -> String {
        let mut out = ty.to_string();
        for word in ty.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            if !word.starts_with(|c: char| c.is_ascii_uppercase()) {
                continue;
            }
            let pat = format!("type {word}");
            for src in self.ctx {
                let code = src.code.as_str();
                let mut from = 0;
                while let Some(at) = code[from..].find(&pat).map(|a| a + from) {
                    from = at + pat.len();
                    if word_at(code, at, "type") && !code.as_bytes().get(at + pat.len()).is_some_and(|c| ident_byte(*c)) {
                        if let Some(end) = code[at..].find(';') {
                            out.push(' ');
                            out.push_str(&code[at..at + end]);
                        }
                    }
                }
            }
        }
        out
    }

    /// A function whose result's error is text: every way its `Err` is made.
    fn read_error_fn(&mut self, fi: usize, open: usize, close: usize, depth: usize) {
        let ctx = self.ctx;
        let code = ctx[fi].code.as_str();
        let b = code.as_bytes();
        // `Err(…)` made (not matched).
        let mut from = open;
        while let Some(at) = code[from..close].find("Err(").map(|a| a + from) {
            from = at + 4;
            if at > 0 && (ident_byte(b[at - 1]) || b[at - 1] == b'.') {
                continue;
            }
            let o = at + 3;
            let c = closing(&code, o);
            let (n, _) = trimmed(&code, c + 1, close);
            let pattern = code[n..].starts_with("=>")
                || (b[n] == b'=' && b.get(n + 1) != Some(&b'='))
                || b[n] == b'|'
                || word_at(&code, n, "if")
                || code[o + 1..c].trim() == "_";
            if !pattern {
                self.value(fi, o + 1, c, depth);
            }
        }
        // `.map_err(…)`, `.ok_or_else(…)`, `.ok_or(…)`.
        for (call, closure) in [(".map_err(", true), (".ok_or_else(", true), (".ok_or(", false)] {
            let mut from = open;
            while let Some(at) = code[from..close].find(call).map(|a| a + from) {
                from = at + call.len();
                let o = at + call.len() - 1;
                let c = closing(&code, o);
                if closure {
                    self.closure_value(fi, o + 1, c, depth);
                } else {
                    self.value(fi, o + 1, c, depth);
                }
            }
        }
        // `…?`: the error of what it is put on.
        for q in open + 1..close {
            if b[q] != b'?' || b.get(q + 1).is_some_and(|c| c.is_ascii_alphabetic()) {
                continue;
            }
            let s = expr_start(&code, q, open + 1);
            let (s, mut e) = trimmed(&code, s, q);
            if code[s..e].ends_with(".await") {
                e -= ".await".len();
            }
            let (s, e) = trimmed(&code, s, e);
            let covered = b.get(e.wrapping_sub(1)) == Some(&b')')
                && call_parts(&code, s, e).is_some_and(|(n, _, _)| ["map_err", "ok_or", "ok_or_else"].contains(&n.as_str()));
            if s < e && !covered {
                self.producer(fi, s, e, depth);
            }
        }
        // What it gives: its tail and each `return`.
        self.returns(fi, open, close, depth, true);
    }

    /// A function that gives text: each value it gives.
    fn read_sentence_fn(&mut self, fi: usize, open: usize, close: usize, depth: usize) {
        self.returns(fi, open, close, depth, false);
    }

    fn returns(&mut self, fi: usize, open: usize, close: usize, depth: usize, result: bool) {
        let ctx = self.ctx;
        let code = ctx[fi].code.as_str();
        let b = code.as_bytes();
        let mut spans = Vec::new();
        if let Some(t) = block_tail(&code, open, close) {
            spans.push(t);
        }
        let mut from = open;
        while let Some(at) = code[from..close].find("return").map(|a| a + from) {
            from = at + 6;
            if !word_at(&code, at, "return") {
                continue;
            }
            let mut depth0 = 0i32;
            let mut j = at + 6;
            while j < close {
                match b[j] {
                    b'(' | b'[' | b'{' => depth0 += 1,
                    b')' | b']' | b'}' if depth0 == 0 => break,
                    b')' | b']' | b'}' => depth0 -= 1,
                    b';' | b',' if depth0 == 0 => break,
                    _ => {}
                }
                j += 1;
            }
            spans.push(trimmed(code, at + 6, j));
        }
        for (s, e) in spans {
            if s < e {
                if result {
                    self.producer(fi, s, e, depth);
                } else {
                    self.value(fi, s, e, depth);
                }
            }
        }
    }
}

/// Where `->` stands in a signature, outside its parentheses.
fn return_arrow(sig: &str) -> Option<usize> {
    let b = sig.as_bytes();
    let mut depth = 0i32;
    for i in 0..b.len().saturating_sub(1) {
        match b[i] {
            b'(' => depth += 1,
            b')' => depth -= 1,
            b'-' if depth == 0 && b[i + 1] == b'>' => return Some(i),
            _ => {}
        }
    }
    None
}

fn flat_line(s: &str) -> String {
    let f = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if f.chars().count() > 160 {
        format!("{}\u{2026}", f.chars().take(160).collect::<String>())
    } else {
        f
    }
}

/// The production files of the shell's source, by their path under `src`.
fn production_files() -> Vec<(String, String)> {
    production_files_under(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"))
}

/// The production files under `root` (every `.rs` file whose name does not end in `tests.rs`), by their path under
/// it.
fn production_files_under(root: &std::path::Path) -> Vec<(String, String)> {
    let root = root.to_path_buf();
    let mut out = Vec::new();
    let mut dirs = vec![root.clone()];
    while let Some(d) = dirs.pop() {
        let mut entries: Vec<_> = std::fs::read_dir(&d).expect("the source folder reads").flatten().map(|e| e.path()).collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                dirs.push(p);
                continue;
            }
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if !name.ends_with(".rs") || name.ends_with("tests.rs") {
                continue;
            }
            let rel = p.strip_prefix(&root).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            out.push((rel, std::fs::read_to_string(&p).expect("a source file reads")));
        }
    }
    out.sort();
    out
}

/// RD1: « for the others, a scan of the shell's source finds no error value formatted into a notice's text, with
/// the list of what it read ». The documents' fallback sentence, « The document couldn't be saved (…) », is read
/// in its own function, which every document notice goes through.
#[test]
fn rd1_scan_no_error_value_is_formatted_into_a_notices_text() {
    let files = production_files();
    // The sources a value bound by `Err(..)` is followed into: the shell's, and those of the crates its notices'
    // helpers call into, the document service (`sovereign-docs`) and the shell's host of it (`docs_host.rs`).
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut ctx: Vec<Src> = files.iter().map(|(f, src)| Src::new(f, src)).collect();
    for (f, src) in production_files_under(&crates.join("sovereign-docs/src")) {
        ctx.push(Src::new(&format!("sovereign-docs/src/{f}"), &src));
    }
    let docs_host_src = std::fs::read_to_string(crates.join("sovereign-ai/src/docs_host.rs")).expect("docs_host.rs reads");
    ctx.push(Src::new("sovereign-ai/src/docs_host.rs", &docs_host_src));
    let mut sites = Vec::new();
    for fi in 0..files.len() {
        sites.extend(notice_sites(&ctx, fi));
    }
    // The documents' fallback, in `sovereign-ai`.
    let docs_host_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../sovereign-ai/src/docs_host.rs");
    let docs_host = std::fs::read_to_string(&docs_host_path).expect("docs_host.rs reads");
    let at = docs_host.find("fn doc_error_message").expect("the documents' fallback, `doc_error_message`, is in docs_host.rs");
    let open = at + docs_host[at..].find('{').expect("its body");
    let body = &docs_host[open..=closing(&docs_host, open).min(docs_host.len() - 1)];
    let (lits, _) = split_literals(body);
    let mut fallback = Vec::new();
    for lit in &lits {
        for (name, spec) in placeholders(lit) {
            if error_named(&name) || name == "other" || spec.contains('?') {
                fallback.push(format!("the placeholder {{{name}}} in « {} »", lit.trim_matches('"')));
            }
        }
    }
    let read: Vec<String> = files.iter().map(|(f, _)| f.clone()).collect();
    println!(
        "RD1's scan read {} production files of crates/sovereign-shell/src and the documents' fallback \
         (crates/sovereign-ai/src/docs_host.rs, doc_error_message): {}",
        read.len(),
        read.join(", ")
    );
    println!(
        "RD1's scan follows a value bound by Err(..) into {} files: those, the production files of \
         crates/sovereign-docs/src and crates/sovereign-ai/src/docs_host.rs",
        ctx.len()
    );
    println!("RD1's scan read {} calls that set a notice ({}):", sites.len(), NOTICE_CALLS.join(", "));
    for s in &sites {
        println!("  {}:{}  {}", s.file, s.line, s.call);
        if !s.followed.is_empty() {
            println!("      followed: {}", s.followed.join(", "));
        }
    }
    let mut listed: Vec<String> =
        sites.iter().filter(|s| !s.why.is_empty()).map(|s| format!("{}:{}: {}  ({})", s.file, s.line, s.call, s.why.join("; "))).collect();
    if !fallback.is_empty() {
        listed.push(format!("sovereign-ai/src/docs_host.rs: doc_error_message formats the error it was given: {}", fallback.join("; ")));
    }
    assert!(sites.len() > 30, "setup: the scan finds the shell's notices (it found {})", sites.len());
    assert!(
        listed.is_empty(),
        "RD1: {} of the {} notice sites read (and the documents' fallback) format an error's own text into the notice:\n{}",
        listed.len(),
        sites.len(),
        listed.join("\n")
    );
}

/// The scan's own reading, on a few lines whose answer is known: what it lists and what it leaves.
#[test]
fn rd1_scan_reads_what_it_should() {
    let src = r#"
fn a(&mut self) {
    match x() {
        Ok(e) => self.set_notice("Trash emptied", &emptied(e)),
        Err(e) => self.set_notice("Delete failed", &e.to_string()),
    }
    if let Err(e) = y() {
        self.set_notice("Not saved", &format!("The pin couldn't be saved: {e}"));
    }
    if let Some((name, e)) = z() {
        self.set_notice("Not moved", &words(name, &e.target));
    }
    self.set_notice("Blocked", &format!("Won't load this address.\n{reason}"));
    self.set_notice("Set-up incomplete", &format!("Not saved:\n{}", setup_errors.join("\n")));
    self.set_notice("Not restored", &sovereign_ai::docs_host::doc_error_message(&e));
    self.set_notice("Plain", "Nothing to see.");
}
#[cfg(test)]
mod tests {
    fn t() { app.set_notice("x", &e.to_string()); }
}
"#;
    let ctx = [Src::new("probe.rs", src)];
    let sites = notice_sites(&ctx, 0);
    let listed: Vec<usize> = sites.iter().filter(|s| !s.why.is_empty()).map(|s| s.line).collect();
    let all: Vec<usize> = sites.iter().map(|s| s.line).collect();
    assert_eq!(all, vec![4, 5, 8, 11, 13, 14, 15, 16], "the scan reads each call, and none in a test module");
    assert_eq!(listed, vec![5, 8, 14], "the scan lists the error's text (bare, through a method, as a placeholder, a list of errors) and only it");

    // A value bound by `Err(..)` is followed to the helper that produced it, and that helper's `Err` sentences are
    // read: a helper that gives only sentences (a literal, a `format!` with no error in it, another helper that does
    // the same, the error itself written to the log only) passes; one that formats its error into its `Err` is
    // listed, with where it does it; one the scan cannot find is listed, as not followed.
    let src = r#"
fn b(&mut self) {
    match self.rt.block_on(crate::probe::sentences_only(&docs)) {
        Ok(()) => {}
        Err(msg) => self.set_notice("Not done", &msg),
    }
    let r = self.rt.block_on(view.formats_its_error(&docs));
    match r {
        Ok(()) => {}
        Err(msg) => self.set_notice("Not emptied", &msg),
    }
    if let Err(reason) = nowhere_to_be_found(&docs) {
        self.set_notice("Not moved", &reason);
    }
}
async fn sentences_only(docs: &Docs) -> Result<(), String> {
    if docs.locked() {
        return Err("The workspace is locked. Nothing was done.".into());
    }
    let n = docs.count().await.map_err(|e| {
        tracing::warn!("the documents couldn't be counted: {e}");
        "The documents couldn't be counted. Nothing was done.".to_string()
    })?;
    nothing_to_do(n)?;
    Err(format!("{n} documents were left as they were."))
}
fn nothing_to_do(n: usize) -> Result<(), String> {
    if n == 0 {
        Err("There is nothing to do.".to_string())
    } else {
        Ok(())
    }
}
async fn formats_its_error(&mut self, docs: &Docs) -> Result<(), String> {
    match docs.purge().await {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("The trash couldn't be emptied: {e}")),
    }
}
"#;
    let ctx = [Src::new("probe-follow.rs", src)];
    let sites = notice_sites(&ctx, 0);
    let all: Vec<usize> = sites.iter().map(|s| s.line).collect();
    assert_eq!(all, vec![5, 10, 13], "the scan reads each call");
    let at = |line: usize| sites.iter().find(|s| s.line == line).expect("the site is read");
    let passes = at(5);
    assert!(passes.why.is_empty(), "a helper that gives only sentences passes: {:?}", passes.why);
    for helper in ["sentences_only", "nothing_to_do"] {
        assert!(passes.followed.iter().any(|f| f.starts_with(helper)), "the scan followed `{helper}`: {:?}", passes.followed);
    }
    let formats = at(10);
    assert!(
        formats.why.iter().any(|w| w.contains("{e}") && w.contains("probe-follow.rs:37")),
        "a helper that formats its error into its Err is listed, with the line that does it: {:?}",
        formats.why
    );
    assert!(formats.followed.iter().any(|f| f.starts_with("formats_its_error")), "the scan followed `formats_its_error`: {:?}", formats.followed);
    let lost = at(13);
    assert!(
        lost.why.iter().any(|w| w.contains("not followed") && w.contains("nowhere_to_be_found")),
        "a helper the scan cannot find is listed, as not followed: {:?}",
        lost.why
    );
}

// ======================================================================= RD1: the seams

/// A data folder for the shells these tests build without `lanes_tests::lanes`.
fn ensure_test_data_dir() {
    static DIR: OnceLock<std::path::PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        if let Some(d) = std::env::var_os("SOVEREIGN_DATA_DIR") {
            return d.into();
        }
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or_default();
        let d = std::env::temp_dir().join(format!("sov-c-read-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::env::set_var("SOVEREIGN_DATA_DIR", &d);
        d
    });
}

/// The store of the seams: an in-memory store under the document service suite's `FaultyDb`, under the encrypted
/// layer the shell uses (copied from `c5_history_desktop_tests.rs`).
async fn faulty_store(tag: &str) -> (Arc<FaultyDb>, Arc<EncryptedGraphDB>) {
    let raw = Arc::new(SurrealGraphDB::new(StorageMode::Memory).await.expect("memory store"));
    raw.connect().await.expect("connect");
    raw.init_schema().await.expect("schema");
    let faulty = Arc::new(FaultyDb::new(raw.clone() as Arc<dyn GraphDB>));
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir();
    let kdb = |s: &str| {
        Arc::new(tokio::sync::RwLock::new(KeyDatabase::new(
            dir.join(format!("c-read-{}-{nanos}-{seq}-{tag}-{s}.db", std::process::id())),
        )))
    };
    let mk = MasterKey::generate();
    let edb = Arc::new(EncryptedGraphDB::new(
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
    (faulty, edb)
}

/// A shell unlocked on the faulty store, with one thread.
struct Fh {
    app: App,
    faulty: Arc<FaultyDb>,
    store: Arc<EncryptedGraphDB>,
    thread: String,
}

impl Drop for Fh {
    fn drop(&mut self) {
        shut_runtime(&mut self.app);
    }
}

fn fh(tag: &str) -> Fh {
    ensure_test_data_dir();
    let mut app = App::new();
    app.test_view = Some((W, H));
    let (faulty, store) = app.rt.block_on(faulty_store(tag));
    let thread = app.rt.block_on(store.create_thread(Thread::new("Lane".into(), String::new()))).unwrap().id_string().unwrap();
    app.account_key = Some(testing::account_key());
    app.db = Some(store.clone() as Arc<dyn GraphDB>);
    app.persona = Some(sovereign_core::auth::PersonaKind::Primary);
    app.install_document_service(store.clone());
    if let Some(task) = app.migration_task.take() {
        let _ = app.rt.block_on(task);
    }
    app.locked = false;
    app.load_workspace_now();
    frames(&mut app, 2);
    Fh { app, faulty, store, thread }
}

/// FaultyDb's error text: « injected read failure at {method} ».
const STORE_MARK: &str = "injected read failure";

/// RD1: the notice shown says what failed in its sentence (`sentence`, when given) and never `mark`: not as said,
/// not in any text the next frame draws, not in any name of the tree.
fn notice_without(app: &mut App, what: &str, mark: &str, sentence: Option<&str>) {
    let Some((title, body)) = app.notice.as_ref().map(|n| n.said.clone()) else {
        panic!("RD1, {what}: setup: a notice is shown after the failure")
    };
    let mut wrong = Vec::new();
    if title.contains(mark) || body.contains(mark) {
        wrong.push(format!("the notice holds the error's own text « {mark} »: « {title} » / « {body} »"));
    }
    if let Some(s) = sentence {
        if !body.contains(s) {
            wrong.push(format!("the notice's body does not say « {s} »: « {body} »"));
        }
    }
    app.build_scene(W, H);
    crate::text::take_drawn();
    app.build_scene(W, H);
    for d in crate::text::take_drawn() {
        if d.text.contains(mark) {
            wrong.push(format!("a text drawn holds the error's own text: « {} »", d.text));
        }
    }
    let up = app.build_a11y_tree();
    for (id, _) in &up.nodes {
        let s = crate::a11y_spoken::spoken_name(&up.nodes, *id);
        if s.contains(mark) {
            wrong.push(format!("a name in the tree holds the error's own text: « {s} »"));
        }
    }
    assert!(wrong.is_empty(), "RD1, {what}:\n{}", wrong.join("\n"));
}

/// RD1: « Remove from list » on a previous value, with the store refusing the removal.
#[test]
fn rd1_seam_a_previous_value_that_cannot_be_removed_says_so_without_the_stores_error() {
    let mut h = fh("rd1-pv");
    let t = h.app.rt.block_on(h.store.create_thread(Thread::new("Alpha".into(), String::new()))).unwrap().id_string().unwrap();
    h.app.rt.block_on(h.store.stash_row_recovery(&t, "thread", "Y2lwaGVy", "bm9uY2U=", "peer-laptop-01")).expect("a previous value");
    open(&mut h.app, WindowKind::PreviousValues);
    h.faulty.fail_named(&["resolve_row_recovery"]);
    letter(&mut h.app, "x");
    notice_without(&mut h.app, "a previous value that cannot be removed", STORE_MARK, Some("The item could not be removed from the list"));
}

/// RD1: « Delete » on a personal-data record, with the store refusing the deletion.
#[test]
fn rd1_seam_a_personal_data_record_that_cannot_be_deleted_says_so_without_the_stores_error() {
    let mut h = fh("rd1-pii");
    let key = h.app.account_key.clone().expect("the session's account key");
    let (enc, nonce) = EncryptedBlob::encrypt_str("value-0", &key).expect("sealed").into_pair();
    let rec = PiiRecord {
        id: None,
        kind: PiiKind::Email,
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
    let id = h.app.rt.block_on(h.store.create_pii_record(rec)).expect("a record").id_string().expect("its id");
    h.faulty.fail_named(&["soft_delete_pii_record"]);
    h.app.delete_pii(&id);
    notice_without(&mut h.app, "a record that cannot be deleted", STORE_MARK, Some("The record couldn't be deleted"));
}

/// RD1: a card's pin, with the store refusing it.
#[test]
fn rd1_seam_a_pin_that_cannot_be_saved_says_so_without_the_stores_error() {
    let mut h = fh("rd1-pin");
    let docs = h.app.docs.clone().expect("unlocked");
    let id = h.app.rt.block_on(docs.create(new_user_document("Pinned note", &h.thread, "text"))).expect("a document").id;
    h.app.load_workspace_now();
    h.faulty.fail_named(&["set_document_pinned"]);
    h.app.toggle_pin(&id);
    notice_without(&mut h.app, "a pin that cannot be saved", STORE_MARK, Some("The pin couldn't be saved"));
}

/// RD1: « Use this version » in History, with the store refusing the writes a restore makes. The notice goes
/// through the documents' fallback sentence when the error is the store's.
#[test]
fn rd1_seam_a_version_that_cannot_be_restored_says_so_without_the_stores_error() {
    let mut h = fh("rd1-restore");
    let docs = h.app.docs.clone().expect("unlocked");
    let id = h.app.rt.block_on(docs.create(new_user_document("Versioned note", &h.thread, "first text"))).expect("a document").id;
    h.app.rt.block_on(h.store.commit_document(&id, "First")).expect("a version");
    let base = h.app.rt.block_on(docs.read(&id)).unwrap().revision;
    let edit = Edit {
        base,
        title: None,
        content: Some(EditContent::PlainText("second text".into())),
        origin: Origin::Assistant,
        explicit: false,
        pasted_tokens: vec![],
    };
    h.app.rt.block_on(docs.save(&id, edit)).expect("a second text");
    h.app.rt.block_on(h.store.commit_document(&id, "Second")).expect("a second version");
    h.app.load_workspace_now();
    h.app.open_history(&id, "Versioned note");
    assert!(top_kind(&h.app) == Some(WindowKind::History), "setup: History opens");
    frames(&mut h.app, 2);
    let last = match &h.app.windows.last().unwrap().content {
        WindowContent::History(hp) => hp.commits.len() - 1,
        _ => unreachable!(),
    };
    for _ in 0..=last {
        h.app.history_key(&Key::Named(NamedKey::ArrowDown));
    }
    h.faulty.fail_named(&[
        "restore_document",
        "restore_document_state",
        "update_document",
        "update_document_fields",
        "insert_commit",
        "commit_document",
        "set_document_content_encryption",
        "set_document_title_encryption",
    ]);
    h.app.history_key(&Key::Named(NamedKey::Enter));
    notice_without(&mut h.app, "a version that cannot be restored", STORE_MARK, None);
}

/// RD1: deleting a model file the system refuses to remove (a folder stands where the file is expected). The
/// notice had no sentence: it says « The model file couldn't be deleted. ».
#[test]
fn rd1_seam_a_model_file_that_cannot_be_deleted_says_so_without_the_systems_error() {
    let mut f = fx("rd1-model");
    let dir = tempfile::tempdir().expect("a folder for the models");
    std::fs::write(dir.path().join("alpha-router.gguf"), b"not a real model").unwrap();
    std::fs::write(dir.path().join("bravo-reasoning.gguf"), b"not a real model").unwrap();
    let stuck = dir.path().join("zulu-stuck.gguf");
    std::fs::create_dir(&stuck).expect("a folder in the file's place");
    let mark = std::fs::remove_file(&stuck).expect_err("setup: the system refuses to remove a folder as a file").to_string();
    f.l.app.ai_config.model_dir = dir.path().to_string_lossy().to_string();
    f.l.app.ai_config.router_model = "alpha-router.gguf".into();
    f.l.app.ai_config.reasoning_model = "bravo-reasoning.gguf".into();
    f.keep.push(Box::new(dir));
    f.app().delete_model("zulu-stuck.gguf");
    notice_without(f.app(), "a model file that cannot be deleted", &mark, Some(MODEL_NOT_DELETED));
}

// ======================================================================= RD2 and RD3: a document

/// A document of forty short lines, one run each.
fn doc_lines() -> Vec<String> {
    (1..=40).map(|i| format!("Line {i:02} of the field notes.")).collect()
}

const DOC_TITLE: &str = "Field notes, whole";

/// A shell with the document open on top, at `bounds`, at UI scale `ui` on a view of `W`×`H` physical pixels.
fn doc_open(what: &str, ui: f64, bounds: Rect) -> Fx {
    let mut f = fx(what);
    let docs = f.l.docs();
    let text = doc_lines().join("\n");
    let id = f.l.app.rt.block_on(docs.create(new_user_document(DOC_TITLE, &f.l.threads[0], &text))).unwrap().id;
    f.l.app.load_workspace_now();
    let ci = f.l.app.cards.iter().position(|c| c.id == id).expect("its card");
    f.l.app.open_doc_window(ci);
    assert!(top_kind(&f.l.app) == Some(WindowKind::Doc), "setup: the document opens on top");
    let i = f.l.app.windows.len() - 1;
    f.l.app.windows[i].bounds = bounds;
    view_at(&mut f.l.app, ui);
    f
}

fn view_at(app: &mut App, ui: f64) {
    app.scale = 1.0;
    app.ui_scale = ui;
    app.test_view = Some((W / ui, H / ui));
    for _ in 0..3 {
        app.v2_frame();
        app.build_scene(W / ui, H / ui);
    }
}

fn pane(app: &mut App) -> &mut super::editor_v2::EditorPane {
    match &mut app.windows.last_mut().expect("a window").content {
        WindowContent::Doc(d) => d.editor_pane_mut().expect("the document window holds the editor"),
        _ => panic!("the document is on top"),
    }
}

/// What a screen reader's adapter holds after each frame: every update the shell gave, applied in order (the
/// shell's tree, then the editor's).
#[derive(Default)]
struct Held {
    nodes: HashMap<NodeId, Node>,
    root: Option<NodeId>,
    focus: Option<NodeId>,
}

impl Held {
    /// The shell's updates of one frame, applied; the tree as the adapter holds it, its reachable nodes only.
    fn take(&mut self, app: &mut App) -> TreeUpdate {
        let mut ups = vec![app.build_a11y_tree()];
        ups.extend(app.a11y_frame_updates());
        for u in ups {
            if let Some(t) = &u.tree {
                self.root = Some(t.root);
            }
            for (id, n) in u.nodes {
                self.nodes.insert(id, n);
            }
            self.focus = Some(u.focus);
        }
        let root = self.root.expect("a tree root");
        let mut out = Vec::new();
        let mut stack = vec![root];
        let mut seen = std::collections::HashSet::new();
        while let Some(id) = stack.pop() {
            if !seen.insert(id) {
                continue;
            }
            if let Some(n) = self.nodes.get(&id) {
                for c in n.children().iter().rev() {
                    stack.push(*c);
                }
                out.push((id, n.clone()));
            }
        }
        let focus = self.focus.filter(|f| seen.contains(f)).unwrap_or(root);
        TreeUpdate { nodes: out, tree: Some(accesskit::Tree::new(root)), tree_id: TreeId::ROOT, focus }
    }
}

/// The boxes a screen reader's adapter reads, in physical pixels: (role, label, value, box), for every node.
fn boxes(up: TreeUpdate) -> Vec<(Role, String, String, Option<accesskit::Rect>)> {
    let tree = accesskit_consumer::Tree::new(up, true);
    let state = tree.state();
    let mut out = Vec::new();
    let mut stack = vec![state.root()];
    while let Some(n) = stack.pop() {
        out.push((n.role(), n.label().unwrap_or_default(), n.value().unwrap_or_default(), n.bounding_box()));
        for c in n.children() {
            stack.push(c);
        }
    }
    out
}

fn inside_ak(outer: accesskit::Rect, p: Point, slack: f64) -> bool {
    p.x >= outer.x0 - slack && p.x <= outer.x1 + slack && p.y >= outer.y0 - slack && p.y <= outer.y1 + slack
}

/// The byte offset of line `k` in the document's text.
fn line_offset(k: usize) -> usize {
    doc_lines().iter().take(k).map(|l| l.len() + 1).sum()
}

/// Where the editor draws its caret, in physical pixels (the caret placed by the caller): its centre and height.
fn caret_at(app: &mut App, ui: f64) -> (Point, f64) {
    let p = pane(app);
    let area = p.editor_rect;
    let c = p.editor.caret_rect().expect("the editor draws a caret");
    let centre = Point::new((area.x0 + (c.x0 + c.x1) * 0.5) * ui, (area.y0 + (c.y0 + c.y1) * 0.5) * ui);
    (centre, (c.y1 - c.y0) * ui)
}

/// Puts the body's caret inside line `k`.
fn caret_in_line(app: &mut App, ui: f64, k: usize) {
    let p = pane(app);
    let block = p.editor.document().blocks()[0].id();
    p.editor.set_selection(sovereign_editor::Selection::caret(sovereign_editor::Position { block, offset: line_offset(k) + 2 }));
    view_at(app, ui);
}

/// RD2: « The document's nodes in the tree (its title, its text, each run of text) carry the bounds where they are
/// drawn, at the UI scale »; tested at UI scales 1.0 and 1.5, for the title and the first four lines.
#[test]
fn rd2_a_documents_title_text_and_runs_carry_bounds_where_they_are_drawn_at_two_ui_scales() {
    let mut wrong = Vec::new();
    for ui in [1.0, 1.5] {
        let mut f = doc_open(&format!("rd2-bounds-{ui}"), ui, Rect::new(60.0, 40.0, 560.0, 380.0));
        let mut held = Held::default();
        // The title.
        {
            let p = pane(f.app());
            p.editor.focus_title();
            p.editor.set_title_selection(2, 2);
        }
        view_at(f.app(), ui);
        let (c, ch) = caret_at(f.app(), ui);
        let b = boxes(held.take(f.app()));
        match b.iter().find(|(r, l, v, _)| matches!(r, Role::TextInput | Role::Heading) && (l == "Title" || v == DOC_TITLE || l == DOC_TITLE)) {
            None => wrong.push(format!("UI scale {ui}: the title's node is not in the tree")),
            Some((_, _, _, None)) => wrong.push(format!("UI scale {ui}: the title's node carries no bounds")),
            Some((_, _, _, Some(r))) if !inside_ak(*r, c, 1.0) || (r.y1 - r.y0) > 3.0 * ch => {
                wrong.push(format!("UI scale {ui}: the title's bounds {r:?} are not where its text is drawn (its caret at {c:?}, {ch:.1} high)"))
            }
            _ => {}
        }
        // The text and each run in view.
        for k in 0..4 {
            caret_in_line(f.app(), ui, k);
            let (c, ch) = caret_at(f.app(), ui);
            let b = boxes(held.take(f.app()));
            let line = &doc_lines()[k];
            match b.iter().find(|(r, _, v, _)| *r == Role::TextRun && v.starts_with(line.as_str())) {
                None => wrong.push(format!("UI scale {ui}: no run holds « {line} »")),
                Some((_, _, _, None)) => wrong.push(format!("UI scale {ui}: the run « {line} » carries no bounds")),
                Some((_, _, _, Some(r))) if !inside_ak(*r, c, 1.0) || (r.y1 - r.y0) > 3.0 * ch => wrong.push(format!(
                    "UI scale {ui}: the run « {line} »'s bounds {r:?} are not where it is drawn (the caret inside it at {c:?}, {ch:.1} high)"
                )),
                _ => {}
            }
            let text = b.iter().find(|(r, l, _, _)| matches!(r, Role::MultilineTextInput | Role::Document) || (*r == Role::TextInput && l != "Title"));
            match text {
                None => wrong.push(format!("UI scale {ui}: the document's text node is not in the tree")),
                Some((_, _, _, None)) => wrong.push(format!("UI scale {ui}: the document's text node carries no bounds")),
                Some((_, _, _, Some(r))) if !inside_ak(*r, c, 1.0) => {
                    wrong.push(format!("UI scale {ui}: the text's bounds {r:?} do not hold line {} where it is drawn ({c:?})", k + 1))
                }
                _ => {}
            }
        }
    }
    wrong.dedup();
    assert!(wrong.is_empty(), "RD2:\n{}", wrong.join("\n"));
}

/// RD2: « a run scrolled out of the window has bounds where it would be drawn, outside the window ».
#[test]
fn rd2_a_run_scrolled_out_has_bounds_outside_the_window() {
    let mut wrong = Vec::new();
    for ui in [1.0, 1.5] {
        let bounds = Rect::new(60.0, 40.0, 560.0, 380.0);
        let mut f = doc_open(&format!("rd2-out-{ui}"), ui, bounds);
        let mut held = Held::default();
        let b = boxes(held.take(f.app()));
        let last = doc_lines().last().cloned().unwrap();
        let window = accesskit::Rect { x0: bounds.x0 * ui, y0: bounds.y0 * ui, x1: bounds.x1 * ui, y1: bounds.y1 * ui };
        match b.iter().find(|(r, _, v, _)| *r == Role::TextRun && v.starts_with(last.as_str())) {
            None => wrong.push(format!("UI scale {ui}: no run holds « {last} »")),
            Some((_, _, _, None)) => wrong.push(format!("UI scale {ui}: the run « {last} », scrolled out, carries no bounds")),
            Some((_, _, _, Some(r))) => {
                let meets = r.x0 < window.x1 && r.x1 > window.x0 && r.y0 < window.y1 && r.y1 > window.y0;
                if meets {
                    wrong.push(format!("UI scale {ui}: the run « {last} », scrolled out, has bounds {r:?} that meet the window {window:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "RD2:\n{}", wrong.join("\n"));
}

/// RD3, a document: « scroll into view » on the run of its last line, out of view, scrolls the text until it is
/// wholly in the editor's area; the caret and the tree's focus stay where they were.
#[test]
fn rd3_scroll_into_view_in_a_document() {
    let ui = 1.0;
    let mut f = doc_open("rd3-doc", ui, Rect::new(60.0, 40.0, 560.0, 380.0));
    let mut held = Held::default();
    let up = held.take(f.app());
    let last = doc_lines().last().cloned().unwrap();
    let run = up
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::TextRun && n.value().is_some_and(|v| v.starts_with(last.as_str())))
        .map(|(id, n)| (*id, n.supports_action(Action::ScrollIntoView)))
        .unwrap_or_else(|| panic!("setup: a run holds « {last} »"));
    let (focus, selection, scroll) = (up.focus, pane(f.app()).editor.selection(), pane(f.app()).editor.scroll_offset());
    let area = pane(f.app()).editor_rect;
    f.app().a11y_action(ActionRequest { action: Action::ScrollIntoView, target_tree: TreeId::ROOT, target_node: run.0, data: None });
    view_at(f.app(), ui);
    let after = held.take(f.app());
    let mut wrong = Vec::new();
    if !run.1 {
        wrong.push(format!("the run « {last} » carries no « scroll into view »"));
    }
    if pane(f.app()).editor.scroll_offset() <= scroll {
        wrong.push("« scroll into view » on the last line did not scroll the text".to_string());
    }
    let b = boxes(after.clone());
    match b.iter().find(|(r, _, v, _)| *r == Role::TextRun && v.starts_with(last.as_str())).and_then(|x| x.3) {
        Some(r) if r.y0 >= area.y0 * ui - 1.0 && r.y1 <= area.y1 * ui + 1.0 => {}
        other => wrong.push(format!("the run « {last} » is not wholly in the editor's area {area:?} after the action: its bounds {other:?}")),
    }
    if after.focus != focus {
        wrong.push(format!("the tree's focus moved: {:?} to {:?}", focus, after.focus));
    }
    if pane(f.app()).editor.selection() != selection {
        wrong.push("the caret moved".to_string());
    }
    assert!(wrong.is_empty(), "RD3, a document:\n{}", wrong.join("\n"));
}

// ======================================================================= RD3: the windows

/// One window, for RD3: its rows' nodes, the one acted on, the text drawn for it, where its list is drawn, and its
/// choice as its panel holds it.
struct Sv<'a> {
    what: &'a str,
    /// The role of the rows' nodes (any role when `None`).
    role: Option<Role>,
    /// Whether a row's node is found by a name that holds the given words, rather than equals them.
    holds: bool,
    /// The rows' names (each must carry « scroll into view »).
    rows: Vec<String>,
    /// The row acted on, out of view first.
    target: String,
    /// The text drawn for that row.
    witness: String,
    area: Box<dyn Fn(&App) -> (f64, f64) + 'a>,
    choice: Box<dyn Fn(&App) -> String + 'a>,
}

/// RD3 on one window: « scroll into view » on a node out of view brings it wholly in, and changes neither the
/// choice nor the focus; each node of the scrolled part carries the action.
fn scroll_into_view(app: &mut App, c: &Sv) {
    let t = T::of(app);
    let (top, bottom) = (c.area)(app);
    assert!(
        drawn_between(app, &c.witness, top, bottom).is_err(),
        "RD3, {}: setup: « {} » is out of view before the action (drawn at {:?}, the list from {top:.1} to {bottom:.1})",
        c.what,
        c.witness,
        drawn(app, &c.witness)
    );
    let target = t.find(c.role, &c.target, c.holds).unwrap_or_else(|| panic!("RD3, {}: setup: the row « {} » is in the tree:\n{}", c.what, c.target, t.dump()));
    let mut wrong = Vec::new();
    let missing: Vec<String> = c
        .rows
        .iter()
        .filter(|r| t.find(c.role, r, c.holds).is_none_or(|id| !t.carries(id, Action::ScrollIntoView)))
        .cloned()
        .collect();
    if !missing.is_empty() {
        wrong.push(format!("{} of {} rows carry no « scroll into view »: {missing:?}", missing.len(), c.rows.len()));
    }
    let (focus, choice) = (t.focused(), (c.choice)(app));
    sr(app, target, Action::ScrollIntoView);
    let (top, bottom) = (c.area)(app);
    if let Err(e) = drawn_between(app, &c.witness, top, bottom) {
        wrong.push(format!("after « scroll into view » on « {} »: {e}", c.target));
    }
    let t2 = T::of(app);
    if t2.focused() != focus {
        wrong.push(format!("the tree's focus moved: {focus:?} to {:?}", t2.focused()));
    }
    let now = (c.choice)(app);
    if now != choice {
        wrong.push(format!("the chosen row changed: {choice} to {now}"));
    }
    assert!(wrong.is_empty(), "RD3, {}:\n{}\n{}", c.what, wrong.join("\n"), t2.dump());
}

/// RD3 and C-REACH: a screen reader's Focus on a row out of view brings it wholly into view.
fn focus_brings_in(app: &mut App, c: &Sv) {
    let t = T::of(app);
    let (top, bottom) = (c.area)(app);
    assert!(drawn_between(app, &c.witness, top, bottom).is_err(), "RD3, {}: setup: « {} » is out of view first", c.what, c.witness);
    let target = t.find(c.role, &c.target, c.holds).unwrap_or_else(|| panic!("RD3, {}: setup: the row « {} » is in the tree:\n{}", c.what, c.target, t.dump()));
    sr(app, target, Action::Focus);
    let (top, bottom) = (c.area)(app);
    if let Err(e) = drawn_between(app, &c.witness, top, bottom) {
        panic!("RD3, {}: after a screen reader's Focus on « {} »: {e}", c.what, c.target);
    }
}

// ---- Settings

fn settings(app: &App) -> &crate::panels::SettingsPanel {
    app.windows
        .iter()
        .rev()
        .find_map(|w| match &w.content {
            WindowContent::Settings(s) => Some(s),
            _ => None,
        })
        .expect("Settings is open")
}

/// Settings at `SMALL`, on the trash's tab with fourteen documents: their titles, the rows that act.
fn settings_trash(f: &mut Fx) -> Vec<String> {
    let titles: Vec<String> = (1..=14).map(|i| format!("Old note {i:02}")).collect();
    let docs = f.l.docs();
    for t in &titles {
        let id = f.l.doc_in(0, t);
        f.l.app.rt.block_on(docs.trash(&id)).expect("trashed");
    }
    f.l.app.load_workspace_now();
    open(f.app(), WindowKind::Settings);
    place(f.app(), SMALL);
    let i = settings(&f.l.app).tabs.iter().position(|t| t.starts_with("Trash")).expect("a trash tab");
    let k = f.l.app.windows.len() - 1;
    if let WindowContent::Settings(s) = &mut f.l.app.windows[k].content {
        s.set_active(i);
    }
    frames(f.app(), 3);
    // The rows that act, in the order the tab draws them (C-REACH RH6), whatever order the trash keeps.
    let (rows, acts) = crate::trash_ui::settings_rows(f.l.app.trash.as_ref());
    let acting: Vec<String> = rows.into_iter().zip(acts).filter(|(_, a)| a.is_some()).map(|((_, k, _), _)| k).collect();
    assert!(titles.iter().all(|t| acting.contains(t)), "setup: each trashed document is a row that acts: {acting:?}");
    acting
}

fn settings_area(app: &App) -> (f64, f64) {
    let joined = [format!("{TAB_KEYS} {ROW_KEYS}"), format!("{TAB_KEYS} {SCROLL_KEYS}")];
    let mut lines: Vec<&str> = vec![PROFILE, TAB_KEYS, ROW_KEYS, SCROLL_KEYS];
    lines.extend(joined.iter().map(String::as_str));
    (under(app, &lines), top_body(app).y1)
}

fn settings_case(titles: &[String]) -> Sv<'static> {
    let last = titles.last().cloned().unwrap();
    Sv {
        what: "Settings, the trash's tab",
        role: Some(Role::Button),
        holds: false,
        rows: titles.to_vec(),
        target: last.clone(),
        witness: last,
        area: Box::new(settings_area),
        choice: Box::new(|a: &App| format!("{:?}", settings(a).chosen)),
    }
}

#[test]
fn rd3_scroll_into_view_in_settings() {
    let mut f = fx("rd3-settings");
    let titles = settings_trash(&mut f);
    scroll_into_view(f.app(), &settings_case(&titles));
}

#[test]
fn rd3_a_focus_on_a_row_of_settings_brings_it_wholly_into_view() {
    let mut f = fx("rd3-settings-focus");
    let titles = settings_trash(&mut f);
    focus_brings_in(f.app(), &settings_case(&titles));
}

// ---- the personal data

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

fn pii_panel(app: &App) -> &crate::panels::PiiPanel {
    app.windows
        .iter()
        .rev()
        .find_map(|w| match &w.content {
            WindowContent::Pii(p) => Some(p),
            _ => None,
        })
        .expect("the personal-data window is open")
}

/// The personal-data window at `SMALL` with one record of each kind.
fn pii_open(f: &mut Fx) {
    let key = f.l.app.account_key.clone().expect("the session's account key");
    let store = f.l.store.clone();
    for (i, k) in KINDS.iter().enumerate() {
        let (enc, nonce) = EncryptedBlob::encrypt_str(&format!("value-{i}"), &key).expect("sealed").into_pair();
        let rec = PiiRecord {
            id: None,
            kind: k.clone(),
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
        f.l.app.rt.block_on(store.create_pii_record(rec)).expect("a record");
    }
    open(f.app(), WindowKind::Pii);
    place(f.app(), SMALL);
}

/// A record's line, as the tree says it (C-REACH RH7).
fn pii_line(r: &crate::panels::PiiRow) -> String {
    format!("{} \u{2014} {} \u{2014} {} \u{2014} {}", r.kind, r.headline, r.meta, sovereign_ai::pii::review::state_words(&r.review))
}

fn pii_case(app: &App) -> Sv<'static> {
    let rows: Vec<String> = pii_panel(app).rows.iter().map(pii_line).collect();
    let last = pii_panel(app).rows.last().expect("records").headline.clone();
    Sv {
        what: "the personal data",
        role: Some(Role::ListItem),
        holds: false,
        target: rows.last().cloned().unwrap(),
        rows,
        witness: last,
        area: Box::new(|a: &App| (under(a, &[PII_KEYS]), top_body(a).y1)),
        choice: Box::new(|a: &App| format!("{:?}", pii_panel(a).chosen)),
    }
}

#[test]
fn rd3_scroll_into_view_in_the_personal_data() {
    let mut f = fx("rd3-pii");
    pii_open(&mut f);
    let c = pii_case(&f.l.app);
    scroll_into_view(f.app(), &c);
}

#[test]
fn rd3_a_focus_on_a_row_of_the_personal_data_brings_it_wholly_into_view() {
    let mut f = fx("rd3-pii-focus");
    pii_open(&mut f);
    let c = pii_case(&f.l.app);
    focus_brings_in(f.app(), &c);
}

// ---- the models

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

fn models_panel(app: &App) -> &crate::panels::ModelsPanel {
    app.windows
        .iter()
        .rev()
        .find_map(|w| match &w.content {
            WindowContent::Models(p) => Some(p),
            _ => None,
        })
        .expect("the models' window is open")
}

fn models_open(f: &mut Fx) {
    let dir = tempfile::tempdir().expect("a folder for the models");
    for name in MODEL_FILES {
        std::fs::write(dir.path().join(name), b"not a real model").expect("a model file");
    }
    f.l.app.ai_config.model_dir = dir.path().to_string_lossy().to_string();
    f.l.app.ai_config.router_model = MODEL_FILES[0].to_string();
    f.l.app.ai_config.reasoning_model = MODEL_FILES[1].to_string();
    f.keep.push(Box::new(dir));
    open(f.app(), WindowKind::Models);
    place(f.app(), SMALL);
}

/// A model's line, as the tree says it (C-REACH RH8).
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

fn models_case(app: &App) -> Sv<'static> {
    let rows: Vec<String> = models_panel(app).models.iter().map(model_line).collect();
    let last = models_panel(app).models.last().expect("models").filename.clone();
    Sv {
        what: "the models",
        role: Some(Role::ListItem),
        holds: false,
        target: rows.last().cloned().unwrap(),
        rows,
        witness: last,
        area: Box::new(|a: &App| (under(a, &[MODEL_KEYS]), top_body(a).y1)),
        choice: Box::new(|a: &App| format!("{:?}", models_panel(a).chosen)),
    }
}

#[test]
fn rd3_scroll_into_view_in_the_models() {
    let mut f = fx("rd3-models");
    models_open(&mut f);
    let c = models_case(&f.l.app);
    scroll_into_view(f.app(), &c);
}

#[test]
fn rd3_a_focus_on_a_row_of_the_models_brings_it_wholly_into_view() {
    let mut f = fx("rd3-models-focus");
    models_open(&mut f);
    let c = models_case(&f.l.app);
    focus_brings_in(f.app(), &c);
}

// ---- Devices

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

#[test]
fn rd3_scroll_into_view_in_devices() {
    let mut f = fx("rd3-devices");
    let dir = tempfile::tempdir().expect("a folder for the paired devices");
    let own = peer_id();
    let this = this_name(f.app());
    let mut pm = PairingManager::new(dir.path().join("paired_devices.json"));
    for i in 1..=12u8 {
        pm.add_device(PairedDevice::with_key(peer_id(), format!("Device {i:02}"), [i; 32]));
    }
    let (h, rx) = crate::p2p::P2pHandle::fake(&own, &this, pm, [9u8; 32]);
    f.l.app.p2p = Some(h);
    f.keep.push(Box::new(rx));
    f.keep.push(Box::new(dir));
    open_devices(f.app());
    place(f.app(), SMALL);
    let names = devices_rows(&f.l.app);
    let last = names.last().cloned().expect("paired devices");
    let c = Sv {
        what: "Devices",
        role: Some(Role::Button),
        holds: false,
        rows: names.iter().map(|n| format!("Rename {n}")).collect(),
        target: format!("Rename {last}"),
        witness: last,
        area: Box::new(|a: &App| (top_body(a).y0, top_body(a).y1)),
        choice: Box::new(|_: &App| String::new()),
    };
    scroll_into_view(f.app(), &c);
}

// ---- the search's results

fn search(app: &App) -> &crate::panels::SearchPanel {
    app.windows
        .iter()
        .rev()
        .find_map(|w| match &w.content {
            WindowContent::Search(s) => Some(s),
            _ => None,
        })
        .expect("the search is open")
}

#[test]
fn rd3_scroll_into_view_in_the_searchs_results() {
    let mut f = fx("rd3-search");
    for i in 1..=14 {
        f.l.doc_in(i % 2, &format!("Garden {i:02}"));
    }
    // The canvas's cards draw the same titles: they are moved far out of the view, so that only the results draw
    // them where the test looks.
    f.l.app.cam.offset_y = -1.0e6;
    open(f.app(), WindowKind::Search);
    place(f.app(), SMALL);
    for c in "garden".chars() {
        let t = c.to_string();
        f.l.app.key_pressed(&Key::Character(t.as_str().into()), Some(&t), ModifiersState::empty());
    }
    frames(f.app(), 2);
    let titles: Vec<String> = search(&f.l.app).results.iter().map(|(_, t)| t.clone()).collect();
    assert_eq!(titles.len(), 14, "setup: « garden » finds the fourteen documents");
    let last = titles.last().cloned().unwrap();
    let c = Sv {
        what: "the search's results",
        role: Some(Role::ListBoxOption),
        holds: false,
        rows: titles.clone(),
        target: last.clone(),
        witness: last,
        area: Box::new(|a: &App| {
            let area = search_split(top_body(a)).1;
            (under(a, &[SEARCH_LINE]).max(area.y0), area.y1)
        }),
        choice: Box::new(|a: &App| format!("{:?}", search(a).chosen)),
    };
    scroll_into_view(f.app(), &c);
}

// ---- Alerts

fn alerts_panel(app: &App) -> &crate::panels::AlertsPanel {
    app.windows
        .iter()
        .rev()
        .find_map(|w| match &w.content {
            WindowContent::Alerts(a) => Some(a),
            _ => None,
        })
        .expect("the Alerts window is open")
}

/// A document titled `title` in the first lane, with an alert from `FROM_DEVICE`.
fn alerted(f: &mut Fx, title: &str) -> String {
    let docs = f.l.docs();
    let id = f.l.app.rt.block_on(docs.create(new_user_document(title, &f.l.threads[0], "text"))).expect("a document").id;
    f.l.app
        .rt
        .block_on(docs.raise_alert(IncomingAlert { id: id.clone(), device: FROM_DEVICE.into(), finding: FINDING.into(), previous_version: None }))
        .expect("the alert is raised");
    id
}

fn alerts_open(f: &mut Fx, bounds: Rect) {
    f.l.app.load_workspace_now();
    f.l.app.refresh_alerts();
    open(f.app(), WindowKind::Alerts);
    place(f.app(), bounds);
}

fn alerts_choice(app: &App) -> String {
    let ap = alerts_panel(app);
    format!("{:?} {:?}", ap.selected_row().map(|r| r.doc_id.clone()), ap.orphans().selected_line().map(|l| l.id.clone()))
}

#[test]
fn rd3_scroll_into_view_in_alerts() {
    let mut f = fx("rd3-alerts");
    for i in 1..=8 {
        alerted(&mut f, &format!("Watched note {i:02}"));
    }
    alerts_open(&mut f, SMALL);
    let rows: Vec<String> = alerts_panel(&f.l.app).rows.iter().map(|r| r.notice()).collect();
    let last = rows.last().cloned().unwrap();
    let c = Sv {
        what: "Alerts",
        role: Some(Role::ListItem),
        holds: false,
        rows: rows.clone(),
        target: last.clone(),
        witness: last,
        area: Box::new(|a: &App| (under(a, &[crate::panels::ALERTS_KEYS]), top_body(a).y1)),
        choice: Box::new(alerts_choice),
    };
    scroll_into_view(f.app(), &c);
}

// ---- History

fn history(app: &App) -> &crate::panels::HistoryPanel {
    app.windows
        .iter()
        .rev()
        .find_map(|w| match &w.content {
            WindowContent::History(h) => Some(h),
            _ => None,
        })
        .expect("History is open")
}

/// A version's line, as the tree says it today (RD6).
fn version_line(c: &crate::panels::CommitRow) -> String {
    format!("{} \u{2014} {}", c.when_line(), c.shown())
}

/// A document with `n` versions named « Version 01 »…, its History open on top at `bounds`.
fn history_open(f: &mut Fx, n: usize, bounds: Rect) -> String {
    let id = f.l.doc_in(0, "Kept note");
    let store = f.l.store.clone();
    for k in 1..=n {
        f.l.app.rt.block_on(store.commit_document(&id, &format!("Version {k:02}"))).expect("a version");
    }
    f.l.app.load_workspace_now();
    f.l.app.open_history(&id, "Kept note");
    assert!(top_kind(&f.l.app) == Some(WindowKind::History), "setup: History opens on top");
    place(f.app(), bounds);
    id
}

/// The part of History its list is drawn in: under its keys line, above its action bar.
fn history_area(app: &App) -> (f64, f64) {
    let body = top_body(app);
    let bottom = if history(app).offers_restore() { body.y1 - crate::panels::HIST_ACTION_H - 6.0 } else { body.y1 };
    (under(app, &[HISTORY_KEYS]), bottom)
}

fn history_case(app: &App) -> Sv<'static> {
    let hp = history(app);
    let rows: Vec<String> = hp.commits.iter().map(version_line).collect();
    let last = hp.commits.len() - 1;
    Sv {
        what: "History",
        role: None,
        holds: false,
        target: rows[last].clone(),
        witness: hp.drawn_message(last),
        rows,
        area: Box::new(history_area),
        choice: Box::new(|a: &App| format!("{:?}", history(a).selected)),
    }
}

#[test]
fn rd3_scroll_into_view_in_history() {
    let mut f = fx("rd3-history");
    history_open(&mut f, 12, SMALL);
    let c = history_case(&f.l.app);
    scroll_into_view(f.app(), &c);
}

// ---- Previous values

const NAMES: [&str; 10] = ["Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel", "India", "Juliet"];
const PEER: &str = "peer-laptop-01";

fn previous(app: &App) -> &crate::panels::PreviousValuesPanel {
    app.windows
        .iter()
        .rev()
        .find_map(|w| match &w.content {
            WindowContent::PreviousValues(p) => Some(p),
            _ => None,
        })
        .expect("Previous values is open")
}

/// `n` threads replaced by a sync, each with its previous value kept; Previous values open on top at `bounds`.
fn previous_open(f: &mut Fx, n: usize, bounds: Rect) {
    let store = f.l.store.clone();
    for name in NAMES.iter().take(n) {
        let t = f.l.app.rt.block_on(store.create_thread(Thread::new((*name).into(), String::new()))).unwrap().id_string().unwrap();
        f.l.app.rt.block_on(store.stash_row_recovery(&t, "thread", "Y2lwaGVy", "bm9uY2U=", PEER)).expect("a previous value");
    }
    open(f.app(), WindowKind::PreviousValues);
    place(f.app(), bounds);
    assert_eq!(previous(&f.l.app).rows.len(), n, "setup: the window lists the {n} previous values");
}

/// The words of a previous value's line that name it (RD6's reading).
fn previous_words(r: &crate::panels::PreviousValueRow) -> String {
    let device = if r.device.is_empty() { "a paired device" } else { r.device.as_str() };
    format!("{}, replaced by a sync from {device} on {}", r.label, r.when)
}

fn previous_area(app: &App) -> (f64, f64) {
    (under(app, &[crate::panels::PREVIOUS_KEYS]), top_body(app).y1)
}

fn previous_case(app: &App) -> Sv<'static> {
    let pv = previous(app);
    let rows: Vec<String> = pv.rows.iter().map(previous_words).collect();
    let last = pv.rows.last().expect("rows").label.clone();
    Sv {
        what: "Previous values",
        role: None,
        holds: true,
        target: rows.last().cloned().unwrap(),
        rows,
        witness: last,
        area: Box::new(previous_area),
        choice: Box::new(|a: &App| format!("{}", previous(a).selected)),
    }
}

#[test]
fn rd3_scroll_into_view_in_previous_values() {
    let mut f = fx("rd3-previous");
    previous_open(&mut f, 10, SMALL);
    let c = previous_case(&f.l.app);
    scroll_into_view(f.app(), &c);
}

// ---- the Chat

#[test]
fn rd3_scroll_into_view_in_the_chat() {
    let mut f = fx("rd3-chat");
    open(f.app(), WindowKind::Chat);
    place(f.app(), SMALL);
    let texts: Vec<String> = (1..=30).map(|i| format!("Message {i:02} of the conversation.")).collect();
    let k = f.l.app.windows.len() - 1;
    if let WindowContent::Chat(c) = &mut f.l.app.windows[k].content {
        for (i, t) in texts.iter().enumerate() {
            let role = if i % 2 == 0 { crate::panels::Role::User } else { crate::panels::Role::Assistant };
            c.msgs.push(crate::panels::ChatMsg { role, text: t.clone() });
        }
        // Pinned to its last message, as the Chat opens and follows a reply.
        c.scroll = f64::MAX;
    }
    frames(f.app(), 3);
    let rows: Vec<String> = texts.clone();
    let c = Sv {
        what: "the Chat",
        role: None,
        holds: true,
        rows,
        target: texts[0].clone(),
        witness: texts[0].clone(),
        area: Box::new(|a: &App| (top_body(a).y0, top_body(a).y1 - crate::panels::CHAT_INPUT_H)),
        choice: Box::new(|_: &App| String::new()),
    };
    scroll_into_view(f.app(), &c);
}

// ---- the locked screens' card

/// The join form, its fields filled, at UI scale 2 on a view 400 high (copied from `sy10_tests.rs`).
fn join_form() -> App {
    ensure_test_data_dir();
    let mut app = App::new();
    app.locked = true;
    app.wizard = None;
    let mut form = crate::panels::AuthForm::join();
    form.fields[1] = "482913".into();
    form.fields[2] = "Join!Rd3-Pass3".into();
    form.fields[3] = "Join!Rd3-Duress4".into();
    app.auth_form = form;
    app
}

/// One frame of the locked screen at UI scale 2: what it drew, and its tree.
fn locked_frame(app: &mut App) -> (Vec<crate::text::DrawnText>, TreeUpdate) {
    let (w, h) = (W / 2.0, H / 2.0);
    app.scale = 1.0;
    app.ui_scale = 2.0;
    app.test_view = Some((w, h));
    app.build_scene(w, h);
    crate::text::take_drawn();
    app.build_scene(w, h);
    let drawn = crate::text::take_drawn();
    (drawn, app.build_a11y_tree())
}

fn flat(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn rd3_scroll_into_view_on_the_locked_screens_card() {
    let mut app = join_form();
    let (w, h) = (W / 2.0, H / 2.0);
    let (drawn, up) = locked_frame(&mut app);
    let below: Vec<String> = drawn.iter().filter(|d| d.rect.y0 > h + 1.0).map(|d| flat(&d.text)).filter(|t| !t.is_empty()).collect();
    let t = T { up };
    // The lowest node, not a field, whose words are drawn wholly below the view.
    let target = t
        .order()
        .into_iter()
        .rev()
        .find(|id| {
            !matches!(t.role(*id), Some(Role::TextInput | Role::PasswordInput | Role::MultilineTextInput))
                && below.contains(&t.spoken(*id))
                && !drawn.iter().any(|d| flat(&d.text) == t.spoken(*id) && d.rect.y1 <= h + 1.0)
        })
        .unwrap_or_else(|| panic!("setup: a node of the join form is drawn below the view at UI scale 2; below: {below:?}\n{}", t.dump()));
    let name = t.spoken(target);
    let carries = t.carries(target, Action::ScrollIntoView);
    let focus = t.focused();
    app.a11y_action(ActionRequest { action: Action::ScrollIntoView, target_tree: TreeId::ROOT, target_node: target, data: None });
    let (drawn, up) = locked_frame(&mut app);
    let t2 = T { up };
    let mut wrong = Vec::new();
    if !carries {
        wrong.push(format!("« {name} » carries no « scroll into view »"));
    }
    let at: Vec<Rect> = drawn.iter().filter(|d| flat(&d.text) == name).map(|d| d.rect).collect();
    if !at.iter().any(|r| r.y0 >= -1.0 && r.y1 <= h + 1.0 && r.x0 >= -1.0 && r.x1 <= w + 1.0) {
        wrong.push(format!("after « scroll into view », « {name} » is not drawn inside the {w}×{h} view: {at:?}"));
    }
    if t2.focused() != focus {
        wrong.push(format!("the tree's focus moved: {focus:?} to {:?}", t2.focused()));
    }
    shut_runtime(&mut app);
    std::mem::forget(app);
    assert!(wrong.is_empty(), "RD3, the locked screens' card:\n{}", wrong.join("\n"));
}

// ======================================================================= RD4

/// WCAG's relative luminance of an sRGB colour.
fn luminance(c: Color) -> f64 {
    let p = c.to_rgba8();
    let lin = |v: u8| {
        let s = v as f64 / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(p.r) + 0.7152 * lin(p.g) + 0.0722 * lin(p.b)
}

/// WCAG's contrast ratio.
fn contrast(a: Color, b: Color) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// `fg` drawn at `alpha` (times its own alpha) over the opaque `bg`, blended in sRGB as the renderer does.
fn seen(fg: Color, alpha: f64, bg: Color) -> Color {
    let (f, b) = (fg.to_rgba8(), bg.to_rgba8());
    let a = alpha * f.a as f64 / 255.0;
    let mix = |x: u8, y: u8| (x as f64 * a + y as f64 * (1.0 - a)).round() as u8;
    Color::from_rgb8(mix(f.r, b.r), mix(f.g, b.g), mix(f.b, b.b))
}

fn show(c: Color) -> String {
    let p = c.to_rgba8();
    format!("#{:02x}{:02x}{:02x}", p.r, p.g, p.b)
}

fn themes() -> [(&'static str, Palette); 2] {
    [("dark", Palette::dark()), ("light", Palette::light())]
}

/// RD4: « the thin scrollbar: 3:1 against every surface a scrolled body is drawn on » (WCAG 1.4.11).
#[test]
fn rd4_the_scrollbars_thumb_reaches_3_to_1_on_every_surface_a_scrolled_body_sits_on() {
    let mut wrong = Vec::new();
    for (theme, p) in themes() {
        for (surface, bg) in [("the window", p.panel), ("the raised surface", p.surface), ("the dialog", p.modal)] {
            let r = contrast(seen(p.scrollbar, 1.0, bg), bg);
            if r < 3.0 {
                wrong.push(format!("{theme}: the thumb {} on {surface} {} reads {r:.2}:1", show(p.scrollbar), show(bg)));
            }
        }
    }
    assert!(wrong.is_empty(), "RD4, the scrollbar:\n{}", wrong.join("\n"));
}

const STYLES: [BubbleStyle; 9] = [
    BubbleStyle::Icon,
    BubbleStyle::Wave,
    BubbleStyle::Spin,
    BubbleStyle::Pulse,
    BubbleStyle::Blink,
    BubbleStyle::Rings,
    BubbleStyle::Matrix,
    BubbleStyle::Orbit,
    BubbleStyle::Morph,
];

/// The styles' colours in v0.0.14 (`theme::meaning::BUBBLE_*`), the same in both themes: today's values, which
/// the shade rule compares with.
fn v0014(s: BubbleStyle) -> Color {
    let hex = |v: u32| Color::from_rgb8((v >> 16) as u8, (v >> 8) as u8, v as u8);
    hex(match s {
        BubbleStyle::Icon => 0xD97706,
        BubbleStyle::Wave => 0x3B82F6,
        BubbleStyle::Spin => 0x7C3AED,
        BubbleStyle::Pulse => 0xDB2777,
        BubbleStyle::Blink => 0xF59E0B,
        BubbleStyle::Rings => 0x10B981,
        BubbleStyle::Matrix => 0x22C55E,
        BubbleStyle::Orbit => 0xF59E0B,
        BubbleStyle::Morph => 0x8B5CF6,
    })
}

/// A style's colour in a theme: the one place this file reads it.
fn style_colour(s: BubbleStyle, p: &Palette) -> Color {
    crate::panels::bubble_style_color_in(s, p)
}

/// The ring's alpha RD4 asks for: drawn opaque, at rest and while the assistant thinks.
const RING_ALPHA: f64 = 1.0;

/// The canvas's own backgrounds, behind the bubble.
fn canvas(p: &Palette) -> [(&'static str, Color); 3] {
    [("the canvas's base", p.base), ("an even lane", p.lane_even), ("an odd lane", p.lane_odd)]
}

/// The ring's ratios that fall under 3:1 for `colour` in `p`'s theme.
fn ring_short(colour: Color, p: &Palette) -> Vec<(String, f64)> {
    canvas(p)
        .iter()
        .map(|(name, bg)| (name.to_string(), contrast(seen(colour, RING_ALPHA, *bg), *bg)))
        .filter(|(_, r)| *r < 3.0)
        .collect()
}

/// RD4: « Each style's ring reaches 3:1 against the canvas behind it as seen, in both themes […]: it is drawn
/// opaque », so its colour itself reaches 3:1 against each of the canvas's backgrounds.
#[test]
fn rd4_each_bubble_styles_ring_reaches_3_to_1_against_the_canvas() {
    let mut wrong = Vec::new();
    for (theme, p) in themes() {
        for s in STYLES {
            let c = style_colour(s, &p);
            for (on, r) in ring_short(c, &p) {
                wrong.push(format!("{theme}: {s:?}'s ring ({} at {RING_ALPHA}) on {on} reads {r:.2}:1", show(c)));
            }
        }
    }
    assert!(wrong.is_empty(), "RD4, the bubble's ring:\n{}", wrong.join("\n"));
}

/// RD4: the ring is « drawn opaque, and its breathing is shown by its width, not by its transparency », « at rest and
/// at every moment while the assistant thinks », and reaches 3:1 against the canvas as seen. Read through
/// `panels::bubble_ring`, the ring the drawing strokes: at rest and at eleven moments of the breath, in both themes,
/// for every style, it is opaque, in the style's colour for that theme, at 3:1 or more on each of the canvas's
/// backgrounds; and its width is not the same at every moment, so the breath is still shown.
#[test]
fn rd4_the_ring_is_drawn_opaque_at_rest_and_through_its_breathing() {
    let moments: Vec<Option<f32>> = std::iter::once(None).chain((0..=10).map(|i| Some(i as f32 / 10.0))).collect();
    let mut wrong = Vec::new();
    for (theme, p) in themes() {
        for s in STYLES {
            let colour = style_colour(s, &p);
            let mut widths = Vec::new();
            for b in &moments {
                let ring = crate::panels::bubble_ring(s, &p, *b);
                let at = match b {
                    None => "at rest".to_string(),
                    Some(x) => format!("at breath {x:.1}"),
                };
                if (ring.alpha as f64 - 1.0).abs() > 1e-6 {
                    wrong.push(format!("{theme}: {s:?}'s ring {at} is stroked at alpha {}, not opaque", ring.alpha));
                }
                if ring.colour.to_rgba8() != colour.to_rgba8() {
                    wrong.push(format!("{theme}: {s:?}'s ring {at} is {}, not the style's colour {}", show(ring.colour), show(colour)));
                }
                for (on, bg) in canvas(&p) {
                    let r = contrast(seen(ring.colour, ring.alpha as f64, bg), bg);
                    if r < 3.0 {
                        wrong.push(format!("{theme}: {s:?}'s ring {at} on {on} reads {r:.2}:1"));
                    }
                }
                if b.is_some() {
                    widths.push(ring.width);
                }
            }
            let (lo, hi) = widths.iter().fold((f64::MAX, f64::MIN), |(lo, hi), w| (lo.min(*w), hi.max(*w)));
            if hi - lo < 1e-6 {
                wrong.push(format!("{theme}: {s:?}'s ring keeps the width {lo} through the breath: the breath is not shown"));
            }
        }
    }
    assert!(wrong.is_empty(), "RD4, the ring through its breathing:\n{}", wrong.join("\n"));
}

/// The hue of a colour, in degrees (HSV), `None` for a grey.
fn hue(c: Color) -> Option<f64> {
    let p = c.to_rgba8();
    let (r, g, b) = (p.r as f64 / 255.0, p.g as f64 / 255.0, p.b as f64 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    if d < 1e-9 {
        return None;
    }
    let h = if max == r {
        60.0 * (((g - b) / d) % 6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    Some(if h < 0.0 { h + 360.0 } else { h })
}

/// RD4: « Each style keeps its hue: for each style and each theme, the ring's shade is the one of the same hue
/// nearest to today's that reaches 3:1, and a style that already reaches it does not change. » « Nearest » cannot be
/// asserted from outside: a style whose ring, drawn opaque, reaches 3:1 today in a theme keeps today's colour there;
/// one that does not keeps its hue (within 3°), and the ring's test holds that it reaches 3:1. The art is not held.
#[test]
fn rd4_a_style_that_reached_3_to_1_keeps_its_colour_and_one_that_did_not_keeps_its_hue() {
    let mut wrong = Vec::new();
    for (theme, p) in themes() {
        for s in STYLES {
            let (was, now) = (v0014(s), style_colour(s, &p));
            let reached = ring_short(was, &p).is_empty();
            if reached {
                if now.to_rgba8() != was.to_rgba8() {
                    wrong.push(format!("{theme}: {s:?} reached 3:1 in v0.0.14 ({}) and changed to {}", show(was), show(now)));
                }
            } else {
                match (hue(was), hue(now)) {
                    (Some(a), Some(b)) => {
                        let d = (a - b).abs().min(360.0 - (a - b).abs());
                        if d > 3.0 {
                            wrong.push(format!("{theme}: {s:?}'s hue moved by {d:.1}° ({} to {})", show(was), show(now)));
                        }
                    }
                    _ => wrong.push(format!("{theme}: {s:?} lost its hue ({} to {})", show(was), show(now))),
                }
            }
        }
    }
    assert!(wrong.is_empty(), "RD4, the shade rule:\n{}", wrong.join("\n"));
}

// ======================================================================= RD5

/// The quoted title of an alert's sentence: between « “ » and « ” ».
fn quoted(sentence: &str) -> Option<String> {
    let a = sentence.find('\u{201c}')? + '\u{201c}'.len_utf8();
    let b = sentence[a..].rfind('\u{201d}')? + a;
    Some(sentence[a..b].to_string())
}

/// The alert's sentence as the window draws it and as its node names it, raw: (where, text).
fn alert_sentences(app: &mut App) -> Vec<(&'static str, String)> {
    app.build_scene(W, H);
    crate::text::take_drawn();
    app.build_scene(W, H);
    let mut out: Vec<(&'static str, String)> = crate::text::take_drawn()
        .into_iter()
        .filter(|d| d.text.contains("A change from") && d.text.contains("looks suspicious"))
        .map(|d| ("drawn", d.text))
        .collect();
    let up = app.build_a11y_tree();
    out.extend(
        up.nodes
            .iter()
            .filter(|(_, n)| n.role() == Role::ListItem)
            .filter_map(|(_, n)| n.label().map(str::to_string))
            .filter(|l| l.contains("A change from"))
            .map(|l| ("in the tree", l)),
    );
    out
}

/// RD5: « Its control and direction characters are shown as marks, and its line breaks as spaces, as mail shows a
/// sender's (ch. 13, CM19b); a title longer than 80 characters is cut there, with « … » ». A title with a line
/// break, a direction override and 120 characters.
#[test]
fn rd5_a_received_title_with_a_break_an_override_and_120_characters_stays_inside_its_sentence() {
    let mut f = fx("rd5-title");
    let head = "Line one\n\u{202E}reversed ";
    let fill = 80 - head.chars().count();
    let title = format!("{head}{}{}", "m".repeat(fill), "Z".repeat(40));
    assert_eq!(title.chars().count(), 120, "setup: the title has 120 characters");
    alerted(&mut f, &title);
    alerts_open(&mut f, LARGE);
    let found = alert_sentences(f.app());
    assert!(found.iter().any(|(w, _)| *w == "drawn") && found.iter().any(|(w, _)| *w == "in the tree"), "setup: the alert's sentence is drawn and named: {found:?}");
    let mut wrong = Vec::new();
    for (where_, s) in &found {
        if s.chars().any(|c| c.is_control() || c == '\u{202E}') {
            wrong.push(format!("{where_}: a control or direction character is in the sentence as itself: {s:?}"));
        }
        let Some(q) = quoted(s) else {
            wrong.push(format!("{where_}: the title is not between the sentence's quotation marks: {s:?}"));
            continue;
        };
        if !q.contains("Line one ") {
            wrong.push(format!("{where_}: the line break is not a space: {q:?}"));
        }
        match (q.find("one"), q.find("reversed")) {
            (Some(a), Some(b)) if b > a + "one".len() + 1 => {}
            _ => wrong.push(format!("{where_}: no mark stands in the override's place between « one » and « reversed »: {q:?}")),
        }
        if !q.ends_with(ELLIPSIS) {
            wrong.push(format!("{where_}: the title of 120 characters is not cut with « … »: {q:?}"));
        }
        let kept = q.trim_end_matches(ELLIPSIS);
        if kept.contains('Z') {
            wrong.push(format!("{where_}: characters after the 80th are shown: {q:?}"));
        }
        wrong.extend(cut_at_80(where_, &q));
        // Every character after the mark is one letter: a cut that keeps as many as fit keeps 80.
        let n = kept.graphemes(true).count();
        if n != 80 {
            wrong.push(format!("{where_}: the cut keeps {n} characters as shown, not 80: {q:?}"));
        }
    }
    assert!(wrong.is_empty(), "RD5:\n{}", wrong.join("\n"));
}

/// RD5's count, on a shown text that is cut (`shown` ends with « … »): what comes before « … » holds at most 80
/// characters as shown, « … » ends it and stands once, and no mark is cut (no « [ » left open).
fn cut_at_80(where_: &str, shown: &str) -> Vec<String> {
    let mut wrong = Vec::new();
    if !shown.ends_with(ELLIPSIS) || shown.matches(ELLIPSIS).count() != 1 {
        wrong.push(format!("{where_}: « … » does not end the shown text, once: {shown:?}"));
    }
    let kept = shown.strip_suffix(ELLIPSIS).unwrap_or(shown);
    let n = kept.graphemes(true).count();
    if n > 80 {
        wrong.push(format!("{where_}: the cut keeps {n} characters as shown, more than 80: {shown:?}"));
    }
    if kept.rfind('[').is_some_and(|open| !kept[open..].contains(']')) {
        wrong.push(format!("{where_}: a mark is cut: {:?}", &kept[kept.rfind('[').unwrap_or(0)..]));
    }
    wrong
}

/// RD5: « a title longer than 80 characters is cut there », counted as shown: a title of exactly 80 shown
/// characters is not cut, whether its characters are letters or one of them is a mark (72 letters and a U+202E,
/// whose mark shows 8).
#[test]
fn rd5_a_title_of_exactly_80_shown_characters_is_not_cut() {
    for (what, title) in [("80 letters", "x".repeat(80)), ("72 letters and a mark", format!("{}\u{202E}", "y".repeat(72)))] {
        let mut f = fx("rd5-exactly-80");
        alerted(&mut f, &title);
        alerts_open(&mut f, LARGE);
        let found = alert_sentences(f.app());
        assert!(!found.is_empty(), "setup: the alert's sentence is drawn and named");
        let mut wrong = Vec::new();
        for (where_, s) in &found {
            let Some(q) = quoted(s) else {
                wrong.push(format!("{where_}: the title is not between the sentence's quotation marks: {s:?}"));
                continue;
            };
            if q.contains(ELLIPSIS) {
                wrong.push(format!("{where_}: a title of 80 shown characters is cut: {q:?}"));
            }
            let n = q.graphemes(true).count();
            if n != 80 {
                wrong.push(format!("{where_}: the title shows {n} characters, not its 80: {q:?}"));
            }
        }
        assert!(wrong.is_empty(), "RD5, {what}:\n{}", wrong.join("\n"));
    }
}

/// RD5: « a mark that would be cut is left out whole » (decision made by Claude Fable 5.2 (2026-12-08), based on principles set by the project owner (2026-11-14)): 76 letters, a U+202E whose mark
/// shows 8 characters (the 77th to the 84th as shown), then 30 letters. The mark straddles the 80th character: the
/// title keeps its 76 letters, then « … ».
#[test]
fn rd5_a_mark_that_straddles_the_80th_character_is_left_out_whole() {
    let mut f = fx("rd5-straddle");
    let title = format!("{}\u{202E}{}", "a".repeat(76), "c".repeat(30));
    alerted(&mut f, &title);
    alerts_open(&mut f, LARGE);
    let found = alert_sentences(f.app());
    assert!(!found.is_empty(), "setup: the alert's sentence is drawn and named");
    let mut wrong = Vec::new();
    for (where_, s) in &found {
        let Some(q) = quoted(s) else {
            wrong.push(format!("{where_}: the title is not between the sentence's quotation marks: {s:?}"));
            continue;
        };
        if q.contains('\u{202E}') {
            wrong.push(format!("{where_}: the direction character is in the sentence as itself: {q:?}"));
        }
        wrong.extend(cut_at_80(where_, &q));
        let kept = q.strip_suffix(ELLIPSIS).unwrap_or(&q);
        if kept != "a".repeat(76) {
            wrong.push(format!("{where_}: the cut does not keep the 76 letters before the mark, and only them: {q:?}"));
        }
    }
    assert!(wrong.is_empty(), "RD5, a mark at the 80th character:\n{}", wrong.join("\n"));
}

/// The device's name in an alert's sentence: between « A change from » and « to “ ».
fn device_in(sentence: &str) -> Option<String> {
    let a = sentence.find("A change from ")? + "A change from ".len();
    let b = sentence.rfind(" to \u{201c}")?;
    (b >= a).then(|| sentence[a..b].to_string())
}

/// RD5 for the device (decision made by Claude Fable 5.2 (2026-12-09), based on principles set by the project owner (2026-11-14): « the device's name is shown as the title is: its marks, and the cut
/// of [RD5's count] »): a paired device whose name holds a line break, a U+202E and 120 characters, in « A change
/// from {device} to “{title}” looks suspicious », in the drawn row and in its node's name.
#[test]
fn rd5_a_paired_devices_name_with_a_break_an_override_and_120_characters_is_shown_as_the_title_is() {
    let mut f = fx("rd5-device");
    let head = "Kitchen\nphone \u{202E}tablet ";
    let fill = 80 - head.chars().count();
    let name = format!("{head}{}{}", "n".repeat(fill), "Q".repeat(40));
    assert_eq!(name.chars().count(), 120, "setup: the device's name has 120 characters");
    let dir = tempfile::tempdir().expect("a folder for the paired devices");
    let own = peer_id();
    let this = this_name(f.app());
    let peer = peer_id();
    let mut pm = PairingManager::new(dir.path().join("paired_devices.json"));
    pm.add_device(PairedDevice::with_key(peer.clone(), name.clone(), [7; 32]));
    let (h, rx) = crate::p2p::P2pHandle::fake(&own, &this, pm, [9u8; 32]);
    f.l.app.p2p = Some(h);
    f.keep.push(Box::new(rx));
    f.keep.push(Box::new(dir));
    assert_eq!(f.l.app.device_names().get(&peer), Some(&name), "setup: the shell names the device as paired");
    let docs = f.l.docs();
    let id = f.l.app.rt.block_on(docs.create(new_user_document("Field plan", &f.l.threads[0], "text"))).expect("a document").id;
    f.l.app
        .rt
        .block_on(docs.raise_alert(IncomingAlert { id, device: peer.clone(), finding: FINDING.into(), previous_version: None }))
        .expect("the alert is raised");
    alerts_open(&mut f, LARGE);
    let found = alert_sentences(f.app());
    assert!(
        found.iter().any(|(w, _)| *w == "drawn") && found.iter().any(|(w, _)| *w == "in the tree"),
        "setup: the alert's sentence is drawn and named: {found:?}"
    );
    let mut wrong = Vec::new();
    for (where_, s) in &found {
        if s.chars().any(|c| c.is_control() || c == '\u{202E}') {
            wrong.push(format!("{where_}: a control or direction character is in the sentence as itself: {s:?}"));
        }
        let Some(d) = device_in(s) else {
            wrong.push(format!("{where_}: the device's name is not between « A change from » and « to “ »: {s:?}"));
            continue;
        };
        if !d.contains("Kitchen phone ") {
            wrong.push(format!("{where_}: the line break is not a space: {d:?}"));
        }
        match (d.find("phone"), d.find("tablet")) {
            (Some(a), Some(b)) if b > a + "phone".len() + 1 => {}
            _ => wrong.push(format!("{where_}: no mark stands in the override's place between « phone » and « tablet »: {d:?}")),
        }
        if !d.ends_with(ELLIPSIS) {
            wrong.push(format!("{where_}: the name of 120 characters is not cut with « … »: {d:?}"));
            continue;
        }
        if d.contains('Q') {
            wrong.push(format!("{where_}: characters after the 80th are shown: {d:?}"));
        }
        wrong.extend(cut_at_80(where_, &d));
        let n = d.trim_end_matches(ELLIPSIS).graphemes(true).count();
        if n != 80 {
            wrong.push(format!("{where_}: the cut keeps {n} characters as shown, not 80: {d:?}"));
        }
        if quoted(s).as_deref() != Some("Field plan") {
            wrong.push(format!("{where_}: the title is not shown whole: {s:?}"));
        }
    }
    assert!(wrong.is_empty(), "RD5, the device's name:\n{}", wrong.join("\n"));
}

/// RD5 in the Alerts window's section on documents whose thread was deleted (decision made by Claude Fable 5.2
/// (2026-12-09), based on principles set by the project owner (2026-11-14)): the document's title, the deleted
/// thread's name and the device's name are shown as RD5 shows a received title: control and direction characters as
/// marks, a line break as a space, cut at 80 characters as shown with « … », the cut never inside a character or a
/// mark; in the drawn lines and in their names in the tree.
///
/// Readings made here:
/// - The section's two lines are a document's notice, « “{title}” — its thread “{name}” was deleted. », and its
///   origin, « Last written on {device}. ». Drawn: the texts a frame draws (`text::take_drawn`) that hold « — its
///   thread », and those that begin « Last written on ». In the tree: the list item whose name holds « — its
///   thread », and that item's description, which carries the origin (what a screen reader says of the item).
/// - The title is read between the notice's first « “ » and « ” — its thread “ »; the thread's name from there to
///   the last « ” was deleted. »; the device's name between « Last written on » and the line's final « . ».
/// - « As marks »: the shell's own mark for U+202E, the one `mail_host::marked` writes (« [U+202E] »), stands
///   between the words on each side of it; no control or direction character is in either line as itself. « A line
///   break as a space »: the words on each side of the break are joined by one space.
/// - Each name holds a line break, a U+202E and 120 characters: a head and a fill of one letter (the title's `t`,
///   the thread's `h`, the device's `d`) make its first 80, then 40 `Q`. As shown, the head and the fill make 87
///   characters (the mark counts for the 8 it shows), every one after the mark a single letter or a space, so a cut
///   that keeps as many as fit keeps exactly 80, then « … », and no `Q` is shown. Counted as RD5's other tests count
///   (`cut_at_80`): grapheme clusters on the marked text.
/// - « Last written on a paired device »: the document arrives by sync (`DocumentService::apply_wire`, as the
///   section's own tests make a document arrive), stamped by a device paired here through `P2pHandle::fake`, so the
///   section names it as History does (`history_device::device_label`: the paired device's name). The thread is then
///   deleted by another hand (`soft_delete_thread`, the row sync's store call).
/// - Not held here: the group's row (« All of “{name}” »), which names the deleted thread too; it is held by
///   `rd5_the_group_row_of_a_deleted_thread_shows_its_name_as_a_received_title_is`.
#[test]
fn rd5_a_document_whose_thread_was_deleted_shows_its_title_its_threads_name_and_its_device_as_a_received_title_is() {
    let mut f = fx("rd5-orphan");
    let named = |head: &str, fill: char| -> String {
        let n = 80 - head.chars().count();
        format!("{head}{}{}", fill.to_string().repeat(n), "Q".repeat(40))
    };
    let title = named("Line\none \u{202E}reversed ", 't');
    let thread_name = named("Old\ndrafts \u{202E}gone ", 'h');
    let device = named("Kitchen\nphone \u{202E}tablet ", 'd');
    for (what, s) in [("title", &title), ("thread's name", &thread_name), ("device's name", &device)] {
        assert_eq!(s.chars().count(), 120, "setup: the {what} has 120 characters");
    }

    // A device paired here under that name.
    let dir = tempfile::tempdir().expect("a folder for the paired devices");
    let own = peer_id();
    let this = this_name(f.app());
    let peer = peer_id();
    let mut pm = PairingManager::new(dir.path().join("paired_devices.json"));
    pm.add_device(PairedDevice::with_key(peer.clone(), device.clone(), [7; 32]));
    let (h, rx) = crate::p2p::P2pHandle::fake(&own, &this, pm, [9u8; 32]);
    f.l.app.p2p = Some(h);
    f.keep.push(Box::new(rx));
    f.keep.push(Box::new(dir));
    assert_eq!(f.l.app.device_names().get(&peer), Some(&device), "setup: the shell names the device as paired");

    // The thread; a document written on the paired device arrives in it; another hand deletes the thread.
    let store = f.l.store.clone();
    let t = f.l.app.rt.block_on(store.create_thread(Thread::new(thread_name.clone(), String::new()))).unwrap().id_string().unwrap();
    let docs = f.l.docs();
    let content = serde_json::json!({"format": "sovereign.doc", "v": 2,
        "blocks": [{"type": "text", "id": "00000000000000000000000000001001", "markup": "markdown", "text": "far side"}]})
    .to_string();
    let now = chrono::Utc::now();
    let remote = sovereign_docs::RemoteDocument {
        id: "document:farsidea1".into(),
        title: title.clone(),
        content,
        thread_id: t.clone(),
        trust: Some(sovereign_docs::Trust::Owned),
        provenance: None,
        modified_at: now,
        deleted_at: None,
        device: peer.clone(),
        trust_decision: None,
    };
    let meta = sovereign_docs::WireMeta {
        stamp: Some(sovereign_docs::Stamp { wall_ms: now.timestamp_millis(), counter: 0, device: peer.clone() }),
        ..sovereign_docs::WireMeta::default()
    };
    f.l.app.rt.block_on(docs.apply_wire(remote, meta)).expect("the document arrives from the paired device");
    f.l.app.rt.block_on(store.soft_delete_thread(&t)).expect("the thread is deleted");
    let waiting: Vec<(String, String, Option<String>)> = f
        .l
        .app
        .rt
        .block_on(docs.orphans_of_deleted_threads())
        .expect("the waiting documents read")
        .into_iter()
        .map(|o| (o.title, o.device, o.deleted_thread_name))
        .collect();
    assert!(
        waiting.contains(&(title.clone(), peer.clone(), Some(thread_name.clone()))),
        "setup: the document waits, its thread's name kept and its current state last written by the paired device: {waiting:?}"
    );
    alerts_open(&mut f, LARGE);

    // The two lines, drawn and in the tree.
    const IN_NOTICE: &str = "\u{2014} its thread";
    const ORIGIN: &str = "Last written on ";
    let app = f.app();
    app.build_scene(W, H);
    crate::text::take_drawn();
    app.build_scene(W, H);
    let drawn_texts: Vec<String> = crate::text::take_drawn().into_iter().map(|d| d.text).collect();
    let mut notices: Vec<(&str, String)> =
        drawn_texts.iter().filter(|t| t.contains(IN_NOTICE)).map(|t| ("drawn", t.clone())).collect();
    let mut origins: Vec<(&str, String)> =
        drawn_texts.iter().filter(|t| t.starts_with(ORIGIN)).map(|t| ("drawn", t.clone())).collect();
    let up = app.build_a11y_tree();
    for (_, n) in up.nodes.iter().filter(|(_, n)| n.role() == Role::ListItem) {
        if let Some(l) = n.label().filter(|l| l.contains(IN_NOTICE)) {
            notices.push(("in the tree", l.to_string()));
            if let Some(d) = n.description() {
                origins.push(("in the tree", d.to_string()));
            }
        }
    }
    for (what, found) in [("notice", &notices), ("origin", &origins)] {
        assert!(
            found.iter().any(|(w, _)| *w == "drawn") && found.iter().any(|(w, _)| *w == "in the tree"),
            "setup: the line's {what} is drawn and in the tree: {found:?}"
        );
    }

    let mark = super::mail_host::marked("\u{202E}");
    let direction = |c: char| matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}');
    let mut wrong = Vec::new();
    for (what, found) in [("notice", &notices), ("origin", &origins)] {
        for (where_, s) in found {
            if s.chars().any(|c| c.is_control() || direction(c)) {
                wrong.push(format!("{where_}, the {what}: a control or direction character is in the line as itself: {s:?}"));
            }
        }
    }
    // What is wrong with one name as shown: (where, which, the shown text, the words the break joins, the words on
    // each side of the mark).
    let check = |where_: &str, what: &str, shown: &str, broken: &str, around: (&str, &str)| -> Vec<String> {
        let at = format!("{where_}, the {what}");
        let mut wrong = Vec::new();
        if !shown.contains(broken) {
            wrong.push(format!("{at}: the line break is not a space (no {broken:?}): {shown:?}"));
        }
        let marked_at = format!("{} {mark}{}", around.0, around.1);
        if !shown.contains(&marked_at) {
            wrong.push(format!("{at}: « {mark} » does not stand in the override's place (no « {marked_at} »): {shown:?}"));
        }
        if !shown.ends_with(ELLIPSIS) {
            wrong.push(format!("{at}: the name of 120 characters is not cut with « … »: {shown:?}"));
            return wrong;
        }
        if shown.contains('Q') {
            wrong.push(format!("{at}: characters after the 80th are shown: {shown:?}"));
        }
        wrong.extend(cut_at_80(&at, shown));
        let n = shown.trim_end_matches(ELLIPSIS).graphemes(true).count();
        if n != 80 {
            wrong.push(format!("{at}: the cut keeps {n} characters as shown, not 80: {shown:?}"));
        }
        wrong
    };
    let quote_end = "\u{201d} \u{2014} its thread \u{201c}";
    for (where_, s) in &notices {
        let a = s.find('\u{201c}').map(|a| a + '\u{201c}'.len_utf8());
        let b = s.find(quote_end);
        let c = s.rfind("\u{201d} was deleted.");
        match (a, b, c) {
            (Some(a), Some(b), Some(c)) if a <= b && b + quote_end.len() <= c => {
                wrong.extend(check(where_, "title", &s[a..b], "Line one ", ("one", "reversed")));
                wrong.extend(check(where_, "thread's name", &s[b + quote_end.len()..c], "Old drafts ", ("drafts", "gone")));
            }
            _ => wrong.push(format!("{where_}: the notice is not « “{{title}}” — its thread “{{name}}” was deleted. »: {s:?}")),
        }
    }
    for (where_, s) in &origins {
        match s.strip_prefix(ORIGIN).and_then(|d| d.strip_suffix('.')) {
            Some(d) => wrong.extend(check(where_, "device's name", d, "Kitchen phone ", ("phone", "tablet"))),
            None => wrong.push(format!("{where_}: the origin is not « Last written on {{device}}. »: {s:?}")),
        }
    }
    assert!(wrong.is_empty(), "RD5, the section on documents whose thread was deleted:\n{}", wrong.join("\n"));
}

/// RD5, the group's row of the same section (decision made by Claude Fable 5.2 (2026-12-09), based on principles set
/// by the project owner (2026-11-14): a text received from another device and placed in a sentence is treated one
/// way, whatever its field): « All of “{name}” » shows the deleted thread's name with its marks, a line break as a
/// space, cut at 80 characters as shown with « … ». The row is drawn only for a group of more than one document, so
/// the thread holds two. Read in the drawn texts that start « All of “ », the name up to the closing « ” » (the row
/// goes on with its count, « (2 documents) »). The row is also a label in the tree, with the same text as drawn
/// (C-ALRT AL1); its three buttons name the thread in the tree too, held by the test that follows.
#[test]
fn rd5_the_group_row_of_a_deleted_thread_shows_its_name_as_a_received_title_is() {
    let mut f = fx("rd5-orphan-group");
    let head = "Old\ndrafts \u{202E}gone ";
    let thread_name = format!("{head}{}{}", "h".repeat(80 - head.chars().count()), "Q".repeat(40));
    assert_eq!(thread_name.chars().count(), 120, "setup: the thread's name has 120 characters");
    let store = f.l.store.clone();
    let t = f.l.app.rt.block_on(store.create_thread(Thread::new(thread_name.clone(), String::new()))).unwrap().id_string().unwrap();
    let docs = f.l.docs();
    for title in ["Kept A", "Kept B"] {
        f.l.app.rt.block_on(docs.create(new_user_document(title, &t, "text"))).expect("a document");
    }
    f.l.app.rt.block_on(store.soft_delete_thread(&t)).expect("the thread is deleted");
    alerts_open(&mut f, LARGE);

    const ROW: &str = "All of \u{201c}";
    let app = f.app();
    app.build_scene(W, H);
    crate::text::take_drawn();
    app.build_scene(W, H);
    let rows: Vec<(&str, String)> = crate::text::take_drawn()
        .into_iter()
        .map(|d| d.text)
        .filter(|t| t.starts_with(ROW))
        .map(|t| ("drawn", t))
        .collect();
    assert!(!rows.is_empty(), "setup: the group's row is drawn: {rows:?}");

    let mark = super::mail_host::marked("\u{202E}");
    let direction = |c: char| matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}');
    let mut wrong = Vec::new();
    for (where_, s) in &rows {
        if s.chars().any(|c| c.is_control() || direction(c)) {
            wrong.push(format!("{where_}: a control or direction character is in the row as itself: {s:?}"));
        }
        let Some(name) = s.strip_prefix(ROW).and_then(|r| r.rfind('\u{201d}').map(|e| &r[..e])) else {
            wrong.push(format!("{where_}: the row is not « All of “{{name}}” … »: {s:?}"));
            continue;
        };
        if !name.contains("Old drafts ") {
            wrong.push(format!("{where_}: the line break is not a space: {name:?}"));
        }
        if !name.contains(&format!("drafts {mark}gone")) {
            wrong.push(format!("{where_}: « {mark} » does not stand in the override's place: {name:?}"));
        }
        if !name.ends_with(ELLIPSIS) {
            wrong.push(format!("{where_}: the name of 120 characters is not cut with « … »: {name:?}"));
            continue;
        }
        if name.contains('Q') {
            wrong.push(format!("{where_}: characters after the 80th are shown: {name:?}"));
        }
        wrong.extend(cut_at_80(where_, name));
        let n = name.trim_end_matches(ELLIPSIS).graphemes(true).count();
        if n != 80 {
            wrong.push(format!("{where_}: the cut keeps {n} characters as shown, not 80: {name:?}"));
        }
    }
    assert!(wrong.is_empty(), "RD5, the group's row of a deleted thread:\n{}", wrong.join("\n"));
}

/// RD5: « A group's three buttons name their thread in the tree. » In the section on documents whose thread was
/// deleted, each group's buttons are named « Move all of “{name}” to a thread… », « All of “{name}” in a new
/// thread… » and « Trash all of “{name}” », the thread's name shown as a received title is: its marks, a line break
/// as a space, cut at 80 characters as shown with « … ». Their drawn labels stay as they are. Two deleted threads of
/// two documents each: one named « Garden », one named with a line break, a direction override and 120 characters.
/// Held: each group's three buttons, the three that follow its row in the tree (AL1), carry those names word for
/// word; the six names differ; « Move all to a thread… », « All in a new thread… » and « Trash all » are each drawn
/// once per group; a screen reader's Click on each group's « Trash all of “…” » trashes that group's documents only.
#[test]
fn rd5_a_groups_three_buttons_name_their_thread_in_the_tree_as_a_received_title_is() {
    let mut f = fx("rd5-group-buttons");
    const PLAIN: &str = "Garden";
    let head = "Old\ndrafts \u{202E}gone ";
    let long = format!("{head}{}{}", "h".repeat(80 - head.chars().count()), "Q".repeat(40));
    assert_eq!(long.chars().count(), 120, "setup: the long thread's name has 120 characters");
    // The long name as shown: the break a space, the override its mark, then as many letters as make 80 shown
    // characters, and « … ».
    let shown_head = format!("Old drafts {}gone ", super::mail_host::marked("\u{202E}"));
    let long_shown = format!("{shown_head}{}{ELLIPSIS}", "h".repeat(80 - shown_head.graphemes(true).count()));

    // The two threads, each with two documents, deleted by another hand.
    let store = f.l.store.clone();
    let docs = f.l.docs();
    let mut threads: Vec<(String, Vec<String>)> = Vec::new();
    for (name, titles) in [(PLAIN.to_string(), ["Seeds", "Beds"]), (long.clone(), ["Kept A", "Kept B"])] {
        let t = f.l.app.rt.block_on(store.create_thread(Thread::new(name, String::new()))).unwrap().id_string().unwrap();
        let ids: Vec<String> = titles
            .iter()
            .map(|title| f.l.app.rt.block_on(docs.create(new_user_document(*title, &t, "text"))).expect("a document").id)
            .collect();
        f.l.app.rt.block_on(store.soft_delete_thread(&t)).expect("the thread is deleted");
        threads.push((t, ids));
    }
    alerts_open(&mut f, LARGE);
    {
        let groups = alerts_panel(&f.l.app).orphans().groups();
        assert_eq!(groups.len(), 2, "setup: two deleted threads are listed");
        assert!(groups.iter().all(|g| g.ids.len() == 2), "setup: each group holds two documents");
    }
    let (garden, other) = (threads[0].1.clone(), threads[1].1.clone());

    // The drawn labels, unchanged: each drawn once per group.
    let mut wrong = Vec::new();
    for label in ["Move all to a thread\u{2026}", "All in a new thread\u{2026}", TRASH_ALL] {
        let at = drawn(&f.l.app, label);
        if at.len() != 2 {
            wrong.push(format!("« {label} » is drawn {} times, not once per group of the two: {at:?}", at.len()));
        }
    }
    assert!(wrong.is_empty(), "RD5, the group's buttons as drawn:\n{}", wrong.join("\n"));

    // The tree: each group's row, then its three buttons (AL1).
    let named = |shown: &str| -> [String; 3] {
        [
            format!("Move all of \u{201c}{shown}\u{201d} to a thread\u{2026}"),
            format!("All of \u{201c}{shown}\u{201d} in a new thread\u{2026}"),
            format!("Trash all of \u{201c}{shown}\u{201d}"),
        ]
    };
    let t = T::of(f.app());
    let order = t.order();
    let rows: Vec<(String, Vec<String>)> = order
        .iter()
        .enumerate()
        .filter(|(_, id)| t.role(**id) == Some(Role::Label) && t.spoken(**id).starts_with("All of \u{201c}"))
        .map(|(i, id)| {
            let buttons = order[i + 1..]
                .iter()
                .take_while(|b| t.role(**b).is_some_and(|r| BUTTONS.contains(&r)))
                .map(|b| t.spoken(*b))
                .collect();
            (t.spoken(*id), buttons)
        })
        .collect();
    assert_eq!(rows.len(), 2, "setup: each group's row is in the tree:\n{}", t.dump());
    assert!(rows.iter().all(|(_, b)| b.len() == 3), "setup: three buttons follow each group's row: {rows:?}");
    let garden_row = format!("All of \u{201c}{PLAIN}\u{201d}");
    let mut six = std::collections::HashSet::new();
    for (row, buttons) in &rows {
        let shown = if row.starts_with(&garden_row) { PLAIN } else { long_shown.as_str() };
        for (got, want) in buttons.iter().zip(named(shown)) {
            if *got != want {
                wrong.push(format!("under « {row} », a button is named {got:?}, not {want:?}"));
            }
            six.insert(got.clone());
        }
    }
    if six.len() != 6 {
        wrong.push(format!("the two groups' six buttons carry {} different names, not 6: {six:?}", six.len()));
    }
    assert!(wrong.is_empty(), "RD5, the group's buttons in the tree:\n{}", wrong.join("\n"));

    // A screen reader's Click on each group's « Trash all of “…” » trashes that group's documents only.
    let t = T::of(f.app());
    let node = t
        .find(Some(Role::Button), &named(PLAIN)[2], false)
        .unwrap_or_else(|| panic!("« Trash all » of « {PLAIN} » is in the tree:\n{}", t.dump()));
    sr(f.app(), node, Action::Click);
    for id in &garden {
        if !f.trashed(id) {
            wrong.push(format!("« Trash all » of « {PLAIN} » does not trash its document {id}"));
        }
    }
    for id in &other {
        if f.trashed(id) {
            wrong.push(format!("« Trash all » of « {PLAIN} » trashes the other group's document {id}"));
        }
    }
    // The first group's action says what it did in a notice drawn on top, and a screen reader's action goes to the
    // window on top only (SQ11c): close it with Escape, as a person would, before acting on the second group.
    press(f.app(), Key::Named(NamedKey::Escape), ModifiersState::empty());
    let t = T::of(f.app());
    let node = t
        .find(Some(Role::Button), &named(&long_shown)[2], false)
        .unwrap_or_else(|| panic!("« Trash all » of the long name is in the tree:\n{}", t.dump()));
    sr(f.app(), node, Action::Click);
    for id in &other {
        if !f.trashed(id) {
            wrong.push(format!("« Trash all » of the long name does not trash its document {id}"));
        }
    }
    assert!(wrong.is_empty(), "RD5, a screen reader's Click on each group's « Trash all »:\n{}", wrong.join("\n"));
}

/// RD5: « the cut never falls inside a character (a letter with its accents, an emoji) »: the title's 80th
/// character is `eightieth`.
fn cut_never_splits(what: &str, eightieth: &str) {
    let mut f = fx(&format!("rd5-cut-{what}"));
    let title = format!("{}{eightieth}{}", "b".repeat(79), "c".repeat(30));
    assert_eq!(title.graphemes(true).count(), 110, "setup: the title has 110 characters, its 80th « {eightieth} »");
    alerted(&mut f, &title);
    alerts_open(&mut f, LARGE);
    let found = alert_sentences(f.app());
    assert!(!found.is_empty(), "setup: the alert's sentence is drawn and named");
    let bounds: Vec<usize> = title.grapheme_indices(true).map(|(i, _)| i).chain(std::iter::once(title.len())).collect();
    let mut wrong = Vec::new();
    for (where_, s) in &found {
        let Some(q) = quoted(s) else {
            wrong.push(format!("{where_}: the title is not between the sentence's quotation marks: {s:?}"));
            continue;
        };
        if !q.ends_with(ELLIPSIS) {
            wrong.push(format!("{where_}: the title of 110 characters is not cut with « … »: {q:?}"));
        }
        let kept = q.trim_end_matches(ELLIPSIS);
        if !title.starts_with(kept) || !bounds.contains(&kept.len()) {
            wrong.push(format!("{where_}: the cut falls inside a character: it keeps {:?} of {:?}", kept.chars().rev().take(3).collect::<String>(), eightieth));
        }
    }
    assert!(wrong.is_empty(), "RD5, {what}:\n{}", wrong.join("\n"));
}

#[test]
fn rd5_the_cut_never_splits_a_letter_with_its_accent() {
    cut_never_splits("accent", "e\u{0301}");
}

#[test]
fn rd5_the_cut_never_splits_an_emoji() {
    cut_never_splits("emoji", "\u{1F1E8}\u{1F1ED}");
}

/// A thread holding « Kept A » and « Kept B », deleted by another hand; the Alerts window open with its group.
/// The thread's id and the two documents'.
fn deleted_group(f: &mut Fx) -> (String, Vec<String>) {
    let store = f.l.store.clone();
    let t = f.l.app.rt.block_on(store.create_thread(Thread::new("Gone".into(), String::new()))).unwrap().id_string().unwrap();
    let docs = f.l.docs();
    let ids: Vec<String> = ["Kept A", "Kept B"]
        .iter()
        .map(|title| f.l.app.rt.block_on(docs.create(new_user_document(*title, &t, "text"))).expect("a document").id)
        .collect();
    f.l.app.rt.block_on(store.soft_delete_thread(&t)).expect("the thread is deleted");
    alerts_open(f, LARGE);
    (t, ids)
}

/// A document arrives in the deleted thread after the frame, and the window is refreshed, with no frame.
fn arrives_late(f: &mut Fx, thread: &str) -> String {
    let docs = f.l.docs();
    let id = f.l.app.rt.block_on(docs.create(new_user_document("Late arrival", thread, "text"))).expect("a document in the deleted thread").id;
    f.l.app.refresh_alerts();
    let waiting: Vec<String> = f.l.app.rt.block_on(docs.orphans_of_deleted_threads()).expect("the waiting documents read").into_iter().map(|o| o.id).collect();
    assert!(waiting.contains(&id), "setup: the late document waits with its thread's group");
    id
}

/// RD5: « « Trash all » trashes the documents its group showed in the last frame drawn; a document that arrived
/// since is not trashed with them », by the pointer.
#[test]
fn rd5_trash_all_by_the_pointer_trashes_what_its_group_showed_in_the_last_frame() {
    let mut f = fx("rd5-trash-all-pointer");
    let (thread, shown) = deleted_group(&mut f);
    let at = drawn(&f.l.app, TRASH_ALL);
    assert_eq!(at.len(), 1, "setup: the group's « Trash all » is drawn once: {at:?}");
    let late = arrives_late(&mut f, &thread);
    click(f.app(), centre(at[0]));
    let mut wrong = Vec::new();
    for id in &shown {
        if !f.trashed(id) {
            wrong.push(format!("a document the group showed ({id}) is not trashed"));
        }
    }
    if f.trashed(&late) {
        wrong.push("the document that arrived after the frame is trashed with them".to_string());
    }
    assert!(wrong.is_empty(), "RD5, « Trash all » by the pointer:\n{}", wrong.join("\n"));
}

/// RD5 and AL2: the same, by a screen reader's Click on the node of the tree given with the frame.
#[test]
fn rd5_trash_all_by_a_screen_reader_trashes_what_its_group_showed_in_the_last_frame() {
    let mut f = fx("rd5-trash-all-sr");
    let (thread, shown) = deleted_group(&mut f);
    let t = T::of(f.app());
    // In the tree a group's button now carries its thread's name, « Gone » (C-READ RD5).
    let node = t.find(Some(Role::Button), "Trash all of \u{201c}Gone\u{201d}", false).unwrap_or_else(|| panic!("setup: the group's « Trash all » is in the tree:\n{}", t.dump()));
    let late = arrives_late(&mut f, &thread);
    sr(f.app(), node, Action::Click);
    let mut wrong = Vec::new();
    for id in &shown {
        if !f.trashed(id) {
            wrong.push(format!("a document the group showed ({id}) is not trashed"));
        }
    }
    if f.trashed(&late) {
        wrong.push("the document that arrived after the tree was given is trashed with them".to_string());
    }
    assert!(wrong.is_empty(), "RD5, « Trash all » by a screen reader:\n{}", wrong.join("\n"));
}

/// RD5: « A key acts on the row the last frame outlined. If a refresh has moved the selection since (the outlined
/// row is gone and another took its place), a key does nothing until a frame has drawn the new outline. »
#[test]
fn rd5_a_key_after_a_refresh_that_moved_the_selection_waits_for_the_frame_that_outlines_the_new_row() {
    let mut f = fx("rd5-key");
    for i in 1..=3 {
        alerted(&mut f, &format!("Watched note {i:02}"));
    }
    alerts_open(&mut f, LARGE);
    let rows: Vec<String> = alerts_panel(&f.l.app).rows.iter().map(|r| r.doc_id.clone()).collect();
    down(f.app());
    let outlined = alerts_panel(&f.l.app).selected_row().map(|r| r.doc_id.clone());
    assert_eq!(outlined.as_deref(), Some(rows[1].as_str()), "setup: Down chooses the second alert, and frames outline it");
    let docs = f.l.docs();
    f.l.app.rt.block_on(docs.dismiss_alert(&rows[1])).expect("another hand dismisses it");
    f.l.app.refresh_alerts();
    let moved = alerts_panel(&f.l.app).selected_row().map(|r| r.doc_id.clone()).expect("setup: a row took its place");
    assert_ne!(moved, rows[1], "setup: the refresh moved the selection to the row now at its place");
    let has = |f: &Fx, id: &str| {
        let docs = f.l.docs();
        f.l.app.rt.block_on(docs.has_alert(id)).expect("the alert reads")
    };
    // Before any frame: D does nothing.
    key_only(f.app(), Key::Character("d".into()), ModifiersState::empty());
    let mut wrong = Vec::new();
    for id in rows.iter().filter(|id| **id != rows[1]) {
        if !has(&f, id) {
            wrong.push(format!("D, taken after the refresh and before the next frame, dismissed {id}"));
        }
    }
    // After a frame: D acts on the row now outlined.
    frames(f.app(), 2);
    let now = alerts_panel(&f.l.app).selected_row().map(|r| r.doc_id.clone()).expect("a row is chosen");
    letter(f.app(), "d");
    if has(&f, &now) {
        wrong.push(format!("D, after the frame that outlined it, does not dismiss the row now outlined ({now})"));
    }
    assert!(wrong.is_empty(), "RD5, a key after a refresh:\n{}", wrong.join("\n"));
}

// ======================================================================= RD6: History

/// RD6: « Each version […] is a list item named by its line as the tree says it today; the chosen one holds the
/// tree's focus and follows Up and Down; its buttons follow it, named as drawn (« Use this version ») ».
#[test]
fn rd6_history_the_nodes_each_version_a_list_item_then_use_this_version_and_the_focus_follows() {
    let mut f = fx("rd6-history-nodes");
    history_open(&mut f, 4, LARGE);
    let lines: Vec<String> = history(&f.l.app).commits.iter().map(version_line).collect();
    let mut wrong = Vec::new();
    for (step, want) in [("Down", 0usize), ("Down", 1), ("Down", 2), ("Up", 1)] {
        if step == "Down" {
            down(f.app());
        } else {
            up(f.app());
        }
        assert_eq!(history(&f.l.app).selected, Some(want), "setup: {step} chooses version {want}");
        let t = T::of(f.app());
        let items: Vec<NodeId> = t.items().into_iter().filter(|id| lines.contains(&t.spoken(*id))).collect();
        let names: Vec<String> = items.iter().map(|id| t.spoken(*id)).collect();
        if names != lines {
            wrong.push(format!("after {step}: the versions' list items, in order, are {names:?}, not {lines:?}"));
        }
        for id in &items {
            let b: Vec<String> = t.buttons_after(*id).into_iter().map(|(_, n)| n).collect();
            if b != vec![USE_THIS_VERSION.to_string()] {
                wrong.push(format!("after {step}: « {} » is followed by {b:?}, not « {USE_THIS_VERSION} »", t.spoken(*id)));
            }
            for (bid, n) in t.buttons_after(*id) {
                if !t.carries(bid, Action::Click) {
                    wrong.push(format!("« {n} » after « {} » carries no Click", t.spoken(*id)));
                }
            }
        }
        if t.focused() != (Some(Role::ListItem), lines[want].clone()) {
            wrong.push(format!("after {step}: the focus is {:?}, not the chosen version « {} »", t.focused(), lines[want]));
        }
        if !wrong.is_empty() {
            wrong.push(t.dump());
            break;
        }
    }
    assert!(wrong.is_empty(), "RD6, History:\n{}", wrong.join("\n"));
}

/// A document with versions of different texts: « text » (its first), « Second text », « Third text », each
/// kept with a version. Its id.
fn history_texts(f: &mut Fx) -> String {
    let id = f.l.doc_in(0, "Rewritten note");
    let store = f.l.store.clone();
    let docs = f.l.docs();
    f.l.app.rt.block_on(store.commit_document(&id, "First")).expect("a version");
    for (k, text) in ["Second text", "Third text"].iter().enumerate() {
        let base = f.l.app.rt.block_on(docs.read(&id)).unwrap().revision;
        let edit = Edit {
            base,
            title: None,
            content: Some(EditContent::PlainText((*text).into())),
            origin: Origin::Assistant,
            explicit: false,
            pasted_tokens: vec![],
        };
        f.l.app.rt.block_on(docs.save(&id, edit)).expect("a new text");
        f.l.app.rt.block_on(store.commit_document(&id, &format!("Text {}", k + 2))).expect("a version");
    }
    f.l.app.load_workspace_now();
    f.l.app.open_history(&id, "Rewritten note");
    assert!(top_kind(&f.l.app) == Some(WindowKind::History), "setup: History opens on top");
    place(f.app(), LARGE);
    id
}

fn history_state(f: &Fx, id: &str) -> String {
    let docs = f.l.docs();
    let text = f.l.app.rt.block_on(docs.read(id)).unwrap().plain_text();
    let windows: Vec<&str> = f.l.app.windows.iter().map(|w| kind_name(w.content.kind())).collect();
    format!("text {text:?}; notice {:?}; windows {windows:?}", f.said())
}

/// RD6, RD7: « Click on each button of a row that is not chosen acts on that row »: « Use this version » on the
/// oldest version, none chosen, does what Down to it and Enter do.
#[test]
fn rd6_history_a_screen_readers_click_on_use_this_version_of_a_row_not_chosen_uses_that_version() {
    let mut keyed = fx("rd6-history-click-key");
    let kid = history_texts(&mut keyed);
    let last = history(&keyed.l.app).commits.len() - 1;
    for _ in 0..=last {
        down(keyed.app());
    }
    assert_eq!(history(&keyed.l.app).selected, Some(last), "setup: Down chooses the oldest version");
    let before = history_state(&keyed, &kid);
    named(keyed.app(), NamedKey::Enter);
    let want = history_state(&keyed, &kid);
    assert_ne!(want, before, "setup: Enter on the oldest version does something");

    let mut heard = fx("rd6-history-click-sr");
    let hid = history_texts(&mut heard);
    let lines: Vec<String> = history(&heard.l.app).commits.iter().map(version_line).collect();
    let t = T::of(heard.app());
    let item = t
        .items()
        .into_iter()
        .filter(|id| lines.contains(&t.spoken(*id)))
        .nth(last)
        .unwrap_or_else(|| panic!("RD6: the oldest version is a list item:\n{}", t.dump()));
    let b = t
        .buttons_after(item)
        .into_iter()
        .find(|(_, n)| n == USE_THIS_VERSION)
        .map(|(id, _)| id)
        .unwrap_or_else(|| panic!("RD6: « {USE_THIS_VERSION} » follows the oldest version:\n{}", t.dump()));
    sr(heard.app(), b, Action::Click);
    assert_eq!(history_state(&heard, &hid), want, "RD6, RD7: a screen reader's Click on « {USE_THIS_VERSION} » of a version not chosen uses that version, as Down and Enter do");
}

/// RD6: « a Focus chooses the row and brings it into view ».
#[test]
fn rd6_history_a_focus_chooses_the_version_and_brings_it_into_view() {
    let mut f = fx("rd6-history-focus");
    history_open(&mut f, 12, SMALL);
    let c = history_case(&f.l.app);
    let last = history(&f.l.app).commits.len() - 1;
    focus_brings_in(f.app(), &c);
    assert_eq!(history(&f.l.app).selected, Some(last), "RD6: a screen reader's Focus on a version chooses it");
}

/// RD6: « History draws a keys line at the top of its body: « Up and Down choose a version, Enter uses it. Escape
/// closes. » », in the tree and drawn, above the first version.
#[test]
fn rd6_history_draws_and_says_its_keys_line_at_the_top_of_its_body() {
    let mut f = fx("rd6-history-keys");
    history_open(&mut f, 3, LARGE);
    let t = T::of(f.app());
    assert!(t.says(HISTORY_KEYS), "RD6: the tree says « {HISTORY_KEYS} »:\n{}", t.dump());
    let at = drawn(&f.l.app, HISTORY_KEYS);
    let body = top_body(&f.l.app);
    assert!(
        at.len() == 1 && at[0].y0 >= body.y0 - 0.5 && at[0].y0 < body.y0 + 30.0,
        "RD6: the keys line is drawn once, at the top of the body ({body:?}): {at:?}"
    );
    let first = history(&f.l.app).drawn_message(0);
    let row_top = drawn(&f.l.app, &first).iter().map(|r| r.y0).fold(f64::MAX, f64::min);
    assert!(at[0].y1 <= row_top + 0.5, "RD6: the keys line is above the first version");
}

/// RD6: « Up and Down in History keep the chosen version wholly in view ».
#[test]
fn rd6_history_up_and_down_keep_the_chosen_version_wholly_in_view() {
    let mut f = fx("rd6-history-scroll");
    history_open(&mut f, 12, SMALL);
    let n = history(&f.l.app).commits.len();
    let mut steps: Vec<(bool, usize)> = (0..n).map(|i| (true, i)).collect();
    steps.extend((0..n - 1).rev().map(|i| (false, i)));
    for (is_down, i) in steps {
        if is_down {
            down(f.app());
        } else {
            up(f.app());
        }
        assert_eq!(history(&f.l.app).selected, Some(i), "setup: the keys choose version {i}");
        let witness = history(&f.l.app).drawn_message(i);
        let (top, bottom) = history_area(&f.l.app);
        if let Err(e) = drawn_between(&f.l.app, &witness, top, bottom) {
            panic!("RD6: the chosen version {i} is drawn whole after {}: {e}", if is_down { "Down" } else { "Up" });
        }
    }
}

// ======================================================================= RD6: Previous values

/// RD6: « each previous value, is a list item named by its line […]; the chosen one holds the tree's focus and
/// follows Up and Down; its buttons follow it, named as drawn (« Restore », « Remove from list ») ».
#[test]
fn rd6_previous_values_the_nodes_each_item_a_list_item_then_its_buttons_and_the_focus_follows() {
    let mut f = fx("rd6-previous-nodes");
    previous_open(&mut f, 3, LARGE);
    let rows: Vec<String> = previous(&f.l.app).rows.iter().map(previous_words).collect();
    let mut wrong = Vec::new();
    for step in ["Down", "Down", "Up"] {
        if step == "Down" {
            down(f.app());
        } else {
            up(f.app());
        }
        let chosen = previous(&f.l.app).selected;
        let t = T::of(f.app());
        let items: Vec<NodeId> = t.items().into_iter().filter(|id| rows.iter().any(|r| t.spoken(*id).contains(r.as_str()))).collect();
        let named: Vec<String> = items.iter().map(|id| t.spoken(*id)).collect();
        let in_order = named.len() == rows.len() && named.iter().zip(&rows).all(|(n, r)| n.contains(r.as_str()));
        if !in_order {
            wrong.push(format!("after {step}: the previous values' list items, in order, are {named:?}; each should hold its row's words {rows:?}"));
        }
        for (id, r) in items.iter().zip(previous(&f.l.app).rows.iter()) {
            let b: Vec<String> = t.buttons_after(*id).into_iter().map(|(_, n)| n).collect();
            let want: Vec<String> = if r.can_restore { vec![RESTORE.into(), REMOVE_FROM_LIST.into()] } else { vec![REMOVE_FROM_LIST.into()] };
            if b != want {
                wrong.push(format!("after {step}: « {} » is followed by {b:?}, not {want:?}", t.spoken(*id)));
            }
        }
        let f_name = t.focused();
        if f_name.0 != Some(Role::ListItem) || !f_name.1.contains(rows[chosen].as_str()) {
            wrong.push(format!("after {step}: the focus is {f_name:?}, not the chosen item « {} »", rows[chosen]));
        }
        if !wrong.is_empty() {
            wrong.push(t.dump());
            break;
        }
    }
    assert!(wrong.is_empty(), "RD6, Previous values:\n{}", wrong.join("\n"));
}

/// What Previous values leaves: the threads whose previous value is still listed, by name; the notices; the
/// windows.
fn previous_state(f: &Fx) -> String {
    let store = f.l.store.clone();
    let recs = f.l.app.rt.block_on(store.list_pending_row_recoveries()).expect("the list reads");
    let mut names: Vec<String> = recs
        .iter()
        .map(|r| f.l.app.rt.block_on(store.get_thread(&r.row_id)).map(|t| t.name).unwrap_or_else(|_| "?".into()))
        .collect();
    names.sort();
    let said = f.l.app.windows.iter().find_map(|w| match &w.content {
        WindowContent::PreviousValues(p) => Some(p.notice().map(str::to_string)),
        _ => None,
    });
    let windows: Vec<&str> = f.l.app.windows.iter().map(|w| kind_name(w.content.kind())).collect();
    format!("listed {names:?}; notice {:?}; window's notice {said:?}; windows {windows:?}", f.said())
}

/// RD6, RD7: a screen reader's Click on « Restore » and on « Remove from list » of an item not chosen acts on that
/// item, as Down to it and R or X do.
#[test]
fn rd6_previous_values_a_screen_readers_click_on_each_button_of_a_row_not_chosen_acts_on_that_row() {
    for (name, key) in [(RESTORE, "r"), (REMOVE_FROM_LIST, "x")] {
        let mut keyed = fx(&format!("rd6-previous-click-key-{key}"));
        previous_open(&mut keyed, 3, LARGE);
        let target = previous(&keyed.l.app).rows.last().unwrap().label.clone();
        let pos = previous(&keyed.l.app).rows.iter().position(|r| r.label == target).unwrap();
        for _ in 0..pos {
            down(keyed.app());
        }
        assert_eq!(previous(&keyed.l.app).selected, pos, "setup: Down chooses « {target} »");
        letter(keyed.app(), key);
        let want = previous_state(&keyed);

        let mut heard = fx(&format!("rd6-previous-click-sr-{key}"));
        previous_open(&mut heard, 3, LARGE);
        let row = previous(&heard.l.app).rows.iter().find(|r| r.label == target).map(previous_words).expect("the same item");
        assert_ne!(previous(&heard.l.app).rows[previous(&heard.l.app).selected].label, target, "setup: « {target} » is not the chosen item");
        let t = T::of(heard.app());
        let item = t.find(Some(Role::ListItem), &row, true).unwrap_or_else(|| panic!("RD6: « {target} » is a list item:\n{}", t.dump()));
        let b = t
            .buttons_after(item)
            .into_iter()
            .find(|(_, n)| n == name)
            .map(|(id, _)| id)
            .unwrap_or_else(|| panic!("RD6: « {name} » follows « {target} »:\n{}", t.dump()));
        sr(heard.app(), b, Action::Click);
        assert_eq!(previous_state(&heard), want, "RD6, RD7: a screen reader's Click on « {name} » of « {target} », not chosen, does what {key} on it does");
    }
}

/// RD6 and AL2: « an action on a row gone does nothing »: the item is removed from the list by another hand, the
/// window refreshed; a Click on its « Restore » from the tree given before changes nothing.
#[test]
fn rd6_previous_values_an_action_on_a_row_gone_does_nothing() {
    let mut f = fx("rd6-previous-gone");
    previous_open(&mut f, 3, LARGE);
    let gone = previous(&f.l.app).rows[1].clone_row();
    let t = T::of(f.app());
    let item = t.find(Some(Role::ListItem), &previous_words(&gone), true).unwrap_or_else(|| panic!("RD6: the item is a list item:\n{}", t.dump()));
    let b = t
        .buttons_after(item)
        .into_iter()
        .find(|(_, n)| n == RESTORE)
        .map(|(id, _)| id)
        .unwrap_or_else(|| panic!("RD6: « {RESTORE} » follows the item:\n{}", t.dump()));
    let store = f.l.store.clone();
    f.l.app.rt.block_on(store.resolve_row_recovery(&gone.id)).expect("another hand removes it");
    f.l.app.refresh_previous_values();
    frames(f.app(), 2);
    let before = previous_state(&f);
    f.l.app.a11y_action(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: b, data: None });
    frames(f.app(), 2);
    assert_eq!(previous_state(&f), before, "RD6, AL2: a Click on a gone item's « {RESTORE} » does nothing");
}

/// A previous value's row, copied (the panel's row has no `Clone`).
trait CloneRow {
    fn clone_row(&self) -> crate::panels::PreviousValueRow;
}

impl CloneRow for crate::panels::PreviousValueRow {
    fn clone_row(&self) -> crate::panels::PreviousValueRow {
        crate::panels::PreviousValueRow {
            id: self.id.clone(),
            label: self.label.clone(),
            device: self.device.clone(),
            when: self.when.clone(),
            can_restore: self.can_restore,
        }
    }
}

/// RD6: « a Focus chooses the row and brings it into view ».
#[test]
fn rd6_previous_values_a_focus_chooses_the_item_and_brings_it_into_view() {
    let mut f = fx("rd6-previous-focus");
    previous_open(&mut f, 10, SMALL);
    let c = previous_case(&f.l.app);
    let last = previous(&f.l.app).rows.len() - 1;
    focus_brings_in(f.app(), &c);
    assert_eq!(previous(&f.l.app).selected, last, "RD6: a screen reader's Focus on an item chooses it");
}
