//! A recording IMAP server, small and honest, for the mail engine's tests.
//!
//! It speaks enough IMAP4rev1 (RFC 3501) for a real client to run against it, over TLS, and it
//! records every command line it receives, as received, before it answers. It also keeps the
//! account of what it served (each body section of each message) and of every change to a flag.
//!
//! **Honest** means it behaves as a real server would where the difference could hide a fault:
//! - a mailbox opened by `SELECT` is read-write: a body fetched without `.PEEK` (`BODY[…]`,
//!   `RFC822`, `RFC822.TEXT`) sets `\Seen`, and `STORE` changes flags; a mailbox opened by
//!   `EXAMINE` is read-only: nothing changes a flag there and `STORE` is refused;
//! - in a set, `*` is the largest number in use, so `UID FETCH 41:*` in a mailbox whose largest
//!   UID is 40 asks for message 40 (RFC 3501, §6.4.8 and §9, `seq-range`). A client that wants only
//!   the UIDs above 40 must filter what it is given;
//! - `SINCE`, `BEFORE` and `ON` compare the message's internal date, by its date only; `SENTSINCE`,
//!   `SENTBEFORE` and `SENTON` use it too (the tests' mails carry a `Date:` equal to it);
//! - `LIST` names every mailbox with its special-use attribute (RFC 6154), as Gmail and Fastmail
//!   do, and honours the `(SPECIAL-USE)` selection and `RETURN (SPECIAL-USE)`;
//! - it announces `UIDNEXT` on opening a mailbox, unless told not to (`announce_uidnext`);
//! - it offers no server message id (neither `X-GM-EXT-1` nor `OBJECTID`), and no extension
//!   beyond `SPECIAL-USE` and `LIST-EXTENDED`;
//! - a command it does not know is answered `BAD`, after it is recorded;
//! - between two syncs, another mail client of hers may change a message's flags, move it to
//!   another mailbox (a new UID there, as `MOVE` gives) or delete it for good: these changes are
//!   made on the server's state directly, as another client's connection would make them.
//!
//! **Not honest, and why it does not matter here:** `BODYSTRUCTURE` describes every message as one
//! `text/plain` part, unless a test gives the description itself (`deliver_with_bodystructure`). The
//! engine shows a message's text by its own MIME walk of the kept original (C-COMMS CM8), never from
//! the server's description of it; a tool that prints structure is tested with a given description.
//!
//! **Dishonest on request, for CM8b** (a server cannot exhaust the device either; added with CM8b's
//! tests, spec v2.0.269): a test may make it lie about a message's size (`deliver_announcing_size`:
//! `RFC822.SIZE`, `LARGER` and `SMALLER` use the announced size, `BODY[]` serves the bytes), list a
//! mailbox last or remove one (`list_last`, `remove_mailbox`), leave one out of `LIST` while it can
//! still be opened by its name (`unlist`, v2.0.271), and interfere with its answers
//! (`interfere`: bytes sent before an answer, or the connection closed instead of it; and, for the
//! rule that an answer counts only with its tagged OK, bytes in place of an answer, or an answer cut
//! before its tagged status line, the connection then closed). It records
//! each interference and the end of each connection (`interferences`, `ended_connections`). Nothing
//! of this changes how it answers a test that does not ask for it. Its sets are read once per
//! command and its messages found by UID range, so that a folder of hundreds of thousands of
//! messages is answered in time proportional to what is asked: the same answers, only faster.

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, NaiveDate, Utc};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

use crate::gate_support::Chain;

/// What the server says it can do.
pub const CAPABILITIES: &str = "IMAP4rev1 SPECIAL-USE LIST-EXTENDED";

/// The `by` of a flag change made by another mail client of hers, not through this server's
/// connections ([`ImapServer::set_flags_elsewhere`]).
pub const ELSEWHERE: &str = "another mail client of hers";

/// The mailboxes every user starts with, their special use, and their `UIDVALIDITY`. The values are
/// the same for every user and every server on purpose: two accounts' `INBOX` then look alike to a
/// client that would key its cursors by the folder's name alone.
pub const STANDARD_MAILBOXES: [(&str, Option<&str>, u32); 5] = [
    ("INBOX", None, 1000),
    ("Sent", Some("\\Sent"), 1001),
    ("Archive", Some("\\Archive"), 1002),
    ("Junk", Some("\\Junk"), 1003),
    ("Trash", Some("\\Trash"), 1004),
];

// ---------------------------------------------------------------------------------------------
// The server's state
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Msg {
    pub uid: u32,
    pub internal_date: DateTime<Utc>,
    pub flags: BTreeSet<String>,
    pub raw: Vec<u8>,
    /// What `BODYSTRUCTURE` and `BODY` answer for this message, verbatim; `None` gives the default
    /// single `text/plain` part.
    pub bodystructure: Option<String>,
    /// The server answers no `INTERNALDATE` for this message, though asked: its date is not known
    /// to a client (C-COMMS CM25, « a message whose date is not known »).
    pub internal_date_withheld: bool,
    /// The size the server announces for it (`RFC822.SIZE`, and what `LARGER` and `SMALLER`
    /// compare), when it is not its length: a server that lies about a size (CM8b).
    pub announced_size: Option<u64>,
}

impl Msg {
    /// The size the server announces: its length, unless the test made it lie.
    pub fn announced(&self) -> u64 {
        self.announced_size.unwrap_or(self.raw.len() as u64)
    }
}

/// What a test makes the server do instead of answering a command honestly (CM8b).
#[derive(Clone, Debug)]
pub enum Interfere {
    /// These bytes are sent first, as they are, then the command's honest answer.
    Before(Vec<u8>),
    /// The connection is closed, the command not answered.
    Close,
    /// These bytes are sent in place of the command's answer, the connection kept (a tagged `NO` or `BAD`,
    /// for instance). The command's honest answer is not sent.
    Instead(Vec<u8>),
    /// The command's honest answer is sent without its tagged status line, then the connection is closed:
    /// the stream ends after its untagged answers, before the server said the command was done.
    Truncated,
}

/// An interference the server made: on which connection, at which command (its place in
/// [`ImapServer::commands`]), and which.
#[derive(Clone, Debug)]
pub struct Interfered {
    pub conn: usize,
    pub at: usize,
    pub close: bool,
}

type Hook = Box<dyn FnMut(&Command, usize) -> Option<Interfere> + Send>;

#[derive(Clone, Debug)]
pub struct Mailbox {
    pub name: String,
    pub special_use: Option<String>,
    pub uid_validity: u32,
    pub uid_next: u32,
    /// In ascending UID order: a message's sequence number is its place here, from 1.
    pub messages: Vec<Msg>,
    /// `LIST` does not name it, though it can be opened by its name (CM8b, v2.0.271: the inbox asked
    /// for by its name, whether the listing names it or not).
    pub unlisted: bool,
}

/// A command as the server received it.
#[derive(Clone, Debug)]
pub struct Command {
    /// The connection it came on, numbered from 1 in the order they were accepted.
    pub conn: usize,
    /// The user logged in on that connection when it arrived.
    pub user: Option<String>,
    /// The mailbox open when it arrived, and whether it had been opened read-only (`EXAMINE`).
    pub open: Option<(String, bool)>,
    pub tag: String,
    /// The command's name in capitals, `UID` joined to the next word: `LOGIN`, `UID FETCH`.
    pub name: String,
    /// The command as received, a literal included.
    pub raw: String,
    /// Its arguments after the name, parsed.
    pub args: Vec<Tok>,
}

impl Command {
    /// The command for a failure message: a `LOGIN`'s arguments are not repeated.
    pub fn shown(&self) -> String {
        if self.name == "LOGIN" {
            format!("{} LOGIN <user> <password> (connection {})", self.tag, self.conn)
        } else {
            format!("{} (connection {}, mailbox open: {:?})", self.raw, self.conn, self.open)
        }
    }
}

/// A body section the server sent.
#[derive(Clone, Debug)]
pub struct Served {
    pub user: String,
    pub mailbox: String,
    pub uid_validity: u32,
    pub uid: u32,
    /// The section as named in the response: `BODY[]`, `BODY[HEADER]`, `RFC822`…
    pub section: String,
    /// The message's bytes as they are on the server (the whole message, whatever the section).
    pub raw: Vec<u8>,
}

