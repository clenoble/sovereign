//! The account form (spec ch. 13, C-COMMS, CM26): the persona's mail accounts, adding one, its
//! password changed or entered again, its deletion on this device, and the new authority a server
//! presented (ch. 02, LG4). What it shows and what a screen reader and the keyboard reach are here;
//! what it asks of the mail host comes back to the shell as a [`Step`].
//!
//! It reads no mail and reaches no model: it holds what she types and the lines the shell gives it.

use accesskit::{Action, Live, Node, NodeId, Role, Toggled, Tree, TreeId, TreeUpdate};
use parley::Layout;
use sovereign_comms::gate::AuthorityQuestion;
use crate::app::mail_host::UnopenedPart as MailPart;
use vello::kurbo::{Point, Rect};
use vello::peniko::Color;

use crate::text::{Brush, TextShaper};

/// Where an account's password is kept (CM21), as the form shows the choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PasswordChoice {
    PerDevice,
    AccountWide,
}

/// The form's ids in the shell's tree.
pub(crate) const ACCOUNT_FORM_NS: u64 = 1 << 46;

// The contract's words (CM26, v2.0.206 and v2.0.207).
pub(crate) const TITLE: &str = "Email accounts";
const ADD_AN_ACCOUNT: &str = "Add an account";
const ADD: &str = "Add";
const ADDRESS: &str = "Address";
const SERVER: &str = "Mail server";
const PASSWORD: &str = "Password";
const PORT: &str = "Port 993";
const GROUP: &str = "Where the password is kept";
const ON_DEVICE: &str = "On this device only (an app password you can revoke at your provider)";
const ON_ALL: &str = "On all my devices (encrypted, it travels with your other data)";
const CHOOSE: &str = "Choose where the password is kept";
const LINE_DEVICE: &str = "Password on this device";
const LINE_ALL: &str = "Password on all your devices";
const CHANGE: &str = "Change password";
const DELETE_HERE: &str = "Delete on this device";
pub(crate) const REMOVED: &str = "The password is no longer kept here. Enter it again to fetch this account's mail.";
const ENTER_PASSWORD: &str = "Enter password";
const SAVE_PASSWORD: &str = "Save password";
const CANCEL: &str = "Cancel";
const DELETE: &str = "Delete";
const REFUSE: &str = "Refuse";
const CLOSE: &str = "Close";
const SHOW: &str = "Show password";
const HIDE: &str = "Hide password";
/// The hint drawn under the password field, and its description in the tree (CM26).
const HINT: &str = "Alt+F8 to show";
/// The deletion dialog's sentences, CM26's words with « Nothing changes on the server. » (decided by
/// the project owner, 2026-12-04): what goes, the password's place, the server.
const DELETE_WHAT_GOES: &str =
    "Its messages, their originals and its folders' place on this device are deleted, with the contacts and conversations that only its messages name.";
const DELETE_PASSWORD_HERE: &str = "Its password on this device is deleted.";
const DELETE_EVERYWHERE: &str = "Its password is removed from all your devices; the others will ask for it again.";
const DELETE_SERVER: &str = "Nothing changes on the server.";

/// The deletion dialog's three sentences, in order, for an account whose password is kept as `choice`.
fn delete_words(choice: Option<PasswordChoice>) -> [&'static str; 3] {
    let password = if choice == Some(PasswordChoice::AccountWide) { DELETE_EVERYWHERE } else { DELETE_PASSWORD_HERE };
    [DELETE_WHAT_GOES, password, DELETE_SERVER]
}
const KEYS: &str = "Tab and Shift+Tab move, the arrow keys and Space choose, Enter presses, Esc closes.";

/// What the form says before she adds, about the server she typed (CM24, LG4, LG5).
pub(crate) fn unknown_provider(server: &str) -> String {
    format!("Sovereign does not know how {server} checks senders, so all its mail will be in \u{ab} Not recognized \u{bb}.")
}
pub(crate) fn authority_named_later(server: &str) -> String {
    format!("At its first connection, Sovereign will trust the authority {server} presents, and name it here.")
}
pub(crate) fn own_network(server: &str) -> String {
    format!("{server} is on your own network. Sovereign does not reach mail servers there.")
}
fn authority_title(server: &str) -> String {
    format!("{server} presented another authority")
}
fn trust_button(q: &AuthorityQuestion) -> String {
    format!("Trust {} for {}", q.presented, q.server)
}

/// What the form knows of a server, from the shell (CM24, LG4, LG5).
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ServerFacts {
    pub(crate) provider_known: bool,
    pub(crate) pinned: bool,
    pub(crate) own_network: bool,
}

/// One account's line, as the shell gives it.
#[derive(Clone, Debug)]
pub(crate) struct AccountLine {
    pub(crate) address: String,
    pub(crate) server: String,
    pub(crate) choice: PasswordChoice,
    /// The authority its connection trusts, in words, once known (LG4).
    pub(crate) authority: Option<String>,
    /// Its password is no longer found on this device (CM22).
    pub(crate) removed: bool,
    /// Why its last fetch failed, if it did (CM27).
    pub(crate) trouble: Option<String>,
    /// Its last fetch left a folder out (CM8b).
    pub(crate) folders_left_out: bool,
}

/// What the account's line says when its last fetch left a folder out (CM8b).
pub(crate) const FOLDERS_LEFT_OUT: &str = "Some folders were not fetched: too many, or a name too long.";

/// CM29: a file of mail that does not open, named by what it holds.
pub(crate) fn unopened_what(part: MailPart) -> &'static str {
    match part {
        MailPart::Messages => "its list of messages",
        MailPart::Accounts => "its accounts",
        MailPart::Passwords => "its saved passwords",
        MailPart::Permissions => "its permissions for mail servers",
    }
}

