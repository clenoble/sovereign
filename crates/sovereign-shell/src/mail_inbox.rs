//! The inbox (spec ch. 13, C-COMMS): reading (CM27) and her gestures (CM28). The list of her
//! contacts and « Not recognized », a contact's messages, a message opened with its links and its
//! conversation; on a contact's view, the favourite, the nature and the filing rule; on an opened
//! message, hiding, making a document and filing; the two dialogs. What it shows comes from the mail
//! host as plain lines (`mail_host.rs` reads and writes the store); what a screen reader and the
//! keyboard reach is here, and what it asks of the host comes back to the shell as a [`Step`].
//!
//! It reads no mail and reaches no model.

use accesskit::{Action, Node, NodeId, Role, Toggled, Tree, TreeId, TreeUpdate};
use vello::kurbo::{Point, Rect};

/// The inbox's ids in the shell's tree.
pub(crate) const MAIL_INBOX_NS: u64 = 1 << 42;

pub(crate) const INBOX: &str = "Inbox";
pub(crate) const FETCH_MAIL: &str = "Fetch mail";
const BACK: &str = "Back";
const KEYS: &str = "Up and Down move in the list, Enter opens or presses, Backspace goes back, Tab moves to the buttons and the links, Space chooses, Esc closes.";

const HIDE: &str = "Hide on this device";
const MAKE: &str = "Make a document";
const FILE_INTO: &str = "File into a thread";
const UNDO_FILING: &str = "Undo filing";
const ADD_FAVOURITE: &str = "Add to favourites";
const REMOVE_FAVOURITE: &str = "Remove from favourites";
const NATURE_GROUP: &str = "This contact is";
const NATURES: [&str; 3] = ["A person", "An organisation", "Automatic"];
const FILE_CONTACT: &str = "File this contact's mail into a thread";
const STOP_FILING: &str = "Stop filing";
const BRING_BACK: &str = "Bring back";

const MAKE_DIALOG: &str = "Make a document from this message";
const FILE_DIALOG: &str = "File this message into a thread";
const SOURCE_GROUP: &str = "Make it from";
const THREADS: &str = "Thread";
const CANCEL: &str = "Cancel";
const MAKE_THE_DOCUMENT: &str = "Make the document";
const CHOOSE_A_THREAD: &str = "Choose a thread";
const FILE: &str = "File";
const DIALOG_KEYS: &str = "Tab and Shift+Tab move, the arrows move in a group or the list, Space chooses, Enter presses the focused button, Esc closes without doing anything.";

/// An entry of the list: a contact, by its address, « Not recognized », or the messages too large to
/// fetch (CM27).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EntryKey {
    Contact(String),
    NotRecognized,
    TooLarge,
}

/// An entry, its name as drawn.
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) key: EntryKey,
    pub(crate) name: String,
}

/// A message's line, its name as drawn, and what the line also shows (its account, its address and
/// provenance, its thread).
#[derive(Clone, Debug)]
pub(crate) struct Line {
    pub(crate) id: Vec<u8>,
    pub(crate) name: String,
    pub(crate) extra: String,
}

/// A contact's view's own controls (CM28): her favourite, the nature she chose, her rule.
#[derive(Clone, Debug, Default)]
pub(crate) struct ContactView {
    pub(crate) name: String,
    pub(crate) favourite: bool,
    /// The nature she chose, by its place in « A person », « An organisation », « Automatic ».
    pub(crate) nature: Option<usize>,
    /// The thread her rule files this contact's mail into, by its name.
    pub(crate) rule: Option<String>,
}

/// A message opened, its parts as shown.
#[derive(Clone, Debug, Default)]
pub(crate) struct Opened {
    pub(crate) parts: Vec<String>,
    pub(crate) body: String,
    pub(crate) attachments: Vec<String>,
    pub(crate) links: Vec<(String, String)>,
    pub(crate) conversation: Vec<String>,
    /// The thread it is filed in, by its name (her filing or her rule).
    pub(crate) filed: Option<String>,
    /// Whether her own filing of it is what files it (« Undo filing » undoes only that).
    pub(crate) filed_by_her: bool,
}

/// Where she is in the inbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Level {
    List,
    Lines(EntryKey),
    Message(EntryKey, Vec<u8>),
}

/// Which dialog is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DialogKind {
    Make,
    FileMessage,
    /// The contact's rule, its name as its entry shows it.
    FileContact(String),
}

/// No source chosen: none of a dialog's sources can be (a message that cannot be read safely, CM8).
const NONE_CHOSEN: usize = usize::MAX;

/// A dialog of the kind of SQ1, on top of the inbox and alone.
#[derive(Clone, Debug)]
pub(crate) struct Dialog {
    pub(crate) kind: DialogKind,
    /// What to make the document from (Make only): the text, then each attachment.
    pub(crate) sources: Vec<String>,
    /// Whether each source can be chosen: an attachment with no text Sovereign can show cannot
    /// (CM28, decided by delegation 2026-11-28).
    pub(crate) choosable: Vec<bool>,
    pub(crate) source: usize,
    /// Her live threads: (id, name).
    pub(crate) threads: Vec<(String, String)>,
    pub(crate) chosen: Option<usize>,
    focus: DStop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DStop {
    Source(usize),
    Thread(usize),
    Cancel,
    Confirm,
}

impl Dialog {
    pub(crate) fn new(kind: DialogKind, sources: Vec<String>, threads: Vec<(String, String)>) -> Dialog {
        let choosable = vec![true; sources.len()];
        Dialog { kind, sources, choosable, source: 0, threads, chosen: None, focus: DStop::Cancel }
    }