/// A change to a message's flags on the server.
#[derive(Clone, Debug)]
pub struct FlagChange {
    pub user: String,
    pub mailbox: String,
    pub uid: u32,
    pub before: BTreeSet<String>,
    pub after: BTreeSet<String>,
    /// The command that made it.
    pub by: String,
}

struct User {
    password: String,
    mailboxes: Vec<Mailbox>,
}

#[derive(Default)]
struct State {
    users: HashMap<String, User>,
    commands: Vec<Command>,
    served: Vec<Served>,
    flag_changes: Vec<FlagChange>,
    /// The server does not announce `UIDNEXT` on opening a mailbox (it is optional in RFC 3501).
    no_uidnext: bool,
    /// What a test asked the server to do instead of answering honestly, consulted at every
    /// command after it is recorded.
    hook: Option<Arc<Mutex<Hook>>>,
    interfered: Vec<Interfered>,
    /// The connections that ended, by either side, in the order they ended.
    ended: Vec<usize>,
}

/// A point in the server's records: what came after it is one path of the engine.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    commands: usize,
    served: usize,
}

impl Mark {
    /// How many commands had been recorded at this mark.
    pub fn commands_at(&self) -> usize {
        self.commands
    }
}

pub struct ImapServer {
    pub host: String,
    pub addr: SocketAddr,
    state: Arc<Mutex<State>>,
    acceptor: TlsAcceptor,
}

static CONNS: AtomicUsize = AtomicUsize::new(0);

fn acceptor(chain: &Chain) -> TlsAcceptor {
    let certs: Vec<CertificateDer<'static>> =
        chain.certs.iter().map(|c| CertificateDer::from(c.clone())).collect();
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(chain.key.clone()));
    let cfg = rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .expect("protocol versions")
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .expect("server certificate");
    TlsAcceptor::from(Arc::new(cfg))
}

impl ImapServer {
    /// Starts the server on an ephemeral loopback port, presenting `chain` for `host`.
    pub async fn start(host: &str, chain: Chain) -> ImapServer {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().unwrap();
        let state = Arc::new(Mutex::new(State::default()));
        let acceptor = acceptor(&chain);
        accept_on(listener, acceptor.clone(), state.clone());
        ImapServer { host: host.to_string(), addr, state, acceptor }
    }

    /// The same server, its same mailboxes, answering on one more port as well: the port it
    /// returns.
    pub async fn another_port(&self) -> u16 {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let port = listener.local_addr().unwrap().port();
        accept_on(listener, self.acceptor.clone(), self.state.clone());
        port
    }

    pub fn port(&self) -> u16 {
        self.addr.port()
    }

    /// A user with the standard mailboxes, all empty.
    pub fn add_user(&self, user: &str, password: &str) {
        let mailboxes = STANDARD_MAILBOXES
            .iter()
            .map(|(name, su, v)| Mailbox {
                name: name.to_string(),
                special_use: su.map(String::from),
                uid_validity: *v,
                uid_next: 1,
                messages: Vec::new(),
                unlisted: false,
            })
            .collect();
        self.state
            .lock()
            .unwrap()
            .users
            .insert(user.to_string(), User { password: password.to_string(), mailboxes });
    }

    /// A new mailbox for `user`, with no special use unless given.
    pub fn add_mailbox(&self, user: &str, name: &str, special_use: Option<&str>, uid_validity: u32) {
        let mut st = self.state.lock().unwrap();
        let u = st.users.get_mut(user).expect("a known user");
        assert!(u.mailboxes.iter().all(|m| m.name != name), "the mailbox {name} already exists");
        u.mailboxes.push(Mailbox {
            name: name.to_string(),
            special_use: special_use.map(String::from),
            uid_validity,
            uid_next: 1,
            messages: Vec::new(),
            unlisted: false,
        });
    }

    /// Delivers `raw` into `user`'s `mailbox`, unread, with the given internal date. Returns its UID.
    pub fn deliver(&self, user: &str, mailbox: &str, raw: &[u8], internal_date: DateTime<Utc>) -> u32 {
        self.deliver_with_flags(user, mailbox, raw, internal_date, &[])
    }

    pub fn deliver_with_flags(
        &self,
        user: &str,
        mailbox: &str,
        raw: &[u8],
        internal_date: DateTime<Utc>,
        flags: &[&str],
    ) -> u32 {
        self.deliver_full(user, mailbox, raw, internal_date, flags, None)
    }

    /// Delivers `raw`, unread, whose `BODYSTRUCTURE` (and `BODY`) is answered with `bodystructure`
    /// verbatim: a test that needs a part tree, or words a sender chose in it (types, charsets,
    /// parameters, a literal), gives it here. Returns its UID.
    pub fn deliver_with_bodystructure(
        &self,
        user: &str,
        mailbox: &str,
        raw: &[u8],
        internal_date: DateTime<Utc>,
        bodystructure: &str,
    ) -> u32 {
        self.deliver_full(user, mailbox, raw, internal_date, &[], Some(bodystructure.to_string()))
    }

    fn deliver_full(
        &self,
        user: &str,
        mailbox: &str,
        raw: &[u8],
        internal_date: DateTime<Utc>,
        flags: &[&str],
        bodystructure: Option<String>,
    ) -> u32 {
        let mut st = self.state.lock().unwrap();
        let mb = mailbox_mut(&mut st, user, mailbox);
        let uid = mb.uid_next;
        mb.uid_next += 1;
        mb.messages.push(Msg {
            uid,
            internal_date,
            flags: flags.iter().map(|f| f.to_string()).collect(),
            raw: raw.to_vec(),
            bodystructure,
            internal_date_withheld: false,
            announced_size: None,
        });
        uid
    }

    /// Delivers `raw`, unread, and from now on the server announces `announced` as its size
    /// (`RFC822.SIZE`, `LARGER`, `SMALLER`) while `BODY[]` serves `raw` as it is: a server that lies
    /// about a size (CM8b), or a message the server says is past the size bound without the test
    /// holding its megabytes. Returns its UID.
    pub fn deliver_announcing_size(
        &self,
        user: &str,
        mailbox: &str,
        raw: &[u8],
        internal_date: DateTime<Utc>,
        announced: u64,
    ) -> u32 {
        let uid = self.deliver_full(user, mailbox, raw, internal_date, &[], None);
        let mut st = self.state.lock().unwrap();
        let mb = mailbox_mut(&mut st, user, mailbox);
        mb.messages.last_mut().expect("the message just delivered").announced_size = Some(announced);
        uid
    }

    /// Many messages delivered at once into one mailbox, unread, in the order given, each with its
    /// internal date and, when given, the size the server announces for it. Returns their UIDs. The
    /// same as as many `deliver` and `deliver_announcing_size`, under one lock.
    pub fn deliver_many(&self, user: &str, mailbox: &str, mails: Vec<(Vec<u8>, DateTime<Utc>, Option<u64>)>) -> Vec<u32> {
        let mut st = self.state.lock().unwrap();
        let mb = mailbox_mut(&mut st, user, mailbox);
        let mut uids = Vec::with_capacity(mails.len());
        for (raw, internal_date, announced_size) in mails {
            let uid = mb.uid_next;
            mb.uid_next += 1;
            mb.messages.push(Msg {
                uid,
                internal_date,
                flags: BTreeSet::new(),
                raw,
                bodystructure: None,
                internal_date_withheld: false,
                announced_size,
            });
            uids.push(uid);
        }
        uids
    }

    /// The mailbox is listed last by `LIST` from now on (the server lists its mailboxes in an order
    /// of its own).
    pub fn list_last(&self, user: &str, mailbox: &str) {
        let mut st = self.state.lock().unwrap();
        let u = st.users.get_mut(user).expect("a known user");
        let at = u.mailboxes.iter().position(|m| same_mailbox(&m.name, mailbox)).unwrap_or_else(|| panic!("no mailbox {mailbox}"));
        let mb = u.mailboxes.remove(at);
        u.mailboxes.push(mb);
    }

    /// The mailbox no longer exists for `user`, with its messages.
    pub fn remove_mailbox(&self, user: &str, mailbox: &str) {
        let mut st = self.state.lock().unwrap();
        let u = st.users.get_mut(user).expect("a known user");
        let before = u.mailboxes.len();
        u.mailboxes.retain(|m| !same_mailbox(&m.name, mailbox));
        assert_eq!(u.mailboxes.len() + 1, before, "no mailbox {mailbox}");
    }