/// CM29: the sentence said at the unlock, in the form and in the inbox. Decided by the project owner
/// (2026-12-11), in the form of her words for the conversation log that cannot be verified.
pub(crate) fn unopened_sentence(part: MailPart) -> String {
    format!(
        "Your mail could not be opened: {} cannot be read. It may have been changed while Sovereign was closed, or a write was cut short (a crash, a full disk). Sovereign left it as it is.",
        unopened_what(part)
    )
}

/// CM29: what follows for that file, said by the question before « Start again ».
fn unopened_follows(part: MailPart) -> &'static str {
    match part {
        MailPart::Messages => {
            "Your messages will be fetched again from your providers. A message no longer there is not shown again; it stays on this device. A message you hid is shown again."
        }
        MailPart::Accounts => "You will add your accounts again.",
        MailPart::Passwords => "You will type each account's password again.",
        MailPart::Permissions => "Each mail server will ask for your permission again at its first connection.",
    }
}

pub(crate) const SET_ASIDE: &str = "Set it aside and start again";
pub(crate) const NOT_NOW: &str = "Not now";
const START_AGAIN: &str = "Start again";
const SET_ASIDE_QUESTION: &str = "Set the file aside and start again?";
const KEPT_BESIDE: &str = "The file is kept beside the others, not deleted.";

/// A place the focus can be (Tab's stops), and what a click or Enter presses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stop {
    Change(usize),
    Delete(usize),
    AddAnAccount,
    Address,
    Server,
    Password,
    OnDevice,
    OnAll,
    Add,
    Save,
    Cancel,
    DialogCancel,
    DialogDelete,
    Refuse,
    Trust,
    /// « Show password » or « Hide password », beside the password field.
    Reveal,
    /// « Close », last in the form.
    Close,
    /// CM29: beside the sentence of a file that does not open.
    SetAside,
    NotNow,
    /// CM29: the question's answer that sets the file aside.
    StartAgain,
}

#[derive(Clone, Debug, PartialEq)]
enum View {
    List,
    Adding,
    Password(usize),
    /// CM29: mail did not open; the sentence in place of the list.
    Unopened(MailPart),
}

#[derive(Clone, Debug)]
enum Dialog {
    Delete(usize),
    Authority(AuthorityQuestion),
    /// CM29: « Set it aside and start again » asks first.
    SetAside(MailPart),
}

/// What the shell does after a key, a click or a screen reader's action.
#[derive(Clone, Debug)]
pub(crate) enum Step {
    None,
    /// The form is closed, keeping nothing typed.
    Close,
    /// « Add »: the account, its password and her choice.
    Add { address: String, server: String, password: String, choice: PasswordChoice },
    /// « Save password » for the account at that index.
    SavePassword { index: usize, password: String, choice: PasswordChoice },
    /// « Delete » in the deletion dialog.
    Delete(usize),
    /// The new authority refused, or trusted.
    Refuse,
    Trust(AuthorityQuestion),
    /// CM29: « Start again »: the file set aside, mail opened again.
    StartAgain(MailPart),
}

/// The form, and the dialogs it puts on top.
pub(crate) struct AccountForm {
    /// The form itself is shown (a new authority can be asked with it closed).
    shown: bool,
    view: View,
    dialog: Option<Dialog>,
    /// The tree id of the dialog shown on top, new at each showing.
    dialog_id: u64,
    lines: Vec<AccountLine>,
    address: String,
    server: String,
    password: String,
    choice: Option<PasswordChoice>,
    /// What is typed in the password field is drawn (CM26); the tree never holds it.
    revealed: bool,
    focus: Stop,
    /// A sentence of the form's status (an add refused, a fetch said), read once when it changes.
    status: Option<String>,
    /// What the shell knows of the server being typed.
    facts: ServerFacts,
    /// The rectangles drawn last, for the pointer.
    hits: Vec<(Rect, Stop)>,
    /// CM30: where the close icon answers the pointer, as the last plan laid it out.
    close_rect: Option<Rect>,
    /// CM30: the icon as the last frame drew it: its target, its lines' colour, the colour under them.
    close_drawn: Option<(Rect, Color, Color)>,
}

const ID_DIALOG: u64 = 1;
/// A dialog on top of the form (deletion, new authority) is a node of its own, new at each
/// showing, so that a screen reader is told a window opened and reads its question (CM26, C-SAY
/// SY5): its id is this base plus the showing's number. Inside the 32 bits the shell routes an
/// action by, above every other id of the form.
const ID_SHOWN_DIALOG: u64 = 0x1000_0000;
/// The showings' numbers, kept across forms: the form is built anew when it is closed, and an id
/// of an earlier showing must not come back.
static SHOWINGS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
const ID_TITLE: u64 = 2;
const ID_KEYS: u64 = 3;
const ID_STATUS: u64 = 4;
const ID_GROUP: u64 = 5;
const ID_PORT: u64 = 6;
const ID_SAYS: u64 = 7;
const ID_ADDRESS: u64 = 10;
const ID_SERVER: u64 = 11;
const ID_PASSWORD: u64 = 12;
const ID_ON_DEVICE: u64 = 13;
const ID_ON_ALL: u64 = 14;
const ID_ADD: u64 = 15;
const ID_SAVE: u64 = 16;
const ID_CANCEL: u64 = 17;
const ID_ADD_AN_ACCOUNT: u64 = 18;
const ID_DIALOG_CANCEL: u64 = 20;
const ID_DIALOG_DELETE: u64 = 21;
const ID_REFUSE: u64 = 22;
const ID_TRUST: u64 = 23;
const ID_DIALOG_TEXT: u64 = 24;
const ID_DIALOG_TEXT_2: u64 = 25;
const ID_DIALOG_TEXT_3: u64 = 28;
const ID_REVEAL: u64 = 26;
const ID_CLOSE: u64 = 27;
const ID_SET_ASIDE: u64 = 29;
const ID_NOT_NOW: u64 = 30;
const ID_START_AGAIN: u64 = 31;
/// An account's nodes: `100 + 10 * index + part`.
const ID_LINES: u64 = 100;