    /// The same dialog, some of its sources not to be chosen.
    pub(crate) fn with_choosable(mut self, choosable: Vec<bool>) -> Dialog {
        // What is chosen at first is the first source that can be; none when none can (CM8).
        self.source = choosable.iter().position(|c| *c).unwrap_or(NONE_CHOSEN);
        self.choosable = choosable;
        self
    }

    fn name(&self) -> String {
        match &self.kind {
            DialogKind::Make => MAKE_DIALOG.into(),
            DialogKind::FileMessage => FILE_DIALOG.into(),
            DialogKind::FileContact(name) => format!("File {name}'s mail into a thread"),
        }
    }

    fn confirm_label(&self) -> &'static str {
        match self.kind {
            DialogKind::Make if self.chosen.is_none() => CHOOSE_A_THREAD,
            DialogKind::Make => MAKE_THE_DOCUMENT,
            _ => FILE,
        }
    }

    fn stops(&self) -> Vec<DStop> {
        let mut v: Vec<DStop> = (0..self.sources.len()).map(DStop::Source).collect();
        v.extend((0..self.threads.len()).map(DStop::Thread));
        v.push(DStop::Cancel);
        v.push(DStop::Confirm);
        v
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    Fetch,
    Back,
    Favourite,
    Nature(usize),
    Rule,
    Item(usize),
    Hide,
    Make,
    FileOne,
    UndoFiling,
    Link(usize),
    BringBack(usize),
}

/// What the shell does after a key, a click or a screen reader's action.
#[derive(Clone, Debug)]
pub(crate) enum Step {
    None,
    Fetch,
    /// To another level; the host fills it.
    Go(Level),
    /// A link's address, for Sovereign's browser (CM13).
    Link(String),
    /// CM3: the opened message, hidden on this device.
    Hide(Vec<u8>),
    /// CM3: a hidden message brought back.
    BringBack(Vec<u8>),
    /// A dialog to open; the host fills its threads and sources.
    Open(DialogKind),
    /// The dialog's confirming button, a thread chosen: what to make from, the thread's id.
    Confirm(DialogKind, usize, String),
    /// CM17: her filing of the opened message undone.
    UndoFiling(Vec<u8>),
    /// CM28: the contact's favourite set to this.
    Favourite(bool),
    /// CM14: the contact's nature, by its place.
    Nature(usize),
    /// CM17: the contact's rule undone.
    StopFiling,
}

/// The inbox's mail, as the window shows it.
pub(crate) struct MailInbox {
    pub(crate) level: Level,
    pub(crate) entries: Vec<Entry>,
    pub(crate) lines: Vec<Line>,
    pub(crate) opened: Option<Opened>,
    pub(crate) contact: Option<ContactView>,
    /// The view's hidden messages: (identity, its line).
    pub(crate) hidden: Vec<(Vec<u8>, String)>,
    pub(crate) dialog: Option<Dialog>,
    /// The host's count of fetches finished when this was filled: a later one refills it.
    pub(crate) generation: u64,
    focus: Stop,
    hits: Vec<(Rect, usize)>,
    /// How far the view is scrolled, in pixels, under what is held at its top (CM27).
    pub(crate) scroll: f64,
    /// The same in an open dialog, under its name.
    pub(crate) dialog_scroll: f64,
    /// The focus moved: the next frame scrolls the least that brings the focused line whole into
    /// view.
    pub(crate) keep_focus: bool,
    /// What the last frame laid out, for the keys, the wheel and the scrollbar.
    pub(crate) geom: Geom,
    /// The texts laid out, kept from one frame to the next while they stay the same.
    pub(crate) shaped: std::collections::HashMap<(String, u32, u32), parley::Layout<crate::text::Brush>>,
}

/// What a frame of the inbox laid out (CM27): the view under what is held at the top, how tall all
/// that scrolls is, the controls held at the top and those drawn whole in the view, the scrollbar.
#[derive(Clone, Debug, Default)]
pub(crate) struct Geom {
    pub(crate) painted: bool,
    pub(crate) view: Rect,
    pub(crate) content_h: f64,
    pub(crate) held: Vec<usize>,
    pub(crate) whole: Vec<usize>,
    /// The scrollbar's thumb as drawn, and its height.
    pub(crate) thumb: Option<Rect>,
}

/// How far a turn of the wheel scrolls, by line (CM27).
pub(crate) const WHEEL_LINE: f64 = 24.0;
/// How far Up or Down scrolls a message's text, whose lines take no focus.
const ARROW_STEP: f64 = 40.0;

/// One level as the host fills it.
#[derive(Default)]
pub(crate) struct Filled {
    pub(crate) entries: Vec<Entry>,
    pub(crate) lines: Vec<Line>,
    pub(crate) opened: Option<Opened>,
    pub(crate) contact: Option<ContactView>,
    pub(crate) hidden: Vec<(Vec<u8>, String)>,
}

fn id(n: u64) -> NodeId {
    NodeId(n)
}

const ID_ROOT: u64 = 1;
const ID_FETCH: u64 = 2;
const ID_BACK: u64 = 3;
const ID_KEYS: u64 = 4;
const ID_FAV: u64 = 10;
const ID_NATURE_GROUP: u64 = 11;
const ID_NATURE: u64 = 12;
const ID_RULE_TEXT: u64 = 16;
const ID_RULE: u64 = 17;
const ID_HIDE: u64 = 20;
const ID_MAKE: u64 = 21;
const ID_FILE_ONE: u64 = 22;
const ID_FILED_TEXT: u64 = 23;
const ID_UNDO_FILING: u64 = 24;
const ID_HIDDEN_HEAD: u64 = 30;
const ID_DIALOG: u64 = 40;
const ID_SOURCE_GROUP: u64 = 41;
const ID_THREAD_LIST: u64 = 42;
const ID_DIALOG_KEYS: u64 = 43;
const ID_CANCEL: u64 = 44;
const ID_CONFIRM: u64 = 45;
const ID_ITEMS: u64 = 1000;
const ID_PARTS: u64 = 3000;
const ID_BODY: u64 = 3999;
const ID_ATTACH: u64 = 4000;
const ID_LINKS: u64 = 5000;
const ID_CONV: u64 = 6000;
const ID_HIDDEN: u64 = 7000;
const ID_BRING: u64 = 8000;
const ID_SOURCE: u64 = 9000;
const ID_THREAD: u64 = 10000;

fn stop_id(s: Stop) -> u64 {
    match s {
        Stop::Fetch => ID_FETCH,
        Stop::Back => ID_BACK,
        Stop::Favourite => ID_FAV,
        Stop::Nature(i) => ID_NATURE + i as u64,
        Stop::Rule => ID_RULE,
        Stop::Item(i) => ID_ITEMS + i as u64,
        Stop::Hide => ID_HIDE,
        Stop::Make => ID_MAKE,
        Stop::FileOne => ID_FILE_ONE,
        Stop::UndoFiling => ID_UNDO_FILING,
        Stop::Link(i) => ID_LINKS + i as u64,
        Stop::BringBack(i) => ID_BRING + i as u64,
    }
}

fn dstop_id(s: DStop) -> u64 {
    match s {
        DStop::Source(i) => ID_SOURCE + i as u64,
        DStop::Thread(i) => ID_THREAD + i as u64,
        DStop::Cancel => ID_CANCEL,
        DStop::Confirm => ID_CONFIRM,
    }
}

fn button(label: &str) -> Node {
    let mut b = Node::new(Role::Button);
    b.set_label(label);
    b.add_action(Action::Click);
    b.add_action(Action::Focus);
    b
}

fn label(text: &str) -> Node {
    let mut l = Node::new(Role::Label);
    l.set_value(text);
    l
}

fn radio(name: &str, checked: bool) -> Node {
    let mut r = Node::new(Role::RadioButton);
    r.set_label(name);
    r.set_toggled(if checked { Toggled::True } else { Toggled::False });
    r.add_action(Action::Click);
    r.add_action(Action::Focus);
    r
}

fn mark(on: bool) -> &'static str {
    if on {
        "(\u{25CF}) "
    } else {
        "( ) "
    }
}

