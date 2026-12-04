//! **C-COMMS in the native shell, step L4d: the inbox, reading** (spec ch. 13, *Email, read-only —
//! contract (C-COMMS)*, CM27 at v2.0.209, with CM2, CM8, CM10, CM13, CM14, CM16, CM18, CM19, CM19b,
//! CM24 and CM25; ch. 12, C-SAY; plan `v0.0.14-scope.md`, « L4 in steps, for the chain », step 5).
//! Behaviours on a real, headless `App`, read and pressed through the accessibility tree, its
//! actions and the keys, as she reaches them. Nothing drives or captures the desktop.
//!
//! **Each test is one launch of this binary in a child process, on a temporary profile of its own**
//! (`SOVEREIGN_DATA_DIR`), as the L4c tests are: the accounts' configuration, the passwords on the
//! device, the consents and the mail store live in the persona's area of the data directory.
//!
//! **The fixture store is a real fetch.** The mail engine's own recording IMAP server
//! (`sovereign-comms/tests/mail_engine/imap_server.rs`, read by path) serves the mail, on loopback,
//! behind the persona's gate, which trusts a test authority made in the test and lets loopback
//! through (`GateConfig::allow_loopback_for_tests`, given through L4c's seam
//! `App::mail_gate_config`). Her accounts are written as the form writes them (the accounts'
//! configuration, her password on this device, her consent), through `sovereign-comms`'s own types,
//! before the mail host opens them, since the form fixes the port at 993 and the test server cannot
//! answer there. Then `App::fetch_mail` (L4c's seam) fetches, as « Fetch mail » does.
//!
//! **What is held here, with the contract's words** (CM27):
//! - « With mail switched on (CM23), the inbox (`i`) lists the persona's mail from the mail store,
//!   computed in the crate (CM18, D16) ».
//! - « Mail is fetched when she presses « Fetch mail », at the top of the inbox, and once at each
//!   unlock, for every account whose password is kept […]. Nothing fetches on a timer in v0.0.14. A
//!   fetch that brings mail says it as CM19 does; an account that cannot be fetched says why on its
//!   line in the form (CM26), and once in the inbox as a status, which takes no focus. » The fetch at
//!   each unlock is its own test (`cm27_each_unlock_fetches_every_account_whose_password_is_kept_once`),
//!   since whether the unlock fetches is still being settled: it may be dropped if that changes.
//! - « The list: her contacts in CM18's order, then « Not recognized » (CM24) when it holds mail. A
//!   contact's entry shows its name as its latest message claims it, its address beside it (CM14),
//!   its nature when she set one, « Favourite » when it is one, and how many of its messages are not
//!   read (CM2). « Not recognized » shows how many messages it holds. »
//! - « A contact's messages, newest first by the date the server received them (CM25), each line
//!   with who sent it (« You » for her own), its date, its subject, « unread » when it is, and its
//!   account when she has two (CM16). A message is « unread » until the server marks it `\Seen` or
//!   she opens it on this device, which marks it on this device only (CM2). « Not recognized »
//!   lists its messages the same way, each with its address and « Sender not verified by {provider}
//!   » (CM24). »
//! - « A message, opened: who it claims to be from, with the address and the provenance line when
//!   the sender was not verified; whom it was sent to; the date; the account; the subject; the body
//!   as text (CM8), each token shown by its label (CM10); the attachments by name, type and decoded
//!   size; and, under it, the other messages of its conversation, newest first (CM16). A sender's
//!   control and direction characters are marks everywhere (CM19b). »
//! - « A link is shown as its text followed by the address it opens, « {text} — {address} », and
//!   nothing else is done with it (CM13): Enter on it, or a click, opens that address in Sovereign's
//!   browser (ch. 10). »
//! - « In the accessibility tree: the window is named « Inbox »; the list's entries are list items
//!   named as drawn (« {name}, {address}, {n} unread, Favourite, {nature} », the parts that apply;
//!   « Not recognized, {n} messages »); a message's line is a list item named « {sender}, {subject},
//!   {date}, unread » (the parts that apply); an opened message's parts are labels spoken by their
//!   value, the body included; each link is a link named « {text} — {address} »; « Fetch mail » and
//!   « Back » are buttons named as drawn. CM19's notice is said once and takes no focus. »
//! - « The keys: Up and Down move in a list, Enter opens the entry or the message, Backspace or
//!   « Back » goes back one level, Escape closes the inbox; Tab moves between the list and the
//!   buttons and, in an opened message, through its links in order. A line of the window says its
//!   keys (SQ4). Each key does what a click does (SQ5). »
//! - CM19: « A sync that brings new mail shows a notice, says it to a screen reader once (C-SAY's
//!   rule), and never takes the focus. The notice says how many messages arrived and for which
//!   account: no subject and no name, which a sender writes. »
//! - CM19b: « Control and direction-override characters in a subject, a name or an attachment's name
//!   are shown as marks, never obeyed […]. The subject and the attachments' names are scanned for
//!   personal data as the body is. » (Their keys and their storage: `sovereign-ai`,
//!   `src/pii/c_comms_cm19b_tests.rs`, and `sovereign-comms`, `tests/mail_engine/cm19b_fields.rs`.)
//!
//! **Tests that carry the contract's exact words** (a word changed in the contract changes them):
//! the constants under « The contract's words ».
//!
//! **Not held here, and why:**
//! - Where a favourite stands in the list: it awaits a decision (the order test compares the list
//!   with the crate's order, `MailStore::inbox`, with no favourite set, and the favourite's test
//!   reads its name only).
//! - The date's form on a line and in an opened message: the contract does not give it; a line's
//!   date part is read as present and not empty.
//! - Her gestures (hide, promote, file, favourite, nature): step L4e. A favourite and a nature are
//!   set here through `MailAdditions` (L4b's seam), as another device's would arrive.
//!
//! **The seams** (the code supplies them; nothing else is assumed of it):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `App::browser_requests` | `pub(crate) fn browser_requests(&self) -> Vec<String>` | every address the shell has handed its browser to open, in order, whatever handed it (a link of the inbox, the browser's own bar), recorded when it is handed, before any check or load; empty when nothing was handed |
//! | `App::fetch_mail`, `App::mail_gate_config`, `App::install_mail_host`, `App::mail_account_form_open`, `MailHost::accounts` | as L4a and L4c named them | the fetch of every account with a password; the gate the host builds; the host at an unlock |
//! | the fetch's identifier | `MailHost`'s fetch of an account whose server `sovereign_comms::mail::known_provider` does not know uses its configuration's `provider_identifier` as a name matched whole (CM24: « the provider's identifier, which each account's configuration names ») | the fixture's servers (`imap.one.test`, `imap.two.test`) are known to no table; their accounts name `mx.one.test` and `mx.two.test` |
//! | the mail store, read back | `MailStore::open`, `MailStore::inbox`, `MailAdditions::{new, read, set_favourite, set_nature}`, `MailStore::contact_identity` (L3, L4b) over the persona's mail area (`crate::comms::mail_area`) and the key `AccountKey::derive_mail_store_key` | the test reads the crate's order the inbox must draw (CM18, D16) |
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong,
//! not edit it):
//! - « The window is named « Inbox » »: a node of the tree spoken « Inbox » while the inbox is the
//!   window on top. « List items »: nodes of role `ListItem`, in tree order as drawn.
//! - « Named as drawn (« {name}, {address}, {n} unread, Favourite, {nature} », the parts that apply)
//!   »: an entry's spoken name is exactly those parts joined by « , », in that order, a part left
//!   out when it does not apply (« {n} unread » when `n` is at least 1). A nature is one word that
//!   holds « person », « organisation » or « automatic » in any case (the contract does not give the
//!   drawn word).
//! - « The name as its latest message claims it »: the display name of the `From` of the contact's
//!   message the server received last (`INTERNALDATE`), as CM25 orders messages.
//! - « A message's line is a list item named « {sender}, {subject}, {date}, unread » »: split on
//!   « , », its first part is the sender (« You » for her own, a name or an address otherwise), its
//!   second the subject as shown, its third the date (present, not empty), and « unread » is a last
//!   part exactly when the message is unread. The test's subjects hold no comma. « Its account when
//!   she has two »: the account's address is in the line's strings (its name, value, description, or
//!   a node under it); with one account it is not.
//! - « Her own » messages in a contact's list: her messages from the folder marked `\Sent` that
//!   address that contact (`To`).
//! - « Not recognized » lists its messages with « its address and « Sender not verified by {provider}
//!   » »: both are in the line's strings; `{provider}` is the identifier the account's configuration
//!   names, as the chat's report says it (CM11, CM25).
//! - « Opened message's parts are labels spoken by their value, the body included »: the body's text,
//!   as shown, is a node of role `Label` whose spoken name holds it; every part is a string of the
//!   tree while the message is open. « Under it »: after the body's node in tree order.
//! - « Attachments by name, type and decoded size »: a string of the tree holds the name as shown,
//!   one holds the type, and the string holding the name holds a number for the size.
//! - « Marks »: a control character other than a line break or a tab, or a direction override
//!   (U+202E), is not in any string of the tree; the words on each side are, and something stands
//!   between them.
//! - « Nothing visited before the gesture »: until Enter or a click on the link, the shell has handed
//!   its browser no address (`browser_requests`), no browser window is open, and the gate was asked
//!   for none of the link's hosts.
//! - « Unread cleared by opening, on this device only, with no flag sent (CM1) »: after opening, the
//!   line has no « unread » and the entry's count goes down; the server received no `STORE` and
//!   recorded no flag change; the message is still unread on the server; and a later fetch, which
//!   reads the server's flags again (CM2), does not make it unread again here.
//! - « Said once and takes no focus »: a node with a live setting other than off whose name holds
//!   the notice is announced once over the frames that follow (by the Windows adapter's rule, as
//!   C-SAY's tests hear it); the focus is where it was before the fetch. « How many and which
//!   account »: the notice holds the number as a word and the account's address; it holds none of
//!   the subjects, names or addresses of the mail that arrived.
//! - « An account that cannot be fetched says why on its line in the form »: after the fetch, the
//!   form (`e`) holds a string naming the account's server that it did not hold before the fetch.
//! - « Fetch mail » « at the top of the inbox »: before every list item in tree order.
//! - « A line of the window says its keys »: one string of the tree holds « Up », « Down », « Enter
//!   », « Backspace », « Esc » and « Tab ».
//! - « Once at each unlock […]. Nothing fetches on a timer »: after a real login (the setup in a
//!   first launch, the login in a second, on the same profile), each account with a password is
//!   asked of the gate once, and not again over the next 8 seconds of frames; an account whose
//!   password this device no longer finds is not asked. A timer longer than that is not seen.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use accesskit::{Action, ActionRequest, Live, NodeId, Role as AkRole, TreeId, TreeUpdate};
use accesskit_consumer::{common_filter, FilterResult, Node as CNode, Tree, TreeChangeHandler};
use chrono::{DateTime, Utc};
use sovereign_ai::docs_host::testing;
use sovereign_comms::gate::{ConsentStore, GateConfig, PinnedProvider, Resolver, Roots, Server, Timeouts};
use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailAdditions, MailCredentials, MailStore, Nature, PasswordChoice};
use sovereign_comms::EmailAccountConfig;
use sovereign_core::auth::PersonaKind;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::GraphDB;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::first_run_tests::{
    fill_wizard, first_frame, frames_until, is_button, launch, login_settled, press_finish, profile, setup_settled, shut_runtime,
    submit_login, CHILD_VAR, DURESS, H, PRIMARY, W,
};
use super::App;
use crate::gate_support::{Ca, LOOPBACK};
use crate::imap_server::ImapServer;

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= the contract's words

