//! **The account form's two dialogs are new windows to a screen reader** (spec ch. 13, C-COMMS,
//! CM26: « Deleting on this device asks first, in a dialog of the kind of SQ1 (ch. 12), named
//! « Delete {address} on this device? » », « A new authority (LG4) is a dialog of the kind of SQ1:
//! the title « {server} presented another authority » », « The two dialogs are in the tree as SQ1
//! asks, and on top, alone (SQ2) »; ch. 12, C-SAY, SY5: « In the tree: the title is the name of one
//! node of the window's branch, and in the frame that adds the window the focus is already where it
//! starts »; SY2: a node's id comes from what it is).
//!
//! **Why these tests** (the project owner's pass with Narrator on v0.0.14's first candidate,
//! 2026-12-04): the dialog « Delete {address} on this device? » opened and Narrator read its buttons,
//! not its question. The form gave its dialogs the node of its own dialog, « Email accounts », with
//! another name and other children: to a screen reader no window opened, the focus only moved to a
//! button inside the same container. The shell's other questions (the action confirmation, the
//! injection prompt, unsaved edits, the notices) add a new dialog node each time they are shown,
//! named by their question, with the focus inside it from that frame: that is what makes them heard
//! whole.
//!
//! **What is held here**, for each of the two dialogs, through the shell's tree as a screen reader
//! receives it, the dialogs opened and answered as she does (a screen reader's Click, Escape):
//! 1. when it opens, the tree holds a modal dialog node (role `Dialog` or `AlertDialog`) that is not
//!    the form's dialog node (another id than the node « Email accounts » had), named by the dialog's
//!    question or title, that name on one node only of its branch, with its texts and its buttons as
//!    its children;
//! 2. in the frame that shows it, its node is added (its id was not in the tree the frame before),
//!    and the focus is already inside it, on the button the form starts on (« Cancel » for the
//!    deletion, « Refuse » for a new authority: CM26's words);
//! 3. answered (Cancel, Escape, Refuse) and opened again, it is again a new node, with an id none of
//!    its earlier showings had, so a screen reader announces it again;
//! 4. when it closes over the open form, the form's dialog « Email accounts » is back, the focus is on
//!    one of the form's buttons, and the closed dialog's node has left the tree.
//!
//! And that nothing else changes: while no dialog is shown, the form's own dialog node is named
//! « Email accounts » and keeps its id from frame to frame (SY2), also after a dialog was shown.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - « The frame that adds it »: the first tree the shell builds after the gesture that opens it (a
//!   screen reader's Click on « Delete on this device », or the host putting a new authority's
//!   question), each tree built after one `build_scene`, as the shell builds one per frame.
//! - « Its texts and buttons as its children »: the dialog node's own children hold its buttons, in
//!   the order drawn, and at least one label carrying its text.
//! - Where the focus returns when a dialog closes over the form: the contract does not say. The form
//!   today puts it on the first of its stops (the first account's « Change password »); these tests
//!   hold only that it is on one of the form's buttons, inside the form's dialog.
//! - The form's node keeping its id across a dialog shown and answered is not held: whether the form,
//!   coming back, should be announced again as a window is not settled by the contract.
//!
//! **Not held here:** what Narrator says (« in the tree, not heard », ch. 12; the release's pass
//! lists it), and the deletion dialog's sentences word for word (held by `c_comms_l4c_tests.rs`).
//!
//! **The seams** are `c_comms_l4c_tests.rs`'s (`App::mail_authority_question`,
//! `AuthorityQuestion::new`, `App::mail_account_form_open`, the gate's recording resolver) and the
//! shell's own (`App::build_a11y_tree`, `App::a11y_action`, `App::key_pressed`); nothing new is
//! assumed of the code.
//!
//! **Each test is one launch of this binary in a child process, on a temporary profile of its own**
//! (`SOVEREIGN_DATA_DIR`), as `c_comms_l4c_tests.rs` does: an account added in the form lives in the
//! persona's area of the data directory.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::sync::Arc;

use accesskit::{Action, ActionRequest, NodeId, Role as AkRole, TreeId, TreeUpdate};
use sovereign_ai::docs_host::testing;
use sovereign_comms::gate::{AuthorityQuestion, GateConfig};
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::GraphDB;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::c_comms_l4c_tests::{add_account, close_form, frames, Asked, Recording, ON_DEVICE};
use super::first_run_tests::{is_button, launch, profile, shut_runtime, CHILD_VAR, H, W};
use super::App;

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= the contract's words

