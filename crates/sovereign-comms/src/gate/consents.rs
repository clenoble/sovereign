//! What the gate keeps (LG6): the consents a persona gave (an account's, an accepted authority's),
//! kept under that persona, encrypted with its key, with their date, and deleted with the account
//! or the persona.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, OsRng, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sovereign_core::auth::PersonaKind;

use super::{one_form, AuthorityQuestion, ConsentId, Server};

/// A consent, as the person can be shown it.
#[derive(Clone, Debug)]
pub struct ConsentRecord {
    pub persona: PersonaKind,
    pub given_at: DateTime<Utc>,
    pub kind: ConsentKind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConsentKind {
    /// An account added in the form: fetching its mail from its server.
    Account { server: Server },
    /// An authority kept for a server: accepted by her when the gate asked, or pinned at the
    /// first connection of an account on a provider not in the gate's list.
    Authority { host: String, name: String },
}

/// Why the store could not do what was asked.
#[derive(Debug)]
pub enum ConsentError {
    Io(std::io::Error),
    /// The file is not this persona's, or was altered.
    Unreadable,
    UnknownConsent,
}

impl fmt::Display for ConsentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConsentError::Io(e) => write!(f, "the consents could not be written or read: {e}"),
            ConsentError::Unreadable => f.write_str("the consents' file cannot be read with this persona's key"),
            ConsentError::UnknownConsent => f.write_str("no such consent"),
        }
    }
}

impl std::error::Error for ConsentError {}

impl From<std::io::Error> for ConsentError {
    fn from(e: std::io::Error) -> Self {
        ConsentError::Io(e)
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct Stored {
    id: String,
    given_at: DateTime<Utc>,
    kind: StoredKind,
}

#[derive(Clone, Serialize, Deserialize)]
enum StoredKind {
    Account { host: String, port: u16 },
    Authority { host: String, name: String, root: Vec<u8> },
}

struct Inner {
    persona: PersonaKind,
    path: PathBuf,
    key: [u8; 32],
    items: Vec<Stored>,
}

/// A persona's consents. A shared handle: the gate and the host hold the same store.
#[derive(Clone)]
pub struct ConsentStore(Arc<Mutex<Inner>>);

impl fmt::Debug for ConsentStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConsentStore").finish_non_exhaustive()
    }
}

pub(crate) fn file_of(base: &Path, persona: PersonaKind) -> PathBuf {
    base.join(match persona {
        PersonaKind::Primary => "mail_consents.sealed",
        PersonaKind::Duress => "mail_consents.duress.sealed",
    })
}

fn associated(persona: PersonaKind) -> &'static [u8] {
    match persona {
        PersonaKind::Primary => b"sovereign mail gate consents v1, primary",
        PersonaKind::Duress => b"sovereign mail gate consents v1, duress",
    }
}

const NONCE_LEN: usize = 24;

