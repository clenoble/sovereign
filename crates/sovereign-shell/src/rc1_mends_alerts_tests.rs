//! **A screen reader's action in the Alerts window, after a refresh** (spec ch. 12, *The Alerts window,
//! by every hand — contract (C-ALRT)*, AL2 at v2.0.253): « **A screen reader's action is resolved by
//! what its node stood for** in the tree last given, the document or the deleted thread, as the mouse's
//! click is (AL7), never by the row's place in the window as it is now; if that row is gone, the action
//! does nothing. This holds for an alert's buttons, a document's and a group's. The keys keep AL7 as
//! written. » Decision made by Claude Fable 5.2 (2026-12-03), based on principles set by the project
//! owner (2026-11-14).
//!
//! Its tests' bullet: « a Click on a node of a tree given before a refresh acts on the document or the
//! thread that node stood for, wherever its row now is, and does nothing when that row is gone ».
//!
//! **How a tree « given before a refresh » is made here:** the tree is taken once
//! (`App::build_a11y_tree`, what the shell gives the adapter after each frame); then a row is taken
//! out of the window by another hand (an alert dismissed, or a waiting document trashed, through the
//! document service, as another device's change would do), the window is refreshed
//! (`App::refresh_alerts`) and frames are drawn (`App::build_scene`, which gives no tree); then the
//! action is sent on a node of the tree taken before. No tree is taken between the refresh and the
//! action, so the tree last given is the one taken before the refresh.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - « What its node stood for »: an alert's button stands for that alert's document; a waiting
//!   document's button for that document; a group's button for that deleted thread (and so for the
//!   documents it held when the tree was given that still wait).
//! - « The row is gone »: its alert dismissed, or its document no longer waiting, or (a group) none of
//!   its documents waiting any more. « Does nothing »: no alert is dismissed, no document is trashed,
//!   no window is opened, no chooser is shown.
//! - « A screen reader's action » covers Focus as well as Click: a Focus on an item of a tree given
//!   before a refresh selects the row that item stood for, and selects nothing when that row is gone.
//!   The contract's tests' bullet names the Click; the Focus follows from « a screen reader's action »
//!   (one test, `alerts_a_focus_from_a_tree_given_before_a_refresh_selects_what_its_item_stood_for`).
//!
//! **Seams** (all exist; none is added): `App::build_a11y_tree`, `App::a11y_action`,
//! `App::refresh_alerts`, `App::build_scene`, `App::focus_or_toggle`; `DocumentService::raise_alert`,
//! `dismiss_alert`, `has_alert`, `trash`, `read`, `orphans_of_deleted_threads`;
//! `AlertsPanel::rows`, `selected_row`, `orphans`; `item7_tests::{new_app, store_with_raw,
//! unlock_into}`. The fixture is copied, reduced, from `c_alrt_tests.rs`.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::sync::Arc;

use accesskit::{Action, ActionRequest, Node, NodeId, Role, TreeId};
use sovereign_ai::docs_host::new_user_document;
use sovereign_core::auth::PersonaKind;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::Thread;
use sovereign_db::traits::GraphDB;
use sovereign_docs::{DocumentService, IncomingAlert};
use vello::kurbo::Rect;

use super::first_run_tests::{shut_runtime, H, W};
use super::item7_tests::{new_app, store_with_raw, unlock_into};
use super::{App, WindowContent, WindowKind};
use crate::orphans::OrphanAction;
use crate::orphans_ui::OrphanTarget;
use crate::panels::AlertsPanel;

// ── the contract's words ─────────────────────────────────────────────────────────────────────────

const WINDOW_NAME: &str = "Alerts";
const OPEN: &str = "Open the document";
const PREVIOUS: &str = "Open the previous version";
const DISMISS: &str = "Dismiss";
const FINDING: &str = "injected instructions in the new content";
const FROM_DEVICE: &str = "peer-phone-c8";

/// A large window, so that every row is drawn (the rows' places are not what is held here).
const LARGE: Rect = Rect::new(60.0, 30.0, 1220.0, 770.0);