fn stop_id(s: Stop) -> u64 {
    match s {
        Stop::Change(i) => ID_LINES + 10 * i as u64 + 5,
        Stop::Delete(i) => ID_LINES + 10 * i as u64 + 6,
        Stop::AddAnAccount => ID_ADD_AN_ACCOUNT,
        Stop::Address => ID_ADDRESS,
        Stop::Server => ID_SERVER,
        Stop::Password => ID_PASSWORD,
        Stop::OnDevice => ID_ON_DEVICE,
        Stop::OnAll => ID_ON_ALL,
        Stop::Add => ID_ADD,
        Stop::Save => ID_SAVE,
        Stop::Cancel => ID_CANCEL,
        Stop::DialogCancel => ID_DIALOG_CANCEL,
        Stop::DialogDelete => ID_DIALOG_DELETE,
        Stop::Refuse => ID_REFUSE,
        Stop::Trust => ID_TRUST,
        Stop::Reveal => ID_REVEAL,
        Stop::Close => ID_CLOSE,
        Stop::SetAside => ID_SET_ASIDE,
        Stop::NotNow => ID_NOT_NOW,
        Stop::StartAgain => ID_START_AGAIN,
    }
}

fn label(text: &str) -> Node {
    let mut n = Node::new(Role::Label);
    n.set_value(text);
    n
}

fn button(text: &str) -> Node {
    let mut n = Node::new(Role::Button);
    n.set_label(text);
    n.add_action(Action::Click);
    n.add_action(Action::Focus);
    n
}

impl AccountForm {
    /// The form as `e` opens it: its list, the focus on the first account's « Change password »,
    /// else on « Add an account » (CM26, v2.0.207).
    pub(crate) fn new(lines: Vec<AccountLine>) -> AccountForm {
        let mut f = AccountForm {
            shown: true,
            view: View::List,
            dialog: None,
            dialog_id: ID_SHOWN_DIALOG,
            lines,
            address: String::new(),
            server: String::new(),
            password: String::new(),
            choice: None,
            revealed: false,
            focus: Stop::AddAnAccount,
            status: None,
            facts: ServerFacts::default(),
            hits: Vec::new(),
            close_rect: None,
            close_drawn: None,
        };
        f.focus = f.stops()[0];
        f
    }

    /// No form shown, a new authority asked (LG4): the dialog alone.
    pub(crate) fn asking(q: AuthorityQuestion) -> AccountForm {
        let mut f = AccountForm::new(Vec::new());
        f.shown = false;
        f.ask_authority(q);
        f
    }

    /// CM29: `e` while mail did not open: the form on the sentence, its focus on « Set it aside and
    /// start again ».
    pub(crate) fn unopened(part: MailPart) -> AccountForm {
        let mut f = AccountForm::new(Vec::new());
        f.view = View::Unopened(part);
        f.focus = Stop::SetAside;
        f
    }

    /// CM29: « Set it aside and start again » pressed in the inbox: the question alone, the form not
    /// shown, its focus on « Cancel ».
    pub(crate) fn asking_set_aside(part: MailPart) -> AccountForm {
        let mut f = AccountForm::new(Vec::new());
        f.shown = false;
        f.view = View::Unopened(part);
        f.show_dialog(Dialog::SetAside(part));
        f.focus = Stop::DialogCancel;
        f
    }

    /// CM29: the question answered by « Cancel » or Escape: back to the sentence, or, asked from the
    /// inbox, nothing of the form left.
    fn set_aside_cancelled(&mut self) -> Step {
        self.dialog = None;
        if self.shown {
            self.focus = Stop::SetAside;
            Step::None
        } else {
            Step::Close
        }
    }

    /// CM30: the close icon as the last frame drew it (its target, its lines' colour, the colour under
    /// them), `None` when that frame drew none.
    pub(crate) fn close_icon_drawn(&self) -> Option<(Rect, Color, Color)> {
        self.close_drawn
    }

    /// CM30: what `draw_comms_form` drew of the icon this frame.
    pub(crate) fn set_close_drawn(&mut self, drawn: Option<(Rect, Color, Color)>) {
        self.close_drawn = drawn;
    }

    pub(crate) fn shown(&self) -> bool {
        self.shown
    }

    /// The form shown again over a dialog asked with it closed.
    pub(crate) fn show(&mut self, lines: Vec<AccountLine>) {
        self.shown = true;
        self.set_lines(lines);
    }

    pub(crate) fn set_lines(&mut self, lines: Vec<AccountLine>) {
        self.lines = lines;
        if let View::Password(i) = self.view {
            if i >= self.lines.len() {
                self.view = View::List;
            }
        }
        if !self.stops().contains(&self.focus) {
            self.focus = self.stops()[0];
        }
    }

    pub(crate) fn set_facts(&mut self, facts: ServerFacts) {
        self.facts = facts;
    }

    /// The server she is typing, for the shell's facts about it.
    pub(crate) fn typed_server(&self) -> Option<&str> {
        (self.view == View::Adding && !self.server.trim().is_empty()).then(|| self.server.trim())
    }

    pub(crate) fn set_status(&mut self, s: Option<String>) {
        self.status = s;
    }

    /// The question of a new authority (LG4), on top of the form.
    pub(crate) fn ask_authority(&mut self, q: AuthorityQuestion) {
        self.show_dialog(Dialog::Authority(q));
        self.focus = Stop::Refuse;
    }

    /// A dialog on top, as a new node of the tree (CM26, C-SAY SY5).
    fn show_dialog(&mut self, d: Dialog) {
        self.dialog = Some(d);
        let n = SHOWINGS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.dialog_id = ID_SHOWN_DIALOG + n % ID_SHOWN_DIALOG;
    }

