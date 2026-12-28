//! Sending mail (spec ch. 13, C-SEND): what she writes, the message Sovereign builds from it, what the
//! store keeps of a message sent, and what « Reply » fills.
//!
//! Every byte of a message is written here: its headers are Sovereign's and only those the contract
//! lists (SN5), its body plain text in UTF-8, nothing of the device in it. A reply takes from the
//! message it answers only its sender's address and the ids that thread it (SN7).

use std::fmt;

use base64::Engine;
use chrono::{DateTime, Utc};

use super::address;
use super::fields;
use super::{
    associated, identity, message_subject, seal, sender_address, thread_ids, write_atomic, written_at, AccountId, Inner,
    Kept, MailStore, MailStoreError, MessageIdentity, Scanned, Sender, VERDICT_RULE,
};
use crate::gate::Refusal;

/// A message she writes: « To » and « Cc » as she wrote them (lists of addresses), the subject and
/// the body as plain text, and the stored message a reply answers.
#[derive(Clone, Debug)]
pub struct OutgoingMail {
    pub to: String,
    pub cc: String,
    pub subject: String,
    pub body: String,
    pub replying_to: Option<MessageIdentity>,
}

/// A message the server accepted: the identity it is stored under (SN8).
#[derive(Clone, Debug)]
pub struct Sent {
    pub identity: MessageIdentity,
    /// Every entry of its sharing ledger was written (SN8). When one could not be, the message has
    /// left all the same, and the host says so (SN9).
    pub ledger_written: bool,
}

/// Why a message was not sent (SN3, SN5, SN9). The host says each in its own words; nothing of the
/// server's answer or of the library's notation is in it, but the address a server refused.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum SendFailure {
    /// The gate refused the connection.
    Gate(Refusal),
    /// The account's provider derives no submission server: it reads, it does not send.
    CannotSendFromThisAccount,
    /// An address of « To » or « Cc » the parser does not read whole, as she wrote it; empty when
    /// the message names no recipient at all.
    Address(String),
    /// More than [`MAX_RECIPIENTS`] recipients in all.
    TooManyRecipients,
    /// The server refused the account's login.
    LoginRefused,
    /// The server refused this recipient, as it was given: nothing was sent to anyone.
    RecipientRefused(String),
    /// Any other refusal: the message was not sent.
    NotSent,
    /// The server's last answer did not come: the message may have been sent.
    MayNotHaveBeenSent,
}

impl fmt::Display for SendFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SendFailure::Gate(r) => write!(f, "{r}"),
            SendFailure::CannotSendFromThisAccount => f.write_str("sending from this account is not available"),
            SendFailure::Address(a) if a.is_empty() => f.write_str("the message names no recipient"),
            SendFailure::Address(a) => write!(f, "not an address: {a}"),
            SendFailure::TooManyRecipients => write!(f, "more than {MAX_RECIPIENTS} recipients"),
            SendFailure::LoginRefused => f.write_str("the server refused the login"),
            SendFailure::RecipientRefused(a) => write!(f, "the server refused the recipient {a}"),
            SendFailure::NotSent => f.write_str("the message was not sent"),
            SendFailure::MayNotHaveBeenSent => f.write_str("the message may not have been sent"),
        }
    }
}

/// The most recipients a message names, « To » and « Cc » together (SN5).
pub const MAX_RECIPIENTS: usize = 100;

/// The most ids a reply's `References` holds (SN7).
const MAX_REPLY_REFERENCES: usize = 100;

/// The longest id taken from a message replied to; a longer one threads nothing.
const MAX_ID_LEN: usize = 250;

/// The longest subject written as it is; a longer one, or one outside ASCII, is written in encoded
/// words, so that no line of the header passes the standard's length.
const PLAIN_SUBJECT_MAX: usize = 900;

/// A message's recipients, each address once, read and counted (SN5).
#[derive(Clone, Debug)]
pub(crate) struct Recipients {
    pub(crate) to: Vec<String>,
    pub(crate) cc: Vec<String>,
}

impl Recipients {
    /// Every recipient, « To » first: the envelope's.
    pub(crate) fn all(&self) -> impl Iterator<Item = &String> {
        self.to.iter().chain(self.cc.iter())
    }
}

