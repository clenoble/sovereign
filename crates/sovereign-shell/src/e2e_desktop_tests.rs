//! The desktop's half of the end-to-end test: six steps of a person's ordinary day, on a real
//! profile, then a relaunch (the project owner, 2026-11-25: the functions' test and each
//! interface's test kept apart).
//!
//! **Two things per step, and nothing else:**
//! - **reach**: the person's gesture arrives at the function;
//! - **show**: what the function now holds is shown in the accessibility tree, and is shown again
//!   after a relaunch.
//!
//! Whether the function did the right thing to her data is the functions' test's, not this one's.
//! So this test never writes an expected value of its own about the data: every value it checks
//! the tree against is read, at run time, from the store and the document service the shell uses
//! in that same launch (the lanes' names and order, the documents and their times, a document's
//! title and text). The only literals are the names and the text the steps themselves type.
//!
//! **Twins**, where a gesture changes the store (a new document, a save): the profile is copied
//! after the setup; on one copy the session makes the gesture, on the other the function is called
//! directly with the arguments the gesture should carry. Reach holds when the two stores then agree
//! on what the step changes (each document's lane, title and text).
//!
//! Each launch is this test binary in a child process, on a profile of its own
//! (`SOVEREIGN_DATA_DIR`), with a real setup and a real login as the ordinary persona, as the walk
//! of what she sees (`shown_walk_tests.rs`) does. A child reports each step's outcome on its own
//! line; the parent asserts them all at the end, so one failing step does not hide the others.
//!
//! The canvas is designed for sight and the mouse (the project owner, 2026-11-25): moving through
//! the documents in time, and opening one, are done by the pointer, and that is their reach here.
//! The lanes, a new document, editing and saving are reached by the keyboard and the screen
//! reader, as the tree offers them.
//!
//! Written by its test author before any code changes. Whoever implements makes it pass **without
//! editing this file**; a test that looks wrong is reported, never worked around.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::Write as _;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

use accesskit::{Action, ActionRequest, Node, NodeId, Role as AkRole, TreeId, TreeUpdate};
use sovereign_editor::host::ClipboardPrivacy;
use vello::kurbo;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::editor_v2::{self, SystemClipboard};
use super::first_run_tests::{
    first_frame, fill_wizard, frames_until, login_settled, press_finish, setup_settled, shut_runtime, submit_login, DURESS,
    H, PRIMARY, W,
};
use super::{App, WindowContent};

const CHILD_VAR: &str = "E2E_DESKTOP_CHILD";
const OUT_VAR: &str = "E2E_DESKTOP_OUT";
/// The new document's id, handed to the launch after the relaunch.
const DOC_VAR: &str = "E2E_DESKTOP_DOC";

const STEP_LANES: &str = "1. next / previous lane";
const STEP_TIME: &str = "2. next / previous document in time, by the pointer";
const STEP_NEW: &str = "3. new document";
const STEP_OPEN: &str = "4. open, by the pointer";
const STEP_EDIT: &str = "5. edit";
const STEP_SAVE: &str = "6. save";
const STEP_RELAUNCH: &str = "after a relaunch";

/// The documents her day starts with, typed by the setup of this test: a title, and how many
/// hours ago it was last written. One per lane after the first, so no two share a deck.
const FIXTURES: [(&str, i64); 3] = [("Morning walk notes", 18), ("Shopping list", 12), ("Garden plan", 6)];

/// What step 5 types into the new document.
const TYPED: &str = "An ordinary day, written down";

/// The name a lane's menu gives the row that creates a document, as drawn.
const NEW_DOCUMENT_ROW: &str = "New document";

// ============================================================ the launches

fn out(line: &str) {
    let path = std::env::var_os(OUT_VAR).expect("the output file");
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).expect("open the output file");
    writeln!(f, "{}", line.replace('\n', "\\n")).expect("write the output file");
}

/// One outcome of one step, for the parent to assert.
fn result(step: &str, part: &str, ok: bool, detail: impl AsRef<str>) {
    let detail = detail.as_ref().replace('\t', " ");
    out(&format!("result\t{step}\t{part}\t{}\t{detail}", if ok { "ok" } else { "FAIL" }));
}

fn end(mut app: App) {
    shut_runtime(&mut app);
    std::mem::forget(app);
}

fn quit(mut app: App) {
    let _ = app.request_quit();
    frames(&mut app, 2);
    end(app);
}

fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.build_scene(W, H);
    }
}