const INBOX: &str = "Inbox";
const FETCH_MAIL: &str = "Fetch mail";
const BACK: &str = "Back";
const NOT_RECOGNIZED: &str = "Not recognized";
const YOU: &str = "You";
const UNREAD: &str = "unread";
const FAVOURITE: &str = "Favourite";
const LINK_DASH: &str = " \u{2014} ";

fn unread_part(n: usize) -> String {
    format!("{n} {UNREAD}")
}

fn not_recognized_entry(n: usize) -> String {
    format!("{NOT_RECOGNIZED}, {n} messages")
}

fn not_verified_by(provider: &str) -> String {
    format!("Sender not verified by {provider}")
}

fn link_name(text: &str, address: &str) -> String {
    format!("{text}{LINK_DASH}{address}")
}

/// The labels CM10 shows a token by (`PiiKind::label`).
const EMAIL_LABEL: &str = "[Email]";

// ======================================================================= the fixture's mail

const HOST_ONE: &str = "imap.one.test";
const HOST_TWO: &str = "imap.two.test";
const USER_ONE: &str = "person@one.test";
const USER_TWO: &str = "person@two.test";
const PROVIDER_ONE: &str = "mx.one.test";
const PROVIDER_TWO: &str = "mx.two.test";
const PASSWORD: &str = "app-password-for-the-inbox-tests";

/// A value the personal-data patterns find (an e-mail address), never shown as itself.
const VALUE: &str = "ada.private@example.test";

const ALICE: &str = "alice@good.test";
const BOB: &str = "bob@good.test";
const CAROL: &str = "carol@good.test";
const MALLORY: &str = "mallory@good.test";
const STRANGER: &str = "stranger@nowhere.test";

const S_FIRST: &str = "Lunch on Friday";
const S_HERS: &str = "Re Friday her answer";
const S_LATEST: &str = "Re Friday again";
const S_INVOICE_PREFIX: &str = "Invoice for";
const S_YOUR_INVOICE: &str = "Your invoice";
const S_CAROL: &str = "Hello from Carol";
const S_PRIZE_ONE: &str = "Prize one";
const S_PRIZE_TWO: &str = "Prize two";

const LINK_ONE: (&str, &str) = ("Lunch menu", "https://menu.example/today");
const LINK_TWO: (&str, &str) = ("Directions", "https://map.example/route?from=station");

const ATTACHMENT_NAMED: &str = "notes.txt";
const ATTACHMENT_PDF: &str = "summary.pdf";
const ATTACHMENT_SIZE: usize = 2048;

fn ago_hours(h: i64) -> DateTime<Utc> {
    Utc::now() - chrono::Duration::hours(h)
}

/// `=?UTF-8?B?…?=` of `s`.
fn encoded_word(s: &str) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in s.as_bytes().chunks(3) {
        let n = (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    format!("=?UTF-8?B?{out}?=")
}

fn base64(bytes: &[u8]) -> String {
    let w = encoded_word(std::str::from_utf8(bytes).unwrap());
    w.trim_start_matches("=?UTF-8?B?").trim_end_matches("?=").to_string()
}

/// The line her provider adds when the mail passed DMARC for the `From`'s domain.
fn verified_by(provider: &str, domain: &str) -> String {
    format!("Authentication-Results: {provider};\r\n\tdkim=pass header.d={domain} header.s=s1;\r\n\tdmarc=pass (p=REJECT) header.from={domain}")
}

/// A mail: headers above (her provider's), then the fields given; `date` is its `Date` header,
/// which its sender writes.
#[allow(clippy::too_many_arguments)]
fn mail(above: &[String], from: &str, to: &str, subject: &str, date: DateTime<Utc>, id: &str, reply_to: Option<&str>, content: &str) -> Vec<u8> {
    let mut out = String::new();
    for l in above {
        out.push_str(l);
        out.push_str("\r\n");
    }
    out.push_str(&format!("From: {from}\r\nTo: {to}\r\nSubject: {subject}\r\nDate: {}\r\nMessage-ID: <{id}>\r\n", date.to_rfc2822()));
    if let Some(r) = reply_to {
        out.push_str(&format!("In-Reply-To: <{r}>\r\nReferences: <{r}>\r\n"));
    }
    out.push_str("MIME-Version: 1.0\r\n");
    out.push_str(content);
    out.into_bytes()
}

fn plain(body: &str) -> String {
    format!("Content-Type: text/plain; charset=UTF-8\r\n\r\n{body}\r\n")
}

/// Her mail, with the contacts and the strangers the tests read. Account one: Alice (three messages
/// of one conversation, one of them hers), Bob (one received with a value in its subject and two
/// attachments, one hers sent), Mallory (a name and a subject with a direction override), two from
/// a stranger the provider did not verify. Account two: Carol.
fn deliver_her_mail(one: &ImapServer, two: Option<&ImapServer>) -> Option<u32> {
    let v1 = vec![verified_by(PROVIDER_ONE, "good.test")];
    // Alice's first, read on the server; her latest, unread, with a `Date` older than all.
    one.deliver_with_flags(
        USER_ONE,
        "INBOX",
        &mail(&v1, "Alice Old <alice@good.test>", USER_ONE, S_FIRST, ago_hours(144), "first@good.test", None, &plain("Shall we have lunch on Friday?")),
        ago_hours(144),
        &["\\Seen"],
    );
    one.deliver_with_flags(
        USER_ONE,
        "Sent",
        &mail(&[], USER_ONE, "Alice <alice@good.test>", S_HERS, ago_hours(120), "hers@one.test", Some("first@good.test"), &plain("Yes, gladly.")),
        ago_hours(120),
        &["\\Seen"],
    );
    let html = format!(
        "Content-Type: text/html; charset=UTF-8\r\n\r\n<html><body><p>See you there. Write to {VALUE} if late.</p>\
         <p><a href=\"{}\">{}</a> and <a href=\"{}\">{}</a></p></body></html>\r\n",
        LINK_ONE.1,
        LINK_ONE.0,
        LINK_TWO.1.replace('&', "&amp;"),
        LINK_TWO.0
    );
    one.deliver(
        USER_ONE,
        "INBOX",
        &mail(&v1, "Alice New <alice@good.test>", USER_ONE, S_LATEST, ago_hours(200), "latest@good.test", Some("hers@one.test"), &html),
        ago_hours(24),
    );
    // Bob: a value in the subject and in an attachment's name.
    let text = "x".repeat(ATTACHMENT_SIZE);
    let multipart = format!(
        "Content-Type: multipart/mixed; boundary=\"b1\"\r\n\r\n--b1\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nThe invoice is attached.\r\n\
         --b1\r\nContent-Type: text/plain; name=\"{VALUE} {ATTACHMENT_NAMED}\"\r\nContent-Disposition: attachment; filename=\"{VALUE} {ATTACHMENT_NAMED}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n\
         --b1\r\nContent-Type: application/pdf; name=\"{ATTACHMENT_PDF}\"\r\nContent-Disposition: attachment; filename=\"{ATTACHMENT_PDF}\"\r\nContent-Transfer-Encoding: base64\r\n\r\nJVBERi0xLjQK\r\n--b1--\r\n",
        base64(text.as_bytes())
    );
    one.deliver(
        USER_ONE,
        "INBOX",
        &mail(&v1, "Bob <bob@good.test>", USER_ONE, &format!("{S_INVOICE_PREFIX} {VALUE}"), ago_hours(72), "invoice@good.test", None, &multipart),
        ago_hours(72),
    );
    one.deliver_with_flags(
        USER_ONE,
        "Sent",
        &mail(&[], USER_ONE, "Bob <bob@good.test>", S_YOUR_INVOICE, ago_hours(48), "yours@one.test", None, &plain("Thanks, paid.")),
        ago_hours(48),
        &["\\Seen"],
    );
    // Mallory: a direction override in her name and in the subject.
    one.deliver(
        USER_ONE,
        "INBOX",
        &mail(
            &v1,
            &format!("{} <mallory@good.test>", encoded_word("Mallory\u{202E}evil")),
            USER_ONE,
            &encoded_word("left\u{202E}right"),
            ago_hours(96),
            "mallory@good.test",
            None,
            &plain("Nothing to see."),
        ),
        ago_hours(96),
    );
    // A stranger her provider did not verify.
    for (subject, h, id) in [(S_PRIZE_ONE, 30, "prize1@nowhere.test"), (S_PRIZE_TWO, 60, "prize2@nowhere.test")] {
        one.deliver(USER_ONE, "INBOX", &mail(&[], "Stranger <stranger@nowhere.test>", USER_ONE, subject, ago_hours(h), id, None, &plain("You won.")), ago_hours(h));
    }
    two.map(|two| {
        two.deliver(
            USER_TWO,
            "INBOX",
            &mail(&[verified_by(PROVIDER_TWO, "good.test")], "Carol <carol@good.test>", USER_TWO, S_CAROL, ago_hours(50), "carol@good.test", None, &plain("Hello!")),
            ago_hours(50),
        )
    })
}

// ======================================================================= the gate, the servers

/// A resolver that answers the test's names on loopback and writes down every name it is asked.
#[derive(Clone, Default)]
struct Asked(Arc<Mutex<Vec<String>>>);

impl Asked {
    fn names(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
    fn count(&self, host: &str) -> usize {
        self.names().iter().filter(|n| n.eq_ignore_ascii_case(host)).count()
    }
}

struct Names {
    on_loopback: HashMap<String, Vec<IpAddr>>,
    asked: Asked,
}

#[async_trait::async_trait]
impl Resolver for Names {
    async fn resolve(&self, host: &str) -> std::io::Result<Vec<IpAddr>> {
        self.asked.0.lock().unwrap().push(host.to_string());
        self.on_loopback
            .get(&host.to_ascii_lowercase())
            .cloned()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, format!("no test address for {host}")))
    }
}

