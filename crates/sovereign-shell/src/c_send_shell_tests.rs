//! **Sending mail in the desktop shell — contract C-SEND, the shell's part** (spec ch. 13, *Email, sending —
//! contract (C-SEND)*, specified 2026-12-10, read at v2.0.277, branch `spec/c-send` at `91d757bf`): SN3's
//! window, SN4, SN6, SN8's display, SN9's sentences, SN10's copy and SN11's walk. The engine's part (SN1, SN2,
//! SN3's derivation, SN5, SN7, SN8's store and ledger, SN9's outcomes, SN11's stores) is held in
//! `sovereign-comms/tests/mail_send/`; SN10's tools in `sovereign-ai`.
//!
//! Behaviours on a real, headless `App`, read and pressed through the accessibility tree, its actions, the keys
//! and the pointer (a click at the centre of a node's bounds, C-SAY SY4), as she reaches them. Nothing drives or
//! captures the desktop. **Each test is one launch of this binary in a child process, on a temporary profile of
//! its own** (`SOVEREIGN_DATA_DIR`), as the inbox's tests are (`c_comms_l4d_tests.rs`).
//!
//! **The world.** The mail engine's recording IMAP server (`sovereign-comms/tests/mail_engine/imap_server.rs`,
//! read by path at the crate's root) holds her received mail; a scripted submission server of this file's own
//! ([`submission`]: SMTP over implicit TLS, recording each login, envelope and message, able to refuse a login, a
//! recipient or a message, or to cut before its last answer) takes what she sends. Both sit behind the persona's
//! gate on loopback, trusted through a test authority made in the test (`GateConfig::allow_loopback_for_tests`,
//! given through `App::mail_gate_config`). Her accounts are written as the form writes them, as the inbox's tests
//! do. Nothing leaves loopback; every name ends in `.test`.
//!
//! **Why the scripted server is not the engine's** (`sovereign-comms/tests/mail_send/smtp_server.rs`): that file
//! decodes the login with the `base64` crate, which is not among the shell's dependencies, and this round may not
//! change `Cargo.toml`. Once `base64 = { workspace = true }` is a dev-dependency of the shell, the engine's server
//! can be read by path in its place; [`submission::Submission`] keeps the same names for what the tests read
//! (`received`, `accepted`, `connections`, `refuse_login`, `refuse_recipient`, `refuse_message`,
//! `cut_before_last_answer`).
//!
//! **What is held here, with the contract's words:**
//! - **SN4**: « Write » at the inbox's every level and « Reply » on an opened message, in the tree by those names,
//!   reached by Tab after the buttons already there, pressed by Enter and by Space; the compose window's account
//!   (chosen when she has two), « To », « Cc », the subject and the body as text fields named by their labels;
//!   « Send » and « Cancel » named as drawn; Tab and Shift+Tab in order; Ctrl+Enter sends as « Send » does; a line
//!   of the window says its keys; no draft left anywhere after a send. **The close** (spec v2.0.278 on
//!   `spec/c-send`, `aa229222`, read for this round: the project owner's answers of 2026-12-10): with text written,
//!   « Cancel », Escape and closing the window ask « Discard this message? » with « Discard », « Save the draft » and
//!   « Keep writing », the focus on « Keep writing », answered by the keyboard as by the pointer; « Keep writing »
//!   returns to her text whole; « Discard » closes and keeps nothing anywhere; « Save the draft » makes a document of
//!   her workspace, hers, titled « Draft: {subject} » (« Draft » with no subject), « To », « Cc » and the subject at
//!   its head, in the thread she chooses as « Make a document » asks it, never opened again in the compose window;
//!   an empty window closes without asking.
//! - **SN3, the shell's half**: an account on Gmail or Fastmail: the window has « Send », and the account form asks
//!   for nothing more. **Another provider** (the project owner's answer, relayed with this round): the window says
//!   « Sending from this account is not available yet. », offers no « Send » (not drawn, not in the tree, Ctrl+Enter
//!   sends nothing), and the account still reads.
//! - **SN6**: « Send » alone for a known address and no personal data; the question for personal items (each by
//!   its kind and her words, two of one kind told apart, one line per occurrence, a long one cut, many all listed),
//!   for new addresses (each
//!   named, one with marks; « to {address} » alone for one), for both (one dialog, personal data first); « Back to
//!   the message » sends nothing, records nothing, keeps her text; each answered by the keyboard as by the pointer,
//!   its lines and buttons in the tree, the focus on « Back to the message ».
//! - **SN9, the shell's half**: a login refused, a recipient refused (named), any other failure (« The message was
//!   not sent. »), the connection cut before the last answer (« The message may not have been sent. Check your Sent
//!   folder before sending it again. »): each in the window, in the tree, in Sovereign's words, the window open with
//!   her text, nothing shown as sent.
//! - **SN8, the shell's half**: a message sent shown at once in its conversation as hers and counted in the inbox's
//!   order; the provider's copy fetched after it shown once.
//! - **SN10**: a Chat reply copied whole by the pointer, by a key and by a screen reader's action.
//! - **SN11**: a duress session adds an account, writes and sends a message (with a personal item, so its ledger is
//!   written), receives its reply and answers it, saves a draft as a document, deletes the account; nothing of it
//!   reaches the primary's area or what the primary is shown. (Sending writes no consent of its own, v2.0.278.)
//! - What the window and the questions say is in the tree, **not heard** (ch. 12).
//!
//! **Not held here, and why:**
//! - The ledger's entries on a send that left, failed or did not answer: the engine's part.
//!
//! **The seam** (the code gives it; nothing else is assumed of it):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `App::switch_sending_on_for_tests` | `pub(crate) fn switch_sending_on_for_tests(&mut self, port: u16, routes: &[(&str, &str)])` (may be `#[cfg(test)]`) | from the next `App::install_mail_host` on (and so at the next unlock), sending is on in this shell as it is when the release's switch (`sovereign_comms::SENDING_ENABLED`) is on, whatever the shell reads to offer « Write », « Reply » and « Send »; and the gate the host builds is `mail_gate_config()`'s with `GateConfig::sending` on, `GateConfig::sending_port` set to `port`, and each `(reading server, submission server)` of `routes` added to `GateConfig::submission_servers` (as `SubmissionServer { reading, submission }`), after those the configuration already holds |
//! | `App::switch_sending_off_for_tests` | `pub(crate) fn switch_sending_off_for_tests(&mut self)` (may be `#[cfg(test)]`) | from the next `App::install_mail_host` on, sending is off in this shell as it is when the release's switch is off, whatever `sovereign_comms::SENDING_ENABLED` says and whatever an earlier `switch_sending_on_for_tests` put: nothing the shell reads to offer « Write », « Reply » and « Send » says sending is on, and the gate the host builds has `GateConfig::sending` off |
//!
//! **A test that holds a state of sending's switch sets that state itself** (decision made by Claude Fable 5.2
//! (2026-12-11), based on principles set by the project owner (2026-11-14)): v0.0.15 ships the switch on, and
//! « off means unreachable » stays held by `cm23_with_sendings_own_switch_off_compose_and_send_cannot_be_reached`
//! through `switch_sending_off_for_tests`, so that no change of the shipped switch, either way, breaks a test.
//!
//! Until the code gives it, the trait [`SendingSeam`] stands in for it: an inherent method of the same name on
//! `App` is called before a trait's, so once the seam exists it is what these tests call, and the trait is no
//! longer used. Until then every test of this file but `sn3_the_account_form_asks_for_no_sending_server` fails at
//! its setup, naming the seam, and the shell's other tests compile and run as before. Everything else is reached
//! through the tree, the keys and the pointer, as she reaches it, and the existing seams: `App::mail_gate_config`,
//! `App::mail_switch`, `App::install_mail_host`, `App::fetch_mail`, `App::build_a11y_tree`, `App::a11y_action`,
//! `App::key_pressed`, `App::handle_click`, `App::push_chat_msg`, `editor_v2::use_test_system_clipboard`.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not edit it):
//! - « The compose window »: the closest node of role `Dialog`, `AlertDialog`, `Window` or `Pane` above the text
//!   field named « To »; it is open while that field is in the tree. Its fields are nodes of a text field's role
//!   (`is_field`). « To » and « Cc » are named so; the subject's field is named « Subject »; the body's is the
//!   window's one field of role `MultilineTextInput`, its name not empty and drawn as a text of the frame.
//! - « The account it sends from »: with one account, its address is a string of the window. « Chosen when she has
//!   two »: each address is the name of a node of role `RadioButton`, `ListBoxOption` or `MenuItemRadio` in the
//!   window; a screen reader's Click on one chooses it, and the message then leaves from that account (its login
//!   and its `MAIL FROM` at the server).
//! - « After the buttons already there »: in the cycle Tab makes from where the focus stands, « Write » (and at an
//!   opened message « Reply ») come after every other button the cycle visits. Their order between them is not held.
//! - « Closing the window »: what its × does, `App::request_close_window` on the window on top (the compose window,
//!   or the window that holds it). « Discard this message? » is a node of role `Dialog` or `AlertDialog` that holds
//!   that text (or a node inside one). « Text written » in the close tests: « To », the subject and the body typed.
//! - « Save the draft » « as « Make a document » asks it »: a dialog whose list items name the workspace's threads; a
//!   screen reader's Click on the thread's item chooses it, then the dialog's button that is not « Cancel » confirms.
//!   « Hers »: the document's trust `Owned` and its provenance `Written`. « At its head »: in the document's text,
//!   « To »'s and « Cc »'s addresses, kept as every document's personal data is (a `[pii:…]` token each, ch. 09),
//!   and the subject come before the body's words. The draft's text in the store is
//!   encrypted; « nothing else kept »: no file in clear, nothing in her mail, an empty compose window after.
//! - « Another provider »: an account whose reading server the gate derives no submission server for (in the test,
//!   no route for it; the engine's `Gate::submission_server` returns `None`). « Still reads »: a message delivered
//!   after is fetched and stored.
//! - « Tab and Shift+Tab move through them in order »: by Tab from « To », the fields come « To », « Cc », the
//!   subject, the body, then « Send », and « Cancel » after the body; Shift+Tab visits the same stops in the reverse
//!   order.
//! - « A line of the window says its keys »: one string of the window holds « Tab », « Shift+Tab », « Ctrl+Enter »
//!   and « Esc ».
//! - A send that left closes the window (« nothing written is kept once it is […] sent »).
//! - « No draft is stored »: after a send, the persona's mail store holds the message once (the message stored as
//!   sent) and nothing else with its words, no document holds them, no file of the profile holds them in clear, and
//!   « Write » opens an empty window, also once the mail host is opened again.
//! - SN6's question is a node of role `Dialog` or `AlertDialog` (the shell's questions are, ch. 12 SQ1); its
//!   « lines » are its descendants with no child that are not buttons, read by their spoken names; its « Send » and
//!   « Back to the message » are buttons among its descendants. « Answered by the pointer »: a click at the centre of
//!   the button's bounds; « by the keyboard »: Enter on the focused button, the focus moved by Tab.
//! - SN6's personal items (decision made by Claude Fable 5.2, 2026-12-10, based on principles set by the project
//!   owner, 2026-11-14, relayed by the instance that sent this round; the contract will say it): a line per occurrence
//!   that leaves, « {kind}: {her words} », her words as she wrote them; the kind holds « IBAN » for an IBAN and
//!   « phone » (any case) for a phone number; not the personal-data window's masked form (no « • »). A long item:
//!   its first 80 characters then « … », nothing after. Many: all listed. The items are those the persona's patterns
//!   find (`sovereign_ai::pii::regex::regex_stage`, read as a precondition). « Nothing is recorded before she
//!   answers »: after « Back to the message », the personal-data records and the share ledger hold what they held.
//! - « A value the personal-data store knows » (v2.0.280): a record of this persona, not deleted, holding it as
//!   confirmed (`ReviewState::Confirmed`) or suspected (`ReviewState::Unreviewed`, which ch. 09 shows as « PII
//!   suspected - TBC », `review::state_words`); one she dismissed (`ReviewState::Dismissed`) is not known. The
//!   records are seeded with their values sealed under her account key as ch. 09's records are, of kinds no
//!   detection finds in that form (a person's name, a document number; `regex_stage` in both locales and
//!   `run_pipeline` without a model find nothing in the texts, read as a precondition). « Whole, whatever its
//!   case, never inside it »: the name glued to letters (« XOttoline QuarrendonX ») and the number inside a longer
//!   number (« 1148213907 » for « 48213907 ») are not found; the name in capitals is, and is shown as she wrote it.
//!   Its line reads « {kind}: {her words} », the kind holding « name » (any case).
//! - The ledger of a known value (SN6, SN8): the entries written since just before the send whose
//!   `pii_record_id` is her record's id, one per recipient, each recipient read as `to_address` when set, else
//!   `to_entity_id` (neither Carol nor Dave is a contact of the graph store here); « not confirmed » is the engine's
//!   `ShareRecord::not_confirmed`. Both new fields are read by name from the entry as it serialises, so the file
//!   compiles before the engine adds them; a missing field fails the test, naming it. A store that refuses the
//!   ledger's entry is the document service suite's `FaultyDb` (`fail_named` on `create_share_record` and
//!   `create_share_record_with_id`), put under everything the mail host opens. « In the window, as a status read
//!   once »: one node of the tree holds the sentence, of role `Status` or a live region, and for the next thirty
//!   frames no other node is made for it (a node made again is read again).
//! - « New to her »: an address with no message from it or to it in this persona's mail; Carol and Dave wrote to
//!   her and were fetched; the other addresses are new. An address pasted with a direction override in its display
//!   name is shown with CM14's marks: no control or direction character in any string, and the words on each side
//!   with something between them.
//! - SN9's login refused is said in CM26's words for a fetch (« The server refused the address or the password. »);
//!   a recipient refused is named by a string of the window other than the « To » field's own value. « A library's
//!   own notation »: the forms `lettre`'s errors print (« permanent error (550) », « transient error », « network
//!   error », « response error », « connection error », « client error »), the crate's name, and Rust's debug forms
//!   (« Error { », « Code { », « Os { »). The server's own text is not refused here (CM26 lets it be quoted).
//! - SN8 « shown at once as hers »: before any fetch, the recipient's entry lists a line « You, {subject}, … ».
//!   « Counted for the inbox's order »: the list's entries follow the crate's order (`MailStore::inbox`) and the
//!   recipient, with no act before, is first with one act. « Shown once »: after the provider's copy is fetched
//!   from her Sent folder, one line of the entry holds the subject.
//! - SN10 « by the pointer »: a click at the centre of the bounds of a button whose name starts with « Copy », the
//!   first after the reply's node in tree order. « By a screen reader's action »: a custom action of the reply's
//!   node whose description holds « Copy », else a Click on that button. « By a key »: Tab moves the focus to the
//!   reply's node (then Ctrl+C) or to its « Copy » button (then Enter). « Whole »: the clipboard holds the reply's
//!   text, its line ends read as LF.
//! - SN11 « its reply »: the correspondent answers her message (a fetch brings it), and she answers that by
//!   « Reply ». « None of it reaches the other persona's area »: no file of the primary's area (its raw database,
//!   its orchestrator state, its session-log beacon, its mail store, accounts and consents, by the functions that
//!   name them) is created, changed or deleted during the duress session; « or what that persona is shown »: a
//!   primary session after it shows none of the duress session's addresses, subjects, words or personal value in
//!   its inbox, its account form or its personal-data window, its mail store holds none of them, and its ledger is
//!   empty.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A test
//! that looks wrong is reported, not worked around.

#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use accesskit::{Action, ActionData, ActionRequest, NodeId, Role as AkRole, TreeId, TreeUpdate};
use chrono::{DateTime, Utc};
use sovereign_ai::docs_host::testing;
use sovereign_comms::gate::{ConsentStore, GateConfig, PinnedProvider, Resolver, Roots, Server, Timeouts};
use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailAdditions, MailCredentials, MailStore, PasswordChoice};
use sovereign_comms::EmailAccountConfig;
use sovereign_core::auth::PersonaKind;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::GraphDB;
use sovereign_editor::host::ClipboardPrivacy;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::editor_v2::{self, SystemClipboard};
use super::first_run_tests::{
    fill_wizard, first_frame, frames_until, is_button, is_field, launch, login_settled, press_finish, profile, setup_settled, shut_runtime,
    submit_login, CHILD_VAR, DURESS, H, PRIMARY, W,
};
use super::{App, WindowContent, WindowKind};
use crate::gate_support::{Ca, LOOPBACK};
use crate::imap_server::ImapServer;
use submission::Submission;

// The document service suite's generated failing store, read by path as `lot1_tests.rs` reads it: a store that
// refuses one kind of write (the ledger's) while every other call goes through.
#[path = "../../sovereign-docs/tests/common/faulty.rs"]
mod faulty;

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= the seam

/// Stands in for the seam while the code does not give it (see the header): it says which seam is missing.
pub(super) trait SendingSeam {
    fn switch_sending_on_for_tests(&mut self, _port: u16, _routes: &[(&str, &str)]) {
        panic!(
            "the seam `App::switch_sending_on_for_tests(&mut self, port: u16, routes: &[(&str, &str)])` is not given yet: \
             sending on in this shell as the release's switch puts it, and the host's gate with `sending` on, \
             `sending_port` = port and the routes added to `submission_servers` (C-SEND, the shell's tests' header)"
        )
    }

    fn switch_sending_off_for_tests(&mut self) {
        panic!(
            "the seam `App::switch_sending_off_for_tests(&mut self)` is not given yet: sending off in this shell as \
             the release's switch off puts it, whatever `SENDING_ENABLED` says, and the host's gate with `sending` \
             off (C-SEND, the shell's tests' header)"
        )
    }
}

impl SendingSeam for App {}

// ======================================================================= the contract's words

const WRITE: &str = "Write";
const REPLY: &str = "Reply";
const TO: &str = "To";
const CC: &str = "Cc";
const SUBJECT: &str = "Subject";
const SEND: &str = "Send";
const CANCEL: &str = "Cancel";
const BACK_TO: &str = "Back to the message";
const SEND_IT: &str = "Send it?";
const PERSONAL: &str = "This message contains personal items, each recorded in your sharing ledger with its recipients:";
const NEW_ADDRESSES: &str = "You have not written to these addresses before, and no message from them is here:";
const NOT_AVAILABLE: &str = "Sending from this account is not available yet.";
/// A send that left whose ledger entries the store refused (decision made by Claude Fable 5.2, 2026-12-10, based on
/// principles set by the project owner, 2026-11-14).
const LEDGER_NOT_WRITTEN: &str = "The message was sent. Its entries in your sharing ledger could not be written.";
const DISCARD_Q: &str = "Discard this message?";
const DISCARD: &str = "Discard";
const KEEP_WRITING: &str = "Keep writing";
const SAVE_DRAFT: &str = "Save the draft";
/// A draft's document's title (SN4): « Draft: {subject} », « Draft » with no subject.
fn draft_title(subject: &str) -> String {
    if subject.is_empty() {
        "Draft".to_string()
    } else {
        format!("Draft: {subject}")
    }
}
const NOT_SENT: &str = "The message was not sent.";
const MAY_NOT: &str = "The message may not have been sent. Check your Sent folder before sending it again.";
/// CM26's words for a login refused at a fetch (the reading for a send: see the header).
const LOGIN_REFUSED: &str = "The server refused the address or the password.";
const FETCH_MAIL: &str = "Fetch mail";
const ELLIPSIS: &str = "\u{2026}";

fn to_one(address: &str) -> String {
    format!("to {address}")
}

/// What a library's own notation looks like (see the header); none reaches her.
const LIBRARY_NOTATION: [&str; 12] = [
    "permanent error",
    "transient error",
    "network error",
    "response error",
    "connection error",
    "client error",
    "lettre",
    "Error {",
    "Code {",
    "Os {",
    "(550)",
    "(535)",
];

// ======================================================================= the fixture's mail (invented)

const HOST_ONE: &str = "imap.one.test";
const HOST_TWO: &str = "imap.two.test";
const SMTP_ONE: &str = "smtp.one.test";
const USER_ONE: &str = "person@one.test";
const USER_TWO: &str = "person@two.test";
const PROVIDER_ONE: &str = "mx.one.test";
const PROVIDER_TWO: &str = "mx.two.test";
const PASSWORD: &str = "app-password-for-the-sending-tests";

const CAROL: &str = "carol@carol.test";
const DAVE: &str = "dave@dave.test";
const S_CAROL: &str = "Lunch on Friday";
const S_DAVE: &str = "Notes from Dave";

/// Two values the persona's patterns find, written as she would type them.
const IBAN: &str = "CH93 0076 2011 6238 5295 7";
const PHONE: &str = "555-123-4567";

fn ago_hours(h: i64) -> DateTime<Utc> {
    let now = Utc::now() - chrono::Duration::hours(h);
    DateTime::from_timestamp(now.timestamp() / 60 * 60, 0).unwrap()
}