// ── the app ──────────────────────────────────────────────────────────────────────────────────────

fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.build_scene(W, H);
    }
}

struct Fx {
    app: App,
    store: Arc<EncryptedGraphDB>,
    thread: String,
}

impl Drop for Fx {
    fn drop(&mut self) {
        shut_runtime(&mut self.app);
    }
}

fn fx(tag: &str) -> Fx {
    let mut app = new_app();
    app.test_view = Some((W, H));
    let (_raw, store) = app.rt.block_on(store_with_raw(&format!("rc1-mends-alrt-{tag}")));
    let thread = app.rt.block_on(store.create_thread(Thread::new("Lane".into(), String::new()))).unwrap().id_string().unwrap();
    unlock_into(&mut app, store.clone(), PersonaKind::Primary);
    Fx { app, store, thread }
}

impl Fx {
    fn docs(&self) -> Arc<DocumentService> {
        self.app.docs.clone().expect("the workspace is unlocked")
    }

    fn doc_in(&mut self, title: &str, thread: &str) -> String {
        let docs = self.docs();
        self.app.rt.block_on(docs.create(new_user_document(title, thread, "text"))).expect("a document").id
    }

    /// `n` alerts on new documents, every one with a previous version (so that each row has its three
    /// buttons).
    fn alerts(&mut self, n: usize) -> Vec<String> {
        let thread = self.thread.clone();
        (0..n)
            .map(|i| {
                let id = self.doc_in(&format!("Watched note {i}"), &thread);
                let docs = self.docs();
                self.app
                    .rt
                    .block_on(docs.raise_alert(IncomingAlert {
                        id: id.clone(),
                        device: FROM_DEVICE.into(),
                        finding: FINDING.into(),
                        previous_version: Some("commit:earlier".into()),
                    }))
                    .expect("the alert is raised");
                id
            })
            .collect()
    }

    /// A thread named `name` holding documents titled `titles`, then deleted by another device.
    fn deleted_thread(&mut self, name: &str, titles: &[&str]) -> (String, Vec<String>) {
        let t = self.app.rt.block_on(self.store.create_thread(Thread::new(name.into(), String::new()))).unwrap().id_string().unwrap();
        let ids: Vec<String> = titles.iter().map(|title| self.doc_in(title, &t)).collect();
        self.app.rt.block_on(self.store.soft_delete_thread(&t)).unwrap();
        (t, ids)
    }

    fn open(&mut self) {
        self.app.load_workspace_now();
        self.app.refresh_alerts();
        frames(&mut self.app, 2);
        self.app.focus_or_toggle(WindowKind::Alerts);
        frames(&mut self.app, 2);
        let wi = self.window_index().expect("setup: the Alerts window is open");
        self.app.windows[wi].bounds = LARGE;
        frames(&mut self.app, 3);
    }

    fn window_index(&self) -> Option<usize> {
        self.app.windows.iter().position(|w| matches!(w.content, WindowContent::Alerts(_)))
    }

    fn panel(&self) -> &AlertsPanel {
        match &self.app.windows[self.window_index().expect("the Alerts window is open")].content {
            WindowContent::Alerts(ap) => ap,
            _ => unreachable!(),
        }
    }

    fn rows(&self) -> Vec<String> {
        self.panel().rows.iter().map(|r| r.doc_id.clone()).collect()
    }

    fn notice_of(&self, doc: &str) -> String {
        self.panel().rows.iter().find(|r| r.doc_id == doc).unwrap_or_else(|| panic!("{doc} is listed")).notice()
    }

    fn line_name(&self, doc: &str) -> String {
        self.panel().orphans().lines().iter().find(|l| l.id == doc).unwrap_or_else(|| panic!("{doc} waits")).notice()
    }

    fn group_name(&self, thread: &str) -> String {
        let g = self.panel().orphans().groups().into_iter().find(|g| g.thread_id == thread).expect("the group");
        format!("{} ({} documents)", g.label, g.ids.len())
    }

