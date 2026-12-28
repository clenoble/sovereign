//! The compose window (spec ch. 13, C-SEND SN3, SN4, SN6, SN9), inside the inbox: the account it
//! sends from, « To », « Cc », the subject and the body as plain text, « Send » and « Cancel »; the
//! question before a send she may not have seen all of (SN6); the question before what she wrote is
//! closed (SN4); what a failed send says (SN9). Accessible from the start: each field a text field
//! named by its label, each button named as drawn, Tab and Shift+Tab in order, Ctrl+Enter and Esc,
//! a line that says the keys.
//!
//! It sends nothing itself: what it asks of the shell comes back as a [`Step`].

use accesskit::{Action, Live, Node, NodeId, Role, Toggled};

use crate::mail_inbox::Step;

pub(crate) const WRITE: &str = "Write";
pub(crate) const REPLY: &str = "Reply";
const WRITE_TITLE: &str = "Write a message";
const REPLY_TITLE: &str = "Reply";
const FROM_GROUP: &str = "From";
const TO: &str = "To";
const CC: &str = "Cc";
const SUBJECT: &str = "Subject";
const BODY: &str = "Message";
const SEND: &str = "Send";
const CANCEL: &str = "Cancel";
const KEYS: &str = "Tab and Shift+Tab move between the fields and the buttons, Ctrl+Enter sends, Esc closes and asks first when something is written.";
pub(crate) const NOT_AVAILABLE: &str = "Sending from this account is not available yet.";
pub(crate) const SENDING: &str = "Sending\u{2026}";

const QUESTION_TITLE: &str = "Before sending";
pub(crate) const PERSONAL: &str = "This message contains personal items, each recorded in your sharing ledger with its recipients:";
pub(crate) const NEW_ADDRESSES: &str = "You have not written to these addresses before, and no message from them is here:";
const SEND_IT: &str = "Send it?";
const BACK_TO: &str = "Back to the message";
const QUESTION_KEYS: &str = "Tab and Shift+Tab move between the buttons, Enter presses, Esc goes back to the message.";

const DISCARD_Q: &str = "Discard this message?";
const DISCARD: &str = "Discard";
const SAVE_DRAFT: &str = "Save the draft";
const KEEP_WRITING: &str = "Keep writing";
const DISCARD_KEYS: &str = "Tab and Shift+Tab move between the answers, Enter presses, Esc keeps writing.";

/// An account she may send from: its address, and whether its provider sends (SN3).
#[derive(Clone, Debug)]
pub(crate) struct ComposeAccount {
    pub(crate) address: String,
    pub(crate) can_send: bool,
}

/// A place the focus can stand in the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CStop {
    Account(usize),
    To,
    Cc,
    Subject,
    Body,
    Send,
    Cancel,
}

/// SN6's question: the personal items that would leave, each one line, and the new addresses, each
/// as she wrote it.
#[derive(Clone, Debug)]
pub(crate) struct Question {
    pub(crate) items: Vec<String>,
    pub(crate) new: Vec<String>,
    /// The focus on « Send » (else on « Back to the message »).
    on_send: bool,
}

/// SN4's question before what she wrote is closed: the answer focused, and whether the window
/// holding it was being closed.
#[derive(Clone, Debug)]
pub(crate) struct Discard {
    focus: usize,
    pub(crate) closing_window: bool,
}

/// The compose window.
#[derive(Clone, Debug)]
pub(crate) struct Compose {
    pub(crate) accounts: Vec<ComposeAccount>,
    pub(crate) from: usize,
    pub(crate) to: String,
    pub(crate) cc: String,
    pub(crate) subject: String,
    pub(crate) body: String,
    /// The message a reply answers, by its identity.
    pub(crate) replying_to: Option<Vec<u8>>,
    focus: CStop,
    pub(crate) question: Option<Question>,
    pub(crate) discard: Option<Discard>,
    /// What the window says of the last send: why it did not leave, or that it is leaving (SN9).
    pub(crate) status: Option<String>,
    /// A send is under way: nothing is sent twice.
    pub(crate) sending: bool,
    /// The number of the last send this window started, so that its outcome comes back to it alone.
    pub(crate) send: Option<u64>,
}