/// A clipboard in memory: no launch touches the clipboard of the machine it runs on.
#[derive(Default)]
struct MemClipboard(Option<String>);
impl SystemClipboard for MemClipboard {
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

/// A shell as a launch starts it, its canvas the size of the test's view, so a pointer lands
/// where the drawing put things.
fn start() -> App {
    editor_v2::use_test_system_clipboard(Box::new(MemClipboard::default()));
    let mut app = App::new();
    app.test_view = Some((W, H));
    app
}

fn login(app: &mut App) {
    first_frame(app);
    submit_login(app, PRIMARY);
    assert!(frames_until(app, 240, login_settled), "the login ends");
    assert!(!app.locked, "the ordinary persona opens: {:?}", app.auth_form.error);
    app.load_workspace_now();
    frames(app, 3);
    let notice = app.notice.as_ref().map(|n| n.said.clone());
    assert!(notice.is_none(), "precondition: no notice over the workspace after the login, which would take the gestures: {notice:?}");
}

// ------------------------------------------------------------- the gestures

/// A key as the window hands it: `window_event`'s key arm, with the modifiers it holds.
fn press(app: &mut App, key: Key, text: Option<&str>, mods: ModifiersState) {
    editor_v2::set_modifiers(mods);
    app.key_pressed(&key, text, mods);
    editor_v2::set_modifiers(ModifiersState::empty());
    frames(app, 2);
}

fn named(app: &mut App, k: NamedKey) {
    let text = if k == NamedKey::Space { Some(" ") } else { None };
    press(app, Key::Named(k), text, ModifiersState::empty());
}

fn character(app: &mut App, c: &str, mods: ModifiersState) {
    let text = if mods.is_empty() { Some(c) } else { None };
    press(app, Key::Character(c.into()), text, mods);
}

/// Text typed key by key, as a keyboard sends it.
fn type_text(app: &mut App, s: &str) {
    for c in s.chars() {
        if c == ' ' {
            named(app, NamedKey::Space);
        } else {
            character(app, &c.to_string(), ModifiersState::empty());
        }
    }
}

/// A screen reader's action on a node.
fn sr(app: &mut App, action: Action, id: NodeId) {
    app.a11y_action(ActionRequest { action, target_tree: TreeId::ROOT, target_node: id, data: None });
    frames(app, 2);
}

// ------------------------------------------------------- what a screen reader has

/// What a screen reader holds: every update the shell sent, applied in order (the shell's tree,
/// then the open document's editor updates, as `render` pushes them).
#[derive(Default)]
struct Heard {
    nodes: HashMap<NodeId, Node>,
    root: Option<NodeId>,
    focus: Option<NodeId>,
}

impl Heard {
    fn apply(&mut self, u: TreeUpdate) {
        if let Some(t) = &u.tree {
            self.root = Some(t.root);
        }
        for (id, n) in u.nodes {
            self.nodes.insert(id, n);
        }
        self.focus = Some(u.focus);
    }
}

/// The tree as it reads now: the nodes reachable from the root, in document order, and the focus.
struct View {
    order: Vec<(NodeId, Node)>,
    focus: NodeId,
}

fn look(app: &mut App, heard: &mut Heard) -> View {
    frames(app, 2);
    heard.apply(app.build_a11y_tree());
    for u in app.a11y_frame_updates() {
        heard.apply(u);
    }
    let mut order = Vec::new();
    let mut seen = HashSet::new();
    let mut stack: Vec<NodeId> = heard.root.into_iter().collect();
    while let Some(id) = stack.pop() {
        if !seen.insert(id) {
            continue;
        }
        if let Some(n) = heard.nodes.get(&id) {
            order.push((id, n.clone()));
            for c in n.children().iter().rev() {
                stack.push(*c);
            }
        }
    }
    View { order, focus: heard.focus.unwrap_or(NodeId(0)) }
}

impl View {
    fn node(&self, id: NodeId) -> Option<&Node> {
        self.order.iter().find(|(i, _)| *i == id).map(|(_, n)| n)
    }

    /// What Narrator receives for the node.
    fn spoken(&self, id: NodeId) -> String {
        if self.node(id).is_none() {
            return String::new();
        }
        crate::a11y_spoken::spoken_name(&self.order, id)
    }

    /// The node and every node under it, in document order.
    fn subtree(&self, id: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut stack = vec![id];
        while let Some(i) = stack.pop() {
            if let Some(n) = self.node(i) {
                out.push(i);
                for c in n.children().iter().rev() {
                    stack.push(*c);
                }
            }
        }
        out
    }

    /// The text a field says: its value, or else the text runs under it, in order.
    fn text_of(&self, id: NodeId) -> String {
        if let Some(v) = self.node(id).and_then(|n| n.value()) {
            return v.to_string();
        }
        self.subtree(id)
            .into_iter()
            .filter_map(|i| self.node(i).filter(|n| n.role() == AkRole::TextRun).and_then(|n| n.value()).map(str::to_string))
            .collect()
    }

    /// Every value the open document's editor window holds in the tree, or `None` when no editor
    /// window is in it.
    fn editor_values(&self) -> Option<Vec<String>> {
        self.node(editor_v2::EDITOR_CONTAINER)?;
        Some(
            self.subtree(editor_v2::EDITOR_CONTAINER)
                .into_iter()
                .filter_map(|i| self.node(i).and_then(|n| n.value()).map(str::to_string))
                .collect(),
        )
    }