struct Fixture {
    app: App,
    one: ImapServer,
    two: Option<ImapServer>,
    asked: Asked,
    /// Carol's message's UID on the second server.
    carol_uid: Option<u32>,
}

fn done(mut f: Fixture) {
    shut_runtime(&mut f.app);
    std::mem::forget(f);
}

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

fn mail_key(app: &App) -> [u8; 32] {
    app.account_key.as_ref().expect("an account key").derive_mail_store_key()
}

fn area() -> std::path::PathBuf {
    crate::comms::mail_area(PersonaKind::Primary).expect("the persona's mail area")
}

/// Her account on `host:port`, written as the form writes it: its entry in the accounts'
/// configuration naming `provider`, her password on this device (unless `password` is false: this
/// device no longer finds it), and her consent.
fn write_account(app: &App, host: &str, port: u16, user: &str, provider: Option<&str>, password: bool) {
    let key = mail_key(app);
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
    MailAccounts::open(&area(), PersonaKind::Primary, key)
        .expect("setup: the accounts' configuration opens")
        .add(MailAccount { config, provider_identifier: provider.map(str::to_string), password: PasswordChoice::PerDevice })
        .expect("setup: the account is added");
    if password {
        let creds = MailCredentials::open(&area(), PersonaKind::Primary, key, db).expect("setup: the passwords open");
        app.rt.block_on(creds.keep(&id, PASSWORD, PasswordChoice::PerDevice)).expect("setup: her password is kept");
    }
    let consent_key = app.account_key.as_ref().unwrap().derive_mail_consent_key();
    ConsentStore::open(&area(), PersonaKind::Primary, consent_key)
        .expect("setup: the consents open")
        .add_account(Server { host: host.to_string(), port })
        .expect("setup: her consent is kept");
}

/// The gate the host builds: the test authority trusted (normal validation and the pin) for the
/// test's servers, loopback let through, the names answered by `names`.
fn gate_config(ca_der: Vec<u8>, hosts: &[&str], asked: Asked) -> GateConfig {
    let mut on_loopback = HashMap::new();
    for h in hosts {
        on_loopback.insert(h.to_string(), vec![LOOPBACK]);
    }
    let names = Arc::new(Names { on_loopback, asked });
    GateConfig {
        normal_roots: Roots::Only(vec![ca_der.clone()]),
        pinned: vec![PinnedProvider { hosts: hosts.iter().map(|h| h.to_string()).collect(), roots: vec![ca_der] }],
        resolver: names,
        timeouts: Timeouts { resolve: Duration::from_secs(5), connect: Duration::from_secs(10), read: Duration::from_secs(20) },
        allow_loopback_for_tests: true,
        ..GateConfig::builtin()
    }
}

/// A shell unlocked as the primary persona on an encrypted in-memory store (as the L4c tests
/// unlock), no window open.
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

/// How many `LOGOUT`s a server received: one per finished connection of the engine.
fn logouts(server: &ImapServer) -> usize {
    server.commands().iter().filter(|c| c.name == "LOGOUT").count()
}

/// Waits until a fetch that started after `before` (each server's `LOGOUT` count) has ended on
/// every server, then lets the shell take what it brought.
///
/// A server counts the `LOGOUT` when it receives it, before the engine has its answer and before
/// the host says the account's fetch is done; so an open inbox is also waited for until it has
/// been filled again once per account fetched (its generation), within the same bound. Ten frames
/// alone were a race, lost on a slower machine.
fn fetched(f: &mut Fixture, before: (usize, usize)) {
    let start = open_inbox_generation(&f.app);
    let accounts = if f.two.is_some() { 2 } else { 1 };
    let (one, two) = (&f.one, &f.two);
    let ok = until(&mut f.app, 60, |app| {
        logouts(one) > before.0
            && two.as_ref().map_or(true, |t| logouts(t) > before.1)
            && start.map_or(true, |g| open_inbox_generation(app).map_or(true, |now| now >= g + accounts))
    });
    assert!(ok, "setup: the fetch reached every account and ended, and the open inbox took it (names asked: {:?})", f.asked.names());
    frames(&mut f.app, 10);
}

/// The generation of the mail an open inbox shows, when an inbox is open and no dialog of its
/// own holds it (a dialog keeps the inbox from being filled again, CM27).
fn open_inbox_generation(app: &App) -> Option<u64> {
    app.windows.iter().rev().find_map(|w| match &w.content {
        super::WindowContent::Inbox(ib) => ib.mail.as_ref().filter(|m| !m.dialog_open()).map(|m| m.generation),
        _ => None,
    })
}

fn logouts_now(f: &Fixture) -> (usize, usize) {
    (logouts(&f.one), f.two.as_ref().map_or(0, logouts))
}

/// Frames until no server has received a `LOGOUT` for two seconds (at most a minute): a fetch the
/// host may have started by itself (at the unlock) has ended before the test fetches.
fn quiet(f: &mut Fixture) {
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

/// Her mail fetched into the persona's store: two accounts (or one), each on its own recording
/// server, mail switched on, the host installed, one fetch done.
fn with_mail(tag: &str, two_accounts: bool) -> Fixture {
    let mut app = unlocked(tag);
    let ca = Ca::root("C-COMMS L4d Test Root", "C-COMMS L4d Test Authority");
    let one = app.rt.block_on(ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)));
    one.add_user(USER_ONE, PASSWORD);
    let two = two_accounts.then(|| {
        let two = app.rt.block_on(ImapServer::start(HOST_TWO, ca.leaf_chain(HOST_TWO)));
        two.add_user(USER_TWO, PASSWORD);
        two
    });
    let carol_uid = deliver_her_mail(&one, two.as_ref());
    write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE), true);
    if let Some(two) = &two {
        write_account(&app, HOST_TWO, two.port(), USER_TWO, Some(PROVIDER_TWO), true);
    }
    let asked = Asked::default();
    let (der, a) = (ca.der(), asked.clone());
    app.mail_gate_config = Arc::new(move || gate_config(der.clone(), &[HOST_ONE, HOST_TWO], a.clone()));
    app.mail_switch = true;
    app.install_mail_host();
    assert!(app.mail_host_installed(), "setup: mail is on, the persona's mail host is installed");
    let mut f = Fixture { app, one, two, asked, carol_uid };
    quiet(&mut f);
    let before = logouts_now(&f);
    f.app.fetch_mail();
    fetched(&mut f, before);
    quiet(&mut f);
    f.app.notice = None;
    f
}