const TITLE: &str = "Email accounts";
const DELETE_HERE: &str = "Delete on this device";
const CANCEL: &str = "Cancel";
const DELETE: &str = "Delete";
const REFUSE: &str = "Refuse";

/// CM26's words for the deletion dialog (the contract's, with « Nothing changes on the server. »
/// added by the project owner's decision of 2026-12-04).
const DELETE_WHAT_GOES: &str = "Its messages, their originals and its folders' place on this device are deleted, with the contacts and conversations that only its messages name.";
const DELETE_PASSWORD_HERE: &str = "Its password on this device is deleted.";
const DELETE_PASSWORD_EVERYWHERE: &str = "Its password is removed from all your devices; the others will ask for it again.";
const DELETE_SERVER: &str = "Nothing changes on the server.";
/// The form's choice of keeping the password for the account on all her devices (its radio's label).
const ON_ALL_DEVICES: &str = "On all my devices (encrypted, it travels with your other data)";

fn delete_question(address: &str) -> String {
    format!("Delete {address} on this device?")
}

fn authority_title(server: &str) -> String {
    format!("{server} presented another authority")
}

// ======================================================================= fixtures

const ADA: &str = "ada@one.example";
const ADA_SERVER: &str = "imap.one.example";
const PRESENTED: &str = "Zebra Test Root CA";
const EXPECTED: &str = "ISRG Root X1";

fn question(server: &str) -> AuthorityQuestion {
    AuthorityQuestion::new(
        server.to_string(),
        PRESENTED.to_string(),
        vec![EXPECTED.to_string(), "ISRG Root X2".to_string()],
        vec![0x30, 0x03, 0x02, 0x01, 0x00],
    )
}

fn done(mut app: App) {
    shut_runtime(&mut app);
    std::mem::forget(app);
}

/// A shell unlocked as the primary persona on an encrypted in-memory store, mail switched on, its
/// gate's resolver recording (nothing reaches a network): the persona's mail host installed.
fn unlocked_with_mail(tag: &str) -> App {
    let mut app = App::new();
    app.test_view = Some((W, H));
    let store: Arc<EncryptedGraphDB> = app.rt.block_on(testing::encrypted_memory_store(tag));
    app.account_key = Some(testing::account_key());
    app.db = Some(store.clone() as Arc<dyn GraphDB>);
    app.persona = Some(sovereign_core::auth::PersonaKind::Primary);
    app.install_document_service(store);
    if let Some(task) = app.migration_task.take() {
        let _ = app.rt.block_on(task);
    }
    app.wizard = None;
    app.locked = false;
    app.load_workspace_now();
    frames(&mut app, 3);
    app.notice = None;
    app.delete_notice = None;
    app.windows.clear();
    let asked = Asked::default();
    let a = asked.clone();
    app.mail_gate_config = Arc::new(move || GateConfig { resolver: Arc::new(Recording(a.clone())), ..GateConfig::builtin() });
    app.mail_switch = true;
    app.install_mail_host();
    assert!(app.mail_host_installed(), "setup: mail is on, the persona's mail host is installed");
    frames(&mut app, 2);
    app
}

/// The form open on its list, with one account (ADA, its password on this device).
fn form_with_one_account(tag: &str) -> App {
    let mut app = unlocked_with_mail(tag);
    add_account(&mut app, ADA, ADA_SERVER, ON_DEVICE);
    assert!(app.mail_account_form_open(), "setup: the form is open on its list after adding");
    app
}

// ======================================================================= the tree, frame by frame

/// One tree, as the shell builds it in one frame.
struct T {
    up: TreeUpdate,
}

