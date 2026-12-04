//! The persona's mail, as the engine keeps it (spec ch. 13, C-COMMS): each message's original,
//! whole and encrypted, under an identity computed from what it is (CM7); and a cursor per account
//! and per folder (CM6); where each message is and whether the server marks it read (CM2); who
//! sent it, as the provider judged it (CM14, CM24); and a line for each message too large to fetch
//! (CM8).

mod accounts;
mod additions;
pub(crate) mod address;
mod fields;
mod mime;
mod words;

pub use accounts::{CredentialsError, MailAccount, MailAccounts, MailCredentials, PasswordChoice};
pub use additions::{Additions, AdditionsError, Inbox, InboxEntry, MailAdditions, Nature};

pub use address::{known_provider, sender_address, sender_name, verdict, verdict_by, ProviderIdentifier, Verdict};
pub use words::reading_steps;
pub use mime::{attachment_bytes, html_to_text, line_in_place, links, message_text, Attachment, Body, Bound, MessageText, MAX_DECODED_SIZE, MAX_DEPTH, MAX_MESSAGE_SIZE, MAX_PARTS};

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, OsRng, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use sovereign_core::auth::PersonaKind;

use crate::config::EmailAccountConfig;

type HmacSha256 = Hmac<Sha256>;

/// An account: its IMAP server's name in the gate's one form (lower case, no final dot) and its
/// login in lower case, nothing else folded (dots and a `+` suffix stay as written). Not its
/// display name, its port, or anything about sending: the same on every device and in every
/// persona that adds it. Only the account's name is folded; the login is sent as she typed it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AccountId(String);

impl AccountId {
    pub fn of(config: &EmailAccountConfig) -> AccountId {
        let host = crate::gate::one_form(&config.imap_host);
        let login = config.username.to_lowercase();
        AccountId(format!("{host}\n{login}"))
    }
}

/// A message's identity: a keyed hash of its raw bytes as fetched, within its account, under a key
/// of the persona that her devices share (CM7). Nothing its sender chooses decides it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct MessageIdentity(Vec<u8>);

impl MessageIdentity {
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    fn file_name(&self) -> String {
        let hex: String = self.0.iter().map(|b| format!("{b:02x}")).collect();
        format!("m-{hex}.sealed")
    }
}

/// Where a folder's fetching stands: its `UIDVALIDITY`, and the last UID fetched (CM6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cursor {
    pub uid_validity: u32,
    pub last_uid: u32,
}

/// A message the persona's store keeps. Its original is read from its file when asked
/// ([`MailStore::original`]).
#[derive(Clone, Debug)]
pub struct StoredMessage {
    pub identity: MessageIdentity,
    pub account: AccountId,
    /// The folders it is in, as the server lists them.
    pub folders: BTreeSet<String>,
    /// The server marks it `\Seen`, as read at the last sync.
    pub read_on_server: bool,
    /// Hidden on this device: she hid it (CM3), or no fetched folder holds it any more (CM2) and
    /// she did not bring it back. A hidden message stays listed, its original kept.
    pub hidden: bool,
    pub sender: Sender,
    /// The date her server received it (`INTERNALDATE`), the earliest of its folders'; none when no
    /// folder's answer gave one. Never its `Date` header, which its sender writes (CM25).
    pub received_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Held in the folder marked `\Sent`: mail she sent, not a draft (CM18).
    pub sent_by_her: bool,
    /// The addresses its `To`, `Cc` and `Bcc` name, normalised (CM18).
    pub recipients: Vec<String>,
    /// She opened it on this device, which marks it read here only (CM2).
    pub read_here: bool,
    /// It cannot be read safely (CM8, v2.0.218): its walk reached a bound. Nothing of it reaches
    /// the assistant, and no document is made from it.
    pub unsafe_to_read: bool,
}

/// Who a message is from, as far as anyone can tell (CM24).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sender {
    /// Her own mail: held in the folder the server marks `\Sent`, or her drafts.
    Hers,
    /// A received message whose sender her provider verified, with its contact stub.
    Contact(ContactIdentity),
    /// A received message whose sender nobody verified, with the address it claims (none when its
    /// `From` holds no single address).
    NotVerified { address: Option<String> },
}

/// A contact's identity, derived from its normalised address under a key of the persona that her
/// devices share: the same on every device of hers, another in another persona (CM14).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ContactIdentity(Vec<u8>);

/// A contact stub the store derived from a verified sender's address.
#[derive(Clone, Debug)]
pub struct ContactStub {
    pub identity: ContactIdentity,
    /// Normalised: the domain in lower case, the local part as written.
    pub address: String,
}

/// A conversation's identity: derived from its first member's identity (itself keyed under the
/// persona's key), so it is the same on every device of the persona, kept across a reopening, and
/// another in another persona (CM15, CM16).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ConversationIdentity(Vec<u8>);

/// A conversation: messages a reply's claim links (CM16), every stored message in exactly one.
#[derive(Clone, Debug)]
pub struct Conversation {
    pub identity: ConversationIdentity,
    pub members: Vec<MessageIdentity>,
}

/// The body the store keeps for a message (CM10): its tokenised form, or « not scanned » until an
/// ingest answers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StoredBody {
    Tokenised(String),
    NotScanned,
    /// Its walk yields no text: scanned, with nothing to scan (CM10).
    NoText,
}

/// What one pass of the idle sweep did (spec ch. 09, SW1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MailSweepReport {
    /// The messages it analysed.
    pub analysed: Vec<MessageIdentity>,
    /// The messages it could not scan: still « not scanned », tried again by a later pass.
    pub failed: Vec<MessageIdentity>,
    /// More messages than the batch were « not scanned » when the pass began.
    pub remaining: bool,
}

impl Kept {
    /// Some part of it is still « not scanned » (CM10, CM19b).
    fn waiting(&self) -> bool {
        self.body == StoredBody::NotScanned || self.subject == StoredBody::NotScanned || self.attachment_names.contains(&StoredBody::NotScanned)
    }
}

/// The line a folder shows in place of a message too large to fetch (CM8): its size as the server
/// gives it, and its date.
#[derive(Clone, Debug)]
pub struct TooLarge {
    pub size: u64,
    pub date: chrono::DateTime<chrono::Utc>,
}

/// A message's original could not be read: its file is missing, or does not open with this
/// persona's key (altered, or not hers). The message stays listed; nothing is deleted for it.
#[derive(Clone, Debug)]
pub struct Unreadable {
    pub reason: String,
}