/// Reads « To » and « Cc » as she wrote them: each address read whole, or the message is refused,
/// naming it; an address given twice kept once (« To » first); at most [`MAX_RECIPIENTS`].
pub(crate) fn recipients(mail: &OutgoingMail) -> Result<Recipients, SendFailure> {
    let to = address::written_addresses(&mail.to).map_err(SendFailure::Address)?;
    let cc = address::written_addresses(&mail.cc).map_err(SendFailure::Address)?;
    let mut seen = std::collections::HashSet::new();
    let mut once = |list: Vec<String>| list.into_iter().filter(|a| seen.insert(a.clone())).collect::<Vec<_>>();
    let r = Recipients { to: once(to), cc: once(cc) };
    let count = r.to.len() + r.cc.len();
    if count == 0 {
        return Err(SendFailure::Address(String::new()));
    }
    if count > MAX_RECIPIENTS {
        return Err(SendFailure::TooManyRecipients);
    }
    Ok(r)
}

/// Her recipients as the compose window asks about them (SN6): each address once, « To » first,
/// with the mailbox as she wrote it, read and counted as [`recipients`] reads them.
pub fn recipients_as_written(mail: &OutgoingMail) -> Result<Vec<(String, String)>, SendFailure> {
    recipients(mail)?;
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for field in [&mail.to, &mail.cc] {
        for (written, a) in address::written_mailboxes(field).map_err(SendFailure::Address)? {
            if seen.insert(a.clone()) {
                out.push((written, a));
            }
        }
    }
    Ok(out)
}

/// What threads a reply (SN7): the id of the message it answers, when it has one, and that
/// message's references followed by its id, at most [`MAX_REPLY_REFERENCES`], the oldest dropped.
#[derive(Clone, Debug, Default)]
pub(crate) struct Threading {
    pub(crate) in_reply_to: Option<String>,
    pub(crate) references: Vec<String>,
}

/// The ids written between angle brackets in a field's value, in order.
fn bracketed(v: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = v;
    while let Some(a) = rest.find('<') {
        let Some(b) = rest[a + 1..].find('>') else { break };
        out.push(rest[a + 1..a + 1 + b].trim().to_string());
        rest = &rest[a + 1 + b + 1..];
    }
    out
}

/// An id a stranger wrote, fit to be written back in her reply's header: no space, no control
/// character, no bracket, and not too long. Another threads nothing.
fn fit_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= MAX_ID_LEN && id.chars().all(|c| c.is_ascii_graphic() && c != '<' && c != '>')
}

/// A message's threading for a reply to it, read from its original within CM8's bounds.
pub(crate) fn threading_of(raw: &[u8]) -> Threading {
    let top = fields::top(raw);
    let id = top.within("Message-ID").and_then(|v| bracketed(v).into_iter().next()).filter(|i| fit_id(i));
    let mut references: Vec<String> = top
        .references()
        .map(|v| bracketed(&v).into_iter().take(fields::MAX_REFERENCES).filter(|i| fit_id(i)).collect())
        .unwrap_or_default();
    if let Some(i) = &id {
        references.push(i.clone());
    }
    if references.len() > MAX_REPLY_REFERENCES {
        references.drain(..references.len() - MAX_REPLY_REFERENCES);
    }
    Threading { in_reply_to: id, references }
}

/// The subject on one line: each line end a space (SN5).
pub(crate) fn one_line(subject: &str) -> String {
    subject.replace("\r\n", " ").replace(['\r', '\n'], " ")
}

/// A header's value written in encoded words (RFC 2047), in UTF-8, folded between words.
fn encoded_words(text: &str) -> String {
    // Each word's text at most 45 bytes, so that the word fits a line; cut between characters.
    let mut words = Vec::new();
    let mut chunk = String::new();
    for c in text.chars() {
        if chunk.len() + c.len_utf8() > 45 {
            words.push(std::mem::take(&mut chunk));
        }
        chunk.push(c);
    }
    if !chunk.is_empty() {
        words.push(chunk);
    }
    words
        .iter()
        .map(|w| format!("=?utf-8?B?{}?=", base64::engine::general_purpose::STANDARD.encode(w.as_bytes())))
        .collect::<Vec<_>>()
        .join("\r\n ")
}

/// The subject as the header carries it: as written when it is short plain ASCII that no reader
/// could take for an encoded word, in encoded words otherwise.
fn subject_field(subject: &str) -> String {
    let plain = subject.is_ascii()
        && subject.len() <= PLAIN_SUBJECT_MAX
        && !subject.contains("=?")
        && subject.chars().all(|c| c == '\t' || !c.is_ascii_control());
    if plain {
        subject.to_string()
    } else {
        encoded_words(subject)
    }
}

/// The body's text with every line end CRLF (SN5).
pub(crate) fn crlf(body: &str) -> String {
    body.replace("\r\n", "\n").replace('\r', "\n").replace('\n', "\r\n")
}

/// A list of addresses as a header's value, one a line.
fn address_field(list: &[String]) -> String {
    list.join(",\r\n ")
}

