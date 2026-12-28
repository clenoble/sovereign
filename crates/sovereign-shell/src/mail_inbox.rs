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
const SAVE_DRAFT_DIALOG: &str = "Save the draft as a document";
const SAVE_THE_DRAFT: &str = "Save the draft";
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
    /// C-SEND SN4: « Save the draft », the thread of the document it makes.
    Draft,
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
            DialogKind::Draft => SAVE_DRAFT_DIALOG.into(),
        }
    }

    fn confirm_label(&self) -> &'static str {
        match self.kind {
            DialogKind::Make if self.chosen.is_none() => CHOOSE_A_THREAD,
            DialogKind::Make => MAKE_THE_DOCUMENT,
            DialogKind::Draft => SAVE_THE_DRAFT,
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
    /// C-SEND SN4: « Reply » on an opened message, « Write » at every level, after the others.
    Reply,
    Write,
    /// CM29: beside the sentence of a file of mail that does not open.
    SetAside,
    NotNow,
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
    /// C-SEND SN4: the compose window opened empty.
    Write,
    /// C-SEND SN4, SN7: the compose window opened as « Reply » fills it for this message.
    Reply(Vec<u8>),
    /// C-SEND: « Send » or Ctrl+Enter; the shell reads the message and asks SN6's question or sends.
    ComposeSend,
    /// C-SEND SN6: « Send » in the question: the message leaves.
    ComposeSendConfirmed,
    /// C-SEND SN4: the compose window closed, nothing kept; with `window`, the inbox's window too.
    ComposeClosed { window: bool },
    /// C-SEND SN4: « Save the draft »: the thread chooser, then a document.
    ComposeSaveDraft,
    /// CM29: « Set it aside and start again »: the shell asks first.
    SetAside,
    /// CM29: « Not now »: nothing changes, and the inbox closes.
    NotNow,
}

/// CM31: how long the dots of a fetch move, from the press; the word stays until the fetch ends.
const DOTS_MOVE_FOR: std::time::Duration = std::time::Duration::from_secs(5);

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
    /// The texts laid out, kept from one frame to the next while they stay near the view: by the
    /// text's hash, its length, the width and the size, so that two lines of the same text share
    /// one layout and no frame copies a line's text to keep it (CM27, « nor laid out »).
    pub(crate) shaped: std::collections::HashMap<LayoutKey, SharedLayout>,
    /// What scrolls under what is held at the top: each row's height, true once laid out, else
    /// estimated, and where the view stands among them (CM27).
    pub(crate) rows: RowTable,
    /// How many layouts the last frame that drew this inbox made.
    pub(crate) laid_out: usize,
    /// An opened message's body cut into the lines it is drawn as, by their place in the body, so
    /// that no frame copies them: the body's address and length, and the pieces.
    pub(crate) body_pieces: Option<BodyPieces>,
    /// C-SEND: the compose window, on top of the inbox while it is open.
    pub(crate) compose: Option<crate::mail_compose::Compose>,
    /// C-SEND SN1: sending is switched on, so « Write » and « Reply » are offered.
    pub(crate) sending: bool,
    /// C-TREE: where the last frame drew an opened message's body, for its pieces' places.
    pub(crate) body_geom: Option<BodyGeom>,
    /// C-TREE TR5: what of the body's pieces a screen reader holds already, so that a frame sends a
    /// piece only when it enters, changes or moves.
    pub(crate) a11y_sent: std::cell::RefCell<SentBody>,
    /// C-TREE TR5: whether the tree being built carries the body's pieces.
    body_in_tree: std::cell::Cell<bool>,
    /// CM29: mail did not open: the sentence that says so, shown in place of the list.
    pub(crate) unopened: Option<String>,
    /// CM31: a fetch under way, since when; the shell sets it each frame.
    pub(crate) fetching: Option<std::time::Instant>,
    /// CM31: the system asks for less motion: the dots are drawn still.
    pub(crate) less_motion: bool,
    /// CM31: the three dots as the last frame drew them, `None` when it drew no sign of a fetch.
    pub(crate) fetch_dots: Option<[f32; 3]>,
}