    /// The group's button `a` as the tree names it (C-READ RD5): « Move all of “{name}” to a thread… », « All of
    /// “{name}” in a new thread… », « Trash all of “{name}” », the thread's name as its row « All of “{name}” »
    /// shows it.
    fn group_button(&self, thread: &str, a: OrphanAction) -> String {
        let g = self.panel().orphans().groups().into_iter().find(|g| g.thread_id == thread).expect("the group");
        let shown = g
            .label
            .strip_prefix("All of \u{201c}")
            .and_then(|r| r.strip_suffix('\u{201d}'))
            .unwrap_or_else(|| panic!("setup: the group's row is « All of “{{name}}” »: {:?}", g.label));
        match a {
            OrphanAction::MoveTo => format!("Move all of \u{201c}{shown}\u{201d} to a thread\u{2026}"),
            OrphanAction::NewThread => format!("All of \u{201c}{shown}\u{201d} in a new thread\u{2026}"),
            OrphanAction::Trash => format!("Trash all of \u{201c}{shown}\u{201d}"),
        }
    }

    fn has_alert(&self, id: &str) -> bool {
        let docs = self.docs();
        self.app.rt.block_on(docs.has_alert(id)).expect("the alert reads")
    }

    fn waiting(&self) -> Vec<String> {
        let docs = self.docs();
        self.app.rt.block_on(docs.orphans_of_deleted_threads()).expect("the waiting documents read").into_iter().map(|o| o.id).collect()
    }

    fn trashed(&self, id: &str) -> bool {
        let docs = self.docs();
        self.app.rt.block_on(docs.read(id)).map(|v| v.trashed_at.is_some()).unwrap_or(false)
    }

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

    /// The row the keyboard acts on: an alert's document, or a waiting document (`true`).
    fn selected(&self) -> Option<(bool, String)> {
        let ap = self.panel();
        if let Some(l) = ap.orphans().selected_line() {
            return Some((true, l.id.clone()));
        }
        ap.selected_row().map(|r| (false, r.doc_id.clone()))
    }

    /// The tree the shell gives the adapter, after a frame.
    fn give_tree(&mut self) -> T {
        frames(&mut self.app, 1);
        let up = self.app.build_a11y_tree();
        T { nodes: up.nodes }
    }

    /// Another hand dismisses the alert on `doc`; the window is refreshed and drawn, and no tree is
    /// given.
    fn dismissed_elsewhere(&mut self, doc: &str) {
        let docs = self.docs();
        self.app.rt.block_on(docs.dismiss_alert(doc)).expect("setup: the alert is dismissed by another hand");
        self.app.refresh_alerts();
        frames(&mut self.app, 2);
        assert!(!self.rows().contains(&doc.to_string()), "setup: after the refresh the window no longer lists the alert on {doc}");
    }

    /// Another hand trashes the waiting documents `docs`; the window is refreshed and drawn, and no
    /// tree is given.
    fn trashed_elsewhere(&mut self, ids: &[String]) {
        let docs = self.docs();
        for id in ids {
            self.app.rt.block_on(docs.trash(id)).expect("setup: the document is trashed by another hand");
        }
        self.app.refresh_alerts();
        frames(&mut self.app, 2);
        let lines: Vec<String> = self.panel().orphans().lines().iter().map(|l| l.id.clone()).collect();
        for id in ids {
            assert!(!lines.contains(id), "setup: after the refresh the window no longer lists the document {id}");
        }
    }

    /// A screen reader's action on a node of a tree given earlier; frames follow, and no tree is given.
    fn act(&mut self, id: NodeId, action: Action) {
        self.app.a11y_action(ActionRequest { action, target_tree: TreeId::ROOT, target_node: id, data: None });
        frames(&mut self.app, 2);
    }

    /// Nothing was opened over the Alerts window: no chooser, no name asked, no document, no History.
    fn nothing_opened(&self) -> bool {
        self.app.orphan_modal.is_none() && self.app.new_thread_prompt.is_none() && self.open_docs().is_empty() && self.histories().is_empty()
    }
}