/// The crate's order of her contacts, as the inbox must draw it (CM18, D16), by address.
fn crate_order(app: &App) -> Vec<String> {
    let store = MailStore::open(&area(), PersonaKind::Primary, mail_key(app)).expect("the store opens again, read back");
    let additions = app.rt.block_on(MailAdditions::new(app.db.clone().unwrap()).read()).expect("her additions read");
    store.inbox(&additions, Utc::now()).entries.into_iter().map(|e| e.address).collect()
}

// ======================================================================= the tree, as read

struct T {
    up: TreeUpdate,
}

impl T {
    fn of(app: &mut App) -> T {
        frames(app, 1);
        T { up: app.build_a11y_tree() }
    }
    fn node(&self, id: NodeId) -> Option<&accesskit::Node> {
        self.up.nodes.iter().find(|(i, _)| *i == id).map(|(_, n)| n)
    }
    fn spoken(&self, id: NodeId) -> String {
        crate::a11y_spoken::spoken_name(&self.up.nodes, id)
    }
    fn root(&self) -> NodeId {
        self.up.tree.as_ref().map(|t| t.root).unwrap_or(NodeId(0))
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
    /// Every string of the tree, in tree order.
    fn strings(&self) -> Vec<String> {
        self.strings_of(self.root())
    }
    fn says(&self, text: &str) -> bool {
        self.strings().iter().any(|s| s.contains(text))
    }
    fn items(&self) -> Vec<NodeId> {
        self.reachable().into_iter().filter(|id| self.role(*id) == AkRole::ListItem).collect()
    }
    fn item_names(&self) -> Vec<String> {
        self.items().into_iter().map(|id| self.spoken(id)).collect()
    }
    fn item_starting(&self, prefix: &str) -> Option<NodeId> {
        self.items().into_iter().find(|id| self.spoken(*id).starts_with(prefix))
    }
    fn item_holding(&self, part: &str) -> Option<NodeId> {
        self.items().into_iter().find(|id| self.spoken(*id).contains(part))
    }
    fn button(&self, name: &str) -> Option<NodeId> {
        self.reachable().into_iter().find(|id| is_button(self.role(*id)) && self.spoken(*id) == name)
    }
    fn links(&self) -> Vec<(NodeId, String)> {
        self.reachable().into_iter().filter(|id| self.role(*id) == AkRole::Link).map(|id| (id, self.spoken(id))).collect()
    }
    fn index_of(&self, id: NodeId) -> usize {
        self.reachable().iter().position(|i| *i == id).unwrap_or(usize::MAX)
    }
    fn first_holding(&self, text: &str) -> Option<NodeId> {
        self.reachable().into_iter().find(|id| {
            let n = self.node(*id).unwrap();
            self.spoken(*id).contains(text) || n.value().is_some_and(|v| v.contains(text))
        })
    }
    fn dump(&self) -> String {
        self.reachable()
            .iter()
            .map(|id| {
                let n = self.node(*id).unwrap();
                format!("{id:?} {:?} {:?} value={:?} live={:?}", n.role(), self.spoken(*id), n.value(), n.live())
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// The parts of a name, split on « , ».
fn parts(name: &str) -> Vec<String> {
    name.split(", ").map(str::to_string).collect()
}

// ======================================================================= pressing, as she does

fn act(app: &mut App, id: NodeId, action: Action) {
    app.a11y_action(ActionRequest { action, target_tree: TreeId::ROOT, target_node: id, data: None });
    frames(app, 3);
}

fn press(app: &mut App, k: NamedKey) {
    app.key_pressed(&Key::Named(k), None, ModifiersState::empty());
    frames(app, 2);
}

fn type_char(app: &mut App, c: &str) {
    app.key_pressed(&Key::Character(c.into()), Some(c), ModifiersState::empty());
    frames(app, 2);
}

fn inbox_open(app: &App) -> bool {
    app.windows.iter().any(|w| matches!(w.content, super::WindowContent::Inbox(_)))
}

fn open_inbox(app: &mut App) -> T {
    type_char(app, "i");
    assert!(inbox_open(app), "`i` opens the inbox");
    let t = T::of(app);
    assert!(!t.items().is_empty(), "setup: the inbox lists her mail:\n{}", t.dump());
    t
}

fn click(app: &mut App, id: NodeId) {
    act(app, id, Action::Click);
}

/// Opens the list item `pred` finds, by a click (SQ5: a key does what a click does).
fn open_item(app: &mut App, what: &str, prefix: &str) -> T {
    let t = T::of(app);
    let id = t.item_starting(prefix).unwrap_or_else(|| panic!("{what}: a list item named « {prefix}… »:\n{}", t.dump()));
    click(app, id);
    T::of(app)
}

fn back(app: &mut App) -> T {
    press(app, NamedKey::Backspace);
    T::of(app)
}

// ======================================================================= hearing, by the adapter's rule

/// The adapter's name for a node (`accesskit_windows` 0.32.1 `node.rs` l. 398-406).
fn adapter_name(n: &CNode) -> Option<String> {
    if n.label_comes_from_value() {
        n.value()
    } else {
        n.label()
    }
}

#[derive(Default)]
struct Events {
    said: Vec<String>,
}

impl TreeChangeHandler for Events {
    fn node_added(&mut self, node: &CNode) {
        if common_filter(node) != FilterResult::Include {
            return;
        }
        if let Some(name) = adapter_name(node) {
            if node.live() != Live::Off {
                self.said.push(name);
            }
        }
    }
    fn node_updated(&mut self, old: &CNode, new: &CNode) {
        let old_was_filtered_out = common_filter(old) != FilterResult::Include;
        if common_filter(new) != FilterResult::Include {
            return;
        }
        let new_name = adapter_name(new);
        if let Some(name) = new_name.clone() {
            if new.live() != Live::Off && (new.live() != old.live() || old_was_filtered_out || new_name != adapter_name(old)) {
                self.said.push(name);
            }
        }
    }
    fn focus_moved(&mut self, _old: Option<&CNode>, _new: Option<&CNode>) {}
    fn node_removed(&mut self, _node: &CNode) {}
}

struct Ear {
    tree: Tree,
    said: Vec<String>,
}

impl Ear {
    fn on(app: &mut App) -> Ear {
        app.build_scene(W, H);
        Ear { tree: Tree::new(app.build_a11y_tree(), true), said: Vec::new() }
    }
    fn frame(&mut self, app: &mut App) {
        app.build_scene(W, H);
        let up = app.build_a11y_tree();
        let mut ev = Events::default();
        self.tree.update_and_process_changes(up, &mut ev);
        self.said.extend(ev.said);
    }
    fn heard(&self, text: &str) -> Vec<String> {
        self.said.iter().filter(|s| s.contains(text)).cloned().collect()
    }
}

/// `text` holds `n` as a word.
fn holds_number(text: &str, n: usize) -> bool {
    text.split(|c: char| !c.is_ascii_digit()).any(|w| w == n.to_string())
}

/// No control character (but a line break or a tab) and no direction override in any string of
/// the tree; `left` and `right` are, with something between them, in one string.
fn marked(t: &T, left: &str, right: &str, what: &str) {
    for s in t.strings() {
        for c in s.chars() {
            let control = c.is_control() && c != '\n' && c != '\t';
            let direction = matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}');
            assert!(!control && !direction, "CM19b: U+{:04X} in {what} is shown as a mark, never as itself: {s:?}", c as u32);
        }
    }
    let found = t.strings().into_iter().find(|s| {
        let (Some(l), Some(r)) = (s.find(left), s.find(right)) else { return false };
        l + left.len() < r
    });
    assert!(found.is_some(), "CM19b: {what}: « {left} », a mark, then « {right} », in one string:\n{}", t.dump());
}

// ======================================================================= the scenarios

mod scenarios {
    use super::*;

    /// CM27, the list: her contacts in the crate's order (CM18), each named « {name}, {address}, {n}
    /// unread » as its latest message claims it, then « Not recognized, {n} messages » last; the
    /// window named « Inbox »; « Fetch mail » a button at its top.
    pub(super) fn cm27_the_list_in_cm18s_order_then_not_recognized_last() {
        let mut f = with_mail("l4d-list", true);
        let t = open_inbox(&mut f.app);
        assert!(t.reachable().iter().any(|id| t.spoken(*id) == INBOX), "the window is named « {INBOX} »:\n{}", t.dump());
        let fetch = t.button(FETCH_MAIL).unwrap_or_else(|| panic!("« {FETCH_MAIL} » is a button named as drawn:\n{}", t.dump()));
        let first_item = t.items()[0];
        assert!(t.index_of(fetch) < t.index_of(first_item), "« {FETCH_MAIL} » is at the top of the inbox, before its list:\n{}", t.dump());

        let names = t.item_names();
        let order = crate_order(&f.app);
        assert_eq!(order.len(), 4, "precondition: the crate's inbox holds Alice, Bob, Carol and Mallory: {order:?}");
        assert_eq!(names.len(), order.len() + 1, "CM27: one entry per contact, then « {NOT_RECOGNIZED} »: {names:#?}");
        for (i, address) in order.iter().enumerate() {
            let p = parts(&names[i]);
            assert!(p.len() >= 2 && &p[1] == address, "CM27: entry {i} is {address}, in CM18's order computed in the crate, its address beside its name: {names:#?}");
        }
        assert_eq!(names.last().unwrap(), &not_recognized_entry(2), "CM27, CM24: « {NOT_RECOGNIZED} » is last, with how many messages it holds");

        let alice = names.iter().find(|n| n.contains(ALICE)).unwrap();
        assert_eq!(alice, &format!("Alice New, {ALICE}, {}", unread_part(1)), "CM27: the name its latest message claims, its address, how many are not read");
        let bob = names.iter().find(|n| n.contains(BOB)).unwrap();
        assert_eq!(bob, &format!("Bob, {BOB}, {}", unread_part(1)), "CM27: Bob's entry, named as drawn");
        let carol = names.iter().find(|n| n.contains(CAROL)).unwrap();
        assert_eq!(carol, &format!("Carol, {CAROL}, {}", unread_part(1)), "CM27: a contact of the second account is in the same list");
        assert!(!names.iter().any(|n| n.contains(STRANGER)), "CM24: a sender not verified is never a contact's entry: {names:#?}");
        // CM19b: the name's direction override is a mark.
        marked(&t, "Mallory", "evil", "a sender's name in the list");
        done(f);
    }

    /// CM27: « Not recognized » is shown only when it holds mail.
    pub(super) fn cm27_not_recognized_only_with_mail() {
        let mut app = unlocked("l4d-no-stranger");
        let ca = Ca::root("C-COMMS L4d Test Root", "C-COMMS L4d Test Authority");
        let one = app.rt.block_on(ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)));
        one.add_user(USER_ONE, PASSWORD);
        one.deliver(
            USER_ONE,
            "INBOX",
            &mail(&[verified_by(PROVIDER_ONE, "good.test")], "Alice <alice@good.test>", USER_ONE, S_FIRST, ago_hours(5), "only@good.test", None, &plain("Hi.")),
            ago_hours(5),
        );
        write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE), true);
        let asked = Asked::default();
        let (der, a) = (ca.der(), asked.clone());
        app.mail_gate_config = Arc::new(move || gate_config(der.clone(), &[HOST_ONE], a.clone()));
        app.mail_switch = true;
        app.install_mail_host();
        let mut f = Fixture { app, one, two: None, asked, carol_uid: None };
        quiet(&mut f);
        let before = logouts_now(&f);
        f.app.fetch_mail();
        fetched(&mut f, before);
        quiet(&mut f);
        let t = open_inbox(&mut f.app);
        let names = t.item_names();
        assert_eq!(names, vec![format!("Alice, {ALICE}, {}", unread_part(1))], "CM27: « {NOT_RECOGNIZED} » is not shown while it holds no mail");
        done(f);
    }