impl fmt::Display for Unreadable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "this message's original cannot be read: {}", self.reason)
    }
}

impl std::error::Error for Unreadable {}

/// Why the store could not do what was asked.
#[derive(Debug)]
pub enum MailStoreError {
    Io(std::io::Error),
    /// A file is not this persona's, or was altered.
    Unreadable(String),
}

impl fmt::Display for MailStoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MailStoreError::Io(e) => write!(f, "the mail store could not be written or read: {e}"),
            MailStoreError::Unreadable(what) => write!(f, "the mail store's {what} cannot be read with this persona's key"),
        }
    }
}

impl std::error::Error for MailStoreError {}

impl From<std::io::Error> for MailStoreError {
    fn from(e: std::io::Error) -> Self {
        MailStoreError::Io(e)
    }
}

/// One folder's messages by UID, each with whether the server marks it `\Seen`.
type PlaceRecord = (AccountId, String, Vec<(u32, MessageIdentity, bool)>);

#[derive(Default, Serialize, Deserialize)]
struct Index {
    /// (account, folder) → cursor.
    cursors: Vec<(AccountId, String, Cursor)>,
    /// Every message. The originals are in their own files.
    messages: Vec<KeptRecord>,
    /// Each fetched folder's messages by UID, with whether the server marks them `\Seen`.
    #[serde(default)]
    places: Vec<PlaceRecord>,
    /// Each folder's messages too large to fetch, by UID.
    #[serde(default)]
    too_large: Vec<(AccountId, String, u32, u64, i64)>,
    /// The contact stubs derived from verified senders.
    #[serde(default)]
    contacts: Vec<(ContactIdentity, String)>,
    /// The provider identifier each account's configuration names, at its last sync (CM24).
    #[serde(default)]
    providers: Vec<(AccountId, Option<String>)>,
}

#[derive(Serialize, Deserialize)]
struct KeptRecord {
    identity: MessageIdentity,
    account: AccountId,
    folders: BTreeSet<String>,
    #[serde(default)]
    read_on_server: bool,
    #[serde(default)]
    hidden: bool,
    #[serde(default)]
    brought_back: bool,
    #[serde(default)]
    hidden_by_her: bool,
    #[serde(default)]
    claimed: Option<String>,
    #[serde(default = "unknown_sender")]
    received: Sender,
    #[serde(default = "unknown_sender")]
    sender: Sender,
    #[serde(default = "not_scanned")]
    body: StoredBody,
    #[serde(default)]
    message_id: Option<String>,
    #[serde(default)]
    answers: Vec<String>,
    #[serde(default)]
    received_at: Option<chrono::DateTime<chrono::Utc>>,
    #[serde(default)]
    written_at: Option<chrono::DateTime<chrono::Utc>>,
    #[serde(default, alias = "to")]
    recipients: Vec<String>,
    #[serde(default)]
    sent_by_her: bool,
    #[serde(default)]
    read_here: bool,
    #[serde(default = "not_scanned")]
    subject: StoredBody,
    #[serde(default)]
    attachment_names: Vec<StoredBody>,
    #[serde(default)]
    unsafe_to_read: bool,
}

fn not_scanned() -> StoredBody {
    StoredBody::NotScanned
}

fn unknown_sender() -> Sender {
    Sender::NotVerified { address: None }
}

#[derive(Clone)]
struct Kept {
    account: AccountId,
    folders: BTreeSet<String>,
    read_on_server: bool,
    hidden: bool,
    /// She brought it back while no fetched folder held it: it stays shown until it moves again on
    /// the server (back into a fetched folder, then out of it).
    brought_back: bool,
    /// She hid it on this device (CM3): hidden whatever the server does, until she brings it back.
    hidden_by_her: bool,
    /// The address its `From` claims, normalised (CM14).
    claimed: Option<String>,
    /// The sender as received: the provider's verdict, computed from the original when fetched.
    received: Sender,
    /// The sender shown: hers where the server keeps her own mail, the received one otherwise.
    sender: Sender,
    /// Its tokenised body, written once at ingest, or « not scanned » (CM10).
    body: StoredBody,
    /// Its `Message-ID`, as its sender wrote it, and the ids its `In-Reply-To` and `References` name:
    /// a sender's claims, read only to thread for display (CM16).
    message_id: Option<String>,
    answers: Vec<String>,
    /// The date her server received it, the earliest of its folders' (CM25).
    received_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Its `Date` header: for her own mail, the date her client wrote, which places it in the
    /// inbox's window when the server gave no date (CM18).
    written_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The addresses its `To`, `Cc` and `Bcc` name, normalised: whom she addressed, for her own
    /// mail (CM18).
    recipients: Vec<String>,
    /// Held in the folder the server marks `\Sent` (or named so where none is marked): mail she
    /// sent, not a draft (CM18).
    sent_by_her: bool,
    /// She opened it on this device: read here only, nothing sent to the server (CM2).
    read_here: bool,
    /// Its subject and its attachments' names, tokenised beside the body (CM19b).
    subject: StoredBody,
    attachment_names: Vec<StoredBody>,
    /// Its walk reached a bound (CM8, v2.0.218).
    unsafe_to_read: bool,
}

/// One message a sync fetched: UID, raw bytes, `\Seen`, the date the server received it in that
/// folder (`INTERNALDATE`, none when not answered), and the body its ingest gave.
pub(crate) type Fetched = (u32, Vec<u8>, bool, Option<chrono::DateTime<chrono::Utc>>, Scanned);

/// What a message's scan gave (CM10, CM19b): its body, its subject and its attachments' names, each
/// tokenised, « not scanned », or with no text. A message is analysed as a whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Scanned {
    pub(crate) body: StoredBody,
    pub(crate) subject: StoredBody,
    pub(crate) names: Vec<StoredBody>,
    /// Its walk reached a bound: it cannot be read safely (CM8, v2.0.218).
    pub(crate) unsafe_to_read: bool,
}

impl Scanned {
    fn waiting(&self) -> bool {
        self.body == StoredBody::NotScanned || self.subject == StoredBody::NotScanned || self.names.contains(&StoredBody::NotScanned)
    }
}