    /// The buttons whose spoken name holds `name`.
    fn buttons_naming(&self, name: &str) -> Vec<NodeId> {
        self.order
            .iter()
            .filter(|(id, n)| matches!(n.role(), AkRole::Button | AkRole::DefaultButton) && self.spoken(*id).contains(name))
            .map(|(id, _)| *id)
            .collect()
    }

    fn focused_spoken(&self) -> String {
        self.spoken(self.focus)
    }

    /// Whether a node says `docs` documents and `lanes` lanes (the canvas's summary line).
    fn says_counts(&self, docs: usize, lanes: usize) -> bool {
        self.order.iter().any(|(id, _)| says_counts(&self.spoken(*id), docs, lanes))
    }

    /// The spoken names that mention documents, for a failure's message.
    fn about_documents(&self) -> Vec<String> {
        self.order.iter().map(|(id, _)| self.spoken(*id)).filter(|s| s.to_lowercase().contains("document")).collect()
    }

    fn dump(&self) -> String {
        self.order.iter().map(|(id, n)| format!("{:?} {:?}", n.role(), self.spoken(*id))).collect::<Vec<_>>().join("\n")
    }
}

/// Whether `said` gives the number `docs` before a word for documents and `lanes` before a word
/// for lanes (one word may sit between, as in « 4 thread lanes »).
fn says_counts(said: &str, docs: usize, lanes: usize) -> bool {
    let mut words: Vec<String> =
        said.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
    words.extend([String::new(), String::new()]);
    let counted = |n: usize, stem: &str| {
        words.windows(3).any(|w| w[0] == n.to_string() && (w[1].starts_with(stem) || w[2].starts_with(stem)))
    };
    counted(docs, "document") && counted(lanes, "lane")
}

// ------------------------------------------------------------- the oracle

/// A live thread as the store holds it, in the store's order.
struct StoreThread {
    id: String,
    name: String,
}

fn store_threads(app: &App) -> Vec<StoreThread> {
    let db = app.db.clone().expect("a store after the login");
    app.rt
        .block_on(db.list_threads())
        .expect("the store lists its threads")
        .into_iter()
        .filter(|t| t.deleted_at.is_none())
        .filter_map(|t| Some(StoreThread { id: t.id_string()?, name: t.name.clone() }))
        .collect()
}

fn store_docs(app: &App) -> Vec<sovereign_docs::types::DocumentSummary> {
    let docs = app.docs.clone().expect("a document service after the login");
    app.rt.block_on(docs.list(None)).expect("the service lists the documents")
}

fn store_title(app: &App, id: &str) -> String {
    let docs = app.docs.clone().expect("a document service after the login");
    app.rt.block_on(docs.read(id)).expect("the service reads the document").title
}

fn store_text(app: &App, id: &str) -> String {
    let docs = app.docs.clone().expect("a document service after the login");
    app.rt.block_on(docs.read(id)).expect("the service reads the document").plain_text()
}

fn store_ids(app: &App) -> BTreeSet<String> {
    store_docs(app).into_iter().map(|d| d.id).collect()
}

/// What the store holds of each document, as the twins compare it: its lane, its title, its text.
fn snapshot(app: &App, tag: &str) {
    let mut lines: Vec<String> = store_docs(app)
        .into_iter()
        .map(|d| format!("{}\t{}\t{}", d.thread_id, d.title, store_text(app, &d.id)))
        .collect();
    lines.sort();
    for l in lines {
        out(&format!("{tag}\t{l}"));
    }
}

/// The document of the top window, if it is a document window.
fn top_doc(app: &App) -> Option<String> {
    match &app.windows.last()?.content {
        WindowContent::Doc(d) => Some(d.doc_id.clone()),
        _ => None,
    }
}

/// The text the top window's editor holds.
fn editor_text(app: &App) -> Option<String> {
    match &app.windows.last()?.content {
        WindowContent::Doc(d) => d.editor_pane().map(|p| p.editor.document().plain_text()),
        _ => None,
    }
}

// ------------------------------------------------------------- the pointer

/// Where the pointer finds each card: for every document on the canvas, the points of a 4 px grid
/// where the canvas names it, clear of the taskbar.
fn pointer_map(app: &App) -> HashMap<String, Vec<(f64, f64)>> {
    let mut map: HashMap<String, Vec<(f64, f64)>> = HashMap::new();
    let mut y = 0.0;
    while y < H {
        let mut x = 0.0;
        while x < W {
            if let Some(ci) = app.card_at(x, y, W, H) {
                if !app.in_taskbar(kurbo::Point::new(x, y), W, H) {
                    map.entry(app.cards[ci].id.clone()).or_default().push((x, y));
                }
            }
            x += 4.0;
        }
        y += 4.0;
    }
    map
}

/// Whether the lane of `thread_id` is on screen: its label is drawn.
fn drawn(app: &App, thread_id: &str) -> bool {
    app.label_threads.iter().any(|(t, _)| t == thread_id)
}

// ============================================================ the children

#[test]
#[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    match scenario.as_str() {
        "setup" => child_setup(),
        "seed" => child_seed(),
        "session" => child_session(),
        "direct" => child_direct(),
        "look" => child_look(),
        other => panic!("unknown scenario {other}"),
    }
}

