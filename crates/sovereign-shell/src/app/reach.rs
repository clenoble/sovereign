//! Every hand reaches what the pointer reaches, on the desktop: the second part (spec ch. 12, C-REACH,
//! RH5 to RH12). The keys and a screen reader's actions on the windows whose controls only the pointer
//! reached through v0.0.14: Settings (its tabs and the rows that act), the personal-data and models
//! windows (a row chosen by Up and Down, a key per button), the search's results, the browser's and the
//! Devices window's buttons (Tab and Shift+Tab, Enter or Space).
//!
//! Two patterns, each already in the shell: rows answer as the Alerts window's do, a bar of buttons as
//! a dialog's. A screen reader's action is resolved by what its node stood for in the tree last given
//! (as the Alerts window's are), and does nothing once that is gone.

use std::collections::HashMap;

use accesskit::{Action, Node, NodeId, Role};
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::{App, WindowContent};
use crate::panels::{BrowserCtl, DevicesBtn, ModelBtn, PiiBtn, Reach, SettingsAct};

/// The ids of these windows' nodes in the tree.
pub(super) const REACH_NS: u64 = 1 << 39;

/// The ids of the nodes that stand for something a screen reader acts on: apart from the others,
/// which are given by their place in each tree. Within the low 32 bits, which a screen reader's action
/// is resolved by.
const STABLE: u64 = 1 << 31;

/// The id each thing a node stood for was given (by what it is, written out), and the last id given.
/// Kept across trees: a thing keeps its id while it is shown, and an id is never given to another
/// thing, so that an action on the node of a thing that is gone resolves to nothing (AL2).
#[derive(Default)]
pub(crate) struct ReachIds {
    by_thing: HashMap<String, u64>,
    last: u64,
}

/// How far Up and Down scroll a Settings tab with no row that acts: one line of the wheel.
const SCROLL_STEP: f64 = 48.0;

/// The tree of the window on top, as it is built: its nodes, what each node a screen reader acts on
/// stands for, and the node that holds the focus.
struct Built {
    nodes: Vec<(NodeId, Node)>,
    given: HashMap<u64, Reach>,
    next: u64,
    focus: Option<NodeId>,
    ids: ReachIds,
}

impl Built {
    fn with(ids: ReachIds) -> Self {
        Built { nodes: Vec::new(), given: HashMap::new(), next: 0, focus: None, ids }
    }

    fn id(&mut self) -> NodeId {
        self.next += 1;
        NodeId(REACH_NS | self.next)
    }

    fn push(&mut self, n: Node) -> NodeId {
        let id = self.id();
        self.nodes.push((id, n));
        id
    }

    /// A node that stands for `given`, under the id that thing has kept since it was first shown
    /// (AL2). Should two nodes of one tree stand for the same thing, the second is given by its place.
    fn push_given(&mut self, n: Node, given: Reach) -> NodeId {
        let ids = &mut self.ids;
        let local = *ids.by_thing.entry(format!("{given:?}")).or_insert_with(|| {
            ids.last += 1;
            STABLE | ids.last
        });
        let id = if self.given.contains_key(&local) { self.id() } else { NodeId(REACH_NS | local) };
        self.nodes.push((id, n));
        self.given.insert(id.0 & !REACH_NS, given);
        id
    }

    /// A line of text, spoken by its value as the shell's other labels are.
    fn label(&mut self, text: &str) -> NodeId {
        let mut n = Node::new(Role::Label);
        n.set_value(text);
        self.push(n)
    }

    /// A button a screen reader clicks and focuses, standing for `given`.
    fn button(&mut self, name: &str, given: Reach, focused: bool) -> NodeId {
        let mut n = Node::new(Role::Button);
        n.set_label(name);
        n.add_action(Action::Click);
        n.add_action(Action::Focus);
        let id = self.push_given(n, given);
        if focused {
            self.focus = Some(id);
        }
        id
    }

    /// A row of a list: named by its line, focused by a screen reader, its buttons inside it.
    fn item(&mut self, line: &str, given: Reach, chosen: bool, buttons: Vec<NodeId>) -> NodeId {
        let mut n = Node::new(Role::ListItem);
        n.set_label(line);
        n.set_selected(chosen);
        n.add_action(Action::Focus);
        n.set_children(buttons);
        let id = self.push_given(n, given);
        if chosen {
            self.focus = Some(id);
        }
        id
    }