impl T {
    /// The next frame: one `build_scene`, then the tree the shell gives the adapter.
    fn next(app: &mut App) -> T {
        app.build_scene(W, H);
        T { up: app.build_a11y_tree() }
    }
    fn node(&self, id: NodeId) -> Option<&accesskit::Node> {
        self.up.nodes.iter().find(|(i, _)| *i == id).map(|(_, n)| n)
    }
    /// Whether a node of that id is in this tree.
    fn has(&self, id: NodeId) -> bool {
        self.node(id).is_some()
    }
    fn spoken(&self, id: NodeId) -> String {
        crate::a11y_spoken::spoken_name(&self.up.nodes, id)
    }
    fn root(&self) -> NodeId {
        self.up.tree.as_ref().map(|t| t.root).unwrap_or(NodeId(0))
    }
    /// `from` and every node under it, in document order.
    fn under(&self, from: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut stack = vec![from];
        while let Some(id) = stack.pop() {
            if out.contains(&id) {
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
    fn reachable(&self) -> Vec<NodeId> {
        self.under(self.root())
    }
    fn role(&self, id: NodeId) -> AkRole {
        self.node(id).map(|n| n.role()).unwrap_or(AkRole::Unknown)
    }
    fn is_dialog(&self, id: NodeId) -> bool {
        matches!(self.role(id), AkRole::Dialog | AkRole::AlertDialog) && self.node(id).is_some_and(|n| n.is_modal())
    }
    /// The modal dialogs reachable in the tree, by their spoken names.
    fn dialogs(&self) -> Vec<(NodeId, String)> {
        self.reachable().into_iter().filter(|id| self.is_dialog(*id)).map(|id| (id, self.spoken(id))).collect()
    }
    fn dialog_named(&self, name: &str) -> Option<NodeId> {
        self.dialogs().into_iter().find(|(_, n)| n == name).map(|(id, _)| id)
    }
    fn form(&self) -> Option<NodeId> {
        self.dialog_named(TITLE)
    }
    fn button(&self, scope: NodeId, name: &str) -> Option<NodeId> {
        self.under(scope).into_iter().find(|id| is_button(self.role(*id)) && self.spoken(*id) == name)
    }
    /// Every string of a branch: spoken names, labels, values.
    fn says(&self, scope: NodeId, text: &str) -> bool {
        self.under(scope).into_iter().any(|id| {
            self.spoken(id).contains(text)
                || self.node(id).is_some_and(|n| n.label().is_some_and(|s| s.contains(text)) || n.value().is_some_and(|s| s.contains(text)))
        })
    }
    /// The nodes of a branch whose spoken name holds `text`.
    fn named_holding(&self, scope: NodeId, text: &str) -> Vec<NodeId> {
        self.under(scope).into_iter().filter(|id| self.spoken(*id).contains(text)).collect()
    }
    fn dump(&self) -> String {
        let mut s = format!("focus: {:?} ({:?})\n", self.up.focus, self.spoken(self.up.focus));
        for id in self.reachable() {
            let n = self.node(id).unwrap();
            s.push_str(&format!("{id:?} {:?} {:?} value={:?} modal={}\n", n.role(), self.spoken(id), n.value(), n.is_modal()));
        }
        s
    }
}

/// The form's dialog node, « Email accounts », in this tree.
fn form_id(t: &T, when: &str) -> NodeId {
    t.form().unwrap_or_else(|| panic!("setup: {when}, the form is in the tree, a dialog named « {TITLE} »:\n{}", t.dump()))
}

// ======================================================================= gestures, one frame after each

/// A screen reader's action, and nothing else before the next frame.
fn sr(app: &mut App, id: NodeId, action: Action) {
    app.a11y_action(ActionRequest { action, target_tree: TreeId::ROOT, target_node: id, data: None });
}

fn key(app: &mut App, k: NamedKey) {
    app.key_pressed(&Key::Named(k), None, ModifiersState::empty());
}

/// The frame before and the frame after a screen reader's Click on the account's « Delete on this
/// device ».
fn open_delete(app: &mut App) -> (T, T) {
    frames(app, 1);
    let before = T::next(app);
    let f = form_id(&before, "before « Delete on this device »");
    let b = before
        .button(f, DELETE_HERE)
        .unwrap_or_else(|| panic!("setup: the account's line has « {DELETE_HERE} »:\n{}", before.dump()));
    sr(app, b, Action::Click);
    let after = T::next(app);
    (before, after)
}

/// The frame before and the frame after the host puts a new authority's question (LG4).
fn ask_authority(app: &mut App) -> (T, T) {
    frames(app, 1);
    let before = T::next(app);
    app.mail_authority_question(question(ADA_SERVER));
    let after = T::next(app);
    (before, after)
}

/// The dialog named `name` in `t`, or a failure that shows the tree.
fn dialog(t: &T, name: &str) -> NodeId {
    t.dialog_named(name).unwrap_or_else(|| panic!("a modal dialog named « {name} » is in the tree:\n{}", t.dump()))
}

/// SY5 for the frame that shows a dialog: its node is added in that frame, and the focus is already
/// inside it, on `starts_on`.
fn added_with_focus(before: &T, after: &T, d: NodeId, starts_on: &str, what: &str) {
    assert!(
        !before.has(d),
        "SY5: the frame that shows {what} adds its node; its id {d:?} was already in the tree the frame before, as {:?} « {} », \
         so to a screen reader no window opened.\n--- before\n{}--- after\n{}",
        before.role(d),
        before.spoken(d),
        before.dump(),
        after.dump()
    );
    assert!(
        after.under(d).contains(&after.up.focus),
        "SY5: in the frame that adds {what}, the focus is already inside it:\n{}",
        after.dump()
    );
    assert_eq!(after.spoken(after.up.focus), starts_on, "CM26: the focus starts on « {starts_on} » in {what}:\n{}", after.dump());
}

/// A dialog answered over the open form: the form back, the focus on one of its buttons, the
/// dialog's node gone.
fn form_back(t: &T, closed: NodeId, name: &str, how: &str) {
    let f = t.form().unwrap_or_else(|| panic!("{how}: the form's dialog « {TITLE} » is back in the tree:\n{}", t.dump()));
    assert!(t.dialog_named(name).is_none(), "{how}: no dialog named « {name} » is left:\n{}", t.dump());
    assert!(
        t.under(f).contains(&t.up.focus) && is_button(t.role(t.up.focus)),
        "{how}: the focus returns inside the form, on one of its buttons:\n{}",
        t.dump()
    );
    assert!(
        !t.has(closed),
        "{how}: the dialog's node ({closed:?}) leaves the tree with it; it is still there, as {:?} « {} »:\n{}",
        t.role(closed),
        t.spoken(closed),
        t.dump()
    );
}

// ======================================================================= the launches

macro_rules! launched {
    ($($name:ident),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                let p = profile();
                launch(module(), stringify!($name), p.path());
            }
        )*

        /// One launch, run by its parent test in a child process on a profile of its own.
        #[test]
        #[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
        fn child_entry() {
            let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
            match scenario.as_str() {
                $(stringify!($name) => scenarios::$name(),)*
                other => panic!("unknown scenario {other}"),
            }
        }
    };
}

launched!(
    deleting_opens_a_dialog_node_of_its_own_named_by_its_question,
    deleting_adds_its_dialog_with_the_focus_on_cancel_in_the_frame_that_shows_it,
    deleting_opened_again_after_cancel_or_escape_is_a_new_dialog_node_each_time,
    deleting_answered_brings_back_the_form_with_the_focus_on_the_button_that_opened_it,
    deleting_says_what_goes_and_that_the_password_on_this_device_goes,
    deleting_says_what_goes_and_that_the_password_goes_from_all_devices,
    a_new_authority_over_the_form_is_a_dialog_node_of_its_own_named_by_its_title,
    a_new_authority_adds_its_dialog_with_the_focus_on_refuse_in_the_frame_that_shows_it,
    a_new_authority_asked_again_after_an_answer_is_a_new_dialog_node_each_time,
    a_new_authority_answered_over_the_form_brings_back_the_form_with_the_focus_on_one_of_its_buttons,
    the_forms_own_node_keeps_its_name_and_its_id_while_no_dialog_is_shown,
);

mod scenarios {
    use super::*;