    /// The server a new authority's question waits on, if one does: nothing is fetched there
    /// until she answers (LG4).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn waiting_server(&self) -> Option<&str> {
        match &self.dialog {
            Some(Dialog::Authority(q)) => Some(&q.server),
            _ => None,
        }
    }

    /// Back to the list, nothing typed kept, after the host did what a step asked.
    pub(crate) fn back_to_list(&mut self) {
        self.view = View::List;
        self.dialog = None;
        self.clear_typed();
        self.focus = self.stops()[0];
    }

    /// A dialog answered: the form's place again, or nothing if the form was not shown.
    pub(crate) fn dialog_answered(&mut self) {
        self.dialog = None;
        if !self.stops().contains(&self.focus) {
            self.focus = self.stops()[0];
        }
    }

    /// The deletion dialog answered by « Cancel » or Escape: the focus returns to the « Delete on
    /// this device » that opened it (CM26, decided by the project owner, 2026-12-04).
    fn deletion_cancelled(&mut self, i: usize) {
        self.dialog = None;
        self.focus = Stop::Delete(i);
        if !self.stops().contains(&self.focus) {
            self.focus = self.stops()[0];
        }
    }

    fn clear_typed(&mut self) {
        self.address.clear();
        self.server.clear();
        self.password.clear();
        self.choice = None;
        self.revealed = false;
        self.status = None;
    }

    /// Tab's stops, in order, where the focus can be now.
    fn stops(&self) -> Vec<Stop> {
        match &self.dialog {
            Some(Dialog::Delete(_)) => return vec![Stop::DialogCancel, Stop::DialogDelete],
            Some(Dialog::Authority(_)) => return vec![Stop::Refuse, Stop::Trust],
            Some(Dialog::SetAside(_)) => return vec![Stop::DialogCancel, Stop::StartAgain],
            None => {}
        }
        match self.view {
            View::List => {
                let mut v = Vec::new();
                for i in 0..self.lines.len() {
                    v.push(Stop::Change(i));
                    v.push(Stop::Delete(i));
                }
                if self.lines.len() < 2 {
                    v.push(Stop::AddAnAccount);
                }
                v.push(Stop::Close);
                v
            }
            View::Adding => vec![Stop::Address, Stop::Server, Stop::Password, Stop::Reveal, Stop::OnDevice, Stop::OnAll, Stop::Add, Stop::Close],
            View::Password(_) => vec![Stop::Password, Stop::Reveal, Stop::OnDevice, Stop::OnAll, Stop::Save, Stop::Cancel, Stop::Close],
            View::Unopened(_) => vec![Stop::SetAside, Stop::NotNow],
        }
    }

    fn move_focus(&mut self, back: bool) {
        let stops = self.stops();
        let at = stops.iter().position(|s| *s == self.focus).unwrap_or(0);
        let n = stops.len();
        self.focus = stops[if back { (at + n - 1) % n } else { (at + 1) % n }];
    }

    /// A key while the form or one of its dialogs is on top.
    pub(crate) fn key(&mut self, key: &winit::keyboard::Key, text: Option<&str>, shift: bool) -> Step {
        use winit::keyboard::{Key, NamedKey};
        if let Key::Named(NamedKey::F8) = key {
            return Step::None;
        }
        match key {
            Key::Named(NamedKey::Escape) => {
                return match self.dialog.take() {
                    Some(Dialog::Authority(_)) => Step::Refuse,
                    Some(Dialog::Delete(i)) => {
                        self.deletion_cancelled(i);
                        Step::None
                    }
                    Some(Dialog::SetAside(_)) => self.set_aside_cancelled(),
                    None => {
                        self.clear_typed();
                        Step::Close
                    }
                };
            }
            Key::Named(NamedKey::Tab) => self.move_focus(shift),
            Key::Named(NamedKey::ArrowDown | NamedKey::ArrowUp | NamedKey::ArrowLeft | NamedKey::ArrowRight) => {
                self.focus = match self.focus {
                    Stop::OnDevice => Stop::OnAll,
                    Stop::OnAll => Stop::OnDevice,
                    other => other,
                };
            }
            Key::Named(NamedKey::Space) if matches!(self.focus, Stop::OnDevice | Stop::OnAll) => return self.press(self.focus),
            // CM29: each of its buttons answers Space as Enter.
            Key::Named(NamedKey::Space)
                if matches!(self.focus, Stop::SetAside | Stop::NotNow | Stop::StartAgain | Stop::Close)
                    || (self.focus == Stop::DialogCancel && matches!(self.dialog, Some(Dialog::SetAside(_)))) =>
            {
                return self.press(self.focus)
            }
            Key::Named(NamedKey::Enter) => {
                return match self.focus {
                    Stop::Address | Stop::Server | Stop::Password => match self.view {
                        View::Adding => self.press(Stop::Add),
                        View::Password(_) => self.press(Stop::Save),
                        View::List | View::Unopened(_) => Step::None,
                    },
                    s => self.press(s),
                };
            }
            Key::Named(NamedKey::Backspace) => {
                if let Some(f) = self.focused_text() {
                    f.pop();
                }
            }
            _ => {
                if let Some(t) = text {
                    let typed: String = t.chars().filter(|c| !c.is_control()).collect();
                    if let Some(f) = self.focused_text() {
                        f.push_str(&typed);
                    }
                }
            }
        }
        Step::None
    }

    /// Ctrl+V: the clipboard's text, trimmed, at the end of the focused field, the password's
    /// included (CM26; ch. 12, *Text fields*).
    pub(crate) fn paste(&mut self, clip: &str) {
        if self.dialog.is_some() {
            return;
        }
        let typed: String = clip.trim().chars().filter(|c| !c.is_control()).collect();
        if let Some(f) = self.focused_text() {
            f.push_str(&typed);
        }
    }

    /// Alt+F8, from any field of the form, or the button beside the password field: show or hide
    /// what is typed in it (CM26). It types nothing and moves no focus.
    pub(crate) fn toggle_reveal(&mut self) {
        if self.dialog.is_none() && self.view != View::List {
            self.revealed = !self.revealed;
        }
    }

    fn focused_text(&mut self) -> Option<&mut String> {
        match self.focus {
            Stop::Address => Some(&mut self.address),
            Stop::Server => Some(&mut self.server),
            Stop::Password => Some(&mut self.password),
            _ => None,
        }
    }

    /// A press on a stop: a click, Enter, or a screen reader's Click.
    fn press(&mut self, s: Stop) -> Step {
        self.focus = s;
        match s {
            Stop::AddAnAccount => {
                self.clear_typed();
                self.view = View::Adding;
                self.focus = Stop::Address;
            }
            Stop::Change(i) => {
                self.clear_typed();
                self.choice = self.lines.get(i).map(|l| l.choice);
                self.view = View::Password(i);
                self.focus = Stop::Password;
            }
            Stop::Delete(i) => {
                self.show_dialog(Dialog::Delete(i));
                self.focus = Stop::DialogCancel;
            }
            Stop::OnDevice => self.choice = Some(PasswordChoice::PerDevice),
            Stop::OnAll => self.choice = Some(PasswordChoice::AccountWide),
            Stop::Add => {
                let Some(choice) = self.choice else { return Step::None };
                let (address, server) = (self.address.trim().to_string(), self.server.trim().to_string());
                if address.is_empty() || server.is_empty() || self.password.is_empty() {
                    self.status = Some("Fill in the address, the mail server and the password.".into());
                    return Step::None;
                }
                return Step::Add { address, server, password: self.password.clone(), choice };
            }
            Stop::Save => {
                let (View::Password(index), Some(choice)) = (self.view.clone(), self.choice) else { return Step::None };
                if self.password.is_empty() {
                    self.status = Some("Type the password.".into());
                    return Step::None;
                }
                return Step::SavePassword { index, password: self.password.clone(), choice };
            }
            Stop::Cancel => self.back_to_list(),
            Stop::DialogCancel => match self.dialog {
                Some(Dialog::Delete(i)) => self.deletion_cancelled(i),
                Some(Dialog::SetAside(_)) => return self.set_aside_cancelled(),
                _ => self.dialog_answered(),
            },
            Stop::SetAside => {
                if let View::Unopened(part) = self.view {
                    self.show_dialog(Dialog::SetAside(part));
                    self.focus = Stop::DialogCancel;
                }
            }
            // « Not now » changes nothing, and closes the form it is in.
            Stop::NotNow => return Step::Close,
            Stop::StartAgain => {
                if let Some(Dialog::SetAside(part)) = self.dialog.take() {
                    return Step::StartAgain(part);
                }
            }
            Stop::DialogDelete => {
                if let Some(Dialog::Delete(i)) = self.dialog.take() {
                    return Step::Delete(i);
                }
            }
            Stop::Refuse => {
                if let Some(Dialog::Authority(_)) = self.dialog.take() {
                    return Step::Refuse;
                }
            }
            Stop::Trust => {
                if let Some(Dialog::Authority(q)) = self.dialog.take() {
                    return Step::Trust(q);
                }
            }
            Stop::Reveal => self.revealed = !self.revealed,
            Stop::Close => {
                self.clear_typed();
                self.view = View::List;
                return Step::Close;
            }
            Stop::Address | Stop::Server | Stop::Password => {}
        }
        Step::None
    }

    /// A screen reader's action on one of the form's nodes (its id without the namespace).
    pub(crate) fn action(&mut self, local: u64, action: Action) -> Step {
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
        let Some((_, s)) = self.hits.iter().find(|(r, _)| r.contains(p)).cloned() else { return Step::None };
        if self.stops().contains(&s) {
            self.press(s)
        } else {
            Step::None
        }
    }

    /// The sentences the form says, before she adds, about the server she typed.
    fn says(&self) -> Vec<String> {
        let Some(server) = self.typed_server() else { return Vec::new() };
        let mut v = Vec::new();
        if self.facts.own_network {
            v.push(own_network(server));
            return v;
        }
        if !self.facts.provider_known {
            v.push(unknown_provider(server));
        }
        if !self.facts.pinned {
            v.push(authority_named_later(server));
        }
        v
    }

    fn line_words(l: &AccountLine) -> Vec<String> {
        let mut v = vec![l.address.clone(), format!("{}, port 993", l.server)];
        v.push(match l.choice {
            PasswordChoice::PerDevice => LINE_DEVICE.into(),
            PasswordChoice::AccountWide => LINE_ALL.into(),
        });
        v.push(match &l.authority {
            Some(a) => format!("Trusts {a}"),
            None => authority_named_later(&l.server),
        });
        if l.removed {
            v.push(REMOVED.into());
        }
        v.extend(l.trouble.clone());
        if l.folders_left_out {
            v.push(FOLDERS_LEFT_OUT.into());
        }
        v
    }

    /// The form's whole tree (the shell inlines it under [`ACCOUNT_FORM_NS`]): a dialog on top,
    /// alone, while one is shown; otherwise the form, a dialog named « Email accounts ».
    pub(crate) fn accessibility_tree(&self) -> TreeUpdate {
        let mut nodes: Vec<(NodeId, Node)> = Vec::new();
        let mut kids: Vec<NodeId> = Vec::new();
        let push = |nodes: &mut Vec<(NodeId, Node)>, kids: &mut Vec<NodeId>, id: u64, n: Node| {
            nodes.push((NodeId(id), n));
            kids.push(NodeId(id));
        };
        let mut dialog = Node::new(Role::Dialog);
        dialog.set_modal();
        match &self.dialog {
            Some(Dialog::Delete(i)) => {
                let l = self.lines.get(*i);
                let address = l.map(|l| l.address.as_str()).unwrap_or("");
                dialog.set_label(format!("Delete {address} on this device?"));
                for (id, w) in [ID_DIALOG_TEXT, ID_DIALOG_TEXT_2, ID_DIALOG_TEXT_3].into_iter().zip(delete_words(l.map(|l| l.choice))) {
                    push(&mut nodes, &mut kids, id, label(w));
                }
                push(&mut nodes, &mut kids, ID_DIALOG_CANCEL, button(CANCEL));
                push(&mut nodes, &mut kids, ID_DIALOG_DELETE, button(DELETE));
            }
            Some(Dialog::SetAside(part)) => {
                dialog.set_label(SET_ASIDE_QUESTION);
                push(&mut nodes, &mut kids, ID_DIALOG_TEXT, label(unopened_follows(*part)));
                push(&mut nodes, &mut kids, ID_DIALOG_TEXT_2, label(KEPT_BESIDE));
                push(&mut nodes, &mut kids, ID_DIALOG_CANCEL, button(CANCEL));
                push(&mut nodes, &mut kids, ID_START_AGAIN, button(START_AGAIN));
            }
            Some(Dialog::Authority(q)) => {
                dialog.set_label(authority_title(&q.server));
                push(&mut nodes, &mut kids, ID_DIALOG_TEXT, label(&format!("It presented {}.", q.presented)));
                push(&mut nodes, &mut kids, ID_DIALOG_TEXT_2, label(&format!("Expected: {}.", q.expected.join(", "))));
                push(&mut nodes, &mut kids, ID_REFUSE, button(REFUSE));
                push(&mut nodes, &mut kids, ID_TRUST, button(&trust_button(q)));
            }
            None => {
                dialog.set_label(TITLE);
                push(&mut nodes, &mut kids, ID_TITLE, label(TITLE));
                match &self.view {
                    View::Unopened(part) => {
                        push(&mut nodes, &mut kids, ID_SAYS, label(&unopened_sentence(*part)));
                        push(&mut nodes, &mut kids, ID_SET_ASIDE, button(SET_ASIDE));
                        push(&mut nodes, &mut kids, ID_NOT_NOW, button(NOT_NOW));
                    }
                    View::List => {
                        for (i, l) in self.lines.iter().enumerate() {
                            for (k, w) in Self::line_words(l).iter().enumerate() {
                                push(&mut nodes, &mut kids, ID_LINES + 10 * i as u64 + k as u64, label(w));
                            }
                            let first = if l.removed { ENTER_PASSWORD } else { CHANGE };
                            push(&mut nodes, &mut kids, stop_id(Stop::Change(i)), button(first));
                            push(&mut nodes, &mut kids, stop_id(Stop::Delete(i)), button(DELETE_HERE));
                        }
                        if self.lines.len() < 2 {
                            push(&mut nodes, &mut kids, ID_ADD_AN_ACCOUNT, button(ADD_AN_ACCOUNT));
                        }
                    }
                    View::Adding | View::Password(_) => {
                        if self.view == View::Adding {
                            let mut a = Node::new(Role::TextInput);
                            a.set_label(ADDRESS);
                            a.set_value(self.address.as_str());
                            push(&mut nodes, &mut kids, ID_ADDRESS, a);
                            let mut s = Node::new(Role::TextInput);
                            s.set_label(SERVER);
                            s.set_value(self.server.as_str());
                            push(&mut nodes, &mut kids, ID_SERVER, s);
                            push(&mut nodes, &mut kids, ID_PORT, label(PORT));
                        } else if let View::Password(i) = self.view {
                            if let Some(l) = self.lines.get(i) {
                                push(&mut nodes, &mut kids, ID_SAYS, label(&l.address));
                            }
                        }
                        let mut p = Node::new(Role::PasswordInput);
                        p.set_label(PASSWORD);
                        let n = self.password.chars().count();
                        p.set_value(if n == 0 { String::new() } else { format!("{n} characters") });
                        p.set_description(HINT);
                        push(&mut nodes, &mut kids, ID_PASSWORD, p);
                        push(&mut nodes, &mut kids, ID_REVEAL, button(if self.revealed { HIDE } else { SHOW }));
                        let mut group = Node::new(Role::RadioGroup);
                        group.set_label(GROUP);
                        let mut radios = Vec::new();
                        for (id, text, c) in [(ID_ON_DEVICE, ON_DEVICE, PasswordChoice::PerDevice), (ID_ON_ALL, ON_ALL, PasswordChoice::AccountWide)] {
                            let mut r = Node::new(Role::RadioButton);
                            r.set_label(text);
                            r.set_toggled(if self.choice == Some(c) { Toggled::True } else { Toggled::False });
                            r.add_action(Action::Click);
                            r.add_action(Action::Focus);
                            nodes.push((NodeId(id), r));
                            radios.push(NodeId(id));
                        }
                        group.set_children(radios);
                        push(&mut nodes, &mut kids, ID_GROUP, group);
                        if self.view == View::Adding {
                            for (k, w) in self.says().iter().enumerate() {
                                push(&mut nodes, &mut kids, ID_SAYS + 30 + k as u64, label(w));
                            }
                            push(&mut nodes, &mut kids, ID_ADD, button(ADD));
                        } else {
                            push(&mut nodes, &mut kids, ID_SAVE, button(SAVE_PASSWORD));
                            push(&mut nodes, &mut kids, ID_CANCEL, button(CANCEL));
                        }
                        let said = if self.choice.is_none() { Some(CHOOSE.to_string()) } else { self.status.clone() };
                        if let Some(said) = said {
                            let mut st = Node::new(Role::Status);
                            st.set_label(said.as_str());
                            st.set_live(Live::Polite);
                            push(&mut nodes, &mut kids, ID_STATUS, st);
                        }
                    }
                }
                if let View::Unopened(_) = self.view {
                    // CM29: the sentence and its two buttons, nothing else of the form.
                    dialog.set_children(kids);
                    nodes.insert(0, (NodeId(ID_DIALOG), dialog));
                    return TreeUpdate { nodes, tree: Some(Tree::new(NodeId(ID_DIALOG))), tree_id: TreeId::ROOT, focus: NodeId(stop_id(self.focus)) };
                }
                if self.view == View::List {
                    if let Some(said) = &self.status {
                        let mut st = Node::new(Role::Status);
                        st.set_label(said.as_str());
                        st.set_live(Live::Polite);
                        push(&mut nodes, &mut kids, ID_STATUS, st);
                    }
                }
                push(&mut nodes, &mut kids, ID_KEYS, label(KEYS));
                // Last, so a pointer can leave the form too (CM26).
                // CM30: drawn as an icon at the top right; in the tree and for Tab it stays last, named
                // « Close », its bounds the icon's.
                let mut close = button(CLOSE);
                if let Some(r) = self.close_rect {
                    close.set_bounds(accesskit::Rect { x0: r.x0, y0: r.y0, x1: r.x1, y1: r.y1 });
                }
                push(&mut nodes, &mut kids, ID_CLOSE, close);
            }
        }
        dialog.set_children(kids);
        // A dialog on top is a node of its own, new at each showing; the form keeps its id.
        let root = if self.dialog.is_some() { self.dialog_id } else { ID_DIALOG };
        nodes.insert(0, (NodeId(root), dialog));
        TreeUpdate {
            nodes,
            tree: Some(Tree::new(NodeId(root))),
            tree_id: TreeId::ROOT,
            focus: NodeId(stop_id(self.focus)),
        }
    }

    /// What the form draws now, or its dialog on top, laid out for a `w` by `h` window; the
    /// rectangles are kept for the pointer. `draw_comms_form` paints it.
    pub(crate) fn plan(&mut self, shaper: &mut TextShaper, w: f64, h: f64) -> Plan {
        let card_w = 620.0_f64.min(w - 40.0);
        let x0 = (w - card_w) / 2.0;
        let y0 = 60.0_f64.min(h * 0.1);
        let card = Rect::new(x0, y0, x0 + card_w, (h - 40.0).max(y0 + 200.0));
        // CM30: the close icon at the card's top right, its target 28 by 28, 12 pixels in, as the
        // desktop windows' cross stands; only over the form itself, never over a question on it.
        let icon = Rect::new(card.x1 - 12.0 - CLOSE_TARGET, card.y0 + 12.0, card.x1 - 12.0, card.y0 + 12.0 + CLOSE_TARGET);
        self.close_rect = (self.dialog.is_none() && !matches!(self.view, View::Unopened(_))).then_some(icon);
        let inner = (card_w - 40.0) as f32;
        let x = x0 + 20.0;
        let mut out = Plan { card, items: Vec::new() };
        let mut y = y0 + 20.0;
        let mut hits: Vec<(Rect, Stop)> = Vec::new();
        let focus = self.focus;
        let text = |out: &mut Plan, shaper: &mut TextShaper, s: &str, size: f32, y: &mut f64, kind: TextKind| {
            let l: Layout<Brush> = shaper.shape(s, inner, size);
            let at = Point::new(x, *y);
            *y += l.height() as f64 + 8.0;
            out.items.push(Drawn::Text { layout: l, at, kind });
        };
        let btn = |out: &mut Plan, shaper: &mut TextShaper, s: &str, stop: Stop, y: &mut f64, hits: &mut Vec<(Rect, Stop)>| {
            let l: Layout<Brush> = shaper.shape(s, inner, 13.0);
            let rect = Rect::new(x, *y, x + l.width() as f64 + 24.0, *y + l.height() as f64 + 12.0);
            hits.push((rect, stop));
            *y = rect.y1 + 8.0;
            out.items.push(Drawn::Button { rect, label: l, focused: stop == focus });
        };
        let field = |out: &mut Plan, shaper: &mut TextShaper, name: &str, shown: &str, stop: Stop, y: &mut f64, hits: &mut Vec<(Rect, Stop)>| {
            let l: Layout<Brush> = shaper.shape(name, inner, 12.0);
            out.items.push(Drawn::Text { layout: l.clone(), at: Point::new(x, *y), kind: TextKind::Dim });
            *y += l.height() as f64 + 4.0;
            let rect = Rect::new(x, *y, x + card_w - 40.0, *y + 30.0);
            let v: Layout<Brush> = shaper.shape(shown, inner - 16.0, 13.0);
            hits.push((rect, stop));
            *y = rect.y1 + 10.0;
            out.items.push(Drawn::Field { rect, text: v, focused: stop == focus });
        };
        match self.dialog.clone() {
            Some(Dialog::Delete(i)) => {
                let l = self.lines.get(i).cloned();
                let address = l.as_ref().map(|l| l.address.clone()).unwrap_or_default();
                text(&mut out, shaper, &format!("Delete {address} on this device?"), 17.0, &mut y, TextKind::Title);
                for w in delete_words(l.map(|l| l.choice)) {
                    text(&mut out, shaper, w, 13.0, &mut y, TextKind::Body);
                }
                btn(&mut out, shaper, CANCEL, Stop::DialogCancel, &mut y, &mut hits);
                btn(&mut out, shaper, DELETE, Stop::DialogDelete, &mut y, &mut hits);
            }
            Some(Dialog::SetAside(part)) => {
                text(&mut out, shaper, SET_ASIDE_QUESTION, 17.0, &mut y, TextKind::Title);
                text(&mut out, shaper, unopened_follows(part), 13.0, &mut y, TextKind::Body);
                text(&mut out, shaper, KEPT_BESIDE, 13.0, &mut y, TextKind::Body);
                btn(&mut out, shaper, CANCEL, Stop::DialogCancel, &mut y, &mut hits);
                btn(&mut out, shaper, START_AGAIN, Stop::StartAgain, &mut y, &mut hits);
            }
            Some(Dialog::Authority(q)) => {
                text(&mut out, shaper, &authority_title(&q.server), 17.0, &mut y, TextKind::Title);
                text(&mut out, shaper, &format!("It presented {}.", q.presented), 13.0, &mut y, TextKind::Body);
                text(&mut out, shaper, &format!("Expected: {}.", q.expected.join(", ")), 13.0, &mut y, TextKind::Body);
                btn(&mut out, shaper, REFUSE, Stop::Refuse, &mut y, &mut hits);
                btn(&mut out, shaper, &trust_button(&q), Stop::Trust, &mut y, &mut hits);
            }
            None => {
                text(&mut out, shaper, TITLE, 17.0, &mut y, TextKind::Title);
                if let View::Unopened(part) = self.view {
                    text(&mut out, shaper, &unopened_sentence(part), 13.0, &mut y, TextKind::Body);
                    btn(&mut out, shaper, SET_ASIDE, Stop::SetAside, &mut y, &mut hits);
                    btn(&mut out, shaper, NOT_NOW, Stop::NotNow, &mut y, &mut hits);
                    self.hits = hits;
                    return out;
                }
                match self.view.clone() {
                    View::List => {
                        for (i, l) in self.lines.clone().iter().enumerate() {
                            for wds in Self::line_words(l) {
                                text(&mut out, shaper, &wds, 13.0, &mut y, TextKind::Body);
                            }
                            let first = if l.removed { ENTER_PASSWORD } else { CHANGE };
                            btn(&mut out, shaper, first, Stop::Change(i), &mut y, &mut hits);
                            btn(&mut out, shaper, DELETE_HERE, Stop::Delete(i), &mut y, &mut hits);
                        }
                        if self.lines.len() < 2 {
                            btn(&mut out, shaper, ADD_AN_ACCOUNT, Stop::AddAnAccount, &mut y, &mut hits);
                        }
                    }
                    view => {
                        if view == View::Adding {
                            field(&mut out, shaper, ADDRESS, &self.address.clone(), Stop::Address, &mut y, &mut hits);
                            field(&mut out, shaper, SERVER, &self.server.clone(), Stop::Server, &mut y, &mut hits);
                            text(&mut out, shaper, PORT, 12.0, &mut y, TextKind::Dim);
                        } else if let View::Password(i) = view {
                            if let Some(l) = self.lines.get(i).cloned() {
                                text(&mut out, shaper, &l.address, 13.0, &mut y, TextKind::Body);
                            }
                        }
                        let shown = if self.revealed { self.password.clone() } else { "\u{2022}".repeat(self.password.chars().count()) };
                        field(&mut out, shaper, PASSWORD, &shown, Stop::Password, &mut y, &mut hits);
                        text(&mut out, shaper, HINT, 12.0, &mut y, TextKind::Dim);
                        btn(&mut out, shaper, if self.revealed { HIDE } else { SHOW }, Stop::Reveal, &mut y, &mut hits);
                        text(&mut out, shaper, GROUP, 12.0, &mut y, TextKind::Dim);
                        for (stop, words, c) in [(Stop::OnDevice, ON_DEVICE, PasswordChoice::PerDevice), (Stop::OnAll, ON_ALL, PasswordChoice::AccountWide)] {
                            let l: Layout<Brush> = shaper.shape(words, inner - 24.0, 13.0);
                            let rect = Rect::new(x, y, x + card_w - 40.0, y + (l.height() as f64).max(18.0));
                            hits.push((rect, stop));
                            out.items.push(Drawn::Radio { centre: Point::new(x + 8.0, y + 9.0), label: l, label_at: Point::new(x + 22.0, y), checked: self.choice == Some(c), focused: stop == focus });
                            y = rect.y1 + 8.0;
                        }
                        if view == View::Adding {
                            for wds in self.says() {
                                text(&mut out, shaper, &wds, 12.5, &mut y, TextKind::Body);
                            }
                            btn(&mut out, shaper, ADD, Stop::Add, &mut y, &mut hits);
                        } else {
                            btn(&mut out, shaper, SAVE_PASSWORD, Stop::Save, &mut y, &mut hits);
                            btn(&mut out, shaper, CANCEL, Stop::Cancel, &mut y, &mut hits);
                        }
                        if self.choice.is_none() {
                            text(&mut out, shaper, CHOOSE, 12.5, &mut y, TextKind::Dim);
                        }
                    }
                }
                if let Some(st) = self.status.clone() {
                    text(&mut out, shaper, &st, 12.5, &mut y, TextKind::Status);
                }
                text(&mut out, shaper, KEYS, 11.5, &mut y, TextKind::Dim);
                if let Some(rect) = self.close_rect {
                    hits.push((rect, Stop::Close));
                    out.items.push(Drawn::CloseIcon { rect, focused: focus == Stop::Close });
                }
            }
        }
        self.hits = hits;
        out
    }
}

/// What the form draws, laid out (`AccountForm::plan`), for `draw_comms_form` to paint.
pub(crate) struct Plan {
    pub(crate) card: Rect,
    pub(crate) items: Vec<Drawn>,
}

/// The kinds of text the form draws.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TextKind {
    Title,
    Body,
    Dim,
    /// The form's status, said in the colour of an outcome.
    Status,
}

/// One thing the form draws.
pub(crate) enum Drawn {
    Text { layout: Layout<Brush>, at: Point, kind: TextKind },
    Field { rect: Rect, text: Layout<Brush>, focused: bool },
    Radio { centre: Point, label: Layout<Brush>, label_at: Point, checked: bool, focused: bool },
    Button { rect: Rect, label: Layout<Brush>, focused: bool },
    /// CM30: the close icon, a cross in its target.
    CloseIcon { rect: Rect, focused: bool },
}

/// CM30: the close icon's target, on each side (WCAG 2.5.8 asks 24 or more).
const CLOSE_TARGET: f64 = 28.0;