/// The most characters of an opened message's line drawn as one line (CM27, v2.0.253).
const DRAWN_LINE: usize = 1_000;

/// A line of an opened message as it is drawn (CM27): whole up to 1,000 characters; else pieces,
/// each cut at the last white space of its first 1,000 characters (that white space in neither
/// piece), or after the 1,000th when it has none. For the drawing only.
fn drawn_pieces(line: &str) -> Vec<String> {
    let mut rest: &str = line;
    // Counted once, then by what each piece takes: the cut stays linear in the line's length.
    let mut left = rest.chars().count();
    let mut out = Vec::new();
    while left > DRAWN_LINE {
        // The byte where the 1,001st character starts.
        let end = rest.char_indices().nth(DRAWN_LINE).map(|(b, _)| b).unwrap_or(rest.len());
        let window = &rest[..end];
        match window.char_indices().rev().find(|(_, c)| c.is_whitespace()) {
            Some((b, c)) if b > 0 => {
                let piece = &window[..b];
                left -= piece.chars().count() + 1;
                out.push(piece.to_string());
                rest = &rest[b + c.len_utf8()..];
            }
            _ => {
                left -= DRAWN_LINE;
                out.push(window.to_string());
                rest = &rest[end..];
            }
        }
    }
    out.push(rest.to_string());
    out
}

/// Moves from `at` among `stops` by Tab (or Shift+Tab); the stops a `group` gives the same key are
/// one stop, entered at its first.
fn tab<S: Copy + PartialEq>(stops: &[S], at: S, back: bool, group: impl Fn(S) -> Option<u8>) -> S {
    let n = stops.len();
    if n == 0 {
        return at;
    }
    let i = stops.iter().position(|s| *s == at).unwrap_or(0);
    let mut j = i;
    loop {
        j = if back { (j + n - 1) % n } else { (j + 1) % n };
        if j == i {
            return at;
        }
        let g = group(stops[j]);
        if g.is_none() || g != group(at) {
            break;
        }
    }
    match group(stops[j]) {
        Some(g) => stops.iter().copied().find(|s| group(*s) == Some(g)).unwrap_or(stops[j]),
        None => stops[j],
    }
}

impl MailInbox {
    pub(crate) fn new(entries: Vec<Entry>, generation: u64) -> MailInbox {
        let focus = if entries.is_empty() { Stop::Fetch } else { Stop::Item(0) };
        MailInbox {
            level: Level::List,
            entries,
            lines: Vec::new(),
            opened: None,
            contact: None,
            hidden: Vec::new(),
            dialog: None,
            generation,
            focus,
            hits: Vec::new(),
            scroll: 0.0,
            dialog_scroll: 0.0,
            keep_focus: false,
            geom: Geom::default(),
            shaped: std::collections::HashMap::new(),
        }
    }