/// A message's subject as the inbox shows it: decoded (RFC 2047), its folding undone; none when
/// absent or empty.
pub fn message_subject(raw: &[u8]) -> Option<String> {
    // The same reader as the walk's (CM8): the header's fields, then its encoded words decoded.
    // The first `Subject`, whatever its length, cut at its bound (CM8, v2.0.224).
    let value = fields::top(raw).subject()?;
    let s = words::decode_words(value.trim());
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    (!s.is_empty()).then_some(s)
}

/// The scan of a message (CM10, CM19b): its body given to the ingest as always (`tokenise`), its
/// subject and each attachment's name as fields of their own (`tokenise_field`), each with the
/// message's identity. Without an ingest, or when one part fails, the message is « not scanned »
/// whole, but for what has no text.
pub(crate) async fn scan_message(identity: &[u8], raw: &[u8], ingest: Option<&dyn crate::pii_hook::MailIngestHook>) -> Scanned {
    use crate::pii_hook::MailField;
    let walked = message_text(raw);
    let unsafe_to_read = matches!(walked.body, Body::BoundReached(_));
    let body_text = match walked.body {
        Body::Text(t) => Some(t),
        _ => None,
    };
    let subject_text = message_subject(raw);
    let name_texts: Vec<Option<String>> =
        walked.attachments.iter().map(|a| a.name.clone().filter(|n| !n.trim().is_empty())).collect();
    let none = |t: &Option<String>| if t.is_some() { StoredBody::NotScanned } else { StoredBody::NoText };
    let unscanned = Scanned { body: none(&body_text), subject: none(&subject_text), names: name_texts.iter().map(none).collect(), unsafe_to_read };
    let Some(hook) = ingest else { return unscanned };
    let body = match &body_text {
        Some(t) => match hook.tokenise(identity, t).await {
            Ok(t) => StoredBody::Tokenised(t),
            Err(_) => return unscanned,
        },
        None => StoredBody::NoText,
    };
    let subject = match &subject_text {
        Some(t) => match hook.tokenise_field(identity, MailField::Subject, t).await {
            Ok(t) => StoredBody::Tokenised(t),
            Err(_) => return unscanned,
        },
        None => StoredBody::NoText,
    };
    let mut names = Vec::with_capacity(name_texts.len());
    for (i, n) in name_texts.iter().enumerate() {
        names.push(match n {
            Some(t) => match hook.tokenise_field(identity, MailField::AttachmentName(i), t).await {
                Ok(t) => StoredBody::Tokenised(t),
                Err(_) => return unscanned,
            },
            None => StoredBody::NoText,
        });
    }
    Scanned { body, subject, names, unsafe_to_read }
}

/// What one sync found in one folder, for [`MailStore::keep_folder`].
pub(crate) struct FolderSync {
    /// The UIDs already known that the folder still holds, each with whether it is `\Seen`. A
    /// known UID not listed has left the folder.
    pub still_there: Vec<(u32, bool)>,
    /// The messages fetched now: UID, raw bytes, `\Seen`, the date the server received it in this
    /// folder (`INTERNALDATE`, none when not answered), and the body its ingest gave (used only for
    /// a message new to the store).
    pub fetched: Vec<Fetched>,
    /// The messages past the size bound, not fetched: UID, size, date.
    pub too_large: Vec<(u32, u64, chrono::DateTime<chrono::Utc>)>,
    pub cursor: Cursor,
}

struct Inner {
    persona: PersonaKind,
    dir: PathBuf,
    seal_key: [u8; 32],
    identity_key: [u8; 32],
    contact_key: [u8; 32],
    cursors: BTreeMap<(AccountId, String), Cursor>,
    messages: HashMap<MessageIdentity, Kept>,
    places: BTreeMap<(AccountId, String), BTreeMap<u32, (MessageIdentity, bool)>>,
    too_large: BTreeMap<(AccountId, String), BTreeMap<u32, (u64, i64)>>,
    contacts: BTreeMap<ContactIdentity, String>,
    providers: BTreeMap<AccountId, Option<String>>,
}

/// A persona's mail store on a device. A shared handle: a persona's accounts share it.
#[derive(Clone)]
pub struct MailStore(Arc<Mutex<Inner>>);

impl fmt::Debug for MailStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MailStore").finish_non_exhaustive()
    }
}

fn derive(key: &[u8; 32], label: &str) -> [u8; 32] {
    let mut mac = <HmacSha256 as Mac>::new_from_slice(key).expect("HMAC takes any key length");
    mac.update(label.as_bytes());
    mac.finalize().into_bytes().into()
}

fn dir_of(base: &Path, persona: PersonaKind) -> PathBuf {
    base.join(match persona {
        PersonaKind::Primary => "mail_store",
        PersonaKind::Duress => "mail_store.duress",
    })
}

const INDEX: &str = "index.sealed";
const NONCE_LEN: usize = 24;

fn associated(persona: PersonaKind, file: &str) -> Vec<u8> {
    let p = match persona {
        PersonaKind::Primary => "primary",
        PersonaKind::Duress => "duress",
    };
    format!("sovereign mail store v1, {p}, {file}").into_bytes()
}

fn seal(key: &[u8; 32], aad: &[u8], clear: &[u8]) -> Result<Vec<u8>, MailStoreError> {
    let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
    let sealed = XChaCha20Poly1305::new(key.into())
        .encrypt(&nonce, Payload { msg: clear, aad })
        .map_err(|_| MailStoreError::Unreadable("sealing".into()))?;
    let mut out = nonce.to_vec();
    out.extend_from_slice(&sealed);
    Ok(out)
}

fn open_sealed(key: &[u8; 32], aad: &[u8], bytes: &[u8], what: &str) -> Result<Vec<u8>, MailStoreError> {
    if bytes.len() < NONCE_LEN {
        return Err(MailStoreError::Unreadable(what.into()));
    }
    let (nonce, sealed) = bytes.split_at(NONCE_LEN);
    XChaCha20Poly1305::new(key.into())
        .decrypt(XNonce::from_slice(nonce), Payload { msg: sealed, aad })
        .map_err(|_| MailStoreError::Unreadable(what.into()))
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), MailStoreError> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