/// The body's text in quoted-printable (RFC 2045, 6.7): ASCII, its lines at most 76 characters, and
/// her words still readable in the message as kept. A line that starts with « From » has its first
/// letter encoded, so that no mailbox along the way takes it for a separator.
fn quoted_printable(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 8);
    for (n, line) in text.split("\r\n").enumerate() {
        if n > 0 {
            out.push_str("\r\n");
        }
        let bytes = line.as_bytes();
        let mut col = 0;
        for (i, &b) in bytes.iter().enumerate() {
            let blank = b == b' ' || b == b'\t';
            let plain = (blank && i + 1 < bytes.len()) || ((33..=126).contains(&b) && b != b'=');
            let from = i == 0 && line.starts_with("From ");
            let piece = if plain && !from { (b as char).to_string() } else { format!("={b:02X}") };
            if col + piece.len() > 75 {
                out.push_str("=\r\n");
                col = 0;
            }
            out.push_str(&piece);
            col += piece.len();
        }
    }
    out
}

/// The message Sovereign sends (SN5): from the account's address, to her recipients, with her subject
/// on one line and her body in UTF-8, dated `now`, its id made on `domain`; these headers and no
/// other. The body goes in quoted-printable, so that the whole message is ASCII and its lines short.
pub(crate) fn build_message(
    from: &str,
    recipients: &Recipients,
    subject: &str,
    body: &str,
    threading: &Threading,
    domain: &str,
    now: DateTime<Utc>,
) -> Vec<u8> {
    let mut out = String::new();
    out.push_str(&format!("Date: {}\r\n", now.to_rfc2822()));
    out.push_str(&format!("From: {from}\r\n"));
    out.push_str(&format!("To: {}\r\n", address_field(&recipients.to)));
    if !recipients.cc.is_empty() {
        out.push_str(&format!("Cc: {}\r\n", address_field(&recipients.cc)));
    }
    out.push_str(&format!("Subject: {}\r\n", subject_field(&one_line(subject))));
    // An id no other message has: random, made on her address's domain, never on the machine's name.
    out.push_str(&format!("Message-ID: <{}@{domain}>\r\n", uuid::Uuid::new_v4().simple()));
    if let Some(id) = &threading.in_reply_to {
        out.push_str(&format!("In-Reply-To: <{id}>\r\n"));
    }
    if !threading.references.is_empty() {
        let refs: Vec<String> = threading.references.iter().map(|r| format!("<{r}>")).collect();
        out.push_str(&format!("References: {}\r\n", refs.join("\r\n ")));
    }
    out.push_str("MIME-Version: 1.0\r\n");
    out.push_str("Content-Type: text/plain; charset=utf-8\r\n");
    out.push_str("Content-Transfer-Encoding: quoted-printable\r\n");
    out.push_str("\r\n");
    out.push_str(&quoted_printable(&crlf(body)));
    out.push_str("\r\n");
    out.into_bytes()
}

/// A message's scan for the ledger and the store, once it left (SN8): its subject's and its body's
/// tokenised forms, and the whole scan.
pub(crate) async fn scan_message_for_send(
    identity: &[u8],
    raw: &[u8],
    ingest: Option<&dyn crate::pii_hook::MailIngestHook>,
) -> (super::StoredBody, super::StoredBody, Scanned) {
    let s = super::scan_message(identity, raw, ingest).await;
    (s.subject.clone(), s.body.clone(), s)
}

impl MailStore {
    /// What « Reply » fills for a message the store holds (SN7): « To » the address it is shown
    /// from, never its `Reply-To` (for her own message, the recipients of its `To`, her own address
    /// left out); « Cc » and the body empty; the subject with « Re: » in front unless it starts with
    /// « re: » in any case. `None` for a message it does not hold, or whose original cannot be read.
    pub fn reply(&self, identity: &MessageIdentity) -> Option<OutgoingMail> {
        let (hers, claimed, account) = {
            let inner = self.0.lock().unwrap();
            let k = inner.messages.get(identity)?;
            (k.sender == Sender::Hers, k.claimed.clone(), k.account.clone())
        };
        let raw = self.original(identity).ok()?;
        let to = if hers {
            let own = account.login();
            address::field_addresses(&raw, "To").into_iter().filter(|a| a.to_lowercase() != own).collect::<Vec<_>>().join(", ")
        } else {
            claimed.unwrap_or_default()
        };
        let theirs = message_subject(&raw).unwrap_or_default();
        let subject = if theirs.to_lowercase().starts_with("re:") {
            theirs
        } else if theirs.is_empty() {
            "Re:".to_string()
        } else {
            format!("Re: {theirs}")
        };
        Some(OutgoingMail { to, cc: String::new(), subject, body: String::new(), replying_to: Some(identity.clone()) })
    }