    /// The level filled anew by the host.
    pub(crate) fn fill(&mut self, level: Level, filled: Filled, generation: u64) {
        let moved = level != self.level;
        self.level = level;
        self.entries = filled.entries;
        self.lines = filled.lines;
        self.opened = filled.opened;
        self.contact = filled.contact;
        self.hidden = filled.hidden;
        self.generation = generation;
        if moved {
            self.dialog = None;
            // Another view: it opens at its top. A refresh of the same view keeps its scroll.
            self.scroll = 0.0;
            self.dialog_scroll = 0.0;
        }
        if moved || !self.stops().contains(&self.focus) {
            self.focus = match self.item_count() {
                0 => self.stops()[0],
                _ => Stop::Item(0),
            };
        }
    }

    /// The message opened, if one is.
    pub(crate) fn opened_id(&self) -> Option<Vec<u8>> {
        match &self.level {
            Level::Message(_, id) => Some(id.clone()),
            _ => None,
        }
    }

    /// The contact whose view or message is shown, by its address.
    pub(crate) fn contact_address(&self) -> Option<String> {
        match &self.level {
            Level::Lines(EntryKey::Contact(a)) | Level::Message(EntryKey::Contact(a), _) => Some(a.clone()),
            _ => None,
        }
    }

    pub(crate) fn dialog_open(&self) -> bool {
        self.dialog.is_some()
    }

    fn item_count(&self) -> usize {
        match self.level {
            Level::List => self.entries.len(),
            Level::Lines(_) => self.lines.len(),
            Level::Message(..) => 0,
        }
    }

    fn stops(&self) -> Vec<Stop> {
        let mut v = vec![Stop::Fetch];
        if self.level != Level::List {
            v.push(Stop::Back);
        }
        if matches!(self.level, Level::Lines(EntryKey::Contact(_))) && self.contact.is_some() {
            v.push(Stop::Favourite);
            v.extend((0..NATURES.len()).map(Stop::Nature));
            v.push(Stop::Rule);
        }
        v.extend((0..self.item_count()).map(Stop::Item));
        if let Level::Message(..) = self.level {
            v.extend([Stop::Hide, Stop::Make, Stop::FileOne]);
            if self.opened.as_ref().is_some_and(|o| o.filed_by_her) {
                v.push(Stop::UndoFiling);
            }
            if let Some(o) = &self.opened {
                v.extend((0..o.links.len()).map(Stop::Link));
            }
        }
        if matches!(self.level, Level::Lines(_)) {
            v.extend((0..self.hidden.len()).map(Stop::BringBack));
        }
        v
    }

    fn up(&self) -> Option<Level> {
        match &self.level {
            Level::List => None,
            Level::Lines(_) => Some(Level::List),
            Level::Message(k, _) => Some(Level::Lines(k.clone())),
        }
    }

    fn press(&mut self, s: Stop) -> Step {
        self.focus = s;
        match s {
            Stop::Fetch => Step::Fetch,
            Stop::Back => self.up().map(Step::Go).unwrap_or(Step::None),
            Stop::Item(i) => match &self.level {
                Level::List => self.entries.get(i).map(|e| Step::Go(Level::Lines(e.key.clone()))).unwrap_or(Step::None),
                // A message too large has no identity: its line cannot be opened (CM27).
                Level::Lines(EntryKey::TooLarge) => Step::None,
                Level::Lines(k) => self.lines.get(i).map(|l| Step::Go(Level::Message(k.clone(), l.id.clone()))).unwrap_or(Step::None),
                Level::Message(..) => Step::None,
            },
            Stop::Link(i) => self.opened.as_ref().and_then(|o| o.links.get(i)).map(|l| Step::Link(l.1.clone())).unwrap_or(Step::None),
            Stop::Favourite => Step::Favourite(!self.contact.as_ref().is_some_and(|c| c.favourite)),
            Stop::Nature(i) => Step::Nature(i),
            Stop::Rule => match self.contact.as_ref() {
                Some(c) if c.rule.is_some() => Step::StopFiling,
                Some(c) => Step::Open(DialogKind::FileContact(c.name.clone())),
                None => Step::None,
            },
            Stop::Hide => self.opened_id().map(Step::Hide).unwrap_or(Step::None),
            Stop::Make => Step::Open(DialogKind::Make),
            Stop::FileOne => Step::Open(DialogKind::FileMessage),
            Stop::UndoFiling => self.opened_id().map(Step::UndoFiling).unwrap_or(Step::None),
            Stop::BringBack(i) => self.hidden.get(i).map(|h| Step::BringBack(h.0.clone())).unwrap_or(Step::None),
        }
    }

    fn dialog_press(&mut self, s: DStop) -> Step {
        let Some(d) = self.dialog.as_mut() else { return Step::None };
        d.focus = s;
        match s {
            DStop::Source(i) => {
                if d.choosable.get(i).copied().unwrap_or(true) {
                    d.source = i;
                }
                Step::None
            }
            DStop::Thread(i) => {
                d.chosen = Some(i);
                Step::None
            }
            DStop::Cancel => {
                self.dialog = None;
                Step::None
            }
            // Nothing is done for her without a thread chosen: the dialog stays, saying why.
            DStop::Confirm => match d.chosen.and_then(|i| d.threads.get(i)).map(|t| t.0.clone()) {
                // Nothing to make it from: nothing is made (CM8).
                Some(_) if d.kind == DialogKind::Make && d.source == NONE_CHOSEN => Step::None,
                Some(thread) => {
                    let step = Step::Confirm(d.kind.clone(), d.source, thread);
                    self.dialog = None;
                    step
                }
                None => Step::None,
            },
        }
    }