    /// CM27: a contact's messages newest first by the date the server received them, never by their
    /// `Date`; « You » for hers; « unread » when it is; the account when she has two.
    pub(super) fn cm27_a_contacts_messages_newest_first_by_the_servers_date() {
        let mut f = with_mail("l4d-messages", true);
        open_inbox(&mut f.app);
        let t = open_item(&mut f.app, "Alice's entry", "Alice New");
        let names = t.item_names();
        assert_eq!(names.len(), 3, "CM27: Alice's three messages, hers among them: {names:#?}");
        let subjects: Vec<String> = names.iter().map(|n| parts(n).get(1).cloned().unwrap_or_default()).collect();
        assert_eq!(
            subjects,
            vec![S_LATEST.to_string(), S_HERS.to_string(), S_FIRST.to_string()],
            "CM27, CM25: newest first by the date the server received them, not by the `Date` a sender writes: {names:#?}"
        );
        let p: Vec<Vec<String>> = names.iter().map(|n| parts(n)).collect();
        assert_eq!(p[1][0], YOU, "CM27: « {YOU} » for her own message: {names:#?}");
        assert!(p[0][0] != YOU && !p[0][0].is_empty() && p[2][0] != YOU, "CM27: who sent each received message: {names:#?}");
        for (i, q) in p.iter().enumerate() {
            assert!(q.len() >= 3 && !q[2].is_empty(), "CM27: each line has its date: {:?}", names[i]);
        }
        assert_eq!(p[0].last().unwrap(), UNREAD, "CM27: the message not read says « {UNREAD} » last: {names:#?}");
        assert!(!p[1].contains(&UNREAD.to_string()) && !p[2].contains(&UNREAD.to_string()), "CM27, CM2: a message the server marks read is not « {UNREAD} »: {names:#?}");
        let items = t.items();
        for id in &items {
            assert!(
                t.strings_of(*id).iter().any(|s| s.contains(USER_ONE)),
                "CM27, CM16: with two accounts, each line has its account: {:?}",
                t.strings_of(*id)
            );
        }
        // The second account's message.
        back(&mut f.app);
        let t = open_item(&mut f.app, "Carol's entry", "Carol");
        let id = t.items()[0];
        assert!(t.strings_of(id).iter().any(|s| s.contains(USER_TWO)), "CM27: Carol's message names its account: {:?}", t.strings_of(id));
        done(f);
    }

    /// CM27, CM24: « Not recognized » lists its messages the same way, each with its address and
    /// « Sender not verified by {provider} ».
    pub(super) fn cm27_not_recognized_lists_its_messages_with_address_and_provenance() {
        let mut f = with_mail("l4d-not-recognized", true);
        open_inbox(&mut f.app);
        let t = open_item(&mut f.app, "« Not recognized »", NOT_RECOGNIZED);
        let names = t.item_names();
        assert_eq!(names.len(), 2, "the stranger's two messages: {names:#?}");
        assert!(
            names[0].contains(S_PRIZE_ONE) && names[1].contains(S_PRIZE_TWO),
            "CM27: newest first by the server's date: {names:#?}"
        );
        for id in t.items() {
            let s = t.strings_of(id);
            assert!(s.iter().any(|x| x.contains(STRANGER)), "CM27: each line has its address: {s:?}");
            assert!(s.iter().any(|x| x.contains(&not_verified_by(PROVIDER_ONE))), "CM27, CM24: each line says « {} »: {s:?}", not_verified_by(PROVIDER_ONE));
        }
        let first = t.items()[0];
        click(&mut f.app, first);
        let t = T::of(&mut f.app);
        assert!(t.says(STRANGER), "an opened message not verified shows its address:\n{}", t.dump());
        assert!(t.says(&not_verified_by(PROVIDER_ONE)), "an opened message not verified has the provenance line:\n{}", t.dump());
        done(f);
    }

    /// CM27: a message, opened: who it claims to be from with the address, whom it was sent to, the
    /// date, the account, the subject, the body as text with each token by its label (CM10), and the
    /// other messages of its conversation under it, newest first (CM16). The body is a label spoken by
    /// its value.
    pub(super) fn cm27_a_message_opened_and_its_conversation_under_it() {
        let mut f = with_mail("l4d-opened", true);
        open_inbox(&mut f.app);
        let t = open_item(&mut f.app, "Alice's entry", "Alice New");
        let first = t.item_holding(S_FIRST).unwrap_or_else(|| panic!("the first message's line:\n{}", t.dump()));
        click(&mut f.app, first);
        let t = T::of(&mut f.app);
        for (what, text) in [("who it claims to be from", "Alice Old"), ("its address", ALICE), ("whom it was sent to, and its account", USER_ONE), ("its subject", S_FIRST)] {
            assert!(t.says(text), "CM27: the opened message shows {what} ({text:?}):\n{}", t.dump());
        }
        let body = t
            .first_holding("Shall we have lunch on Friday?")
            .unwrap_or_else(|| panic!("CM27, CM8: the body as text is in the tree:\n{}", t.dump()));
        assert_eq!(t.role(body), AkRole::Label, "CM27: the body is a label spoken by its value:\n{}", t.dump());
        assert!(t.spoken(body).contains("Shall we have lunch on Friday?"), "the body's label is spoken by its text");
        let latest = t.first_holding(S_LATEST).unwrap_or_else(|| panic!("CM27, CM16: the conversation's latest message is under it:\n{}", t.dump()));
        let hers = t.first_holding(S_HERS).unwrap_or_else(|| panic!("CM27, CM16: her answer is under it, in its conversation:\n{}", t.dump()));
        assert!(t.index_of(body) < t.index_of(latest), "CM27: the conversation is under the message");
        assert!(t.index_of(latest) < t.index_of(hers), "CM27, CM16: the other messages of its conversation, newest first:\n{}", t.dump());

        // The latest: its body tokenised, shown by labels.
        back(&mut f.app);
        let t = T::of(&mut f.app);
        let latest = t.item_holding(S_LATEST).unwrap();
        click(&mut f.app, latest);
        let t = T::of(&mut f.app);
        assert!(t.says("See you there"), "the latest message's body, from HTML turned into text:\n{}", t.dump());
        assert!(t.says(EMAIL_LABEL), "CM10: a token is shown by its label:\n{}", t.dump());
        assert!(!t.says(VALUE), "CM10: a value found is never shown as itself:\n{}", t.dump());
        assert!(!t.says("[pii:"), "CM10: never the raw token:\n{}", t.dump());
        done(f);
    }