    /// From now on `LIST` does not name the mailbox, which can still be opened by its name.
    pub fn unlist(&self, user: &str, mailbox: &str) {
        let mut st = self.state.lock().unwrap();
        mailbox_mut(&mut st, user, mailbox).unlisted = true;
    }

    /// The mailboxes `user` has, in the order `LIST` names them (an unlisted one included, in its place).
    pub fn mailbox_names(&self, user: &str) -> Vec<String> {
        let st = self.state.lock().unwrap();
        st.users.get(user).expect("a known user").mailboxes.iter().map(|m| m.name.clone()).collect()
    }

    /// From now on, at every command, once it is recorded, `hook` is asked what to do with it, given
    /// the command and how many body sections the server had served until then: `None` answers it
    /// honestly; [`Interfere::Before`] sends its bytes first; [`Interfere::Close`] closes the
    /// connection without answering. Replaces any earlier hook.
    pub fn interfere(&self, hook: impl FnMut(&Command, usize) -> Option<Interfere> + Send + 'static) {
        let boxed: Hook = Box::new(hook);
        self.state.lock().unwrap().hook = Some(Arc::new(Mutex::new(boxed)));
    }

    /// The server answers honestly again.
    pub fn stop_interfering(&self) {
        self.state.lock().unwrap().hook = None;
    }

    /// Every interference the server made, in order.
    pub fn interferences(&self) -> Vec<Interfered> {
        self.state.lock().unwrap().interfered.clone()
    }

    /// The connections that ended, by either side, in the order they ended.
    pub fn ended_connections(&self) -> Vec<usize> {
        self.state.lock().unwrap().ended.clone()
    }

    /// How many body sections the server has served so far (what [`ImapServer::served`] would
    /// count, without copying their bytes).
    pub fn served_count(&self) -> usize {
        self.state.lock().unwrap().served.len()
    }

    /// The body sections served from `at` on, without the messages' bytes (`raw` left empty): for
    /// tests whose messages are tens of megabytes, or hundreds of thousands.
    pub fn served_light_since(&self, at: usize) -> Vec<Served> {
        let st = self.state.lock().unwrap();
        st.served[at.min(st.served.len())..]
            .iter()
            .map(|s| Served {
                user: s.user.clone(),
                mailbox: s.mailbox.clone(),
                uid_validity: s.uid_validity,
                uid: s.uid,
                section: s.section.clone(),
                raw: Vec::new(),
            })
            .collect()
    }

    /// The commands recorded from `at` on (`at` a count of commands, as [`Mark::commands_at`]).
    pub fn commands_from(&self, at: usize) -> Vec<Command> {
        let st = self.state.lock().unwrap();
        st.commands[at.min(st.commands.len())..].to_vec()
    }

    /// How many commands were recorded so far.
    pub fn command_count(&self) -> usize {
        self.state.lock().unwrap().commands.len()
    }

    /// From now on, the server answers no `INTERNALDATE` for the message `uid` of `mailbox`, though
    /// asked for it: a client cannot know when the server received it.
    pub fn withhold_internal_date(&self, user: &str, mailbox: &str, uid: u32) {
        let mut st = self.state.lock().unwrap();
        let mb = mailbox_mut(&mut st, user, mailbox);
        let m = mb.messages.iter_mut().find(|m| m.uid == uid).unwrap_or_else(|| panic!("no UID {uid} in {mailbox}"));
        m.internal_date_withheld = true;
    }

    /// The next UID the mailbox will give (leaves a gap, as expunged messages do).
    pub fn set_uid_next(&self, user: &str, mailbox: &str, uid_next: u32) {
        let mut st = self.state.lock().unwrap();
        let mb = mailbox_mut(&mut st, user, mailbox);
        assert!(mb.messages.iter().all(|m| m.uid < uid_next));
        mb.uid_next = uid_next;
    }

    /// The server rebuilds the mailbox: a new `UIDVALIDITY`, and its messages numbered again from 1,
    /// in the same order, with the same bytes, dates and flags.
    pub fn renumber(&self, user: &str, mailbox: &str, uid_validity: u32) {
        let mut st = self.state.lock().unwrap();
        let mb = mailbox_mut(&mut st, user, mailbox);
        assert_ne!(mb.uid_validity, uid_validity);
        mb.uid_validity = uid_validity;
        for (i, m) in mb.messages.iter_mut().enumerate() {
            m.uid = i as u32 + 1;
        }
        mb.uid_next = mb.messages.len() as u32 + 1;
    }

    /// Whether the server announces `UIDNEXT` when a mailbox is opened (it does by default).
    pub fn announce_uidnext(&self, on: bool) {
        self.state.lock().unwrap().no_uidnext = !on;
    }

    /// Another mail client of hers, logged in elsewhere, sets the message's flags (as its `UID
    /// STORE … FLAGS` would). The change is recorded with `by` = [`ELSEWHERE`], so that a test tells
    /// it from a change the engine would make.
    pub fn set_flags_elsewhere(&self, user: &str, mailbox: &str, uid: u32, flags: &[&str]) {
        let mut st = self.state.lock().unwrap();
        let mb = mailbox_mut(&mut st, user, mailbox);
        let mbname = mb.name.clone();
        let m = mb.messages.iter_mut().find(|m| m.uid == uid).unwrap_or_else(|| panic!("no UID {uid} in {mailbox}"));
        let before = m.flags.clone();
        m.flags = flags.iter().map(|f| f.to_string()).collect();
        let after = m.flags.clone();
        st.flag_changes.push(FlagChange {
            user: user.to_string(),
            mailbox: mbname,
            uid,
            before,
            after,
            by: ELSEWHERE.to_string(),
        });
    }

    /// Another mail client of hers moves the message (as `UID MOVE` does, RFC 6851): it leaves
    /// `from` and arrives in `to` under `to`'s next UID, with the same bytes, internal date and
    /// flags. Returns its UID in `to`.
    pub fn move_elsewhere(&self, user: &str, from: &str, uid: u32, to: &str) -> u32 {
        let mut st = self.state.lock().unwrap();
        let src = mailbox_mut(&mut st, user, from);
        let at = src.messages.iter().position(|m| m.uid == uid).unwrap_or_else(|| panic!("no UID {uid} in {from}"));
        let mut m = src.messages.remove(at);
        let dst = mailbox_mut(&mut st, user, to);
        m.uid = dst.uid_next;
        dst.uid_next += 1;
        let new_uid = m.uid;
        dst.messages.push(m);
        new_uid
    }

    /// Another mail client of hers deletes the message for good (flagged `\Deleted`, then expunged).
    pub fn expunge_elsewhere(&self, user: &str, mailbox: &str, uid: u32) {
        let mut st = self.state.lock().unwrap();
        let mb = mailbox_mut(&mut st, user, mailbox);
        let before = mb.messages.len();
        mb.messages.retain(|m| m.uid != uid);
        assert_eq!(mb.messages.len() + 1, before, "no UID {uid} in {mailbox}");
    }

    /// The UID of the message holding exactly `raw` in `mailbox`, if it is there.
    pub fn uid_of(&self, user: &str, mailbox: &str, raw: &[u8]) -> Option<u32> {
        let mut st = self.state.lock().unwrap();
        mailbox_mut(&mut st, user, mailbox).messages.iter().find(|m| m.raw == raw).map(|m| m.uid)
    }

    /// The special-use attribute the server lists for a mailbox (RFC 6154), or none.
    pub fn set_special_use(&self, user: &str, mailbox: &str, special_use: Option<&str>) {
        let mut st = self.state.lock().unwrap();
        mailbox_mut(&mut st, user, mailbox).special_use = special_use.map(String::from);
    }

    pub fn uid_validity(&self, user: &str, mailbox: &str) -> u32 {
        let mut st = self.state.lock().unwrap();
        mailbox_mut(&mut st, user, mailbox).uid_validity
    }

    pub fn mark(&self) -> Mark {
        let st = self.state.lock().unwrap();
        Mark { commands: st.commands.len(), served: st.served.len() }
    }

    pub fn commands(&self) -> Vec<Command> {
        self.state.lock().unwrap().commands.clone()
    }

    pub fn commands_since(&self, mark: Mark) -> Vec<Command> {
        self.state.lock().unwrap().commands[mark.commands..].to_vec()
    }

    pub fn served(&self) -> Vec<Served> {
        self.state.lock().unwrap().served.clone()
    }