    /// A dialog opened, its focus on « Cancel ».
    pub(crate) fn open_dialog(&mut self, d: Dialog) {
        self.dialog = Some(d);
        self.dialog_scroll = 0.0;
        self.keep_focus = true;
    }

    /// The scroll of what is shown: the dialog's when one is open.
    pub(crate) fn scroll_now(&self) -> f64 {
        if self.dialog.is_some() {
            self.dialog_scroll
        } else {
            self.scroll
        }
    }

    pub(crate) fn set_scroll(&mut self, y: f64) {
        let max = (self.geom.content_h - self.geom.view.height()).max(0.0);
        let y = y.clamp(0.0, max);
        if self.dialog.is_some() {
            self.dialog_scroll = y;
        } else {
            self.scroll = y;
        }
    }

    /// The wheel turned `lines` lines (up when positive, as the shell's other windows read it).
    pub(crate) fn wheel(&mut self, lines: f64) {
        self.set_scroll(self.scroll_now() - lines * WHEEL_LINE);
    }

    /// The scrollbar's thumb dragged so that its top stands at `y` (CM27).
    pub(crate) fn drag_thumb_to(&mut self, y: f64) {
        let Some(t) = self.geom.thumb else { return };
        let view = self.geom.view;
        let track = (view.height() - t.height()).max(1.0);
        let max = (self.geom.content_h - view.height()).max(0.0);
        self.set_scroll((y - view.y0) / track * max);
    }

    /// The scrollbar's thumb as the last frame drew it, in the scene's coordinates.
    pub(crate) fn scrollbar(&self) -> Option<Rect> {
        self.geom.thumb
    }

    /// Whether a key may act on the focused line: one drawn whole by the last frame, or held at the
    /// top, or one the next frame brings into view (CM27).
    fn focused_whole(&self) -> bool {
        if !self.geom.painted || self.keep_focus {
            return true;
        }
        match self.focused_place() {
            Some(p) => self.geom.held.contains(&p) || self.geom.whole.contains(&p),
            None => true,
        }
    }

    /// Page Up or Page Down: the focus moves by as many lines as the view holds, drawn whole; in an
    /// opened message, whose text takes no focus, the text scrolls by the view.
    fn page(&mut self, down: bool) {
        let n = self.item_count();
        if n == 0 {
            let by = (self.geom.view.height() - WHEEL_LINE).max(WHEEL_LINE);
            self.set_scroll(self.scroll_now() + if down { by } else { -by });
            return;
        }
        let stops = self.stops();
        let held = self
            .geom
            .whole
            .iter()
            .filter(|p| matches!(stops.get(**p), Some(Stop::Item(_))))
            .count()
            .max(1);
        self.focus = match self.focus {
            Stop::Item(i) if down => Stop::Item((i + held).min(n - 1)),
            Stop::Item(i) => Stop::Item(i.saturating_sub(held)),
            _ if down => Stop::Item((held - 1).min(n - 1)),
            _ => Stop::Item(0),
        };
    }

    fn dialog_key(&mut self, key: &winit::keyboard::Key, shift: bool) -> Option<Step> {
        use winit::keyboard::{Key, NamedKey};
        let d = self.dialog.as_mut()?;
        let Key::Named(k) = key else {
            // Typing reaches nothing under a dialog (and Ctrl+Z presses no toast there, SQ7).
            return Some(Step::None);
        };
        match k {
            NamedKey::Escape => {
                self.dialog = None;
                Some(Step::None)
            }
            NamedKey::Tab => {
                let stops = d.stops();
                d.focus = tab(&stops, d.focus, shift, |s| match s {
                    DStop::Source(_) => Some(0),
                    DStop::Thread(_) => Some(1),
                    _ => None,
                });
                Some(Step::None)
            }
            NamedKey::ArrowDown | NamedKey::ArrowUp => {
                let down = *k == NamedKey::ArrowDown;
                let next = |i: usize, n: usize| if down { (i + 1) % n } else { (i + n - 1) % n };
                d.focus = match d.focus {
                    DStop::Source(i) => DStop::Source(next(i, d.sources.len())),
                    DStop::Thread(i) => DStop::Thread(next(i, d.threads.len())),
                    other => other,
                };
                Some(Step::None)
            }
            NamedKey::Space | NamedKey::Enter => {
                let f = d.focus;
                Some(self.dialog_press(f))
            }
            _ => Some(Step::None),
        }
    }

    /// A key the inbox takes, if it takes it (Escape closes the window, as for any window, unless a
    /// dialog is open). After a move of the focus, the next frame brings the focused line into
    /// view; a key that acts on the focused line acts only on one drawn whole (CM27).
    pub(crate) fn key(&mut self, key: &winit::keyboard::Key, shift: bool) -> Option<Step> {
        use winit::keyboard::{Key, NamedKey};
        let before = (self.focused_place(), self.dialog.is_some());
        if matches!(key, Key::Named(NamedKey::Enter | NamedKey::Space)) && !self.focused_whole() {
            return Some(Step::None);
        }
        let step = match key {
            Key::Named(k @ (NamedKey::PageDown | NamedKey::PageUp)) if self.dialog.is_none() => {
                self.page(*k == NamedKey::PageDown);
                Some(Step::None)
            }
            Key::Named(k @ (NamedKey::ArrowDown | NamedKey::ArrowUp)) if self.dialog.is_none() && matches!(self.level, Level::Message(..)) => {
                let by = if *k == NamedKey::ArrowDown { ARROW_STEP } else { -ARROW_STEP };
                self.set_scroll(self.scroll_now() + by);
                Some(Step::None)
            }
            _ => self.key_inner(key, shift),
        };
        if (self.focused_place(), self.dialog.is_some()) != before {
            self.keep_focus = true;
        }
        step
    }