    /// A node of a scrolled list: a screen reader can bring it into view (C-READ RD3).
    fn scrolls(&mut self, id: NodeId) -> NodeId {
        if let Some((_, n)) = self.nodes.iter_mut().find(|(i, _)| *i == id) {
            n.add_action(Action::ScrollIntoView);
        }
        id
    }

    fn group(&mut self, role: Role, name: Option<&str>, kids: Vec<NodeId>) -> NodeId {
        let mut n = Node::new(role);
        if let Some(name) = name {
            n.set_label(name);
        }
        n.set_children(kids);
        self.push(n)
    }
}

/// The tree of the window on top that C-REACH's second part reaches: its root, its nodes, and the
/// node that holds the focus, if a row is chosen or a control focused.
pub(super) type ReachTree = (NodeId, Vec<(NodeId, Node)>, Option<NodeId>);

impl App {
    // ---- the keys -------------------------------------------------------------------------------

    /// The keys of Settings, the personal-data window, the models window and Devices, when one of
    /// them is the window on top: whether the key was theirs. A key they leave keeps its meaning
    /// (RH12): the letters open or close windows, Escape closes.
    pub(super) fn reach_key(&mut self, key: &Key, mods: ModifiersState) -> bool {
        let Some(top) = self.windows.len().checked_sub(1) else { return false };
        let (down, up) = (matches!(key, Key::Named(NamedKey::ArrowDown)), matches!(key, Key::Named(NamedKey::ArrowUp)));
        let press = matches!(key, Key::Named(NamedKey::Enter | NamedKey::Space));
        let letter = |c: &str| matches!(key, Key::Character(s) if s.eq_ignore_ascii_case(c));
        let delete = matches!(key, Key::Named(NamedKey::Delete));
        match &mut self.windows[top].content {
            WindowContent::Settings(set) => {
                let n = set.tabs.len();
                let tab_step = match key {
                    Key::Named(NamedKey::ArrowLeft) => Some(false),
                    Key::Named(NamedKey::ArrowRight) => Some(true),
                    Key::Named(NamedKey::Tab) if mods.control_key() => Some(!mods.shift_key()),
                    _ => None,
                };
                if let Some(next) = tab_step {
                    if n > 0 {
                        let i = if next { (set.active + 1) % n } else { (set.active + n - 1) % n };
                        set.set_active(i);
                    }
                    return true;
                }
                if down || up {
                    if set.acting().is_empty() {
                        set.scroll = if down { set.scroll + SCROLL_STEP } else { (set.scroll - SCROLL_STEP).max(0.0) };
                    } else {
                        set.move_choice(down);
                    }
                    return true;
                }
                if press {
                    if let Some(act) = set.chosen_act() {
                        self.settings_act(act);
                    }
                    return true;
                }
                false
            }
            WindowContent::Pii(pp) => {
                if down || up {
                    pp.move_choice(down);
                    return true;
                }
                let btn = if letter("k") {
                    PiiBtn::Confirm
                } else if letter("x") {
                    PiiBtn::Dismiss
                } else if delete {
                    PiiBtn::Delete
                } else {
                    return false;
                };
                if let Some(id) = pp.chosen.and_then(|i| pp.rows.get(i)).map(|r| r.id.clone()) {
                    self.pii_press(&id, btn);
                }
                true
            }
            WindowContent::Models(mp) => {
                if down || up {
                    mp.move_choice(down);
                    return true;
                }
                let btn = if letter("r") {
                    ModelBtn::Router
                } else if letter("q") {
                    ModelBtn::Reasoning
                } else if delete {
                    ModelBtn::Delete
                } else {
                    return false;
                };
                if let Some(f) = mp.chosen.and_then(|i| mp.models.get(i)).map(|m| m.filename.clone()) {
                    self.model_press(&f, btn);
                }
                true
            }
            WindowContent::Devices(dp) => {
                if matches!(key, Key::Named(NamedKey::Tab)) {
                    dp.move_focus(mods.shift_key());
                    return true;
                }
                if press {
                    if let Some(b) = dp.focus.clone() {
                        self.devices_press(b);
                    }
                    return true;
                }
                false
            }
            _ => false,
        }
    }