/// The window's ids, inside the inbox's.
const ID_WINDOW: u64 = 20_000;
const ID_FROM: u64 = 20_001;
const ID_FROM_GROUP: u64 = 20_002;
const ID_ACCOUNT: u64 = 20_010;
const ID_TO: u64 = 20_100;
const ID_CC: u64 = 20_101;
const ID_SUBJECT: u64 = 20_102;
const ID_BODY: u64 = 20_103;
const ID_SEND: u64 = 20_104;
const ID_CANCEL: u64 = 20_105;
const ID_STATUS: u64 = 20_106;
const ID_NOT_AVAILABLE: u64 = 20_107;
const ID_KEYS: u64 = 20_108;
const ID_Q: u64 = 20_200;
const ID_Q_SEND: u64 = 20_201;
const ID_Q_BACK: u64 = 20_202;
const ID_Q_KEYS: u64 = 20_203;
const ID_Q_LINES: u64 = 20_300;
const ID_D: u64 = 21_000;
const ID_D_TEXT: u64 = 21_001;
const ID_D_ANSWERS: u64 = 21_002;
const ID_D_KEYS: u64 = 21_010;

const DISCARD_ANSWERS: [&str; 3] = [DISCARD, SAVE_DRAFT, KEEP_WRITING];

fn nid(n: u64) -> NodeId {
    NodeId(n)
}

fn button(label: &str) -> Node {
    let mut b = Node::new(Role::Button);
    b.set_label(label);
    b.add_action(Action::Click);
    b.add_action(Action::Focus);
    b
}

fn text_line(text: &str) -> Node {
    let mut l = Node::new(Role::Label);
    l.set_value(text);
    l
}

fn field(role: Role, label: &str, value: &str) -> Node {
    let mut f = Node::new(role);
    f.set_label(label);
    f.set_value(value);
    f.add_action(Action::Focus);
    f.add_action(Action::Click);
    f
}

impl Compose {
    /// A window from `accounts`, sending from `from`, with what « Reply » fills (empty for « Write »).
    pub(crate) fn new(accounts: Vec<ComposeAccount>, from: usize, to: String, subject: String, replying_to: Option<Vec<u8>>) -> Compose {
        Compose {
            from: from.min(accounts.len().saturating_sub(1)),
            accounts,
            to,
            cc: String::new(),
            subject,
            body: String::new(),
            replying_to,
            focus: CStop::To,
            question: None,
            discard: None,
            status: None,
            sending: false,
            send: None,
        }
    }

    /// Whether the account chosen sends (SN3).
    pub(crate) fn can_send(&self) -> bool {
        self.accounts.get(self.from).is_some_and(|a| a.can_send)
    }

    /// Something is written in it: closing it asks first (SN4).
    pub(crate) fn written(&self) -> bool {
        [&self.to, &self.cc, &self.subject, &self.body].iter().any(|t| !t.trim().is_empty())
    }

    fn stops(&self) -> Vec<CStop> {
        let mut v = Vec::new();
        if self.accounts.len() > 1 {
            v.extend((0..self.accounts.len()).map(CStop::Account));
        }
        v.extend([CStop::To, CStop::Cc, CStop::Subject, CStop::Body]);
        // « Send » stays while it sends, disabled: the focus that pressed it still stands on a node,
        // and a screen reader hears why nothing happens (`send` does nothing while it sends).
        if self.can_send() {
            v.push(CStop::Send);
        }
        v.push(CStop::Cancel);
        v
    }

    /// The places of what can be pressed or focused, as the drawing numbers them.
    pub(crate) fn focused_place(&self) -> Option<usize> {
        if let Some(q) = &self.question {
            return Some(if q.on_send { 0 } else { 1 });
        }
        if let Some(d) = &self.discard {
            return Some(d.focus);
        }
        self.stops().iter().position(|s| *s == self.focus)
    }

    fn focused_text(&mut self) -> Option<&mut String> {
        match self.focus {
            CStop::To => Some(&mut self.to),
            CStop::Cc => Some(&mut self.cc),
            CStop::Subject => Some(&mut self.subject),
            CStop::Body => Some(&mut self.body),
            _ => None,
        }
    }

    /// Asks to close it (« Cancel », Esc, or its window's close): with something written, the
    /// question; otherwise it closes.
    pub(crate) fn close_request(&mut self, closing_window: bool) -> Step {
        if self.written() {
            self.discard = Some(Discard { focus: 2, closing_window });
            Step::None
        } else {
            Step::ComposeClosed { window: closing_window }
        }
    }