    fn key_inner(&mut self, key: &winit::keyboard::Key, shift: bool) -> Option<Step> {
        use winit::keyboard::{Key, NamedKey};
        if self.dialog.is_some() {
            return self.dialog_key(key, shift);
        }
        let Key::Named(k) = key else { return None };
        match k {
            NamedKey::ArrowDown | NamedKey::ArrowUp => {
                let down = *k == NamedKey::ArrowDown;
                match self.focus {
                    Stop::Item(i) => {
                        let n = self.item_count();
                        let j = if down { (i + 1).min(n.saturating_sub(1)) } else { i.saturating_sub(1) };
                        self.focus = Stop::Item(j);
                    }
                    Stop::Nature(i) => {
                        let n = NATURES.len();
                        self.focus = Stop::Nature(if down { (i + 1) % n } else { (i + n - 1) % n });
                    }
                    _ if self.item_count() > 0 => self.focus = Stop::Item(0),
                    _ => {}
                }
                Some(Step::None)
            }
            NamedKey::Tab => {
                let stops = self.stops();
                self.focus = tab(&stops, self.focus, shift, |s| match s {
                    Stop::Item(_) => Some(0),
                    Stop::Nature(_) => Some(1),
                    _ => None,
                });
                Some(Step::None)
            }
            NamedKey::Space => match self.focus {
                Stop::Nature(_) | Stop::Item(_) => Some(self.press(self.focus)),
                _ => Some(Step::None),
            },
            NamedKey::Enter => Some(self.press(self.focus)),
            NamedKey::Backspace => Some(self.up().map(Step::Go).unwrap_or(Step::None)),
            _ => None,
        }
    }

    /// A screen reader's action on one of its nodes (its id without the namespace); a focus it
    /// moves is brought into view (CM27).
    pub(crate) fn action(&mut self, local: u64, action: Action) -> Step {
        let before = self.focused_place();
        let step = self.action_inner(local, action);
        if self.focused_place() != before {
            self.keep_focus = true;
        }
        step
    }

    fn action_inner(&mut self, local: u64, action: Action) -> Step {
        if let Some(d) = &self.dialog {
            let Some(s) = d.stops().into_iter().find(|s| dstop_id(*s) == local) else { return Step::None };
            return match action {
                Action::Focus => {
                    if let Some(d) = self.dialog.as_mut() {
                        d.focus = s;
                    }
                    Step::None
                }
                Action::Click => self.dialog_press(s),
                _ => Step::None,
            };
        }
        let Some(s) = self.stops().into_iter().find(|s| stop_id(*s) == local) else { return Step::None };
        match action {
            Action::Focus => {
                self.focus = s;
                Step::None
            }
            Action::Click => self.press(s),
            _ => Step::None,
        }
    }

    /// A click at `p`, in the rectangles drawn last.
    pub(crate) fn click(&mut self, p: Point) -> Step {
        let Some((_, place)) = self.hits.iter().find(|(r, _)| r.contains(p)).cloned() else { return Step::None };
        if let Some(d) = &self.dialog {
            let Some(s) = d.stops().get(place).copied() else { return Step::None };
            return self.dialog_press(s);
        }
        let Some(s) = self.stops().get(place).copied() else { return Step::None };
        self.press(s)
    }

    fn dialog_tree(&self, d: &Dialog) -> TreeUpdate {
        let mut nodes: Vec<(NodeId, Node)> = Vec::new();
        let mut kids: Vec<NodeId> = Vec::new();
        if !d.sources.is_empty() {
            let mut radios = Vec::new();
            for (i, s) in d.sources.iter().enumerate() {
                let mut r = radio(s, d.source == i);
                // An attachment with no text Sovereign can show: unavailable, said by the tree's
                // state as well as its name; the keyboard still reaches it, to read why (CM28).
                if !d.choosable.get(i).copied().unwrap_or(true) {
                    r.set_disabled();
                    r.remove_action(Action::Click);
                }
                nodes.push((id(ID_SOURCE + i as u64), r));
                radios.push(id(ID_SOURCE + i as u64));
            }
            let mut g = Node::new(Role::RadioGroup);
            g.set_label(SOURCE_GROUP);
            g.set_children(radios);
            nodes.push((id(ID_SOURCE_GROUP), g));
            kids.push(id(ID_SOURCE_GROUP));
        }
        let mut items = Vec::new();
        for (i, (_, name)) in d.threads.iter().enumerate() {
            let mut n = Node::new(Role::ListItem);
            n.set_label(name.as_str());
            n.set_selected(d.chosen == Some(i));
            n.add_action(Action::Click);
            n.add_action(Action::Focus);
            nodes.push((id(ID_THREAD + i as u64), n));
            items.push(id(ID_THREAD + i as u64));
        }
        let mut list = Node::new(Role::List);
        list.set_label(THREADS);
        list.set_children(items);
        nodes.push((id(ID_THREAD_LIST), list));
        kids.push(id(ID_THREAD_LIST));
        nodes.push((id(ID_DIALOG_KEYS), label(DIALOG_KEYS)));
        kids.push(id(ID_DIALOG_KEYS));
        nodes.push((id(ID_CANCEL), button(CANCEL)));
        kids.push(id(ID_CANCEL));
        nodes.push((id(ID_CONFIRM), button(d.confirm_label())));
        kids.push(id(ID_CONFIRM));
        let mut dialog = Node::new(Role::Dialog);
        dialog.set_label(d.name());
        dialog.set_modal();
        dialog.set_children(kids);
        nodes.push((id(ID_DIALOG), dialog));
        let mut root = Node::new(Role::Pane);
        root.set_label(INBOX);
        root.set_children(vec![id(ID_DIALOG)]);
        nodes.insert(0, (id(ID_ROOT), root));
        TreeUpdate { nodes, tree: Some(Tree::new(id(ID_ROOT))), tree_id: TreeId::ROOT, focus: id(dstop_id(d.focus)) }
    }