/// The line her provider adds when the mail passed DMARC for the `From`'s domain.
fn verified_by(provider: &str, domain: &str) -> String {
    format!("Authentication-Results: {provider};\r\n\tdkim=pass header.d={domain} header.s=s1;\r\n\tdmarc=pass (p=REJECT) header.from={domain}")
}

#[allow(clippy::too_many_arguments)]
fn raw_mail(above: &[String], from: &str, to: &str, subject: &str, date: DateTime<Utc>, id: &str, reply_to: Option<&str>, body: &str) -> Vec<u8> {
    let mut out = String::new();
    for l in above {
        out.push_str(l);
        out.push_str("\r\n");
    }
    out.push_str(&format!("From: {from}\r\nTo: {to}\r\nSubject: {subject}\r\nDate: {}\r\nMessage-ID: <{id}>\r\n", date.to_rfc2822()));
    if let Some(r) = reply_to {
        out.push_str(&format!("In-Reply-To: <{r}>\r\nReferences: <{r}>\r\n"));
    }
    out.push_str("MIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\n");
    out.push_str(body);
    out.push_str("\r\n");
    out.into_bytes()
}

/// Carol and Dave wrote to her first account, both verified by her provider: they are known to her.
fn deliver_her_mail(one: &ImapServer) {
    one.deliver(
        USER_ONE,
        "INBOX",
        &raw_mail(&[verified_by(PROVIDER_ONE, "carol.test")], "Carol <carol@carol.test>", USER_ONE, S_CAROL, ago_hours(30), "lunch@carol.test", None, "Shall we?"),
        ago_hours(30),
    );
    one.deliver(
        USER_ONE,
        "INBOX",
        &raw_mail(&[verified_by(PROVIDER_ONE, "dave.test")], "Dave <dave@dave.test>", USER_ONE, S_DAVE, ago_hours(40), "notes@dave.test", None, "Here they are."),
        ago_hours(40),
    );
}

/// The kinds the persona's patterns find in `text`, in both locales the code uses (the ingest's and the read
/// mask's), as `(kind's label, the words found)`.
fn found(text: &str) -> Vec<(String, String)> {
    use sovereign_ai::pii::Locale;
    let mut v = Vec::new();
    for locale in [Locale::Generic, Locale::Swiss] {
        for f in sovereign_ai::pii::regex::regex_stage(text, locale) {
            let item = (f.kind.label().to_string(), text[f.start..f.end].to_string());
            if !v.contains(&item) {
                v.push(item);
            }
        }
    }
    v
}

/// Precondition: the patterns find `value`, whole, as `label`.
fn patterns_find(text: &str, value: &str, label: &str) {
    let f = found(text);
    assert!(
        f.iter().any(|(k, w)| k == label && w == value),
        "(precondition) the persona's patterns find « {value} » as {label} in the body: {f:?}"
    );
}

/// Precondition: no detection finds anything in `text`, neither the patterns (both locales) nor the pipeline the
/// ingest runs (`run_pipeline`, regex-only as at ingest without a model).
fn nothing_detected(app: &App, text: &str) {
    use sovereign_ai::pii::pipeline::{run_pipeline, PipelineConfig};
    use sovereign_ai::pii::Locale;
    assert!(found(text).is_empty(), "(precondition) no pattern finds anything in {text:?}: {:?}", found(text));
    for locale in [Locale::Generic, Locale::Swiss] {
        let config = PipelineConfig { locale, ..PipelineConfig::default() };
        let r = app.rt.block_on(run_pipeline(text, &config, None, None, &[], &[]));
        assert!(r.findings.is_empty(), "(precondition) the pipeline finds nothing in {text:?}: {:?}", r.findings);
    }
}

/// A record of her personal data she confirmed (see [`record_in`]). Its id.
fn confirmed_record(app: &App, kind: sovereign_db::schema::PiiKind, value: &str) -> String {
    record_in(app, kind, value, sovereign_db::schema::ReviewState::Confirmed)
}

/// A record of her personal data in the review state `state` (ch. 09: `Confirmed` « PII confirmed »,
/// `Unreviewed` « PII suspected - TBC », `Dismissed` « PII dismissed », `review::state_words`), not deleted, its
/// value sealed under her account key as ch. 09's records are (`EncryptedBlob`, the key `App::account_key`),
/// written to her store as `removed_secret_shell_tests.rs` writes one (`GraphDB::create_pii_record`); the store is
/// read back as a precondition. Its id.
fn record_in(app: &App, kind: sovereign_db::schema::PiiKind, value: &str, state: sovereign_db::schema::ReviewState) -> String {
    use sovereign_db::schema::PiiRecord;
    let key = app.account_key.clone().expect("an account key");
    let (value_encrypted, value_nonce) =
        sovereign_crypto::vault::EncryptedBlob::encrypt_str(value, &key).expect("setup: the value is sealed").into_pair();
    let db = app.db.clone().expect("a store");
    let rec = app
        .rt
        .block_on(db.create_pii_record(PiiRecord {
            id: None,
            kind,
            value_encrypted,
            value_nonce,
            label: None,
            entity_id: None,
            stored_secret: false,
            confidence: 1.0,
            sources: vec![],
            discovered_at: Utc::now(),
            last_revealed_at: None,
            use_count: 0,
            review_state: state.clone(),
            review_stamp: None,
            deleted_at: None,
        }))
        .expect("setup: the record is written");
    let id = rec.id_string().expect("setup: the record has an id");
    let listed = app.rt.block_on(db.list_pii_records(None, None, None)).unwrap_or_default();
    assert!(
        listed.iter().any(|r| r.id_string().as_deref() == Some(id.as_str()) && r.review_state == state && r.deleted_at.is_none()),
        "(precondition) the store holds her record, {state:?}, not deleted"
    );
    id
}

/// After « Send », no question opens at any frame until the server has accepted the `n`th message.
fn sent_without_question(f: &mut Fx, n: usize, what: &str) {
    let smtp = &f.smtp;
    let mut asked = false;
    until(&mut f.app, 60, |a| {
        asked |= T::of(a).says(SEND_IT);
        smtp.accepted().len() >= n
    });
    assert!(!asked, "SN6: no question ({what})");
    accepted(f, n, what);
}

// ======================================================================= the gate, the accounts

struct Names(HashMap<String, Vec<IpAddr>>);

#[async_trait::async_trait]
impl Resolver for Names {
    async fn resolve(&self, host: &str) -> std::io::Result<Vec<IpAddr>> {
        self.0
            .get(&host.to_ascii_lowercase())
            .cloned()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, format!("no test address for {host}")))
    }
}

/// The gate the host builds: the test authority trusted and pinned for `hosts`, each on loopback, loopback let
/// through; with no authority, no name has an address.
fn gate_config(ca_der: Option<Vec<u8>>, hosts: &[&str]) -> GateConfig {
    let mut names = HashMap::new();
    for h in hosts {
        names.insert(h.to_ascii_lowercase(), vec![LOOPBACK]);
    }
    let (normal_roots, pinned) = match ca_der {
        Some(der) => (Roots::Only(vec![der.clone()]), vec![PinnedProvider { hosts: hosts.iter().map(|h| h.to_string()).collect(), roots: vec![der] }]),
        None => (Roots::Only(Vec::new()), Vec::new()),
    };
    GateConfig {
        normal_roots,
        pinned,
        resolver: Arc::new(Names(names)),
        timeouts: Timeouts { resolve: Duration::from_secs(5), connect: Duration::from_secs(10), read: Duration::from_secs(20) },
        allow_loopback_for_tests: true,
        ..GateConfig::builtin()
    }
}

fn persona_of(app: &App) -> PersonaKind {
    app.persona.expect("a persona is open")
}

fn mail_key(app: &App) -> [u8; 32] {
    app.account_key.as_ref().expect("an account key").derive_mail_store_key()
}

fn area(app: &App) -> PathBuf {
    crate::comms::mail_area(persona_of(app)).expect("the persona's mail area")
}

/// Her account on `host:port`, written as the form writes it: its entry naming `provider`, her password on this
/// device, and her consent for its server.
fn write_account(app: &App, host: &str, port: u16, user: &str, provider: Option<&str>) {
    let (key, persona, base) = (mail_key(app), persona_of(app), area(app));
    let db = app.db.clone().expect("a store");
    let config = EmailAccountConfig {
        imap_host: host.to_string(),
        imap_port: port,
        smtp_host: String::new(),
        smtp_port: 0,
        username: user.to_string(),
        display_name: None,
    };
    let id = AccountId::of(&config);
    MailAccounts::open(&base, persona, key)
        .expect("setup: the accounts' configuration opens")
        .add(MailAccount { config, provider_identifier: provider.map(str::to_string), password: PasswordChoice::PerDevice })
        .expect("setup: the account is added");
    let creds = MailCredentials::open(&base, persona, key, db).expect("setup: the passwords open");
    app.rt.block_on(creds.keep(&id, PASSWORD, PasswordChoice::PerDevice)).expect("setup: her password is kept");
    let consent_key = app.account_key.as_ref().unwrap().derive_mail_consent_key();
    ConsentStore::open(&base, persona, consent_key)
        .expect("setup: the consents open")
        .add_account(Server { host: host.to_string(), port })
        .expect("setup: her consent is kept");
}

/// A shell unlocked as the primary persona on an encrypted in-memory store (as the inbox's tests unlock), no window
/// open.
fn unlocked(tag: &str) -> App {
    let mut app = App::new();
    app.test_view = Some((W, H));
    let store: Arc<EncryptedGraphDB> = app.rt.block_on(testing::encrypted_memory_store(tag));
    app.account_key = Some(testing::account_key());
    app.db = Some(store.clone() as Arc<dyn GraphDB>);
    app.persona = Some(PersonaKind::Primary);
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
    app
}

/// The persona's mail store, read back.
fn store_of(app: &App) -> MailStore {
    MailStore::open(&area(app), persona_of(app), mail_key(app)).expect("the persona's mail store opens, read back")
}

/// The stored messages, not hidden, whose original holds `marker`.
fn stored_with(app: &App, marker: &str) -> usize {
    let s = store_of(app);
    s.messages()
        .into_iter()
        .filter(|m| !m.hidden)
        .filter(|m| s.original(&m.identity).map(|b| contains(&b, marker.as_bytes())).unwrap_or(false))
        .count()
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

/// Her acts for `address` in the inbox as of now (CM18), and the crate's order of her contacts by address.
fn crate_inbox(app: &App) -> Vec<(String, u32)> {
    let additions = app.rt.block_on(MailAdditions::new(app.db.clone().unwrap()).read()).expect("her additions read");
    store_of(app).inbox(&additions, Utc::now()).entries.into_iter().map(|e| (e.address, e.acts)).collect()
}

fn records_and_ledger(app: &App) -> (usize, usize) {
    let db = app.db.clone().unwrap();
    let records = app.rt.block_on(db.list_pii_records(None, None, None)).map(|v| v.len()).unwrap_or(usize::MAX);
    let ledger = app.rt.block_on(db.list_all_share_records()).map(|v| v.len()).unwrap_or(usize::MAX);
    (records, ledger)
}

/// The share ledger's entries, each with its id and as its fields serialise. The fields the engine adds for
/// C-SEND SN8 (`to_address`, `not_confirmed`, the engine's seams in `sovereign-comms/tests/mail_send/main.rs`)
/// are read by name from that form, so this file compiles before they exist.
fn ledger_entries(app: &App) -> Vec<(String, serde_json::Value)> {
    let db = app.db.clone().unwrap();
    app.rt
        .block_on(db.list_all_share_records())
        .expect("the ledger reads")
        .into_iter()
        .map(|r| (r.id_string().unwrap_or_default(), serde_json::to_value(&r).expect("an entry serialises")))
        .collect()
}

/// An entry's field `name`; the test fails, naming the engine's seam, while the field does not exist.
fn entry_field<'a>(entry: &'a serde_json::Value, name: &str) -> &'a serde_json::Value {
    entry.get(name).unwrap_or_else(|| panic!("the field `ShareRecord::{name}` (an engine seam of C-SEND SN8) is not in the ledger's entries yet: {entry}"))
}

/// The recipient an entry records: its address (`to_address`) when no contact holds it, else its contact's entity.
fn entry_recipient(entry: &serde_json::Value) -> String {
    match entry_field(entry, "to_address").as_str() {
        Some(a) => a.to_string(),
        None => entry_field(entry, "to_entity_id").as_str().unwrap_or_default().to_string(),
    }
}

/// The entries written since `before` (by id) for the record `record_id`.
fn new_entries_for(app: &App, before: &[String], record_id: &str) -> Vec<serde_json::Value> {
    ledger_entries(app)
        .into_iter()
        .filter(|(id, e)| !before.contains(id) && e.get("pii_record_id").and_then(|v| v.as_str()) == Some(record_id))
        .map(|(_, e)| e)
        .collect()
}

// ======================================================================= the fixture

struct Fx {
    app: App,
    one: ImapServer,
    two: Option<ImapServer>,
    smtp: Submission,
}

fn done(mut f: Fx) {
    shut_runtime(&mut f.app);
    std::mem::forget(f);
}

/// Her mail fetched: her first account (Carol's and Dave's messages), and with `two_accounts` a second one with no
/// mail; both send through the scripted submission server; sending on; one fetch done.
fn with_mail(tag: &str, two_accounts: bool) -> Fx {
    with_mail_routed(tag, two_accounts, &[(HOST_ONE, SMTP_ONE), (HOST_TWO, SMTP_ONE)])
}

/// As [`with_mail`], the gate deriving a submission server only for the reading servers `routes` name.
fn with_mail_routed(tag: &str, two_accounts: bool, routes: &[(&str, &str)]) -> Fx {
    with_mail_switched(tag, two_accounts, Some(routes))
}

/// As [`with_mail`], sending's own switch set off by the test, whatever the release ships: reading on, sending off.
fn with_mail_sending_off(tag: &str) -> Fx {
    let mut app = unlocked(tag);
    app.switch_sending_off_for_tests();
    with_mail_on(app, false, None)
}

fn with_mail_switched(tag: &str, two_accounts: bool, routes: Option<&[(&str, &str)]>) -> Fx {
    with_mail_on(unlocked(tag), two_accounts, routes)
}

/// As [`with_mail`], her store seen by everything the mail host opens through the document service's generated
/// failing store (`sovereign-docs/tests/common/faulty.rs`, `FaultyDb`, read by path as `lot1_tests.rs` reads it),
/// which forwards every call until it is told to fail some by name.
fn with_mail_over_a_store_that_can_refuse(tag: &str) -> (Fx, Arc<faulty::FaultyDb>) {
    let mut app = unlocked(tag);
    let store = Arc::new(faulty::FaultyDb::new(app.db.clone().expect("a store")));
    app.db = Some(store.clone() as Arc<dyn GraphDB>);
    let f = with_mail_on(app, false, Some(&[(HOST_ONE, SMTP_ONE), (HOST_TWO, SMTP_ONE)]));
    (f, store)
}

fn with_mail_on(mut app: App, two_accounts: bool, routes: Option<&[(&str, &str)]>) -> Fx {
    let ca = Ca::root("C-SEND shell Test Root", "C-SEND shell Test Authority");
    let one = app.rt.block_on(ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)));
    one.add_user(USER_ONE, PASSWORD);
    let two = two_accounts.then(|| {
        let two = app.rt.block_on(ImapServer::start(HOST_TWO, ca.leaf_chain(HOST_TWO)));
        two.add_user(USER_TWO, PASSWORD);
        two
    });
    let smtp = app.rt.block_on(Submission::start(SMTP_ONE, ca.leaf_chain(SMTP_ONE)));
    smtp.add_user(USER_ONE, PASSWORD);
    smtp.add_user(USER_TWO, PASSWORD);
    deliver_her_mail(&one);
    write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE));
    if let Some(two) = &two {
        write_account(&app, HOST_TWO, two.port(), USER_TWO, Some(PROVIDER_TWO));
    }
    let der = ca.der();
    app.mail_gate_config = Arc::new(move || gate_config(Some(der.clone()), &[HOST_ONE, HOST_TWO, SMTP_ONE]));
    if let Some(routes) = routes {
        app.switch_sending_on_for_tests(smtp.port(), routes);
    }
    app.mail_switch = true;
    app.install_mail_host();
    assert!(app.mail_host_installed(), "setup: mail is on, the persona's mail host is installed");
    let mut f = Fx { app, one, two, smtp };
    quiet(&mut f);
    let before = logouts_now(&f);
    f.app.fetch_mail();
    fetched(&mut f, before);
    quiet(&mut f);
    assert_eq!(stored_with(&f.app, S_DAVE), 1, "setup: Dave's message is fetched");
    f.app.notice = None;
    f
}

fn logouts(server: &ImapServer) -> usize {
    server.commands().iter().filter(|c| c.name == "LOGOUT").count()
}

fn logouts_now(f: &Fx) -> (usize, usize) {
    (logouts(&f.one), f.two.as_ref().map_or(0, logouts))
}

/// The generation of the mail an open inbox shows, when an inbox is open and no dialog of its own holds it.
fn open_inbox_generation(app: &App) -> Option<u64> {
    app.windows.iter().rev().find_map(|w| match &w.content {
        WindowContent::Inbox(ib) => ib.mail.as_ref().filter(|m| !m.dialog_open()).map(|m| m.generation),
        _ => None,
    })
}

/// Waits until a fetch that started after `before` has ended on every server, and an open inbox has taken it.
fn fetched(f: &mut Fx, before: (usize, usize)) {
    let start = open_inbox_generation(&f.app);
    let accounts = if f.two.is_some() { 2 } else { 1 };
    let (one, two) = (&f.one, &f.two);
    let ok = until(&mut f.app, 60, |app| {
        logouts(one) > before.0
            && two.as_ref().map_or(true, |t| logouts(t) > before.1)
            && start.map_or(true, |g| open_inbox_generation(app).map_or(true, |now| now >= g + accounts))
    });
    assert!(ok, "setup: the fetch reached every account and ended");
    frames(&mut f.app, 10);
}

/// Frames until no server has received a `LOGOUT` for two seconds (at most a minute).
fn quiet(f: &mut Fx) {
    let end = Instant::now() + Duration::from_secs(60);
    let mut last = logouts_now(f);
    let mut since = Instant::now();
    while Instant::now() < end && since.elapsed() < Duration::from_secs(2) {
        frames(&mut f.app, 1);
        std::thread::sleep(Duration::from_millis(15));
        let now = logouts_now(f);
        if now != last {
            last = now;
            since = Instant::now();
        }
    }
}

fn fetch_again(f: &mut Fx) {
    quiet(f);
    let before = logouts_now(f);
    f.app.fetch_mail();
    fetched(f, before);
    quiet(f);
}

// ======================================================================= frames and keys

fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.build_scene(W, H);
    }
}

