//! A person's profile on disk, opened as the hosts open it, for the functions' test.
//!
//! **What this is a copy of.** No library opens a persona's store from a password: the desktop shell
//! (`crypto::install_session`) and the phone's backend (`install_session_inner`) each have their own
//! steps. This module assembles the same library pieces in the same order (the account store, the
//! raw store on disk, the key databases and the index key sealed under the key-encryption key, the
//! encrypted layer, the document service as both hosts build it), so it tests the libraries, not
//! either host's copy. When one library function opens a persona's store for both hosts, this
//! module calls it instead.
//!
//! What the copy leaves out, because a fresh profile never meets it: the hosts' migration of key
//! databases sealed under the device key by older versions, and the login's error messages.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use sovereign_crypto::auth::{AuthStore, PersonaKind};
use sovereign_crypto::device_key::DeviceKey;
use sovereign_crypto::index_key::IndexKey;
use sovereign_crypto::kek::Kek;
use sovereign_crypto::key_db::KeyDatabase;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::surreal::{StorageMode, SurrealGraphDB};
use sovereign_db::traits::GraphDB;
use sovereign_docs::DocumentService;
use tokio::sync::RwLock;

/// One profile folder: what `SOVEREIGN_DATA_DIR` points to in a host.
pub struct Profile {
    dir: PathBuf,
}

/// A persona's session: what a host holds after a login.
pub struct Session {
    pub persona: PersonaKind,
    pub docs: Arc<DocumentService>,
}

impl Profile {
    /// An existing profile folder.
    pub fn at(dir: &Path) -> Self {
        Self { dir: dir.to_path_buf() }
    }

    fn crypto_dir(&self) -> PathBuf {
        self.dir.join("crypto")
    }

    fn auth_store_path(&self) -> PathBuf {
        self.crypto_dir().join("auth.store")
    }

    /// Sets up an account with its two passwords, as onboarding does: a salt and a device id are
    /// minted, and the account store is written once.
    pub fn set_up(dir: &Path, primary: &[u8], duress: &[u8]) -> Result<Self> {
        let profile = Self::at(dir);
        let crypto = profile.crypto_dir();
        std::fs::create_dir_all(&crypto)?;
        let salt = sovereign_crypto::random_hex_32().into_bytes();
        let device_id = sovereign_crypto::random_hex_32();
        let store = AuthStore::create(primary, duress, &salt, &device_id)?;
        store.save_new(&profile.auth_store_path())?;
        Ok(profile)
    }

    /// Logs in with a password: the account store read from disk, the persona's store opened, the
    /// document service built over it as both hosts build it.
    pub async fn log_in(&self, password: &[u8]) -> Result<Session> {
        let auth = AuthStore::load(&self.auth_store_path())
            .context("the account store could not be read")?
            .authenticate(password)
            .context("the password did not open the account")?;
        let persona = auth.persona;
        let device_key = Arc::new(auth.device_key);
        let kek = Arc::new(auth.kek);
        let account_key = Arc::new(auth.account_key);

        let raw = SurrealGraphDB::new(StorageMode::Persistent(
            self.raw_store_path(persona).to_string_lossy().into_owned(),
        ))
        .await?;
        raw.connect().await?;
        raw.init_schema().await?;
        let raw: Arc<dyn GraphDB> = Arc::new(raw);

        let store = self.encrypted_store(raw, device_key.clone(), kek, persona)?;
        let device = sovereign_crypto::peer_identity::peer_id(&device_key)?;
        let docs = sovereign_ai::docs_host::build_document_service(store, Some(account_key), device)
            .with_build_version(env!("CARGO_PKG_VERSION"));
        Ok(Session { persona, docs: Arc::new(docs) })
    }

    fn raw_store_path(&self, persona: PersonaKind) -> PathBuf {
        let data = self.dir.join("data");
        match persona {
            PersonaKind::Primary => data.join("sovereign.db"),
            PersonaKind::Duress => data.join("sovereign-duress.db"),
        }
    }

    fn encrypted_store(
        &self,
        raw: Arc<dyn GraphDB>,
        device_key: Arc<DeviceKey>,
        kek: Arc<Kek>,
        persona: PersonaKind,
    ) -> Result<Arc<EncryptedGraphDB>> {
        let dir = self.crypto_dir();
        let suffix = match persona {
            PersonaKind::Primary => "",
            PersonaKind::Duress => ".duress",
        };
        let key_db = |name: &str| -> Result<Arc<RwLock<KeyDatabase>>> {
            let path = dir.join(format!("keys{name}{suffix}.db"));
            let db = if path.exists() { KeyDatabase::load(&path, &kek)? } else { KeyDatabase::new(path) };
            Ok(Arc::new(RwLock::new(db)))
        };
        let index_key = IndexKey::load_or_create(dir.join(format!("index{suffix}.key")), &kek, &device_key)?;
        Ok(Arc::new(EncryptedGraphDB::new(
            raw,
            key_db("")?,
            key_db(".messages")?,
            key_db(".threads")?,
            key_db(".conversations")?,
            key_db(".contacts")?,
            key_db(".share_records")?,
            kek,
            Arc::new(index_key),
            device_key,
        )))
    }
}