fn child_setup() {
    let mut app = start();
    first_frame(&mut app);
    fill_wizard(&mut app, PRIMARY, DURESS);
    press_finish(&mut app);
    assert!(frames_until(&mut app, 240, setup_settled), "the setup ends");
    assert!(!app.locked, "setup unlocks");
    frames(&mut app, 3);
    quit(app);
}

/// The documents her day starts with, written through the document service at their times, one
/// per lane after the first.
fn child_seed() {
    let mut app = start();
    login(&mut app);
    let threads = store_threads(&app);
    assert!(threads.len() > FIXTURES.len(), "precondition: the setup made {} lanes, {} needed", threads.len(), FIXTURES.len() + 1);
    let docs = app.docs.clone().expect("a document service");
    let now = chrono::Utc::now();
    for (i, (title, hours)) in FIXTURES.iter().enumerate() {
        let mut new = sovereign_ai::docs_host::new_user_document(*title, threads[i + 1].id.clone(), "");
        let at = now - chrono::Duration::hours(*hours);
        new.created_at = Some(at);
        new.modified_at = Some(at);
        app.rt.block_on(sovereign_ai::docs_host::create(&docs, new)).expect("a fixture document");
    }
    app.load_workspace_now();
    frames(&mut app, 3);
    quit(app);
}

/// Her day: the six steps, each by the gesture a person makes.
fn child_session() {
    let mut app = start();
    login(&mut app);
    let mut heard = Heard::default();
    let threads = store_threads(&app);
    step_lanes(&mut app, &mut heard, &threads);
    step_time(&mut app, &mut heard, threads.len());
    let Some(id) = step_new(&mut app, &mut heard, &threads) else { return quit(app) };
    out(&format!("new document\t{id}"));
    if !step_open(&mut app, &mut heard, &id) {
        return quit(app);
    }
    if !step_edit(&mut app, &mut heard) {
        return quit(app);
    }
    step_save(&mut app, &id);
    quit(app);
}

/// Step 1: a screen reader moves from lane to lane, forward and back, by focusing each lane's
/// label in turn. The canvas is zoomed in by the keyboard first, so that some lane is off screen
/// and its focus has something to bring into view.
fn step_lanes(app: &mut App, heard: &mut Heard, threads: &[StoreThread]) {
    if threads.len() < 2 {
        result(STEP_LANES, "reach", false, format!("precondition: two lanes at least; the store holds {}", threads.len()));
        return;
    }
    for _ in 0..12 {
        if threads.iter().any(|t| !drawn(app, &t.id)) {
            break;
        }
        character(app, "+", ModifiersState::empty());
    }
    let off = threads.iter().filter(|t| !drawn(app, &t.id)).count();
    result(STEP_LANES, "precondition: a lane is off screen before the walk", off > 0, format!("{off} of {} lanes off screen", threads.len()));

    let v = look(app, heard);
    let mut labels = Vec::new();
    for t in threads {
        let found = v.buttons_naming(&t.name);
        if found.len() != 1 {
            result(
                STEP_LANES,
                "show",
                false,
                format!("lane {:?}: {} buttons name it, one expected; the tree:\n{}", t.name, found.len(), v.dump()),
            );
            return;
        }
        labels.push(found[0]);
    }
    let at: Vec<usize> = labels.iter().map(|l| v.order.iter().position(|(i, _)| i == l).unwrap_or(usize::MAX)).collect();
    let names: Vec<&str> = threads.iter().map(|t| t.name.as_str()).collect();
    result(
        STEP_LANES,
        "show: the labels are in the store's order",
        at.windows(2).all(|w| w[0] < w[1]),
        format!("the store's order {names:?}; their places in the tree {at:?}"),
    );

    let n = threads.len();
    let walk: Vec<usize> = (0..n).chain((0..n - 1).rev()).collect();
    let (mut missed, mut unshown) = (Vec::new(), Vec::new());
    for i in walk {
        sr(app, Action::Focus, labels[i]);
        if app.a11y_label_focus.as_deref() != Some(threads[i].id.as_str()) {
            missed.push(format!("{:?}: the shell's lane focus is {:?}", threads[i].name, app.a11y_label_focus));
        }
        let v = look(app, heard);
        if v.focus != labels[i] {
            unshown.push(format!("{:?}: the focus is on {:?}", threads[i].name, v.focused_spoken()));
        }
        if !drawn(app, &threads[i].id) {
            unshown.push(format!("{:?}: its lane is not on screen after its label's focus", threads[i].name));
        }
    }
    result(STEP_LANES, "reach", missed.is_empty(), missed.join("; "));
    result(STEP_LANES, "show: the focus on the lane's label, the lane on screen", unshown.is_empty(), unshown.join("; "));
}