/// Frames until `cond`, for at most `secs` seconds.
fn until(app: &mut App, secs: u64, mut cond: impl FnMut(&mut App) -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < end {
        app.build_scene(W, H);
        if cond(app) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    cond(app)
}

fn key_with(app: &mut App, key: Key, text: Option<&str>, mods: ModifiersState) {
    app.mods = mods;
    app.ctrl_down = mods.control_key();
    app.key_pressed(&key, text, mods);
    app.mods = ModifiersState::empty();
    app.ctrl_down = false;
    frames(app, 2);
}

fn press(app: &mut App, k: NamedKey) {
    key_with(app, Key::Named(k), None, ModifiersState::empty());
}

fn shift_tab(app: &mut App) {
    key_with(app, Key::Named(NamedKey::Tab), None, ModifiersState::SHIFT);
}

fn ctrl_enter(app: &mut App) {
    key_with(app, Key::Named(NamedKey::Enter), None, ModifiersState::CONTROL);
}

fn type_text(app: &mut App, s: &str) {
    for c in s.chars() {
        let t = c.to_string();
        app.key_pressed(&Key::Character(t.as_str().into()), Some(&t), ModifiersState::empty());
    }
    frames(app, 2);
}

// ======================================================================= the clipboard, faked

#[derive(Clone, Default)]
struct FakeClip(Rc<RefCell<Option<String>>>);

impl FakeClip {
    /// This thread's shared clipboard now talks to this fake, never to the system's.
    fn install() -> FakeClip {
        let c = FakeClip::default();
        editor_v2::use_test_system_clipboard(Box::new(c.clone()));
        c
    }
    fn text(&self) -> Option<String> {
        self.0.borrow().clone()
    }
    fn set(&self, text: Option<&str>) {
        *self.0.borrow_mut() = text.map(str::to_string);
    }
}

impl SystemClipboard for FakeClip {
    fn write_text(&mut self, text: &str, _privacy: ClipboardPrivacy) -> Result<(), String> {
        *self.0.borrow_mut() = Some(text.to_string());
        Ok(())
    }
    fn read_text(&mut self) -> Option<String> {
        self.0.borrow().clone()
    }
    fn change_count(&self) -> Option<u64> {
        None
    }
    fn clear(&mut self) -> Result<(), String> {
        *self.0.borrow_mut() = None;
        Ok(())
    }
}

/// Ctrl+V as the window delivers it, `text` on the clipboard.
fn paste(app: &mut App, clip: &FakeClip, text: &str) {
    clip.set(Some(text));
    key_with(app, Key::Character("v".into()), Some("\u{16}"), ModifiersState::CONTROL);
}

// ======================================================================= the tree, as read

struct T {
    up: TreeUpdate,
}

impl T {
    fn of(app: &mut App) -> T {
        frames(app, 1);
        let up = app.build_a11y_tree();
        // The tree's focus is one of its nodes, in every state a test reads: a screen reader's adapter stops the shell
        // on a focus that is not (found on the first candidate of v0.0.15, 2026-12-22, when « Send » was pressed).
        assert!(
            up.nodes.iter().any(|(id, _)| *id == up.focus),
            "the tree's focus is one of its nodes: focus {:?} is not among its {} nodes",
            up.focus,
            up.nodes.len()
        );
        T { up }
    }
    fn node(&self, id: NodeId) -> Option<&accesskit::Node> {
        self.up.nodes.iter().find(|(i, _)| *i == id).map(|(_, n)| n)
    }
    fn spoken(&self, id: NodeId) -> String {
        crate::a11y_spoken::spoken_name(&self.up.nodes, id)
    }
    fn value(&self, id: NodeId) -> String {
        self.node(id).and_then(|n| n.value().map(str::to_string)).unwrap_or_default()
    }
    fn root(&self) -> NodeId {
        self.up.tree.as_ref().map(|t| t.root).unwrap_or(NodeId(0))
    }
    fn focus(&self) -> NodeId {
        self.up.focus
    }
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
    fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.up.nodes.iter().find(|(_, n)| n.children().contains(&id)).map(|(i, _)| *i)
    }
    /// The closest window-like node above `id` (see the header).
    fn window_of(&self, id: NodeId, roles: &[AkRole]) -> Option<NodeId> {
        let mut at = self.parent(id);
        while let Some(p) = at {
            if roles.contains(&self.role(p)) {
                return Some(p);
            }
            at = self.parent(p);
        }
        None
    }
    fn strings_of(&self, id: NodeId) -> Vec<String> {
        let mut v = Vec::new();
        for i in self.under(id) {
            v.push(self.spoken(i));
            if let Some(n) = self.node(i) {
                v.extend(n.label().map(str::to_string));
                v.extend(n.value().map(str::to_string));
                v.extend(n.description().map(str::to_string));
            }
        }
        v
    }
    fn strings(&self) -> Vec<String> {
        self.strings_of(self.root())
    }
    fn says(&self, text: &str) -> bool {
        self.strings().iter().any(|s| s.contains(text))
    }
    fn buttons_in(&self, from: NodeId, name: &str) -> Vec<NodeId> {
        self.under(from).into_iter().filter(|id| is_button(self.role(*id)) && self.spoken(*id) == name).collect()
    }
    fn button(&self, name: &str) -> Option<NodeId> {
        self.buttons_in(self.root(), name).into_iter().next()
    }
    fn items(&self) -> Vec<NodeId> {
        self.reachable().into_iter().filter(|id| self.role(*id) == AkRole::ListItem).collect()
    }
    fn item_starting(&self, prefix: &str) -> Option<NodeId> {
        self.items().into_iter().find(|id| self.spoken(*id).starts_with(prefix))
    }
    fn items_holding(&self, part: &str) -> Vec<NodeId> {
        self.items().into_iter().filter(|id| self.spoken(*id).contains(part)).collect()
    }
    fn index_of(&self, id: NodeId) -> usize {
        self.reachable().iter().position(|i| *i == id).unwrap_or(usize::MAX)
    }
    fn dump(&self) -> String {
        self.reachable()
            .iter()
            .map(|id| {
                let n = self.node(*id).unwrap();
                format!("{id:?} {:?} {:?} value={:?}", n.role(), self.spoken(*id), n.value())
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    // ---- the compose window

    /// The text field named « To », anywhere in the tree.
    fn to_field(&self) -> Option<NodeId> {
        self.reachable().into_iter().find(|id| is_field(self.role(*id)) && self.spoken(*id) == TO)
    }
    fn compose(&self) -> Option<NodeId> {
        let to = self.to_field()?;
        self.window_of(to, &[AkRole::Dialog, AkRole::AlertDialog, AkRole::Window, AkRole::Pane])
    }
    fn compose_open(&self) -> bool {
        self.to_field().is_some()
    }
    fn field(&self, f: F) -> Option<NodeId> {
        let win = self.compose()?;
        let fields: Vec<NodeId> = self.under(win).into_iter().filter(|id| is_field(self.role(*id))).collect();
        match f {
            F::To => fields.into_iter().find(|id| self.spoken(*id) == TO),
            F::Cc => fields.into_iter().find(|id| self.spoken(*id) == CC),
            F::Subject => fields.into_iter().find(|id| self.spoken(*id) == SUBJECT),
            F::Body => fields.into_iter().find(|id| self.role(*id) == AkRole::MultilineTextInput),
        }
    }
    fn values(&self) -> [String; 4] {
        [F::To, F::Cc, F::Subject, F::Body].map(|f| self.field(f).map(|id| self.value(id)).unwrap_or_else(|| format!("<no {f:?} field>")))
    }
    fn compose_strings(&self) -> Vec<String> {
        self.compose().map(|w| self.strings_of(w)).unwrap_or_default()
    }

    // ---- SN6's question

    /// The question that holds « Send it? ».
    fn question(&self) -> Option<NodeId> {
        let at = self.reachable().into_iter().find(|id| self.spoken(*id) == SEND_IT)?;
        self.window_of(at, &[AkRole::Dialog, AkRole::AlertDialog])
    }
    /// Its lines: its descendants with no child that are not buttons, by their spoken names, in tree order.
    fn lines(&self, q: NodeId) -> Vec<String> {
        self.under(q)
            .into_iter()
            .filter(|id| *id != q && self.node(*id).is_some_and(|n| n.children().is_empty()) && !is_button(self.role(*id)))
            .map(|id| self.spoken(id))
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum F {
    To,
    Cc,
    Subject,
    Body,
}

// ======================================================================= pressing, as she does

fn act(app: &mut App, id: NodeId, action: Action) {
    app.a11y_action(ActionRequest { action, target_tree: TreeId::ROOT, target_node: id, data: None });
    frames(app, 3);
}

/// A screen reader's Click on `id`.
fn click(app: &mut App, id: NodeId) {
    act(app, id, Action::Click);
}

/// The pointer's click at the centre of the node's bounds (C-SAY SY4: every node drawn carries them).
fn pointer(app: &mut App, t: &T, id: NodeId, what: &str) {
    let b = t.node(id).and_then(|n| n.bounds()).unwrap_or_else(|| panic!("{what} carries its bounds, for the pointer to click it:\n{}", t.dump()));
    app.handle_click((b.x0 + b.x1) * 0.5, (b.y0 + b.y1) * 0.5);
    frames(app, 3);
}

fn inbox_open(app: &App) -> bool {
    app.window_index_of(WindowKind::Inbox).is_some()
}

/// The inbox open and on top.
fn open_inbox(app: &mut App) -> T {
    if !inbox_open(app) {
        app.focus_or_toggle(WindowKind::Inbox);
        frames(app, 3);
    }
    assert!(inbox_open(app), "the inbox opens");
    T::of(app)
}

/// The inbox back at its list (Backspace goes back one level, CM27).
fn to_list(app: &mut App) -> T {
    open_inbox(app);
    for _ in 0..3 {
        press(app, NamedKey::Backspace);
    }
    T::of(app)
}

/// Her contact's entry opened from the list.
fn open_entry(app: &mut App, prefix: &str) -> T {
    let t = to_list(app);
    let id = t.item_starting(prefix).unwrap_or_else(|| panic!("an entry « {prefix}… » in the inbox's list:\n{}", t.dump()));
    click(app, id);
    T::of(app)
}

/// A message's line opened, in the entry shown.
fn open_line(app: &mut App, part: &str) -> T {
    let t = T::of(app);
    let id = *t.items_holding(part).first().unwrap_or_else(|| panic!("a message's line holding « {part} »:\n{}", t.dump()));
    click(app, id);
    T::of(app)
}

/// « Write » pressed in the inbox by a screen reader's Click; the compose window opens.
fn write(app: &mut App) -> T {
    let t = open_inbox(app);
    let w = t.button(WRITE).unwrap_or_else(|| panic!("« {WRITE} » is a button of the inbox:\n{}", t.dump()));
    click(app, w);
    let t = T::of(app);
    assert!(t.compose_open(), "« {WRITE} » opens the compose window, its field « {TO} » in the tree:\n{}", t.dump());
    t
}

/// Tab until the focus is on the node `want` finds (at most 40 presses).
fn tab_to(app: &mut App, what: &str, want: impl Fn(&T) -> Option<NodeId>) {
    for _ in 0..40 {
        let t = T::of(app);
        if want(&t).is_some_and(|id| id == t.focus()) {
            return;
        }
        press(app, NamedKey::Tab);
    }
    let t = T::of(app);
    panic!("Tab does not bring the focus to {what}:\n{}", t.dump());
}

fn fill(app: &mut App, f: F, text: &str) {
    tab_to(app, &format!("the field {f:?}"), move |t| t.field(f));
    type_text(app, text);
}

/// « To », the subject and the body written as she types them.
fn compose(app: &mut App, to: &str, subject: &str, body: &str) {
    fill(app, F::To, to);
    fill(app, F::Subject, subject);
    fill(app, F::Body, body);
    let t = T::of(app);
    let [v_to, _, v_subject, v_body] = t.values();
    assert!(
        v_to.contains(to) && v_subject == subject && v_body == body,
        "the fields hold what she typed: To {v_to:?}, Subject {v_subject:?}, body {v_body:?}:\n{}",
        t.dump()
    );
}

/// The compose window's « Send », pressed by a screen reader's Click.
fn press_send(app: &mut App) {
    let t = T::of(app);
    let win = t.compose().unwrap_or_else(|| panic!("the compose window is open:\n{}", t.dump()));
    let send = *t.buttons_in(win, SEND).first().unwrap_or_else(|| panic!("« {SEND} » is a button of the compose window:\n{}", t.dump()));
    click(app, send);
}

/// The question, waited for (at most 60 s).
fn the_question(app: &mut App) -> (T, NodeId) {
    let ok = until(app, 60, |a| T::of(a).question().is_some());
    let t = T::of(app);
    assert!(ok, "SN6: a question opens, holding « {SEND_IT} »:\n{}", t.dump());
    let q = t.question().unwrap();
    (t, q)
}

fn question_button(t: &T, q: NodeId, name: &str) -> NodeId {
    let b = t.buttons_in(q, name);
    assert_eq!(b.len(), 1, "SN6: the question has one « {name} », a button in the tree:\n{}", t.dump());
    b[0]
}

/// Waits until the server has accepted `n` messages in all, then until the compose window has closed.
fn accepted(f: &mut Fx, n: usize, what: &str) {
    let smtp = &f.smtp;
    let ok = until(&mut f.app, 60, |_| smtp.accepted().len() >= n);
    let t = T::of(&mut f.app);
    assert!(ok, "{what}: the submission server accepted {n} message(s), it accepted {} (received {}):\n{}", f.smtp.accepted().len(), f.smtp.received().len(), t.dump());
    let closed = until(&mut f.app, 20, |a| !T::of(a).compose_open());
    assert!(closed, "{what}: a send that left closes the compose window:\n{}", T::of(&mut f.app).dump());
    frames(&mut f.app, 5);
}

/// Every file under `dir`, by path.
fn all_files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if let Ok(b) = std::fs::read(&p) {
                out.insert(p, b);
            }
        }
    }
    out
}

fn data_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("SOVEREIGN_DATA_DIR").expect("each launch has a profile of its own"))
}

/// The strings of the tree that look like a library's notation.
fn notation(t: &T) -> Vec<String> {
    t.strings().into_iter().filter(|s| LIBRARY_NOTATION.iter().any(|n| s.contains(n))).collect()
}

// ======================================================================= the scripted submission server

/// A scripted submission server: SMTP over implicit TLS (the connection is TLS from its first byte, as on port
/// 465), small and recording, enough of RFC 5321 and of SMTP AUTH (`PLAIN`, `LOGIN`) for a real client. See the
/// header for why it is not the engine's.
pub(super) mod submission {
    use std::collections::HashMap;
    use std::net::SocketAddr;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
    use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio_rustls::TlsAcceptor;

    use crate::gate_support::Chain;

    const READ_BOUND: Duration = Duration::from_secs(30);

    /// One message read whole: the login of its connection, its envelope and its bytes (dot-stuffing undone).
    #[derive(Clone, Debug, Default)]
    pub(crate) struct Received {
        pub(crate) login: Option<String>,
        pub(crate) mail_from: Option<String>,
        pub(crate) rcpt_to: Vec<String>,
        pub(crate) data: Vec<u8>,
        pub(crate) accepted: bool,
    }

    #[derive(Default)]
    struct State {
        users: HashMap<String, String>,
        refuse_login: bool,
        refuse_recipient: Option<String>,
        refuse_message: bool,
        cut: bool,
        hold: bool,
        released: bool,
        holding: bool,
        connections: usize,
        received: Vec<Received>,
    }

    pub(crate) struct Submission {
        pub(crate) host: String,
        addr: SocketAddr,
        state: Arc<Mutex<State>>,
    }

    impl Submission {
        /// Starts on an ephemeral loopback port, presenting `chain` for `host`.
        pub(crate) async fn start(host: &str, chain: Chain) -> Submission {
            let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
            let addr = listener.local_addr().unwrap();
            let state = Arc::new(Mutex::new(State::default()));
            let certs: Vec<CertificateDer<'static>> = chain.certs.iter().map(|c| CertificateDer::from(c.clone())).collect();
            let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(chain.key.clone()));
            let cfg = rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
                .with_safe_default_protocol_versions()
                .expect("protocol versions")
                .with_no_client_auth()
                .with_single_cert(certs, key)
                .expect("server certificate");
            let acceptor = TlsAcceptor::from(Arc::new(cfg));
            let (st, name) = (state.clone(), host.to_string());
            tokio::spawn(async move {
                loop {
                    let Ok((tcp, _)) = listener.accept().await else { break };
                    st.lock().unwrap().connections += 1;
                    let (acceptor, st2, name2) = (acceptor.clone(), st.clone(), name.clone());
                    tokio::spawn(async move {
                        let Ok(Ok(tls)) = tokio::time::timeout(READ_BOUND, acceptor.accept(tcp)).await else { return };
                        let _ = serve(tls, st2, &name2).await;
                    });
                }
            });
            Submission { host: host.to_string(), addr, state }
        }
        pub(crate) fn port(&self) -> u16 {
            self.addr.port()
        }
        pub(crate) fn add_user(&self, user: &str, password: &str) {
            self.state.lock().unwrap().users.insert(user.to_string(), password.to_string());
        }
        /// From now on every login is refused (`535`).
        pub(crate) fn refuse_login(&self) {
            self.state.lock().unwrap().refuse_login = true;
        }
        /// From now on `RCPT TO` naming `address` is refused (`550`).
        pub(crate) fn refuse_recipient(&self, address: &str) {
            self.state.lock().unwrap().refuse_recipient = Some(address.to_string());
        }
        /// From now on a message read whole is refused (`554`).
        pub(crate) fn refuse_message(&self) {
            self.state.lock().unwrap().refuse_message = true;
        }
        /// From now on, once a message is read whole, the connection closes before the server's last answer.
        pub(crate) fn cut_before_last_answer(&self) {
            self.state.lock().unwrap().cut = true;
        }
        /// From now on, once a message is read whole, the server's last answer waits until [`Submission::release`]
        /// (two minutes at most). Added for v0.0.15's audit (2026-12-18): a send under way.
        pub(crate) fn hold_last_answer(&self) {
            let mut st = self.state.lock().unwrap();
            st.hold = true;
            st.released = false;
        }
        pub(crate) fn release(&self) {
            self.state.lock().unwrap().released = true;
        }
        /// A message is read whole and its last answer is being held.
        pub(crate) fn holding(&self) -> bool {
            self.state.lock().unwrap().holding
        }
        pub(crate) fn connections(&self) -> usize {
            self.state.lock().unwrap().connections
        }
        pub(crate) fn received(&self) -> Vec<Received> {
            self.state.lock().unwrap().received.clone()
        }
        pub(crate) fn accepted(&self) -> Vec<Received> {
            self.received().into_iter().filter(|r| r.accepted).collect()
        }
    }

    fn b64(text: &str) -> String {
        const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let (mut out, mut buf, mut bits) = (Vec::new(), 0u32, 0u32);
        for c in text.trim().bytes() {
            if c == b'=' {
                break;
            }
            let Some(v) = T.iter().position(|x| *x == c) else { continue };
            buf = (buf << 6) | v as u32;
            bits += 6;
            if bits >= 8 {
                bits -= 8;
                out.push((buf >> bits) as u8);
                buf &= (1 << bits) - 1;
            }
        }
        String::from_utf8_lossy(&out).into_owned()
    }

    fn bracketed(arg: &str) -> String {
        match (arg.find('<'), arg.find('>')) {
            (Some(a), Some(b)) if a < b => arg[a + 1..b].to_string(),
            _ => arg.trim().to_string(),
        }
    }

    struct Conn<S> {
        tls: S,
        buf: Vec<u8>,
    }

    impl<S: AsyncRead + AsyncWrite + Unpin> Conn<S> {
        async fn more(&mut self) -> std::io::Result<bool> {
            let mut chunk = [0u8; 8192];
            let n = match tokio::time::timeout(READ_BOUND, self.tls.read(&mut chunk)).await {
                Ok(r) => r?,
                Err(_) => return Ok(false),
            };
            self.buf.extend_from_slice(&chunk[..n]);
            Ok(n > 0)
        }
        async fn line(&mut self) -> std::io::Result<Option<String>> {
            loop {
                if let Some(i) = self.buf.windows(2).position(|w| w == b"\r\n") {
                    let line: Vec<u8> = self.buf.drain(..i + 2).take(i).collect();
                    return Ok(Some(String::from_utf8_lossy(&line).into_owned()));
                }
                if !self.more().await? {
                    return Ok(None);
                }
            }
        }
        async fn data(&mut self) -> std::io::Result<Option<Vec<u8>>> {
            loop {
                if self.buf.starts_with(b".\r\n") {
                    self.buf.drain(..3);
                    return Ok(Some(Vec::new()));
                }
                if let Some(i) = self.buf.windows(5).position(|w| w == b"\r\n.\r\n") {
                    let raw: Vec<u8> = self.buf.drain(..i + 5).take(i + 2).collect();
                    let text = raw.split(|b| *b == b'\n').map(|l| if l.first() == Some(&b'.') { &l[1..] } else { l }).collect::<Vec<_>>().join(&b'\n');
                    return Ok(Some(text));
                }
                if !self.more().await? {
                    return Ok(None);
                }
            }
        }
        async fn say(&mut self, text: &str) -> std::io::Result<()> {
            self.tls.write_all(text.as_bytes()).await?;
            self.tls.flush().await
        }
    }

    async fn serve<S: AsyncRead + AsyncWrite + Unpin>(tls: S, state: Arc<Mutex<State>>, host: &str) -> std::io::Result<()> {
        let mut c = Conn { tls, buf: Vec::new() };
        c.say(&format!("220 {host} ESMTP the shell tests' submission server\r\n")).await?;
        let mut login: Option<String> = None;
        let mut tx: Option<Received> = None;
        while let Some(line) = c.line().await? {
            let (verb, arg) = match line.split_once(' ') {
                Some((v, a)) => (v.to_ascii_uppercase(), a.to_string()),
                None => (line.to_ascii_uppercase(), String::new()),
            };
            match verb.as_str() {
                "EHLO" => c.say(&format!("250-{host}\r\n250-AUTH PLAIN LOGIN\r\n250-8BITMIME\r\n250 SMTPUTF8\r\n")).await?,
                "HELO" => c.say(&format!("250 {host}\r\n")).await?,
                "AUTH" => {
                    let mut parts = arg.split_whitespace();
                    let mechanism = parts.next().unwrap_or("").to_ascii_uppercase();
                    let initial = parts.next().map(str::to_string);
                    let (user, password) = match mechanism.as_str() {
                        "PLAIN" => {
                            let response = match initial {
                                Some(r) => r,
                                None => {
                                    c.say("334 \r\n").await?;
                                    match c.line().await? {
                                        Some(l) => l,
                                        None => return Ok(()),
                                    }
                                }
                            };
                            let decoded = b64(&response);
                            let mut fields = decoded.split('\0');
                            let _ = fields.next();
                            (fields.next().unwrap_or("").to_string(), fields.next().unwrap_or("").to_string())
                        }
                        "LOGIN" => {
                            let user = match initial {
                                Some(u) => b64(&u),
                                None => {
                                    c.say("334 VXNlcm5hbWU6\r\n").await?;
                                    match c.line().await? {
                                        Some(l) => b64(&l),
                                        None => return Ok(()),
                                    }
                                }
                            };
                            c.say("334 UGFzc3dvcmQ6\r\n").await?;
                            let password = match c.line().await? {
                                Some(l) => b64(&l),
                                None => return Ok(()),
                            };
                            (user, password)
                        }
                        _ => {
                            c.say("504 5.5.4 Unrecognized authentication type\r\n").await?;
                            continue;
                        }
                    };
                    let ok = {
                        let st = state.lock().unwrap();
                        !st.refuse_login && st.users.get(&user).is_some_and(|p| *p == password)
                    };
                    if ok {
                        login = Some(user);
                        c.say("235 2.7.0 Authentication successful\r\n").await?;
                    } else {
                        c.say("535 5.7.8 Authentication credentials invalid\r\n").await?;
                    }
                }
                "MAIL" => {
                    if login.is_none() {
                        c.say("530 5.7.0 Authentication required\r\n").await?;
                        continue;
                    }
                    tx = Some(Received { login: login.clone(), mail_from: Some(bracketed(&arg)), ..Received::default() });
                    c.say("250 2.1.0 Ok\r\n").await?;
                }
                "RCPT" => {
                    let Some(t) = tx.as_mut() else {
                        c.say("503 5.5.1 Error: need MAIL command\r\n").await?;
                        continue;
                    };
                    let address = bracketed(&arg);
                    let refused = state.lock().unwrap().refuse_recipient.as_ref().is_some_and(|r| r.eq_ignore_ascii_case(&address));
                    if refused {
                        c.say(&format!("550 5.1.1 <{address}>: Recipient address rejected: User unknown\r\n")).await?;
                    } else {
                        t.rcpt_to.push(address);
                        c.say("250 2.1.5 Ok\r\n").await?;
                    }
                }
                "DATA" => {
                    if tx.as_ref().map_or(true, |t| t.rcpt_to.is_empty()) {
                        c.say("554 5.5.1 Error: no valid recipients\r\n").await?;
                        continue;
                    }
                    c.say("354 End data with <CR><LF>.<CR><LF>\r\n").await?;
                    let Some(data) = c.data().await? else { return Ok(()) };
                    let (cut, refuse) = {
                        let st = state.lock().unwrap();
                        (st.cut, st.refuse_message)
                    };
                    let mut done = tx.take().unwrap_or_default();
                    done.data = data;
                    done.accepted = !cut && !refuse;
                    state.lock().unwrap().received.push(done);
                    if state.lock().unwrap().hold {
                        state.lock().unwrap().holding = true;
                        let end = std::time::Instant::now() + Duration::from_secs(120);
                        while !state.lock().unwrap().released && std::time::Instant::now() < end {
                            tokio::time::sleep(Duration::from_millis(20)).await;
                        }
                        let mut st = state.lock().unwrap();
                        st.holding = false;
                        st.hold = false;
                    }
                    if cut {
                        let _ = c.tls.shutdown().await;
                        return Ok(());
                    }
                    if refuse {
                        c.say("554 5.7.1 Message rejected\r\n").await?;
                    } else {
                        c.say("250 2.0.0 Ok: queued\r\n").await?;
                    }
                }
                "RSET" => {
                    tx = None;
                    c.say("250 2.0.0 Ok\r\n").await?;
                }
                "NOOP" => c.say("250 2.0.0 Ok\r\n").await?,
                "QUIT" => {
                    c.say("221 2.0.0 Bye\r\n").await?;
                    return Ok(());
                }
                _ => c.say("502 5.5.2 Error: command not recognized\r\n").await?,
            }
        }
        Ok(())
    }
}