    /// CM27, CM19b, CM8: a subject and an attachment's name scanned for personal data (shown by
    /// labels), the attachments by name, type and decoded size; a direction override in a subject a
    /// mark.
    pub(super) fn cm27_subject_and_attachments_scanned_and_listed_and_marks() {
        let mut f = with_mail("l4d-subject", true);
        open_inbox(&mut f.app);
        let t = open_item(&mut f.app, "Bob's entry", "Bob");
        let invoice = t.item_holding(S_INVOICE_PREFIX).unwrap_or_else(|| panic!("Bob's invoice:\n{}", t.dump()));
        let line = t.spoken(invoice);
        assert_eq!(parts(&line)[1], format!("{S_INVOICE_PREFIX} {EMAIL_LABEL}"), "CM19b: the subject scanned as the body is, its value by its label");
        assert!(!t.says(VALUE), "CM19b: a value in a subject is never shown as itself:\n{}", t.dump());
        click(&mut f.app, invoice);
        let t = T::of(&mut f.app);
        assert!(!t.says(VALUE), "CM19b: a value in a subject or an attachment's name is never shown:\n{}", t.dump());
        let named = t
            .strings()
            .into_iter()
            .find(|s| s.contains(ATTACHMENT_NAMED))
            .unwrap_or_else(|| panic!("CM27: the first attachment by its name:\n{}", t.dump()));
        assert!(named.contains(EMAIL_LABEL), "CM19b: the attachment's name scanned, its value by its label: {named:?}");
        assert!(named.chars().any(|c| c.is_ascii_digit()), "CM27: the attachment's decoded size beside its name: {named:?}");
        assert!(t.says("text/plain"), "CM27: the attachment's type:\n{}", t.dump());
        assert!(t.says(ATTACHMENT_PDF) && t.says("application/pdf"), "CM27: each attachment, by name and type:\n{}", t.dump());

        back(&mut f.app);
        back(&mut f.app);
        let t = open_item(&mut f.app, "Mallory's entry", "Mallory");
        marked(&t, "left", "right", "a subject on a message's line");
        let id = t.items()[0];
        click(&mut f.app, id);
        let t = T::of(&mut f.app);
        marked(&t, "left", "right", "an opened message's subject");
        marked(&t, "Mallory", "evil", "an opened message's sender");
        done(f);
    }

    /// CM27, CM2: « unread » until the server marks it `\Seen` or she opens it here, which marks it
    /// on this device only, with no flag sent (CM1).
    pub(super) fn cm27_unread_cleared_by_opening_on_this_device_only() {
        let mut f = with_mail("l4d-unread", true);
        let flags_before = f.one.flags_snapshot();
        open_inbox(&mut f.app);
        let t = open_item(&mut f.app, "Alice's entry", "Alice New");
        let latest = t.item_holding(S_LATEST).unwrap();
        assert_eq!(parts(&t.spoken(latest)).last().unwrap(), UNREAD, "precondition: unread");
        click(&mut f.app, latest);
        let t = back(&mut f.app);
        let line = t.spoken(t.item_holding(S_LATEST).unwrap_or_else(|| panic!("back to Alice's messages:\n{}", t.dump())));
        assert!(!parts(&line).contains(&UNREAD.to_string()), "CM27, CM2: opening it here marks it read on this device: {line:?}");
        let t = back(&mut f.app);
        let alice = t.item_holding(ALICE).map(|id| t.spoken(id)).unwrap_or_else(|| panic!("back to the list:\n{}", t.dump()));
        assert_eq!(alice, format!("Alice New, {ALICE}"), "CM27: the entry's count of messages not read goes down, its part left out at none");

        assert!(!f.one.commands().iter().any(|c| c.name.contains("STORE")), "CM1: no flag is sent to the server");
        assert!(f.one.flag_changes().is_empty(), "CM1, CM2: the server recorded a flag change: {:?}", f.one.flag_changes());
        assert_eq!(f.one.flags_snapshot(), flags_before, "CM2: the message is still unread on the server");

        // A later fetch reads the server's flags again: still read here.
        let before = logouts_now(&f);
        f.app.fetch_mail();
        fetched(&mut f, before);
        let t = T::of(&mut f.app);
        let alice = t.item_holding(ALICE).map(|id| t.spoken(id)).unwrap_or_else(|| panic!("the list after a fetch:\n{}", t.dump()));
        assert_eq!(alice, format!("Alice New, {ALICE}"), "CM2: what she read here stays read here after a fetch");

        // And the server's `\Seen`, set by another client of hers, is read.
        f.two.as_ref().unwrap().set_flags_elsewhere(USER_TWO, "INBOX", f.carol_uid.unwrap(), &["\\Seen"]);
        let before = logouts_now(&f);
        f.app.fetch_mail();
        fetched(&mut f, before);
        let t = T::of(&mut f.app);
        let carol = t.item_holding(CAROL).map(|id| t.spoken(id)).unwrap();
        assert_eq!(carol, format!("Carol, {CAROL}"), "CM27, CM2: a message the server marks `\\Seen` is read");
        done(f);
    }

    /// CM27, CM13: a link is a link named « {text} — {address} »; nothing is visited before the
    /// gesture; Tab moves through the links in order; Enter on one, or a click, opens its address in
    /// Sovereign's browser.
    pub(super) fn cm27_a_link_names_its_address_and_opens_only_by_her_gesture() {
        let mut f = with_mail("l4d-links", true);
        open_inbox(&mut f.app);
        let t = open_item(&mut f.app, "Alice's entry", "Alice New");
        let latest = t.item_holding(S_LATEST).unwrap();
        click(&mut f.app, latest);
        frames(&mut f.app, 20);
        let t = T::of(&mut f.app);
        let links = t.links();
        let want = [link_name(LINK_ONE.0, LINK_ONE.1), link_name(LINK_TWO.0, LINK_TWO.1)];
        assert_eq!(links.iter().map(|l| l.1.clone()).collect::<Vec<_>>(), want.to_vec(), "CM27, CM13: each link is a link named with its address, in order:\n{}", t.dump());

        assert!(f.app.browser_requests().is_empty(), "CM13: nothing is handed to the browser before her gesture: {:?}", f.app.browser_requests());
        assert!(
            !f.app.windows.iter().any(|w| matches!(w.content, super::super::WindowContent::Browser(_))),
            "CM13: no browser is opened before her gesture"
        );
        for host in ["menu.example", "map.example"] {
            assert_eq!(f.asked.count(host), 0, "CM13: nothing asked for {host} before her gesture");
        }

        // Tab moves through the links in order.
        let mut seen = Vec::new();
        for _ in 0..30 {
            let t = T::of(&mut f.app);
            if let Some((_, name)) = t.links().into_iter().find(|(id, _)| *id == t.up.focus) {
                if !seen.contains(&name) {
                    seen.push(name);
                }
                if seen.len() == 2 {
                    break;
                }
            }
            press(&mut f.app, NamedKey::Tab);
        }
        assert_eq!(seen, want.to_vec(), "CM27: Tab moves through the opened message's links in order");
        assert!(f.app.browser_requests().is_empty(), "CM13: moving to a link opens nothing");

        // Enter on the first.
        let t = T::of(&mut f.app);
        let first = t.links()[0].0;
        act(&mut f.app, first, Action::Focus);
        press(&mut f.app, NamedKey::Enter);
        frames(&mut f.app, 5);
        assert_eq!(f.app.browser_requests(), vec![LINK_ONE.1.to_string()], "CM27: Enter on a link opens that address in Sovereign's browser");
        // A click on the second.
        let mut f2 = with_mail("l4d-links-click", true);
        open_inbox(&mut f2.app);
        let t = open_item(&mut f2.app, "Alice's entry", "Alice New");
        let latest = t.item_holding(S_LATEST).unwrap();
        click(&mut f2.app, latest);
        let t = T::of(&mut f2.app);
        let second = t.links()[1].0;
        click(&mut f2.app, second);
        frames(&mut f2.app, 5);
        assert_eq!(f2.app.browser_requests(), vec![LINK_TWO.1.to_string()], "CM27: a click on a link opens that address in Sovereign's browser");
        for host in ["menu.example", "map.example"] {
            assert_eq!(f.asked.count(host) + f2.asked.count(host), 0, "CM13: the mail's gate is never asked for a link's host");
        }
        done(f2);
        done(f);
    }