/// Step 2: from the present (home, by its key), the pointer moves along the time axis: the next
/// card it meets to the right is the next document in time, the next to the left the previous.
fn step_time(app: &mut App, heard: &mut Heard, lanes: usize) {
    character(app, "h", ModifiersState::empty());
    let mut docs = store_docs(app);
    docs.sort_by_key(|d| d.modified_at);
    let order: Vec<String> = docs.iter().map(|d| d.id.clone()).collect();
    if order.len() < 2 {
        result(STEP_TIME, "reach", false, format!("precondition: two documents at least; the store holds {}", order.len()));
    } else {
        let map = pointer_map(app);
        let left: HashMap<&str, f64> = map
            .iter()
            .map(|(id, pts)| (id.as_str(), pts.iter().map(|p| p.0).fold(f64::INFINITY, f64::min)))
            .collect();
        let title = |id: &str| docs.iter().find(|d| d.id == id).map(|d| d.title.clone()).unwrap_or_else(|| id.to_string());
        let mut wrong = Vec::new();
        for id in &order {
            if !left.contains_key(id.as_str()) {
                wrong.push(format!("{:?} is under the pointer nowhere on screen", title(id)));
            }
        }
        if wrong.is_empty() {
            let mut ties: Vec<f64> = left.values().copied().collect();
            ties.sort_by(f64::total_cmp);
            if ties.windows(2).any(|w| w[0] == w[1]) {
                wrong.push(format!("two cards start at the same place on the time axis: {left:?}"));
            }
        }
        if wrong.is_empty() {
            let met = |from: f64, right: bool| {
                left.iter()
                    .filter(|(_, x)| if right { **x > from } else { **x < from })
                    .min_by(|a, b| if right { a.1.total_cmp(b.1) } else { b.1.total_cmp(a.1) })
                    .map(|(id, _)| id.to_string())
            };
            for (k, id) in order.iter().enumerate() {
                let x = left[id.as_str()];
                let (next, prev) = (met(x, true), met(x, false));
                let want_next = order.get(k + 1).cloned();
                let want_prev = k.checked_sub(1).map(|j| order[j].clone());
                if next != want_next {
                    wrong.push(format!(
                        "after {:?} the pointer meets {:?}, the store's next is {:?}",
                        title(id),
                        next.as_deref().map(title),
                        want_next.as_deref().map(title)
                    ));
                }
                if prev != want_prev {
                    wrong.push(format!(
                        "before {:?} the pointer meets {:?}, the store's previous is {:?}",
                        title(id),
                        prev.as_deref().map(title),
                        want_prev.as_deref().map(title)
                    ));
                }
            }
        }
        result(STEP_TIME, "reach", wrong.is_empty(), wrong.join("; "));
    }
    let v = look(app, heard);
    let n = store_docs(app).len();
    result(
        STEP_TIME,
        "show: the canvas says the store's counts",
        v.says_counts(n, lanes),
        format!("the store: {n} documents, {lanes} lanes; the tree says {:?}", v.about_documents()),
    );
}

/// Step 3: a screen reader focuses the first lane's label, the menu key opens the lane's menu,
/// Down moves to its « New document » row, Enter presses it.
fn step_new(app: &mut App, heard: &mut Heard, threads: &[StoreThread]) -> Option<String> {
    let lane = threads.first()?;
    let before = store_ids(app);
    let v = look(app, heard);
    let Some(&label) = v.buttons_naming(&lane.name).first() else {
        result(STEP_NEW, "reach", false, format!("the label of lane {:?} is not in the tree:\n{}", lane.name, v.dump()));
        return None;
    };
    sr(app, Action::Focus, label);
    named(app, NamedKey::ContextMenu);
    let mut v = look(app, heard);
    let rows: Vec<String> =
        v.order.iter().filter(|(_, n)| n.role() == AkRole::MenuItem).map(|(id, _)| v.spoken(*id)).collect();
    for _ in 0..rows.len() {
        if v.focused_spoken() == NEW_DOCUMENT_ROW {
            break;
        }
        named(app, NamedKey::ArrowDown);
        v = look(app, heard);
    }
    if v.focused_spoken() != NEW_DOCUMENT_ROW {
        result(
            STEP_NEW,
            "reach",
            false,
            format!("the menu key on lane {:?}'s label: the focus never reached « {NEW_DOCUMENT_ROW} »; rows {rows:?}", lane.name),
        );
        return None;
    }
    named(app, NamedKey::Enter);
    frames(app, 3);
    let new: Vec<String> = store_ids(app).difference(&before).cloned().collect();
    result(
        STEP_NEW,
        "reach (in this launch): one document more in the store",
        new.len() == 1,
        format!("{} documents more", new.len()),
    );
    snapshot(app, "after new document");
    let [id] = new.as_slice() else { return None };

    let v = look(app, heard);
    let title = store_title(app, id);
    let values = v.editor_values();
    result(
        STEP_NEW,
        "show: the editor's window, named by the document's title",
        values.as_ref().is_some_and(|vs| vs.contains(&title)) && top_doc(app).as_deref() == Some(id.as_str()),
        format!("the store's title {title:?}; the editor's window says {values:?}"),
    );

    named(app, NamedKey::Escape);
    if !app.windows.is_empty() {
        result(STEP_NEW, "show: the canvas says the store's counts", false, "precondition: Escape closes the new document's window");
        return None;
    }
    let v = look(app, heard);
    let n = store_docs(app).len();
    result(
        STEP_NEW,
        "show: the canvas says the store's counts",
        v.says_counts(n, threads.len()),
        format!("the store: {n} documents, {} lanes; the tree says {:?}", threads.len(), v.about_documents()),
    );
    Some(id.clone())
}