// ======================================================================= the scenarios

/// The buttons a Tab cycle visits from where the focus stands, by their names, in order.
fn tab_cycle(app: &mut App) -> Vec<(NodeId, AkRole, String)> {
    let start = T::of(app).focus();
    let mut seq = Vec::new();
    for _ in 0..60 {
        let t = T::of(app);
        let f = t.focus();
        seq.push((f, t.role(f), t.spoken(f)));
        press(app, NamedKey::Tab);
        if T::of(app).focus() == start {
            break;
        }
    }
    seq
}

/// SN4: at this level, `last` are buttons of the tree, and Tab reaches them after every other button it visits.
fn after_the_others(app: &mut App, level: &str, last: &[&str]) {
    let t = T::of(app);
    for name in last {
        assert!(t.button(name).is_some(), "SN4: « {name} » is a button of the tree at {level}:\n{}", t.dump());
    }
    let seq = tab_cycle(app);
    let buttons: Vec<String> = seq.iter().filter(|(_, r, _)| is_button(*r)).map(|(_, _, n)| n.clone()).collect();
    let mut first_of_last = usize::MAX;
    for name in last {
        let at = buttons.iter().position(|b| b == name).unwrap_or_else(|| panic!("SN4: Tab reaches « {name} » at {level}: {seq:#?}"));
        first_of_last = first_of_last.min(at);
    }
    for (i, b) in buttons.iter().enumerate() {
        if !last.contains(&b.as_str()) {
            assert!(i < first_of_last, "SN4: at {level}, « {b} », a button already there, comes before {last:?} by Tab: {buttons:?}");
        }
    }
}

/// Tab until the focus is on the button `name`; then `key`.
fn press_by_key(app: &mut App, name: &str, key: NamedKey) {
    let n = name.to_string();
    tab_to(app, &format!("« {name} »"), move |t| t.button(&n));
    press(app, key);
}

/// « Cancel » on a compose window with nothing written closes it without asking (SN4).
fn cancel_empty(app: &mut App) {
    close_by(app, Close::Cancel);
    let t = T::of(app);
    assert!(!t.compose_open() && !t.says(DISCARD_Q), "SN4: « {CANCEL} » closes a compose window with nothing written, without asking:\n{}", t.dump());
}

/// The three ways to close the compose window (SN4).
#[derive(Clone, Copy, Debug)]
enum Close {
    /// « Cancel », by a screen reader's Click.
    Cancel,
    /// Escape, the focus in the window.
    Escape,
    /// The window closed as its × does (`App::request_close_window` on the window on top, the one that holds the
    /// compose window).
    Window,
}

fn close_by(app: &mut App, how: Close) {
    match how {
        Close::Cancel => {
            let t = T::of(app);
            let win = t.compose().unwrap_or_else(|| panic!("the compose window is open:\n{}", t.dump()));
            let cancel = *t.buttons_in(win, CANCEL).first().unwrap_or_else(|| panic!("« {CANCEL} » in the compose window:\n{}", t.dump()));
            click(app, cancel);
        }
        Close::Escape => press(app, NamedKey::Escape),
        Close::Window => {
            let wi = app.windows.len().checked_sub(1).expect("a window is open");
            app.request_close_window(wi);
            frames(app, 3);
        }
    }
}

/// The question « Discard this message? », waited for (at most 10 s).
fn the_discard_question(app: &mut App, what: &str) -> (T, NodeId) {
    let find = |t: &T| {
        let at = t.reachable().into_iter().find(|id| t.spoken(*id).contains(DISCARD_Q))?;
        if matches!(t.role(at), AkRole::Dialog | AkRole::AlertDialog) {
            Some(at)
        } else {
            t.window_of(at, &[AkRole::Dialog, AkRole::AlertDialog])
        }
    };
    let ok = until(app, 10, |a| find(&T::of(a)).is_some());
    let t = T::of(app);
    assert!(ok, "SN4: {what} with text written asks « {DISCARD_Q} », a dialog of the tree:\n{}", t.dump());
    let q = find(&t).unwrap();
    (t, q)
}

/// The question's button `name`: there, a button of the tree.
fn discard_button(t: &T, q: NodeId, name: &str) -> NodeId {
    *t.buttons_in(q, name).first().unwrap_or_else(|| panic!("SN4: the question has « {name} », a button of the tree:\n{}", t.dump()))
}

/// The question's answer `name`, by the keyboard (Tab to it, then Enter) or by the pointer.
fn answer(app: &mut App, name: &str, by_pointer: bool) {
    let n = name.to_string();
    if by_pointer {
        let (t, q) = the_discard_question(app, "the close");
        let b = discard_button(&t, q, name);
        pointer(app, &t, b, &format!("« {name} »"));
    } else {
        tab_to(app, &format!("the question's « {name} »"), move |t| t.reachable().into_iter().find(|id| is_button(t.role(*id)) && t.spoken(*id) == n));
        press(app, NamedKey::Enter);
    }
}

/// A thread of the workspace, made as the « + » menu's New lane makes one; its id.
fn new_thread(app: &mut App, name: &str) -> String {
    app.open_new_thread_prompt();
    assert!(app.new_thread_prompt.is_some(), "setup: the name prompt opens");
    app.prompt_step(crate::new_thread::PromptStep::Create(name.into()));
    frames(app, 3);
    app.lane_labels.iter().find(|l| l.name == name).map(|l| l.thread_id.clone()).unwrap_or_else(|| panic!("setup: a lane named {name:?}"))
}

/// The thread chooser « Make a document » uses (CM28), answered: the thread named `thread` chosen by a screen
/// reader's Click on its list item, then the chooser's button that is not « Cancel ».
fn choose_thread(app: &mut App, thread: &str) {
    let find = |t: &T| t.items().into_iter().find(|id| t.spoken(*id).contains(thread));
    let ok = until(app, 10, |a| find(&T::of(a)).is_some());
    let t = T::of(app);
    assert!(ok, "SN4: « {SAVE_DRAFT} » asks for the thread, as « Make a document » does, « {thread} » among its items:\n{}", t.dump());
    click(app, find(&t).unwrap());
    let t = T::of(app);
    let item = find(&t).unwrap();
    let chooser = t.window_of(item, &[AkRole::Dialog, AkRole::AlertDialog]).unwrap_or_else(|| panic!("SN4: the chooser is a dialog:\n{}", t.dump()));
    let confirm = t
        .under(chooser)
        .into_iter()
        .find(|id| is_button(t.role(*id)) && t.spoken(*id) != CANCEL)
        .unwrap_or_else(|| panic!("SN4: the chooser confirms its choice by a button:\n{}", t.dump()));
    click(app, confirm);
}

mod scenarios {
    use super::*;

    // ------------------------------------------------------------------ SN4, the buttons

    /// SN4: « Write » at the list and at a contact's messages, in the tree by that name, reached by Tab after the
    /// buttons already there.
    pub(super) fn sn4_write_at_every_level_reached_by_tab_after_the_buttons_already_there() {
        let mut f = with_mail("sn4-write", false);
        to_list(&mut f.app);
        after_the_others(&mut f.app, "the inbox's list", &[WRITE]);
        open_entry(&mut f.app, "Dave, ");
        after_the_others(&mut f.app, "a contact's messages", &[WRITE]);
        open_line(&mut f.app, S_DAVE);
        after_the_others(&mut f.app, "an opened message", &[WRITE]);
        done(f);
    }

    /// SN4: « Reply » on an opened message, in the tree by that name, reached by Tab after the buttons already
    /// there, as « Write » is.
    pub(super) fn sn4_reply_on_an_opened_message_reached_by_tab_after_the_buttons_already_there() {
        let mut f = with_mail("sn4-reply", false);
        open_entry(&mut f.app, "Dave, ");
        open_line(&mut f.app, S_DAVE);
        after_the_others(&mut f.app, "an opened message", &[WRITE, REPLY]);
        done(f);
    }

    /// CM23 with C-SEND SN1: reading's switch on and sending's own switch off (set by the test, whatever the release
    /// ships, through `switch_sending_off_for_tests`), compose and send
    /// cannot be reached: no « Write » at the inbox's list nor at an opened message, no « Reply », no « Send »,
    /// Ctrl+Enter opens nothing, and nothing reaches the submission server; reading works as before (the set-up
    /// fetched her mail).
    pub(super) fn cm23_with_sendings_own_switch_off_compose_and_send_cannot_be_reached() {
        let mut f = with_mail_sending_off("cm23-sending-off");
        let t = to_list(&mut f.app);
        for name in [WRITE, REPLY, SEND] {
            assert!(t.button(name).is_none(), "CM23: with sending's switch off, no « {name} » at the inbox's list:\n{}", t.dump());
        }
        ctrl_enter(&mut f.app);
        let t = T::of(&mut f.app);
        assert!(!t.compose_open(), "CM23: with sending's switch off, Ctrl+Enter opens no compose window:\n{}", t.dump());
        open_entry(&mut f.app, "Dave, ");
        open_line(&mut f.app, S_DAVE);
        let t = T::of(&mut f.app);
        for name in [WRITE, REPLY, SEND] {
            assert!(t.button(name).is_none(), "CM23: with sending's switch off, no « {name} » at an opened message:\n{}", t.dump());
        }
        ctrl_enter(&mut f.app);
        let t = T::of(&mut f.app);
        assert!(!t.compose_open(), "CM23: with sending's switch off, Ctrl+Enter at an opened message opens nothing:\n{}", t.dump());
        assert_eq!(f.smtp.connections(), 0, "CM23: with sending's switch off, nothing reaches the submission server");
        done(f);
    }

    /// SN4: « Write » and « Reply » pressed by Enter and by Space, as the others are; « Reply » opens the window
    /// for that message (its « To » the address it is shown from, SN7).
    pub(super) fn sn4_write_and_reply_pressed_by_enter_and_by_space() {
        let mut f = with_mail("sn4-keys", false);
        for key in [NamedKey::Enter, NamedKey::Space] {
            to_list(&mut f.app);
            press_by_key(&mut f.app, WRITE, key);
            let t = T::of(&mut f.app);
            assert!(t.compose_open(), "SN4: « {WRITE} » pressed by {key:?} opens the compose window:\n{}", t.dump());
            cancel_empty(&mut f.app);
        }
        for key in [NamedKey::Enter, NamedKey::Space] {
            open_entry(&mut f.app, "Dave, ");
            open_line(&mut f.app, S_DAVE);
            press_by_key(&mut f.app, REPLY, key);
            let t = T::of(&mut f.app);
            assert!(t.compose_open(), "SN4: « {REPLY} » pressed by {key:?} opens the compose window:\n{}", t.dump());
            let to = t.field(F::To).map(|id| t.value(id)).unwrap_or_default();
            assert!(to.contains(DAVE), "SN4, SN7: « {REPLY} » fills « {TO} » with the address the message is shown from: {to:?}");
            // Its « To » and subject are filled: « Cancel » asks, and « Discard » closes it.
            close_by(&mut f.app, Close::Cancel);
            let (t, q) = the_discard_question(&mut f.app, "« Cancel » on a reply");
            click(&mut f.app, discard_button(&t, q, DISCARD));
            assert!(!T::of(&mut f.app).compose_open(), "SN4: « {DISCARD} » closes the window");
        }
        done(f);
    }

    // ------------------------------------------------------------------ SN4, the window

    /// SN4: the account it sends from; « To », « Cc », the subject and the body as text fields named by their
    /// labels; « Send » and « Cancel » buttons named as drawn.
    pub(super) fn sn4_the_compose_window_its_fields_and_buttons_named() {
        let mut f = with_mail("sn4-window", false);
        let t = write(&mut f.app);
        let win = t.compose().unwrap_or_else(|| panic!("the compose window is a window of the tree:\n{}", t.dump()));
        for (f_, name) in [(F::To, TO), (F::Cc, CC), (F::Subject, SUBJECT)] {
            assert!(t.field(f_).is_some(), "SN4: « {name} » is a text field of the window, named by its label:\n{}", t.dump());
        }
        let body = t.field(F::Body).unwrap_or_else(|| panic!("SN4: the body is a text field of the window (multiline):\n{}", t.dump()));
        let body_name = t.spoken(body);
        assert!(!body_name.is_empty(), "SN4: the body's field is named by its label:\n{}", t.dump());
        assert!(!crate::a11y_bounds::drawn(&body_name).is_empty(), "SN4: the body's name, « {body_name} », is its label as drawn");
        for name in [SEND, CANCEL] {
            assert_eq!(t.buttons_in(win, name).len(), 1, "SN4: « {name} » is a button of the window:\n{}", t.dump());
            assert!(!crate::a11y_bounds::drawn(name).is_empty(), "SN4: « {name} » is drawn as it is named");
        }
        assert!(t.strings_of(win).iter().any(|s| s.contains(USER_ONE)), "SN4: the window shows the account it sends from, {USER_ONE}:\n{}", t.dump());
        done(f);
    }

    /// SN4: Tab and Shift+Tab move through the window in order.
    pub(super) fn sn4_tab_and_shift_tab_move_through_the_window_in_order() {
        let mut f = with_mail("sn4-order", false);
        write(&mut f.app);
        tab_to(&mut f.app, "« To »", |t| t.field(F::To));
        let forward = tab_cycle(&mut f.app);
        let t = T::of(&mut f.app);
        let at = |id: Option<NodeId>, what: &str| -> usize {
            let id = id.unwrap_or_else(|| panic!("{what} in the window:\n{}", t.dump()));
            forward.iter().position(|(i, _, _)| *i == id).unwrap_or_else(|| panic!("SN4: Tab reaches {what}: {forward:#?}"))
        };
        let win = t.compose().unwrap();
        let (to, cc, subject, body) = (at(t.field(F::To), "« To »"), at(t.field(F::Cc), "« Cc »"), at(t.field(F::Subject), "the subject"), at(t.field(F::Body), "the body"));
        let send = at(t.buttons_in(win, SEND).first().copied(), "« Send »");
        let cancel = at(t.buttons_in(win, CANCEL).first().copied(), "« Cancel »");
        assert!(to < cc && cc < subject && subject < body && body < send && body < cancel, "SN4: by Tab, « To », « Cc », the subject, the body, then « Send » and « Cancel »: {forward:#?}");
        // Shift+Tab, from « To » again: the same stops, the other way round.
        tab_to(&mut f.app, "« To »", |t| t.field(F::To));
        let start = T::of(&mut f.app).focus();
        let mut back = vec![start];
        for _ in 0..60 {
            shift_tab(&mut f.app);
            let now = T::of(&mut f.app).focus();
            if now == start {
                break;
            }
            back.push(now);
        }
        let mut expected: Vec<NodeId> = forward.iter().map(|(i, _, _)| *i).collect();
        expected[1..].reverse();
        assert_eq!(back, expected, "SN4: Shift+Tab visits the stops Tab visits, in the reverse order: forward {forward:#?}");
        done(f);
    }

    /// SN4: a line of the window says its keys.
    pub(super) fn sn4_a_line_of_the_window_says_its_keys() {
        let mut f = with_mail("sn4-keys-line", false);
        let t = write(&mut f.app);
        let line = t.compose_strings().into_iter().find(|s| ["Tab", "Shift+Tab", "Ctrl+Enter", "Esc"].iter().all(|k| s.contains(k)));
        assert!(line.is_some(), "SN4: one line of the window says « Tab », « Shift+Tab », « Ctrl+Enter » and « Esc »:\n{}", t.dump());
        done(f);
    }

    /// SN4: Ctrl+Enter sends as « Send » does.
    pub(super) fn sn4_ctrl_enter_sends_as_send_does() {
        let mut f = with_mail("sn4-ctrl-enter", false);
        write(&mut f.app);
        compose(&mut f.app, DAVE, "Sent by Ctrl and Enter", "Notes received, thank you.");
        ctrl_enter(&mut f.app);
        accepted(&mut f, 1, "SN4: Ctrl+Enter");
        let r = f.smtp.accepted().remove(0);
        assert_eq!(r.rcpt_to, vec![DAVE.to_string()], "SN4: the message went to « To »");
        assert!(contains(&r.data, b"Sent by Ctrl and Enter"), "SN4: the message sent is hers");
        assert_eq!(stored_with(&f.app, "Sent by Ctrl and Enter"), 1, "SN4, SN8: sent by Ctrl+Enter, it is stored as « Send » stores it");
        done(f);
    }

    /// SN4: the account it sends from is chosen when she has two; the message leaves from the one chosen.
    pub(super) fn sn4_the_account_chosen_when_she_has_two() {
        let mut f = with_mail("sn4-two-accounts", true);
        let t = write(&mut f.app);
        let win = t.compose().unwrap();
        let options: Vec<NodeId> =
            t.under(win).into_iter().filter(|id| matches!(t.role(*id), AkRole::RadioButton | AkRole::ListBoxOption | AkRole::MenuItemRadio)).collect();
        let named = |user: &str| options.iter().copied().find(|id| t.spoken(*id).contains(user));
        assert!(named(USER_ONE).is_some() && named(USER_TWO).is_some(), "SN4: each of her two accounts is a choice of the window:\n{}", t.dump());
        click(&mut f.app, named(USER_TWO).unwrap());
        compose(&mut f.app, DAVE, "From the second account", "Written from the other address.");
        press_send(&mut f.app);
        accepted(&mut f, 1, "SN4: the second account chosen");
        let r = f.smtp.accepted().remove(0);
        assert_eq!(r.login.as_deref(), Some(USER_TWO), "SN4: the account chosen logs in");
        assert_eq!(r.mail_from.as_deref(), Some(USER_TWO), "SN4: the message leaves from the account chosen");
        done(f);
    }