    /// The window's tree (the shell inlines it under [`MAIL_INBOX_NS`]): named « Inbox », « Fetch
    /// mail » first, a contact's controls, its list items, or the message opened as labels, its
    /// buttons and links; an open dialog alone.
    pub(crate) fn accessibility_tree(&self) -> TreeUpdate {
        if let Some(d) = &self.dialog {
            return self.dialog_tree(d);
        }
        let mut nodes: Vec<(NodeId, Node)> = Vec::new();
        let mut kids: Vec<NodeId> = Vec::new();
        let mut push = |nodes: &mut Vec<(NodeId, Node)>, n: u64, node: Node| {
            nodes.push((id(n), node));
            kids.push(id(n));
        };
        push(&mut nodes, ID_FETCH, button(FETCH_MAIL));
        if self.level != Level::List {
            push(&mut nodes, ID_BACK, button(BACK));
        }
        let item = |name: &str, extra: &str, opens: bool| {
            let mut n = Node::new(Role::ListItem);
            n.set_label(name);
            if !extra.is_empty() {
                n.set_description(extra);
            }
            if opens {
                n.add_action(Action::Click);
            }
            n.add_action(Action::Focus);
            n
        };
        match &self.level {
            Level::List => {
                for (i, e) in self.entries.iter().enumerate() {
                    push(&mut nodes, ID_ITEMS + i as u64, item(&e.name, "", true));
                }
            }
            Level::Lines(key) => {
                if let (EntryKey::Contact(_), Some(c)) = (key, &self.contact) {
                    push(&mut nodes, ID_FAV, button(if c.favourite { REMOVE_FAVOURITE } else { ADD_FAVOURITE }));
                    let mut radios = Vec::new();
                    for (i, n) in NATURES.iter().enumerate() {
                        nodes.push((id(ID_NATURE + i as u64), radio(n, c.nature == Some(i))));
                        radios.push(id(ID_NATURE + i as u64));
                    }
                    let mut g = Node::new(Role::RadioGroup);
                    g.set_label(NATURE_GROUP);
                    g.set_children(radios);
                    push(&mut nodes, ID_NATURE_GROUP, g);
                    match &c.rule {
                        Some(thread) => {
                            push(&mut nodes, ID_RULE_TEXT, label(&format!("{}'s mail is filed in {thread}.", c.name)));
                            push(&mut nodes, ID_RULE, button(STOP_FILING));
                        }
                        None => push(&mut nodes, ID_RULE, button(FILE_CONTACT)),
                    }
                }
                // A message too large's line takes the focus and opens nothing (CM27).
                let opens = *key != EntryKey::TooLarge;
                for (i, l) in self.lines.iter().enumerate() {
                    push(&mut nodes, ID_ITEMS + i as u64, item(&l.name, &l.extra, opens));
                }
                if !self.hidden.is_empty() {
                    push(&mut nodes, ID_HIDDEN_HEAD, label(&format!("Hidden messages ({})", self.hidden.len())));
                    for (i, (_, line)) in self.hidden.iter().enumerate() {
                        push(&mut nodes, ID_HIDDEN + i as u64, label(line));
                        push(&mut nodes, ID_BRING + i as u64, button(BRING_BACK));
                    }
                }
            }
            Level::Message(..) => {
                if let Some(o) = &self.opened {
                    for (i, p) in o.parts.iter().enumerate() {
                        push(&mut nodes, ID_PARTS + i as u64, label(p));
                    }
                    push(&mut nodes, ID_HIDE, button(HIDE));
                    push(&mut nodes, ID_MAKE, button(MAKE));
                    push(&mut nodes, ID_FILE_ONE, button(FILE_INTO));
                    if let Some(t) = &o.filed {
                        push(&mut nodes, ID_FILED_TEXT, label(&format!("In {t}")));
                        if o.filed_by_her {
                            push(&mut nodes, ID_UNDO_FILING, button(UNDO_FILING));
                        }
                    }
                    push(&mut nodes, ID_BODY, label(&o.body));
                    for (i, a) in o.attachments.iter().enumerate() {
                        push(&mut nodes, ID_ATTACH + i as u64, label(a));
                    }
                    for (i, (text, address)) in o.links.iter().enumerate() {
                        let mut l = Node::new(Role::Link);
                        l.set_label(format!("{text} \u{2014} {}", crate::app::mail_host::marked(address)));
                        l.add_action(Action::Click);
                        l.add_action(Action::Focus);
                        push(&mut nodes, ID_LINKS + i as u64, l);
                    }
                    for (i, c) in o.conversation.iter().enumerate() {
                        push(&mut nodes, ID_CONV + i as u64, label(c));
                    }
                }
            }
        }
        push(&mut nodes, ID_KEYS, label(KEYS));
        let mut root = Node::new(Role::Pane);
        root.set_label(INBOX);
        root.set_children(kids);
        nodes.insert(0, (id(ID_ROOT), root));
        TreeUpdate { nodes, tree: Some(Tree::new(id(ID_ROOT))), tree_id: TreeId::ROOT, focus: id(stop_id(self.focus)) }
    }

