//! A persona's mail accounts and their passwords on a device (spec ch. 13, C-COMMS, CM20 to CM22).
//!
//! - **The accounts' configuration** (CM20): the list of her accounts, each with its server, its
//!   login, the provider identifier its form names (CM24) and the password choice she made, never the
//!   password. It is sealed under a key derived from the persona's, in her persona's directory, so no
//!   address is in clear and another persona reads none of it (CM22).
//! - **The passwords** (CM21), as she chooses: an app password for this device, kept in the device's
//!   own encrypted store under her persona and never synced; or one password account-wide, a record of
//!   the personal-data vault, which travels by device sync, encrypted under a key of the persona that
//!   her devices share. Neither is ever in a configuration file or in a log.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::Utc;
use hmac::Mac;
use serde::{Deserialize, Serialize};
use sovereign_core::auth::PersonaKind;
use sovereign_db::schema::{PiiKind, PiiRecord, ReviewState};
use sovereign_db::traits::GraphDB;
use zeroize::Zeroizing;

use super::{derive, open_sealed, seal, write_atomic, AccountId, HmacSha256, MailStoreError};
use crate::config::EmailAccountConfig;

/// Her choice for an account's password (CM21): an app password for this device, which stays on it,
/// or one password account-wide, which travels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PasswordChoice {
    PerDevice,
    AccountWide,
}

/// An account of the configuration: its server and login, the provider identifier its form names,
/// and her password choice. Never the password.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MailAccount {
    pub config: EmailAccountConfig,
    pub provider_identifier: Option<String>,
    pub password: PasswordChoice,
}

fn dir_of(base: &Path, persona: PersonaKind) -> PathBuf {
    base.join(match persona {
        PersonaKind::Primary => "mail_accounts",
        PersonaKind::Duress => "mail_accounts.duress",
    })
}

fn aad(persona: PersonaKind, file: &str) -> Vec<u8> {
    let p = match persona {
        PersonaKind::Primary => "primary",
        PersonaKind::Duress => "duress",
    };
    format!("sovereign mail accounts v1, {p}, {file}").into_bytes()
}

/// Reads a sealed JSON file, or the default when it does not exist yet.
fn read_sealed<T: for<'de> Deserialize<'de> + Default>(path: &Path, key: &[u8; 32], aad: &[u8], what: &str) -> Result<T, MailStoreError> {
    match std::fs::read(path) {
        Ok(bytes) => {
            let clear = Zeroizing::new(open_sealed(key, aad, &bytes, what)?);
            serde_json::from_slice(&clear).map_err(|_| MailStoreError::Unreadable(what.into()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e.into()),
    }
}

fn write_sealed<T: Serialize>(dir: &Path, file: &str, key: &[u8; 32], aad: &[u8], value: &T) -> Result<(), MailStoreError> {
    std::fs::create_dir_all(dir)?;
    let clear = Zeroizing::new(serde_json::to_vec(value).map_err(|e| MailStoreError::Io(std::io::Error::other(e)))?);
    let sealed = seal(key, aad, &clear)?;
    write_atomic(&dir.join(file), &sealed)
}

const ACCOUNTS: &str = "accounts.sealed";
const CREDENTIALS: &str = "credentials.sealed";

/// The persona's accounts' file (CM29).
pub(super) fn accounts_path(base: &Path, persona: PersonaKind) -> PathBuf {
    dir_of(base, persona).join(ACCOUNTS)
}

/// The persona's passwords kept on this device (CM29).
pub(super) fn credentials_path(base: &Path, persona: PersonaKind) -> PathBuf {
    dir_of(base, persona).join(CREDENTIALS)
}

struct AccountsInner {
    persona: PersonaKind,
    dir: PathBuf,
    key: [u8; 32],
    list: Vec<MailAccount>,
}

/// The persona's accounts' configuration on a device. A shared handle.
#[derive(Clone)]
pub struct MailAccounts(Arc<Mutex<AccountsInner>>);

impl fmt::Debug for MailAccounts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MailAccounts").finish_non_exhaustive()
    }
}

impl MailAccounts {
    /// Opens the persona's accounts' configuration on the device whose data directory is `base`;
    /// `key` is the persona's key that her devices share, as for the mail store.
    pub fn open(base: &Path, persona: PersonaKind, key: [u8; 32]) -> Result<MailAccounts, MailStoreError> {
        let dir = dir_of(base, persona);
        let key = derive(&key, "sovereign mail accounts sealing key v1");
        let list: Vec<MailAccount> = read_sealed(&dir.join(ACCOUNTS), &key, &aad(persona, ACCOUNTS), "accounts' configuration")?;
        Ok(MailAccounts(Arc::new(Mutex::new(AccountsInner { persona, dir, key, list }))))
    }