    /// The browser's keys (RH9): Tab and Shift+Tab move the focus through its controls in the drawn
    /// order, and around; Enter or Space presses the focused button; while the address field holds
    /// the focus, typing, Backspace and Enter do what they did; a character typed while a button
    /// holds it goes to the field, which takes the focus back. Escape closes the window.
    pub(super) fn browser_key(&mut self, top: usize, key: &Key, text: Option<&str>, mods: ModifiersState) {
        let WindowContent::Browser(b) = &mut self.windows[top].content else { return };
        let on_field = b.focus == BrowserCtl::Field;
        match key {
            Key::Named(NamedKey::Escape) => {
                self.windows.pop();
            }
            Key::Named(NamedKey::Tab) => b.move_focus(mods.shift_key()),
            Key::Named(NamedKey::Enter) if on_field => self.browser_press(top, BrowserCtl::Go),
            Key::Named(NamedKey::Enter | NamedKey::Space) if !on_field => {
                let c = b.focus;
                self.browser_press(top, c);
            }
            Key::Named(NamedKey::Backspace) => {
                if on_field {
                    b.url.pop();
                }
            }
            _ => {
                if let Some(t) = text {
                    let typed: String = t.chars().filter(|ch| !ch.is_control()).collect();
                    if !typed.is_empty() {
                        b.focus = BrowserCtl::Field;
                        b.url.push_str(&typed);
                    }
                }
            }
        }
    }

    /// The search's keys on its results (RH10), before its query takes the key: Down in the query
    /// chooses the first result, Up and Down move among them, Up on the first gives the keys back to
    /// the query, Enter opens the chosen result. Any other key, with a result chosen, goes back to the
    /// query, which takes it. Whether the key was the results'.
    pub(super) fn search_results_key(&mut self, top: usize, key: &Key) -> bool {
        let WindowContent::Search(sp) = &mut self.windows[top].content else { return false };
        match key {
            Key::Named(NamedKey::ArrowDown) if !sp.results.is_empty() => {
                sp.move_choice(true);
                true
            }
            Key::Named(NamedKey::ArrowUp) if sp.chosen.is_some() => {
                sp.move_choice(false);
                true
            }
            Key::Named(NamedKey::Enter) if sp.chosen.is_some() => {
                let doc = sp.chosen.and_then(|i| sp.results.get(i)).map(|(id, _)| id.clone());
                if let Some(id) = doc {
                    self.open_doc_by_id(&id);
                }
                true
            }
            _ => {
                sp.chosen = None;
                false
            }
        }
    }

    // ---- what each control does, by every hand -------------------------------------------------

    /// A Settings row that acts, as a click on it (RH6).
    pub(super) fn settings_act(&mut self, act: SettingsAct) {
        match act {
            SettingsAct::Theme => self.toggle_theme(),
            SettingsAct::Bubble => self.bubble_picker = true,
            SettingsAct::Trash(a) => self.trash_row_action(a),
        }
    }

    /// A personal-data record's button, as a click on it (RH7).
    pub(super) fn pii_press(&mut self, id: &str, btn: PiiBtn) {
        match btn {
            PiiBtn::Confirm => self.review_pii(id, sovereign_db::schema::ReviewState::Confirmed),
            PiiBtn::Dismiss => self.review_pii(id, sovereign_db::schema::ReviewState::Dismissed),
            PiiBtn::Delete => self.delete_pii(id),
        }
    }

    /// A model's button, as a click on it (RH8).
    pub(super) fn model_press(&mut self, file: &str, btn: ModelBtn) {
        match btn {
            ModelBtn::Router => self.assign_model(file, true),
            ModelBtn::Reasoning => self.assign_model(file, false),
            ModelBtn::Delete => self.delete_model(file),
        }
    }