/// A click on document `id`'s card, at the middle of where the pointer finds it, clear of the
/// lane labels drawn over the cards. Whether a window for it opened.
fn click_card(app: &mut App, id: &str) -> Result<(), String> {
    let map = pointer_map(app);
    let pts: Vec<(f64, f64)> = map
        .get(id)
        .map(|p| p.iter().copied().filter(|(x, y)| crate::lane_rename::label_at(kurbo::Point::new(*x, *y), &app.label_rects).is_none()).collect())
        .unwrap_or_default();
    let Some(&(x, y)) = pts.get(pts.len() / 2) else {
        return Err("its card is under the pointer nowhere on screen".into());
    };
    app.handle_click(x, y);
    frames(app, 3);
    match top_doc(app) {
        Some(d) if d == id => Ok(()),
        other => Err(format!("a click at ({x}, {y}) on its card: the top window shows {other:?}")),
    }
}

/// Step 4: a click on the new document's card opens it.
fn step_open(app: &mut App, heard: &mut Heard, id: &str) -> bool {
    let opened = click_card(app, id);
    result(STEP_OPEN, "reach", opened.is_ok(), opened.clone().err().unwrap_or_default());
    if opened.is_err() {
        return false;
    }
    let v = look(app, heard);
    let title = store_title(app, id);
    let values = v.editor_values();
    result(
        STEP_OPEN,
        "show: the editor's window, named by the document's title",
        values.as_ref().is_some_and(|vs| vs.contains(&title)),
        format!("the store's title {title:?}; the editor's window says {values:?}"),
    );
    true
}

/// Step 5: words typed on the keyboard into the open editor's focused field.
fn step_edit(app: &mut App, heard: &mut Heard) -> bool {
    frames(app, 2);
    type_text(app, TYPED);
    let model = editor_text(app).unwrap_or_default();
    result(STEP_EDIT, "reach", model == TYPED, format!("typed {TYPED:?}; the editor holds {model:?}"));
    let v = look(app, heard);
    let said = v.text_of(v.focus);
    let role = v.node(v.focus).map(|n| n.role());
    result(
        STEP_EDIT,
        "show: the focused field says the editor's text",
        said == model,
        format!("the focused node ({role:?}, {:?}) says {said:?}; the editor holds {model:?}", v.focused_spoken()),
    );
    model == TYPED
}

/// Step 6: Ctrl+S saves what was typed.
fn step_save(app: &mut App, id: &str) {
    let before = store_text(app, id);
    if before == TYPED {
        result(STEP_SAVE, "reach (in this launch)", false, "precondition: the store held the typed text before Ctrl+S (an autosave came first)");
        return;
    }
    character(app, "s", ModifiersState::CONTROL);
    frames(app, 3);
    let after = store_text(app, id);
    result(
        STEP_SAVE,
        "reach (in this launch): Ctrl+S put the typed text in the store",
        after == TYPED,
        format!("typed {TYPED:?}; the store holds {after:?}"),
    );
    snapshot(app, "after save");
}

/// The twin: the same functions, called directly with the arguments the gestures carry (the first
/// lane for the new document; the new document and the typed text for the save).
fn child_direct() {
    let mut app = start();
    login(&mut app);
    let threads = store_threads(&app);
    let first = threads.first().expect("a lane");
    let lane = app.lanes.lane_of_thread(&first.id).expect("the first thread has a lane");
    let before = store_ids(&app);
    app.new_document(lane);
    frames(&mut app, 3);
    snapshot(&app, "after new document");
    let new: Vec<String> = store_ids(&app).difference(&before).cloned().collect();
    let [id] = new.as_slice() else { panic!("the direct call made {} documents", new.len()) };
    let docs = app.docs.clone().expect("a document service");
    let base = app.rt.block_on(docs.read(id)).expect("the new document").revision;
    let edit = sovereign_docs::Edit {
        base,
        title: None,
        content: Some(sovereign_docs::EditContent::PlainText(TYPED.into())),
        origin: sovereign_docs::Origin::Editor { session: sovereign_ai::docs_host::new_edit_session() },
        explicit: true,
        pasted_tokens: vec![],
    };
    app.rt.block_on(docs.save(id, edit)).expect("the direct save");
    snapshot(&app, "after save");
    quit(app);
}