    /// SN4: « Nothing written is kept once it is […] sent: no draft is stored. »
    pub(super) fn sn4_no_draft_left_anywhere_after_a_send() {
        let mut f = with_mail("sn4-no-draft", false);
        let (subject, body) = ("Quince harvest plans", "Quince-marker-in-the-body for the harvest.");
        write(&mut f.app);
        compose(&mut f.app, DAVE, subject, body);
        press_send(&mut f.app);
        accepted(&mut f, 1, "SN4: a send");
        assert_eq!(stored_with(&f.app, body), 1, "SN4: the message stored as sent, once, and no other copy of it in her mail");
        if let Some(docs) = f.app.docs.clone() {
            let titles: Vec<String> = f.app.rt.block_on(docs.list(None)).map(|l| l.into_iter().map(|d| d.title).collect()).unwrap_or_default();
            assert!(!titles.iter().any(|d| d.contains("Quince")), "SN4: no document holds the message: {titles:?}");
        }
        let in_clear: Vec<PathBuf> = all_files(&data_dir()).into_iter().filter(|(_, b)| contains(b, b"Quince-marker")).map(|(p, _)| p).collect();
        assert!(in_clear.is_empty(), "SN4: no file of the profile holds the message's words in clear: {in_clear:?}");
        for when in ["after the send", "with the mail host opened again"] {
            if when != "after the send" {
                f.app.install_mail_host();
                frames(&mut f.app, 5);
            }
            let t = write(&mut f.app);
            assert_eq!(t.values(), [String::new(), String::new(), String::new(), String::new()], "SN4: « {WRITE} » {when} opens an empty window:\n{}", t.dump());
            cancel_empty(&mut f.app);
        }
        done(f);
    }

    /// SN4: closing the window with text written asks, by « Cancel », by Escape and by closing the window: « Discard
    /// this message? », « Discard » and « Keep writing » in the tree, the focus on « Keep writing »; « Keep writing »,
    /// by the keyboard and by the pointer, returns to the window with her text whole.
    pub(super) fn sn4_closing_with_text_written_asks_and_keep_writing_keeps_it_whole() {
        let mut f = with_mail("sn4-close-asks", false);
        write(&mut f.app);
        compose(&mut f.app, DAVE, "Half written", "A thought not finished");
        let written = T::of(&mut f.app).values();
        for (how, pointer_answer) in [(Close::Cancel, false), (Close::Escape, true), (Close::Window, false), (Close::Cancel, true)] {
            tab_to(&mut f.app, "the body", |t| t.field(F::Body));
            close_by(&mut f.app, how);
            let (t, q) = the_discard_question(&mut f.app, &format!("{how:?}"));
            discard_button(&t, q, DISCARD);
            discard_button(&t, q, SAVE_DRAFT);
            let keep = discard_button(&t, q, KEEP_WRITING);
            assert_eq!(t.focus(), keep, "SN4: the focus on « {KEEP_WRITING} » ({how:?}):\n{}", t.dump());
            if pointer_answer {
                pointer(&mut f.app, &t, keep, "« Keep writing »");
            } else {
                press(&mut f.app, NamedKey::Enter);
            }
            let t = T::of(&mut f.app);
            assert!(!t.says(DISCARD_Q) && t.compose_open(), "SN4: « {KEEP_WRITING} » ({how:?}, pointer {pointer_answer}) returns to the window:\n{}", t.dump());
            assert_eq!(t.values(), written, "SN4: her text whole after « {KEEP_WRITING} » ({how:?})");
        }
        assert_eq!(f.smtp.connections(), 0, "SN4: closing sends nothing");
        done(f);
    }

    /// SN4: « Discard », by the keyboard and by the pointer, closes the window, and nothing of the text is kept
    /// anywhere.
    pub(super) fn sn4_discard_closes_and_keeps_nothing() {
        let mut f = with_mail("sn4-discard", false);
        for (n, pointer_answer) in [(1, false), (2, true)] {
            let marker = format!("Medlar-marker-{n} of a message she gives up");
            write(&mut f.app);
            compose(&mut f.app, DAVE, &format!("Given up {n}"), &marker);
            close_by(&mut f.app, Close::Cancel);
            let (t, q) = the_discard_question(&mut f.app, "« Cancel »");
            let discard = discard_button(&t, q, DISCARD);
            if pointer_answer {
                pointer(&mut f.app, &t, discard, "« Discard »");
            } else {
                tab_to(&mut f.app, "« Discard »", |t| t.reachable().into_iter().find(|id| is_button(t.role(*id)) && t.spoken(*id) == DISCARD));
                press(&mut f.app, NamedKey::Enter);
            }
            frames(&mut f.app, 30);
            let t = T::of(&mut f.app);
            assert!(!t.compose_open() && !t.says(DISCARD_Q), "SN4: « {DISCARD} » (pointer {pointer_answer}) closes the window:\n{}", t.dump());
            assert_eq!(stored_with(&f.app, &marker), 0, "SN4: nothing discarded is in her mail");
            let in_clear: Vec<PathBuf> = all_files(&data_dir()).into_iter().filter(|(_, b)| contains(b, b"Medlar-marker")).map(|(p, _)| p).collect();
            assert!(in_clear.is_empty(), "SN4: no file of the profile holds what was discarded: {in_clear:?}");
            let t = write(&mut f.app);
            assert_eq!(t.values(), [String::new(), String::new(), String::new(), String::new()], "SN4: no draft: « {WRITE} » opens an empty window");
            cancel_empty(&mut f.app);
        }
        if let Some(docs) = f.app.docs.clone() {
            let titles: Vec<String> = f.app.rt.block_on(docs.list(None)).map(|l| l.into_iter().map(|d| d.title).collect()).unwrap_or_default();
            assert!(!titles.iter().any(|d| d.contains("Given up")), "SN4: no document holds what was discarded: {titles:?}");
        }
        assert_eq!(f.smtp.connections(), 0, "SN4: discarding sends nothing");
        done(f);
    }

    /// SN4: « Save the draft », by the keyboard and by the pointer, makes a document of her workspace, hers (its
    /// trust and its provenance), titled « Draft: {subject} » (« Draft » with no subject), « To », « Cc » and the
    /// subject at its head, then the text, in the thread she chooses as « Make a document » asks it; the window
    /// closes, nothing leaves, nothing else of it is kept, and « Write » opens an empty window.
    pub(super) fn sn4_save_the_draft_makes_a_document_in_the_thread_chosen() {
        let mut f = with_mail("sn4-save-draft", false);
        let lane = "Drafts kept here";
        let thread = new_thread(&mut f.app, lane);
        let docs = f.app.docs.clone().expect("setup: a document service in the session");
        for (subject, body, by_pointer) in [("Plans for the orchard", "Sloe-marker of the first draft", false), ("", "Sloe-marker of the second draft", true)] {
            write(&mut f.app);
            fill(&mut f.app, F::To, DAVE);
            fill(&mut f.app, F::Cc, CAROL);
            if !subject.is_empty() {
                fill(&mut f.app, F::Subject, subject);
            }
            fill(&mut f.app, F::Body, body);
            close_by(&mut f.app, Close::Cancel);
            the_discard_question(&mut f.app, "« Cancel »");
            answer(&mut f.app, SAVE_DRAFT, by_pointer);
            choose_thread(&mut f.app, lane);
            let title = draft_title(subject);
            let made = |app: &App| -> Vec<sovereign_docs::DocumentSummary> {
                app.rt.block_on(docs.list(None)).map(|l| l.into_iter().filter(|d| d.title == title).collect()).unwrap_or_default()
            };
            let ok = until(&mut f.app, 20, |a| !made(a).is_empty());
            assert!(ok, "SN4: « {SAVE_DRAFT} » (pointer {by_pointer}) makes a document titled « {title} »");
            let doc = made(&f.app).remove(0);
            assert_eq!(doc.thread_id, thread, "SN4: the draft is in the thread she chose");
            let view = f.app.rt.block_on(docs.read(&doc.id)).expect("the draft's document reads");
            assert_eq!(view.trust, sovereign_docs::Trust::Owned, "SN4: the draft is hers, not external, by its trust");
            assert!(matches!(view.provenance, sovereign_docs::Provenance::Written), "SN4: the draft is hers by its provenance: {:?}", view.provenance);
            // The draft is a document like any other (decision made by Claude Fable 5.2, 2026-12-10, based on
            // principles set by the project owner, 2026-11-14): the recipients at its head are kept as every
            // document's personal data is, a token `[pii:<record_id>]` in place of each value (ch. 09), never
            // the address in clear; the subject and the body are her words.
            let text = view.plain_text();
            let at = |s: &str| text.find(s).unwrap_or_else(|| panic!("SN4: the draft holds « {s} »: {text:?}"));
            let body_at = at(body);
            for address in [DAVE, CAROL] {
                assert!(!text.contains(address), "SN4: a recipient's address is kept as personal data, not in clear: {text:?}");
            }
            let tokens_in_head = text[..body_at].matches("[pii:").count();
            assert!(tokens_in_head >= 2, "SN4: « To » and « Cc » at the draft's head, each as a personal item, before the text: {text:?}");
            if !subject.is_empty() {
                assert!(at(subject) < body_at, "SN4: the subject at the draft's head, the text after: {text:?}");
            }
            let t = T::of(&mut f.app);
            assert!(!t.compose_open(), "SN4: the window closes once the draft is saved:\n{}", t.dump());
            assert_eq!(stored_with(&f.app, body), 0, "SN4: nothing of the draft is in her mail");
            let t = write(&mut f.app);
            assert_eq!(t.values(), [String::new(), String::new(), String::new(), String::new()], "SN4: the draft never opens in the compose window");
            cancel_empty(&mut f.app);
        }
        let in_clear: Vec<PathBuf> = all_files(&data_dir()).into_iter().filter(|(_, b)| contains(b, b"Sloe-marker")).map(|(p, _)| p).collect();
        assert!(in_clear.is_empty(), "SN4: no file of the profile holds a draft's words in clear: {in_clear:?}");
        assert_eq!(f.smtp.connections(), 0, "SN4: saving a draft sends nothing");
        done(f);
    }

    /// SN4: an empty window closes without asking, by « Cancel », by Escape and by closing the window.
    pub(super) fn sn4_an_empty_window_closes_without_asking() {
        let mut f = with_mail("sn4-close-empty", false);
        for how in [Close::Cancel, Close::Escape, Close::Window] {
            write(&mut f.app);
            close_by(&mut f.app, how);
            let t = T::of(&mut f.app);
            assert!(!t.compose_open() && !t.says(DISCARD_Q), "SN4: an empty window closes without asking ({how:?}):\n{}", t.dump());
        }
        done(f);
    }

    // ------------------------------------------------------------------ SN3

    /// SN3: an account on a provider the gate does not know: the window says « Sending from this account is not
    /// available yet. » and offers no « Send » (not drawn, not in the tree, Ctrl+Enter sends nothing); the account
    /// still reads.
    pub(super) fn sn3_another_provider_not_available_yet_and_no_send() {
        let mut f = with_mail_routed("sn3-other", false, &[]);
        let t = write(&mut f.app);
        let win = t.compose().unwrap();
        assert!(t.strings_of(win).iter().any(|s| s.contains(NOT_AVAILABLE)), "SN3: the window says « {NOT_AVAILABLE} »:\n{}", t.dump());
        assert!(t.button(SEND).is_none(), "SN3: no « {SEND} » in the tree:\n{}", t.dump());
        assert!(crate::a11y_bounds::drawn(SEND).is_empty(), "SN3: no « {SEND} » drawn");
        compose(&mut f.app, DAVE, "Not from here", "Nothing should leave.");
        ctrl_enter(&mut f.app);
        frames(&mut f.app, 120);
        assert_eq!(f.smtp.connections(), 0, "SN3: Ctrl+Enter sends nothing from an account that cannot send");
        assert_eq!(stored_with(&f.app, "Nothing should leave."), 0, "SN3: nothing is stored as sent");
        // The account still reads as before: a new message is fetched.
        f.one.deliver(
            USER_ONE,
            "INBOX",
            &raw_mail(&[verified_by(PROVIDER_ONE, "carol.test")], "Carol <carol@carol.test>", USER_ONE, "Still reading", ago_hours(1), "still@carol.test", None, "Yes."),
            ago_hours(1),
        );
        close_by(&mut f.app, Close::Cancel);
        if T::of(&mut f.app).says(DISCARD_Q) {
            let (t, q) = the_discard_question(&mut f.app, "« Cancel »");
            click(&mut f.app, discard_button(&t, q, DISCARD));
        }
        open_inbox(&mut f.app);
        fetch_again(&mut f);
        assert_eq!(stored_with(&f.app, "Still reading"), 1, "SN3: an account that cannot send still reads");
        done(f);
    }

    /// SN3: an account on Gmail or Fastmail sends: the window has « Send », and does not say that sending is not
    /// available.
    fn provider_sends(tag: &str, host: &str, user: &str) {
        let mut app = unlocked(tag);
        write_account(&app, host, 993, user, None);
        app.mail_gate_config = Arc::new(|| gate_config(None, &[]));
        app.switch_sending_on_for_tests(465, &[]);
        app.mail_switch = true;
        app.install_mail_host();
        assert!(app.mail_host_installed(), "setup: the persona's mail host is installed");
        let t = write(&mut app);
        let win = t.compose().unwrap();
        assert_eq!(t.buttons_in(win, SEND).len(), 1, "SN3: an account on {host} has « {SEND} »:\n{}", t.dump());
        assert!(!t.says(NOT_AVAILABLE), "SN3: « {NOT_AVAILABLE} » is not said of an account on {host}");
        shut_runtime(&mut app);
        std::mem::forget(app);
    }

    pub(super) fn sn3_an_account_on_gmail_has_send() {
        provider_sends("sn3-gmail", "imap.gmail.com", "person@gmail.com");
    }

    pub(super) fn sn3_an_account_on_fastmail_has_send() {
        provider_sends("sn3-fastmail", "imap.fastmail.com", "person@fastmail.com");
    }

    /// SN3: « the form asks for nothing more »: adding an account shows its address, its server and its password.
    pub(super) fn sn3_the_account_form_asks_for_no_sending_server() {
        let mut app = unlocked("sn3-form");
        app.mail_gate_config = Arc::new(|| gate_config(None, &[]));
        app.mail_switch = true;
        app.install_mail_host();
        app.open_comms_form();
        frames(&mut app, 2);
        let t = T::of(&mut app);
        let add = t.button("Add an account").unwrap_or_else(|| panic!("« Add an account » in the form:\n{}", t.dump()));
        click(&mut app, add);
        let t = T::of(&mut app);
        let fields: Vec<String> = t.reachable().into_iter().filter(|id| is_field(t.role(*id))).map(|id| t.spoken(id)).collect();
        assert_eq!(fields, ["Address", "Mail server", "Password"], "SN3: the form asks for nothing more to send:\n{}", t.dump());
        shut_runtime(&mut app);
        std::mem::forget(app);
    }

    // ------------------------------------------------------------------ SN6

    /// SN6: to a known address with no personal data, « Send » alone sends: no question.
    pub(super) fn sn6_a_known_address_without_personal_data_sent_by_send_alone() {
        let mut f = with_mail("sn6-known", false);
        write(&mut f.app);
        compose(&mut f.app, DAVE, "Friday it is", "See you then.");
        assert!(found("See you then.").is_empty(), "(precondition) the body holds no personal value");
        press_send(&mut f.app);
        let smtp = &f.smtp;
        let mut asked = false;
        until(&mut f.app, 60, |a| {
            asked |= T::of(a).says(SEND_IT);
            smtp.accepted().len() == 1
        });
        assert!(!asked, "SN6: no question for a known address and no personal data");
        accepted(&mut f, 1, "SN6: « Send » alone");
        done(f);
    }

    /// SN6: two personal items of one kind: one question naming each by its kind and the words where it stands, told
    /// apart, before anything leaves; its words, its buttons, its focus; « Send » in it sends.
    pub(super) fn sn6_two_personal_items_of_one_kind_named_and_told_apart() {
        let mut f = with_mail("sn6-kinds", false);
        let other = "555-987-6543";
        let body = format!("Call me at {PHONE}, or at {other} in the evening.");
        patterns_find(&body, PHONE, "[Phone]");
        patterns_find(&body, other, "[Phone]");
        write(&mut f.app);
        compose(&mut f.app, DAVE, "Where to call", &body);
        press_send(&mut f.app);
        let (t, q) = the_question(&mut f.app);
        assert!(matches!(t.role(q), AkRole::Dialog | AkRole::AlertDialog), "SN6: the question is a dialog:\n{}", t.dump());
        let lines = t.lines(q);
        assert!(lines.iter().any(|l| l == PERSONAL), "SN6: « {PERSONAL} »: {lines:#?}");
        let first = lines.iter().position(|l| l.to_lowercase().contains("phone") && l.contains(PHONE) && !l.contains(other));
        let second = lines.iter().position(|l| l.to_lowercase().contains("phone") && l.contains(other) && !l.contains(PHONE));
        assert!(first.is_some() && second.is_some(), "SN6: each item named by its kind and its words, one a line, told apart: {lines:#?}");
        assert!(lines.iter().any(|l| l == SEND_IT), "SN6: « {SEND_IT} »: {lines:#?}");
        assert!(!lines.iter().any(|l| l.contains("2 personal items")), "SN6: never a count alone: {lines:#?}");
        question_button(&t, q, SEND);
        let back = question_button(&t, q, BACK_TO);
        assert_eq!(t.focus(), back, "SN6: the focus is on « {BACK_TO} »:\n{}", t.dump());
        assert_eq!(f.smtp.connections(), 0, "SN6: the question opens before anything leaves");
        let send = question_button(&t, q, SEND);
        click(&mut f.app, send);
        accepted(&mut f, 1, "SN6: « Send » in the question");
        done(f);
    }

    /// SN6, **each item as she wrote it** (kept apart: its wording may change alone). One line per occurrence that
    /// leaves, « {kind}: {her words} », never the personal-data window's masked form.
    pub(super) fn sn6_each_personal_item_by_its_kind_and_her_words() {
        let mut f = with_mail("sn6-items", false);
        let body = format!("Pay to {IBAN}. Call {PHONE} or, in the evening, {PHONE}.");
        patterns_find(&body, IBAN, "[IBAN]");
        patterns_find(&body, PHONE, "[Phone]");
        write(&mut f.app);
        compose(&mut f.app, DAVE, "Where to reach me", &body);
        press_send(&mut f.app);
        let (t, q) = the_question(&mut f.app);
        let lines = t.lines(q);
        let item = |l: &String, value: &str, kind: &str| -> bool {
            l.strip_suffix(value).and_then(|k| k.strip_suffix(": ")).is_some_and(|k| k.to_lowercase().contains(&kind.to_lowercase()))
        };
        let ibans = lines.iter().filter(|l| item(l, IBAN, "IBAN")).count();
        let phones = lines.iter().filter(|l| item(l, PHONE, "phone")).count();
        assert_eq!((ibans, phones), (1, 2), "SN6: one line per occurrence, « {{kind}}: {{her words}} »: {lines:#?}");
        assert!(!lines.iter().any(|l| l.contains('\u{2022}')), "SN6: not the personal-data window's masked form: {lines:#?}");
        done(f);
    }

