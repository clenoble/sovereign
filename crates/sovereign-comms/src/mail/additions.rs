//! The person's mail additions (spec ch. 13, C-COMMS, CM15 to CM18): a favourite, a contact's
//! nature, a filing rule for a contact, one message's filing, a document linked to a contact. They
//! are hers, so they travel by device sync: rows of the persona's graph store (`mail_addition`),
//! keyed by what each is about, a message's identity (CM7) or a contact's (CM14), never by a local
//! record id. Her undoing travels as a tombstone, its value emptied.
//!
//! What is computed from them is here too, in the crate the shell links (D16): where a message is
//! filed (CM17), and the inbox's order and count (CM18).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sovereign_db::schema::MailAddition;
use sovereign_db::GraphDB;

use super::{AccountId, ContactIdentity, MailStore, MessageIdentity, Sender};

/// A contact's nature, her choice (CM14).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Nature {
    Person,
    Organisation,
    Automatic,
}

/// What one addition says, as its row's value holds it.
#[derive(Clone, Debug, Serialize, Deserialize)]
enum Value {
    Favourite { contact: ContactIdentity },
    Nature { contact: ContactIdentity, nature: Nature },
    ContactFiling { contact: ContactIdentity, thread_id: String },
    MessageFiling { message: MessageIdentity, thread_id: String },
    LinkedDocument { contact: ContactIdentity, document_id: String, at: DateTime<Utc> },
}

/// Why her additions could not be read or written.
#[derive(Debug)]
pub enum AdditionsError {
    /// The persona's graph store refused.
    Store(String),
}

impl std::fmt::Display for AdditionsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AdditionsError::Store(e) => write!(f, "her mail additions: {e}"),
        }
    }
}

impl std::error::Error for AdditionsError {}

/// Her additions, kept in the persona's graph store that device sync carries (CM15).
#[derive(Clone)]
pub struct MailAdditions {
    synced: Arc<dyn GraphDB>,
}

/// The row id of what an addition is about: a hash of its kind and of the identities it names,
/// which are themselves keyed under the persona's key.
fn row_id(kind: &str, parts: &[&[u8]]) -> String {
    let mut h = Sha256::new();
    h.update(b"sovereign mail addition v1\0");
    h.update(kind.as_bytes());
    for p in parts {
        h.update((p.len() as u64).to_be_bytes());
        h.update(p);
    }
    let digest: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    format!("mail_addition:{digest}")
}

impl MailAdditions {
    pub fn new(synced: Arc<dyn GraphDB>) -> MailAdditions {
        MailAdditions { synced }
    }

    async fn put(&self, id: String, value: Option<Value>) -> Result<(), AdditionsError> {
        let (value, deleted_at) = match value {
            Some(v) => (serde_json::to_string(&v).map_err(|e| AdditionsError::Store(e.to_string()))?, None),
            // Undone: the tombstone keeps nothing of what it was.
            None => (String::new(), Some(Utc::now().to_rfc3339())),
        };
        let row = MailAddition { id: None, value, value_nonce: None, modified_at: Utc::now(), deleted_at };
        self.synced.put_mail_addition(&id, row).await.map_err(|e| AdditionsError::Store(e.to_string()))
    }

    /// A favourite, or taken back (CM18).
    pub async fn set_favourite(&self, contact: &ContactIdentity, favourite: bool) -> Result<(), AdditionsError> {
        let id = row_id("favourite", &[&contact.0]);
        self.put(id, favourite.then(|| Value::Favourite { contact: contact.clone() })).await
    }

    /// A contact's nature; a later choice replaces the earlier (CM14, CM15).
    pub async fn set_nature(&self, contact: &ContactIdentity, nature: Nature) -> Result<(), AdditionsError> {
        let id = row_id("nature", &[&contact.0]);
        self.put(id, Some(Value::Nature { contact: contact.clone(), nature })).await
    }