    /// Adds an account, or replaces the one of the same account (CM7: its server and login).
    pub fn add(&self, account: MailAccount) -> Result<(), MailStoreError> {
        let mut inner = self.0.lock().unwrap();
        let id = AccountId::of(&account.config);
        inner.list.retain(|a| AccountId::of(&a.config) != id);
        inner.list.push(account);
        inner.save()
    }

    /// The accounts, in the order they were added.
    pub fn accounts(&self) -> Vec<MailAccount> {
        self.0.lock().unwrap().list.clone()
    }

    /// The account's entry, deleted on this device (CM22).
    pub fn remove(&self, account: &AccountId) -> Result<(), MailStoreError> {
        let mut inner = self.0.lock().unwrap();
        inner.list.retain(|a| &AccountId::of(&a.config) != account);
        inner.save()
    }
}

impl AccountsInner {
    fn save(&self) -> Result<(), MailStoreError> {
        write_sealed(&self.dir, ACCOUNTS, &self.key, &aad(self.persona, ACCOUNTS), &self.list)
    }
}

/// Why a password could not be kept.
#[derive(Debug)]
pub enum CredentialsError {
    Store(MailStoreError),
    Vault(String),
}

impl fmt::Display for CredentialsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CredentialsError::Store(e) => write!(f, "{e}"),
            CredentialsError::Vault(e) => write!(f, "the personal-data vault refused the password: {e}"),
        }
    }
}

impl std::error::Error for CredentialsError {}

impl From<MailStoreError> for CredentialsError {
    fn from(e: MailStoreError) -> Self {
        CredentialsError::Store(e)
    }
}

/// The per-device passwords, by account, as the device's own encrypted store keeps them.
#[derive(Default, Serialize, Deserialize)]
struct OnDevice(BTreeMap<String, String>);

impl Drop for OnDevice {
    fn drop(&mut self) {
        for v in self.0.values_mut() {
            zeroize::Zeroize::zeroize(v);
        }
    }
}

/// The persona's mail passwords on a device (CM21).
pub struct MailCredentials {
    persona: PersonaKind,
    dir: PathBuf,
    device_key: [u8; 32],
    vault_key: [u8; 32],
    label_key: [u8; 32],
    vault: Arc<dyn GraphDB>,
    lock: Mutex<()>,
}

impl fmt::Debug for MailCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MailCredentials").finish_non_exhaustive()
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

impl MailCredentials {
    /// Opens the persona's mail passwords: `base` the device's data directory (it does not travel),
    /// `vault` the persona's graph store (device sync carries it), `key` the persona's key that her
    /// devices share.
    /// The passwords kept on this device are read here, at the unlock: one that cannot be read with
    /// the persona's key keeps them shut, as the other files of mail do (CM29).
    pub fn open(base: &Path, persona: PersonaKind, key: [u8; 32], vault: Arc<dyn GraphDB>) -> Result<MailCredentials, MailStoreError> {
        let c = MailCredentials {
            persona,
            dir: dir_of(base, persona),
            device_key: derive(&key, "sovereign mail per-device passwords key v1"),
            vault_key: derive(&key, "sovereign mail account-wide password key v1"),
            label_key: derive(&key, "sovereign mail account-wide password label v1"),
            vault,
            lock: Mutex::new(()),
        };
        c.read_device()?;
        Ok(c)
    }

    fn account_key(account: &AccountId) -> String {
        account.0.clone()
    }

    /// The vault record's label for an account: a keyed hash, so the label names no address and
    /// another persona's key finds no record of hers.
    fn label(&self, account: &AccountId) -> String {
        let mut mac = <HmacSha256 as Mac>::new_from_slice(&self.label_key).expect("HMAC takes any key length");
        mac.update(account.0.as_bytes());
        let tag = mac.finalize().into_bytes();
        format!("Mail account password {}", hex(&tag[..16]))
    }

    fn read_device(&self) -> Result<OnDevice, MailStoreError> {
        read_sealed(&self.dir.join(CREDENTIALS), &self.device_key, &aad(self.persona, CREDENTIALS), "per-device passwords")
    }

    fn write_device(&self, d: &OnDevice) -> Result<(), MailStoreError> {
        write_sealed(&self.dir, CREDENTIALS, &self.device_key, &aad(self.persona, CREDENTIALS), d)
    }

    async fn vault_record(&self, account: &AccountId) -> Result<Option<PiiRecord>, CredentialsError> {
        let label = self.label(account);
        let records = self.vault.list_pii_records(None, None, Some(true)).await.map_err(|e| CredentialsError::Vault(e.to_string()))?;
        Ok(records.into_iter().find(|r| r.label.as_deref() == Some(label.as_str()) && r.deleted_at.is_none()))
    }