// ── the tree, as a screen reader receives it ─────────────────────────────────────────────────────

struct T {
    nodes: Vec<(NodeId, Node)>,
}

#[derive(Debug, Clone)]
struct Part {
    id: NodeId,
    role: Role,
    name: String,
}

const CONTAINERS: [Role; 6] = [Role::List, Role::Group, Role::GenericContainer, Role::Pane, Role::Window, Role::Dialog];

impl T {
    fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.iter().find(|(i, _)| *i == id).map(|(_, n)| n)
    }

    fn said(&self, id: NodeId) -> String {
        crate::a11y_spoken::spoken_name(&self.nodes, id)
    }

    fn window(&self) -> NodeId {
        self.nodes
            .iter()
            .find(|(i, n)| n.role() != Role::Label && !n.children().is_empty() && self.said(*i) == WINDOW_NAME)
            .map(|(i, _)| *i)
            .expect("setup: the Alerts window is in the tree")
    }

    /// The window's parts, in tree order (as `c_alrt_tests.rs` reads them).
    fn parts(&self) -> Vec<Part> {
        let mut out = Vec::new();
        self.walk(self.window(), None, &mut out);
        out
    }

    fn walk(&self, id: NodeId, item: Option<(&str, &str)>, out: &mut Vec<Part>) {
        let Some(n) = self.node(id) else { return };
        for c in n.children() {
            let Some(cn) = self.node(*c) else { continue };
            let role = cn.role();
            let name = self.said(*c);
            let description = cn.description().unwrap_or_default().to_string();
            let own_label = role == Role::Label && item.is_some_and(|(iname, idesc)| name == iname || name == idesc);
            if !CONTAINERS.contains(&role) && !own_label {
                out.push(Part { id: *c, role, name: name.clone() });
            }
            if role == Role::ListItem {
                self.walk(*c, Some((&name, &description)), out);
            } else {
                self.walk(*c, item, out);
            }
        }
    }

    fn item(&self, name: &str) -> NodeId {
        let parts = self.parts();
        parts
            .iter()
            .find(|p| p.role == Role::ListItem && p.name == name)
            .map(|p| p.id)
            .unwrap_or_else(|| panic!("setup: a list item named « {name} » in the Alerts window: {parts:#?}"))
    }

    /// The button `label` that follows the part named `name` (an item, or a group's label), before the
    /// next item or label.
    fn button_after(&self, name: &str, label: &str) -> NodeId {
        let parts = self.parts();
        let at = parts
            .iter()
            .position(|p| matches!(p.role, Role::ListItem | Role::Label) && p.name == name)
            .unwrap_or_else(|| panic!("setup: « {name} » is a part of the Alerts window: {parts:#?}"));
        parts[at + 1..]
            .iter()
            .take_while(|p| p.role == Role::Button)
            .find(|p| p.name == label)
            .map(|p| p.id)
            .unwrap_or_else(|| panic!("setup: « {label} » follows « {name} » as a button: {parts:#?}"))
    }
}

// ══════════════════════════════════════════════════════════════════════════════════════════════════
// An alert's buttons
// ══════════════════════════════════════════════════════════════════════════════════════════════════

/// Four alerts; the tree given; the first alert dismissed by another hand and the window refreshed.
fn four_alerts_then_the_first_gone(tag: &str) -> (Fx, Vec<String>, T) {
    let mut f = fx(tag);
    f.alerts(4);
    f.open();
    let rows = f.rows();
    assert_eq!(rows.len(), 4, "setup: four alerts listed");
    let t = f.give_tree();
    f.dismissed_elsewhere(&rows[0].clone());
    (f, rows, t)
}