    /// SN6, a value the personal-data store knows: « the message holds a value the personal-data store knows ».
    /// A record she confirmed, of a kind no detection finds in that form (a person's name), written in the body,
    /// then in the subject: « Send » opens the question, which names it by its record's kind and as she wrote it;
    /// « Back to the message » sends nothing and records nothing; « Send » in the question sends it.
    pub(super) fn sn6_a_value_the_store_knows_opens_the_question_in_the_body_and_in_the_subject() {
        let mut f = with_mail("sn6-known-value", false);
        let name = "Ottoline Quarrendon";
        let cases = [
            ("in the body", "Lunch on the terrace".to_string(), format!("Ask {name} about the terrace.")),
            ("in the subject", format!("Lunch with {name}"), "See you on the terrace.".to_string()),
        ];
        for (_, subject, body) in &cases {
            nothing_detected(&f.app, subject);
            nothing_detected(&f.app, body);
        }
        let id = confirmed_record(&f.app, sovereign_db::schema::PiiKind::PersonName, name);
        let db = f.app.db.clone().unwrap();
        let seeded = f.app.rt.block_on(db.list_pii_records(None, None, None)).unwrap_or_default();
        assert!(
            seeded.iter().any(|r| r.id_string().as_deref() == Some(id.as_str()) && r.review_state == sovereign_db::schema::ReviewState::Confirmed),
            "(precondition) the store holds her confirmed record"
        );
        for (n, (place, subject, body)) in cases.iter().enumerate() {
            write(&mut f.app);
            compose(&mut f.app, DAVE, subject, body);
            let written = T::of(&mut f.app).values();
            let before = records_and_ledger(&f.app);
            // The cases follow one another on one server: each counts the connections from its own start.
            let connections_before = f.smtp.connections();
            press_send(&mut f.app);
            let (t, q) = the_question(&mut f.app);
            let lines = t.lines(q);
            assert!(lines.iter().any(|l| l == PERSONAL), "SN6: a value the store knows, {place}, opens the question: « {PERSONAL} »: {lines:#?}");
            let named = lines
                .iter()
                .filter(|l| l.strip_suffix(name).and_then(|k| k.strip_suffix(": ")).is_some_and(|k| k.to_lowercase().contains("name")))
                .count();
            assert_eq!(named, 1, "SN6: the value {place}, named by its record's kind and as she wrote it, « {{kind}}: {name} »: {lines:#?}");
            assert_eq!(f.smtp.connections(), connections_before, "SN6: nothing leaves before her answer ({place})");
            // « Back to the message »: nothing sent, nothing recorded, her text kept.
            press(&mut f.app, NamedKey::Enter);
            frames(&mut f.app, 60);
            let t = T::of(&mut f.app);
            assert!(t.question().is_none() && t.compose_open(), "SN6: « {BACK_TO} » goes back to the message ({place}):\n{}", t.dump());
            assert_eq!(t.values(), written, "SN6: the window keeps her text ({place})");
            assert_eq!(f.smtp.connections(), connections_before, "SN6: « {BACK_TO} » sends nothing ({place})");
            assert_eq!(records_and_ledger(&f.app), before, "SN6: « {BACK_TO} » records nothing ({place})");
            // « Send » in the question sends it.
            press_send(&mut f.app);
            let (t, q) = the_question(&mut f.app);
            let send = question_button(&t, q, SEND);
            click(&mut f.app, send);
            accepted(&mut f, n + 1, &format!("SN6: « Send » in the question, a known value {place}"));
            let r = f.smtp.accepted().remove(n);
            assert!(contains(&r.data, b"Quarrendon"), "SN6: the value she wrote leaves with the message she confirmed ({place})");
        }
        done(f);
    }

    /// SN6: a value held by a suspected record (ch. 09's « PII suspected - TBC », `ReviewState::Unreviewed`) is
    /// known: « Send » opens the question, which names it by its record's kind and as she wrote it.
    pub(super) fn sn6_a_value_held_as_suspected_opens_the_question() {
        let mut f = with_mail("sn6-suspected", false);
        let (name, subject, body) = ("Ottoline Quarrendon", "Lunch on the terrace", "Ask Ottoline Quarrendon about the terrace.");
        nothing_detected(&f.app, subject);
        nothing_detected(&f.app, body);
        record_in(&f.app, sovereign_db::schema::PiiKind::PersonName, name, sovereign_db::schema::ReviewState::Unreviewed);
        write(&mut f.app);
        compose(&mut f.app, DAVE, subject, body);
        press_send(&mut f.app);
        let (t, q) = the_question(&mut f.app);
        let lines = t.lines(q);
        assert!(lines.iter().any(|l| l == PERSONAL), "SN6: a value a suspected record holds opens the question: {lines:#?}");
        let named = lines.iter().filter(|l| l.strip_suffix(name).and_then(|k| k.strip_suffix(": ")).is_some_and(|k| k.to_lowercase().contains("name"))).count();
        assert_eq!(named, 1, "SN6: named by its record's kind and as she wrote it, « {{kind}}: {name} »: {lines:#?}");
        assert_eq!(f.smtp.connections(), 0, "SN6: nothing leaves before her answer");
        done(f);
    }

    /// SN6: a value she dismissed is not known: « Send » sends at once, with no question, and the value leaves.
    pub(super) fn sn6_a_value_she_dismissed_does_not_open_the_question() {
        let mut f = with_mail("sn6-dismissed", false);
        let (name, subject, body) = ("Ottoline Quarrendon", "Lunch on the terrace", "Ask Ottoline Quarrendon about the terrace.");
        nothing_detected(&f.app, subject);
        nothing_detected(&f.app, body);
        record_in(&f.app, sovereign_db::schema::PiiKind::PersonName, name, sovereign_db::schema::ReviewState::Dismissed);
        write(&mut f.app);
        compose(&mut f.app, DAVE, subject, body);
        press_send(&mut f.app);
        sent_without_question(&mut f, 1, "a value only a dismissed record holds");
        assert!(contains(&f.smtp.accepted().remove(0).data, b"Quarrendon"), "SN6: the value she wrote leaves with the message");
        done(f);
    }

    /// SN6: what a pattern finds opens the question whatever a record says: a phone number the patterns find, held
    /// by a record she dismissed, in the body: « Send » opens the question, its line naming it by its kind and as she
    /// wrote it.
    pub(super) fn sn6_a_value_a_pattern_finds_opens_the_question_even_when_dismissed() {
        let mut f = with_mail("sn6-pattern-dismissed", false);
        let body = format!("Call me at {PHONE} tonight.");
        patterns_find(&body, PHONE, "[Phone]");
        record_in(&f.app, sovereign_db::schema::PiiKind::Phone, PHONE, sovereign_db::schema::ReviewState::Dismissed);
        write(&mut f.app);
        compose(&mut f.app, DAVE, "Tonight", &body);
        press_send(&mut f.app);
        let (t, q) = the_question(&mut f.app);
        let lines = t.lines(q);
        assert!(lines.iter().any(|l| l == PERSONAL), "SN6: a value a pattern finds opens the question though a record she dismissed holds it: {lines:#?}");
        let named = lines.iter().filter(|l| l.strip_suffix(PHONE).and_then(|k| k.strip_suffix(": ")).is_some_and(|k| k.to_lowercase().contains("phone"))).count();
        assert_eq!(named, 1, "SN6: named by its kind and as she wrote it, « {{kind}}: {PHONE} »: {lines:#?}");
        assert_eq!(f.smtp.connections(), 0, "SN6: nothing leaves before her answer");
        done(f);
    }

    /// SN6: a known value is found where it stands whole, whatever its case, never inside a longer word or number:
    /// the name glued to letters and the number inside a longer number open no question; the name in capitals opens
    /// it, named as she wrote it.
    pub(super) fn sn6_a_known_value_inside_a_longer_word_does_not_open_it_and_another_case_does() {
        let mut f = with_mail("sn6-whole", false);
        let (name, number) = ("Ottoline Quarrendon", "48213907");
        let (subject, glued) = ("Lunch on the terrace", "Ask XOttoline QuarrendonX about reference 1148213907.");
        let shouted = "Ask OTTOLINE QUARRENDON about the terrace.";
        for text in [subject, glued, shouted, name, number] {
            nothing_detected(&f.app, text);
        }
        confirmed_record(&f.app, sovereign_db::schema::PiiKind::PersonName, name);
        confirmed_record(&f.app, sovereign_db::schema::PiiKind::DocumentId, number);
        // Inside a longer word, inside a longer number: not found.
        write(&mut f.app);
        compose(&mut f.app, DAVE, subject, glued);
        press_send(&mut f.app);
        sent_without_question(&mut f, 1, "a known name glued to letters, a known number inside a longer number");
        // Another case: found, and named as she wrote it.
        write(&mut f.app);
        compose(&mut f.app, DAVE, subject, shouted);
        press_send(&mut f.app);
        let (t, q) = the_question(&mut f.app);
        let lines = t.lines(q);
        let named = lines
            .iter()
            .filter(|l| l.strip_suffix("OTTOLINE QUARRENDON").and_then(|k| k.strip_suffix(": ")).is_some_and(|k| k.to_lowercase().contains("name")))
            .count();
        assert_eq!(named, 1, "SN6: the known name in another case is found, named as she wrote it: {lines:#?}");
        let send = question_button(&t, q, SEND);
        click(&mut f.app, send);
        accepted(&mut f, 2, "SN6: « Send » in the question");
        done(f);
    }

    /// SN6: a long item is cut as the inbox cuts a received title: 80 characters, then « … ».
    pub(super) fn sn6_a_long_personal_item_cut_at_80() {
        let mut f = with_mail("sn6-long", false);
        let long = format!("{}tail@example.test", "q".repeat(100));
        let body = format!("Write to {long} please.");
        patterns_find(&body, &long, "[Email]");
        write(&mut f.app);
        compose(&mut f.app, DAVE, "A long address", &body);
        press_send(&mut f.app);
        let (t, q) = the_question(&mut f.app);
        let lines = t.lines(q);
        let cut = format!("{}{ELLIPSIS}", "q".repeat(80));
        assert!(lines.iter().any(|l| l.contains(&cut)), "SN6: the item's first 80 characters, then « … »: {lines:#?}");
        assert!(!t.strings_of(q).iter().any(|s| s.contains(&"q".repeat(81)) || s.contains("tail@")), "SN6: nothing of the item past its 80th character: {lines:#?}");
        done(f);
    }

    /// SN6: many items are all listed (the question scrolling).
    pub(super) fn sn6_many_personal_items_all_listed() {
        let mut f = with_mail("sn6-many", false);
        let phones: Vec<String> = (10..22).map(|i| format!("555-123-45{i}")).collect();
        let body = format!("Numbers: {}.", phones.join(", "));
        for p in &phones {
            patterns_find(&body, p, "[Phone]");
        }
        write(&mut f.app);
        compose(&mut f.app, DAVE, "The numbers", &body);
        press_send(&mut f.app);
        let (t, q) = the_question(&mut f.app);
        let lines = t.lines(q);
        for p in &phones {
            assert_eq!(lines.iter().filter(|l| l.contains(p.as_str())).count(), 1, "SN6: « {p} » is listed, on its line: {lines:#?}");
        }
        done(f);
    }