/// Where the last frame drew an opened message's body (C-TREE TR4): the row of its first line in the
/// table of rows, its left edge and width, the view, the space above the first row, and the scroll.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BodyGeom {
    pub(crate) first_row: usize,
    pub(crate) x: f64,
    pub(crate) width: f64,
    pub(crate) view: Rect,
    pub(crate) top: f64,
    pub(crate) scroll: f64,
}

/// The body's pieces counted for one body: its key, each piece's line, the characters before each
/// piece (and after the last), and the body's lines.
type Counted = ((usize, usize), Vec<u32>, Vec<usize>, usize);

/// What a screen reader holds of an opened message's body (C-TREE TR5): the body it is (its address
/// and length), each piece held with the place it was sent with, and the body's lines (each piece's
/// line, its characters) counted once.
#[derive(Default)]
pub(crate) struct SentBody {
    key: (usize, usize),
    held: std::collections::HashMap<usize, (u64, u64)>,
    counted: Option<Counted>,
}

impl SentBody {
    /// A screen reader starts, or the opened message changes: nothing of a body is held or counted.
    pub(crate) fn forget(&mut self) {
        self.held.clear();
        self.key = (0, 0);
        self.counted = None;
    }
}

/// TR7's words.
const LONG_TEXT: &str = "Long text: the part near the view is here, ";
const LONG_TEXT_END: &str = ". Page Down and Page Up bring the rest.";
const MORE_FOLLOWS: &str = "More text follows: Page Down.";
const MORE_BEFORE: &str = "More text comes before: Page Up.";
const BODY_TEXT: &str = "Message text";

/// A layout's key: the text's hash and length, the width and the size it was laid out at.
pub(crate) type LayoutKey = (u64, usize, u32, u32);

/// A layout shared by the lines of the same text, never copied.
pub(crate) type SharedLayout = std::rc::Rc<parley::Layout<crate::text::Brush>>;

/// An opened body's address and length, and its lines' places in it.
pub(crate) type BodyPieces = (usize, usize, Vec<(usize, usize)>);

/// Texts as the window draws them, each with its stop's place when it is a control.
pub(crate) type Drawn = Vec<(String, Option<usize>)>;

/// The rows that scroll, as the last frame left them (CM27, « nor laid out »).
#[derive(Default)]
pub(crate) struct RowTable {
    /// What the rows were made from (their texts, places, the width and the size): another sign
    /// makes the table again.
    pub(crate) sign: u64,
    /// Each row's height and the gap under it, true once laid out, estimated before.
    pub(crate) heights: Vec<f64>,
    /// The same as prefix sums, so that a row's top and the row at a height are found without
    /// walking every row.
    pub(crate) sums: Fenwick,
    /// The view held to a row and how far into it its top stands, and the scroll that gave.
    pub(crate) anchor: Option<(usize, f64)>,
    pub(crate) anchor_px: f64,
}

/// Prefix sums of row heights that change one at a time.
#[derive(Default)]
pub(crate) struct Fenwick {
    tree: Vec<f64>,
}

impl Fenwick {
    pub(crate) fn from(values: &[f64]) -> Fenwick {
        let mut tree = vec![0.0; values.len() + 1];
        // Each row's value, then each node's sum handed to its parent: the children come first.
        for (i, v) in values.iter().enumerate() {
            let j = i + 1;
            tree[j] += v;
            let up = j + (j & j.wrapping_neg());
            if up < tree.len() {
                let t = tree[j];
                tree[up] += t;
            }
        }
        Fenwick { tree }
    }

    pub(crate) fn len(&self) -> usize {
        self.tree.len().saturating_sub(1)
    }

    /// Adds `d` to row `i`'s height.
    pub(crate) fn add(&mut self, i: usize, d: f64) {
        let mut j = i + 1;
        while j < self.tree.len() {
            self.tree[j] += d;
            j += j & j.wrapping_neg();
        }
    }

    /// The heights of the rows before `i`.
    pub(crate) fn prefix(&self, i: usize) -> f64 {
        let mut j = i.min(self.len());
        let mut s = 0.0;
        while j > 0 {
            s += self.tree[j];
            j -= j & j.wrapping_neg();
        }
        s
    }