    /// A filing rule for a contact, into the thread `thread_id` (CM17).
    pub async fn file_contact(&self, contact: &ContactIdentity, thread_id: &str) -> Result<(), AdditionsError> {
        let id = row_id("contact filing", &[&contact.0]);
        self.put(id, Some(Value::ContactFiling { contact: contact.clone(), thread_id: thread_id.to_string() })).await
    }

    /// The rule undone (CM17).
    pub async fn unfile_contact(&self, contact: &ContactIdentity) -> Result<(), AdditionsError> {
        self.put(row_id("contact filing", &[&contact.0]), None).await
    }

    /// One message filed into a thread (CM17).
    pub async fn file_message(&self, message: &MessageIdentity, thread_id: &str) -> Result<(), AdditionsError> {
        let id = row_id("message filing", &[&message.0]);
        self.put(id, Some(Value::MessageFiling { message: message.clone(), thread_id: thread_id.to_string() })).await
    }

    /// That filing undone (CM17).
    pub async fn unfile_message(&self, message: &MessageIdentity) -> Result<(), AdditionsError> {
        self.put(row_id("message filing", &[&message.0]), None).await
    }

    /// A document linked to the contact at `at`, the time of her gesture: an act for CM18's count.
    pub async fn link_document(&self, contact: &ContactIdentity, document_id: &str, at: DateTime<Utc>) -> Result<(), AdditionsError> {
        let id = row_id("linked document", &[&contact.0, document_id.as_bytes()]);
        self.put(id, Some(Value::LinkedDocument { contact: contact.clone(), document_id: document_id.to_string(), at })).await
    }

    /// Her additions as the persona's graph store holds them now, on whichever device reads them.
    pub async fn read(&self) -> Result<Additions, AdditionsError> {
        let rows = self.synced.list_mail_additions_including_deleted().await.map_err(|e| AdditionsError::Store(e.to_string()))?;
        let mut out = Additions::default();
        for row in rows.into_iter().filter(|r| r.deleted_at.is_none()) {
            // A row this version cannot read (written by a later one) is left as it is.
            let Ok(value) = serde_json::from_str::<Value>(&row.value) else { continue };
            match value {
                Value::Favourite { contact } => {
                    out.favourites.insert(contact);
                }
                Value::Nature { contact, nature } => {
                    out.natures.insert(contact, nature);
                }
                Value::ContactFiling { contact, thread_id } => {
                    out.contact_filings.insert(contact, thread_id);
                }
                Value::MessageFiling { message, thread_id } => {
                    out.message_filings.insert(message, thread_id);
                }
                Value::LinkedDocument { contact, document_id, at } => {
                    out.links.entry(contact).or_default().insert(document_id, at);
                }
            }
        }
        Ok(out)
    }
}

/// Her additions, read at one moment.
#[derive(Clone, Debug, Default)]
pub struct Additions {
    favourites: BTreeSet<ContactIdentity>,
    natures: BTreeMap<ContactIdentity, Nature>,
    contact_filings: BTreeMap<ContactIdentity, String>,
    message_filings: HashMap<MessageIdentity, String>,
    links: BTreeMap<ContactIdentity, BTreeMap<String, DateTime<Utc>>>,
}

impl Additions {
    pub fn is_favourite(&self, contact: &ContactIdentity) -> bool {
        self.favourites.contains(contact)
    }

    pub fn nature(&self, contact: &ContactIdentity) -> Option<Nature> {
        self.natures.get(contact).copied()
    }

    pub fn contact_filing(&self, contact: &ContactIdentity) -> Option<String> {
        self.contact_filings.get(contact).cloned()
    }

    pub fn message_filing(&self, message: &MessageIdentity) -> Option<String> {
        self.message_filings.get(message).cloned()
    }

    /// The documents linked to the contact, by their id.
    pub fn linked_documents(&self, contact: &ContactIdentity) -> Vec<String> {
        self.links.get(contact).map(|m| m.keys().cloned().collect()).unwrap_or_default()
    }
}