/// AL2: « Dismiss » pressed by a screen reader on a node of the tree given before a refresh dismisses
/// the alert that node stood for, though its row moved up by one, and no other.
#[test]
fn alerts_a_dismiss_from_a_tree_given_before_a_refresh_dismisses_the_alert_it_stood_for() {
    let (mut f, rows, t) = four_alerts_then_the_first_gone("dismiss-moved");
    let b = t.button_after(&notice_in(&t, &f, &rows, 2), DISMISS);
    f.act(b, Action::Click);
    assert!(
        !f.has_alert(&rows[2]),
        "AL2: « Dismiss » on the third alert of the tree given before the refresh dismisses that alert, wherever its row now is"
    );
    assert!(f.has_alert(&rows[1]), "AL2: the alert listed before it is not dismissed");
    assert!(
        f.has_alert(&rows[3]),
        "AL2: the alert now in the third row is not dismissed: the action is resolved by what the node stood for, never by the row's place now"
    );
}

/// AL2: « Open the document » from the tree given before a refresh opens the document that node stood
/// for, and no other.
#[test]
fn alerts_an_open_from_a_tree_given_before_a_refresh_opens_the_document_it_stood_for() {
    let (mut f, rows, t) = four_alerts_then_the_first_gone("open-moved");
    let b = t.button_after(&notice_in(&t, &f, &rows, 2), OPEN);
    f.act(b, Action::Click);
    assert_eq!(
        f.open_docs(),
        vec![rows[2].clone()],
        "AL2: « Open the document » on the third alert of the tree given before the refresh opens that document, and no other"
    );
}

/// AL2: « Open the previous version » from the tree given before a refresh opens that document's
/// History, and no other.
#[test]
fn alerts_a_previous_version_from_a_tree_given_before_a_refresh_opens_the_history_it_stood_for() {
    let (mut f, rows, t) = four_alerts_then_the_first_gone("previous-moved");
    let b = t.button_after(&notice_in(&t, &f, &rows, 2), PREVIOUS);
    f.act(b, Action::Click);
    assert_eq!(
        f.histories(),
        vec![rows[2].clone()],
        "AL2: « Open the previous version » on the third alert of the tree given before the refresh opens that document's History, and no other"
    );
}

/// AL2: a node of the tree given before a refresh whose alert is gone does nothing: its « Dismiss »
/// dismisses no other alert, its « Open the document » and « Open the previous version » open nothing.
#[test]
fn alerts_a_button_whose_alert_is_gone_does_nothing() {
    let mut f = fx("gone");
    f.alerts(4);
    f.open();
    let rows = f.rows();
    assert_eq!(rows.len(), 4, "setup: four alerts listed");
    let t = f.give_tree();
    let name = f.notice_of(&rows[1]);
    let (dismiss, open, previous) = (t.button_after(&name, DISMISS), t.button_after(&name, OPEN), t.button_after(&name, PREVIOUS));
    f.dismissed_elsewhere(&rows[1].clone());

    f.act(dismiss, Action::Click);
    for (i, d) in rows.iter().enumerate().filter(|(i, _)| *i != 1) {
        assert!(f.has_alert(d), "AL2: « Dismiss » of an alert that is gone does nothing: the alert listed {i} was dismissed");
    }
    f.act(open, Action::Click);
    assert!(f.open_docs().is_empty(), "AL2: « Open the document » of an alert that is gone opens nothing: {:?}", f.open_docs());
    f.act(previous, Action::Click);
    assert!(f.histories().is_empty(), "AL2: « Open the previous version » of an alert that is gone opens nothing: {:?}", f.histories());
}

/// The notice of `rows[k]` as the tree given earlier names its item (the window still lists it).
fn notice_in(t: &T, f: &Fx, rows: &[String], k: usize) -> String {
    let name = f.notice_of(&rows[k]);
    let _ = t.item(&name);
    name
}

// ══════════════════════════════════════════════════════════════════════════════════════════════════
// A document's buttons and a group's
// ══════════════════════════════════════════════════════════════════════════════════════════════════

struct Waiting {
    f: Fx,
    /// The documents' lines, in the window's order when the tree was given.
    lines: Vec<String>,
    /// The deleted threads, in the window's order when the tree was given, each with its documents.
    groups: Vec<(String, Vec<String>)>,
}