    /// A browser's button, as a click on it (RH9).
    pub(super) fn browser_press(&mut self, wi: usize, c: BrowserCtl) {
        match c {
            BrowserCtl::Back => self.browser_js("history.back()"),
            BrowserCtl::Forward => self.browser_js("history.forward()"),
            BrowserCtl::Reload => self.browser_js("location.reload()"),
            BrowserCtl::Field => {}
            BrowserCtl::Go => self.browser_navigate(wi),
            BrowserCtl::Assess => self.browser_assess(wi),
            BrowserCtl::Save => self.browser_save(wi),
        }
    }

    /// A Devices window's button, as a click on it (RH11).
    pub(super) fn devices_press(&mut self, b: DevicesBtn) {
        use crate::device_rename::RenameTarget;
        match b {
            DevicesBtn::Pair => self.open_pairing(),
            DevicesBtn::Sync => self.p2p_sync_now(),
            DevicesBtn::RenameThis => self.open_device_rename(RenameTarget::ThisDevice),
            DevicesBtn::Rename(peer) => self.open_device_rename(RenameTarget::Paired(peer)),
            DevicesBtn::Forget(peer) => self.p2p_forget(&peer),
        }
    }

    // ---- a screen reader's actions --------------------------------------------------------------

    /// A screen reader's action on a node of the window on top (RH5 to RH11, C-READ RD3 and RD6), resolved
    /// by what the node stood for in the tree last given; nothing when that is gone from the window. Click
    /// does what a click on the control does, and chooses its row; Focus chooses the row, or focuses the
    /// control, and brings it into view; « scroll into view » brings the row into view and changes nothing
    /// else (no row is chosen, no focus moves).
    pub(super) fn reach_a11y_action(&mut self, local: u64, action: Action) {
        let Some(given) = self.a11y_reach.get(&local).cloned() else { return };
        let Some(top) = self.windows.len().checked_sub(1) else { return };
        let body = crate::panels::window_chrome(self.windows[top].bounds).2;
        if action == Action::ScrollIntoView {
            self.reach_scroll_into_view(top, given, body);
            return;
        }
        let click = action == Action::Click;
        if !click && action != Action::Focus {
            return;
        }
        match (given, &mut self.windows[top].content) {
            (Reach::SettingsTab(i), WindowContent::Settings(set)) => {
                if click && i < set.tabs.len() && i != set.active {
                    set.set_active(i);
                }
            }
            (Reach::SettingsRow(act), WindowContent::Settings(set)) => {
                let Some(k) = set.acting().iter().position(|(_, a)| *a == act) else { return };
                set.chosen = Some(k);
                if click {
                    self.settings_act(act);
                } else if let Some(r) = set.acting().get(k).map(|(r, _)| *r) {
                    set.bring_row_into_view(r);
                }
            }
            (Reach::PiiRecord(id) | Reach::Pii(id, _), WindowContent::Pii(pp)) if !click => {
                if let Some(i) = pp.rows.iter().position(|r| r.id == id) {
                    pp.chosen = Some(i);
                    pp.bring_into_view(i);
                }
            }
            (Reach::Pii(id, btn), WindowContent::Pii(pp)) => {
                let Some(i) = pp.rows.iter().position(|r| r.id == id) else { return };
                pp.chosen = Some(i);
                self.pii_press(&id, btn);
            }
            (Reach::ModelRow(f) | Reach::Model(f, _), WindowContent::Models(mp)) if !click => {
                if let Some(i) = mp.models.iter().position(|m| m.filename == f) {
                    mp.chosen = Some(i);
                    mp.bring_into_view(i);
                }
            }
            (Reach::Model(f, btn), WindowContent::Models(mp)) => {
                let Some(i) = mp.models.iter().position(|m| m.filename == f) else { return };
                mp.chosen = Some(i);
                self.model_press(&f, btn);
            }
            (Reach::Result(doc), WindowContent::Search(sp)) => {
                let Some(i) = sp.results.iter().position(|(id, _)| *id == doc) else { return };
                if click {
                    self.open_doc_by_id(&doc);
                } else {
                    sp.chosen = Some(i);
                    sp.bring_into_view(i);
                }
            }
            (Reach::Browser(c), WindowContent::Browser(b)) => {
                b.focus = c;
                if click {
                    self.browser_press(top, c);
                }
            }
            (Reach::Devices(d), WindowContent::Devices(dp)) => {
                if !dp.order().contains(&d) {
                    return;
                }
                dp.focus = Some(d.clone());
                if let DevicesBtn::Rename(p) | DevicesBtn::Forget(p) = &d {
                    dp.bring_into_view(p);
                }
                if click {
                    self.devices_press(d);
                }
            }
            // C-READ RD6: History's versions, and « Use this version » as Enter on the version uses it.
            (Reach::Version(c) | Reach::VersionUse(c), WindowContent::History(hp)) => {
                let Some(i) = hp.commits.iter().position(|v| v.commit_id == c) else { return };
                hp.selected = Some(i);
                hp.bring_into_view(i);
                if click && hp.offers_restore() {
                    let doc = hp.doc_id.clone();
                    self.restore_commit(&doc, &c);
                }
            }
            // C-READ RD6: the previous values, and their buttons as R and X on the chosen item.
            (Reach::Previous(id) | Reach::PreviousBtn(id, _), WindowContent::PreviousValues(pv)) if !click => {
                if let Some(i) = pv.rows.iter().position(|r| r.id == id) {
                    pv.selected = i;
                    let view_h = (body.height() - pv.hint_h()).max(0.0);
                    pv.bring_into_view(i, view_h);
                }
            }
            (Reach::PreviousBtn(id, btn), WindowContent::PreviousValues(pv)) => {
                let Some(i) = pv.rows.iter().position(|r| r.id == id) else { return };
                pv.selected = i;
                self.previous_value_action(top, btn);
            }
            _ => {}
        }
    }