    // =================================================================== deleting on this device

    /// CM26: « Deleting on this device asks first, in a dialog of the kind of SQ1 (ch. 12), named
    /// « Delete {address} on this device? » […] Its buttons are « Cancel » and « Delete » »; SQ2: on
    /// top, alone; SY5: the title is the name of one node of the window's branch. The dialog is a
    /// node of its own, not the form's dialog node renamed.
    pub(super) fn deleting_opens_a_dialog_node_of_its_own_named_by_its_question() {
        let mut app = form_with_one_account("dialogs-delete-own-node");
        let (before, t) = open_delete(&mut app);
        let form = form_id(&before, "before the deletion is asked");
        let q = delete_question(ADA);
        let d = dialog(&t, &q);
        assert_ne!(
            d,
            form,
            "the dialog « {q} » is a node of its own, not the form's dialog node « {TITLE} » ({form:?}) renamed:\n{}",
            t.dump()
        );
        assert!(t.form().is_none(), "SQ2: on top, alone: the form's dialog leaves the tree:\n{}", t.dump());
        assert_eq!(t.dialogs().len(), 1, "one dialog in the tree:\n{}", t.dump());
        let named = t.named_holding(d, &q);
        assert_eq!(named, vec![d], "SY5: the question is the name of one node of the dialog's branch, the dialog itself:\n{}", t.dump());
        let children: Vec<NodeId> = t.node(d).map(|n| n.children().to_vec()).unwrap_or_default();
        let child_buttons: Vec<String> = children.iter().filter(|c| is_button(t.role(**c))).map(|c| t.spoken(*c)).collect();
        assert_eq!(child_buttons, vec![CANCEL.to_string(), DELETE.into()], "its buttons, its own children, « {CANCEL} » then « {DELETE} »:\n{}", t.dump());
        assert!(
            children.iter().any(|c| t.role(*c) == AkRole::Label && !t.spoken(*c).trim().is_empty()),
            "its text is a label among its own children:\n{}",
            t.dump()
        );
        done(app);
    }