/// The inbox's order, count and favourites as of a moment (CM18).
#[derive(Clone, Debug)]
pub struct Inbox {
    /// 30 days before the moment it was computed for: acts before it count for nothing.
    pub window_start: DateTime<Utc>,
    /// In the inbox's order, each a contact stub of the store.
    pub entries: Vec<InboxEntry>,
}

/// One contact in the inbox.
#[derive(Clone, Debug)]
pub struct InboxEntry {
    pub contact: ContactIdentity,
    pub address: String,
    /// Her deliberate acts in the window: messages she sent to the address (from the folder marked
    /// `\Sent`) and documents she linked to the contact.
    pub acts: u32,
    pub favourite: bool,
}

/// How long the inbox's window is (CM18).
const WINDOW_DAYS: i64 = 30;

impl MailStore {
    /// The identity a contact stub of the normalised `address` has in this persona's store, the
    /// same on every device of hers (CM14).
    pub fn contact_identity(&self, address: &str) -> ContactIdentity {
        let inner = self.0.lock().unwrap();
        super::contact_identity(&inner.contact_key, address)
    }

    /// The identity the store gives `raw` fetched in `account` (CM7).
    pub fn message_identity(&self, account: &AccountId, raw: &[u8]) -> MessageIdentity {
        self.identity_of(account, raw)
    }

    /// The thread a message is filed in by her choice: her filing of that message, or else her rule
    /// for its sender's contact, a verified sender only (CM24). Nothing through a conversation
    /// (CM16), nothing by a name; none otherwise (CM17).
    pub fn filed(&self, additions: &Additions, message: &MessageIdentity) -> Option<String> {
        if let Some(t) = additions.message_filing(message) {
            return Some(t);
        }
        let inner = self.0.lock().unwrap();
        match &inner.messages.get(message)?.sender {
            Sender::Contact(c) => additions.contact_filing(c),
            Sender::Hers | Sender::NotVerified { .. } => None,
        }
    }

    /// The inbox as of `now` (CM18): every contact stub, her favourites first by their count of acts
    /// in the window, then the others by theirs; a contact with neither last. Mail received, opened
    /// or drafted counts for nothing.
    pub fn inbox(&self, additions: &Additions, now: DateTime<Utc>) -> Inbox {
        let window_start = now - Duration::days(WINDOW_DAYS);
        let within = |t: DateTime<Utc>| t >= window_start && t <= now;
        let inner = self.0.lock().unwrap();
        // Her messages sent in the window, by the addresses they name.
        let mut sent: HashMap<&str, u32> = HashMap::new();
        for k in inner.messages.values().filter(|k| k.sent_by_her) {
            // The date her server received it; failing that, the date her own client wrote.
            let Some(at) = k.received_at.or(k.written_at) else { continue };
            if !within(at) {
                continue;
            }
            // Once for each contact it addresses, in To, Cc or Bcc.
            let named: BTreeSet<&str> = k.recipients.iter().map(String::as_str).collect();
            for a in named {
                *sent.entry(a).or_default() += 1;
            }
        }
        let mut entries: Vec<InboxEntry> = inner
            .contacts
            .iter()
            .map(|(contact, address)| {
                let linked = additions.links.get(contact).map(|m| m.values().filter(|at| within(**at)).count()).unwrap_or(0);
                InboxEntry {
                    contact: contact.clone(),
                    address: address.clone(),
                    acts: sent.get(address.as_str()).copied().unwrap_or(0) + linked as u32,
                    favourite: additions.is_favourite(contact),
                }
            })
            .collect();
        // Favourites first, among themselves by their acts; then every other contact by its acts
        // (decided by the project owner, 2026-11-28). Being a favourite is a place, not an act.
        entries.sort_by(|a, b| b.favourite.cmp(&a.favourite).then(b.acts.cmp(&a.acts)).then_with(|| a.address.cmp(&b.address)));
        Inbox { window_start, entries }
    }
}