    pub fn served_since(&self, mark: Mark) -> Vec<Served> {
        self.state.lock().unwrap().served[mark.served..].to_vec()
    }

    pub fn flag_changes(&self) -> Vec<FlagChange> {
        self.state.lock().unwrap().flag_changes.clone()
    }

    /// Every message's flags, by user, mailbox and UID.
    pub fn flags_snapshot(&self) -> BTreeMap<(String, String, u32), BTreeSet<String>> {
        let st = self.state.lock().unwrap();
        let mut out = BTreeMap::new();
        for (user, u) in &st.users {
            for mb in &u.mailboxes {
                for m in &mb.messages {
                    out.insert((user.clone(), mb.name.clone(), m.uid), m.flags.clone());
                }
            }
        }
        out
    }

    /// Every mailbox's name and messages (UID and bytes), by user: what a write would change.
    pub fn contents_snapshot(&self) -> BTreeMap<(String, String), (u32, Vec<(u32, Vec<u8>)>)> {
        let st = self.state.lock().unwrap();
        let mut out = BTreeMap::new();
        for (user, u) in &st.users {
            for mb in &u.mailboxes {
                out.insert(
                    (user.clone(), mb.name.clone()),
                    (mb.uid_validity, mb.messages.iter().map(|m| (m.uid, m.raw.clone())).collect()),
                );
            }
        }
        out
    }
}

fn accept_on(listener: TcpListener, acceptor: TlsAcceptor, state: Arc<Mutex<State>>) {
    tokio::spawn(async move {
        loop {
            let Ok((tcp, _)) = listener.accept().await else { break };
            let acceptor = acceptor.clone();
            let st = state.clone();
            tokio::spawn(async move {
                let Ok(tls) = acceptor.accept(tcp).await else { return };
                let conn = CONNS.fetch_add(1, Ordering::SeqCst) + 1;
                let _ = serve(tls, st.clone(), conn).await;
                st.lock().unwrap().ended.push(conn);
            });
        }
    });
}

fn mailbox_mut<'a>(st: &'a mut State, user: &str, mailbox: &str) -> &'a mut Mailbox {
    st.users
        .get_mut(user)
        .expect("a known user")
        .mailboxes
        .iter_mut()
        .find(|m| same_mailbox(&m.name, mailbox))
        .unwrap_or_else(|| panic!("no mailbox {mailbox}"))
}

fn same_mailbox(a: &str, b: &str) -> bool {
    if a.eq_ignore_ascii_case("INBOX") || b.eq_ignore_ascii_case("INBOX") {
        a.eq_ignore_ascii_case(b)
    } else {
        a == b
    }
}

// ---------------------------------------------------------------------------------------------
// Tokens: atoms (a `[…]` section kept inside its atom), quoted strings, parenthesised lists
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    Atom(String),
    Str(String),
    List(Vec<Tok>),
}

impl Tok {
    /// An atom's or a string's text.
    pub fn text(&self) -> Option<&str> {
        match self {
            Tok::Atom(s) | Tok::Str(s) => Some(s),
            Tok::List(_) => None,
        }
    }
}

pub fn tokenize(s: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    let toks = tokens(&chars, &mut i, false)?;
    if i < chars.len() {
        return Err(format!("unexpected ')' at {i}"));
    }
    Ok(toks)
}

fn tokens(c: &[char], i: &mut usize, in_list: bool) -> Result<Vec<Tok>, String> {
    let mut out = Vec::new();
    while *i < c.len() {
        match c[*i] {
            ' ' => *i += 1,
            '(' => {
                *i += 1;
                out.push(Tok::List(tokens(c, i, true)?));
            }
            ')' => {
                if in_list {
                    *i += 1;
                    return Ok(out);
                }
                return Ok(out);
            }
            '"' => {
                *i += 1;
                let mut s = String::new();
                loop {
                    if *i >= c.len() {
                        return Err("an unterminated quoted string".into());
                    }
                    match c[*i] {
                        '\\' if *i + 1 < c.len() => {
                            s.push(c[*i + 1]);
                            *i += 2;
                        }
                        '"' => {
                            *i += 1;
                            break;
                        }
                        ch => {
                            s.push(ch);
                            *i += 1;
                        }
                    }
                }
                out.push(Tok::Str(s));
            }
            _ => {
                let mut s = String::new();
                let mut depth = 0usize;
                while *i < c.len() {
                    let ch = c[*i];
                    if depth == 0 && (ch == ' ' || ch == '(' || ch == ')') {
                        break;
                    }
                    if ch == '[' {
                        depth += 1;
                    } else if ch == ']' {
                        depth = depth.saturating_sub(1);
                    }
                    s.push(ch);
                    *i += 1;
                }
                out.push(Tok::Atom(s));
            }
        }
    }
    if in_list {
        return Err("an unterminated list".into());
    }
    Ok(out)
}

/// A `UID FETCH`'s or a `FETCH`'s items, as atoms: a single item, or the items of its list.
pub fn fetch_items(args: &[Tok]) -> Vec<String> {
    match args.get(1) {
        Some(Tok::List(items)) => items.iter().map(tok_string).collect(),
        Some(t) => vec![tok_string(t)],
        None => Vec::new(),
    }
}

fn tok_string(t: &Tok) -> String {
    match t {
        Tok::Atom(s) => s.clone(),
        Tok::Str(s) => format!("\"{s}\""),
        Tok::List(l) => format!("({})", l.iter().map(tok_string).collect::<Vec<_>>().join(" ")),
    }
}

// ---------------------------------------------------------------------------------------------
// A connection
// ---------------------------------------------------------------------------------------------

struct Conn {
    id: usize,
    user: Option<String>,
    open: Option<(String, bool)>,
}

async fn serve<S>(tls: S, state: Arc<Mutex<State>>, id: usize) -> std::io::Result<()>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
{
    let (rd, mut wr) = tokio::io::split(tls);
    let mut rd = BufReader::new(rd);
    wr.write_all(format!("* OK [CAPABILITY {CAPABILITIES}] the engine tests' server is ready\r\n").as_bytes())
        .await?;
    wr.flush().await?;
    let mut conn = Conn { id, user: None, open: None };
    loop {
        // One command, its literals included.
        let mut raw: Vec<u8> = Vec::new();
        let mut text = String::new();
        loop {
            let mut line = Vec::new();
            if rd.read_until(b'\n', &mut line).await? == 0 {
                return Ok(());
            }
            raw.extend_from_slice(&line);
            let l = String::from_utf8_lossy(&line).trim_end_matches(['\r', '\n']).to_string();
            if let Some((before, n, sync)) = literal_at_end(&l) {
                if sync {
                    wr.write_all(b"+ go ahead\r\n").await?;
                    wr.flush().await?;
                }
                let mut lit = vec![0u8; n];
                rd.read_exact(&mut lit).await?;
                raw.extend_from_slice(&lit);
                let lit = String::from_utf8_lossy(&lit).replace('\\', "\\\\").replace('"', "\\\"");
                text.push_str(before);
                text.push('"');
                text.push_str(&lit);
                text.push('"');
                continue;
            }
            text.push_str(&l);
            break;
        }
        let raw = String::from_utf8_lossy(&raw).trim_end_matches(['\r', '\n']).to_string();
        let (reply, close) = answer(&state, &mut conn, &raw, &text);
        wr.write_all(&reply).await?;
        wr.flush().await?;
        if close {
            let _ = wr.shutdown().await;
            return Ok(());
        }
    }
}

/// `… {12}` or `… {12+}` at the end of a line: the text before it, the length, and whether the
/// client waits for a continuation.
fn literal_at_end(l: &str) -> Option<(&str, usize, bool)> {
    let l2 = l.strip_suffix('}')?;
    let open = l2.rfind('{')?;
    let inner = &l2[open + 1..];
    let (num, sync) = match inner.strip_suffix('+') {
        Some(n) => (n, false),
        None => (inner, true),
    };
    let n = num.parse().ok()?;
    Some((&l[..open], n, sync))
}