    /// SY5: « in the frame that adds the window the focus is already where it starts »; CM26: « the
    /// focus starts on « Cancel » ».
    pub(super) fn deleting_adds_its_dialog_with_the_focus_on_cancel_in_the_frame_that_shows_it() {
        let mut app = form_with_one_account("dialogs-delete-first-frame");
        let (before, after) = open_delete(&mut app);
        let q = delete_question(ADA);
        let d = dialog(&after, &q);
        added_with_focus(&before, &after, d, CANCEL, &format!("the dialog « {q} »"));
        done(app);
    }

    /// SY5, SY2: shown again, the dialog is a window again: after « Cancel », then after Escape, it
    /// opens as a node none of its earlier showings had, added in the frame that shows it, the
    /// focus on « Cancel ».
    pub(super) fn deleting_opened_again_after_cancel_or_escape_is_a_new_dialog_node_each_time() {
        let mut app = form_with_one_account("dialogs-delete-again");
        let q = delete_question(ADA);

        let (_, t) = open_delete(&mut app);
        let first = dialog(&t, &q);
        let cancel = t.button(first, CANCEL).unwrap_or_else(|| panic!("« {CANCEL} » in the dialog:\n{}", t.dump()));
        sr(&mut app, cancel, Action::Click);
        frames(&mut app, 2);
        let t = T::next(&mut app);
        assert!(t.dialog_named(&q).is_none(), "« {CANCEL} » closes the dialog:\n{}", t.dump());

        let (before, t) = open_delete(&mut app);
        let second = dialog(&t, &q);
        assert_ne!(second, first, "opened again after « {CANCEL} », the dialog is a new node, another id than its first showing:\n{}", t.dump());
        added_with_focus(&before, &t, second, CANCEL, &format!("the dialog « {q} » opened again"));

        key(&mut app, NamedKey::Escape);
        frames(&mut app, 2);
        let t = T::next(&mut app);
        assert!(t.dialog_named(&q).is_none(), "Escape cancels the dialog:\n{}", t.dump());

        let (before, t) = open_delete(&mut app);
        let third = dialog(&t, &q);
        assert!(
            third != first && third != second,
            "opened again after Escape, the dialog is a new node, an id none of its showings had ({first:?}, {second:?}); it is {third:?}:\n{}",
            t.dump()
        );
        added_with_focus(&before, &t, third, CANCEL, &format!("the dialog « {q} » opened a third time"));
        done(app);
    }