/// After a relaunch and a login: the lanes, the canvas's counts, the new document opened by the
/// pointer, its title and its text, each against the store read in this launch.
fn child_look() {
    let id = std::env::var(DOC_VAR).expect("the new document's id");
    let mut app = start();
    login(&mut app);
    let mut heard = Heard::default();
    let threads = store_threads(&app);
    let v = look(&mut app, &mut heard);
    let mut places = Vec::new();
    let mut wrong = Vec::new();
    for t in &threads {
        match v.buttons_naming(&t.name).as_slice() {
            [one] => places.push(v.order.iter().position(|(i, _)| i == one).unwrap_or(usize::MAX)),
            other => wrong.push(format!("lane {:?}: {} buttons name it, one expected", t.name, other.len())),
        }
    }
    if !places.windows(2).all(|w| w[0] < w[1]) {
        let names: Vec<&str> = threads.iter().map(|t| t.name.as_str()).collect();
        wrong.push(format!("the store's order {names:?}; their places in the tree {places:?}"));
    }
    result(STEP_RELAUNCH, "show: every lane's label, in the store's order", wrong.is_empty(), wrong.join("; "));
    let n = store_docs(&app).len();
    result(
        STEP_RELAUNCH,
        "show: the canvas says the store's counts",
        v.says_counts(n, threads.len()),
        format!("the store: {n} documents, {} lanes; the tree says {:?}", threads.len(), v.about_documents()),
    );
    let opened = click_card(&mut app, &id);
    result(STEP_RELAUNCH, "reach: the new document opens by the pointer", opened.is_ok(), opened.clone().err().unwrap_or_default());
    if opened.is_ok() {
        let v = look(&mut app, &mut heard);
        let title = store_title(&app, &id);
        let values = v.editor_values();
        result(
            STEP_RELAUNCH,
            "show: the editor's window, named by the document's title",
            values.as_ref().is_some_and(|vs| vs.contains(&title)),
            format!("the store's title {title:?}; the editor's window says {values:?}"),
        );
        let text = store_text(&app, &id);
        let said = v.text_of(v.focus);
        result(
            STEP_SAVE,
            "show after a relaunch: the focused field says the stored text",
            said == text,
            format!("the store holds {text:?}; the focused node ({:?}) says {said:?}", v.focused_spoken()),
        );
    }
    quit(app);
}

// ============================================================ the parent

fn module() -> &'static str {
    module_path!()
}

/// Runs `scenario` in a child process on `profile`; panics unless it passed.
fn launch(scenario: &str, profile: &Path, out_file: &Path, doc: Option<&str>) {
    let rel = module().split_once("::").map(|(_, r)| r).unwrap_or(module());
    let exe = std::env::current_exe().expect("the test binary");
    let temp = out_file.with_extension("tmpdir");
    std::fs::create_dir_all(&temp).unwrap();
    let mut cmd = Command::new(exe);
    cmd.args(["--exact", &format!("{rel}::child_entry"), "--ignored", "--nocapture", "--test-threads=1"])
        .env(CHILD_VAR, scenario)
        .env(OUT_VAR, out_file)
        .env("SOVEREIGN_DATA_DIR", profile)
        .env("TMP", &temp)
        .env("TEMP", &temp)
        .env("TMPDIR", &temp)
        .env_remove("SHELL_NO_AUTH")
        .env_remove("SHELL_AUTH_AUTO")
        .env_remove("SHELL_OPEN_WIZARD")
        .env_remove("SHELL_OPEN_JOIN")
        .env_remove("SHELL_SEED_PII_TEST");
    if let Some(d) = doc {
        cmd.env(DOC_VAR, d);
    }
    let o = cmd.output().expect("spawn the child launch");
    let stdout = String::from_utf8_lossy(&o.stdout);
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert!(
        o.status.success() && stdout.contains("1 passed"),
        "launch `{scenario}` on {} did not pass (status {:?}).\n--- stdout\n{stdout}\n--- stderr\n{stderr}",
        profile.display(),
        o.status,
    );
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let p = e.path();
        let t = to.join(e.file_name());
        if p.is_dir() {
            copy_dir(&p, &t);
        } else {
            std::fs::copy(&p, &t).unwrap_or_else(|err| panic!("copy {}: {err}", p.display()));
        }
    }
}

fn lines(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path).unwrap_or_default().lines().map(str::to_string).collect()
}

/// The lines a launch wrote under `tag`, without it.
fn tagged(lines: &[String], tag: &str) -> Vec<String> {
    let prefix = format!("{tag}\t");
    lines.iter().filter_map(|l| l.strip_prefix(&prefix).map(str::to_string)).collect()
}