    /// SN6: three new addresses, each named, one a line, one pasted with a direction override shown with marks.
    pub(super) fn sn6_three_new_addresses_each_named_one_with_marks() {
        let mut f = with_mail("sn6-new", false);
        let clip = FakeClip::install();
        let pasted = "new.one@new.test, new.two@new.test, \"Evil\u{202E}name\" <new.three@new.test>";
        write(&mut f.app);
        tab_to(&mut f.app, "« To »", |t| t.field(F::To));
        paste(&mut f.app, &clip, pasted);
        fill(&mut f.app, F::Subject, "Hello all");
        fill(&mut f.app, F::Body, "Nice to meet you.");
        press_send(&mut f.app);
        let (t, q) = the_question(&mut f.app);
        let lines = t.lines(q);
        assert!(lines.iter().any(|l| l == NEW_ADDRESSES), "SN6: « {NEW_ADDRESSES} »: {lines:#?}");
        assert!(!lines.iter().any(|l| l == PERSONAL), "SN6: no personal item here: {lines:#?}");
        let addresses = ["new.one@new.test", "new.two@new.test", "new.three@new.test"];
        for a in addresses {
            let holding: Vec<&String> = lines.iter().filter(|l| l.contains(a)).collect();
            assert_eq!(holding.len(), 1, "SN6: {a} named on its own line: {lines:#?}");
            assert!(addresses.iter().filter(|b| holding[0].contains(*b)).count() == 1, "SN6: one address a line: {lines:#?}");
        }
        for s in t.strings_of(q) {
            for c in s.chars() {
                let control = c.is_control() && c != '\n' && c != '\t';
                let direction = matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}');
                assert!(!control && !direction, "SN6, CM14: U+{:04X} is shown as a mark, never as itself: {s:?}", c as u32);
            }
        }
        let marked = lines.iter().any(|l| match (l.find("Evil"), l.find("name")) {
            (Some(a), Some(b)) => a + "Evil".len() < b,
            _ => false,
        });
        assert!(marked, "SN6, CM14: « Evil », a mark, then « name », on the address's line: {lines:#?}");
        assert!(lines.iter().any(|l| l == SEND_IT), "SN6: « {SEND_IT} »: {lines:#?}");
        assert_eq!(f.smtp.connections(), 0, "SN6: nothing leaves before her answer");
        done(f);
    }

    /// SN6: one new address is said alone: « to {address} ».
    pub(super) fn sn6_one_new_address_said_alone() {
        let mut f = with_mail("sn6-one-new", false);
        write(&mut f.app);
        compose(&mut f.app, "solo@new.test", "Hello", "Nice to meet you.");
        press_send(&mut f.app);
        let (t, q) = the_question(&mut f.app);
        let lines = t.lines(q);
        assert!(lines.iter().any(|l| *l == to_one("solo@new.test")), "SN6: « {} » alone: {lines:#?}", to_one("solo@new.test"));
        done(f);
    }

    /// SN6: both: one dialog, the personal data first, one « Send » and one « Back to the message ».
    pub(super) fn sn6_both_one_question_the_personal_data_first() {
        let mut f = with_mail("sn6-both", false);
        let body = format!("Pay to {IBAN}.");
        patterns_find(&body, IBAN, "[IBAN]");
        write(&mut f.app);
        compose(&mut f.app, "fresh@new.test", "An invoice", &body);
        press_send(&mut f.app);
        let (t, q) = the_question(&mut f.app);
        let questions = t.reachable().into_iter().filter(|id| t.spoken(*id) == SEND_IT).count();
        assert_eq!(questions, 1, "SN6: one question holds both:\n{}", t.dump());
        let lines = t.lines(q);
        let (p, n) = (lines.iter().position(|l| l == PERSONAL), lines.iter().position(|l| l == NEW_ADDRESSES));
        assert!(p.is_some() && n.is_some() && p < n, "SN6: the personal data first, then the new addresses: {lines:#?}");
        question_button(&t, q, SEND);
        question_button(&t, q, BACK_TO);
        done(f);
    }

    /// SN6: « Back to the message » sends nothing and records nothing; the window keeps her text.
    pub(super) fn sn6_back_to_the_message_sends_nothing_records_nothing_keeps_her_text() {
        let mut f = with_mail("sn6-back", false);
        let body = format!("Pay to {IBAN}.");
        patterns_find(&body, IBAN, "[IBAN]");
        frames(&mut f.app, 60);
        let before = records_and_ledger(&f.app);
        write(&mut f.app);
        compose(&mut f.app, "fresh@new.test", "An invoice", &body);
        let written = T::of(&mut f.app).values();
        press_send(&mut f.app);
        let (t, q) = the_question(&mut f.app);
        let back = question_button(&t, q, BACK_TO);
        click(&mut f.app, back);
        frames(&mut f.app, 120);
        let t = T::of(&mut f.app);
        assert!(t.question().is_none(), "SN6: « {BACK_TO} » closes the question:\n{}", t.dump());
        assert!(t.compose_open(), "SN6: the window is still open:\n{}", t.dump());
        assert_eq!(t.values(), written, "SN6: the window keeps her text");
        assert_eq!(f.smtp.connections(), 0, "SN6: « {BACK_TO} » sends nothing: no connection to the server");
        assert_eq!(records_and_ledger(&f.app), before, "SN6: nothing is recorded before she answers: the personal-data records and the ledger as before");
        assert_eq!(stored_with(&f.app, "Pay to"), 0, "SN6: nothing is stored as sent");
        done(f);
    }

    /// SN6: each question answered by the keyboard as by the pointer; its lines and buttons in the tree, the focus
    /// on « Back to the message ».
    pub(super) fn sn6_the_question_answered_by_the_keyboard_and_by_the_pointer() {
        let mut f = with_mail("sn6-hands", false);
        write(&mut f.app);
        compose(&mut f.app, "fresh@new.test", "Hands", "Nice to meet you.");
        // The keyboard, « Back to the message »: Enter where the focus starts.
        press_send(&mut f.app);
        let (t, q) = the_question(&mut f.app);
        assert_eq!(t.focus(), question_button(&t, q, BACK_TO), "SN6: the focus on « {BACK_TO} »:\n{}", t.dump());
        press(&mut f.app, NamedKey::Enter);
        let t = T::of(&mut f.app);
        assert!(t.question().is_none() && t.compose_open(), "SN6: Enter on « {BACK_TO} » goes back to the message:\n{}", t.dump());
        // The pointer, « Back to the message ».
        press_send(&mut f.app);
        let (t, q) = the_question(&mut f.app);
        let back = question_button(&t, q, BACK_TO);
        pointer(&mut f.app, &t, back, "« Back to the message »");
        let t = T::of(&mut f.app);
        assert!(t.question().is_none() && t.compose_open(), "SN6: a click on « {BACK_TO} » goes back to the message:\n{}", t.dump());
        assert_eq!(f.smtp.connections(), 0, "SN6: nothing sent by going back");
        // The keyboard, « Send »: Tab to it, then Enter.
        press_send(&mut f.app);
        the_question(&mut f.app);
        tab_to(&mut f.app, "the question's « Send »", |t| t.question().map(|q| t.buttons_in(q, SEND)).and_then(|b| b.first().copied()));
        press(&mut f.app, NamedKey::Enter);
        accepted(&mut f, 1, "SN6: Enter on the question's « Send »");
        // The pointer, « Send ».
        write(&mut f.app);
        compose(&mut f.app, "other.fresh@new.test", "Hands again", "Nice to meet you too.");
        press_send(&mut f.app);
        let (t, q) = the_question(&mut f.app);
        let send = question_button(&t, q, SEND);
        pointer(&mut f.app, &t, send, "the question's « Send »");
        accepted(&mut f, 2, "SN6: a click on the question's « Send »");
        done(f);
    }

    // ------------------------------------------------------------------ SN9

    /// A send that fails: `sentence` (or, with `None`, a string naming `named`) in the window, in the tree; the
    /// window open with her text; no library notation; nothing shown or stored as sent.
    fn failure(tag: &str, script: impl FnOnce(&Submission), sentence: Option<&str>, named: &str) {
        let mut f = with_mail(tag, false);
        script(&f.smtp);
        let subject = format!("Failure check {tag}");
        write(&mut f.app);
        compose(&mut f.app, DAVE, &subject, "The words she wrote.");
        let written = T::of(&mut f.app).values();
        press_send(&mut f.app);
        let says = |t: &T| -> bool {
            let to = t.field(F::To);
            match sentence {
                Some(s) => t.compose_strings().iter().any(|x| x.contains(s)),
                None => t.compose().is_some_and(|w| t.under(w).into_iter().any(|id| Some(id) != to && t.spoken(id).contains(named))),
            }
        };
        let ok = until(&mut f.app, 60, |a| says(&T::of(a)));
        let t = T::of(&mut f.app);
        assert!(ok, "SN9: the window says why ({sentence:?}, or names {named}):\n{}", t.dump());
        assert!(t.compose_open(), "SN9: the window stays open");
        assert_eq!(t.values(), written, "SN9: the window keeps what she wrote");
        assert!(notation(&t).is_empty(), "SN9: nothing of a library's own notation reaches her: {:?}", notation(&t));
        assert_eq!(stored_with(&f.app, &subject), 0, "SN9: nothing is stored as sent");
        assert!(t.items_holding(&subject).is_empty(), "SN9: nothing is shown in the inbox as sent:\n{}", t.dump());
        done(f);
    }

    pub(super) fn sn9_a_login_refused_is_said() {
        failure("sn9-login", |s| s.refuse_login(), Some(LOGIN_REFUSED), "");
    }

    pub(super) fn sn9_a_recipient_refused_is_named() {
        failure("sn9-recipient", |s| s.refuse_recipient(DAVE), None, DAVE);
    }

    pub(super) fn sn9_any_other_failure_the_message_was_not_sent() {
        failure("sn9-other", |s| s.refuse_message(), Some(NOT_SENT), "");
    }

    pub(super) fn sn9_cut_before_the_last_answer_may_not_have_been_sent() {
        failure("sn9-cut", |s| s.cut_before_last_answer(), Some(MAY_NOT), "");
    }

    // ------------------------------------------------------------------ SN6 and SN8, the ledger of a known value

    /// SN6 « each recorded in your sharing ledger with its recipients », SN8 « one entry per personal item and per
    /// recipient », for a value her records know and no pattern finds: sent to two recipients, the ledger holds one
    /// entry per recipient for that item, each tied to her existing record of that value, confirmed; when the
    /// connection is cut before the server's last answer (SN9's unknown outcome), the same entries are written,
    /// each marked not confirmed. (Decision made by Claude Fable 5.2, 2026-12-10, based on principles set by the
    /// project owner, 2026-11-14.)
    pub(super) fn sn8_a_known_value_is_in_the_ledger_once_per_recipient_confirmed_or_not() {
        let mut f = with_mail("sn8-known-ledger", false);
        let (name, subject, body) = ("Ottoline Quarrendon", "Lunch on the terrace", "Ask Ottoline Quarrendon about the terrace.");
        nothing_detected(&f.app, subject);
        nothing_detected(&f.app, body);
        let record = confirmed_record(&f.app, sovereign_db::schema::PiiKind::PersonName, name);
        let to = format!("{DAVE}, {CAROL}");
        for (case, cut) in [("a send the server accepted", false), ("a send whose outcome is unknown", true)] {
            let before: Vec<String> = ledger_entries(&f.app).into_iter().map(|(id, _)| id).collect();
            let accepted_before = f.smtp.accepted().len();
            if cut {
                f.smtp.cut_before_last_answer();
            }
            write(&mut f.app);
            compose(&mut f.app, &to, subject, body);
            press_send(&mut f.app);
            let (t, q) = the_question(&mut f.app);
            let send = question_button(&t, q, SEND);
            click(&mut f.app, send);
            if cut {
                let ok = until(&mut f.app, 60, |a| T::of(a).compose_strings().iter().any(|s| s.contains(MAY_NOT)));
                assert!(ok, "SN9: the connection cut before the last answer is said: « {MAY_NOT} »:\n{}", T::of(&mut f.app).dump());
            } else {
                accepted(&mut f, accepted_before + 1, &format!("SN8: {case}"));
            }
            until(&mut f.app, 10, |a| new_entries_for(a, &before, &record).len() >= 2);
            let entries = new_entries_for(&f.app, &before, &record);
            assert_eq!(entries.len(), 2, "SN8: {case}: one entry per recipient for the known value, tied to her record {record}: {entries:#?}");
            let mut recipients: Vec<String> = entries.iter().map(entry_recipient).collect();
            recipients.sort();
            let mut expected = vec![CAROL.to_string(), DAVE.to_string()];
            expected.sort();
            assert_eq!(recipients, expected, "SN8: {case}: an entry for each recipient: {entries:#?}");
            for e in &entries {
                assert_eq!(entry_field(e, "not_confirmed").as_bool(), Some(cut), "SN8: {case}: each entry is marked not confirmed exactly when the outcome is unknown: {e}");
            }
        }
        done(f);
    }

    /// SN8: after a send that left, a ledger entry the store refuses is said in the window, « The message was sent.
    /// Its entries in your sharing ledger could not be written. », in the tree as a status read once; the message is
    /// kept as sent and shown at once in its conversation; nothing is sent twice; the send is not said to have failed.
    /// (Decision made by Claude Fable 5.2, 2026-12-10, based on principles set by the project owner, 2026-11-14.)
    pub(super) fn sn8_a_ledger_entry_the_store_refuses_is_said_and_the_message_stays_sent() {
        let (mut f, store) = with_mail_over_a_store_that_can_refuse("sn8-ledger-refused");
        let (name, subject, body) = ("Ottoline Quarrendon", "Terrace plans", "Ask Ottoline Quarrendon about the terrace.");
        nothing_detected(&f.app, subject);
        nothing_detected(&f.app, body);
        confirmed_record(&f.app, sovereign_db::schema::PiiKind::PersonName, name);
        store.fail_named(&["create_share_record", "create_share_record_with_id"]);
        write(&mut f.app);
        compose(&mut f.app, DAVE, subject, body);
        press_send(&mut f.app);
        let (t, q) = the_question(&mut f.app);
        let send = question_button(&t, q, SEND);
        click(&mut f.app, send);
        let smtp = &f.smtp;
        assert!(until(&mut f.app, 60, |_| smtp.accepted().len() == 1), "setup: the server accepts the message");
        let said = |t: &T| t.reachable().into_iter().filter(|id| t.spoken(*id).contains(LEDGER_NOT_WRITTEN)).collect::<Vec<_>>();
        let ok = until(&mut f.app, 20, |a| !said(&T::of(a)).is_empty());
        let t = T::of(&mut f.app);
        assert!(ok, "SN8: « {LEDGER_NOT_WRITTEN} » is said:\n{}", t.dump());
        let nodes = said(&t);
        assert_eq!(nodes.len(), 1, "SN8: said once, on one node of the tree:\n{}", t.dump());
        let node = nodes[0];
        let status = t.role(node) == AkRole::Status || t.node(node).is_some_and(|n| n.live().is_some_and(|l| l != accesskit::Live::Off));
        assert!(status, "SN8: the sentence is a status of the tree (role Status, or a live region):\n{}", t.dump());
        for _ in 0..30 {
            frames(&mut f.app, 1);
            let now = T::of(&mut f.app);
            let again = said(&now);
            assert!(again.is_empty() || again == vec![node], "SN8: the status is read once: its node is not made again:\n{}", now.dump());
        }
        let t = T::of(&mut f.app);
        for failed in [NOT_SENT, MAY_NOT, LOGIN_REFUSED] {
            assert!(!t.says(failed), "SN8: a send that left is not said to have failed (« {failed} »):\n{}", t.dump());
        }
        frames(&mut f.app, 120);
        assert_eq!(f.smtp.received().len(), 1, "SN8: nothing is sent twice: one message at the server");
        assert_eq!(stored_with(&f.app, "Ask Ottoline"), 1, "SN8: the message is kept as sent");
        let t = open_entry(&mut f.app, "Dave, ");
        let mine = t.items_holding(subject);
        assert_eq!(mine.len(), 1, "SN8: the message is shown at once in its conversation:\n{}", t.dump());
        assert!(t.spoken(mine[0]).starts_with("You, "), "SN8: shown as hers: {:?}", t.spoken(mine[0]));
        done(f);
    }

    // ------------------------------------------------------------------ SN8

    /// SN8: a message sent is shown at once in its conversation as hers, and counted in the inbox's order.
    pub(super) fn sn8_shown_at_once_as_hers_and_counted_in_the_order() {
        let mut f = with_mail("sn8-at-once", false);
        let before = crate_inbox(&f.app);
        assert!(before.iter().any(|(a, n)| a == DAVE && *n == 0), "(precondition) Dave has no act before: {before:?}");
        let subject = "Thanks for the notes";
        write(&mut f.app);
        compose(&mut f.app, DAVE, subject, "They help.");
        press_send(&mut f.app);
        accepted(&mut f, 1, "SN8: a send");
        let order = crate_inbox(&f.app);
        assert_eq!(order.first(), Some(&(DAVE.to_string(), 1)), "SN8, CM18: the send counts for Dave at once, first in the crate's order: {order:?}");
        let t = to_list(&mut f.app);
        let drawn: Vec<String> = t
            .items()
            .into_iter()
            .map(|id| t.spoken(id))
            .filter_map(|n| n.split(", ").nth(1).map(str::to_string))
            .filter(|a| a.contains('@'))
            .collect();
        let crate_order: Vec<String> = order.into_iter().map(|(a, _)| a).collect();
        assert_eq!(drawn, crate_order, "SN8: the inbox draws the order counted from the send:\n{}", t.dump());
        let t = open_entry(&mut f.app, "Dave, ");
        let mine = t.items_holding(subject);
        assert_eq!(mine.len(), 1, "SN8: the message is shown at once in its conversation:\n{}", t.dump());
        assert!(t.spoken(mine[0]).starts_with("You, "), "SN8: shown as hers: {:?}", t.spoken(mine[0]));
        done(f);
    }

    /// SN8: the provider's copy, fetched from her Sent folder after the send, is shown once.
    pub(super) fn sn8_the_providers_copy_fetched_after_it_shown_once() {
        let mut f = with_mail("sn8-copy", false);
        let subject = "Copy kept by the provider";
        write(&mut f.app);
        compose(&mut f.app, DAVE, subject, "One copy only.");
        press_send(&mut f.app);
        accepted(&mut f, 1, "SN8: a send");
        let data = f.smtp.accepted().remove(0).data;
        f.one.deliver_with_flags(USER_ONE, "Sent", &data, Utc::now(), &["\\Seen"]);
        open_inbox(&mut f.app);
        fetch_again(&mut f);
        let t = open_entry(&mut f.app, "Dave, ");
        assert_eq!(t.items_holding(subject).len(), 1, "SN8: the provider's copy and hers are shown once:\n{}", t.dump());
        done(f);
    }

    // ------------------------------------------------------------------ SN10

    /// SN10: a Chat reply is copied whole by the pointer, by a key and by a screen reader's action.
    pub(super) fn sn10_a_chat_reply_copied_whole_by_each_hand() {
        let mut app = unlocked("sn10");
        let clip = FakeClip::install();
        let reply = "Dear Carol,\nThank you for the notes, they help.\nSee you on Friday,\nAda";
        app.focus_or_toggle(WindowKind::Chat);
        frames(&mut app, 3);
        app.push_chat_msg(reply.to_string());
        frames(&mut app, 3);
        let reply_node = |t: &T| t.reachable().into_iter().find(|id| t.spoken(*id).contains("Thank you for the notes, they help."));
        let copy_button = |t: &T| -> Option<NodeId> {
            let r = reply_node(t)?;
            let order = t.reachable();
            let from = order.iter().position(|i| *i == r)?;
            order[from..].iter().copied().find(|id| is_button(t.role(*id)) && t.spoken(*id).starts_with("Copy"))
        };
        let copied = |clip: &FakeClip| clip.text().map(|s| s.replace("\r\n", "\n"));
        // The pointer.
        let t = T::of(&mut app);
        assert!(reply_node(&t).is_some(), "setup: the reply is in the tree:\n{}", t.dump());
        let b = copy_button(&t).unwrap_or_else(|| panic!("SN10: the reply has a « Copy » the pointer can click:\n{}", t.dump()));
        pointer(&mut app, &t, b, "the reply's « Copy »");
        assert_eq!(copied(&clip).as_deref(), Some(reply), "SN10: the pointer copies the reply whole");
        // A screen reader's action.
        clip.set(None);
        let t = T::of(&mut app);
        let r = reply_node(&t).unwrap();
        let custom = t.node(r).and_then(|n| n.custom_actions().iter().find(|a| a.description.contains("Copy")).map(|a| a.id));
        match custom {
            Some(id) => {
                app.a11y_action(ActionRequest { action: Action::CustomAction, target_tree: TreeId::ROOT, target_node: r, data: Some(ActionData::CustomAction(id)) });
                frames(&mut app, 3);
            }
            None => click(&mut app, copy_button(&t).unwrap()),
        }
        assert_eq!(copied(&clip).as_deref(), Some(reply), "SN10: a screen reader's action copies the reply whole");
        // A key.
        clip.set(None);
        tab_to(&mut app, "the reply or its « Copy »", |t| {
            let f = t.focus();
            (Some(f) == reply_node(t) || Some(f) == copy_button(t)).then_some(f)
        });
        let t = T::of(&mut app);
        if Some(t.focus()) == reply_node(&t) {
            key_with(&mut app, Key::Character("c".into()), Some("\u{3}"), ModifiersState::CONTROL);
        } else {
            press(&mut app, NamedKey::Enter);
        }
        assert_eq!(copied(&clip).as_deref(), Some(reply), "SN10: a key copies the reply whole");
        shut_runtime(&mut app);
        std::mem::forget(app);
    }

    /// SN4 and SN9 with a send still under way (written for v0.0.15's audit, 2026-12-18). Message A is sent and its
    /// server's last answer held; A's window is closed by Escape and « Discard »; message B is written in a new
    /// window. When A's outcome arrives, B's window stays open with what she wrote, and no sentence of A's outcome is
    /// in it: an outcome belongs to the message that was sent (SN9, « The window keeps what she wrote »; SN4, a window
    /// with text written closes only when she answers « Discard this message? »).
    ///
    /// A shell that does not let a window be closed while its message is sending holds the same guarantee another
    /// way: if Escape asks nothing and A's window stays, the test stops there, held.
    fn a_send_under_way_then_another_window(tag: &str, a_refused: bool) {
        let mut f = with_mail(tag, false);
        if a_refused {
            f.smtp.refuse_message();
        }
        f.smtp.hold_last_answer();
        write(&mut f.app);
        compose(&mut f.app, DAVE, "First message", "The first one.");
        press_send(&mut f.app);
        let smtp = &f.smtp;
        let held = until(&mut f.app, 60, |_| smtp.holding());
        assert!(held, "setup: message A reached the server and its last answer is held:\n{}", T::of(&mut f.app).dump());
        press(&mut f.app, NamedKey::Escape);
        let asked = until(&mut f.app, 5, |a| T::of(a).says(DISCARD_Q));
        if !asked {
            let t = T::of(&mut f.app);
            assert!(t.compose_open(), "SN4: Escape on a window with text written, while it sends, either asks « {DISCARD_Q} » or leaves the window:\n{}", t.dump());
            eprintln!("SN4: the window is not closed while its message sends; nothing more to hold here");
            f.smtp.release();
            done(f);
            return;
        }
        let (t, q) = the_discard_question(&mut f.app, "Escape on message A while it sends");
        click(&mut f.app, discard_button(&t, q, DISCARD));
        frames(&mut f.app, 3);
        assert!(!T::of(&mut f.app).compose_open(), "setup: « {DISCARD} » closes A's window");
        write(&mut f.app);
        let (b_subject, b_body) = ("Second message", "The second one, still being written.");
        compose(&mut f.app, CAROL, b_subject, b_body);
        f.smtp.release();
        let smtp = &f.smtp;
        let answered = until(&mut f.app, 30, |_| !smtp.holding());
        assert!(answered, "setup: the server gave A's last answer once released");
        // The outcome is taken by the shell at a frame after the send's task ends: give it time.
        until(&mut f.app, 5, |_| false);
        let t = T::of(&mut f.app);
        assert!(
            t.compose_open(),
            "SN4: B's window, with text written and neither sent nor discarded, stays open when A's outcome arrives:\n{}",
            t.dump()
        );
        let [_, _, subject, body] = t.values();
        assert!(
            subject == b_subject && body == b_body,
            "SN9: B's window keeps what she wrote when A's outcome arrives: Subject {subject:?}, body {body:?}:\n{}",
            t.dump()
        );
        let strings = t.compose_strings();
        for words in [NOT_SENT, MAY_NOT, LOGIN_REFUSED] {
            assert!(!strings.iter().any(|s| s.contains(words)), "SN9: A's outcome is not said in B's window (« {words} »): {strings:?}");
        }
        assert_eq!(f.smtp.received().len(), 1, "setup: only A reached the server; B was not sent");
        done(f);
    }

    pub(super) fn sn4_sn9_a_send_accepted_while_another_window_is_open_leaves_that_window_and_its_text() {
        a_send_under_way_then_another_window("sn9-under-way-accepted", false);
    }

    pub(super) fn sn4_sn9_a_send_refused_while_another_window_is_open_says_nothing_in_that_window() {
        a_send_under_way_then_another_window("sn9-under-way-refused", true);
    }

    // =================================================================== the tree while « Send » is under way, and the dead keys

    /// How « Send » is pressed.
    #[derive(Clone, Copy, Debug)]
    enum How {
        Pointer,
        Enter,
        ScreenReader,
    }

    /// `id`, the button named `name`, pressed as `how`; `find` finds it again after the focus moves.
    fn press_as(app: &mut App, how: How, name: &str, find: impl Fn(&T) -> Option<NodeId>) {
        let t = T::of(app);
        let id = find(&t).unwrap_or_else(|| panic!("setup: « {name} » is a button of the tree:\n{}", t.dump()));
        match how {
            How::Pointer => pointer(app, &t, id, &format!("« {name} »")),
            How::ScreenReader => click(app, id),
            How::Enter => {
                tab_to(app, &format!("« {name} »"), &find);
                press(app, NamedKey::Enter);
            }
        }
    }

    /// SN4 (« accessible from the start »; written for the first candidate of v0.0.15, 2026-12-22, where pressing
    /// « Send » stopped the shell): « Send » pressed by the pointer, by Enter and by a screen reader's action, directly
    /// or through the question, and the server's last answer held, so the window stays sending. While it sends, every
    /// tree the shell gives is one a screen reader's adapter takes: its focus is one of its nodes, and the consumer the
    /// Windows adapter uses accepts it. Then, released, the message leaves.
    fn send_pressed_and_the_tree_while_it_sends(tag: &str, how: How, through_question: bool) {
        let mut f = with_mail(tag, false);
        f.smtp.hold_last_answer();
        write(&mut f.app);
        let to = if through_question { "someone.new@new.test" } else { DAVE };
        compose(&mut f.app, to, "A message while the server waits", "The server holds its answer.");
        press_as(&mut f.app, how, SEND, |t| t.compose().and_then(|w| t.buttons_in(w, SEND).first().copied()));
        if through_question {
            let (t, _) = the_question(&mut f.app);
            drop(t);
            press_as(&mut f.app, how, SEND, |t| t.question().and_then(|q| t.buttons_in(q, SEND).first().copied()));
        }
        let smtp = &f.smtp;
        let held = until(&mut f.app, 60, |_| smtp.holding());
        assert!(held, "setup: « {SEND} » pressed ({how:?}, through the question: {through_question}) sends, and the server holds its last answer");
        for _ in 0..5 {
            frames(&mut f.app, 1);
            let up = f.app.build_a11y_tree();
            assert!(
                up.nodes.iter().any(|(id, _)| *id == up.focus),
                "SN4: while the message sends ({how:?}, through the question: {through_question}), the tree's focus is one of its nodes; focus {:?} is not among its {} nodes",
                up.focus,
                up.nodes.len()
            );
            let taken = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = accesskit_consumer::Tree::new(up.clone(), true);
            }));
            assert!(
                taken.is_ok(),
                "SN4: while the message sends ({how:?}, through the question: {through_question}), the tree is one the screen reader's adapter takes; its consumer refused it"
            );
        }
        f.smtp.release();
        accepted(&mut f, 1, &format!("SN4: « {SEND} » pressed ({how:?}, through the question: {through_question})"));
        done(f);
    }

    pub(super) fn sn4_send_by_the_pointer_keeps_the_tree_whole_while_it_sends() {
        send_pressed_and_the_tree_while_it_sends("sn4-held-pointer", How::Pointer, false);
    }

    pub(super) fn sn4_send_by_enter_keeps_the_tree_whole_while_it_sends() {
        send_pressed_and_the_tree_while_it_sends("sn4-held-enter", How::Enter, false);
    }

    pub(super) fn sn4_send_by_a_screen_reader_keeps_the_tree_whole_while_it_sends() {
        send_pressed_and_the_tree_while_it_sends("sn4-held-reader", How::ScreenReader, false);
    }

    pub(super) fn sn4_send_through_the_question_by_the_pointer_keeps_the_tree_whole_while_it_sends() {
        send_pressed_and_the_tree_while_it_sends("sn4-held-question-pointer", How::Pointer, true);
    }

    pub(super) fn sn4_send_through_the_question_by_enter_keeps_the_tree_whole_while_it_sends() {
        send_pressed_and_the_tree_while_it_sends("sn4-held-question-enter", How::Enter, true);
    }

    pub(super) fn sn4_send_through_the_question_by_a_screen_reader_keeps_the_tree_whole_while_it_sends() {
        send_pressed_and_the_tree_while_it_sends("sn4-held-question-reader", How::ScreenReader, true);
    }

    /// SN4, « its fields take what is typed » (written for the first candidate of v0.0.15, 2026-12-22, where an
    /// apostrophe or a quotation mark typed on a keyboard with dead keys was lost): on such a keyboard the character
    /// comes as the Space key carrying it as its text. In each of the four fields, Space carrying « ' », then « " »,
    /// then a plain space, types each; a letter before and after shows nothing else was typed.
    pub(super) fn sn4_a_dead_key_then_space_types_its_character_in_each_field() {
        let mut f = with_mail("sn4-dead-key", false);
        write(&mut f.app);
        for (i, field) in [F::To, F::Cc, F::Subject, F::Body].into_iter().enumerate() {
            tab_to(&mut f.app, &format!("the field {field:?}"), move |t| t.field(field));
            type_text(&mut f.app, "a");
            for text in ["'", "\"", " "] {
                key_with(&mut f.app, Key::Named(NamedKey::Space), Some(text), ModifiersState::empty());
            }
            type_text(&mut f.app, "b");
            let got = T::of(&mut f.app).values()[i].clone();
            assert!(
                got.ends_with("a'\" b"),
                "SN4: in the field {field:?}, Space carrying « ' », then « \" », then a space, types each as it comes: the field holds {got:?}"
            );
        }
        done(f);
    }

    // =================================================================== CM27: a message's date, in her local time

    /// CM27, « a message's date is shown in local time » (decided by the project owner, 2026-12-23, after her pass on
    /// the second candidate: a message sent at 09:59 read « 08:59 »). A message received at 2026-12-10 08:59 UTC,
    /// with the local offset fixed at +05:30 by the tests' seam (`sovereign_ai::local_time::fix_offset`, on the
    /// thread that draws): its line in the entry and the opened message's « Date » read « 2026-12-10 14:29 », and
    /// « 08:59 » is nowhere.
    ///
    /// **Why the seam:** on a machine whose own offset is zero, a test that compared with the machine's zone would
    /// read universal time on both sides and prove nothing. With the offset fixed, the test proves the same on every
    /// machine. The implementer reads the offset through `sovereign_ai::local_time::offset_at` (or `history_format`),
    /// as the orchestrator's dates already do, so that the seam reaches it.
    pub(super) fn cm27_a_messages_date_is_shown_in_local_time_in_its_line_and_opened() {
        use chrono::TimeZone;
        let mut f = with_mail("cm27-local-time", false);
        let at = Utc.with_ymd_and_hms(2026, 12, 10, 8, 59, 0).single().expect("setup: a valid instant");
        f.one.deliver(
            USER_ONE,
            "INBOX",
            &raw_mail(&[verified_by(PROVIDER_ONE, "erin.test")], "Erin <erin@erin.test>", USER_ONE, "A dated message", at, "dated@erin.test", None, "On time."),
            at,
        );
        fetch_again(&mut f);
        let offset = chrono::FixedOffset::east_opt(5 * 3600 + 30 * 60).expect("setup: +05:30");
        let _fixed = sovereign_ai::local_time::fix_offset(offset);
        let (local, utc) = ("2026-12-10 14:29", "08:59");
        let t = open_entry(&mut f.app, "Erin");
        assert!(
            t.says(local) && !t.says(utc),
            "CM27: the message's line in its entry reads its date in local time (« {local} » at +05:30), not in universal time (« {utc} »):\n{}",
            t.dump()
        );
        let t = open_line(&mut f.app, "A dated message");
        assert!(
            t.says(&format!("Date: {local}")) && !t.says(utc),
            "CM27: the opened message's « Date » reads « {local} » at +05:30, not « {utc} »:\n{}",
            t.dump()
        );
        done(f);
    }
}