    /// The deletion answered by « Cancel », then by Escape: the form's dialog « Email accounts » is
    /// back, the deletion's node is gone from the tree, and the focus is on the « Delete on this
    /// device » that opened the dialog, so a screen reader resumes where it was (decided by the
    /// project owner, 2026-12-04).
    pub(super) fn deleting_answered_brings_back_the_form_with_the_focus_on_the_button_that_opened_it() {
        let mut app = form_with_one_account("dialogs-delete-back");
        let q = delete_question(ADA);

        let (_, t) = open_delete(&mut app);
        let d = dialog(&t, &q);
        let cancel = t.button(d, CANCEL).unwrap_or_else(|| panic!("« {CANCEL} » in the dialog:\n{}", t.dump()));
        sr(&mut app, cancel, Action::Click);
        let t = T::next(&mut app);
        form_back(&t, d, &q, &format!("« {CANCEL} »"));
        focus_on_the_opener(&t, &format!("« {CANCEL} »"));

        let (_, t) = open_delete(&mut app);
        let d = dialog(&t, &q);
        key(&mut app, NamedKey::Escape);
        let t = T::next(&mut app);
        form_back(&t, d, &q, "Escape");
        focus_on_the_opener(&t, "Escape");
        done(app);
    }

    /// CM26: the deletion dialog says, as its texts in this order, what goes on this device, what
    /// becomes of the password, and that nothing changes on the server; the password kept on this
    /// device only (decided by the project owner, 2026-12-04: the contract's words, and the server's
    /// sentence added).
    pub(super) fn deleting_says_what_goes_and_that_the_password_on_this_device_goes() {
        let mut app = form_with_one_account("dialogs-delete-words-device");
        let (_, t) = open_delete(&mut app);
        let d = dialog(&t, &delete_question(ADA));
        assert_eq!(
            dialog_texts(&t, d),
            vec![DELETE_WHAT_GOES.to_string(), DELETE_PASSWORD_HERE.to_string(), DELETE_SERVER.to_string()],
            "CM26: the deletion dialog's words, the password kept on this device only:\n{}",
            t.dump()
        );
        done(app);
    }

    /// CM26, as above, the password kept for the account on all her devices.
    pub(super) fn deleting_says_what_goes_and_that_the_password_goes_from_all_devices() {
        let mut app = unlocked_with_mail("dialogs-delete-words-all");
        add_account(&mut app, ADA, ADA_SERVER, ON_ALL_DEVICES);
        assert!(app.mail_account_form_open(), "setup: the form is open on its list after adding");
        let (_, t) = open_delete(&mut app);
        let d = dialog(&t, &delete_question(ADA));
        assert_eq!(
            dialog_texts(&t, d),
            vec![DELETE_WHAT_GOES.to_string(), DELETE_PASSWORD_EVERYWHERE.to_string(), DELETE_SERVER.to_string()],
            "CM26: the deletion dialog's words, the password kept on all her devices:\n{}",
            t.dump()
        );
        done(app);
    }

    /// The spoken texts of a dialog's own label children, in order.
    fn dialog_texts(t: &T, d: NodeId) -> Vec<String> {
        let children: Vec<NodeId> = t.node(d).map(|n| n.children().to_vec()).unwrap_or_default();
        children.into_iter().filter(|c| t.role(*c) == AkRole::Label).map(|c| t.spoken(c)).collect()
    }

    /// The focus is on the form's « Delete on this device », the button that opened the dialog (the
    /// form holds one account here, so one such button).
    fn focus_on_the_opener(t: &T, how: &str) {
        let f = t.form().unwrap_or_else(|| panic!("{how}: the form is back:\n{}", t.dump()));
        let opener = t
            .button(f, DELETE_HERE)
            .unwrap_or_else(|| panic!("{how}: the account's « {DELETE_HERE} » is in the form:\n{}", t.dump()));
        assert_eq!(
            t.up.focus,
            opener,
            "{how}: the focus returns to « {DELETE_HERE} », the button that opened the dialog (decided by the project owner, 2026-12-04); it is on « {} »:\n{}",
            t.spoken(t.up.focus),
            t.dump()
        );
    }

    // =================================================================== a new authority (LG4)