    /// SN6's question, before anything leaves.
    pub(crate) fn ask(&mut self, items: Vec<String>, new: Vec<String>) {
        self.question = Some(Question { items, new, on_send: false });
    }

    fn press(&mut self, s: CStop) -> Step {
        self.focus = s;
        match s {
            CStop::Account(i) => {
                if i < self.accounts.len() {
                    self.from = i;
                    self.status = None;
                }
                Step::None
            }
            CStop::Send => self.send(),
            CStop::Cancel => self.close_request(false),
            _ => Step::None,
        }
    }

    fn send(&mut self) -> Step {
        if self.can_send() && !self.sending {
            Step::ComposeSend
        } else {
            Step::None
        }
    }

    fn question_press(&mut self, send: bool) -> Step {
        self.question = None;
        if send {
            Step::ComposeSendConfirmed
        } else {
            Step::None
        }
    }

    fn discard_press(&mut self, answer: usize) -> Step {
        let Some(d) = self.discard.take() else { return Step::None };
        match answer {
            0 => Step::ComposeClosed { window: d.closing_window },
            1 => Step::ComposeSaveDraft,
            _ => Step::None,
        }
    }

    /// Ctrl+V: the clipboard's text at the end of the focused field; one line but in the body.
    pub(crate) fn paste(&mut self, clip: &str) {
        if self.question.is_some() || self.discard.is_some() {
            return;
        }
        let multiline = self.focus == CStop::Body;
        let typed: String = if multiline {
            clip.replace("\r\n", "\n").chars().filter(|c| *c == '\n' || *c == '\t' || !c.is_control()).collect()
        } else {
            clip.trim().chars().map(|c| if c == '\r' || c == '\n' { ' ' } else { c }).filter(|c| !c.is_control()).collect()
        };
        if let Some(f) = self.focused_text() {
            f.push_str(&typed);
        }
    }