    /// The row a height `y` (from the first row's top) falls in, and how far into it.
    pub(crate) fn find(&self, y: f64) -> (usize, f64) {
        let n = self.len();
        if n == 0 {
            return (0, 0.0);
        }
        let mut pos = 0usize;
        let mut rest = y.max(0.0);
        let mut step = n.next_power_of_two();
        while step > 0 {
            let next = pos + step;
            if next <= n && self.tree[next] <= rest {
                pos = next;
                rest -= self.tree[next];
            }
            step >>= 1;
        }
        if pos >= n {
            (n - 1, rest + self.value(n - 1))
        } else {
            (pos, rest)
        }
    }

    fn value(&self, i: usize) -> f64 {
        self.prefix(i + 1) - self.prefix(i)
    }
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
const ID_REPLY: u64 = 25;
const ID_WRITE: u64 = 26;
const ID_UNOPENED: u64 = 27;
const ID_SET_ASIDE: u64 = 28;
const ID_NOT_NOW: u64 = 29;
const ID_HIDDEN_HEAD: u64 = 30;
const ID_DIALOG: u64 = 40;
const ID_SOURCE_GROUP: u64 = 41;
const ID_THREAD_LIST: u64 = 42;
const ID_DIALOG_KEYS: u64 = 43;
const ID_CANCEL: u64 = 44;
const ID_CONFIRM: u64 = 45;
const ID_ITEMS: u64 = 1000;
/// C-TREE: the body's text node, its sentence and edge lines, and its pieces from `ID_PIECES` on.
const ID_BODY_TEXT: u64 = 3990;
const ID_BODY_SAYS: u64 = 3991;
const ID_BODY_BEFORE: u64 = 3992;
const ID_BODY_AFTER: u64 = 3993;
const ID_PIECES: u64 = 1 << 24;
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
        Stop::Reply => ID_REPLY,
        Stop::Write => ID_WRITE,
        Stop::SetAside => ID_SET_ASIDE,
        Stop::NotNow => ID_NOT_NOW,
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

/// The lines of a body as `drawn_pieces` cuts them, by their place in the body, so that the
/// drawing reads them where they are (CM27, « nor laid out »). Lines as `str::lines` gives them.
pub(crate) fn piece_ranges(body: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let bytes = body.as_bytes();
    while start < body.len() {
        let end = bytes[start..].iter().position(|b| *b == b'\n').map_or(body.len(), |p| start + p);
        let next = if end < body.len() { end + 1 } else { end };
        let line_end = if end > start && bytes[end - 1] == b'\r' { end - 1 } else { end };
        pieces_of(body, start, line_end, &mut out);
        start = next;
    }
    out
}

/// One line's pieces, as `drawn_pieces` cuts them, by place.
fn pieces_of(body: &str, mut start: usize, end: usize, out: &mut Vec<(usize, usize)>) {
    let mut left = body[start..end].chars().count();
    while left > DRAWN_LINE {
        let rest = &body[start..end];
        let cut = rest.char_indices().nth(DRAWN_LINE).map(|(b, _)| b).unwrap_or(rest.len());
        let window = &rest[..cut];
        match window.char_indices().rev().find(|(_, c)| c.is_whitespace()) {
            Some((b, c)) if b > 0 => {
                left -= window[..b].chars().count() + 1;
                out.push((start, start + b));
                start += b + c.len_utf8();
            }
            _ => {
                left -= DRAWN_LINE;
                out.push((start, start + cut));
                start += cut;
            }
        }
    }
    out.push((start, end));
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
            rows: RowTable::default(),
            laid_out: 0,
            body_pieces: None,
            compose: None,
            sending: false,
            body_geom: None,
            a11y_sent: std::cell::RefCell::new(SentBody::default()),
            body_in_tree: std::cell::Cell::new(false),
            unopened: None,
            fetching: None,
            less_motion: false,
            fetch_dots: None,
        }
    }

    /// CM31: the three dots as the last frame drew them (each one's opacity, from the word outward);
    /// `None` when it drew no sign of a fetch.
    pub(crate) fn fetch_dots_drawn(&self) -> Option<[f32; 3]> {
        self.fetch_dots
    }

    /// CM31: the dots of a fetch under way since `since`: one after the other, each for half a second,
    /// for the first five seconds (WCAG 2.2.2; decided by the project owner, 2026-12-11); then, and
    /// whenever the system asks for less motion, all three drawn still, the word staying.
    pub(crate) fn dots_now(&self) -> Option<[f32; 3]> {
        let since = self.fetching?;
        if self.less_motion || since.elapsed() >= DOTS_MOVE_FOR {
            return Some([1.0; 3]);
        }
        let mut dots = [0.3_f32; 3];
        dots[((since.elapsed().as_millis() / 500) % 3) as usize] = 1.0;
        Some(dots)
    }

    /// CM29: the inbox while mail did not open: the sentence in place of its list, with « Set it aside
    /// and start again » and « Not now », the focus on the first.
    pub(crate) fn unopened(sentence: String) -> MailInbox {
        let mut m = MailInbox::new(Vec::new(), 0);
        m.unopened = Some(sentence);
        m.focus = Stop::SetAside;
        m
    }

    /// The level filled anew by the host.
    pub(crate) fn fill(&mut self, level: Level, filled: Filled, generation: u64) {
        let moved = level != self.level;
        // What a screen reader was sent of the body, and its count, belong to that body: another message,
        // or another text, forgets them, even when its body lands where the old one was, with its length
        // (C-TREE TR4, TR5). A refresh of the same message keeps them.
        let same_body = !moved && self.opened.as_ref().map(|o| &o.body) == filled.opened.as_ref().map(|o| &o.body);
        if !same_body {
            self.a11y_sent.get_mut().forget();
        }
        self.level = level;
        self.entries = filled.entries;
        self.lines = filled.lines;
        self.opened = filled.opened;
        self.contact = filled.contact;
        self.hidden = filled.hidden;
        self.generation = generation;
        // What was laid out from the contents before is not read again: the body's cut lines are
        // dropped, and the rows' table is made again at the next frame. A new body may land where
        // the old one was, with its length; nothing is found by its address (CM27).
        self.body_pieces = None;
        self.rows.sign = 0;
        self.rows.heights.clear();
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

    /// One of its dialogs is open, or the compose window: the inbox under it is not filled again.
    pub(crate) fn dialog_open(&self) -> bool {
        self.dialog.is_some() || self.compose.is_some()
    }

    fn item_count(&self) -> usize {
        match self.level {
            Level::List => self.entries.len(),
            Level::Lines(_) => self.lines.len(),
            Level::Message(..) => 0,
        }
    }

    fn stops(&self) -> Vec<Stop> {
        if self.unopened.is_some() {
            return vec![Stop::SetAside, Stop::NotNow];
        }
        let mut v = vec![Stop::Fetch];
        if self.level != Level::List {
            v.push(Stop::Back);
        }
        if matches!(self.level, Level::Lines(EntryKey::Contact(_))) && self.contact.is_some() {
            v.push(Stop::Favourite);
            v.extend((0..NATURES.len()).map(Stop::Nature));
            v.push(Stop::Rule);
        }
        // C-SEND SN4: « Write » after the buttons already there; before a list's items, so that Tab
        // from an item meets it after them, as it meets every button before the items.
        if self.sending && self.item_count() > 0 {
            v.push(Stop::Write);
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
        // C-SEND SN4: after the buttons already there, while sending is on (SN1).
        if self.sending && self.item_count() == 0 {
            if matches!(self.level, Level::Message(..)) && self.opened.is_some() {
                v.push(Stop::Reply);
            }
            v.push(Stop::Write);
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
            Stop::Reply => self.opened_id().map(Step::Reply).unwrap_or(Step::None),
            Stop::Write => Step::Write,
            Stop::SetAside => Step::SetAside,
            Stop::NotNow => Step::NotNow,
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
                Stop::Nature(_) | Stop::Item(_) | Stop::Write | Stop::Reply | Stop::SetAside | Stop::NotNow => Some(self.press(self.focus)),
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
        if let Some(c) = &mut self.compose {
            return c.action(local, action);
        }
        if action == Action::ScrollIntoView && local >= ID_PIECES {
            self.scroll_piece_into_view((local - ID_PIECES) as usize);
            return Step::None;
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
        if let Some(c) = &mut self.compose {
            return c.click(place);
        }
        let Some(s) = self.stops().get(place).copied() else { return Step::None };
        self.press(s)
    }

    /// A key while the compose window is open, with what it types and whether Ctrl is held: the
    /// window takes every key (`None` when it is not open, or a dialog of the inbox is on it).
    pub(crate) fn compose_key(&mut self, key: &winit::keyboard::Key, text: Option<&str>, shift: bool, ctrl: bool) -> Option<Step> {
        if self.dialog.is_some() {
            return None;
        }
        let c = self.compose.as_mut()?;
        Some(c.key(key, text, shift, ctrl))
    }

    /// Counts the body's pieces once per body: each piece's line, the characters before each, and the
    /// body's count of lines.
    fn count_pieces(&self, body: &str, ranges: &[(usize, usize)]) {
        let key = (body.as_ptr() as usize, body.len());
        let mut sent = self.a11y_sent.borrow_mut();
        if matches!(&sent.counted, Some((k, lines, _, _)) if *k == key && lines.len() == ranges.len()) {
            return;
        }
        let mut lines = Vec::with_capacity(ranges.len());
        let mut before = Vec::with_capacity(ranges.len() + 1);
        before.push(0usize);
        let (mut line, mut at) = (1u32, 0usize);
        for &(a, b) in ranges {
            line += body[at..a].matches('\n').count() as u32;
            at = a;
            lines.push(line);
            before.push(before.last().copied().unwrap_or(0) + body[a..b].chars().count());
        }
        let all = body.lines().count().max(1);
        sent.counted = Some((key, lines, before, all));
    }

    /// The pieces held, `[a, b)`: every one under the limit; past it, those in view and near them,
    /// the view's in the middle, up to the limit's characters (C-TREE TR6).
    fn held(&self, before: &[usize], np: usize) -> (usize, usize) {
        let total = before.last().copied().unwrap_or(0);
        let limit = sovereign_editor::TREE_TEXT_LIMIT;
        if np == 0 || total <= limit {
            return (0, np);
        }
        let (va, vb) = match self.body_geom {
            Some(g) if self.rows.heights.len() >= g.first_row + np => {
                let row = |y: f64| self.rows.sums.find(y).0;
                let top = row(g.scroll - g.top).saturating_sub(g.first_row).min(np - 1);
                let bottom = row(g.scroll + g.view.height() - g.top).saturating_sub(g.first_row).min(np - 1);
                (top, bottom.max(top) + 1)
            }
            _ => (0, 1),
        };
        let chars = |a: usize, b: usize| before[b] - before[a];
        if chars(va, vb) >= limit {
            let b = (va + 1..=vb).take_while(|b| chars(va, *b) <= limit).last().unwrap_or(va + 1);
            return (va, b);
        }
        let half = (limit - chars(va, vb)) / 2;
        // Before the view as far back as half the room holds; after it up to the limit; then what
        // the end did not take, back before the view.
        let mut a = va;
        while a > 0 && chars(a - 1, va) <= half {
            a -= 1;
        }
        let mut b = vb;
        while b < np && chars(a, b + 1) <= limit {
            b += 1;
        }
        while a > 0 && chars(a - 1, b) <= limit {
            a -= 1;
        }
        (a, b)
    }

    /// The body's nodes: its text node (placed where the body is drawn, moved by the scroll as a whole),
    /// TR7's sentence and edge lines when it is held in part, and its pieces held, each placed in the
    /// body's coordinates. With `incremental`, a piece the screen reader holds already, its text and
    /// place unchanged, is not sent again (TR5); one that moved is sent again, not counted as built.
    fn body_nodes(&self, body: &str, incremental: bool, built: &mut usize) -> (Vec<(NodeId, Node)>, NodeId) {
        // The lines as drawn, cut past 1,000 characters: the drawing's own cut, read in place.
        let owned;
        let ranges: &[(usize, usize)] = match &self.body_pieces {
            Some((p, l, v)) if (*p, *l) == (body.as_ptr() as usize, body.len()) => v,
            _ => {
                owned = piece_ranges(body);
                &owned
            }
        };
        self.count_pieces(body, ranges);
        let counts = self.a11y_sent.borrow();
        let (_, lines, before, all) = counts.counted.as_ref().expect("counted above");
        let np = ranges.len();
        let (a, b) = self.held(before, np);
        let partial = a > 0 || b < np;
        let geom = self.body_geom.filter(|g| self.rows.heights.len() >= g.first_row + np);
        let place = |k: usize| -> Option<accesskit::Rect> {
            let g = geom?;
            let base = self.rows.sums.prefix(g.first_row);
            let top = self.rows.sums.prefix(g.first_row + k) - base;
            let h = self.rows.heights[g.first_row + k];
            Some(accesskit::Rect::new(0.0, top, g.width, top + h))
        };
        let mut nodes = Vec::new();
        let mut kids = Vec::new();
        if partial {
            let (first, last, all) = (lines[a], lines[b - 1], *all);
            let mut says = Node::new(Role::Label);
            says.set_value(format!("{LONG_TEXT}lines {first} to {last} of {all}{LONG_TEXT_END}"));
            nodes.push((id(ID_BODY_SAYS), says));
            kids.push(id(ID_BODY_SAYS));
            if a > 0 {
                nodes.push((id(ID_BODY_BEFORE), label(MORE_BEFORE)));
                kids.push(id(ID_BODY_BEFORE));
            }
        }
        let key = (body.as_ptr() as usize, body.len());
        let fresh = counts.key != key;
        let mut still = std::collections::HashMap::with_capacity(b - a);
        for (k, &(pa, pb)) in ranges.iter().enumerate().take(b).skip(a) {
            let pid = id(ID_PIECES + k as u64);
            kids.push(pid);
            let at = place(k);
            let mark = at.map(|r| (r.y0.to_bits(), r.y1.to_bits())).unwrap_or((0, 0));
            let known = if fresh { None } else { counts.held.get(&k).copied() };
            // A piece held whose place changed (a height that settled) is sent again only in view or
            // near it; further off it keeps the place it was sent with until it comes near.
            let near = match (geom, at) {
                (Some(g), Some(r)) => {
                    let y = g.view.y0 + g.top + self.rows.sums.prefix(g.first_row) - g.scroll;
                    let h = g.view.height();
                    y + r.y1 >= g.view.y0 - h && y + r.y0 <= g.view.y1 + h
                }
                _ => true,
            };
            if incremental && known.is_some() && known != Some(mark) && !near {
                still.insert(k, known.unwrap_or(mark));
                continue;
            }
            still.insert(k, mark);
            if incremental && known == Some(mark) {
                continue;
            }
            if known.is_none() || !incremental {
                *built += 1;
            }
            let mut n = Node::new(Role::Label);
            n.set_value(&body[pa..pb]);
            if let Some(r) = at {
                n.set_bounds(r);
            }
            n.add_action(Action::ScrollIntoView);
            nodes.push((pid, n));
        }
        drop(counts);
        if incremental {
            let mut sent = self.a11y_sent.borrow_mut();
            sent.key = key;
            sent.held = still;
        }
        if partial && b < np {
            nodes.push((id(ID_BODY_AFTER), label(MORE_FOLLOWS)));
            kids.push(id(ID_BODY_AFTER));
        }
        let mut text = Node::new(Role::Document);
        text.set_label(BODY_TEXT);
        text.set_read_only();
        if let Some(g) = geom {
            let y = g.view.y0 + g.top + self.rows.sums.prefix(g.first_row) - g.scroll;
            text.set_transform(accesskit::Affine::translate((g.x, y)));
            let in_view = g.scroll - (g.top + self.rows.sums.prefix(g.first_row));
            text.set_bounds(accesskit::Rect::new(0.0, in_view, g.width, in_view + g.view.height()));
        }
        text.set_children(kids);
        nodes.push((id(ID_BODY_TEXT), text));
        (nodes, id(ID_BODY_TEXT))
    }

    /// C-TREE TR6: a screen reader's « scroll into view » on a piece held: the view brought to it.
    fn scroll_piece_into_view(&mut self, k: usize) {
        if let Some(g) = self.body_geom {
            if self.rows.heights.len() > g.first_row + k {
                let y = g.top + self.rows.sums.prefix(g.first_row + k);
                self.set_scroll(y);
                // The view follows the scroll from here, as after the wheel (CM27).
                self.rows.anchor = None;
                self.rows.anchor_px = self.scroll_now();
            }
        }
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
        self.accessibility_tree_with(false, &mut 0)
    }

    /// [`MailInbox::accessibility_tree`] for a screen reader that runs (C-TREE TR5): with
    /// `incremental`, an opened message's pieces that it holds already, unchanged and unmoved, are
    /// named in their text's children but not sent again; `built` counts the pieces built.
    pub(crate) fn accessibility_tree_with(&self, incremental: bool, built: &mut usize) -> TreeUpdate {
        self.body_in_tree.set(false);
        let tree = self.tree_of_the_level(incremental, built);
        // A tree without the body (a dialog or the compose window over it, another level) takes its
        // pieces out of the screen reader's; what was kept of them is forgotten, so that they are sent
        // again when the body comes back.
        if !self.body_in_tree.get() {
            self.a11y_sent.borrow_mut().forget();
        }
        tree
    }

    /// The tree of what the inbox shows, for [`MailInbox::accessibility_tree_with`].
    fn tree_of_the_level(&self, incremental: bool, built: &mut usize) -> TreeUpdate {
        if let Some(d) = &self.dialog {
            return self.dialog_tree(d);
        }
        if let Some(c) = &self.compose {
            let (mut nodes, window, focus) = c.tree();
            let mut root = Node::new(Role::Pane);
            root.set_label(INBOX);
            root.set_children(vec![window]);
            nodes.insert(0, (id(ID_ROOT), root));
            return TreeUpdate { nodes, tree: Some(Tree::new(id(ID_ROOT))), tree_id: TreeId::ROOT, focus };
        }
        let mut nodes: Vec<(NodeId, Node)> = Vec::new();
        let mut kids: Vec<NodeId> = Vec::new();
        let mut push = |nodes: &mut Vec<(NodeId, Node)>, n: u64, node: Node| {
            nodes.push((id(n), node));
            kids.push(id(n));
        };
        // CM29: mail did not open: the sentence and its two buttons, in place of the list.
        if let Some(sentence) = &self.unopened {
            push(&mut nodes, ID_UNOPENED, label(sentence));
            push(&mut nodes, ID_SET_ASIDE, button(crate::account_form::SET_ASIDE));
            push(&mut nodes, ID_NOT_NOW, button(crate::account_form::NOT_NOW));
            let mut root = Node::new(Role::Pane);
            root.set_label(INBOX);
            root.set_children(kids);
            nodes.insert(0, (id(ID_ROOT), root));
            return TreeUpdate { nodes, tree: Some(Tree::new(id(ID_ROOT))), tree_id: TreeId::ROOT, focus: id(stop_id(self.focus)) };
        }
        // CM31: « Fetch mail » stays a button, marked busy while a fetch is under way.
        let mut fetch = button(FETCH_MAIL);
        if self.fetching.is_some() {
            fetch.set_busy();
        }
        push(&mut nodes, ID_FETCH, fetch);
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
                if self.sending && !self.entries.is_empty() {
                    push(&mut nodes, ID_WRITE, button(crate::mail_compose::WRITE));
                }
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
                if self.sending && !self.lines.is_empty() {
                    push(&mut nodes, ID_WRITE, button(crate::mail_compose::WRITE));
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
                    // C-TREE TR4 to TR7: the body as a text whose children are its pieces.
                    let (mut body_nodes, _) = self.body_nodes(&o.body, incremental, built);
                    self.body_in_tree.set(true);
                    // The text node is the last; its pieces and lines go before it in the list.
                    let text = body_nodes.pop().expect("the body's text node is last").1;
                    nodes.extend(body_nodes);
                    push(&mut nodes, ID_BODY_TEXT, text);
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
        // C-SEND SN4: « Reply » on an opened message, « Write » at every level.
        if self.sending && self.item_count() == 0 {
            if matches!(self.level, Level::Message(..)) && self.opened.is_some() {
                push(&mut nodes, ID_REPLY, button(crate::mail_compose::REPLY));
            }
            push(&mut nodes, ID_WRITE, button(crate::mail_compose::WRITE));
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
        if let Some(c) = &self.compose {
            return c.drawn();
        }
        let stops = self.stops();
        let at = |s: Stop| stops.iter().position(|x| *x == s);
        if let Some(sentence) = &self.unopened {
            return vec![
                (INBOX.into(), None),
                (sentence.clone(), None),
                (crate::account_form::SET_ASIDE.into(), at(Stop::SetAside)),
                (crate::account_form::NOT_NOW.into(), at(Stop::NotNow)),
            ];
        }
        let mut v: Vec<(String, Option<usize>)> = vec![(INBOX.into(), None), (FETCH_MAIL.into(), at(Stop::Fetch))];
        if self.level != Level::List {
            v.push((BACK.into(), at(Stop::Back)));
        }
        match &self.level {
            Level::List => {
                if self.sending && !self.entries.is_empty() {
                    v.push((crate::mail_compose::WRITE.into(), at(Stop::Write)));
                }
                v.extend(self.entries.iter().enumerate().map(|(i, e)| (e.name.clone(), at(Stop::Item(i)))))
            }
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
                if self.sending && !self.lines.is_empty() {
                    v.push((crate::mail_compose::WRITE.into(), at(Stop::Write)));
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
                    v.extend(self.after_body());
                }
            }
        }
        // At an opened message they are drawn after its body (`after_body`).
        if self.sending && self.item_count() == 0 && (!matches!(self.level, Level::Message(..)) || self.opened.is_none()) {
            v.push((crate::mail_compose::WRITE.into(), at(Stop::Write)));
        }
        v.push((KEYS.into(), None));
        v
    }

    /// The drawn texts, as [`MailInbox::drawn`] gives them, cut around an opened message's body:
    /// what comes before it, whether there is a body, and what comes after (CM27, « nor laid
    /// out »): the drawing reads the body's lines in place.
    pub(crate) fn drawn_around_body(&self) -> (Drawn, bool, Drawn) {
        if self.dialog.is_some() || self.compose.is_some() || !matches!(self.level, Level::Message(..)) || self.opened.is_none() {
            return (self.drawn(), false, Vec::new());
        }
        let all_before = self.drawn_before_body();
        let mut after = self.after_body();
        after.push((KEYS.into(), None));
        (all_before, true, after)
    }

    /// What an opened message's window draws before its body.
    fn drawn_before_body(&self) -> Vec<(String, Option<usize>)> {
        let stops = self.stops();
        let at = |s: Stop| stops.iter().position(|x| *x == s);
        let mut v: Vec<(String, Option<usize>)> = vec![(INBOX.into(), None), (FETCH_MAIL.into(), at(Stop::Fetch)), (BACK.into(), at(Stop::Back))];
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
        }
        v
    }

    /// What an opened message's window draws after its body, its keys' line not among them.
    fn after_body(&self) -> Vec<(String, Option<usize>)> {
        let stops = self.stops();
        let at = |s: Stop| stops.iter().position(|x| *x == s);
        let mut v: Vec<(String, Option<usize>)> = Vec::new();
        if let Some(o) = &self.opened {
            v.extend(o.attachments.iter().flat_map(|a| drawn_pieces(a)).map(|p| (p, None)));
            for (i, (t, a)) in o.links.iter().enumerate() {
                let line = format!("{t} \u{2014} {}", crate::app::mail_host::marked(a));
                // The link's stop is on its first piece.
                for (k, p) in drawn_pieces(&line).into_iter().enumerate() {
                    v.push((p, if k == 0 { at(Stop::Link(i)) } else { None }));
                }
            }
            v.extend(o.conversation.iter().map(|c| (c.clone(), None)));
            // C-SEND SN4: after the buttons already there, while sending is on (SN1).
            if self.sending {
                v.push((crate::mail_compose::REPLY.into(), at(Stop::Reply)));
                v.push((crate::mail_compose::WRITE.into(), at(Stop::Write)));
            }
        }
        v
    }

    /// The place of the stop that has the focus, among the drawn controls' places.
    pub(crate) fn focused_place(&self) -> Option<usize> {
        if let Some(d) = &self.dialog {
            return d.stops().iter().position(|s| *s == d.focus);
        }
        if let Some(c) = &self.compose {
            return c.focused_place();
        }
        self.stops().iter().position(|s| *s == self.focus)
    }

    /// How many layouts the last frame that drew this inbox made, every text shaped or broken
    /// into lines, for any purpose (CM27, « nor laid out »).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn laid_out_last_frame(&self) -> usize {
        self.laid_out
    }

    /// How many layouts this inbox holds after its last frame, for a later one (CM27).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn layouts_kept(&self) -> usize {
        self.shaped.len()
    }

    /// The rectangles `paint_mail_inbox` drew the controls in, by their stop's place.
    pub(crate) fn set_hits(&mut self, hits: Vec<(Rect, usize)>) {
        self.hits = hits;
    }
}