    /// CM26 (LG4): « A new authority is a dialog of the kind of SQ1: the title « {server} presented
    /// another authority », the authority presented and the one expected, and the buttons « Refuse »
    /// and « Trust {authority} for {server} » »; on top of the open form, alone (SQ2); SY5: its title
    /// is the name of one node of its branch. A node of its own, not the form's dialog node renamed.
    pub(super) fn a_new_authority_over_the_form_is_a_dialog_node_of_its_own_named_by_its_title() {
        let mut app = form_with_one_account("dialogs-authority-own-node");
        let (before, t) = ask_authority(&mut app);
        let form = form_id(&before, "before the question is put");
        let title = authority_title(ADA_SERVER);
        let d = dialog(&t, &title);
        assert_ne!(
            d,
            form,
            "the dialog « {title} » is a node of its own, not the form's dialog node « {TITLE} » ({form:?}) renamed:\n{}",
            t.dump()
        );
        assert!(t.form().is_none(), "SQ2: on top, alone: the form's dialog leaves the tree:\n{}", t.dump());
        assert_eq!(t.dialogs().len(), 1, "one dialog in the tree:\n{}", t.dump());
        let named = t.named_holding(d, &title);
        assert_eq!(named, vec![d], "SY5: the title is the name of one node of the dialog's branch, the dialog itself:\n{}", t.dump());
        let children: Vec<NodeId> = t.node(d).map(|n| n.children().to_vec()).unwrap_or_default();
        let child_buttons: Vec<String> = children.iter().filter(|c| is_button(t.role(**c))).map(|c| t.spoken(*c)).collect();
        assert_eq!(child_buttons.len(), 2, "its two buttons are its own children:\n{}", t.dump());
        assert_eq!(child_buttons[0], REFUSE, "« {REFUSE} » first:\n{}", t.dump());
        assert!(
            children.iter().any(|c| t.role(*c) == AkRole::Label && t.says(*c, PRESENTED)),
            "the authority presented is a label among its own children:\n{}",
            t.dump()
        );
        assert!(
            children.iter().any(|c| t.role(*c) == AkRole::Label && t.says(*c, EXPECTED)),
            "the one expected is a label among its own children:\n{}",
            t.dump()
        );
        done(app);
    }

    /// SY5 and CM26: « the focus starts on « Refuse » », already in the frame that adds the dialog;
    /// asked with the form closed, then over the open form.
    pub(super) fn a_new_authority_adds_its_dialog_with_the_focus_on_refuse_in_the_frame_that_shows_it() {
        let mut app = form_with_one_account("dialogs-authority-first-frame");
        let title = authority_title(ADA_SERVER);

        close_form(&mut app);
        let (before, after) = ask_authority(&mut app);
        let d = dialog(&after, &title);
        added_with_focus(&before, &after, d, REFUSE, &format!("the dialog « {title} », asked with the form closed"));
        key(&mut app, NamedKey::Escape);
        frames(&mut app, 3);

        app.key_pressed(&Key::Character("e".into()), Some("e"), ModifiersState::empty());
        frames(&mut app, 2);
        assert!(app.mail_account_form_open(), "setup: `e` opens the form again");
        let (before, after) = ask_authority(&mut app);
        let d = dialog(&after, &title);
        added_with_focus(&before, &after, d, REFUSE, &format!("the dialog « {title} », asked over the open form"));
        done(app);
    }

    /// SY5, SY2: asked again after her answer, the question is a window again: a node none of its
    /// earlier showings had, added in the frame that shows it. With the form closed (Escape refuses),
    /// then over the open form (a screen reader's Click on « Refuse »).
    pub(super) fn a_new_authority_asked_again_after_an_answer_is_a_new_dialog_node_each_time() {
        let mut app = form_with_one_account("dialogs-authority-again");
        let title = authority_title(ADA_SERVER);
        let mut seen: Vec<NodeId> = Vec::new();

        close_form(&mut app);
        let (_, t) = ask_authority(&mut app);
        seen.push(dialog(&t, &title));
        key(&mut app, NamedKey::Escape);
        frames(&mut app, 2);
        let t = T::next(&mut app);
        assert!(t.dialog_named(&title).is_none(), "Escape refuses: the dialog closes:\n{}", t.dump());

        let (before, t) = ask_authority(&mut app);
        let d = dialog(&t, &title);
        assert!(
            !seen.contains(&d),
            "asked again with the form closed, the dialog is a new node, another id than its first showing ({seen:?}):\n{}",
            t.dump()
        );
        added_with_focus(&before, &t, d, REFUSE, &format!("the dialog « {title} » asked again"));
        seen.push(d);
        key(&mut app, NamedKey::Escape);
        frames(&mut app, 3);

        app.key_pressed(&Key::Character("e".into()), Some("e"), ModifiersState::empty());
        frames(&mut app, 2);
        assert!(app.mail_account_form_open(), "setup: `e` opens the form again");
        let (_, t) = ask_authority(&mut app);
        let d = dialog(&t, &title);
        assert!(!seen.contains(&d), "asked over the open form, the dialog is a new node, an id none of its showings had ({seen:?}):\n{}", t.dump());
        seen.push(d);
        let refuse = t.button(d, REFUSE).unwrap_or_else(|| panic!("« {REFUSE} » in the dialog:\n{}", t.dump()));
        sr(&mut app, refuse, Action::Click);
        frames(&mut app, 2);
        let t = T::next(&mut app);
        assert!(t.dialog_named(&title).is_none(), "« {REFUSE} » answers it:\n{}", t.dump());

        let (before, t) = ask_authority(&mut app);
        let d = dialog(&t, &title);
        assert!(!seen.contains(&d), "asked again over the form, the dialog is a new node, an id none of its showings had ({seen:?}):\n{}", t.dump());
        added_with_focus(&before, &t, d, REFUSE, &format!("the dialog « {title} » asked again over the form"));
        done(app);
    }