    /// « Scroll into view » on a row of the window on top (C-READ RD3): the body scrolls until the row is
    /// wholly in view; nothing is chosen and no focus moves.
    fn reach_scroll_into_view(&mut self, top: usize, given: Reach, body: vello::kurbo::Rect) {
        match (given, &mut self.windows[top].content) {
            (Reach::SettingsRow(act), WindowContent::Settings(set)) => {
                if let Some(r) = set.acting().iter().find(|(_, a)| *a == act).map(|(r, _)| *r) {
                    set.bring_row_into_view(r);
                }
            }
            (Reach::SettingsLine(r), WindowContent::Settings(set)) => set.bring_row_into_view(r),
            (Reach::PiiRecord(id) | Reach::Pii(id, _), WindowContent::Pii(pp)) => {
                if let Some(i) = pp.rows.iter().position(|r| r.id == id) {
                    pp.bring_into_view(i);
                }
            }
            (Reach::ModelRow(f) | Reach::Model(f, _), WindowContent::Models(mp)) => {
                if let Some(i) = mp.models.iter().position(|m| m.filename == f) {
                    mp.bring_into_view(i);
                }
            }
            (Reach::Result(doc), WindowContent::Search(sp)) => {
                if let Some(i) = sp.results.iter().position(|(id, _)| *id == doc) {
                    sp.bring_into_view(i);
                }
            }
            (Reach::Devices(DevicesBtn::Rename(p) | DevicesBtn::Forget(p)), WindowContent::Devices(dp)) => dp.bring_into_view(&p),
            (Reach::Version(c) | Reach::VersionUse(c), WindowContent::History(hp)) => {
                if let Some(i) = hp.commits.iter().position(|v| v.commit_id == c) {
                    hp.bring_into_view(i);
                }
            }
            (Reach::Previous(id) | Reach::PreviousBtn(id, _), WindowContent::PreviousValues(pv)) => {
                if let Some(i) = pv.rows.iter().position(|r| r.id == id) {
                    let view_h = (body.height() - pv.hint_h()).max(0.0);
                    pv.bring_into_view(i, view_h);
                }
            }
            _ => {}
        }
    }

    // ---- the tree -------------------------------------------------------------------------------