    /// Whether this persona's mail holds a message from `address` or to it, any account (SN6: an
    /// address « new to her » holds none). Compared without case.
    pub fn knows_address(&self, address: &str) -> bool {
        let address = address.to_lowercase();
        let inner = self.0.lock().unwrap();
        inner.contacts.values().any(|a| a.to_lowercase() == address)
            || inner.messages.values().any(|k| {
                k.claimed.as_deref().is_some_and(|c| c.to_lowercase() == address) || k.recipients.iter().any(|r| r.to_lowercase() == address)
            })
    }

    /// The threading of a reply to a message the store holds; nothing when it holds none or cannot
    /// read its original.
    pub(crate) fn threading(&self, identity: &MessageIdentity) -> Option<Threading> {
        self.original(identity).ok().map(|raw| threading_of(&raw))
    }

    /// Keeps a message the server accepted (SN8): sealed as a received message is (CM10), with the
    /// body its persona's ingest gave, shown at once as hers and counted from `now` (CM18), in the
    /// conversation its ids name (CM16). Its identity is that of the bytes the server accepted.
    pub(crate) fn keep_sent(&self, account: &AccountId, raw: &[u8], scanned: Scanned, now: DateTime<Utc>) -> Result<MessageIdentity, MailStoreError> {
        let mut inner = self.0.lock().unwrap();
        std::fs::create_dir_all(&inner.dir)?;
        let id = identity(&inner.identity_key, account, raw);
        if inner.messages.contains_key(&id) {
            return Ok(id);
        }
        // The original is written before the index names it.
        let name = id.file_name();
        let sealed = seal(&inner.seal_key, &associated(inner.persona, &name), raw)?;
        write_atomic(&inner.dir.join(&name), &sealed)?;
        let (message_id, answers) = thread_ids(raw);
        inner.messages.insert(
            id.clone(),
            Kept {
                account: account.clone(),
                folders: Default::default(),
                read_on_server: true,
                hidden: false,
                brought_back: false,
                hidden_by_her: false,
                claimed: sender_address(raw),
                received: Sender::Hers,
                sender: Sender::Hers,
                body: scanned.body,
                message_id,
                answers,
                received_at: Some(now),
                written_at: written_at(raw),
                recipients: address::recipient_addresses(raw),
                sent_by_her: true,
                read_here: true,
                subject: scanned.subject,
                attachment_names: scanned.names,
                unsafe_to_read: scanned.unsafe_to_read,
                rule: Some(VERDICT_RULE),
                kept_at_send: true,
            },
        );
        inner.save_index()?;
        Ok(id)
    }

    /// The messages kept at the send whose provider's copy took their place since the last call,
    /// each with the copy's identity: what she added to the first is to be moved to the second.
    pub(crate) fn take_replaced(&self) -> Vec<(MessageIdentity, MessageIdentity)> {
        std::mem::take(&mut self.0.lock().unwrap().replaced)
    }
}

impl AccountId {
    /// The account's login, in lower case: its address.
    pub(crate) fn login(&self) -> String {
        self.0.split_once('\n').map(|(_, l)| l.to_string()).unwrap_or_default()
    }
}

impl Inner {
    /// After an account's sync: each message kept at the send whose provider's copy a folder marked
    /// `\Sent` now holds, known by its `Message-ID`, gives that copy its place (SN8). The copy keeps
    /// what she did to the kept one on this device (hidden, read here); the kept one and its original
    /// go. A message elsewhere that carries the same id is its own message (CM7).
    pub(super) fn replace_kept_at_send(&mut self, account: &AccountId) -> Result<(), MailStoreError> {
        let copies: std::collections::HashMap<String, MessageIdentity> = self
            .messages
            .iter()
            .filter(|(_, k)| &k.account == account && !k.kept_at_send && k.sent_by_her)
            .filter_map(|(id, k)| k.message_id.clone().map(|m| (m, id.clone())))
            .collect();
        let kept: Vec<(MessageIdentity, String)> = self
            .messages
            .iter()
            .filter(|(_, k)| &k.account == account && k.kept_at_send)
            .filter_map(|(id, k)| k.message_id.clone().map(|m| (id.clone(), m)))
            .collect();
        for (old, mid) in kept {
            let Some(new) = copies.get(&mid) else { continue };
            let Some(gone) = self.messages.remove(&old) else { continue };
            if let Some(k) = self.messages.get_mut(new) {
                k.hidden_by_her |= gone.hidden_by_her;
                k.hidden = k.hidden_by_her;
                k.read_here |= gone.read_here;
            }
            match std::fs::remove_file(self.dir.join(old.file_name())) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
            self.replaced.push((old, new.clone()));
        }
        Ok(())
    }
}