    /// Keeps the password she gives for the account, as she chooses. It replaces what was kept for
    /// that account on this device and, account-wide, for every device.
    pub async fn keep(&self, account: &AccountId, password: &str, choice: PasswordChoice) -> Result<(), CredentialsError> {
        match choice {
            PasswordChoice::PerDevice => {
                {
                    let _g = self.lock.lock().unwrap();
                    let mut d = self.read_device()?;
                    d.0.insert(Self::account_key(account), password.to_string());
                    self.write_device(&d)?;
                }
                // Taken back from the other devices: an account-wide password no longer travels.
                self.remove_from_vault(account).await?;
            }
            PasswordChoice::AccountWide => {
                let label = self.label(account);
                let sealed = seal(&self.vault_key, label.as_bytes(), password.as_bytes())?;
                let (nonce, cipher) = sealed.split_at(super::NONCE_LEN);
                let (value, nonce) = (hex(cipher), hex(nonce));
                match self.vault_record(account).await? {
                    Some(r) => {
                        let id = r.id_string().ok_or_else(|| CredentialsError::Vault("a record without an id".into()))?;
                        self.vault.update_pii_record_value(&id, &value, &nonce).await.map_err(|e| CredentialsError::Vault(e.to_string()))?;
                    }
                    None => {
                        let record = PiiRecord {
                            id: None,
                            kind: PiiKind::Password,
                            value_encrypted: value,
                            value_nonce: nonce,
                            label: Some(label),
                            entity_id: None,
                            stored_secret: true,
                            confidence: 1.0,
                            sources: Vec::new(),
                            discovered_at: Utc::now(),
                            last_revealed_at: None,
                            use_count: 0,
                            review_state: ReviewState::Confirmed,
                            review_stamp: None,
                            deleted_at: None,
                        };
                        self.vault.create_pii_record(record).await.map_err(|e| CredentialsError::Vault(e.to_string()))?;
                    }
                }
                // The app password it replaces on this device goes.
                self.forget_on_device(account)?;
            }
        }
        Ok(())
    }

    /// The password this device finds for the account: its own app password, or the account-wide
    /// one; none when it finds none.
    pub async fn password(&self, account: &AccountId) -> Option<Zeroizing<String>> {
        let local = {
            let _g = self.lock.lock().unwrap();
            self.read_device().ok().and_then(|d| d.0.get(&Self::account_key(account)).cloned())
        };
        if let Some(p) = local {
            return Some(Zeroizing::new(p));
        }
        let r = self.vault_record(account).await.ok().flatten()?;
        let label = r.label.clone()?;
        let mut sealed = unhex(&r.value_nonce)?;
        sealed.extend(unhex(&r.value_encrypted)?);
        let clear = Zeroizing::new(open_sealed(&self.vault_key, label.as_bytes(), &sealed, "password").ok()?);
        String::from_utf8(clear.to_vec()).ok().map(Zeroizing::new)
    }

    /// The account's account-wide password, deleted for every device of the persona (CM22, the
    /// project owner's decision of 2026-11-27): its vault record is removed, and device sync takes
    /// the removal to the others, which then ask for the password again.
    pub async fn forget_everywhere(&self, account: &AccountId) -> Result<(), CredentialsError> {
        self.remove_from_vault(account).await
    }

    /// Removes the account's vault record so that nothing of the password travels: its sealed value
    /// and nonce are emptied first, then the record is marked deleted. A removal that reaches the
    /// other devices then carries nothing a key could open (the project owner, 2026-11-27: « a secret
    /// she removes is removed »).
    async fn remove_from_vault(&self, account: &AccountId) -> Result<(), CredentialsError> {
        let Some(r) = self.vault_record(account).await? else { return Ok(()) };
        let Some(id) = r.id_string() else { return Ok(()) };
        self.vault.update_pii_record_value(&id, "", "").await.map_err(|e| CredentialsError::Vault(e.to_string()))?;
        self.vault.soft_delete_pii_record(&id).await.map_err(|e| CredentialsError::Vault(e.to_string()))
    }

    /// The account's per-device password, deleted on this device (CM22). The account-wide one is
    /// [`MailCredentials::forget_everywhere`]'s.
    pub fn forget_on_device(&self, account: &AccountId) -> Result<(), MailStoreError> {
        let _g = self.lock.lock().unwrap();
        let mut d = self.read_device()?;
        if d.0.remove(&Self::account_key(account)).is_some() {
            self.write_device(&d)?;
        }
        Ok(())
    }
}