    /// CM27's keys: Up and Down move in a list, Enter opens, Backspace or « Back » goes back one
    /// level, Tab moves between the list and the buttons, Escape closes the inbox; a line says them.
    pub(super) fn cm27_the_keys() {
        let mut f = with_mail("l4d-keys", true);
        let t = open_inbox(&mut f.app);
        let line = t.strings().into_iter().find(|s| ["Up", "Down", "Enter", "Backspace", "Esc", "Tab"].iter().all(|k| s.contains(k)));
        assert!(line.is_some(), "CM27, SQ4: a line of the window says its keys:\n{}", t.dump());

        let items = t.items();
        act(&mut f.app, items[0], Action::Focus);
        assert_eq!(T::of(&mut f.app).up.focus, items[0], "setup: a screen reader's Focus puts the focus on the first entry");
        press(&mut f.app, NamedKey::ArrowDown);
        let t = T::of(&mut f.app);
        assert_eq!(t.spoken(t.up.focus), t.spoken(items[1]), "CM27: Down moves to the next entry:\n{}", t.dump());
        press(&mut f.app, NamedKey::ArrowUp);
        let t = T::of(&mut f.app);
        assert_eq!(t.spoken(t.up.focus), t.spoken(items[0]), "CM27: Up moves back:\n{}", t.dump());

        // Tab moves from the list to a button.
        press(&mut f.app, NamedKey::Tab);
        let t = T::of(&mut f.app);
        assert!(is_button(t.role(t.up.focus)), "CM27: Tab moves from the list to the buttons:\n{}", t.dump());

        // Enter opens the entry; Backspace goes back; « Back » too.
        let t = T::of(&mut f.app);
        let alice = t.item_starting("Alice New").unwrap();
        act(&mut f.app, alice, Action::Focus);
        press(&mut f.app, NamedKey::Enter);
        let t = T::of(&mut f.app);
        assert!(t.item_holding(S_LATEST).is_some(), "CM27: Enter opens the entry, its messages listed:\n{}", t.dump());
        assert!(t.button(BACK).is_some(), "CM27: « {BACK} » is a button named as drawn in a contact's messages:\n{}", t.dump());
        let latest = t.item_holding(S_LATEST).unwrap();
        act(&mut f.app, latest, Action::Focus);
        press(&mut f.app, NamedKey::Enter);
        let t = T::of(&mut f.app);
        assert!(t.says("See you there"), "CM27: Enter opens the message:\n{}", t.dump());
        let t = back(&mut f.app);
        assert!(t.item_holding(S_LATEST).is_some(), "CM27: Backspace goes back one level, to the contact's messages:\n{}", t.dump());
        let b = t.button(BACK).unwrap();
        click(&mut f.app, b);
        let t = T::of(&mut f.app);
        assert!(t.item_starting("Alice New").is_some() && t.item_holding(S_LATEST).is_none(), "CM27: « {BACK} » goes back one level, to the list:\n{}", t.dump());

        press(&mut f.app, NamedKey::Escape);
        assert!(!inbox_open(&f.app), "CM27: Escape closes the inbox");
        done(f);
    }

    /// CM27, CM18: her additions arriving: « Favourite » and a nature in the entry's name (their
    /// place is not read).
    pub(super) fn cm27_favourite_and_nature_in_the_entrys_name() {
        let mut f = with_mail("l4d-favourite", true);
        let store = MailStore::open(&area(), PersonaKind::Primary, mail_key(&f.app)).expect("the store, read back");
        let additions = MailAdditions::new(f.app.db.clone().unwrap());
        f.app.rt.block_on(additions.set_favourite(&store.contact_identity(CAROL), true)).expect("setup: a favourite");
        f.app.rt.block_on(additions.set_nature(&store.contact_identity(ALICE), Nature::Person)).expect("setup: a nature");
        let t = open_inbox(&mut f.app);
        let names = t.item_names();
        let carol = names.iter().find(|n| n.contains(CAROL)).unwrap();
        assert_eq!(carol, &format!("Carol, {CAROL}, {}, {FAVOURITE}", unread_part(1)), "CM27: « {FAVOURITE} » when it is one, named as drawn");
        let alice = names.iter().find(|n| n.contains(ALICE)).unwrap();
        let p = parts(alice);
        assert_eq!(p[..3], [String::from("Alice New"), ALICE.to_string(), unread_part(1)], "{alice:?}");
        assert_eq!(p.len(), 4, "CM27: the nature, one part, last: {alice:?}");
        assert!(p[3].to_lowercase().contains("person"), "CM27: its nature when she set one: {alice:?}");
        assert!(!names.iter().filter(|n| !n.contains(CAROL)).any(|n| n.contains(FAVOURITE)), "« {FAVOURITE} » only on a favourite: {names:#?}");
        done(f);
    }