fn answer(state: &Mutex<State>, conn: &mut Conn, raw: &str, text: &str) -> (Vec<u8>, bool) {
    let toks = match tokenize(text) {
        Ok(t) => t,
        Err(e) => {
            record(state, conn, "*", "", raw, Vec::new());
            return (format!("* BAD {e}\r\n").into_bytes(), false);
        }
    };
    let tag = toks.first().and_then(|t| t.text()).unwrap_or("*").to_string();
    let mut name = toks.get(1).and_then(|t| t.text()).unwrap_or("").to_ascii_uppercase();
    let mut rest = 2;
    if name == "UID" {
        if let Some(n) = toks.get(2).and_then(|t| t.text()) {
            name = format!("UID {}", n.to_ascii_uppercase());
            rest = 3;
        }
    }
    let args: Vec<Tok> = toks.get(rest..).map(|a| a.to_vec()).unwrap_or_default();
    record(state, conn, &tag, &name, raw, args.clone());

    // A test's interference, if it asked for one (CM8b): asked outside the state's lock, so that
    // the hook may read the server.
    let hook = state.lock().unwrap().hook.clone();
    if let Some(hook) = hook {
        let (cmd, at, served) = {
            let st = state.lock().unwrap();
            (st.commands.last().cloned().expect("the command just recorded"), st.commands.len() - 1, st.served.len())
        };
        let what = (hook.lock().unwrap())(&cmd, served);
        match what {
            None => {}
            Some(Interfere::Close) => {
                state.lock().unwrap().interfered.push(Interfered { conn: conn.id, at, close: true });
                return (Vec::new(), true);
            }
            Some(Interfere::Before(bytes)) => {
                state.lock().unwrap().interfered.push(Interfered { conn: conn.id, at, close: false });
                let (reply, close) = respond(state, conn, &tag, &name, &args, raw);
                let mut out = bytes;
                out.extend(reply);
                return (out, close);
            }
            Some(Interfere::Instead(bytes)) => {
                state.lock().unwrap().interfered.push(Interfered { conn: conn.id, at, close: false });
                return (bytes, false);
            }
            Some(Interfere::Truncated) => {
                state.lock().unwrap().interfered.push(Interfered { conn: conn.id, at, close: true });
                let (reply, _) = respond(state, conn, &tag, &name, &args, raw);
                // The honest answer up to its tagged status line, which starts a line with the tag.
                let status = format!("{tag} ");
                let mut cut = reply.len();
                let mut line_start = 0;
                for (i, b) in reply.iter().enumerate() {
                    if i == line_start && reply[i..].starts_with(status.as_bytes()) {
                        cut = i;
                        break;
                    }
                    if *b == b'\n' {
                        line_start = i + 1;
                    }
                }
                return (reply[..cut].to_vec(), true);
            }
        }
    }
    respond(state, conn, &tag, &name, &args, raw)
}

/// The honest answer to a recorded command.
fn respond(state: &Mutex<State>, conn: &mut Conn, tag: &str, name: &str, args: &[Tok], raw: &str) -> (Vec<u8>, bool) {
    let tag = tag.to_string();
    let name = name.to_string();
    let args = args.to_vec();
    let ok = |what: &str| format!("{tag} OK {what} completed\r\n").into_bytes();
    let bad = |why: &str| (format!("{tag} BAD {why}\r\n").into_bytes(), false);
    let no = |why: &str| (format!("{tag} NO {why}\r\n").into_bytes(), false);

    match name.as_str() {
        "CAPABILITY" => {
            let mut r = format!("* CAPABILITY {CAPABILITIES}\r\n").into_bytes();
            r.extend(ok("CAPABILITY"));
            (r, false)
        }
        "NOOP" => (ok("NOOP"), false),
        "LOGOUT" => {
            let mut r = b"* BYE the engine tests' server says goodbye\r\n".to_vec();
            r.extend(ok("LOGOUT"));
            (r, true)
        }
        "LOGIN" => {
            let (Some(u), Some(p)) = (args.first().and_then(|t| t.text()), args.get(1).and_then(|t| t.text()))
            else {
                return bad("LOGIN takes a user and a password");
            };
            let st = state.lock().unwrap();
            // A server takes its own login in any case (CM7, v2.0.184).
            let found = st.users.get_key_value(u).or_else(|| st.users.iter().find(|(name, _)| name.eq_ignore_ascii_case(u)));
            match found {
                Some((name, user)) if user.password == p => {
                    conn.user = Some(name.clone());
                    (format!("{tag} OK [CAPABILITY {CAPABILITIES}] LOGIN completed\r\n").into_bytes(), false)
                }
                _ => no("[AUTHENTICATIONFAILED] invalid credentials"),
            }
        }
        _ if conn.user.is_none() => no("not authenticated"),
        "LIST" => list(state, conn, &tag, &args),
        "SELECT" | "EXAMINE" => open_mailbox(state, conn, &tag, &name, &args),
        "UNSELECT" => {
            conn.open = None;
            (ok("UNSELECT"), false)
        }
        "UID SEARCH" | "SEARCH" => search(state, conn, &tag, name.starts_with("UID"), &args),
        "UID FETCH" | "FETCH" => fetch(state, conn, &tag, name.starts_with("UID"), &args, raw),
        "UID STORE" | "STORE" => store(state, conn, &tag, name.starts_with("UID"), &args, raw),
        _ => bad("command not supported by this test server"),
    }
}

fn record(state: &Mutex<State>, conn: &Conn, tag: &str, name: &str, raw: &str, args: Vec<Tok>) {
    state.lock().unwrap().commands.push(Command {
        conn: conn.id,
        user: conn.user.clone(),
        open: conn.open.clone(),
        tag: tag.to_string(),
        name: name.to_string(),
        raw: raw.to_string(),
        args,
    });
}

// ---------------------------------------------------------------------------------------------
// LIST
// ---------------------------------------------------------------------------------------------

fn wildcard(pattern: &str, name: &str) -> bool {
    fn go(p: &[char], n: &[char]) -> bool {
        match p.first() {
            None => n.is_empty(),
            Some('*') => (0..=n.len()).any(|k| go(&p[1..], &n[k..])),
            Some('%') => (0..=n.len()).take_while(|k| *k == 0 || n[k - 1] != '/').any(|k| go(&p[1..], &n[k..])),
            Some(c) => n.first() == Some(c) && go(&p[1..], &n[1..]),
        }
    }
    let p: Vec<char> = pattern.chars().collect();
    let n: Vec<char> = name.chars().collect();
    go(&p, &n) || (pattern.eq_ignore_ascii_case("INBOX") && name == "INBOX")
}

fn list(state: &Mutex<State>, conn: &Conn, tag: &str, args: &[Tok]) -> (Vec<u8>, bool) {
    let mut i = 0;
    let mut only_special = false;
    if let Some(Tok::List(sel)) = args.first() {
        only_special = sel.iter().any(|t| t.text().is_some_and(|s| s.eq_ignore_ascii_case("SPECIAL-USE")));
        i = 1;
    }
    let reference = args.get(i).and_then(|t| t.text()).unwrap_or("").to_string();
    let patterns: Vec<String> = match args.get(i + 1) {
        Some(Tok::List(ps)) => ps.iter().filter_map(|t| t.text().map(String::from)).collect(),
        Some(t) => t.text().map(|s| vec![s.to_string()]).unwrap_or_default(),
        None => return (format!("{tag} BAD LIST takes a reference and a pattern\r\n").into_bytes(), false),
    };
    let mut r = Vec::new();
    if patterns.len() == 1 && patterns[0].is_empty() {
        r.extend(b"* LIST (\\Noselect) \"/\" \"\"\r\n");
    } else {
        let st = state.lock().unwrap();
        let user = &st.users[conn.user.as_ref().unwrap()];
        for mb in &user.mailboxes {
            if mb.unlisted {
                continue;
            }
            if only_special && mb.special_use.is_none() {
                continue;
            }
            if !patterns.iter().any(|p| wildcard(&format!("{reference}{p}"), &mb.name)) {
                continue;
            }
            let mut attrs = vec!["\\HasNoChildren".to_string()];
            if let Some(su) = &mb.special_use {
                attrs.push(su.clone());
            }
            r.extend(format!("* LIST ({}) \"/\" \"{}\"\r\n", attrs.join(" "), mb.name).into_bytes());
        }
    }
    r.extend(format!("{tag} OK LIST completed\r\n").into_bytes());
    (r, false)
}

// ---------------------------------------------------------------------------------------------
// SELECT, EXAMINE
// ---------------------------------------------------------------------------------------------