    /// The tree of the window on top, when it is one C-REACH's second part reaches, and what each of
    /// its nodes stands for, kept until the next tree (AL2's rule).
    pub(super) fn reach_tree(&mut self) -> Option<ReachTree> {
        let mut b = Built::with(std::mem::take(&mut self.a11y_reach_ids));
        let root = match self.windows.last().map(|w| &w.content) {
            Some(WindowContent::Settings(set)) => {
                let kids = settings_nodes(&mut b, set);
                b.group(Role::GenericContainer, None, kids)
            }
            Some(WindowContent::Pii(pp)) => {
                let kids = pii_nodes(&mut b, pp);
                b.group(Role::GenericContainer, None, kids)
            }
            Some(WindowContent::Models(mp)) => {
                let kids = models_nodes(&mut b, mp);
                b.group(Role::GenericContainer, None, kids)
            }
            Some(WindowContent::Search(sp)) => {
                let kids = search_nodes(&mut b, sp);
                b.group(Role::GenericContainer, None, kids)
            }
            Some(WindowContent::Browser(br)) => {
                let kids = browser_nodes(&mut b, br);
                b.group(Role::GenericContainer, None, kids)
            }
            Some(WindowContent::Devices(dp)) => {
                let kids = devices_nodes(&mut b, dp);
                b.group(Role::GenericContainer, None, kids)
            }
            Some(WindowContent::History(hp)) => {
                let kids = history_nodes(&mut b, hp);
                b.group(Role::GenericContainer, None, kids)
            }
            Some(WindowContent::PreviousValues(pv)) => {
                let kids = previous_nodes(&mut b, pv);
                b.group(Role::GenericContainer, None, kids)
            }
            _ => {
                self.a11y_reach_ids = b.ids;
                self.a11y_reach.clear();
                return None;
            }
        };
        self.a11y_reach_ids = b.ids;
        self.a11y_reach = b.given;
        Some((root, b.nodes, b.focus))
    }
}

/// Settings (RH5, RH6): the tab list, the keys line, then the tab panel named by the shown tab with
/// its rows, each row that acts a button named by its key, described by its value.
fn settings_nodes(b: &mut Built, set: &crate::panels::SettingsPanel) -> Vec<NodeId> {
    let mut tabs = Vec::new();
    for (i, t) in set.tabs.iter().enumerate() {
        let mut n = Node::new(Role::Tab);
        n.set_label(t.as_str());
        let shown = i == set.active;
        n.set_selected(shown);
        if !shown {
            // A tab already shown, clicked, changes nothing: it offers no Click (RH1).
            n.add_action(Action::Click);
        }
        let id = b.push_given(n, Reach::SettingsTab(i));
        tabs.push(id);
    }
    let list = b.group(Role::TabList, Some("Settings"), tabs);
    let (first, second) = set.keys_lines();
    let k1 = b.label(first);
    let k2 = b.label(second);
    let acts = set.acting();
    let mut rows = Vec::new();
    for (i, (header, key, val)) in set.rows_src.iter().enumerate() {
        let id = if let Some(k) = acts.iter().position(|(r, _)| *r == i) {
            let id = b.button(key, Reach::SettingsRow(acts[k].1.clone()), set.chosen == Some(k));
            if let Some((_, n)) = b.nodes.iter_mut().find(|(n, _)| *n == id) {
                n.set_description(val.as_str());
            }
            id
        } else if *header || val.is_empty() {
            b.label(key)
        } else {
            b.label(&format!("{key}: {val}"))
        };
        // C-READ RD3: every row of the scrolled tab, brought into view by a screen reader.
        b.given.entry(id.0 & !REACH_NS).or_insert(Reach::SettingsLine(i));
        rows.push(b.scrolls(id));
    }
    let shown = set.tabs.get(set.active).map(String::as_str).unwrap_or("");
    let panel = b.group(Role::TabPanel, Some(shown), rows);
    vec![list, k1, k2, panel]
}