impl ConsentStore {
    /// Opens a persona's store under `base` with that persona's key.
    pub fn open(base: &Path, persona: PersonaKind, key: [u8; 32]) -> Result<ConsentStore, ConsentError> {
        let path = file_of(base, persona);
        let items = match std::fs::read(&path) {
            Ok(bytes) => {
                if bytes.len() < NONCE_LEN {
                    return Err(ConsentError::Unreadable);
                }
                let (nonce, sealed) = bytes.split_at(NONCE_LEN);
                let clear = XChaCha20Poly1305::new(&key.into())
                    .decrypt(XNonce::from_slice(nonce), Payload { msg: sealed, aad: associated(persona) })
                    .map_err(|_| ConsentError::Unreadable)?;
                serde_json::from_slice(&clear).map_err(|_| ConsentError::Unreadable)?
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(e.into()),
        };
        Ok(ConsentStore(Arc::new(Mutex::new(Inner { persona, path, key, items }))))
    }

    /// The persona whose store this is.
    pub fn persona(&self) -> PersonaKind {
        self.0.lock().unwrap().persona
    }

    /// The account form's consent: fetching this account's mail from its server.
    pub fn add_account(&self, server: Server) -> Result<ConsentId, ConsentError> {
        let id = uuid::Uuid::new_v4().to_string();
        let mut inner = self.0.lock().unwrap();
        inner.items.push(Stored {
            id: id.clone(),
            given_at: Utc::now(),
            kind: StoredKind::Account { host: server.host, port: server.port },
        });
        inner.save()?;
        Ok(ConsentId(id))
    }

    /// She accepts the authority the gate asked about, for that server.
    pub fn accept_authority(&self, question: &AuthorityQuestion) -> Result<(), ConsentError> {
        self.keep_authority(&question.server, &question.presented, question.root_der.clone())
    }

    /// The authority pinned at an account's first connection, on a provider not in the gate's list.
    pub(crate) fn pin_first(&self, host: &str, name: &str, root: Vec<u8>) -> Result<(), ConsentError> {
        self.keep_authority(host, name, root)
    }

    fn keep_authority(&self, host: &str, name: &str, root: Vec<u8>) -> Result<(), ConsentError> {
        let mut inner = self.0.lock().unwrap();
        inner.items.push(Stored {
            id: uuid::Uuid::new_v4().to_string(),
            given_at: Utc::now(),
            kind: StoredKind::Authority { host: one_form(host), name: name.to_string(), root },
        });
        inner.save()
    }

    pub fn records(&self) -> Vec<ConsentRecord> {
        let inner = self.0.lock().unwrap();
        inner
            .items
            .iter()
            .map(|s| ConsentRecord {
                persona: inner.persona,
                given_at: s.given_at,
                kind: match &s.kind {
                    StoredKind::Account { host, port } => {
                        ConsentKind::Account { server: Server { host: host.clone(), port: *port } }
                    }
                    StoredKind::Authority { host, name, .. } => {
                        ConsentKind::Authority { host: host.clone(), name: name.clone() }
                    }
                },
            })
            .collect()
    }

    /// Deletes an account's consent, and the authorities kept for its server when it was this
    /// persona's last account on that server (its name in the one form, whatever the port; LG6).
    /// The consent she gave by adding an account on `server`, if she gave one: what a fetch of that
    /// account carries (LG2), in this session or a later one. A fetch never writes one.
    pub fn account_consent(&self, server: &Server) -> Option<ConsentId> {
        let inner = self.0.lock().unwrap();
        let host = one_form(&server.host);
        inner.items.iter().find_map(|s| match &s.kind {
            StoredKind::Account { host: h, port } if one_form(h) == host && *port == server.port => Some(ConsentId(s.id.clone())),
            _ => None,
        })
    }

    pub fn delete_account(&self, id: &ConsentId) -> Result<(), ConsentError> {
        let mut inner = self.0.lock().unwrap();
        let host = inner
            .items
            .iter()
            .find_map(|s| match &s.kind {
                StoredKind::Account { host, .. } if s.id == id.0 => Some(one_form(host)),
                _ => None,
            })
            .ok_or(ConsentError::UnknownConsent)?;
        inner.items.retain(|s| !matches!(&s.kind, StoredKind::Account { .. } if s.id == id.0));
        let another_account = inner
            .items
            .iter()
            .any(|s| matches!(&s.kind, StoredKind::Account { host: h, .. } if one_form(h) == host));
        if !another_account {
            inner.items.retain(|s| !matches!(&s.kind, StoredKind::Authority { host: h, .. } if *h == host));
        }
        inner.save()
    }

    /// Deletes everything a persona's store kept.
    pub fn delete_persona(base: &Path, persona: PersonaKind) -> Result<(), ConsentError> {
        match std::fs::remove_file(file_of(base, persona)) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }

    /// Whether `consent` is one of this persona's accounts, given for this very server.
    /// The reading server a consent of this persona's was given for, when it is an account's.
    pub(crate) fn account_server(&self, consent: &ConsentId) -> Option<Server> {
        self.0.lock().unwrap().items.iter().find_map(|s| match &s.kind {
            StoredKind::Account { host, port } if s.id == consent.0 => Some(Server { host: host.clone(), port: *port }),
            _ => None,
        })
    }

    pub(crate) fn allows(&self, consent: &ConsentId, server: &Server) -> bool {
        self.0.lock().unwrap().items.iter().any(|s| match &s.kind {
            StoredKind::Account { host, port } => {
                s.id == consent.0 && one_form(host) == one_form(&server.host) && *port == server.port
            }
            _ => false,
        })
    }

    /// The roots this persona kept for a server (DER).
    pub(crate) fn authority_roots(&self, host: &str) -> Vec<Vec<u8>> {
        self.0
            .lock()
            .unwrap()
            .items
            .iter()
            .filter_map(|s| match &s.kind {
                StoredKind::Authority { host: h, root, .. } if *h == one_form(host) => Some(root.clone()),
                _ => None,
            })
            .collect()
    }
}

impl Inner {
    fn save(&self) -> Result<(), ConsentError> {
        let clear = serde_json::to_vec(&self.items).map_err(|e| ConsentError::Io(std::io::Error::other(e)))?;
        let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
        let sealed = XChaCha20Poly1305::new(&self.key.into())
            .encrypt(&nonce, Payload { msg: &clear, aad: associated(self.persona) })
            .map_err(|_| ConsentError::Unreadable)?;
        let mut bytes = nonce.to_vec();
        bytes.extend_from_slice(&sealed);
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        // Written by the protected helper, as every file of mail is (CM29).
        sovereign_crypto::fs_private::write_private(&self.path, &bytes)?;
        Ok(())
    }
}