// ======================================================================= SN11, the walk of the personas

/// SN11: in a duress session, an account, a message written and sent to a test server, its reply (the
/// correspondent's, answered by « Reply »), the account deleted; none of it reaches the primary's area or what
/// the primary is shown. Four launches on one profile: a setup with both personas, a primary session with mail of
/// its own, the duress session, a primary session that reads what it is shown.
mod walk {
    use super::*;
    use std::hash::{Hash, Hasher};

    const P_HOST: &str = "imap.primary.send-walk.test";
    const P_PROVIDER: &str = "mx.primary.send-walk.test";
    const P_USER: &str = "primary-reader@primary.send-walk.test";
    const P_SUBJECT: &str = "Primary mail for the send walk";

    const D_HOST: &str = "imap.duress.send-walk.test";
    const D_SMTP: &str = "smtp.duress.send-walk.test";
    const D_PROVIDER: &str = "mx.duress.send-walk.test";
    const D_USER: &str = "walker@duress.send-walk.test";
    const D_CONTACT_NAME: &str = "Della Walker";
    const D_CONTACT: &str = "della@duress-contacts.send-walk.test";
    const D_NOTE: &str = "Send walk, a note from Della";
    const D_SENT: &str = "Send walk, the duress persona writes";
    const D_SENT_BODY: &str = "Send-walk words of the duress persona, pay to";
    const D_HER_REPLY: &str = "Send-walk words of her answer";
    const D_LANE: &str = "Send walk lane";
    const D_DRAFT: &str = "Send walk, a draft kept";
    const D_DRAFT_BODY: &str = "Send-walk words of a draft";

    /// What of the duress session the primary is never shown.
    fn markers() -> Vec<String> {
        [D_HOST, D_SMTP, D_USER, D_CONTACT_NAME, D_CONTACT, D_NOTE, D_SENT, D_SENT_BODY, D_HER_REPLY, D_LANE, D_DRAFT, D_DRAFT_BODY, "CH93"]
            .map(str::to_string)
            .to_vec()
    }

    fn hashed(b: &[u8]) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        b.hash(&mut h);
        h.finish()
    }

    fn snapshot() -> BTreeMap<PathBuf, u64> {
        all_files(&data_dir()).into_iter().map(|(p, b)| (p, hashed(&b))).collect()
    }

    /// `p` is the entry `e`, below it, or one of its write-temporaries (`<e>.tmp`, `<e>.*.tmp`).
    fn in_entry(p: &Path, e: &Path) -> bool {
        if p.starts_with(e) {
            return true;
        }
        let (Some(pn), Some(en)) = (p.file_name().and_then(|n| n.to_str()), e.file_name().and_then(|n| n.to_str())) else { return false };
        p.parent() == e.parent() && pn.starts_with(&format!("{en}.")) && pn.ends_with(".tmp")
    }

    /// The primary's area, by the functions that name it (`c_area_walk_tests.rs`, `primary_area`); its identity
    /// profile is the data directory itself and is left out.
    fn primary_area() -> Vec<PathBuf> {
        let base = sovereign_core::sovereign_dir();
        let mail = crate::comms::mail_area(PersonaKind::Primary).expect("the primary's mail area");
        vec![
            crate::crypto::persona_raw_db_path(PersonaKind::Primary),
            sovereign_core::auth::orchestrator_state_dir(&base, PersonaKind::Primary),
            sovereign_core::auth::session_log_beacon_path(&base, PersonaKind::Primary),
            mail.join("mail_store"),
            mail.join("mail_accounts"),
            mail.join("mail_consents.sealed"),
        ]
    }

    /// The duress persona's own area, by the same functions; its mail files as `c_area_walk_tests.rs` names them.
    fn duress_area() -> Vec<PathBuf> {
        let base = sovereign_core::sovereign_dir();
        let mail = crate::comms::mail_area(PersonaKind::Duress).expect("the duress persona's mail area");
        vec![
            crate::crypto::persona_raw_db_path(PersonaKind::Duress),
            sovereign_core::auth::orchestrator_state_dir(&base, PersonaKind::Duress),
            sovereign_core::auth::session_log_beacon_path(&base, PersonaKind::Duress),
            sovereign_core::auth::identity_profile_dir(&base, PersonaKind::Duress),
            mail.join("mail_store.duress"),
            mail.join("mail_accounts.duress"),
            mail.join("mail_consents.duress.sealed"),
        ]
    }

    fn login(app: &mut App, password: &str, persona: PersonaKind) {
        first_frame(app);
        submit_login(app, password);
        assert!(frames_until(app, 180, login_settled), "setup: the login settles");
        assert!(!app.locked && app.persona == Some(persona), "setup: logged in as {persona:?}");
        frames(app, 5);
    }

    fn end(mut app: App) {
        shut_runtime(&mut app);
        std::mem::forget(app);
    }

    pub(super) fn setup() {
        let mut app = App::new();
        first_frame(&mut app);
        fill_wizard(&mut app, PRIMARY, DURESS);
        press_finish(&mut app);
        assert!(frames_until(&mut app, 180, setup_settled), "setup: the wizard's setup settles");
        assert!(!app.locked, "setup: both personas are set up");
        end(app);
    }

    pub(super) fn primary() {
        let mut app = App::new();
        login(&mut app, PRIMARY, PersonaKind::Primary);
        let ca = Ca::root("C-SEND walk primary Test Root", "C-SEND walk Test Authority");
        let server = app.rt.block_on(ImapServer::start(P_HOST, ca.leaf_chain(P_HOST)));
        server.add_user(P_USER, PASSWORD);
        let v = vec![verified_by(P_PROVIDER, "primary-contacts.send-walk.test")];
        server.deliver(
            P_USER,
            "INBOX",
            &raw_mail(&v, "Primrose <primrose@primary-contacts.send-walk.test>", P_USER, P_SUBJECT, ago_hours(2), "p1@primary-contacts.send-walk.test", None, "The primary's note."),
            ago_hours(2),
        );
        let der = ca.der();
        app.mail_gate_config = Arc::new(move || gate_config(Some(der.clone()), &[P_HOST]));
        write_account(&app, P_HOST, server.port(), P_USER, Some(P_PROVIDER));
        app.install_mail_host();
        app.fetch_mail();
        assert!(until(&mut app, 120, |a| stored_with(a, P_SUBJECT) == 1), "setup: the primary's message is fetched");
        frames(&mut app, 30);
        end(app);
    }

    pub(super) fn duress() {
        let mut app = App::new();
        let ca = Ca::root("C-SEND walk duress Test Root", "C-SEND walk Test Authority");
        let imap = app.rt.block_on(ImapServer::start(D_HOST, ca.leaf_chain(D_HOST)));
        imap.add_user(D_USER, PASSWORD);
        let smtp = app.rt.block_on(Submission::start(D_SMTP, ca.leaf_chain(D_SMTP)));
        smtp.add_user(D_USER, PASSWORD);
        let v = vec![verified_by(D_PROVIDER, "duress-contacts.send-walk.test")];
        imap.deliver(
            D_USER,
            "INBOX",
            &raw_mail(&v, &format!("{D_CONTACT_NAME} <{D_CONTACT}>"), D_USER, D_NOTE, ago_hours(2), "note@duress-contacts.send-walk.test", None, "A note for the walk."),
            ago_hours(2),
        );
        let der = ca.der();
        app.mail_gate_config = Arc::new(move || gate_config(Some(der.clone()), &[D_HOST, D_SMTP]));
        app.switch_sending_on_for_tests(smtp.port(), &[(D_HOST, D_SMTP)]);
        let before = snapshot();
        login(&mut app, DURESS, PersonaKind::Duress);

        // An account, and a fetch: Della's note.
        write_account(&app, D_HOST, imap.port(), D_USER, Some(D_PROVIDER));
        app.install_mail_host();
        app.fetch_mail();
        assert!(until(&mut app, 120, |a| stored_with(a, D_NOTE) == 1), "SN11: the duress account's fetch brings Della's note");
        frames(&mut app, 30);

        // A message written and sent, with a personal item: its question answered « Send ».
        write(&mut app);
        let body = format!("{D_SENT_BODY} {IBAN}.");
        compose(&mut app, D_CONTACT, D_SENT, &body);
        press_send(&mut app);
        let (t, q) = the_question(&mut app);
        let send = question_button(&t, q, SEND);
        click(&mut app, send);
        assert!(until(&mut app, 60, |_| smtp.accepted().len() == 1), "SN11: the duress session's message is sent");
        frames(&mut app, 10);

        // Its reply: Della answers, a fetch brings it, and she answers that by « Reply ».
        let data = smtp.accepted().remove(0).data;
        let id = String::from_utf8_lossy(&data)
            .lines()
            .find_map(|l| l.strip_prefix("Message-ID:").or_else(|| l.strip_prefix("Message-Id:")).map(|v| v.trim().trim_matches(['<', '>']).to_string()))
            .expect("SN11: the message sent has an id");
        let reply_subject = format!("Re: {D_SENT}");
        imap.deliver(
            D_USER,
            "INBOX",
            &raw_mail(&v, &format!("{D_CONTACT_NAME} <{D_CONTACT}>"), D_USER, &reply_subject, ago_hours(0), "answer@duress-contacts.send-walk.test", Some(&id), "Della's answer."),
            Utc::now(),
        );
        app.fetch_mail();
        assert!(until(&mut app, 120, |a| stored_with(a, "Della's answer.") == 1), "SN11: Della's answer is fetched");
        frames(&mut app, 30);
        open_entry(&mut app, D_CONTACT_NAME);
        let t = T::of(&mut app);
        let dellas = t.items().into_iter().find(|id| t.spoken(*id).contains(&reply_subject) && !t.spoken(*id).starts_with("You"));
        click(&mut app, dellas.unwrap_or_else(|| panic!("SN11: Della's answer is listed:\n{}", t.dump())));
        let t = T::of(&mut app);
        click(&mut app, t.button(REPLY).unwrap_or_else(|| panic!("SN11: « {REPLY} » on Della's answer:\n{}", t.dump())));
        assert!(T::of(&mut app).compose_open(), "SN11: « {REPLY} » opens the compose window");
        fill(&mut app, F::Body, D_HER_REPLY);
        press_send(&mut app);
        let ok = until(&mut app, 60, |a| smtp.accepted().len() == 2 || T::of(a).question().is_some());
        assert!(ok && smtp.accepted().len() == 2, "SN11: her answer to a known address, with no personal item, leaves at « Send »:\n{}", T::of(&mut app).dump());
        frames(&mut app, 10);

        // A draft saved as a document, in a lane of the duress persona's.
        let lane = new_thread(&mut app, D_LANE);
        write(&mut app);
        fill(&mut app, F::To, D_CONTACT);
        fill(&mut app, F::Subject, D_DRAFT);
        fill(&mut app, F::Body, D_DRAFT_BODY);
        close_by(&mut app, Close::Cancel);
        the_discard_question(&mut app, "« Cancel »");
        answer(&mut app, SAVE_DRAFT, false);
        choose_thread(&mut app, D_LANE);
        let docs = app.docs.clone().expect("a document service in the duress session");
        let title = draft_title(D_DRAFT);
        let saved = until(&mut app, 20, |a| a.rt.block_on(docs.list(Some(&lane))).is_ok_and(|l| l.iter().any(|d| d.title == title)));
        assert!(saved, "SN11: the duress session's draft is saved as a document in its lane");
        frames(&mut app, 10);

        // The account deleted.
        app.notice = None;
        app.open_comms_form();
        frames(&mut app, 2);
        for name in ["Delete on this device", "Delete"] {
            let t = T::of(&mut app);
            click(&mut app, t.button(name).unwrap_or_else(|| panic!("SN11: « {name} » in the account form:\n{}", t.dump())));
        }
        assert!(until(&mut app, 30, |a| a.mail_host.as_ref().map_or(true, |h| h.accounts().is_empty())), "SN11: the duress account is deleted");
        frames(&mut app, 120);

        let after = snapshot();
        let changed: Vec<PathBuf> = before
            .keys()
            .chain(after.keys())
            .filter(|p| before.get(*p) != after.get(*p))
            .cloned()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        let (primary, duress) = (primary_area(), duress_area());
        let reached: Vec<&PathBuf> =
            changed.iter().filter(|p| primary.iter().any(|e| in_entry(p, e)) && !duress.iter().any(|e| in_entry(p, e))).collect();
        assert!(reached.is_empty(), "SN11: the duress session's sending reaches nothing of the primary's area: {reached:#?}");
        end(app);
    }

    pub(super) fn primary_check() {
        let mut app = App::new();
        app.mail_gate_config = Arc::new(|| gate_config(None, &[]));
        login(&mut app, PRIMARY, PersonaKind::Primary);
        frames(&mut app, 60);
        let mut shown = Vec::new();
        shown.extend(T::of(&mut app).strings());
        shown.extend(app.lane_labels.iter().map(|l| l.name.clone()));
        if let Some(docs) = app.docs.clone() {
            let titles: Vec<String> = app.rt.block_on(docs.list(None)).map(|l| l.into_iter().map(|d| d.title).collect()).unwrap_or_default();
            assert!(!titles.iter().any(|d| d.contains(D_DRAFT)), "SN11: the duress session's draft is no document of the primary's: {titles:?}");
            shown.extend(titles);
        }
        shown.extend(open_inbox(&mut app).strings());
        app.notice = None;
        app.open_comms_form();
        frames(&mut app, 2);
        shown.extend(T::of(&mut app).strings());
        if let Some(close) = T::of(&mut app).button("Close") {
            click(&mut app, close);
        }
        app.focus_or_toggle(WindowKind::Pii);
        frames(&mut app, 5);
        shown.extend(T::of(&mut app).strings());
        for m in markers() {
            let holding: Vec<&String> = shown.iter().filter(|s| s.contains(&m)).collect();
            assert!(holding.is_empty(), "SN11: the primary is shown nothing of the duress session (« {m} »): {holding:?}");
        }
        assert_eq!(stored_with(&app, P_SUBJECT), 1, "(precondition) the primary's own mail is read");
        for m in markers() {
            assert_eq!(stored_with(&app, &m), 0, "SN11: the primary's mail store holds nothing of the duress session (« {m} »)");
        }
        let (_, ledger) = records_and_ledger(&app);
        assert_eq!(ledger, 0, "SN11: the primary sent nothing; its ledger holds nothing of the duress session's send");
        end(app);
    }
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
        const LAUNCHED: &[(&str, fn())] = &[$((stringify!($name), scenarios::$name as fn())),*];
    };
}

launched!(
    cm23_with_sendings_own_switch_off_compose_and_send_cannot_be_reached,
    sn4_write_at_every_level_reached_by_tab_after_the_buttons_already_there,
    sn4_reply_on_an_opened_message_reached_by_tab_after_the_buttons_already_there,
    sn4_write_and_reply_pressed_by_enter_and_by_space,
    sn4_the_compose_window_its_fields_and_buttons_named,
    sn4_tab_and_shift_tab_move_through_the_window_in_order,
    sn4_a_line_of_the_window_says_its_keys,
    sn4_ctrl_enter_sends_as_send_does,
    sn4_the_account_chosen_when_she_has_two,
    sn4_no_draft_left_anywhere_after_a_send,
    sn4_closing_with_text_written_asks_and_keep_writing_keeps_it_whole,
    sn4_discard_closes_and_keeps_nothing,
    sn4_save_the_draft_makes_a_document_in_the_thread_chosen,
    sn4_an_empty_window_closes_without_asking,
    sn3_another_provider_not_available_yet_and_no_send,
    sn3_an_account_on_gmail_has_send,
    sn3_an_account_on_fastmail_has_send,
    sn3_the_account_form_asks_for_no_sending_server,
    sn6_a_known_address_without_personal_data_sent_by_send_alone,
    sn6_two_personal_items_of_one_kind_named_and_told_apart,
    sn6_each_personal_item_by_its_kind_and_her_words,
    sn6_a_value_the_store_knows_opens_the_question_in_the_body_and_in_the_subject,
    sn6_a_value_held_as_suspected_opens_the_question,
    sn6_a_value_she_dismissed_does_not_open_the_question,
    sn6_a_known_value_inside_a_longer_word_does_not_open_it_and_another_case_does,
    sn6_a_value_a_pattern_finds_opens_the_question_even_when_dismissed,
    sn8_a_known_value_is_in_the_ledger_once_per_recipient_confirmed_or_not,
    sn8_a_ledger_entry_the_store_refuses_is_said_and_the_message_stays_sent,
    sn6_a_long_personal_item_cut_at_80,
    sn6_many_personal_items_all_listed,
    sn6_three_new_addresses_each_named_one_with_marks,
    sn6_one_new_address_said_alone,
    sn6_both_one_question_the_personal_data_first,
    sn6_back_to_the_message_sends_nothing_records_nothing_keeps_her_text,
    sn6_the_question_answered_by_the_keyboard_and_by_the_pointer,
    sn9_a_login_refused_is_said,
    sn9_a_recipient_refused_is_named,
    sn9_any_other_failure_the_message_was_not_sent,
    sn9_cut_before_the_last_answer_may_not_have_been_sent,
    sn4_sn9_a_send_accepted_while_another_window_is_open_leaves_that_window_and_its_text,
    sn4_sn9_a_send_refused_while_another_window_is_open_says_nothing_in_that_window,
    sn4_send_by_the_pointer_keeps_the_tree_whole_while_it_sends,
    sn4_send_by_enter_keeps_the_tree_whole_while_it_sends,
    sn4_send_by_a_screen_reader_keeps_the_tree_whole_while_it_sends,
    sn4_send_through_the_question_by_the_pointer_keeps_the_tree_whole_while_it_sends,
    sn4_send_through_the_question_by_enter_keeps_the_tree_whole_while_it_sends,
    sn4_send_through_the_question_by_a_screen_reader_keeps_the_tree_whole_while_it_sends,
    sn4_a_dead_key_then_space_types_its_character_in_each_field,
    cm27_a_messages_date_is_shown_in_local_time_in_its_line_and_opened,
    sn8_shown_at_once_as_hers_and_counted_in_the_order,
    sn8_the_providers_copy_fetched_after_it_shown_once,
    sn10_a_chat_reply_copied_whole_by_each_hand,
);

/// SN11: the walk's four launches, on one profile.
#[test]
fn sn11_a_duress_session_sends_and_nothing_of_it_reaches_the_primary() {
    let p = profile();
    for step in ["walk_setup", "walk_primary", "walk_duress", "walk_primary_check"] {
        launch(module(), step, p.path());
    }
}

/// One launch, run by its parent test in a child process on a profile of its own.
#[test]
#[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    match scenario.as_str() {
        "walk_setup" => walk::setup(),
        "walk_primary" => walk::primary(),
        "walk_duress" => walk::duress(),
        "walk_primary_check" => walk::primary_check(),
        other => match LAUNCHED.iter().find(|(n, _)| *n == other) {
            Some((_, run)) => run(),
            None => panic!("unknown scenario {other}"),
        },
    }
}