/// The personal-data window (RH7): the keys line, then each kind's heading, a label, and its
/// records, each a list item named by its line with its three buttons.
fn pii_nodes(b: &mut Built, pp: &crate::panels::PiiPanel) -> Vec<NodeId> {
    let mut out = vec![b.label("PII dashboard")];
    if pp.rows.is_empty() {
        out.push(b.label("No PII detected or stored yet"));
        return out;
    }
    out.push(b.label(crate::panels::PII_KEYS));
    let mut i = 0;
    while i < pp.rows.len() {
        let kind = pp.rows[i].kind.clone();
        let n = pp.rows[i..].iter().take_while(|r| r.kind == kind).count();
        out.push(b.label(&format!("{kind}: {n} record{}", if n == 1 { "" } else { "s" })));
        let mut items = Vec::new();
        for (j, r) in pp.rows[i..i + n].iter().enumerate() {
            let buttons = vec![
                b.button("Keep", Reach::Pii(r.id.clone(), PiiBtn::Confirm), false),
                b.button("Dismiss", Reach::Pii(r.id.clone(), PiiBtn::Dismiss), false),
                b.button("Delete", Reach::Pii(r.id.clone(), PiiBtn::Delete), false),
            ];
            let item = b.item(&pp.line(i + j), Reach::PiiRecord(r.id.clone()), pp.chosen == Some(i + j), buttons);
            items.push(b.scrolls(item));
        }
        out.push(b.group(Role::List, None, items));
        i += n;
    }
    out
}

/// The models window (RH8): « Models », the keys line, each model a list item named by its line with
/// its three buttons; then the learned trust, as lines.
fn models_nodes(b: &mut Built, mp: &crate::panels::ModelsPanel) -> Vec<NodeId> {
    let mut out = vec![b.label("Models")];
    if !mp.models.is_empty() {
        out.push(b.label(crate::panels::MODEL_KEYS));
        let mut items = Vec::new();
        for (i, m) in mp.models.iter().enumerate() {
            let f = &m.filename;
            let buttons = vec![
                b.button("Set as router model", Reach::Model(f.clone(), ModelBtn::Router), false),
                b.button("Set as reasoning model", Reach::Model(f.clone(), ModelBtn::Reasoning), false),
                b.button("Delete", Reach::Model(f.clone(), ModelBtn::Delete), false),
            ];
            let item = b.item(&mp.line(i), Reach::ModelRow(f.clone()), mp.chosen == Some(i), buttons);
            items.push(b.scrolls(item));
        }
        out.push(b.group(Role::List, None, items));
    }
    for line in mp.trust_lines() {
        out.push(b.label(&line));
    }
    out
}

/// The search's results (RH10): while there are results, the line above them, then a list box
/// « Results », each result an option named by its title; the chosen one selected and focused.
fn search_nodes(b: &mut Built, sp: &crate::panels::SearchPanel) -> Vec<NodeId> {
    if sp.results.is_empty() {
        return Vec::new();
    }
    let line = b.label(crate::panels::SEARCH_RESULTS_LINE);
    let mut options = Vec::new();
    for (i, (doc, title)) in sp.results.iter().enumerate() {
        let chosen = sp.chosen == Some(i);
        let mut n = Node::new(Role::ListBoxOption);
        n.set_label(title.as_str());
        n.set_selected(chosen);
        n.add_action(Action::Click);
        n.add_action(Action::Focus);
        n.add_action(Action::ScrollIntoView);
        let id = b.push_given(n, Reach::Result(doc.clone()));
        if chosen {
            b.focus = Some(id);
        }
        options.push(id);
    }
    let list = b.group(Role::ListBox, Some("Results"), options);
    vec![line, list]
}

/// The browser (RH9): the page's title, then its controls in the drawn order (the address a text
/// input « URL » holding its text), then its reliability line.
fn browser_nodes(b: &mut Built, br: &crate::panels::BrowserPanel) -> Vec<NodeId> {
    let mut out = vec![b.label(&format!("Browser: {}", br.title))];
    for c in BrowserCtl::ORDER {
        let focused = br.focus == c;
        if c == BrowserCtl::Field {
            let mut n = Node::new(Role::TextInput);
            n.set_label("URL");
            n.set_value(br.url.as_str());
            n.add_action(Action::Focus);
            let id = b.push_given(n, Reach::Browser(c));
            if focused {
                b.focus = Some(id);
            }
            out.push(id);
        } else {
            out.push(b.button(c.name(), Reach::Browser(c), focused));
        }
    }
    out.push(b.label(&br.info_text()));
    out
}