fn open_mailbox(state: &Mutex<State>, conn: &mut Conn, tag: &str, name: &str, args: &[Tok]) -> (Vec<u8>, bool) {
    let Some(want) = args.first().and_then(|t| t.text()) else {
        return (format!("{tag} BAD {name} takes a mailbox\r\n").into_bytes(), false);
    };
    let read_only = name == "EXAMINE";
    let st = state.lock().unwrap();
    let user = &st.users[conn.user.as_ref().unwrap()];
    let Some(mb) = user.mailboxes.iter().find(|m| same_mailbox(&m.name, want)) else {
        conn.open = None;
        return (format!("{tag} NO [NONEXISTENT] no such mailbox\r\n").into_bytes(), false);
    };
    conn.open = Some((mb.name.clone(), read_only));
    let mut r = String::new();
    r.push_str("* FLAGS (\\Answered \\Flagged \\Deleted \\Seen \\Draft)\r\n");
    if read_only {
        r.push_str("* OK [PERMANENTFLAGS ()] no permanent flags in a read-only mailbox\r\n");
    } else {
        r.push_str("* OK [PERMANENTFLAGS (\\Answered \\Flagged \\Deleted \\Seen \\Draft \\*)] flags permitted\r\n");
    }
    r.push_str(&format!("* {} EXISTS\r\n* 0 RECENT\r\n", mb.messages.len()));
    r.push_str(&format!("* OK [UIDVALIDITY {}] UIDs valid\r\n", mb.uid_validity));
    if !st.no_uidnext {
        r.push_str(&format!("* OK [UIDNEXT {}] predicted next UID\r\n", mb.uid_next));
    }
    let mode = if read_only { "READ-ONLY" } else { "READ-WRITE" };
    r.push_str(&format!("{tag} OK [{mode}] {name} completed\r\n"));
    (r.into_bytes(), false)
}

// ---------------------------------------------------------------------------------------------
// Sets, dates, SEARCH
// ---------------------------------------------------------------------------------------------

/// Whether `n` is in the set, `*` being `max` (the largest number in use). Nothing is in a set
/// when there is no number in use.
pub fn in_set(set: &str, n: u32, max: u32) -> bool {
    ParsedSet::parse(set).contains(n, max)
}

/// A set read once: each piece a range whose ends are a number or `*` (`None`), a single number
/// being a range of one. A piece that is not a number, a `*` or a range of them names nothing.
#[derive(Clone, Debug)]
pub struct ParsedSet(Vec<(Option<u32>, Option<u32>)>);

impl ParsedSet {
    pub fn parse(set: &str) -> ParsedSet {
        let end = |s: &str| -> Result<Option<u32>, ()> {
            if s == "*" {
                Ok(None)
            } else {
                s.parse().map(Some).map_err(|_| ())
            }
        };
        let mut pieces = Vec::new();
        for piece in set.split(',') {
            match piece.split_once(':') {
                Some((a, b)) => {
                    if let (Ok(a), Ok(b)) = (end(a), end(b)) {
                        pieces.push((a, b));
                    }
                }
                None => {
                    if let Ok(a) = end(piece) {
                        pieces.push((a, a));
                    }
                }
            }
        }
        ParsedSet(pieces)
    }

    /// Each piece as an inclusive range, `*` being `max`; nothing when no number is in use.
    pub fn ranges(&self, max: u32) -> Vec<(u32, u32)> {
        if max == 0 {
            return Vec::new();
        }
        self.0
            .iter()
            .map(|(a, b)| {
                let (a, b) = (a.unwrap_or(max), b.unwrap_or(max));
                (a.min(b), a.max(b))
            })
            .collect()
    }

    pub fn contains(&self, n: u32, max: u32) -> bool {
        self.ranges(max).iter().any(|(a, b)| (*a..=*b).contains(&n))
    }
}