    /// A key while the window is open: it takes every key.
    pub(crate) fn key(&mut self, key: &winit::keyboard::Key, text: Option<&str>, shift: bool, ctrl: bool) -> Step {
        use winit::keyboard::{Key, NamedKey};
        if let Some(q) = &mut self.question {
            return match key {
                Key::Named(NamedKey::Tab | NamedKey::ArrowLeft | NamedKey::ArrowRight | NamedKey::ArrowUp | NamedKey::ArrowDown) => {
                    q.on_send = !q.on_send;
                    Step::None
                }
                Key::Named(NamedKey::Enter | NamedKey::Space) => {
                    let send = q.on_send;
                    self.question_press(send)
                }
                Key::Named(NamedKey::Escape) => self.question_press(false),
                _ => Step::None,
            };
        }
        if let Some(d) = &mut self.discard {
            return match key {
                Key::Named(NamedKey::Tab) => {
                    d.focus = if shift { (d.focus + 2) % 3 } else { (d.focus + 1) % 3 };
                    Step::None
                }
                Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) => {
                    d.focus = (d.focus + 2) % 3;
                    Step::None
                }
                Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) => {
                    d.focus = (d.focus + 1) % 3;
                    Step::None
                }
                Key::Named(NamedKey::Enter | NamedKey::Space) => {
                    let f = d.focus;
                    self.discard_press(f)
                }
                Key::Named(NamedKey::Escape) => self.discard_press(2),
                _ => Step::None,
            };
        }
        match key {
            Key::Named(NamedKey::Enter) if ctrl => self.send(),
            Key::Named(NamedKey::Escape) => self.close_request(false),
            Key::Named(NamedKey::Tab) => {
                let stops = self.stops();
                let n = stops.len();
                let i = stops.iter().position(|s| *s == self.focus).unwrap_or(0);
                self.focus = stops[if shift { (i + n - 1) % n } else { (i + 1) % n }];
                Step::None
            }
            Key::Named(NamedKey::Enter) => match self.focus {
                CStop::Body => {
                    self.body.push('\n');
                    Step::None
                }
                CStop::To | CStop::Cc | CStop::Subject => Step::None,
                s => self.press(s),
            },
            Key::Named(NamedKey::Space) => match self.focus {
                s @ (CStop::Account(_) | CStop::Send | CStop::Cancel) => self.press(s),
                _ => {
                    // After a dead key, Space carries the character it composed (« ' », « " »): its
                    // text is typed; a plain Space carries a space, or no text at all.
                    let typed: String = text.unwrap_or(" ").chars().filter(|c| !c.is_control()).collect();
                    let typed = if typed.is_empty() { " ".to_string() } else { typed };
                    if let Some(f) = self.focused_text() {
                        f.push_str(&typed);
                    }
                    Step::None
                }
            },
            Key::Named(NamedKey::Backspace) => {
                if let Some(f) = self.focused_text() {
                    f.pop();
                }
                Step::None
            }
            Key::Named(NamedKey::ArrowDown | NamedKey::ArrowUp) if matches!(self.focus, CStop::Account(_)) => {
                let n = self.accounts.len().max(1);
                if let CStop::Account(i) = self.focus {
                    let down = matches!(key, Key::Named(NamedKey::ArrowDown));
                    self.focus = CStop::Account(if down { (i + 1) % n } else { (i + n - 1) % n });
                }
                Step::None
            }
            _ if ctrl => Step::None,
            _ => {
                if let Some(t) = text {
                    let typed: String = t.chars().filter(|c| !c.is_control()).collect();
                    if let Some(f) = self.focused_text() {
                        f.push_str(&typed);
                    }
                }
                Step::None
            }
        }
    }

    /// A screen reader's action on one of the window's nodes (its id inside the inbox's).
    pub(crate) fn action(&mut self, local: u64, action: Action) -> Step {
        if self.question.is_some() {
            let send = match local {
                ID_Q_SEND => true,
                ID_Q_BACK => false,
                _ => return Step::None,
            };
            return match action {
                Action::Focus => {
                    if let Some(q) = &mut self.question {
                        q.on_send = send;
                    }
                    Step::None
                }
                Action::Click => self.question_press(send),
                _ => Step::None,
            };
        }
        if self.discard.is_some() {
            let Some(i) = (0..3).find(|i| ID_D_ANSWERS + *i as u64 == local) else { return Step::None };
            return match action {
                Action::Focus => {
                    if let Some(d) = &mut self.discard {
                        d.focus = i;
                    }
                    Step::None
                }
                Action::Click => self.discard_press(i),
                _ => Step::None,
            };
        }
        let Some(s) = self.stops().into_iter().find(|s| cstop_id(*s) == local) else { return Step::None };
        match action {
            Action::Focus => {
                self.focus = s;
                Step::None
            }
            Action::Click => match s {
                CStop::To | CStop::Cc | CStop::Subject | CStop::Body => {
                    self.focus = s;
                    Step::None
                }
                s => self.press(s),
            },
            _ => Step::None,
        }
    }

    /// The pointer on the control drawn at `place`.
    pub(crate) fn click(&mut self, place: usize) -> Step {
        if self.question.is_some() {
            return match place {
                0 => self.question_press(true),
                1 => self.question_press(false),
                _ => Step::None,
            };
        }
        if self.discard.is_some() {
            return if place < 3 { self.discard_press(place) } else { Step::None };
        }
        match self.stops().get(place).copied() {
            Some(s @ (CStop::To | CStop::Cc | CStop::Subject | CStop::Body)) => {
                self.focus = s;
                Step::None
            }
            Some(s) => self.press(s),
            None => Step::None,
        }
    }

    fn title(&self) -> &'static str {
        if self.replying_to.is_some() {
            REPLY_TITLE
        } else {
            WRITE_TITLE
        }
    }

    /// The window's nodes, under the inbox's root, and its focus: the window, or one of its two
    /// questions alone.
    pub(crate) fn tree(&self) -> (Vec<(NodeId, Node)>, NodeId, NodeId) {
        let mut nodes = Vec::new();
        if let Some(q) = &self.question {
            let mut kids = Vec::new();
            let line = |nodes: &mut Vec<(NodeId, Node)>, kids: &mut Vec<NodeId>, text: &str| {
                let n = ID_Q_LINES + kids.len() as u64;
                nodes.push((nid(n), text_line(text)));
                kids.push(nid(n));
            };
            for l in question_lines(q) {
                line(&mut nodes, &mut kids, &l);
            }
            nodes.push((nid(ID_Q_SEND), button(SEND)));
            kids.push(nid(ID_Q_SEND));
            nodes.push((nid(ID_Q_BACK), button(BACK_TO)));
            kids.push(nid(ID_Q_BACK));
            nodes.push((nid(ID_Q_KEYS), text_line(QUESTION_KEYS)));
            kids.push(nid(ID_Q_KEYS));
            let mut d = Node::new(Role::AlertDialog);
            d.set_label(QUESTION_TITLE);
            d.set_modal();
            d.set_children(kids);
            nodes.push((nid(ID_Q), d));
            let focus = if q.on_send { ID_Q_SEND } else { ID_Q_BACK };
            return (nodes, nid(ID_Q), nid(focus));
        }
        if let Some(d) = &self.discard {
            let mut kids = vec![nid(ID_D_TEXT)];
            nodes.push((nid(ID_D_TEXT), text_line(DISCARD_Q)));
            for (i, a) in DISCARD_ANSWERS.iter().enumerate() {
                nodes.push((nid(ID_D_ANSWERS + i as u64), button(a)));
                kids.push(nid(ID_D_ANSWERS + i as u64));
            }
            nodes.push((nid(ID_D_KEYS), text_line(DISCARD_KEYS)));
            kids.push(nid(ID_D_KEYS));
            let mut dialog = Node::new(Role::AlertDialog);
            dialog.set_label(DISCARD_Q);
            dialog.set_modal();
            dialog.set_children(kids);
            nodes.push((nid(ID_D), dialog));
            return (nodes, nid(ID_D), nid(ID_D_ANSWERS + d.focus as u64));
        }
        let mut kids = Vec::new();
        if self.accounts.len() > 1 {
            let mut radios = Vec::new();
            for (i, a) in self.accounts.iter().enumerate() {
                let mut r = Node::new(Role::RadioButton);
                r.set_label(a.address.as_str());
                r.set_toggled(if self.from == i { Toggled::True } else { Toggled::False });
                r.add_action(Action::Click);
                r.add_action(Action::Focus);
                nodes.push((nid(ID_ACCOUNT + i as u64), r));
                radios.push(nid(ID_ACCOUNT + i as u64));
            }
            let mut g = Node::new(Role::RadioGroup);
            g.set_label(FROM_GROUP);
            g.set_children(radios);
            nodes.push((nid(ID_FROM_GROUP), g));
            kids.push(nid(ID_FROM_GROUP));
        } else if let Some(a) = self.accounts.first() {
            nodes.push((nid(ID_FROM), text_line(&from_line(&a.address))));
            kids.push(nid(ID_FROM));
        }
        for (n, node) in [
            (ID_TO, field(Role::TextInput, TO, &self.to)),
            (ID_CC, field(Role::TextInput, CC, &self.cc)),
            (ID_SUBJECT, field(Role::TextInput, SUBJECT, &self.subject)),
            (ID_BODY, field(Role::MultilineTextInput, BODY, &self.body)),
        ] {
            nodes.push((nid(n), node));
            kids.push(nid(n));
        }
        if !self.can_send() {
            nodes.push((nid(ID_NOT_AVAILABLE), text_line(NOT_AVAILABLE)));
            kids.push(nid(ID_NOT_AVAILABLE));
        }
        if let Some(s) = &self.status {
            let mut st = Node::new(Role::Status);
            st.set_label(s.as_str());
            st.set_live(Live::Polite);
            nodes.push((nid(ID_STATUS), st));
            kids.push(nid(ID_STATUS));
        }
        if self.can_send() {
            let mut send = button(SEND);
            if self.sending {
                send.set_disabled();
            }
            nodes.push((nid(ID_SEND), send));
            kids.push(nid(ID_SEND));
        }
        nodes.push((nid(ID_CANCEL), button(CANCEL)));
        kids.push(nid(ID_CANCEL));
        nodes.push((nid(ID_KEYS), text_line(KEYS)));
        kids.push(nid(ID_KEYS));
        let mut w = Node::new(Role::Dialog);
        w.set_label(self.title());
        w.set_modal();
        w.set_children(kids);
        nodes.push((nid(ID_WINDOW), w));
        (nodes, nid(ID_WINDOW), nid(cstop_id(self.focus)))
    }

    /// The texts the window draws, in order, each with its place for the pointer when it is a
    /// control (the places [`Compose::click`] reads).
    pub(crate) fn drawn(&self) -> Vec<(String, Option<usize>)> {
        if let Some(q) = &self.question {
            let mut v: Vec<(String, Option<usize>)> = vec![(QUESTION_TITLE.into(), None)];
            v.extend(question_lines(q).into_iter().map(|l| (l, None)));
            v.push((SEND.into(), Some(0)));
            v.push((BACK_TO.into(), Some(1)));
            v.push((QUESTION_KEYS.into(), None));
            return v;
        }
        if self.discard.is_some() {
            let mut v: Vec<(String, Option<usize>)> = vec![(DISCARD_Q.into(), None)];
            v.extend(DISCARD_ANSWERS.iter().enumerate().map(|(i, a)| (a.to_string(), Some(i))));
            v.push((DISCARD_KEYS.into(), None));
            return v;
        }
        let stops = self.stops();
        let at = |s: CStop| stops.iter().position(|x| *x == s);
        let mut v: Vec<(String, Option<usize>)> = vec![(self.title().into(), None)];
        if self.accounts.len() > 1 {
            v.push((FROM_GROUP.into(), None));
            for (i, a) in self.accounts.iter().enumerate() {
                let mark = if self.from == i { "(\u{25CF}) " } else { "( ) " };
                v.push((format!("{mark}{}", a.address), at(CStop::Account(i))));
            }
        } else if let Some(a) = self.accounts.first() {
            v.push((from_line(&a.address), None));
        }
        for (name, value, s) in [(TO, &self.to, CStop::To), (CC, &self.cc, CStop::Cc), (SUBJECT, &self.subject, CStop::Subject)] {
            v.push((name.into(), at(s)));
            if !value.is_empty() {
                v.push((crate::app::mail_host::marked(value), at(s)));
            }
        }
        v.push((BODY.into(), at(CStop::Body)));
        v.extend(self.body.lines().map(|l| (l.to_string(), at(CStop::Body))));
        if !self.can_send() {
            v.push((NOT_AVAILABLE.into(), None));
        }
        if let Some(s) = &self.status {
            v.push((s.clone(), None));
        }
        if self.can_send() {
            v.push((SEND.into(), at(CStop::Send)));
        }
        v.push((CANCEL.into(), at(CStop::Cancel)));
        v.push((KEYS.into(), None));
        v
    }
}