/// One alert, and two deleted threads of two documents each; the window open.
fn two_deleted_threads(tag: &str) -> Waiting {
    let mut f = fx(tag);
    f.alerts(1);
    f.deleted_thread("Old drafts", &["Alpha draft", "Beta draft"]);
    f.deleted_thread("Spare notes", &["Gamma note", "Delta note"]);
    f.open();
    let lines: Vec<String> = f.panel().orphans().lines().iter().map(|l| l.id.clone()).collect();
    let groups: Vec<(String, Vec<String>)> = f.panel().orphans().groups().into_iter().map(|g| (g.thread_id, g.ids)).collect();
    assert_eq!(lines.len(), 4, "setup: four documents wait");
    assert_eq!(groups.len(), 2, "setup: two deleted threads");
    assert!(groups.iter().all(|(_, ids)| ids.len() == 2), "setup: each deleted thread holds two documents");
    Waiting { f, lines, groups }
}

/// AL2: a document's « Trash » and « Move to a thread… » from the tree given before a refresh act on the
/// document that node stood for, though its line moved up by one.
#[test]
fn alerts_a_documents_button_from_a_tree_given_before_a_refresh_acts_on_the_document_it_stood_for() {
    let Waiting { mut f, lines, .. } = two_deleted_threads("line-moved");
    let t = f.give_tree();
    let trash = t.button_after(&f.line_name(&lines[2]), OrphanAction::Trash.label());
    let move_to = t.button_after(&f.line_name(&lines[1]), OrphanAction::MoveTo.label());
    f.trashed_elsewhere(&[lines[0].clone()]);

    f.act(move_to, Action::Click);
    assert_eq!(
        f.app.orphan_modal.as_ref().map(|m| m.target.clone()),
        Some(OrphanTarget::One(lines[1].clone())),
        "AL2: « Move to a thread… » of the second document of the tree given before the refresh asks where to move that document"
    );
    f.app.orphan_modal = None;
    frames(&mut f.app, 2);

    f.act(trash, Action::Click);
    assert!(f.trashed(&lines[2]), "AL2: « Trash » of the third document of the tree given before the refresh trashes that document");
    assert!(
        !f.trashed(&lines[3]) && f.waiting().contains(&lines[3]),
        "AL2: the document now in the third line is untouched: the action is resolved by what the node stood for"
    );
    assert!(!f.trashed(&lines[1]) && f.waiting().contains(&lines[1]), "AL2: the document listed before it is untouched");
}

/// AL2: a document's buttons from the tree given before a refresh, its document no longer waiting, do
/// nothing.
#[test]
fn alerts_a_documents_button_whose_document_is_gone_does_nothing() {
    let Waiting { mut f, lines, .. } = two_deleted_threads("line-gone");
    let t = f.give_tree();
    let name = f.line_name(&lines[1]);
    let (trash, move_to, new_thread) = (
        t.button_after(&name, OrphanAction::Trash.label()),
        t.button_after(&name, OrphanAction::MoveTo.label()),
        t.button_after(&name, OrphanAction::NewThread.label()),
    );
    f.trashed_elsewhere(&[lines[1].clone()]);

    f.act(trash, Action::Click);
    for (i, d) in lines.iter().enumerate().filter(|(i, _)| *i != 1) {
        assert!(!f.trashed(d) && f.waiting().contains(d), "AL2: « Trash » of a document that no longer waits does nothing: the document listed {i} was trashed");
    }
    f.act(move_to, Action::Click);
    assert!(f.nothing_opened(), "AL2: « Move to a thread… » of a document that no longer waits asks nothing: {:?}", f.app.orphan_modal.as_ref().map(|m| m.target.clone()));
    f.act(new_thread, Action::Click);
    assert!(
        f.nothing_opened() && f.app.orphan_prompt_target.is_none(),
        "AL2: « New thread… » of a document that no longer waits asks nothing: {:?}",
        f.app.orphan_prompt_target
    );
}