/// An ordinary day on the desktop: setup, the documents her day starts with, the six steps, the
/// twin, and a relaunch that looks. Each step holds reach and show only.
#[test]
fn an_ordinary_day_reaches_and_shows_on_the_desktop() {
    let base = tempfile::Builder::new().prefix("sov-e2e-desktop-").tempdir().expect("a temporary base").keep();
    let p0 = base.join("p0");
    std::fs::create_dir_all(&p0).unwrap();
    let mut timings = vec![];
    let mut timed = |scenario: &str, profile: &Path, out_file: &Path, doc: Option<&str>| {
        let t = Instant::now();
        launch(scenario, profile, out_file, doc);
        timings.push(format!("{scenario} {:.1} s", t.elapsed().as_secs_f64()));
    };

    timed("setup", &p0, &base.join("setup.out"), None);
    timed("seed", &p0, &base.join("seed.out"), None);
    let (gesture, direct) = (base.join("gesture"), base.join("direct"));
    copy_dir(&p0, &gesture);
    copy_dir(&p0, &direct);
    let session_out = base.join("session.out");
    timed("session", &gesture, &session_out, None);
    let direct_out = base.join("direct.out");
    timed("direct", &direct, &direct_out, None);
    let session = lines(&session_out);
    let new_doc = tagged(&session, "new document").into_iter().next();
    let look_out = base.join("look.out");
    if let Some(id) = &new_doc {
        timed("look", &gesture, &look_out, Some(id));
    }
    println!("e2e desktop, the launches: {}", timings.join(", "));

    let looked = lines(&look_out);
    let direct_lines = lines(&direct_out);
    let mut results: Vec<(String, String, bool, String)> = session
        .iter()
        .chain(looked.iter())
        .filter_map(|l| {
            let mut f = l.splitn(5, '\t');
            (f.next()? == "result").then_some(())?;
            Some((f.next()?.to_string(), f.next()?.to_string(), f.next()? == "ok", f.next().unwrap_or("").to_string()))
        })
        .collect();

    // The twins: the gesture's store and the direct call's agree on what each step changed.
    for (step, tag) in [(STEP_NEW, "after new document"), (STEP_SAVE, "after save")] {
        let (g, d) = (tagged(&session, tag), tagged(&direct_lines, tag));
        let ok = !g.is_empty() && g == d;
        results.push((
            step.to_string(),
            "reach (twins): the gesture's store and the direct call's agree".to_string(),
            ok,
            if ok { String::new() } else { format!("the gesture's store {g:?}; the direct call's {d:?}") },
        ));
    }

    let expected: [(&str, &[&str]); 7] = [
        (
            STEP_LANES,
            &[
                "precondition: a lane is off screen before the walk",
                "reach",
                "show: the focus on the lane's label, the lane on screen",
                "show: the labels are in the store's order",
            ],
        ),
        (STEP_TIME, &["reach", "show: the canvas says the store's counts"]),
        (
            STEP_NEW,
            &[
                "reach (in this launch): one document more in the store",
                "reach (twins): the gesture's store and the direct call's agree",
                "show: the editor's window, named by the document's title",
                "show: the canvas says the store's counts",
            ],
        ),
        (STEP_OPEN, &["reach", "show: the editor's window, named by the document's title"]),
        (STEP_EDIT, &["reach", "show: the focused field says the editor's text"]),
        (
            STEP_SAVE,
            &[
                "reach (in this launch): Ctrl+S put the typed text in the store",
                "reach (twins): the gesture's store and the direct call's agree",
                "show after a relaunch: the focused field says the stored text",
            ],
        ),
        (
            STEP_RELAUNCH,
            &[
                "show: every lane's label, in the store's order",
                "show: the canvas says the store's counts",
                "reach: the new document opens by the pointer",
                "show: the editor's window, named by the document's title",
            ],
        ),
    ];
    let mut report = Vec::new();
    let mut failed = false;
    for (step, parts) in expected {
        report.push(step.to_string());
        for part in parts {
            match results.iter().find(|r| r.0 == step && r.1 == *part) {
                Some((_, _, true, _)) => report.push(format!("  ok    {part}")),
                Some((_, _, false, why)) => {
                    failed = true;
                    report.push(format!("  FAIL  {part}: {why}"));
                }
                None => {
                    failed = true;
                    report.push(format!("  NOT RUN  {part} (an earlier part of the day failed)"));
                }
            }
        }
    }
    for (step, part, ok, why) in &results {
        if !ok && !expected.iter().any(|(s, ps)| *s == step.as_str() && ps.contains(&part.as_str())) {
            failed = true;
            report.push(format!("{step}\n  FAIL  {part}: {why}"));
        }
    }
    let report = report.join("\n");
    println!("e2e desktop, the day:\n{report}");
    assert!(!failed, "the day on the desktop:\n{report}");
    let _ = std::fs::remove_dir_all(&base);
}