    /// The texts the window draws, in order, each with its stop's place for the pointer when it is
    /// a control; `paint_mail_inbox` lays them out and gives back their rectangles. An open dialog is
    /// drawn alone.
    pub(crate) fn drawn(&self) -> Vec<(String, Option<usize>)> {
        if let Some(d) = &self.dialog {
            let stops = d.stops();
            let at = |s: DStop| stops.iter().position(|x| *x == s);
            let mut v: Vec<(String, Option<usize>)> = vec![(d.name(), None)];
            if !d.sources.is_empty() {
                v.push((SOURCE_GROUP.into(), None));
                v.extend(d.sources.iter().enumerate().map(|(i, s)| (format!("{}{s}", mark(d.source == i)), at(DStop::Source(i)))));
            }
            v.push((THREADS.into(), None));
            v.extend(d.threads.iter().enumerate().map(|(i, (_, n))| (format!("{}{n}", mark(d.chosen == Some(i))), at(DStop::Thread(i)))));
            v.push((DIALOG_KEYS.into(), None));
            v.push((CANCEL.into(), at(DStop::Cancel)));
            v.push((d.confirm_label().into(), at(DStop::Confirm)));
            return v;
        }
        let stops = self.stops();
        let at = |s: Stop| stops.iter().position(|x| *x == s);
        let mut v: Vec<(String, Option<usize>)> = vec![(INBOX.into(), None), (FETCH_MAIL.into(), at(Stop::Fetch))];
        if self.level != Level::List {
            v.push((BACK.into(), at(Stop::Back)));
        }
        match &self.level {
            Level::List => v.extend(self.entries.iter().enumerate().map(|(i, e)| (e.name.clone(), at(Stop::Item(i))))),
            Level::Lines(_) => {
                if let Some(c) = &self.contact {
                    v.push(((if c.favourite { REMOVE_FAVOURITE } else { ADD_FAVOURITE }).into(), at(Stop::Favourite)));
                    v.push((NATURE_GROUP.into(), None));
                    for (i, n) in NATURES.iter().enumerate() {
                        v.push((format!("{}{n}", mark(c.nature == Some(i))), at(Stop::Nature(i))));
                    }
                    match &c.rule {
                        Some(t) => {
                            v.push((format!("{}'s mail is filed in {t}.", c.name), None));
                            v.push((STOP_FILING.into(), at(Stop::Rule)));
                        }
                        None => v.push((FILE_CONTACT.into(), at(Stop::Rule))),
                    }
                }
                v.extend(self.lines.iter().enumerate().map(|(i, l)| {
                    let t = if l.extra.is_empty() { l.name.clone() } else { format!("{} \u{b7} {}", l.name, l.extra) };
                    (t, at(Stop::Item(i)))
                }));
                if !self.hidden.is_empty() {
                    v.push((format!("Hidden messages ({})", self.hidden.len()), None));
                    for (i, (_, line)) in self.hidden.iter().enumerate() {
                        v.push((line.clone(), None));
                        v.push((BRING_BACK.into(), at(Stop::BringBack(i))));
                    }
                }
            }
            Level::Message(..) => {
                if let Some(o) = &self.opened {
                    v.extend(o.parts.iter().map(|p| (p.clone(), None)));
                    v.push((HIDE.into(), at(Stop::Hide)));
                    v.push((MAKE.into(), at(Stop::Make)));
                    v.push((FILE_INTO.into(), at(Stop::FileOne)));
                    if let Some(t) = &o.filed {
                        v.push((format!("In {t}"), None));
                        if o.filed_by_her {
                            v.push((UNDO_FILING.into(), at(Stop::UndoFiling)));
                        }
                    }
                    // Each line of the text its own, so that the view scrolls by lines and draws
                    // only those it shows (CM27); a line over 1,000 characters is several, for the
                    // drawing only.
                    v.extend(o.body.lines().flat_map(drawn_pieces).map(|p| (p, None)));
                    v.extend(o.attachments.iter().flat_map(|a| drawn_pieces(a)).map(|p| (p, None)));
                    for (i, (t, a)) in o.links.iter().enumerate() {
                        let line = format!("{t} \u{2014} {}", crate::app::mail_host::marked(a));
                        // The link's stop is on its first piece.
                        for (k, p) in drawn_pieces(&line).into_iter().enumerate() {
                            v.push((p, if k == 0 { at(Stop::Link(i)) } else { None }));
                        }
                    }
                    v.extend(o.conversation.iter().map(|c| (c.clone(), None)));
                }
            }
        }
        v.push((KEYS.into(), None));
        v
    }

    /// The place of the stop that has the focus, among the drawn controls' places.
    pub(crate) fn focused_place(&self) -> Option<usize> {
        if let Some(d) = &self.dialog {
            return d.stops().iter().position(|s| *s == d.focus);
        }
        self.stops().iter().position(|s| *s == self.focus)
    }

    /// The rectangles `paint_mail_inbox` drew the controls in, by their stop's place.
    pub(crate) fn set_hits(&mut self, hits: Vec<(Rect, usize)>) {
        self.hits = hits;
    }
}