impl MailStore {
    /// Opens a persona's mail store on the device whose data directory is `base`. `key` is the
    /// persona's key that her devices share; the identity's key and the store's sealing key are
    /// derived from it. Only the index is read: one damaged original does not keep the store shut.
    pub fn open(base: &Path, persona: PersonaKind, key: [u8; 32]) -> Result<MailStore, MailStoreError> {
        let dir = dir_of(base, persona);
        let seal_key = derive(&key, "sovereign mail store sealing key v1");
        let identity_key = derive(&key, "sovereign mail identity key v1");
        let contact_key = derive(&key, "sovereign mail contact identity key v1");
        let mut cursors = BTreeMap::new();
        let mut messages = HashMap::new();
        let mut places = BTreeMap::new();
        let mut too_large = BTreeMap::new();
        let mut contacts = BTreeMap::new();
        let mut providers = BTreeMap::new();
        match std::fs::read(dir.join(INDEX)) {
            Ok(bytes) => {
                let clear = open_sealed(&seal_key, &associated(persona, INDEX), &bytes, "index")?;
                let index: Index =
                    serde_json::from_slice(&clear).map_err(|_| MailStoreError::Unreadable("index".into()))?;
                for (account, folder, cursor) in index.cursors {
                    cursors.insert((account, folder), cursor);
                }
                for r in index.messages {
                    let kept = Kept {
                        account: r.account,
                        folders: r.folders,
                        read_on_server: r.read_on_server,
                        hidden: r.hidden,
                        brought_back: r.brought_back,
                        hidden_by_her: r.hidden_by_her,
                        claimed: r.claimed,
                        received: r.received,
                        sender: r.sender,
                        body: r.body,
                        message_id: r.message_id,
                        answers: r.answers,
                        received_at: r.received_at,
                        written_at: r.written_at,
                        recipients: r.recipients,
                        sent_by_her: r.sent_by_her,
                        read_here: r.read_here,
                        subject: r.subject,
                        attachment_names: r.attachment_names,
                        unsafe_to_read: r.unsafe_to_read,
                    };
                    messages.insert(r.identity, kept);
                }
                for (account, folder, uids) in index.places {
                    places.insert((account, folder), uids.into_iter().map(|(u, i, seen)| (u, (i, seen))).collect());
                }
                for (account, folder, uid, size, date) in index.too_large {
                    too_large.entry((account, folder)).or_insert_with(BTreeMap::new).insert(uid, (size, date));
                }
                contacts.extend(index.contacts);
                providers.extend(index.providers);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        Ok(MailStore(Arc::new(Mutex::new(Inner {
            persona,
            dir,
            seal_key,
            identity_key,
            contact_key,
            cursors,
            messages,
            places,
            too_large,
            contacts,
            providers,
        }))))
    }

    /// Every message this persona's store holds, all accounts.
    pub fn messages(&self) -> Vec<StoredMessage> {
        let inner = self.0.lock().unwrap();
        let mut out: Vec<StoredMessage> = inner
            .messages
            .iter()
            .map(|(identity, k)| StoredMessage {
                identity: identity.clone(),
                account: k.account.clone(),
                folders: k.folders.clone(),
                read_on_server: k.read_on_server,
                hidden: k.hidden,
                sender: k.sender.clone(),
                received_at: k.received_at,
                sent_by_her: k.sent_by_her,
                recipients: k.recipients.clone(),
                read_here: k.read_here,
                unsafe_to_read: k.unsafe_to_read,
            })
            .collect();
        out.sort_by(|a, b| a.identity.cmp(&b.identity));
        out
    }

    /// A message's original, read from its file now.
    pub fn original(&self, identity: &MessageIdentity) -> Result<Vec<u8>, Unreadable> {
        let (path, key, aad) = {
            let inner = self.0.lock().unwrap();
            if !inner.messages.contains_key(identity) {
                return Err(Unreadable { reason: "no such message in this store".into() });
            }
            let name = identity.file_name();
            (inner.dir.join(&name), inner.seal_key, associated(inner.persona, &name))
        };
        let bytes = std::fs::read(&path).map_err(|e| Unreadable { reason: format!("its file: {e}") })?;
        open_sealed(&key, &aad, &bytes, "message")
            .map_err(|_| Unreadable { reason: "its file does not open with this persona's key".into() })
    }

    /// A folder's cursor, the folder named as the server lists it.
    pub fn cursor(&self, account: &AccountId, folder: &str) -> Option<Cursor> {
        self.0.lock().unwrap().cursors.get(&(account.clone(), folder.to_string())).copied()
    }

    /// The body the store keeps for a message it lists (CM10); `None` for a message it does not
    /// list.
    pub fn body(&self, identity: &MessageIdentity) -> Option<StoredBody> {
        self.0.lock().unwrap().messages.get(identity).map(|k| k.body.clone())
    }

    /// A message's identity, as the store would compute it for `raw` in `account` (CM7).
    pub(crate) fn identity_of(&self, account: &AccountId, raw: &[u8]) -> MessageIdentity {
        identity(&self.0.lock().unwrap().identity_key, account, raw)
    }

    /// Whether the store already lists a message.
    pub(crate) fn holds(&self, identity: &MessageIdentity) -> bool {
        self.0.lock().unwrap().messages.contains_key(identity)
    }

    /// The messages of an account still « not scanned », for a retry (CM10).
    pub(crate) fn not_scanned(&self, account: &AccountId) -> Vec<MessageIdentity> {
        let inner = self.0.lock().unwrap();
        let mut out: Vec<MessageIdentity> = inner
            .messages
            .iter()
            .filter(|(_, k)| &k.account == account && k.waiting())
            .map(|(i, _)| i.clone())
            .collect();
        out.sort();
        out
    }

    /// The bodies a retry's ingest gave, saved together, once (CM9). Only a body still « not
    /// scanned » is written: a stored body is never written again.
    /// What scans gave messages still « not scanned », saved together, once (CM9): each part only
    /// where it was « not scanned »; a stored part is never written again.
    pub(crate) fn keep_scanned(&self, scans: Vec<(MessageIdentity, Scanned)>) -> Result<(), MailStoreError> {
        if scans.is_empty() {
            return Ok(());
        }
        let mut inner = self.0.lock().unwrap();
        for (id, s) in scans {
            if let Some(k) = inner.messages.get_mut(&id) {
                if k.body == StoredBody::NotScanned {
                    k.body = s.body;
                }
                if k.subject == StoredBody::NotScanned {
                    k.subject = s.subject;
                }
                if k.attachment_names.len() != s.names.len() {
                    k.attachment_names = s.names;
                } else {
                    for (kept, new) in k.attachment_names.iter_mut().zip(s.names) {
                        if *kept == StoredBody::NotScanned {
                            *kept = new;
                        }
                    }
                }
            }
        }
        inner.save_index()
    }

    /// She opened a message on this device: it is read here, and nothing is sent to the server
    /// (CM1, CM2); kept across a reopening and across later syncs.
    pub fn mark_read_here(&self, identity: &MessageIdentity) -> Result<(), MailStoreError> {
        let mut inner = self.0.lock().unwrap();
        match inner.messages.get_mut(identity) {
            Some(k) if !k.read_here => k.read_here = true,
            _ => return Ok(()),
        }
        inner.save_index()
    }

    /// The provider of the account at its last sync, as a person knows it (CM27): « Gmail »,
    /// « Fastmail », else the identifier its configuration names.
    pub fn provider_of(&self, account: &AccountId) -> Option<String> {
        self.0.lock().unwrap().providers.get(account).cloned().flatten()
    }

    /// The subject the store keeps for a message it lists (CM19b): tokenised, « not scanned », or
    /// no text; none for a message it does not list.
    pub fn subject(&self, identity: &MessageIdentity) -> Option<StoredBody> {
        self.0.lock().unwrap().messages.get(identity).map(|k| k.subject.clone())
    }

    /// One entry per attachment, in the walk's order (CM19b), as the store keeps its name; none for a
    /// message it does not list.
    pub fn attachment_names(&self, identity: &MessageIdentity) -> Option<Vec<StoredBody>> {
        self.0.lock().unwrap().messages.get(identity).map(|k| k.attachment_names.clone())
    }

    /// One bounded pass of the idle sweep over the messages still « not scanned », every account of
    /// the persona's store (spec ch. 09, SW1; ch. 13, CM10): at most `batch` of them, each read from
    /// its original, walked, and given to `hook` with its identity, as a fetch does; the bodies kept
    /// together, once. A message whose original cannot be read or whose scan fails stays « not
    /// scanned » and is named failed, for a later pass.
    pub async fn sweep_unanalysed(&self, hook: &dyn crate::pii_hook::MailIngestHook, batch: usize) -> MailSweepReport {
        let mut report = MailSweepReport::default();
        if batch == 0 {
            return report;
        }
        let waiting: Vec<MessageIdentity> = {
            let inner = self.0.lock().unwrap();
            let mut v: Vec<MessageIdentity> = inner.messages.iter().filter(|(_, k)| k.waiting()).map(|(i, _)| i.clone()).collect();
            v.sort();
            v
        };
        report.remaining = waiting.len() > batch;
        let mut bodies = Vec::new();
        for id in waiting.into_iter().take(batch) {
            let Ok(raw) = self.original(&id) else {
                report.failed.push(id);
                continue;
            };
            let scanned = scan_message(id.as_bytes(), &raw, Some(hook)).await;
            if scanned.waiting() {
                report.failed.push(id);
                continue;
            }
            bodies.push((id.clone(), scanned));
            report.analysed.push(id);
        }
        if self.keep_scanned(bodies).is_err() {
            // Nothing was saved: every message of this pass is still « not scanned ».
            report.failed.append(&mut report.analysed);
        }
        report
    }

    /// The conversations the persona's store holds, every stored message in exactly one (CM16). A
    /// message joins another only through a reply's claim: its `In-Reply-To`, or an entry of its
    /// `References`, naming the `Message-ID` of a message the store holds. Nothing else joins: not a
    /// subject, and not a `Message-ID` two messages share while neither answers. A message whose
    /// sender was not verified (CM24) is joined only with others in « Not recognized », never with a
    /// contact's or with her own mail. Within the persona, a conversation is one whatever accounts
    /// its messages came from.
    pub fn conversations(&self) -> Vec<Conversation> {
        let inner = self.0.lock().unwrap();
        let mut ids: Vec<&MessageIdentity> = inner.messages.keys().collect();
        ids.sort();
        let mut parent: Vec<usize> = (0..ids.len()).collect();
        fn root(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        let not_recognized = |k: &Kept| matches!(k.sender, Sender::NotVerified { .. });
        let mut by_message_id: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, m) in ids.iter().enumerate() {
            if let Some(mid) = inner.messages[*m].message_id.as_deref() {
                by_message_id.entry(mid).or_default().push(i);
            }
        }
        for (i, m) in ids.iter().enumerate() {
            let k = &inner.messages[*m];
            for named in &k.answers {
                for &j in by_message_id.get(named.as_str()).map(Vec::as_slice).unwrap_or(&[]) {
                    if j == i || not_recognized(k) != not_recognized(&inner.messages[ids[j]]) {
                        continue;
                    }
                    let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                    if a != b {
                        parent[a.max(b)] = a.min(b);
                    }
                }
            }
        }
        let mut groups: BTreeMap<usize, Vec<MessageIdentity>> = BTreeMap::new();
        for (i, id) in ids.iter().enumerate() {
            let r = root(&mut parent, i);
            groups.entry(r).or_default().push((*id).clone());
        }
        groups
            .into_values()
            .map(|members| {
                let mut h = <HmacSha256 as Mac>::new_from_slice(b"sovereign mail conversation identity v1").expect("HMAC takes any key length");
                h.update(members[0].as_bytes());
                Conversation { identity: ConversationIdentity(h.finalize().into_bytes().to_vec()), members }
            })
            .collect()
    }

    /// Deletes an account on this device (CM22): its messages, their originals, its folders' cursors
    /// and the local hides of those messages; the contact stubs and conversations only its messages
    /// name. What another account's message names stays.
    pub fn delete_account(&self, account: &AccountId) -> Result<(), MailStoreError> {
        let mut inner = self.0.lock().unwrap();
        let gone: Vec<MessageIdentity> =
            inner.messages.iter().filter(|(_, k)| &k.account == account).map(|(i, _)| i.clone()).collect();
        for id in &gone {
            inner.messages.remove(id);
        }
        inner.cursors.retain(|(a, _), _| a != account);
        inner.places.retain(|(a, _), _| a != account);
        inner.too_large.retain(|(a, _), _| a != account);
        inner.providers.remove(account);
        // A stub stays while a message still shown as its contact's names it.
        let named: std::collections::HashSet<ContactIdentity> = inner
            .messages
            .values()
            .filter_map(|k| if let Sender::Contact(c) = &k.sender { Some(c.clone()) } else { None })
            .collect();
        inner.contacts.retain(|c, _| named.contains(c));
        inner.save_index()?;
        // The originals go once the index no longer names them.
        for id in gone {
            match std::fs::remove_file(inner.dir.join(id.file_name())) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(())
    }

    /// The contact stubs the persona's store derived, from verified senders only (CM14, CM24).
    pub fn contacts(&self) -> Vec<ContactStub> {
        let inner = self.0.lock().unwrap();
        inner.contacts.iter().map(|(identity, address)| ContactStub { identity: identity.clone(), address: address.clone() }).collect()
    }

    /// The lines a folder shows for its messages past the size bound (CM8).
    pub fn too_large(&self, account: &AccountId, folder: &str) -> Vec<TooLarge> {
        let inner = self.0.lock().unwrap();
        inner
            .too_large
            .get(&(account.clone(), folder.to_string()))
            .map(|m| {
                m.values()
                    .map(|(size, date)| TooLarge {
                        size: *size,
                        date: chrono::DateTime::from_timestamp(*date, 0).unwrap_or_default(),
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Every line of a message past the size bound, in every account and folder: (the account, the
    /// folder's name on the server, the line). The inbox shows them in an entry of their own (CM8, CM27).
    pub fn all_too_large(&self) -> Vec<(AccountId, String, TooLarge)> {
        let inner = self.0.lock().unwrap();
        let mut out = Vec::new();
        for ((account, folder), m) in &inner.too_large {
            for (size, date) in m.values() {
                out.push((account.clone(), folder.clone(), TooLarge { size: *size, date: chrono::DateTime::from_timestamp(*date, 0).unwrap_or_default() }));
            }
        }
        out
    }

    /// Her undo of a hide, kept on the device: the message is shown, and stays shown while the
    /// server holds it in no fetched folder, until it moves again there (CM2).
    pub fn bring_back(&self, identity: &MessageIdentity) -> Result<(), MailStoreError> {
        let mut inner = self.0.lock().unwrap();
        let k = inner
            .messages
            .get_mut(identity)
            .ok_or_else(|| MailStoreError::Unreadable("message, which is not in this store,".into()))?;
        k.hidden = false;
        k.hidden_by_her = false;
        if k.folders.is_empty() {
            k.brought_back = true;
        }
        inner.save_index()
    }

    /// Her hide of a message, kept on the device (CM3). Nothing is deleted, on the server or here:
    /// the message stays listed, hidden, its original kept, whatever the server does with it,
    /// until she brings it back.
    pub fn hide(&self, identity: &MessageIdentity) -> Result<(), MailStoreError> {
        let mut inner = self.0.lock().unwrap();
        let k = inner
            .messages
            .get_mut(identity)
            .ok_or_else(|| MailStoreError::Unreadable("message, which is not in this store,".into()))?;
        k.hidden = true;
        k.hidden_by_her = true;
        k.brought_back = false;
        inner.save_index()
    }

    /// The UIDs of a folder this store knows: those it fetched and those too large to fetch.
    pub(crate) fn known_uids(&self, account: &AccountId, folder: &str) -> Vec<u32> {
        let inner = self.0.lock().unwrap();
        let key = (account.clone(), folder.to_string());
        let mut out: BTreeSet<u32> = inner.places.get(&key).map(|m| m.keys().copied().collect()).unwrap_or_default();
        if let Some(t) = inner.too_large.get(&key) {
            out.extend(t.keys().copied());
        }
        out.into_iter().collect()
    }

    /// A folder whose `UIDVALIDITY` changed: what the store knew of its UIDs names other messages.
    pub(crate) fn forget_folder(&self, account: &AccountId, folder: &str) {
        let mut inner = self.0.lock().unwrap();
        let key = (account.clone(), folder.to_string());
        inner.places.remove(&key);
        inner.too_large.remove(&key);
    }

    /// Keeps what one folder's sync found, and its new cursor, together. Returns how many
    /// messages were new to the store. `provider_identifier` is the account's (CM24).
    pub(crate) fn keep_folder(
        &self,
        account: &AccountId,
        folder: &str,
        found: FolderSync,
        provider_identifier: Option<&ProviderIdentifier>,
    ) -> Result<u32, MailStoreError> {
        let mut inner = self.0.lock().unwrap();
        std::fs::create_dir_all(&inner.dir)?;
        let key = (account.clone(), folder.to_string());
        let mut place: BTreeMap<u32, (MessageIdentity, bool)> = BTreeMap::new();
        let old = inner.places.remove(&key).unwrap_or_default();
        let mut large = inner.too_large.remove(&key).unwrap_or_default();
        for (uid, seen) in &found.still_there {
            if let Some((id, _)) = old.get(uid) {
                place.insert(*uid, (id.clone(), *seen));
            }
        }
        large.retain(|uid, _| found.still_there.iter().any(|(u, _)| u == uid));
        let mut new = 0;
        for (uid, raw, seen, received_at, scanned) in found.fetched {
            let id = identity(&inner.identity_key, account, &raw);
            place.insert(uid, (id.clone(), seen));
            if let Some(k) = inner.messages.get_mut(&id) {
                // Found in another folder: the earliest date the server gave it is kept (CM25).
                k.received_at = earliest(k.received_at, received_at);
                continue;
            }
            // The original is written before the index names it.
            let name = id.file_name();
            let sealed = seal(&inner.seal_key, &associated(inner.persona, &name), &raw)?;
            write_atomic(&inner.dir.join(&name), &sealed)?;
            let claimed = sender_address(&raw);
            let received = inner.received_sender(&raw, claimed.clone(), provider_identifier);
            let (message_id, answers) = thread_ids(&raw);
            inner.messages.insert(
                id,
                Kept {
                    account: account.clone(),
                    folders: BTreeSet::from([folder.to_string()]),
                    read_on_server: seen,
                    hidden: false,
                    brought_back: false,
                    hidden_by_her: false,
                    claimed,
                    sender: received.clone(),
                    received,
                    body: scanned.body,
                    message_id,
                    answers,
                    received_at,
                    written_at: written_at(&raw),
                    recipients: address::recipient_addresses(&raw),
                    sent_by_her: false,
                    read_here: false,
                    subject: scanned.subject,
                    attachment_names: scanned.names,
                    unsafe_to_read: scanned.unsafe_to_read,
                },
            );
            new += 1;
        }
        for (uid, size, date) in found.too_large {
            large.insert(uid, (size, date.timestamp()));
        }
        inner.places.insert(key.clone(), place);
        if !large.is_empty() {
            inner.too_large.insert(key, large);
        }
        inner.cursors.insert((account.clone(), folder.to_string()), found.cursor);
        // Kept as a person knows it (CM27), for the inbox and the model's provenance line.
        inner.providers.insert(account.clone(), provider_identifier.map(|p| p.shown()));
        inner.save_index()?;
        Ok(new)
    }

    /// After every folder of an account was synced: what the store says of each of its messages
    /// follows the server. `fetched` are the folders the sync fetched (a folder no longer listed,
    /// or now spam or trash, holds none of its messages any more); `hers` those of them that hold
    /// her own mail (CM24); `sent` those of hers that hold the mail she sent, her drafts not among
    /// them (CM18).
    pub(crate) fn finish_account(
        &self,
        account: &AccountId,
        fetched: &BTreeSet<String>,
        hers: &BTreeSet<String>,
        sent: &BTreeSet<String>,
    ) -> Result<(), MailStoreError> {
        let mut inner = self.0.lock().unwrap();
        inner.places.retain(|(a, f), _| a != account || fetched.contains(f));
        inner.too_large.retain(|(a, f), _| a != account || fetched.contains(f));
        // Where each message is now, and whether it is read there.
        let mut now: HashMap<MessageIdentity, (BTreeSet<String>, bool)> = HashMap::new();
        for ((a, folder), uids) in &inner.places {
            if a != account {
                continue;
            }
            for (id, seen) in uids.values() {
                let e = now.entry(id.clone()).or_default();
                e.0.insert(folder.clone());
                e.1 |= *seen;
            }
        }
        let mut stubs: Vec<(ContactIdentity, String)> = Vec::new();
        for (id, k) in inner.messages.iter_mut() {
            if &k.account != account {
                continue;
            }
            match now.remove(id) {
                Some((folders, seen)) => {
                    // In a fetched folder: shown unless she hid it, and her earlier undo has done
                    // its work.
                    k.folders = folders;
                    k.read_on_server = seen;
                    k.hidden = k.hidden_by_her;
                    k.brought_back = false;
                    k.sender = if k.folders.iter().any(|f| hers.contains(f)) { Sender::Hers } else { k.received.clone() };
                    k.sent_by_her = k.folders.iter().any(|f| sent.contains(f));
                }
                None => {
                    // In no fetched folder: hidden, unless she brought it back.
                    k.folders.clear();
                    k.hidden = k.hidden_by_her || !k.brought_back;
                }
            }
            // A verified sender makes a contact stub of its address; her own mail makes none.
            if let (Sender::Contact(c), Some(a)) = (&k.sender, &k.claimed) {
                stubs.push((c.clone(), a.clone()));
            }
        }
        for (c, a) in stubs {
            inner.contacts.entry(c).or_insert(a);
        }
        inner.save_index()
    }
}

/// The earlier of two dates, a known one over none.
fn earliest(a: Option<chrono::DateTime<chrono::Utc>>, b: Option<chrono::DateTime<chrono::Utc>>) -> Option<chrono::DateTime<chrono::Utc>> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, None) => x,
        (None, y) => y,
    }
}

/// A message's `Date` header, read as a date; none when absent or unreadable.
fn written_at(raw: &[u8]) -> Option<chrono::DateTime<chrono::Utc>> {
    // The first `Date`, within its bound only, the one value handed to the mail parser (CM8, v2.0.221);
    // past its bound no date, and no later `Date` takes its place (v2.0.224).
    let top = fields::top(raw);
    let v = top.within("Date")?;
    let secs = mailparse::dateparse(v.trim()).ok()?;
    chrono::DateTime::from_timestamp(secs, 0)
}

/// A message's `Message-ID` and the ids its `In-Reply-To` and `References` name, as written between
/// angle brackets.
fn thread_ids(raw: &[u8]) -> (Option<String>, Vec<String>) {
    fn bracketed(v: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = v;
        while let Some(a) = rest.find('<') {
            let Some(b) = rest[a + 1..].find('>') else { break };
            let id = rest[a + 1..a + 1 + b].trim();
            if !id.is_empty() {
                out.push(id.to_string());
            }
            rest = &rest[a + 1 + b + 1..];
        }
        out
    }
    // The first occurrence of each field, whatever its length (CM8, v2.0.224): `Message-ID` and
    // `In-Reply-To` past their bound give no id; `References` past its bound keeps its first bytes, and
    // a hundred ids are read from it, whole ones only (v2.0.221).
    let top = fields::top(raw);
    let message_id = top.within("Message-ID").and_then(|v| bracketed(v).into_iter().next());
    let replied = top.within("In-Reply-To").map(bracketed).unwrap_or_default();
    let referred: Vec<String> = top.references().map(|v| bracketed(&v).into_iter().take(fields::MAX_REFERENCES).collect()).unwrap_or_default();
    let mut answers = Vec::new();
    for id in replied.into_iter().chain(referred) {
        if !answers.contains(&id) {
            answers.push(id);
        }
    }
    (message_id, answers)
}

fn contact_identity(key: &[u8; 32], address: &str) -> ContactIdentity {
    let mut mac = <HmacSha256 as Mac>::new_from_slice(key).expect("HMAC takes any key length");
    mac.update(address.as_bytes());
    ContactIdentity(mac.finalize().into_bytes().to_vec())
}

fn identity(key: &[u8; 32], account: &AccountId, raw: &[u8]) -> MessageIdentity {
    let mut mac = <HmacSha256 as Mac>::new_from_slice(key).expect("HMAC takes any key length");
    // The account, length-prefixed so that no account and message can be read as another pair.
    mac.update(&(account.0.len() as u64).to_be_bytes());
    mac.update(account.0.as_bytes());
    mac.update(raw);
    MessageIdentity(mac.finalize().into_bytes().to_vec())
}

impl Inner {
    /// The sender of a message as received: verified by the account's provider, or not verified
    /// (with the address it claims).
    fn received_sender(&self, raw: &[u8], claimed: Option<String>, provider_identifier: Option<&ProviderIdentifier>) -> Sender {
        match (verdict_by(raw, provider_identifier), claimed) {
            (Verdict::Verified, Some(a)) => Sender::Contact(contact_identity(&self.contact_key, &a)),
            (_, address) => Sender::NotVerified { address },
        }
    }

    fn save_index(&self) -> Result<(), MailStoreError> {
        let index = Index {
            cursors: self.cursors.iter().map(|((a, f), c)| (a.clone(), f.clone(), *c)).collect(),
            messages: self
                .messages
                .iter()
                .map(|(i, k)| KeptRecord {
                    identity: i.clone(),
                    account: k.account.clone(),
                    folders: k.folders.clone(),
                    read_on_server: k.read_on_server,
                    hidden: k.hidden,
                    brought_back: k.brought_back,
                    hidden_by_her: k.hidden_by_her,
                    claimed: k.claimed.clone(),
                    received: k.received.clone(),
                    sender: k.sender.clone(),
                    body: k.body.clone(),
                    message_id: k.message_id.clone(),
                    answers: k.answers.clone(),
                    received_at: k.received_at,
                    written_at: k.written_at,
                    recipients: k.recipients.clone(),
                    sent_by_her: k.sent_by_her,
                    read_here: k.read_here,
                    subject: k.subject.clone(),
                    attachment_names: k.attachment_names.clone(),
                    unsafe_to_read: k.unsafe_to_read,
                })
                .collect(),
            places: self
                .places
                .iter()
                .map(|((a, f), m)| (a.clone(), f.clone(), m.iter().map(|(u, (i, s))| (*u, i.clone(), *s)).collect()))
                .collect(),
            too_large: self
                .too_large
                .iter()
                .flat_map(|((a, f), m)| m.iter().map(move |(u, (size, date))| (a.clone(), f.clone(), *u, *size, *date)))
                .collect(),
            contacts: self.contacts.iter().map(|(i, a)| (i.clone(), a.clone())).collect(),
            providers: self.providers.iter().map(|(a, p)| (a.clone(), p.clone())).collect(),
        };
        let clear = serde_json::to_vec(&index).map_err(|e| MailStoreError::Io(std::io::Error::other(e)))?;
        let sealed = seal(&self.seal_key, &associated(self.persona, INDEX), &clear)?;
        // A store that never kept anything has no directory yet (a hide, a deletion on a new device).
        std::fs::create_dir_all(&self.dir)?;
        write_atomic(&self.dir.join(INDEX), &sealed)
    }
}

/// What the assistant's mail tools read (CM11): each message the persona can see, its tokenised
/// body or, not yet scanned, the walk's text for the tools to mask; its provenance; the contact
/// stubs. A message she hid, or that no fetched folder holds any more, is not given (CM2, CM3).
impl crate::pii_hook::MailBodies for MailStore {
    fn tokenised_body(&self, identity: &[u8]) -> Option<String> {
        let inner = self.0.lock().unwrap();
        match &inner.messages.get(&MessageIdentity(identity.to_vec()))?.body {
            StoredBody::Tokenised(t) => Some(t.clone()),
            StoredBody::NotScanned | StoredBody::NoText => None,
        }
    }

    fn rewrite_body(&self, identity: &[u8], body: &str) -> Result<(), String> {
        let mut inner = self.0.lock().unwrap();
        let id = MessageIdentity(identity.to_vec());
        let k = inner.messages.get_mut(&id).ok_or_else(|| "this device holds no such message".to_string())?;
        let StoredBody::Tokenised(old) = &k.body else {
            return Err("the message's body is not its scanned form".into());
        };
        let old = old.clone();
        k.body = StoredBody::Tokenised(body.to_string());
        if let Err(e) = inner.save_index() {
            // Not kept: the body stays as it was.
            if let Some(k) = inner.messages.get_mut(&id) {
                k.body = StoredBody::Tokenised(old);
            }
            return Err(e.to_string());
        }
        Ok(())
    }
}

impl crate::mail_for_model::MailSource for MailStore {
    fn search_mail(&self, query: &str) -> Vec<crate::mail_for_model::MailForModel> {
        use crate::mail_for_model::{MailBody, MailForModel, MailProvenance};
        // A message read again from its original: its walk's text, or the line in its place.
        let shown: Vec<(MessageIdentity, StoredBody, Sender, Option<String>)> = {
            let inner = self.0.lock().unwrap();
            let mut v: Vec<_> = inner
                .messages
                .iter()
                // A message that cannot be read safely reaches the tools only as Sovereign's line in
                // its place (CM8, CM11): its body is read again by the walk, which stops at the bound.
                .filter(|(_, k)| !k.hidden)
                .map(|(i, k)| (i.clone(), k.body.clone(), k.sender.clone(), inner.providers.get(&k.account).cloned().flatten(), k.received_at))
                .collect();
            // Newest first by the date her server received each message; those it gave no date
            // after the dated ones (CM25).
            v.sort_by(|a, b| match (a.4, b.4) {
                (Some(x), Some(y)) => y.cmp(&x).then_with(|| a.0.cmp(&b.0)),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => a.0.cmp(&b.0),
            });
            v.into_iter().map(|(i, b, s, p, _)| (i, b, s, p)).collect()
        };
        let needle = query.to_lowercase();
        let mut out = Vec::new();
        for (id, body, sender, provider) in shown {
            let body = match body {
                StoredBody::Tokenised(t) => MailBody::Tokenised(t),
                StoredBody::NotScanned | StoredBody::NoText => {
                    let Ok(raw) = self.original(&id) else { continue };
                    let walked = message_text(&raw).body;
                    match (walked, &body) {
                        (Body::Text(t), StoredBody::NotScanned) => MailBody::NotScanned(t),
                        (other, _) => match line_in_place(&other) {
                            Some(line) => MailBody::InPlace(line),
                            None => continue,
                        },
                    }
                }
            };
            let text = match &body {
                MailBody::Tokenised(t) | MailBody::NotScanned(t) | MailBody::InPlace(t) => t,
            };
            if !text.to_lowercase().contains(&needle) {
                continue;
            }
            let provenance = match sender {
                Sender::Hers => MailProvenance::Hers,
                Sender::Contact(_) => MailProvenance::Verified,
                Sender::NotVerified { .. } => MailProvenance::NotVerified { provider },
            };
            out.push(MailForModel { body, provenance });
        }
        out
    }

    fn mail_contacts(&self) -> Vec<crate::mail_for_model::MailContact> {
        self.contacts().into_iter().map(|c| crate::mail_for_model::MailContact { address: c.address }).collect()
    }
}