fn from_line(address: &str) -> String {
    format!("From: {address}")
}

fn cstop_id(s: CStop) -> u64 {
    match s {
        CStop::Account(i) => ID_ACCOUNT + i as u64,
        CStop::To => ID_TO,
        CStop::Cc => ID_CC,
        CStop::Subject => ID_SUBJECT,
        CStop::Body => ID_BODY,
        CStop::Send => ID_SEND,
        CStop::Cancel => ID_CANCEL,
    }
}

/// SN6's lines: the personal items first, then the new addresses (« to {address} » for one alone),
/// then « Send it? ».
fn question_lines(q: &Question) -> Vec<String> {
    let mut v = Vec::new();
    if !q.items.is_empty() {
        v.push(PERSONAL.to_string());
        v.extend(q.items.iter().cloned());
    }
    if !q.new.is_empty() {
        v.push(NEW_ADDRESSES.to_string());
        if q.new.len() == 1 {
            v.push(format!("to {}", q.new[0]));
        } else {
            v.extend(q.new.iter().cloned());
        }
    }
    v.push(SEND_IT.to_string());
    v
}

/// The most characters of a personal item shown in SN6's question, as a received title is cut
/// (ch. 12, C-READ RD5).
const ITEM_SHOWN: usize = 80;

/// A personal item's line (SN6): its kind, then her words where it stands, cut at 80 characters
/// with « … », with a sender's text's marks.
pub(crate) fn item_line(kind: &sovereign_db::schema::PiiKind, words: &str) -> String {
    use sovereign_db::schema::PiiKind;
    let name = match kind {
        PiiKind::Phone => "Phone number".to_string(),
        PiiKind::Email => "Email address".to_string(),
        PiiKind::Iban => "IBAN".to_string(),
        other => other.label().trim_matches(['[', ']']).to_string(),
    };
    let cut: String = words.chars().take(ITEM_SHOWN).collect();
    let more = words.chars().count() > ITEM_SHOWN;
    let shown = crate::app::mail_host::marked(&cut);
    format!("{name}: {shown}{}", if more { "\u{2026}" } else { "" })
}