/// The places (from 0) of the messages a set names, by UID or by sequence number, in ascending
/// order, each once; `messages` in ascending UID order.
fn named(set: &ParsedSet, messages: &[Msg], by_uid: bool) -> Vec<usize> {
    let mut out = Vec::new();
    if by_uid {
        let max = messages.last().map(|m| m.uid).unwrap_or(0);
        for (a, b) in set.ranges(max) {
            let from = messages.partition_point(|m| m.uid < a);
            let to = messages.partition_point(|m| m.uid <= b);
            out.extend(from..to);
        }
    } else {
        let count = messages.len() as u32;
        for (a, b) in set.ranges(count) {
            let from = a.max(1) as usize - 1;
            let to = (b.min(count)) as usize;
            if from < to {
                out.extend(from..to);
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

fn is_set(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit() || c == ':' || c == ',' || c == '*')
}

/// An IMAP date, `26-Oct-2026` or `6-Oct-2026`.
pub fn imap_date(s: &str) -> Option<NaiveDate> {
    let mut it = s.split('-');
    let (d, m, y) = (it.next()?, it.next()?, it.next()?);
    let months = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
    let m = months.iter().position(|x| x.eq_ignore_ascii_case(m))? as u32 + 1;
    NaiveDate::from_ymd_opt(y.parse().ok()?, m, d.parse().ok()?)
}

enum Key {
    All,
    Flag(&'static str, bool),
    Since(NaiveDate),
    Before(NaiveDate),
    On(NaiveDate),
    Uid(ParsedSet),
    Seq(ParsedSet),
    Larger(usize),
    Smaller(usize),
    Contains(String),
    Not(Box<Key>),
    Or(Box<Key>, Box<Key>),
    And(Vec<Key>),
}

fn parse_keys(toks: &[Tok]) -> Result<Key, String> {
    let mut i = 0;
    let mut keys = Vec::new();
    while i < toks.len() {
        keys.push(parse_key(toks, &mut i)?);
    }
    Ok(Key::And(keys))
}

fn parse_key(toks: &[Tok], i: &mut usize) -> Result<Key, String> {
    let t = toks.get(*i).ok_or("a search key is missing")?;
    *i += 1;
    let arg = |i: &mut usize| -> Result<String, String> {
        let a = toks.get(*i).and_then(|t| t.text()).ok_or("a search key's argument is missing")?;
        *i += 1;
        Ok(a.to_string())
    };
    let s = match t {
        Tok::List(l) => return parse_keys(l),
        Tok::Str(s) => return Err(format!("a string where a search key was expected: {s}")),
        Tok::Atom(s) => s.to_ascii_uppercase(),
    };
    let date = |a: String| imap_date(&a).ok_or_else(|| format!("not a date: {a}"));
    Ok(match s.as_str() {
        "ALL" => Key::All,
        "CHARSET" => {
            arg(i)?;
            Key::All
        }
        "SEEN" => Key::Flag("\\Seen", true),
        "UNSEEN" => Key::Flag("\\Seen", false),
        "ANSWERED" => Key::Flag("\\Answered", true),
        "UNANSWERED" => Key::Flag("\\Answered", false),
        "DELETED" => Key::Flag("\\Deleted", true),
        "UNDELETED" => Key::Flag("\\Deleted", false),
        "FLAGGED" => Key::Flag("\\Flagged", true),
        "UNFLAGGED" => Key::Flag("\\Flagged", false),
        "DRAFT" => Key::Flag("\\Draft", true),
        "UNDRAFT" => Key::Flag("\\Draft", false),
        "SINCE" | "SENTSINCE" => Key::Since(date(arg(i)?)?),
        "BEFORE" | "SENTBEFORE" => Key::Before(date(arg(i)?)?),
        "ON" | "SENTON" => Key::On(date(arg(i)?)?),
        "UID" => Key::Uid(ParsedSet::parse(&arg(i)?)),
        "LARGER" => Key::Larger(arg(i)?.parse().map_err(|_| "LARGER takes a number")?),
        "SMALLER" => Key::Smaller(arg(i)?.parse().map_err(|_| "SMALLER takes a number")?),
        "SUBJECT" | "FROM" | "TO" | "CC" | "BCC" | "BODY" | "TEXT" => Key::Contains(arg(i)?),
        "HEADER" => {
            arg(i)?;
            Key::Contains(arg(i)?)
        }
        "NOT" => Key::Not(Box::new(parse_key(toks, i)?)),
        "OR" => {
            let a = parse_key(toks, i)?;
            let b = parse_key(toks, i)?;
            Key::Or(Box::new(a), Box::new(b))
        }
        _ if is_set(&s) => Key::Seq(ParsedSet::parse(&s)),
        other => return Err(format!("a search key this test server does not know: {other}")),
    })
}

fn matches(k: &Key, m: &Msg, seq: u32, mb: &Mailbox) -> bool {
    let max_uid = mb.messages.last().map(|m| m.uid).unwrap_or(0);
    let day = m.internal_date.date_naive();
    match k {
        Key::All => true,
        Key::Flag(f, want) => m.flags.contains(*f) == *want,
        Key::Since(d) => day >= *d,
        Key::Before(d) => day < *d,
        Key::On(d) => day == *d,
        Key::Uid(set) => set.contains(m.uid, max_uid),
        Key::Seq(set) => set.contains(seq, mb.messages.len() as u32),
        Key::Larger(n) => m.announced() > *n as u64,
        Key::Smaller(n) => m.announced() < *n as u64,
        Key::Contains(s) => {
            String::from_utf8_lossy(&m.raw).to_ascii_lowercase().contains(&s.to_ascii_lowercase())
        }
        Key::Not(k) => !matches(k, m, seq, mb),
        Key::Or(a, b) => matches(a, m, seq, mb) || matches(b, m, seq, mb),
        Key::And(ks) => ks.iter().all(|k| matches(k, m, seq, mb)),
    }
}

fn search(state: &Mutex<State>, conn: &Conn, tag: &str, by_uid: bool, args: &[Tok]) -> (Vec<u8>, bool) {
    let Some((open, _)) = &conn.open else {
        return (format!("{tag} NO no mailbox is open\r\n").into_bytes(), false);
    };
    let key = match parse_keys(args) {
        Ok(k) => k,
        Err(e) => return (format!("{tag} BAD {e}\r\n").into_bytes(), false),
    };
    let st = state.lock().unwrap();
    let mb = st.users[conn.user.as_ref().unwrap()].mailboxes.iter().find(|m| &m.name == open).unwrap();
    let found: Vec<String> = mb
        .messages
        .iter()
        .enumerate()
        .filter(|(i, m)| matches(&key, m, *i as u32 + 1, mb))
        .map(|(i, m)| if by_uid { m.uid.to_string() } else { (i + 1).to_string() })
        .collect();
    let mut r = String::from("* SEARCH");
    for f in found {
        r.push(' ');
        r.push_str(&f);
    }
    r.push_str(&format!("\r\n{tag} OK SEARCH completed\r\n"));
    (r.into_bytes(), false)
}

// ---------------------------------------------------------------------------------------------
// FETCH
// ---------------------------------------------------------------------------------------------

fn split_message(raw: &[u8]) -> (&[u8], &[u8]) {
    match raw.windows(4).position(|w| w == b"\r\n\r\n") {
        Some(p) => (&raw[..p + 4], &raw[p + 4..]),
        None => (raw, &[]),
    }
}

/// The header lines (with their continuations) whose names are in `names`, or not in them.
fn header_fields(header: &[u8], names: &[String], keep: bool) -> Vec<u8> {
    let text = String::from_utf8_lossy(header);
    let mut out = String::new();
    let mut take = false;
    for line in text.split_inclusive("\r\n") {
        if line == "\r\n" {
            break;
        }
        if !line.starts_with(' ') && !line.starts_with('\t') {
            let name = line.split(':').next().unwrap_or("").trim();
            take = names.iter().any(|n| n.eq_ignore_ascii_case(name)) == keep;
        }
        if take {
            out.push_str(line);
        }
    }
    out.push_str("\r\n");
    out.into_bytes()
}

/// A body section's bytes, or `None` for a section this server does not serve.
fn section_bytes(raw: &[u8], section: &str) -> Option<Vec<u8>> {
    let (header, text) = split_message(raw);
    let up = section.to_ascii_uppercase();
    let names = |s: &str| -> Vec<String> {
        tokenize(s)
            .ok()
            .and_then(|t| match t.into_iter().next() {
                Some(Tok::List(l)) => Some(l.iter().filter_map(|x| x.text().map(String::from)).collect()),
                _ => None,
            })
            .unwrap_or_default()
    };
    if up.is_empty() {
        Some(raw.to_vec())
    } else if up == "HEADER" {
        Some(header.to_vec())
    } else if up == "TEXT" || up == "1" {
        Some(text.to_vec())
    } else if let Some(rest) = up.strip_prefix("HEADER.FIELDS.NOT") {
        Some(header_fields(header, &names(rest.trim()), false))
    } else if let Some(rest) = up.strip_prefix("HEADER.FIELDS") {
        Some(header_fields(header, &names(rest.trim()), true))
    } else {
        None
    }
}

fn bodystructure(raw: &[u8]) -> String {
    let (_, text) = split_message(raw);
    let lines = text.split(|b| *b == b'\n').count().saturating_sub(1);
    format!("(\"TEXT\" \"PLAIN\" (\"CHARSET\" \"UTF-8\") NIL NIL \"7BIT\" {} {})", text.len(), lines)
}

enum Item {
    Uid,
    Flags,
    InternalDate,
    Size,
    Structure(&'static str),
    Envelope,
    /// A body section: the name it is answered by, the section, a partial `<o.n>`, and whether it
    /// sets `\Seen` in a read-write mailbox.
    Body { answered_as: String, section: Option<String>, partial: Option<(usize, usize)>, sets_seen: bool },
}

fn parse_items(items: &[String]) -> Result<Vec<Item>, String> {
    let mut out = Vec::new();
    for it in items {
        let up = it.to_ascii_uppercase();
        match up.as_str() {
            "UID" => out.push(Item::Uid),
            "FLAGS" => out.push(Item::Flags),
            "INTERNALDATE" => out.push(Item::InternalDate),
            "RFC822.SIZE" => out.push(Item::Size),
            "BODYSTRUCTURE" => out.push(Item::Structure("BODYSTRUCTURE")),
            "BODY" => out.push(Item::Structure("BODY")),
            "FAST" => out.extend([Item::Flags, Item::InternalDate, Item::Size]),
            "ENVELOPE" => out.push(Item::Envelope),
            "ALL" => out.extend([Item::Flags, Item::InternalDate, Item::Size, Item::Envelope]),
            "FULL" => out.extend([Item::Flags, Item::InternalDate, Item::Size, Item::Envelope, Item::Structure("BODY")]),
            "RFC822" => out.push(Item::Body { answered_as: "RFC822".into(), section: Some(String::new()), partial: None, sets_seen: true }),
            "RFC822.HEADER" => out.push(Item::Body {
                answered_as: "RFC822.HEADER".into(),
                section: Some("HEADER".into()),
                partial: None,
                sets_seen: false,
            }),
            "RFC822.TEXT" => out.push(Item::Body {
                answered_as: "RFC822.TEXT".into(),
                section: Some("TEXT".into()),
                partial: None,
                sets_seen: true,
            }),
            _ if up.starts_with("BODY[") || up.starts_with("BODY.PEEK[") => {
                let peek = up.starts_with("BODY.PEEK[");
                let open = it.find('[').unwrap();
                let close = it.rfind(']').ok_or_else(|| format!("an unclosed section: {it}"))?;
                let section = it[open + 1..close].to_string();
                let tail = &it[close + 1..];
                let partial = if tail.is_empty() {
                    None
                } else {
                    let inner = tail.strip_prefix('<').and_then(|t| t.strip_suffix('>')).ok_or("a bad partial")?;
                    let (o, n) = inner.split_once('.').ok_or("a bad partial")?;
                    Some((o.parse().map_err(|_| "a bad partial")?, n.parse().map_err(|_| "a bad partial")?))
                };
                out.push(Item::Body {
                    answered_as: format!("BODY[{}]", section.to_ascii_uppercase()),
                    section: Some(section),
                    partial,
                    sets_seen: !peek,
                });
            }
            other => return Err(format!("a fetch item this test server does not serve: {other}")),
        }
    }
    Ok(out)
}

/// The message's envelope (RFC 3501, §7.4.2), from its headers; the tests' mails have one sender
/// and one recipient, written `Name <local@domain>` or `local@domain`.
fn envelope(raw: &[u8]) -> String {
    let (header, _) = split_message(raw);
    let text = String::from_utf8_lossy(header);
    let field = |name: &str| -> Option<String> {
        text.split("\r\n")
            .find(|l| l.len() > name.len() && l[..name.len()].eq_ignore_ascii_case(name) && l[name.len()..].starts_with(':'))
            .map(|l| l[name.len() + 1..].trim().to_string())
    };
    let q = |v: Option<String>| match v {
        Some(s) => format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")),
        None => "NIL".into(),
    };
    let addr = |v: Option<String>| match v {
        None => "NIL".to_string(),
        Some(s) => {
            let (name, spec) = match (s.find('<'), s.rfind('>')) {
                (Some(a), Some(b)) if a < b => (Some(s[..a].trim().trim_matches('"').to_string()), s[a + 1..b].to_string()),
                _ => (None, s.clone()),
            };
            let (local, domain) = spec.split_once('@').unwrap_or((spec.as_str(), ""));
            format!("(({} NIL {} {}))", q(name.filter(|n| !n.is_empty())), q(Some(local.into())), q(Some(domain.into())))
        }
    };
    let from = addr(field("From"));
    format!(
        "({} {} {} {} {} {} NIL NIL {} {})",
        q(field("Date")),
        q(field("Subject")),
        from,
        from,
        from,
        addr(field("To")),
        q(field("In-Reply-To")),
        q(field("Message-ID")),
    )
}

fn flags_text(f: &BTreeSet<String>) -> String {
    format!("FLAGS ({})", f.iter().cloned().collect::<Vec<_>>().join(" "))
}

fn fetch(state: &Mutex<State>, conn: &Conn, tag: &str, by_uid: bool, args: &[Tok], raw_cmd: &str) -> (Vec<u8>, bool) {
    let Some((open, read_only)) = conn.open.clone() else {
        return (format!("{tag} NO no mailbox is open\r\n").into_bytes(), false);
    };
    let Some(set) = args.first().and_then(|t| t.text()).map(String::from) else {
        return (format!("{tag} BAD FETCH takes a set\r\n").into_bytes(), false);
    };
    if args.len() > 2 {
        return (format!("{tag} BAD fetch modifiers are not offered by this test server\r\n").into_bytes(), false);
    }
    let items = match parse_items(&fetch_items(args)) {
        Ok(i) => i,
        Err(e) => return (format!("{tag} BAD {e}\r\n").into_bytes(), false),
    };
    let user = conn.user.clone().unwrap();
    let mut st = state.lock().unwrap();
    let st = &mut *st;
    let mb = st.users.get_mut(&user).unwrap().mailboxes.iter_mut().find(|m| m.name == open).unwrap();
    let (validity, mbname) = (mb.uid_validity, mb.name.clone());
    let hits = named(&ParsedSet::parse(&set), &mb.messages, by_uid);
    let mut out: Vec<u8> = Vec::new();
    for i in hits {
        let m = &mut mb.messages[i];
        let seq = i as u32 + 1;
        let mut parts: Vec<Vec<u8>> = Vec::new();
        let mut flags_given = false;
        if by_uid {
            parts.push(format!("UID {}", m.uid).into_bytes());
        }
        let mut seen_now = false;
        for it in &items {
            match it {
                Item::Uid => {
                    if !by_uid {
                        parts.push(format!("UID {}", m.uid).into_bytes());
                    }
                }
                Item::Flags => {
                    flags_given = true;
                    parts.push(flags_text(&m.flags).into_bytes());
                }
                Item::InternalDate if m.internal_date_withheld => {}
                Item::InternalDate => parts.push(
                    format!("INTERNALDATE \"{}\"", m.internal_date.format("%d-%b-%Y %H:%M:%S +0000")).into_bytes(),
                ),
                Item::Size => parts.push(format!("RFC822.SIZE {}", m.announced()).into_bytes()),
                Item::Structure(n) => parts.push(
                    format!("{n} {}", m.bodystructure.clone().unwrap_or_else(|| bodystructure(&m.raw))).into_bytes(),
                ),
                Item::Envelope => parts.push(format!("ENVELOPE {}", envelope(&m.raw)).into_bytes()),
                Item::Body { answered_as, section, partial, sets_seen } => {
                    let sec = section.clone().unwrap_or_default();
                    let Some(mut bytes) = section_bytes(&m.raw, &sec) else {
                        return (format!("{tag} BAD a section this test server does not serve: {sec}\r\n").into_bytes(), false);
                    };
                    let mut name = answered_as.clone();
                    if let Some((o, n)) = partial {
                        let o = (*o).min(bytes.len());
                        let end = (o + n).min(bytes.len());
                        bytes = bytes[o..end].to_vec();
                        name.push_str(&format!("<{o}>"));
                    }
                    let mut p = format!("{name} {{{}}}\r\n", bytes.len()).into_bytes();
                    p.extend_from_slice(&bytes);
                    parts.push(p);
                    st.served.push(Served {
                        user: user.clone(),
                        mailbox: mbname.clone(),
                        uid_validity: validity,
                        uid: m.uid,
                        section: name,
                        raw: m.raw.clone(),
                    });
                    if *sets_seen && !read_only && !m.flags.contains("\\Seen") {
                        let before = m.flags.clone();
                        m.flags.insert("\\Seen".into());
                        st.flag_changes.push(FlagChange {
                            user: user.clone(),
                            mailbox: mbname.clone(),
                            uid: m.uid,
                            before,
                            after: m.flags.clone(),
                            by: raw_cmd.to_string(),
                        });
                        seen_now = true;
                    }
                }
            }
        }
        if seen_now && !flags_given {
            parts.push(flags_text(&m.flags).into_bytes());
        }
        out.extend(format!("* {seq} FETCH (").into_bytes());
        for (k, p) in parts.iter().enumerate() {
            if k > 0 {
                out.push(b' ');
            }
            out.extend_from_slice(p);
        }
        out.extend(b")\r\n");
    }
    out.extend(format!("{tag} OK FETCH completed\r\n").into_bytes());
    (out, false)
}

// ---------------------------------------------------------------------------------------------
// STORE: refused in a read-only mailbox, done in a read-write one
// ---------------------------------------------------------------------------------------------

fn store(state: &Mutex<State>, conn: &Conn, tag: &str, by_uid: bool, args: &[Tok], raw_cmd: &str) -> (Vec<u8>, bool) {
    let Some((open, read_only)) = conn.open.clone() else {
        return (format!("{tag} NO no mailbox is open\r\n").into_bytes(), false);
    };
    if read_only {
        return (format!("{tag} NO [READ-ONLY] the mailbox is read-only\r\n").into_bytes(), false);
    }
    let (Some(set), Some(op)) = (args.first().and_then(|t| t.text()), args.get(1).and_then(|t| t.text())) else {
        return (format!("{tag} BAD STORE takes a set, an operation and flags\r\n").into_bytes(), false);
    };
    let flags: Vec<String> = match args.get(2) {
        Some(Tok::List(l)) => l.iter().filter_map(|t| t.text().map(String::from)).collect(),
        Some(t) => t.text().map(|s| vec![s.to_string()]).unwrap_or_default(),
        None => Vec::new(),
    };
    let op = op.to_ascii_uppercase();
    let silent = op.ends_with(".SILENT");
    let user = conn.user.clone().unwrap();
    let mut st = state.lock().unwrap();
    let st = &mut *st;
    let mb = st.users.get_mut(&user).unwrap().mailboxes.iter_mut().find(|m| m.name == open).unwrap();
    let max_uid = mb.messages.last().map(|m| m.uid).unwrap_or(0);
    let count = mb.messages.len() as u32;
    let mbname = mb.name.clone();
    let mut out = Vec::new();
    for (i, m) in mb.messages.iter_mut().enumerate() {
        let seq = i as u32 + 1;
        let hit = if by_uid { in_set(set, m.uid, max_uid) } else { in_set(set, seq, count) };
        if !hit {
            continue;
        }
        let before = m.flags.clone();
        if op.starts_with('+') {
            m.flags.extend(flags.iter().cloned());
        } else if op.starts_with('-') {
            for f in &flags {
                m.flags.remove(f);
            }
        } else {
            m.flags = flags.iter().cloned().collect();
        }
        if m.flags != before {
            st.flag_changes.push(FlagChange {
                user: user.clone(),
                mailbox: mbname.clone(),
                uid: m.uid,
                before,
                after: m.flags.clone(),
                by: raw_cmd.to_string(),
            });
        }
        if !silent {
            out.extend(format!("* {seq} FETCH (UID {} {})\r\n", m.uid, flags_text(&m.flags)).into_bytes());
        }
    }
    out.extend(format!("{tag} OK STORE completed\r\n").into_bytes());
    (out, false)
}