/// The Devices window (RH1, RH11): this device's line and the sentence under it, its buttons in the
/// drawn order, then each paired device's line with its Rename and Forget.
fn devices_nodes(b: &mut Built, dp: &crate::panels::DevicesPanel) -> Vec<NodeId> {
    let focus = dp.focus.clone();
    let mut out = vec![b.label("Devices & Sync")];
    let lines = dp.a11y_lines();
    let mut lines = lines.into_iter();
    if let Some(first) = lines.next() {
        out.push(b.label(&first));
    }
    out.push(b.label(crate::device_name::KEEP_LEARNED));
    for d in [DevicesBtn::Pair, DevicesBtn::Sync, DevicesBtn::RenameThis] {
        let f = focus.as_ref() == Some(&d);
        out.push(b.button(&dp.button_name(&d), Reach::Devices(d), f));
    }
    if dp.rows.is_empty() || dp.unreadable.is_some() {
        for l in lines {
            out.push(b.label(&l));
        }
    } else {
        for (r, line) in dp.rows.iter().zip(lines) {
            out.push(b.label(&line));
            for d in [DevicesBtn::Rename(r.peer_id.clone()), DevicesBtn::Forget(r.peer_id.clone())] {
                let f = focus.as_ref() == Some(&d);
                let id = b.button(&dp.button_name(&d), Reach::Devices(d), f);
                out.push(b.scrolls(id));
            }
        }
    }
    out
}

/// History (C-READ RD6): its name, the keys line, then each version a list item named by its line, with its
/// « Use this version » when it can be read; the chosen version holds the focus.
fn history_nodes(b: &mut Built, hp: &crate::panels::HistoryPanel) -> Vec<NodeId> {
    let mut out = vec![b.label(&format!("History of {}", hp.doc_title))];
    if hp.commits.is_empty() {
        out.push(b.label("No saved versions yet"));
        return out;
    }
    out.push(b.label(crate::panels::HISTORY_KEYS));
    let mut items = Vec::new();
    for (i, c) in hp.commits.iter().enumerate() {
        let mut buttons = Vec::new();
        if c.could_not_read.is_none() {
            let id = b.button("Use this version", Reach::VersionUse(c.commit_id.clone()), false);
            buttons.push(b.scrolls(id));
        }
        let line = format!("{} \u{2014} {}", c.when_line(), c.shown());
        let item = b.item(&line, Reach::Version(c.commit_id.clone()), hp.selected == Some(i), buttons);
        items.push(b.scrolls(item));
    }
    out.push(b.group(Role::List, None, items));
    out
}

/// Previous values (C-READ RD6): its name, the notice it says, the keys line, then each previous value a list
/// item named by its words, with « Restore » when it can be restored and « Remove from list »; the chosen one
/// holds the focus.
fn previous_nodes(b: &mut Built, pv: &crate::panels::PreviousValuesPanel) -> Vec<NodeId> {
    use crate::panels::PrevBtn;
    let mut out = vec![b.label("Previous values")];
    if pv.rows.is_empty() {
        out.push(b.label("No previous values. When a sync replaces an item, its earlier value is kept here."));
        return out;
    }
    if let Some(n) = pv.notice() {
        out.push(b.label(n));
    }
    out.push(b.label(crate::panels::PREVIOUS_KEYS));
    let mut items = Vec::new();
    for (i, r) in pv.rows.iter().enumerate() {
        let mut buttons = Vec::new();
        if r.can_restore {
            let id = b.button("Restore", Reach::PreviousBtn(r.id.clone(), PrevBtn::Restore), false);
            buttons.push(b.scrolls(id));
        }
        let id = b.button("Remove from list", Reach::PreviousBtn(r.id.clone(), PrevBtn::Forget), false);
        buttons.push(b.scrolls(id));
        let device = if r.device.is_empty() { "a paired device" } else { r.device.as_str() };
        let line = format!("{}, replaced by a sync from {device} on {}", r.label, r.when);
        let item = b.item(&line, Reach::Previous(r.id.clone()), pv.selected == i, buttons);
        items.push(b.scrolls(item));
    }
    out.push(b.group(Role::List, None, items));
    out
}