    /// CM27, CM19: « Fetch mail » fetches; the mail that arrives is said once, how many and for which
    /// account, no subject and no name; the notice takes no focus. With one account, a line names
    /// no account.
    pub(super) fn cm27_fetch_mail_and_the_notice_said_once_without_the_focus() {
        let mut f = with_mail("l4d-notice", false);
        let t = open_inbox(&mut f.app);
        let alice = t.item_starting("Alice New").unwrap();
        click(&mut f.app, alice);
        let t = T::of(&mut f.app);
        for id in t.items() {
            assert!(!t.strings_of(id).iter().any(|s| s.contains(USER_ONE)), "CM27: with one account, a line does not name it: {:?}", t.strings_of(id));
        }
        back(&mut f.app);
        frames_until(&mut f.app, 12, |_| false); // a notice of the first fetch has time to go

        let v1 = vec![verified_by(PROVIDER_ONE, "good.test")];
        for (from, subject) in [("Dora Newcomer <dora@good.test>", "Secret plans"), ("Evan Arrival <evan@good.test>", "Quarterly numbers")] {
            f.one.deliver(USER_ONE, "INBOX", &mail(&v1, from, USER_ONE, subject, ago_hours(0), &format!("{}@good.test", subject.replace(' ', "-")), None, &plain("New.")), ago_hours(0));
        }
        let t = T::of(&mut f.app);
        let fetch = t.button(FETCH_MAIL).unwrap();
        act(&mut f.app, fetch, Action::Focus);
        let focus_before = T::of(&mut f.app).up.focus;
        let mut ear = Ear::on(&mut f.app);
        let before = logouts_now(&f);
        let asked_before = f.asked.count(HOST_ONE);
        let t = T::of(&mut f.app);
        let fetch = t.button(FETCH_MAIL).unwrap();
        f.app.a11y_action(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: fetch, data: None });
        let end = Instant::now() + Duration::from_secs(60);
        while Instant::now() < end && !(logouts(&f.one) > before.0) {
            ear.frame(&mut f.app);
            std::thread::sleep(Duration::from_millis(15));
        }
        assert!(f.asked.count(HOST_ONE) > asked_before, "CM27: « {FETCH_MAIL} » fetches the account");
        for _ in 0..80 {
            ear.frame(&mut f.app);
            std::thread::sleep(Duration::from_millis(15));
        }
        let heard = ear.heard(USER_ONE);
        assert_eq!(heard.len(), 1, "CM19: the mail that arrived is said once, naming its account: {:#?}", ear.said);
        let notice = &heard[0];
        assert!(holds_number(notice, 2), "CM19: the notice says how many messages arrived: {notice:?}");
        for word in ["Secret plans", "Quarterly numbers", "Dora", "Evan", "dora@good.test", "evan@good.test"] {
            assert!(!notice.contains(word), "CM19: no subject and no name, which a sender writes: {notice:?}");
        }
        let t = T::of(&mut f.app);
        assert_eq!(t.up.focus, focus_before, "CM19: the notice never takes the focus:\n{}", t.dump());
        done(f);
    }

    /// CM27: « Fetch mail » fetches every account whose password is kept; an account that cannot be
    /// fetched says why once in the inbox as a status that takes no focus, and on its line in the
    /// form; an account whose password this device no longer finds asks nothing of its server.
    pub(super) fn cm27_fetch_mail_every_account_with_a_password_and_a_failure_said() {
        const NOWHERE: &str = "imap.nowhere.test";
        const GONE: &str = "imap.gone.test";
        let mut app = unlocked("l4d-failure");
        let ca = Ca::root("C-COMMS L4d Test Root", "C-COMMS L4d Test Authority");
        let one = app.rt.block_on(ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)));
        one.add_user(USER_ONE, PASSWORD);
        let _ = deliver_her_mail(&one, None);
        write_account(&app, HOST_ONE, one.port(), USER_ONE, Some(PROVIDER_ONE), true);
        // Its name finds no address: the gate refuses, and the fetch of that account stops.
        write_account(&app, NOWHERE, 993, "person@nowhere.test", None, true);
        // This device no longer finds its password.
        write_account(&app, GONE, 993, "person@gone.test", None, false);
        let asked = Asked::default();
        let (der, a) = (ca.der(), asked.clone());
        app.mail_gate_config = Arc::new(move || gate_config(der.clone(), &[HOST_ONE], a.clone()));
        app.mail_switch = true;
        app.install_mail_host();
        let mut f = Fixture { app, one, two: None, asked, carol_uid: None };
        quiet(&mut f);
        let before = logouts_now(&f);
        f.app.fetch_mail();
        fetched(&mut f, before);
        quiet(&mut f);
        frames_until(&mut f.app, 12, |_| false);

        // The form, before the fetch from the inbox.
        type_char(&mut f.app, "e");
        assert!(f.app.mail_account_form_open(), "setup: `e` opens the form");
        let form_before: Vec<String> = T::of(&mut f.app).strings();
        press(&mut f.app, NamedKey::Escape);
        frames_until(&mut f.app, 12, |_| false);

        let t = open_inbox(&mut f.app);
        let fetch = t.button(FETCH_MAIL).unwrap();
        act(&mut f.app, fetch, Action::Focus);
        let focus_before = T::of(&mut f.app).up.focus;
        let (one_before, nowhere_before) = (f.asked.count(HOST_ONE), f.asked.count(NOWHERE));
        let mut ear = Ear::on(&mut f.app);
        let lo = logouts(&f.one);
        f.app.a11y_action(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: fetch, data: None });
        let end = Instant::now() + Duration::from_secs(60);
        while Instant::now() < end && !(logouts(&f.one) > lo && f.asked.count(NOWHERE) > nowhere_before) {
            ear.frame(&mut f.app);
            std::thread::sleep(Duration::from_millis(15));
        }
        assert!(f.asked.count(HOST_ONE) > one_before, "CM27: « {FETCH_MAIL} » fetches every account with a password ({HOST_ONE})");
        assert!(f.asked.count(NOWHERE) > nowhere_before, "CM27: « {FETCH_MAIL} » fetches every account with a password ({NOWHERE})");
        for _ in 0..80 {
            ear.frame(&mut f.app);
            std::thread::sleep(Duration::from_millis(15));
        }
        assert_eq!(f.asked.count(GONE), 0, "CM27, CM22: an account whose password is not found here asks nothing of its server");
        let t = T::of(&mut f.app);
        let status: Vec<NodeId> = t
            .reachable()
            .into_iter()
            .filter(|id| t.role(*id) == AkRole::Status && (t.spoken(*id).contains(NOWHERE) || t.spoken(*id).contains("person@nowhere.test")))
            .collect();
        assert_eq!(status.len(), 1, "CM27: the account that cannot be fetched says why in the inbox, as a status:\n{}", t.dump());
        let said = t.spoken(status[0]);
        assert_eq!(ear.heard(&said).len(), 1, "CM27: said once: {:#?}", ear.said);
        assert_eq!(t.up.focus, focus_before, "CM27: the status takes no focus:\n{}", t.dump());

        press(&mut f.app, NamedKey::Escape);
        type_char(&mut f.app, "e");
        let form_after = T::of(&mut f.app).strings();
        let new: Vec<&String> = form_after.iter().filter(|s| s.contains(NOWHERE) && !form_before.contains(s)).collect();
        assert!(!new.is_empty(), "CM27, CM26: the account's line in the form says why it could not be fetched: {form_after:#?}");
        done(f);
    }

    // ------------------------------------------------------------------ once at each unlock

    const UNLOCK_ONE: &str = "imap.unlock-one.test";
    const UNLOCK_TWO: &str = "imap.unlock-two.test";
    const UNLOCK_GONE: &str = "imap.unlock-gone.test";

    fn recording_gate(app: &mut App) -> Asked {
        let asked = Asked::default();
        let a = asked.clone();
        // Every name finds no address: each account's fetch is seen by its server's name, and stops.
        app.mail_gate_config = Arc::new(move || GateConfig { resolver: Arc::new(Names { on_loopback: HashMap::new(), asked: a.clone() }), ..GateConfig::builtin() });
        app.mail_switch = true;
        asked
    }

    /// The first launch: the setup, with mail on; her three accounts written (two with a password,
    /// one whose password this device does not find).
    pub(super) fn unlock_first_launch() {
        let mut app = App::new();
        first_frame(&mut app);
        let _ = recording_gate(&mut app);
        fill_wizard(&mut app, PRIMARY, DURESS);
        press_finish(&mut app);
        assert!(frames_until(&mut app, 240, setup_settled) && !app.locked, "setup: the setup unlocks");
        write_account(&app, UNLOCK_ONE, 993, "person@unlock-one.test", None, true);
        write_account(&app, UNLOCK_TWO, 993, "person@unlock-two.test", None, true);
        write_account(&app, UNLOCK_GONE, 993, "person@unlock-gone.test", None, false);
        shut_runtime(&mut app);
        std::mem::forget(app);
    }

    /// The second launch: she logs in; each account with a password is fetched once, and not again.
    pub(super) fn unlock_second_launch() {
        let mut app = App::new();
        first_frame(&mut app);
        let asked = recording_gate(&mut app);
        submit_login(&mut app, PRIMARY);
        assert!(frames_until(&mut app, 240, login_settled) && !app.locked, "setup: the login unlocks");
        let ok = until(&mut app, 30, |_| asked.count(UNLOCK_ONE) >= 1 && asked.count(UNLOCK_TWO) >= 1);
        assert!(ok, "CM27: the unlock fetches every account whose password is kept: {:?}", asked.names());
        frames_until(&mut app, 8, |_| false);
        assert_eq!(asked.count(UNLOCK_ONE), 1, "CM27: once at the unlock, never on a timer: {:?}", asked.names());
        assert_eq!(asked.count(UNLOCK_TWO), 1, "CM27: once at the unlock, never on a timer: {:?}", asked.names());
        assert_eq!(asked.count(UNLOCK_GONE), 0, "CM27: an account whose password is not kept here is not fetched at the unlock");
        shut_runtime(&mut app);
        std::mem::forget(app);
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
    };
}

launched!(
    cm27_the_list_in_cm18s_order_then_not_recognized_last,
    cm27_not_recognized_only_with_mail,
    cm27_a_contacts_messages_newest_first_by_the_servers_date,
    cm27_not_recognized_lists_its_messages_with_address_and_provenance,
    cm27_a_message_opened_and_its_conversation_under_it,
    cm27_subject_and_attachments_scanned_and_listed_and_marks,
    cm27_unread_cleared_by_opening_on_this_device_only,
    cm27_a_link_names_its_address_and_opens_only_by_her_gesture,
    cm27_the_keys,
    cm27_favourite_and_nature_in_the_entrys_name,
    cm27_fetch_mail_and_the_notice_said_once_without_the_focus,
    cm27_fetch_mail_every_account_with_a_password_and_a_failure_said,
);

/// CM27: « Mail is fetched […] once at each unlock, for every account whose password is kept »,
/// and « Nothing fetches on a timer in v0.0.14 ». In a test of its own: whether the unlock fetches
/// is still being settled, and this test may be dropped if it changes. Two launches on one profile:
/// the setup, then a login.
#[test]
fn cm27_each_unlock_fetches_every_account_whose_password_is_kept_once() {
    let p = profile();
    launch(module(), "unlock_first_launch", p.path());
    launch(module(), "unlock_second_launch", p.path());
}

/// One launch, run by its parent test in a child process on a profile of its own.
#[test]
#[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    match scenario.as_str() {
        "cm27_the_list_in_cm18s_order_then_not_recognized_last" => scenarios::cm27_the_list_in_cm18s_order_then_not_recognized_last(),
        "cm27_not_recognized_only_with_mail" => scenarios::cm27_not_recognized_only_with_mail(),
        "cm27_a_contacts_messages_newest_first_by_the_servers_date" => scenarios::cm27_a_contacts_messages_newest_first_by_the_servers_date(),
        "cm27_not_recognized_lists_its_messages_with_address_and_provenance" => {
            scenarios::cm27_not_recognized_lists_its_messages_with_address_and_provenance()
        }
        "cm27_a_message_opened_and_its_conversation_under_it" => scenarios::cm27_a_message_opened_and_its_conversation_under_it(),
        "cm27_subject_and_attachments_scanned_and_listed_and_marks" => scenarios::cm27_subject_and_attachments_scanned_and_listed_and_marks(),
        "cm27_unread_cleared_by_opening_on_this_device_only" => scenarios::cm27_unread_cleared_by_opening_on_this_device_only(),
        "cm27_a_link_names_its_address_and_opens_only_by_her_gesture" => scenarios::cm27_a_link_names_its_address_and_opens_only_by_her_gesture(),
        "cm27_the_keys" => scenarios::cm27_the_keys(),
        "cm27_favourite_and_nature_in_the_entrys_name" => scenarios::cm27_favourite_and_nature_in_the_entrys_name(),
        "cm27_fetch_mail_and_the_notice_said_once_without_the_focus" => scenarios::cm27_fetch_mail_and_the_notice_said_once_without_the_focus(),
        "cm27_fetch_mail_every_account_with_a_password_and_a_failure_said" => {
            scenarios::cm27_fetch_mail_every_account_with_a_password_and_a_failure_said()
        }
        "unlock_first_launch" => scenarios::unlock_first_launch(),
        "unlock_second_launch" => scenarios::unlock_second_launch(),
        other => panic!("unknown scenario {other}"),
    }
}