    /// A new authority answered over the open form, by Escape, then by « Refuse »: the form's dialog
    /// « Email accounts » is back, the focus on one of its buttons, and the question's node is gone.
    pub(super) fn a_new_authority_answered_over_the_form_brings_back_the_form_with_the_focus_on_one_of_its_buttons() {
        let mut app = form_with_one_account("dialogs-authority-back");
        let title = authority_title(ADA_SERVER);

        let (_, t) = ask_authority(&mut app);
        let d = dialog(&t, &title);
        key(&mut app, NamedKey::Escape);
        let t = T::next(&mut app);
        form_back(&t, d, &title, "Escape");

        let (_, t) = ask_authority(&mut app);
        let d = dialog(&t, &title);
        let refuse = t.button(d, REFUSE).unwrap_or_else(|| panic!("« {REFUSE} » in the dialog:\n{}", t.dump()));
        sr(&mut app, refuse, Action::Click);
        let t = T::next(&mut app);
        form_back(&t, d, &title, &format!("« {REFUSE} »"));
        done(app);
    }

    // =================================================================== nothing else changes

    /// While no dialog is shown, the form's own node is the dialog « Email accounts » and keeps its id
    /// from frame to frame (SY2: a frame that draws the same thing raises nothing), as Tab moves the
    /// focus inside it, and again after a deletion asked and cancelled.
    pub(super) fn the_forms_own_node_keeps_its_name_and_its_id_while_no_dialog_is_shown() {
        let mut app = form_with_one_account("dialogs-form-node");
        frames(&mut app, 1);
        let t = T::next(&mut app);
        let f = form_id(&t, "the form open on its list");
        for i in 0..3 {
            let t = T::next(&mut app);
            assert_eq!(t.form(), Some(f), "frame {i}: the form's node keeps its id and its name « {TITLE} »:\n{}", t.dump());
        }
        for i in 0..3 {
            key(&mut app, NamedKey::Tab);
            let t = T::next(&mut app);
            assert_eq!(t.form(), Some(f), "Tab {i}: the form's node keeps its id and its name « {TITLE} »:\n{}", t.dump());
            assert!(t.under(f).contains(&t.up.focus), "Tab {i}: the focus stays inside the form:\n{}", t.dump());
        }

        let q = delete_question(ADA);
        let (_, t) = open_delete(&mut app);
        let d = dialog(&t, &q);
        let cancel = t.button(d, CANCEL).unwrap_or_else(|| panic!("« {CANCEL} » in the dialog:\n{}", t.dump()));
        sr(&mut app, cancel, Action::Click);
        frames(&mut app, 1);
        let t = T::next(&mut app);
        let back = t.form().unwrap_or_else(|| panic!("after « {CANCEL} », the form's node is named « {TITLE} » again:\n{}", t.dump()));
        for i in 0..3 {
            let t = T::next(&mut app);
            assert_eq!(t.form(), Some(back), "frame {i} after the dialog: the form's node keeps its id and its name « {TITLE} »:\n{}", t.dump());
        }
        done(app);
    }
}