/// AL2: a group's « Trash all » from the tree given before a refresh acts on the deleted thread that
/// node stood for, though the group before it is gone and its place moved up.
#[test]
fn alerts_a_groups_button_from_a_tree_given_before_a_refresh_acts_on_the_thread_it_stood_for() {
    let Waiting { mut f, groups, .. } = two_deleted_threads("group-moved");
    let t = f.give_tree();
    // In the tree a group's button now carries its thread's name (C-READ RD5).
    let trash_all = t.button_after(&f.group_name(&groups[1].0), &f.group_button(&groups[1].0, OrphanAction::Trash));
    f.trashed_elsewhere(&groups[0].1.clone());

    f.act(trash_all, Action::Click);
    for d in &groups[1].1 {
        assert!(f.trashed(d), "AL2: « Trash all » of the second deleted thread of the tree given before the refresh trashes its document {d}");
    }
    assert!(f.waiting().is_empty(), "AL2: nothing waits any more");
}

/// AL2: a group's buttons from the tree given before a refresh, none of its documents waiting any more,
/// do nothing: the other group's documents stay.
#[test]
fn alerts_a_groups_button_whose_thread_is_gone_does_nothing() {
    let Waiting { mut f, groups, .. } = two_deleted_threads("group-gone");
    let t = f.give_tree();
    let name = f.group_name(&groups[0].0);
    // In the tree a group's button now carries its thread's name (C-READ RD5).
    let (trash_all, move_all) = (
        t.button_after(&name, &f.group_button(&groups[0].0, OrphanAction::Trash)),
        t.button_after(&name, &f.group_button(&groups[0].0, OrphanAction::MoveTo)),
    );
    f.trashed_elsewhere(&groups[0].1.clone());

    f.act(trash_all, Action::Click);
    for d in &groups[1].1 {
        assert!(!f.trashed(d) && f.waiting().contains(d), "AL2: « Trash all » of a deleted thread no longer listed does nothing: the other thread's document {d} was trashed");
    }
    f.act(move_all, Action::Click);
    assert!(
        f.nothing_opened(),
        "AL2: « Move all to a thread… » of a deleted thread no longer listed asks nothing: {:?}",
        f.app.orphan_modal.as_ref().map(|m| m.target.clone())
    );
}

// ══════════════════════════════════════════════════════════════════════════════════════════════════
// Focus (a reading: « a screen reader's action »)
// ══════════════════════════════════════════════════════════════════════════════════════════════════

/// AL2: a Focus on an item of the tree given before a refresh selects the row that item stood for,
/// wherever it now is; on an item whose row is gone, it selects nothing (the selection stays).
#[test]
fn alerts_a_focus_from_a_tree_given_before_a_refresh_selects_what_its_item_stood_for() {
    let mut f = fx("focus");
    f.alerts(5);
    f.open();
    let rows = f.rows();
    assert_eq!(rows.len(), 5, "setup: five alerts listed");
    let t = f.give_tree();
    let third = t.item(&f.notice_of(&rows[2]));
    let fifth = t.item(&f.notice_of(&rows[4]));
    let second = t.item(&f.notice_of(&rows[1]));
    f.dismissed_elsewhere(&rows[0].clone());

    f.act(third, Action::Focus);
    assert_eq!(
        f.selected(),
        Some((false, rows[2].clone())),
        "AL2: a Focus on the third alert's item of the tree given before the refresh selects that alert, wherever its row now is"
    );
    f.act(fifth, Action::Focus);
    assert_eq!(f.selected(), Some((false, rows[4].clone())), "AL2: a Focus on the fifth alert's item selects that alert");

    // The second alert gone too: a Focus on its item selects nothing.
    f.dismissed_elsewhere(&rows[1].clone());
    let before = f.selected();
    assert_eq!(before, Some((false, rows[4].clone())), "setup: the fifth alert is still selected after the refresh (AL7)");
    f.act(second, Action::Focus);
    assert_eq!(f.selected(), before, "AL2: a Focus on the item of an alert that is gone selects nothing");
}
