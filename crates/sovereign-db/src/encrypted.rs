//! Transparent encryption layer around any GraphDB implementation.
//!
//! Decorator pattern: wraps an inner GraphDB, encrypting document content
//! on write and decrypting on read. Thread/relationship/milestone operations
//! pass through unmodified.

use std::sync::Arc;

use async_trait::async_trait;
use base64::Engine;
use sovereign_crypto::aead;
use sovereign_crypto::device_key::DeviceKey;
use sovereign_crypto::index_key::{self, IndexKey};
use sovereign_crypto::kek::Kek;
use sovereign_crypto::key_db::KeyDatabase;
use tokio::sync::RwLock;

use crate::error::{DbError, DbResult};
use crate::schema::{
    ChannelType, Commit, Contact, Conversation, Document, DocumentPatch, Entity, EntityKind,
    MailAddition, Message, Milestone, PiiRecord, PurgeMarker, ReadStatus, RelatedTo, RelationType, ReviewState, RowRecovery, ShareRecord,
    SourceRef, SuggestedLink, SuggestionSource, SuggestionStatus, Thread,
};
use crate::traits::GraphDB;

/// Cap on tokens emitted per message into the blind-index. Bounds storage cost
/// on pathological inputs; chosen wide enough not to truncate normal chat.
const MESSAGE_TOKEN_CAP: usize = 256;

/// A document row that exists but cannot be decrypted (v0.0.12 item 7, V1):
/// what [`EncryptedGraphDB::list_documents_including_deleted_and_undecryptable`]
/// gives beside the readable rows. Only what is stored in clear: no title, no
/// content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UndecryptableDocument {
    /// The row's id, as `Document::id_string` gives it (`document:…`).
    pub id: String,
    /// The row's last modified date (stored in clear).
    pub modified_at: chrono::DateTime<chrono::Utc>,
    /// Whether the row is in the trash (a tombstone).
    pub deleted: bool,
}

/// A GraphDB wrapper that encrypts/decrypts content transparently.
///
/// Per-entity-type key databases (separate `KeyDatabase` files, separate
/// `RwLock`s) keep message and document encryption paths from contending for
/// the same lock. After Phase 2b, threads/conversations/contacts/share_records
/// each have their own KeyDatabase as well.
pub struct EncryptedGraphDB {
    inner: Arc<dyn GraphDB>,
    key_db: Arc<RwLock<KeyDatabase>>,
    messages_key_db: Arc<RwLock<KeyDatabase>>,
    threads_key_db: Arc<RwLock<KeyDatabase>>,
    conversations_key_db: Arc<RwLock<KeyDatabase>>,
    contacts_key_db: Arc<RwLock<KeyDatabase>>,
    share_records_key_db: Arc<RwLock<KeyDatabase>>,
    kek: Arc<Kek>,
    index_key: Arc<IndexKey>,
    /// Needed to persist `KeyDatabase` files: each key DB is encrypted at rest
    /// under the DeviceKey on every save. Without this, keys minted at runtime
    /// would only live in memory and any encrypted row would become unreadable
    /// after app restart.
    device_key: Arc<DeviceKey>,
}

/// The failed decryptions of each open store (see
/// [`EncryptedGraphDB::undecryptable_rows_met`]), keyed by the store's own
/// index key: kept beside the struct, not in it, so the struct's shape (which
/// tests build field by field) is unchanged. An entry goes with its store.
static UNDECRYPTABLE: std::sync::Mutex<Vec<(std::sync::Weak<IndexKey>, usize)>> = std::sync::Mutex::new(Vec::new());

impl EncryptedGraphDB {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        inner: Arc<dyn GraphDB>,
        key_db: Arc<RwLock<KeyDatabase>>,
        messages_key_db: Arc<RwLock<KeyDatabase>>,
        threads_key_db: Arc<RwLock<KeyDatabase>>,
        conversations_key_db: Arc<RwLock<KeyDatabase>>,
        contacts_key_db: Arc<RwLock<KeyDatabase>>,
        share_records_key_db: Arc<RwLock<KeyDatabase>>,
        kek: Arc<Kek>,
        index_key: Arc<IndexKey>,
        device_key: Arc<DeviceKey>,
    ) -> Self {
        Self {
            inner,
            key_db,
            messages_key_db,
            threads_key_db,
            conversations_key_db,
            contacts_key_db,
            share_records_key_db,
            kek,
            index_key,
            device_key,
        }
    }

    // C-MEDIA (spec ch. 03, *The media store*; keys within ch. 07): the media
    // store wraps each medium's key under this store's KEK, as this store
    // wraps its document keys, so it opens with this store and nothing else.
    // The KEK stays here: three narrow operations, and no accessor to it.

    /// A fresh random key for one medium, and that key wrapped by this
    /// store's KEK.
    pub fn new_medium_key(
        &self,
    ) -> std::io::Result<(sovereign_crypto::document_key::DocumentKey, sovereign_crypto::document_key::WrappedDocumentKey)>
    {
        sovereign_crypto::media_seal::MediaKeys::new_medium_key(&*self.kek)
    }

    /// A medium's key, unwrapped by this store's KEK.
    pub fn unwrap_medium_key(
        &self,
        wrapped: &sovereign_crypto::document_key::WrappedDocumentKey,
    ) -> std::io::Result<sovereign_crypto::document_key::DocumentKey> {
        sovereign_crypto::media_seal::MediaKeys::unwrap_medium_key(&*self.kek, wrapped)
    }

    /// The key that names the media store's files, derived from this store's
    /// KEK (domain-separated); never the KEK itself.
    pub fn medium_name_key(&self) -> [u8; 32] {
        sovereign_crypto::media_seal::MediaKeys::medium_name_key(&*self.kek)
    }

    /// Counts one failed decryption against this store.
    fn count_undecryptable(&self) {
        let mut all = UNDECRYPTABLE.lock().unwrap_or_else(|e| e.into_inner());
        all.retain(|(k, _)| k.strong_count() > 0);
        let me = Arc::as_ptr(&self.index_key);
        match all.iter_mut().find(|(k, _)| k.as_ptr() == me) {
            Some((_, n)) => *n += 1,
            None => all.push((Arc::downgrade(&self.index_key), 1)),
        }
    }

    /// Encrypt content under a per-entity key from the given key DB. Generates
    /// a fresh nonce per call (safe with random nonces under XChaCha20-Poly1305).
    ///
    /// When a new entity key is minted, the key DB is persisted to disk before
    /// returning. Otherwise restart loses the key and the encrypted row
    /// becomes permanently unreadable. Save failure is logged and falls
    /// through — the row is still encryptable in this session; recovery is
    /// the next time the same entity gets touched (which will re-mint).
    /// A mail addition as stored, its value opened. A value in clear below this layer was not
    /// written through it and is not trusted: it reads as empty.
    async fn open_mail_addition(&self, row: MailAddition) -> DbResult<MailAddition> {
        let mut row = row;
        let id = row.id_string().ok_or_else(|| DbError::Query("a mail addition without an id".into()))?;
        row.value = match row.value_nonce.take() {
            Some(nonce) => self.decrypt_with(&self.contacts_key_db, &id, &row.value, &nonce).await?,
            None => String::new(),
        };
        Ok(row)
    }

    async fn encrypt_with(
        &self,
        key_db: &Arc<RwLock<KeyDatabase>>,
        entity_id: &str,
        plaintext: &[u8],
    ) -> DbResult<(String, String)> {
        let mut kdb = key_db.write().await;
        let (entity_key, minted) = if kdb.contains(entity_id) {
            (
                kdb.unwrap_current(entity_id, &self.kek)
                    .map_err(|e| DbError::Query(format!("key unwrap failed: {e}")))?,
                false,
            )
        } else {
            let epoch = kdb
                .get_all(entity_id)
                .map(|keys| keys.len() as u32 + 1)
                .unwrap_or(1);
            (
                kdb.create_document_key(entity_id, &self.kek, epoch)
                    .map_err(|e| DbError::Query(format!("key creation failed: {e}")))?,
                true,
            )
        };

        if minted {
            // CRYPTO-002: if we just minted a key but cannot persist it, the row
            // would be encrypted under a key that only exists in memory and
            // vanishes on restart — silent, unrecoverable ciphertext (data
            // loss). Fail the write instead, so the caller surfaces the error
            // and the row is never stored under an unsaved key.
            // Sealed under the KEK — the content-chain root — so guardian
            // recovery can reopen it without the passphrase (spec §Encryption
            // Scheme). The DeviceKey is used only for the commit MAC, not for
            // content-key storage.
            kdb.save(&self.kek).map_err(|e| {
                DbError::Query(format!(
                    "key DB save failed after minting key for {entity_id}: {e}"
                ))
            })?;
        }

        let (ciphertext, nonce) = aead::encrypt(plaintext, entity_key.as_bytes())
            .map_err(|e| DbError::Query(format!("encryption failed: {e}")))?;

        let b64 = base64::engine::general_purpose::STANDARD;
        Ok((b64.encode(&ciphertext), b64.encode(&nonce)))
    }

    /// Decrypt content with the given key DB. `nonce_b64` must be a 24-byte
    /// XChaCha20 nonce. Returns the plaintext as a UTF-8 String.
    ///
    /// Every failure is counted ([`Self::undecryptable_rows_met`]): whatever
    /// the caller does with it (a listing skips the row, DB-M1), it is never
    /// lost from view.
    async fn decrypt_with(
        &self,
        key_db: &Arc<RwLock<KeyDatabase>>,
        entity_id: &str,
        ciphertext_b64: &str,
        nonce_b64: &str,
    ) -> DbResult<String> {
        let r = self.decrypt_with_uncounted(key_db, entity_id, ciphertext_b64, nonce_b64).await;
        if r.is_err() {
            self.count_undecryptable();
        }
        r
    }

    async fn decrypt_with_uncounted(
        &self,
        key_db: &Arc<RwLock<KeyDatabase>>,
        entity_id: &str,
        ciphertext_b64: &str,
        nonce_b64: &str,
    ) -> DbResult<String> {
        let b64 = base64::engine::general_purpose::STANDARD;
        let ciphertext = b64.decode(ciphertext_b64)
            .map_err(|e| DbError::Query(format!("base64 decode ciphertext: {e}")))?;
        let nonce_bytes = b64.decode(nonce_b64)
            .map_err(|e| DbError::Query(format!("base64 decode nonce: {e}")))?;

        if nonce_bytes.len() != 24 {
            return Err(DbError::Query(format!(
                "invalid nonce length: expected 24, got {}",
                nonce_bytes.len()
            )));
        }
        let mut nonce = [0u8; 24];
        nonce.copy_from_slice(&nonce_bytes);

        let kdb = key_db.read().await;
        let entity_key = kdb.unwrap_current(entity_id, &self.kek)
            .map_err(|e| DbError::Query(format!("key unwrap failed: {e}")))?;

        let plaintext = aead::decrypt(&ciphertext, &nonce, entity_key.as_bytes())
            .map_err(|e| DbError::Query(format!("decryption failed: {e}")))?;

        String::from_utf8(plaintext)
            .map_err(|e| DbError::Query(format!("UTF-8 decode failed: {e}")))
    }

    // -- Document key-db shims (preserve existing call sites) --

    async fn encrypt_content(&self, doc_id: &str, plaintext: &str) -> DbResult<(String, String)> {
        self.encrypt_with(&self.key_db, doc_id, plaintext.as_bytes()).await
    }

    async fn decrypt_content(&self, doc_id: &str, ciphertext_b64: &str, nonce_b64: &str) -> DbResult<String> {
        self.decrypt_with(&self.key_db, doc_id, ciphertext_b64, nonce_b64).await
    }

    // -- Message helpers --

    /// Decrypt a message's encrypted fields in-place. Idempotent on rows with
    /// no body_nonce (treated as plaintext / unencrypted legacy rows).
    async fn decrypt_message(&self, mut msg: Message) -> DbResult<Message> {
        let msg_id = msg.id.as_ref()
            .map(|t| crate::schema::thing_to_raw(t))
            .unwrap_or_default();
        if msg_id.is_empty() {
            return Ok(msg);
        }
        if let Some(nonce) = msg.body_nonce.take() {
            msg.body = self.decrypt_with(&self.messages_key_db, &msg_id, &msg.body, &nonce).await?;
        }
        if let (Some(subject_ct), Some(nonce)) = (msg.subject.take(), msg.subject_nonce.take()) {
            msg.subject = Some(self.decrypt_with(&self.messages_key_db, &msg_id, &subject_ct, &nonce).await?);
        }
        if let (Some(html_ct), Some(nonce)) = (msg.body_html.take(), msg.body_html_nonce.take()) {
            msg.body_html = Some(self.decrypt_with(&self.messages_key_db, &msg_id, &html_ct, &nonce).await?);
        }
        // body_token_hashes are not user-visible — clear so callers can't accidentally re-emit them.
        msg.body_token_hashes.clear();
        Ok(msg)
    }

    async fn decrypt_messages(&self, msgs: Vec<Message>) -> DbResult<Vec<Message>> {
        let mut out = Vec::with_capacity(msgs.len());
        for m in msgs {
            let id = m.id_string().unwrap_or_default();
            match self.decrypt_message(m).await {
                Ok(m) => out.push(m),
                Err(e) => tracing::warn!("skipping undecryptable message {id} in list (DB-M1): {e}"),
            }
        }
        Ok(out)
    }

    /// Hash the (lowercased, deduped) tokens in `text` using the per-DB index key.
    /// FC3: the blind index of a remembered choice's name, as find-or-create
    /// compares it (ignoring case and surrounding spaces).
    fn choice_index(&self, name: &str) -> String {
        let compared = name.trim().to_lowercase();
        let b64 = self.index_key.hash_token(format!("thread-choice\n{compared}").as_bytes());
        // Hex, already in the form the store compares a name in.
        base64::engine::general_purpose::STANDARD
            .decode(&b64)
            .map(|bytes| bytes.iter().map(|b| format!("{b:02x}")).collect())
            .unwrap_or(b64)
    }

    fn token_hashes(&self, text: &str) -> Vec<String> {
        let tokens = index_key::tokenize(text, MESSAGE_TOKEN_CAP);
        tokens.iter().map(|t| self.index_key.hash_token(t.as_bytes())).collect()
    }

    /// Decrypt a document's content and title (if encrypted). Idempotent on
    /// rows with no nonces set (treated as plaintext / legacy).
    async fn decrypt_document(&self, mut doc: Document) -> DbResult<Document> {
        let doc_id = doc.id.as_ref()
            .map(|t| crate::schema::thing_to_raw(t))
            .unwrap_or_default();
        if doc_id.is_empty() {
            return Ok(doc);
        }
        if let Some(nonce) = doc.encryption_nonce.take() {
            doc.content = self.decrypt_content(&doc_id, &doc.content, &nonce).await?;
        }
        if let Some(nonce) = doc.title_nonce.take() {
            doc.title = self.decrypt_content(&doc_id, &doc.title, &nonce).await?;
        }
        doc.title_token_hashes.clear();
        Ok(doc)
    }

    /// Decrypt a list of documents. DB-M1: one undecryptable row must not
    /// brick the whole list (a single corrupted row would make the entire
    /// workspace fail to load) — skip it with a warning and return the rest.
    /// Single-row reads (`get_document`) stay hard errors.
    async fn decrypt_documents(&self, docs: Vec<Document>) -> DbResult<Vec<Document>> {
        let mut result = Vec::with_capacity(docs.len());
        for doc in docs {
            let id = doc.id_string().unwrap_or_default();
            match self.decrypt_document(doc).await {
                Ok(d) => result.push(d),
                Err(e) => tracing::warn!(
                    "skipping undecryptable document {id} in list (DB-M1): {e}"
                ),
            }
        }
        Ok(result)
    }

    /// How many rows this store has met and could not decrypt since it was
    /// opened, over every read (lists and gets, every entity type): the rows
    /// a listing skips (DB-M1) are counted here, never lost (C-AREA, open vs
    /// write). Under C-AREA a
    /// session's store holds only its own rows, so this is zero.
    ///
    /// Counted at the one decryption every read goes through: a row is
    /// counted each time a read meets it (a row met twice counts twice), and
    /// the first field that fails ends the row's read.
    pub fn undecryptable_rows_met(&self) -> usize {
        let all = UNDECRYPTABLE.lock().unwrap_or_else(|e| e.into_inner());
        let me = Arc::as_ptr(&self.index_key);
        all.iter().find(|(k, _)| k.as_ptr() == me).map_or(0, |(_, n)| *n)
    }

    /// Every document row, tombstones included, as
    /// `list_documents_including_deleted` gives the readable ones — and,
    /// beside them, each row that exists but cannot be decrypted, by id and
    /// last modified date (v0.0.12 item 7, V1: the one-time conversion counts
    /// and lists them). The ordinary listings still skip such a row with a
    /// warning (DB-M1); this one names it instead. Nothing of an
    /// undecryptable row's title or content is returned.
    pub async fn list_documents_including_deleted_and_undecryptable(
        &self,
    ) -> DbResult<(Vec<Document>, Vec<UndecryptableDocument>)> {
        let docs = self.inner.list_documents_including_deleted().await?;
        let mut readable = Vec::with_capacity(docs.len());
        let mut undecryptable = Vec::new();
        for doc in docs {
            let id = doc.id_string().unwrap_or_default();
            let modified_at = doc.modified_at;
            let deleted = doc.deleted_at.is_some();
            match self.decrypt_document(doc).await {
                Ok(d) => readable.push(d),
                Err(e) => {
                    tracing::warn!("undecryptable document {id} listed apart (v0.0.12 item 7): {e}");
                    undecryptable.push(UndecryptableDocument { id, modified_at, deleted });
                }
            }
        }
        Ok((readable, undecryptable))
    }

    // -- Thread helpers --

    async fn decrypt_thread(&self, mut thread: Thread) -> DbResult<Thread> {
        let id = thread.id.as_ref()
            .map(|t| crate::schema::thing_to_raw(t))
            .unwrap_or_default();
        if id.is_empty() {
            return Ok(thread);
        }
        if let Some(nonce) = thread.name_nonce.take() {
            thread.name = self.decrypt_with(&self.threads_key_db, &id, &thread.name, &nonce).await?;
        }
        if let Some(nonce) = thread.description_nonce.take() {
            thread.description = self.decrypt_with(&self.threads_key_db, &id, &thread.description, &nonce).await?;
        }
        thread.name_token_hashes.clear();
        Ok(thread)
    }

    async fn decrypt_threads(&self, threads: Vec<Thread>) -> DbResult<Vec<Thread>> {
        let mut out = Vec::with_capacity(threads.len());
        for t in threads {
            let id = t.id_string().unwrap_or_default();
            match self.decrypt_thread(t).await {
                Ok(t) => out.push(t),
                Err(e) => tracing::warn!("skipping undecryptable thread {id} in list (DB-M1): {e}"),
            }
        }
        Ok(out)
    }

    // -- Conversation helpers --

    async fn decrypt_conversation(&self, mut conv: Conversation) -> DbResult<Conversation> {
        let id = conv.id.as_ref()
            .map(|t| crate::schema::thing_to_raw(t))
            .unwrap_or_default();
        if id.is_empty() {
            return Ok(conv);
        }
        if let Some(nonce) = conv.title_nonce.take() {
            conv.title = self.decrypt_with(&self.conversations_key_db, &id, &conv.title, &nonce).await?;
        }
        Ok(conv)
    }

    async fn decrypt_conversations(&self, convs: Vec<Conversation>) -> DbResult<Vec<Conversation>> {
        let mut out = Vec::with_capacity(convs.len());
        for c in convs {
            let id = c.id_string().unwrap_or_default();
            match self.decrypt_conversation(c).await {
                Ok(c) => out.push(c),
                Err(e) => tracing::warn!("skipping undecryptable conversation {id} in list (DB-M1): {e}"),
            }
        }
        Ok(out)
    }

    // -- Contact helpers --

    async fn decrypt_contact(&self, mut contact: Contact) -> DbResult<Contact> {
        let id = contact.id.as_ref()
            .map(|t| crate::schema::thing_to_raw(t))
            .unwrap_or_default();
        if id.is_empty() {
            return Ok(contact);
        }
        if let Some(nonce) = contact.name_nonce.take() {
            contact.name = self.decrypt_with(&self.contacts_key_db, &id, &contact.name, &nonce).await?;
        }
        // Notes encryption pre-dated Phase 2b under the documents key DB; from
        // 2b onward notes are encrypted under the contacts key DB. Until the
        // wiring slice migrates desktop rows, neither path produces ciphertext
        // in practice (EncryptedGraphDB isn't instantiated at runtime). Tests
        // exercise the contacts-key-DB path.
        if let Some(nonce) = contact.encryption_nonce.take() {
            contact.notes = self.decrypt_with(&self.contacts_key_db, &id, &contact.notes, &nonce).await?;
        }
        // ATREST-002: decrypt the addresses blob back into the Vec.
        if let Some(nonce) = contact.addresses_nonce.take() {
            if let Some(ct) = contact.addresses_encrypted.take() {
                let json = self.decrypt_with(&self.contacts_key_db, &id, &ct, &nonce).await?;
                contact.addresses = serde_json::from_str(&json)
                    .map_err(|e| DbError::Query(format!("decrypt contact addresses: {e}")))?;
            }
        }
        Ok(contact)
    }

    /// ATREST-002: encrypt a contact's addresses under the contacts key DB and
    /// persist them (clearing the plaintext field on disk). Empty input is a
    /// no-op — nothing sensitive to protect.
    async fn encrypt_contact_addresses(
        &self,
        id: &str,
        addresses: &[crate::schema::ChannelAddress],
    ) -> DbResult<()> {
        if addresses.is_empty() {
            return Ok(());
        }
        let json = serde_json::to_string(addresses)
            .map_err(|e| DbError::Query(format!("serialize contact addresses: {e}")))?;
        let (ct, nonce) = self
            .encrypt_with(&self.contacts_key_db, id, json.as_bytes())
            .await?;
        self.inner
            .set_contact_addresses_encryption(id, &ct, &nonce)
            .await
    }

    /// AUTOCOMMIT-001: canonical bytes a commit's tamper-evidence MAC covers.
    /// Excludes the `signature` field itself and the timestamp (display metadata
    /// that need not round-trip byte-exactly); binds the document id, parent,
    /// message and the snapshot — the tamper-relevant content. Length-prefixed.
    fn commit_mac_bytes(commit: &Commit) -> Vec<u8> {
        // v2 canonical when the snapshot carries nonce fields (C1): the nonces
        // and title blind-index are restore-critical, so they must be under
        // the MAC — otherwise a disk-write attacker could swap them and turn
        // a verified restore into corruption. Legacy nonce-less commits keep
        // verifying under the original v1 canonical.
        let v2 = commit.snapshot.content_nonce.is_some()
            || commit.snapshot.title_nonce.is_some()
            || !commit.snapshot.title_token_hashes.is_empty();
        let mut out = Vec::with_capacity(160 + commit.snapshot.content.len());
        out.extend_from_slice(if v2 {
            b"sovereign-commit-mac-fields:v2".as_slice()
        } else {
            b"sovereign-commit-mac-fields:v1".as_slice()
        });
        let joined_hashes = commit.snapshot.title_token_hashes.join(",");
        let mut fields = vec![
            commit.document_id.as_str(),
            commit.parent_commit.as_deref().unwrap_or(""),
            commit.message.as_str(),
            commit.snapshot.document_id.as_str(),
            commit.snapshot.title.as_str(),
            commit.snapshot.content.as_str(),
        ];
        if v2 {
            fields.push(commit.snapshot.content_nonce.as_deref().unwrap_or(""));
            fields.push(commit.snapshot.title_nonce.as_deref().unwrap_or(""));
            fields.push(joined_hashes.as_str());
        }
        for field in fields {
            out.extend_from_slice(&(field.len() as u32).to_le_bytes());
            out.extend_from_slice(field.as_bytes());
        }
        out.push(commit.parent_commit.is_some() as u8);
        out
    }

    /// True if the commit's MAC verifies — or it's a legacy unsigned commit
    /// (`signature == None`), tolerated so pre-MAC history still reads. (A
    /// local attacker who strips the signature to look "legacy" is a known,
    /// documented residual — the precondition is DB-write access.)
    fn commit_mac_ok(&self, commit: &Commit) -> bool {
        match &commit.signature {
            Some(sig) => sovereign_crypto::mac::verify_device_mac(
                &self.device_key,
                &Self::commit_mac_bytes(commit),
                sig,
            ),
            None => true,
        }
    }

    /// Decrypt a commit's snapshot for display (C1: the History panel shows
    /// snapshot previews, so commits read through this layer must be
    /// plaintext). Best-effort: legacy nonce-less snapshots and decrypt
    /// failures are returned as-is with a warning — history listing must not
    /// error out over one unreadable snapshot. MAC verification happens on
    /// the at-rest fields BEFORE this runs.
    async fn decrypt_commit_snapshot(&self, mut commit: Commit) -> Commit {
        let doc_id = commit.snapshot.document_id.clone();
        if let Some(nonce) = commit.snapshot.content_nonce.take() {
            match self.decrypt_content(&doc_id, &commit.snapshot.content, &nonce).await {
                Ok(plain) => commit.snapshot.content = plain,
                Err(e) => {
                    tracing::warn!("commit {} snapshot content undecryptable: {e}",
                        commit.id_string().unwrap_or_default());
                    commit.snapshot.content_nonce = Some(nonce);
                }
            }
        }
        if let Some(nonce) = commit.snapshot.title_nonce.take() {
            match self.decrypt_content(&doc_id, &commit.snapshot.title, &nonce).await {
                Ok(plain) => commit.snapshot.title = plain,
                Err(e) => {
                    tracing::warn!("commit {} snapshot title undecryptable: {e}",
                        commit.id_string().unwrap_or_default());
                    commit.snapshot.title_nonce = Some(nonce);
                }
            }
        }
        commit.snapshot.title_token_hashes.clear();
        commit
    }

    /// Log if a signed commit fails its integrity check (local tampering).
    fn warn_if_commit_tampered(&self, commit: &Commit) {
        if !self.commit_mac_ok(commit) {
            tracing::error!(
                "commit {} integrity check FAILED — possible local version-history tampering (AUTOCOMMIT-001)",
                commit.id_string().unwrap_or_default()
            );
        }
    }

    async fn decrypt_contacts(&self, contacts: Vec<Contact>) -> DbResult<Vec<Contact>> {
        let mut out = Vec::with_capacity(contacts.len());
        for c in contacts {
            let id = c.id_string().unwrap_or_default();
            match self.decrypt_contact(c).await {
                Ok(c) => out.push(c),
                Err(e) => tracing::warn!("skipping undecryptable contact {id} in list (DB-M1): {e}"),
            }
        }
        Ok(out)
    }

    // -- ShareRecord helpers --

    async fn decrypt_share_record(&self, mut rec: ShareRecord) -> DbResult<ShareRecord> {
        let id = rec.id.as_ref()
            .map(|t| crate::schema::thing_to_raw(t))
            .unwrap_or_default();
        if id.is_empty() {
            return Ok(rec);
        }
        if let (Some(url_ct), Some(nonce)) = (rec.via_url.take(), rec.via_url_nonce.take()) {
            rec.via_url = Some(self.decrypt_with(&self.share_records_key_db, &id, &url_ct, &nonce).await?);
        }
        // The address of a recipient no contact holds (C-SEND SN8), sealed as `via_url` is; its key
        // is the record's own, under a name of its own.
        if let (Some(ct), Some(nonce)) = (rec.to_address.take(), rec.to_address_nonce.take()) {
            rec.to_address = Some(self.decrypt_with(&self.share_records_key_db, &address_key_name(&id), &ct, &nonce).await?);
        }
        Ok(rec)
    }

    async fn decrypt_share_records(&self, recs: Vec<ShareRecord>) -> DbResult<Vec<ShareRecord>> {
        let mut out = Vec::with_capacity(recs.len());
        for r in recs {
            out.push(self.decrypt_share_record(r).await?);
        }
        Ok(out)
    }
}

/// A commit's integrity, checked over its at-rest fields (AUTOCOMMIT-001).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommitIntegrity {
    /// The MAC verifies under this device's key.
    Verified,
    /// A legacy commit made before commits were MAC'd.
    Unsigned,
    /// The MAC does not verify: tampered, forged, or from another key.
    Invalid,
}

impl EncryptedGraphDB {
    fn commit_integrity(&self, commit: &Commit) -> CommitIntegrity {
        match &commit.signature {
            None => CommitIntegrity::Unsigned,
            Some(_) if self.commit_mac_ok(commit) => CommitIntegrity::Verified,
            Some(_) => CommitIntegrity::Invalid,
        }
    }

    /// A document's commits, newest first, each with its integrity (checked
    /// before the snapshot is decrypted, on the fields as stored). A snapshot
    /// that cannot be decrypted keeps its `content_nonce` set.
    pub async fn list_document_commits_checked(
        &self,
        doc_id: &str,
    ) -> DbResult<Vec<(Commit, CommitIntegrity)>> {
        let commits = self.inner.list_document_commits(doc_id).await?;
        let mut out = Vec::with_capacity(commits.len());
        for c in commits {
            let integrity = self.commit_integrity(&c);
            out.push((self.decrypt_commit_snapshot(c).await, integrity));
        }
        Ok(out)
    }

    /// One commit with its integrity (see [`Self::list_document_commits_checked`]).
    pub async fn get_commit_checked(&self, commit_id: &str) -> DbResult<(Commit, CommitIntegrity)> {
        let c = self.inner.get_commit(commit_id).await?;
        let integrity = self.commit_integrity(&c);
        Ok((self.decrypt_commit_snapshot(c).await, integrity))
    }

    /// Crypto-shredding (C-DOC G13): forgets every key of a document and
    /// persists the key database, so no copy of its ciphertext can be opened
    /// again. Returns whether a key was there.
    pub async fn shred_document_key(&self, doc_id: &str) -> DbResult<bool> {
        let mut kdb = self.key_db.write().await;
        let had = kdb.remove(doc_id);
        if had {
            kdb.save(&self.kek).map_err(|e| {
                DbError::Query(format!("key DB save failed after shredding {doc_id}: {e}"))
            })?;
        }
        Ok(had)
    }
}

/// The name a share record's recipient address is sealed under: its own key, beside the one its
/// `via_url` uses (C-SEND SN8).
fn address_key_name(record_id: &str) -> String {
    format!("{record_id}#to_address")
}

#[async_trait]
impl GraphDB for EncryptedGraphDB {
    async fn connect(&self) -> DbResult<()> {
        self.inner.connect().await
    }

    async fn init_schema(&self) -> DbResult<()> {
        self.inner.init_schema().await
    }

    async fn create_document(&self, doc: Document) -> DbResult<Document> {
        // Compute title hashes from plaintext before we lose them.
        let title_hashes = self.token_hashes(&doc.title);

        // H-db2: NEVER write the plaintext title/content to the raw store.
        // The old shape (insert plaintext → overwrite with ciphertext) left a
        // crash window in which the row was permanently plaintext at rest, and
        // even without a crash the plaintext lingers in RocksDB's WAL/older
        // SSTs until compaction. Insert with the sensitive fields BLANKED, then
        // fill ciphertext under the minted id. A crash now fails closed (empty
        // field, never plaintext).
        let plain_title = doc.title.clone();
        let plain_content = doc.content.clone();
        let mut blanked = doc;
        blanked.title = String::new();
        blanked.content = String::new();

        let mut created = self.inner.create_document(blanked).await?;
        let doc_id = created.id.as_ref()
            .map(|t| crate::schema::thing_to_raw(t))
            .unwrap_or_default();

        // Encrypt content and persist it TOGETHER with its nonce — without the
        // nonce the row would read back as raw ciphertext (decrypt_document
        // treats nonce-less rows as plaintext/legacy).
        let (encrypted_content, content_nonce) = self.encrypt_content(&doc_id, &plain_content).await?;
        self.inner.set_document_content_encryption(&doc_id, &encrypted_content, &content_nonce).await?;

        // Encrypt title separately and write through the dedicated setter, which
        // also stores the blind-index token hashes for search.
        let (title_ct, title_nonce) = self.encrypt_with(
            &self.key_db, &doc_id, plain_title.as_bytes(),
        ).await?;
        self.inner.set_document_title_encryption(
            &doc_id, &title_ct, &title_nonce, &title_hashes,
        ).await?;

        // Return the caller's plaintext view (the raw row is ciphertext).
        created.title = plain_title;
        created.content = plain_content;
        Ok(created)
    }

    async fn create_document_with_id(&self, doc: Document) -> DbResult<bool> {
        // `doc` arrives with PLAINTEXT title/content (the sync boundary, the
        // document service). The id is known, so the row's key can be minted
        // and both fields sealed BEFORE the insert: the row lands in ONE
        // statement, already encrypted. (H-db2: plaintext never at rest; C-DOC
        // G4: no blanked row left listed by a crash between insert and fill.)
        let doc_id = doc
            .id_string()
            .ok_or_else(|| DbError::Query("create_document_with_id: doc.id unset".into()))?;
        let title_hashes = self.token_hashes(&doc.title);
        let (content_ct, content_nonce) = self.encrypt_content(&doc_id, &doc.content).await?;
        let (title_ct, title_nonce) =
            self.encrypt_with(&self.key_db, &doc_id, doc.title.as_bytes()).await?;
        let mut sealed = doc;
        sealed.title = title_ct;
        sealed.title_nonce = Some(title_nonce);
        sealed.title_token_hashes = title_hashes;
        sealed.content = content_ct;
        sealed.encryption_nonce = Some(content_nonce);
        self.inner.create_document_with_id(sealed).await
    }

    async fn get_document(&self, id: &str) -> DbResult<Document> {
        let doc = self.inner.get_document(id).await?;
        self.decrypt_document(doc).await
    }

    async fn list_documents(&self, thread_id: Option<&str>) -> DbResult<Vec<Document>> {
        let docs = self.inner.list_documents(thread_id).await?;
        self.decrypt_documents(docs).await
    }

    async fn update_document(
        &self,
        id: &str,
        title: Option<&str>,
        content: Option<&str>,
    ) -> DbResult<Document> {
        if let Some(plaintext) = content {
            // Persist ciphertext and nonce together (see create_document).
            let (ct, nonce) = self.encrypt_content(id, plaintext).await?;
            self.inner.set_document_content_encryption(id, &ct, &nonce).await?;
        }

        // Bump modified_at and fetch the row (field writes happened above).
        let mut doc = self.inner.update_document(id, None, None).await?;

        // If the caller passed a new title, encrypt + update token hashes via the dedicated setter.
        if let Some(plaintext_title) = title {
            let hashes = self.token_hashes(plaintext_title);
            let (title_ct, title_nonce) = self.encrypt_with(
                &self.key_db, id, plaintext_title.as_bytes(),
            ).await?;
            self.inner.set_document_title_encryption(id, &title_ct, &title_nonce, &hashes).await?;
            // Refresh — the doc we hold above pre-dates the title setter.
            doc = self.inner.get_document(id).await?;
        }

        self.decrypt_document(doc).await
    }

    async fn delete_document(&self, id: &str) -> DbResult<()> {
        self.inner.delete_document(id).await
    }

    async fn update_document_position(&self, id: &str, x: f32, y: f32) -> DbResult<()> {
        self.inner.update_document_position(id, x, y).await
    }

    async fn set_document_pinned(&self, id: &str, pinned: bool) -> DbResult<()> {
        // pinned is plaintext metadata — delegate straight through.
        self.inner.set_document_pinned(id, pinned).await
    }

    async fn search_documents_by_title(&self, query: &str) -> DbResult<Vec<Document>> {
        // Phase 2b: titles are encrypted, so the plaintext CONTAINS path can no
        // longer hit anything. Tokenize the query and route through the
        // blind-index lookup on `title_token_hashes`.
        let hashes = self.token_hashes(query);
        if hashes.is_empty() {
            return Ok(Vec::new());
        }
        let docs = self.inner.search_documents_by_title_token_hashes(&hashes).await?;
        self.decrypt_documents(docs).await
    }

    async fn search_documents_by_title_token_hashes(
        &self,
        hashes: &[String],
    ) -> DbResult<Vec<Document>> {
        let docs = self.inner.search_documents_by_title_token_hashes(hashes).await?;
        self.decrypt_documents(docs).await
    }

    /// Every blind-index candidate for `title` (all, decrypted). A title with
    /// no indexable token (every word shorter than three characters) has no
    /// blind-index key: every live document is then a candidate, and the
    /// resolver's exact comparison decides.
    async fn document_title_candidates(&self, title: &str) -> DbResult<Vec<Document>> {
        let hashes = self.token_hashes(title.trim());
        if hashes.is_empty() {
            let all = self.list_documents(None).await?;
            return Ok(all.into_iter().filter(|d| d.deleted_at.is_none()).collect());
        }
        self.document_title_candidates_by_token_hashes(&hashes).await
    }

    async fn document_title_candidates_by_token_hashes(&self, hashes: &[String]) -> DbResult<Vec<Document>> {
        let docs = self.inner.document_title_candidates_by_token_hashes(hashes).await?;
        self.decrypt_documents(docs).await
    }

    async fn set_document_title_encryption(
        &self,
        id: &str,
        title_ciphertext: &str,
        title_nonce: &str,
        title_token_hashes: &[String],
    ) -> DbResult<()> {
        self.inner.set_document_title_encryption(
            id, title_ciphertext, title_nonce, title_token_hashes,
        ).await
    }

    async fn set_document_content_encryption(
        &self,
        id: &str,
        content_ciphertext: &str,
        content_nonce: &str,
    ) -> DbResult<()> {
        self.inner.set_document_content_encryption(
            id, content_ciphertext, content_nonce,
        ).await
    }

    async fn update_document_reliability(
        &self,
        id: &str,
        source_url: Option<&str>,
        classification: Option<&str>,
        score: Option<f32>,
        assessment_json: Option<&str>,
    ) -> DbResult<Document> {
        let doc = self.inner.update_document_reliability(
            id, source_url, classification, score, assessment_json,
        ).await?;
        self.decrypt_document(doc).await
    }

    // Peer-review markers are plaintext metadata — delegate straight through;
    // only the listing needs to decrypt the documents it returns.
    async fn set_document_peer_review(
        &self,
        doc_id: &str,
        peer: &str,
        prior_commit: Option<&str>,
    ) -> DbResult<()> {
        self.inner.set_document_peer_review(doc_id, peer, prior_commit).await
    }

    async fn set_document_peer_review_assessment(
        &self,
        doc_id: &str,
        assessment_json: &str,
    ) -> DbResult<()> {
        self.inner.set_document_peer_review_assessment(doc_id, assessment_json).await
    }

    async fn clear_document_peer_review(&self, doc_id: &str) -> DbResult<()> {
        self.inner.clear_document_peer_review(doc_id).await
    }

    async fn list_documents_pending_peer_review(&self) -> DbResult<Vec<Document>> {
        let docs = self.inner.list_documents_pending_peer_review().await?;
        self.decrypt_documents(docs).await
    }

    // Row-recovery blobs are AEAD-sealed by the sync layer before they reach
    // the DB, so this decorator delegates straight through — no field-level
    // crypto to apply here.
    async fn stash_row_recovery(
        &self,
        row_id: &str,
        table: &str,
        prior_ciphertext: &str,
        prior_nonce: &str,
        peer: &str,
    ) -> DbResult<String> {
        self.inner.stash_row_recovery(row_id, table, prior_ciphertext, prior_nonce, peer).await
    }

    async fn set_row_recovery_assessment(
        &self,
        recovery_id: &str,
        assessment_json: &str,
    ) -> DbResult<()> {
        self.inner.set_row_recovery_assessment(recovery_id, assessment_json).await
    }

    async fn list_pending_row_recoveries(&self) -> DbResult<Vec<RowRecovery>> {
        self.inner.list_pending_row_recoveries().await
    }

    async fn get_row_recovery(&self, recovery_id: &str) -> DbResult<RowRecovery> {
        self.inner.get_row_recovery(recovery_id).await
    }

    async fn resolve_row_recovery(&self, recovery_id: &str) -> DbResult<()> {
        self.inner.resolve_row_recovery(recovery_id).await
    }

    // -- Threads: encrypt name + description, blind-index on name --

    async fn create_thread(&self, thread: Thread) -> DbResult<Thread> {
        let name_hashes = self.token_hashes(&thread.name);

        // H-db2: blank name/description before the raw insert (see create_document).
        let plain_name = thread.name.clone();
        let plain_desc = thread.description.clone();
        let mut blanked = thread;
        blanked.name = String::new();
        blanked.description = String::new();

        let mut created = self.inner.create_thread(blanked).await?;
        let id = created.id.as_ref()
            .map(|t| crate::schema::thing_to_raw(t))
            .unwrap_or_default();

        let (name_ct, name_nonce) = self.encrypt_with(
            &self.threads_key_db, &id, plain_name.as_bytes(),
        ).await?;
        let (desc_ct, desc_nonce) = self.encrypt_with(
            &self.threads_key_db, &id, plain_desc.as_bytes(),
        ).await?;

        self.inner.set_thread_encryption(
            &id, &name_ct, &name_nonce, &desc_ct, &desc_nonce, &name_hashes,
        ).await?;

        created.name = plain_name;
        created.description = plain_desc;
        Ok(created)
    }

    async fn get_thread(&self, id: &str) -> DbResult<Thread> {
        let thread = self.inner.get_thread(id).await?;
        self.decrypt_thread(thread).await
    }

    async fn list_threads(&self) -> DbResult<Vec<Thread>> {
        let threads = self.inner.list_threads().await?;
        self.decrypt_threads(threads).await
    }

    async fn find_thread_by_name(&self, name: &str) -> DbResult<Option<Thread>> {
        let hashes = self.token_hashes(name);
        if hashes.is_empty() {
            return Ok(None);
        }
        let thread = self.inner.find_thread_by_name_token_hashes(&hashes).await?;
        match thread {
            Some(t) => Ok(Some(self.decrypt_thread(t).await?)),
            None => Ok(None),
        }
    }

    async fn find_thread_by_name_token_hashes(
        &self,
        hashes: &[String],
    ) -> DbResult<Option<Thread>> {
        let thread = self.inner.find_thread_by_name_token_hashes(hashes).await?;
        match thread {
            Some(t) => Ok(Some(self.decrypt_thread(t).await?)),
            None => Ok(None),
        }
    }

    /// Every blind-index candidate for `name` (all, decrypted). A name with no
    /// indexable token (every word shorter than three characters) has no
    /// blind-index key: every live thread is then a candidate, and the
    /// resolver's exact comparison decides.
    async fn thread_name_candidates(&self, name: &str) -> DbResult<Vec<Thread>> {
        let hashes = self.token_hashes(name.trim());
        if hashes.is_empty() {
            let all = self.list_threads().await?;
            return Ok(all.into_iter().filter(|t| t.deleted_at.is_none()).collect());
        }
        self.thread_name_candidates_by_token_hashes(&hashes).await
    }

    async fn thread_name_candidates_by_token_hashes(&self, hashes: &[String]) -> DbResult<Vec<Thread>> {
        let threads = self.inner.thread_name_candidates_by_token_hashes(hashes).await?;
        self.decrypt_threads(threads).await
    }

    async fn update_thread(
        &self,
        id: &str,
        name: Option<&str>,
        description: Option<&str>,
    ) -> DbResult<Thread> {
        // Fetch the existing row in raw form so we can preserve whichever
        // ciphertext field the caller isn't replacing.
        let raw = self.inner.get_thread(id).await?;

        // Determine the plaintext name (either new or existing-decrypted) for hash recomputation.
        let plaintext_name: String = match name {
            Some(n) => n.to_string(),
            None => {
                if let Some(nonce) = &raw.name_nonce {
                    self.decrypt_with(&self.threads_key_db, id, &raw.name, nonce).await?
                } else {
                    raw.name.clone()
                }
            }
        };

        let (name_ct, name_nonce) = self.encrypt_with(
            &self.threads_key_db, id, plaintext_name.as_bytes(),
        ).await?;

        let (desc_ct, desc_nonce) = match description {
            Some(d) => self.encrypt_with(&self.threads_key_db, id, d.as_bytes()).await?,
            None => {
                // Re-encrypt the existing description under a fresh nonce. (Cheap;
                // keeps the row's nonce-policy uniform across UPDATEs.)
                let plain = if let Some(nonce) = &raw.description_nonce {
                    self.decrypt_with(&self.threads_key_db, id, &raw.description, nonce).await?
                } else {
                    raw.description.clone()
                };
                self.encrypt_with(&self.threads_key_db, id, plain.as_bytes()).await?
            }
        };

        let hashes = self.token_hashes(&plaintext_name);

        self.inner.set_thread_encryption(
            id, &name_ct, &name_nonce, &desc_ct, &desc_nonce, &hashes,
        ).await?;

        // The inner update_thread is the place that bumps modified_at — call it
        // with no field changes (None, None) so it just touches the timestamp.
        let updated = self.inner.update_thread(id, None, None).await?;
        self.decrypt_thread(updated).await
    }

    async fn delete_thread(&self, id: &str) -> DbResult<()> {
        self.inner.delete_thread(id).await
    }

    async fn set_thread_encryption(
        &self,
        id: &str,
        name_ciphertext: &str,
        name_nonce: &str,
        description_ciphertext: &str,
        description_nonce: &str,
        name_token_hashes: &[String],
    ) -> DbResult<()> {
        self.inner.set_thread_encryption(
            id, name_ciphertext, name_nonce,
            description_ciphertext, description_nonce, name_token_hashes,
        ).await
    }

    async fn move_document_to_thread(&self, doc_id: &str, new_thread_id: &str) -> DbResult<Document> {
        let doc = self.inner.move_document_to_thread(doc_id, new_thread_id).await?;
        self.decrypt_document(doc).await
    }

    // Relationship operations pass through unchanged
    async fn create_relationship(
        &self,
        from_id: &str,
        to_id: &str,
        relation_type: RelationType,
        strength: f32,
    ) -> DbResult<RelatedTo> {
        self.inner.create_relationship(from_id, to_id, relation_type, strength).await
    }

    async fn list_outgoing_relationships(&self, doc_id: &str) -> DbResult<Vec<RelatedTo>> {
        self.inner.list_outgoing_relationships(doc_id).await
    }

    async fn list_incoming_relationships(&self, doc_id: &str) -> DbResult<Vec<RelatedTo>> {
        self.inner.list_incoming_relationships(doc_id).await
    }

    async fn list_all_relationships(&self) -> DbResult<Vec<RelatedTo>> {
        self.inner.list_all_relationships().await
    }

    async fn traverse(&self, doc_id: &str, depth: u32, limit: u32) -> DbResult<Vec<Document>> {
        let docs = self.inner.traverse(doc_id, depth, limit).await?;
        self.decrypt_documents(docs).await
    }

    // Suggested links: not encrypted (rationale text is AI-generated, not user content)
    async fn create_suggested_link(
        &self,
        from_id: &str,
        to_id: &str,
        relation_type: RelationType,
        strength: f32,
        rationale: &str,
        source: SuggestionSource,
    ) -> DbResult<SuggestedLink> {
        self.inner.create_suggested_link(from_id, to_id, relation_type, strength, rationale, source).await
    }

    async fn list_pending_suggestions(&self) -> DbResult<Vec<SuggestedLink>> {
        self.inner.list_pending_suggestions().await
    }

    async fn list_suggestions_for_document(&self, doc_id: &str) -> DbResult<Vec<SuggestedLink>> {
        self.inner.list_suggestions_for_document(doc_id).await
    }

    async fn resolve_suggestion(
        &self,
        id: &str,
        status: SuggestionStatus,
    ) -> DbResult<SuggestedLink> {
        self.inner.resolve_suggestion(id, status).await
    }

    async fn suggestion_exists(&self, from_id: &str, to_id: &str) -> DbResult<bool> {
        self.inner.suggestion_exists(from_id, to_id).await
    }

    async fn adopt_document(&self, id: &str) -> DbResult<Document> {
        let doc = self.inner.adopt_document(id).await?;
        self.decrypt_document(doc).await
    }

    async fn merge_threads(&self, target_id: &str, source_id: &str) -> DbResult<()> {
        self.inner.merge_threads(target_id, source_id).await
    }

    async fn split_thread(
        &self,
        thread_id: &str,
        doc_ids: &[String],
        new_name: &str,
    ) -> DbResult<Thread> {
        self.inner.split_thread(thread_id, doc_ids, new_name).await
    }

    async fn soft_delete_document(&self, id: &str) -> DbResult<()> {
        self.inner.soft_delete_document(id).await
    }

    async fn restore_soft_deleted_document(&self, id: &str) -> DbResult<Document> {
        let doc = self.inner.restore_soft_deleted_document(id).await?;
        self.decrypt_document(doc).await
    }

    async fn soft_delete_thread(&self, id: &str) -> DbResult<()> {
        self.inner.soft_delete_thread(id).await
    }

    async fn restore_soft_deleted_thread(&self, id: &str) -> DbResult<Thread> {
        self.inner.restore_soft_deleted_thread(id).await
    }

    async fn purge_deleted(&self, max_age: std::time::Duration) -> DbResult<u64> {
        self.inner.purge_deleted(max_age).await
    }

    async fn commit_document(&self, doc_id: &str, message: &str) -> DbResult<Commit> {
        // Commit snapshots the current content — which is encrypted in the DB.
        // The snapshot will contain encrypted content.
        let mut created = self.inner.commit_document(doc_id, message).await?;
        // AUTOCOMMIT-001: stamp a device-keyed MAC so the local version history
        // is tamper-evident — a DB-write attacker can't forge or alter a commit
        // without the DeviceKey. The MAC covers the commit's canonical fields.
        let commit_id = created.id_string().unwrap_or_default();
        let mac = sovereign_crypto::mac::device_mac(&self.device_key, &Self::commit_mac_bytes(&created));
        self.inner.set_commit_signature(&commit_id, &mac).await?;
        created.signature = Some(mac);
        Ok(created)
    }

    async fn list_document_commits(&self, doc_id: &str) -> DbResult<Vec<Commit>> {
        let commits = self.inner.list_document_commits(doc_id).await?;
        let mut out = Vec::with_capacity(commits.len());
        for c in commits {
            // MAC verifies over the at-rest (ciphertext) fields — check first,
            // then decrypt for display (C1: history previews must be readable
            // through this layer).
            self.warn_if_commit_tampered(&c);
            out.push(self.decrypt_commit_snapshot(c).await);
        }
        Ok(out)
    }

    async fn get_commit(&self, commit_id: &str) -> DbResult<Commit> {
        let commit = self.inner.get_commit(commit_id).await?;
        self.warn_if_commit_tampered(&commit);
        Ok(self.decrypt_commit_snapshot(commit).await)
    }

    async fn restore_document(&self, doc_id: &str, commit_id: &str) -> DbResult<Document> {
        let doc = self.restore_document_state(doc_id, commit_id).await?;
        // Lot 0.11 (N2): the restore commit is created HERE, through this
        // layer's commit_document, so it carries a MAC like every other
        // commit. It used to be created by the raw layer's restore, below the
        // MAC, and every restore left an unsigned commit in the history.
        self.commit_document(doc_id, &format!("Restored from {commit_id}")).await?;
        Ok(doc)
    }

    async fn restore_document_state(&self, doc_id: &str, commit_id: &str) -> DbResult<Document> {
        // AUTOCOMMIT-001: refuse to restore from a commit whose MAC doesn't
        // verify — a tampered/forged commit must not silently overwrite the
        // live document. (Legacy unsigned commits are tolerated; see
        // commit_mac_ok.)
        let commit = self.inner.get_commit(commit_id).await?;
        if !self.commit_mac_ok(&commit) {
            return Err(DbError::Query(format!(
                "refusing to restore from commit {commit_id}: integrity check failed (tampered or forged)"
            )));
        }
        // C1 legacy guard: a pre-fix snapshot of an encrypted row carries no
        // nonce — restoring it would pair old ciphertext with the live row's
        // newer nonce and destroy the document. Refuse BEFORE any write lands.
        let live = self.inner.get_document(doc_id).await?;
        if live.encryption_nonce.is_some() && commit.snapshot.content_nonce.is_none() {
            return Err(DbError::Query(format!(
                "refusing to restore {doc_id} from commit {commit_id}: the snapshot predates \
                 nonce-carrying commits (C1) and cannot be decrypted — restoring would corrupt \
                 the document"
            )));
        }
        let doc = self.inner.restore_document_state(doc_id, commit_id).await?;
        self.decrypt_document(doc).await
    }

    async fn set_commit_signature(&self, commit_id: &str, signature: &str) -> DbResult<()> {
        self.inner.set_commit_signature(commit_id, signature).await
    }

    async fn create_milestone(&self, milestone: Milestone) -> DbResult<Milestone> {
        self.inner.create_milestone(milestone).await
    }

    async fn list_milestones(&self, thread_id: &str) -> DbResult<Vec<Milestone>> {
        self.inner.list_milestones(thread_id).await
    }

    async fn list_all_milestones(&self) -> DbResult<Vec<Milestone>> {
        self.inner.list_all_milestones().await
    }

    async fn delete_milestone(&self, id: &str) -> DbResult<()> {
        self.inner.delete_milestone(id).await
    }

    // -- Contacts: encrypt name (new in 2b) + notes (existed pre-2b, now under contacts key DB) ---

    async fn create_contact(&self, contact: Contact) -> DbResult<Contact> {
        // H-db2: blank name/notes/addresses before the raw insert so none of
        // this PII lands plaintext at rest (see create_document). `addresses`
        // is blanked too — the raw insert would otherwise write the plaintext
        // email/phone/Signal vec before encrypt_contact_addresses overwrites it.
        let plain_name = contact.name.clone();
        let plain_notes = contact.notes.clone();
        let plain_addresses = contact.addresses.clone();
        let mut blanked = contact;
        blanked.name = String::new();
        blanked.notes = String::new();
        blanked.addresses = Vec::new();

        let mut created = self.inner.create_contact(blanked).await?;
        let id = created.id.as_ref()
            .map(|t| crate::schema::thing_to_raw(t))
            .unwrap_or_default();

        // Always encrypt the name (no plaintext fallback in the 2b model).
        let (name_ct, name_nonce) = self.encrypt_with(
            &self.contacts_key_db, &id, plain_name.as_bytes(),
        ).await?;
        self.inner.set_contact_name_encryption(&id, &name_ct, &name_nonce).await?;

        // Notes: only encrypt if non-empty, mirroring the pre-2b behaviour.
        // Going forward this is done under the contacts key DB (not the documents key DB
        // — pre-2b had a latent bug here: notes ciphertext landed in the row but the
        // nonce companion was never written, so subsequent reads returned the ciphertext
        // as plaintext. set_contact_notes_encryption writes both atomically.
        if !plain_notes.is_empty() {
            let (notes_ct, notes_nonce) = self.encrypt_with(
                &self.contacts_key_db, &id, plain_notes.as_bytes(),
            ).await?;
            self.inner.set_contact_notes_encryption(&id, &notes_ct, &notes_nonce).await?;
        }

        // ATREST-002: encrypt the addresses Vec (email/phone/Signal) at rest.
        self.encrypt_contact_addresses(&id, &plain_addresses).await?;

        created.name = plain_name;
        created.notes = plain_notes;
        created.addresses = plain_addresses;
        Ok(created)
    }

    async fn get_contact(&self, id: &str) -> DbResult<Contact> {
        let contact = self.inner.get_contact(id).await?;
        self.decrypt_contact(contact).await
    }

    async fn list_contacts(&self) -> DbResult<Vec<Contact>> {
        let contacts = self.inner.list_contacts().await?;
        self.decrypt_contacts(contacts).await
    }

    async fn update_contact(
        &self,
        id: &str,
        name: Option<&str>,
        notes: Option<&str>,
        avatar: Option<&str>,
    ) -> DbResult<Contact> {
        // Update avatar (and only avatar) through the inner update path. Name and
        // notes are encrypted and routed through dedicated setters below so the
        // ciphertext/nonce pairs land atomically.
        if avatar.is_some() {
            self.inner.update_contact(id, None, None, avatar).await?;
        }

        if let Some(n) = name {
            let (name_ct, name_nonce) = self.encrypt_with(
                &self.contacts_key_db, id, n.as_bytes(),
            ).await?;
            self.inner.set_contact_name_encryption(id, &name_ct, &name_nonce).await?;
        }

        if let Some(n) = notes {
            let (notes_ct, notes_nonce) = self.encrypt_with(
                &self.contacts_key_db, id, n.as_bytes(),
            ).await?;
            self.inner.set_contact_notes_encryption(id, &notes_ct, &notes_nonce).await?;
        }

        let fresh = self.inner.get_contact(id).await?;
        self.decrypt_contact(fresh).await
    }

    async fn delete_contact(&self, id: &str) -> DbResult<()> {
        self.inner.delete_contact(id).await
    }

    async fn soft_delete_contact(&self, id: &str) -> DbResult<()> {
        self.inner.soft_delete_contact(id).await
    }

    async fn find_contact_by_address(&self, address: &str) -> DbResult<Option<Contact>> {
        // ATREST-002: addresses are encrypted at rest, so the inner plaintext
        // search can't match. Decrypt all contacts and scan. This lookup is only
        // used by the (latent) comms channels, so O(n) over a personal contact
        // set is acceptable.
        let contacts = self.list_contacts().await?;
        Ok(contacts
            .into_iter()
            .find(|c| c.addresses.iter().any(|a| a.address == address)))
    }

    async fn add_contact_address(
        &self,
        contact_id: &str,
        address: crate::schema::ChannelAddress,
    ) -> DbResult<Contact> {
        // ATREST-002: addresses are encrypted at rest; append to the DECRYPTED
        // set and re-encrypt the whole Vec (can't push into ciphertext).
        let mut contact = self.get_contact(contact_id).await?;
        contact.addresses.push(address);
        self.encrypt_contact_addresses(contact_id, &contact.addresses).await?;
        Ok(contact)
    }

    async fn set_contact_name_encryption(
        &self,
        id: &str,
        name_ciphertext: &str,
        name_nonce: &str,
    ) -> DbResult<()> {
        self.inner.set_contact_name_encryption(id, name_ciphertext, name_nonce).await
    }

    async fn set_contact_notes_encryption(
        &self,
        id: &str,
        notes_ciphertext: &str,
        notes_nonce: &str,
    ) -> DbResult<()> {
        self.inner.set_contact_notes_encryption(id, notes_ciphertext, notes_nonce).await
    }

    async fn set_contact_addresses_encryption(
        &self,
        id: &str,
        addresses_ciphertext: &str,
        addresses_nonce: &str,
    ) -> DbResult<()> {
        self.inner
            .set_contact_addresses_encryption(id, addresses_ciphertext, addresses_nonce)
            .await
    }

    // -- Messages: encrypt body, subject, body_html with per-field nonces ---

    async fn create_message(&self, message: Message) -> DbResult<Message> {
        // Compute blind-index hashes from plaintext before we lose them.
        let mut combined = String::with_capacity(
            message.body.len() + message.subject.as_deref().map(|s| s.len() + 1).unwrap_or(0),
        );
        if let Some(s) = &message.subject {
            combined.push_str(s);
            combined.push(' ');
        }
        combined.push_str(&message.body);
        let token_hashes = self.token_hashes(&combined);

        // H-db2: blank body/subject/body_html before the raw insert so no
        // message content lands plaintext at rest (see create_document).
        let plain_body = message.body.clone();
        let plain_subject = message.subject.clone();
        let plain_body_html = message.body_html.clone();
        let mut blanked = message;
        blanked.body = String::new();
        blanked.subject = blanked.subject.as_ref().map(|_| String::new());
        blanked.body_html = blanked.body_html.as_ref().map(|_| String::new());

        // Create first so the DB assigns an ID; that ID is the key-DB entry name.
        let mut created = self.inner.create_message(blanked).await?;
        let msg_id = created.id.as_ref()
            .map(|t| crate::schema::thing_to_raw(t))
            .unwrap_or_default();

        // Encrypt each field with a fresh nonce under the per-message key.
        let (body_ct, body_nonce) = self.encrypt_with(
            &self.messages_key_db, &msg_id, plain_body.as_bytes(),
        ).await?;
        let subject_enc = if let Some(s) = &plain_subject {
            let (ct, n) = self.encrypt_with(
                &self.messages_key_db, &msg_id, s.as_bytes(),
            ).await?;
            Some((ct, n))
        } else {
            None
        };
        let body_html_enc = if let Some(h) = &plain_body_html {
            let (ct, n) = self.encrypt_with(
                &self.messages_key_db, &msg_id, h.as_bytes(),
            ).await?;
            Some((ct, n))
        } else {
            None
        };

        self.inner.set_message_encryption(
            &msg_id,
            &body_ct, &body_nonce,
            subject_enc.as_ref().map(|(ct, _)| ct.as_str()),
            subject_enc.as_ref().map(|(_, n)| n.as_str()),
            body_html_enc.as_ref().map(|(ct, _)| ct.as_str()),
            body_html_enc.as_ref().map(|(_, n)| n.as_str()),
            &token_hashes,
        ).await?;

        // Return the caller's plaintext view (the raw row is ciphertext).
        created.body = plain_body;
        created.subject = plain_subject;
        created.body_html = plain_body_html;
        Ok(created)
    }

    async fn get_message(&self, id: &str) -> DbResult<Message> {
        let msg = self.inner.get_message(id).await?;
        self.decrypt_message(msg).await
    }

    async fn list_messages(
        &self,
        conversation_id: &str,
        before: Option<chrono::DateTime<chrono::Utc>>,
        limit: u32,
    ) -> DbResult<Vec<Message>> {
        let msgs = self.inner.list_messages(conversation_id, before, limit).await?;
        self.decrypt_messages(msgs).await
    }

    async fn update_message_read_status(
        &self,
        id: &str,
        status: ReadStatus,
    ) -> DbResult<Message> {
        let msg = self.inner.update_message_read_status(id, status).await?;
        self.decrypt_message(msg).await
    }

    async fn delete_message(&self, id: &str) -> DbResult<()> {
        self.inner.delete_message(id).await
    }

    async fn list_all_messages(&self) -> DbResult<Vec<Message>> {
        let msgs = self.inner.list_all_messages().await?;
        self.decrypt_messages(msgs).await
    }

    async fn list_messages_in_time_range(
        &self,
        after: chrono::DateTime<chrono::Utc>,
        before: chrono::DateTime<chrono::Utc>,
        limit: u32,
    ) -> DbResult<Vec<Message>> {
        let msgs = self.inner.list_messages_in_time_range(after, before, limit).await?;
        self.decrypt_messages(msgs).await
    }

    async fn search_messages(&self, query: &str) -> DbResult<Vec<Message>> {
        // Tokenize the query, HMAC the tokens, and delegate to the blind-index lookup.
        // Empty hash list short-circuits (no tokens => no match).
        let hashes = self.token_hashes(query);
        if hashes.is_empty() {
            return Ok(Vec::new());
        }
        let msgs = self.inner.search_messages_by_token_hashes(&hashes).await?;
        self.decrypt_messages(msgs).await
    }

    async fn search_messages_by_token_hashes(
        &self,
        hashes: &[String],
    ) -> DbResult<Vec<Message>> {
        // Direct pass-through: caller already hashed under our index key.
        let msgs = self.inner.search_messages_by_token_hashes(hashes).await?;
        self.decrypt_messages(msgs).await
    }

    async fn find_message_by_external_id(
        &self,
        external_id: &str,
    ) -> DbResult<Option<Message>> {
        // external_id is stored plaintext (it's an opaque provider id, used
        // as the sync-dedup key), so the lookup needs no index-key hashing.
        match self.inner.find_message_by_external_id(external_id).await? {
            Some(msg) => Ok(Some(self.decrypt_message(msg).await?)),
            None => Ok(None),
        }
    }

    async fn set_message_encryption(
        &self,
        id: &str,
        body_ciphertext: &str,
        body_nonce: &str,
        subject_ciphertext: Option<&str>,
        subject_nonce: Option<&str>,
        body_html_ciphertext: Option<&str>,
        body_html_nonce: Option<&str>,
        body_token_hashes: &[String],
    ) -> DbResult<()> {
        // Encrypted DB is the only legitimate caller; forward unchanged.
        self.inner.set_message_encryption(
            id,
            body_ciphertext, body_nonce,
            subject_ciphertext, subject_nonce,
            body_html_ciphertext, body_html_nonce,
            body_token_hashes,
        ).await
    }

    // -- Conversations: encrypt title (no search trait method exists) --

    async fn create_conversation(&self, conversation: Conversation) -> DbResult<Conversation> {
        // H-db2: blank the title before the raw insert (see create_document).
        let plain_title = conversation.title.clone();
        let mut blanked = conversation;
        blanked.title = String::new();

        let mut created = self.inner.create_conversation(blanked).await?;
        let id = created.id.as_ref()
            .map(|t| crate::schema::thing_to_raw(t))
            .unwrap_or_default();

        let (title_ct, title_nonce) = self.encrypt_with(
            &self.conversations_key_db, &id, plain_title.as_bytes(),
        ).await?;
        self.inner.set_conversation_title_encryption(&id, &title_ct, &title_nonce).await?;

        created.title = plain_title;
        Ok(created)
    }

    async fn get_conversation(&self, id: &str) -> DbResult<Conversation> {
        let conv = self.inner.get_conversation(id).await?;
        self.decrypt_conversation(conv).await
    }

    async fn list_conversations(
        &self,
        channel: Option<&ChannelType>,
    ) -> DbResult<Vec<Conversation>> {
        let convs = self.inner.list_conversations(channel).await?;
        self.decrypt_conversations(convs).await
    }

    async fn update_conversation_unread(
        &self,
        id: &str,
        unread_count: u32,
    ) -> DbResult<Conversation> {
        let conv = self.inner.update_conversation_unread(id, unread_count).await?;
        self.decrypt_conversation(conv).await
    }

    async fn update_conversation_last_message_at(
        &self,
        id: &str,
        at: chrono::DateTime<chrono::Utc>,
    ) -> DbResult<Conversation> {
        let conv = self.inner.update_conversation_last_message_at(id, at).await?;
        self.decrypt_conversation(conv).await
    }

    async fn delete_conversation(&self, id: &str) -> DbResult<()> {
        self.inner.delete_conversation(id).await
    }

    async fn link_conversation_to_thread(
        &self,
        conversation_id: &str,
        thread_id: &str,
    ) -> DbResult<Conversation> {
        let conv = self.inner.link_conversation_to_thread(conversation_id, thread_id).await?;
        self.decrypt_conversation(conv).await
    }

    async fn set_conversation_title_encryption(
        &self,
        id: &str,
        title_ciphertext: &str,
        title_nonce: &str,
    ) -> DbResult<()> {
        self.inner.set_conversation_title_encryption(id, title_ciphertext, title_nonce).await
    }

    // -- Entities and PII records pass through unencrypted by this
    //    decorator: PiiRecord values are already ciphertext (encrypted
    //    under DeviceKey by the AI layer's vault primitive), and Entity
    //    has no fields that need additional encryption.

    async fn create_entity(&self, entity: Entity) -> DbResult<Entity> {
        self.inner.create_entity(entity).await
    }

    async fn list_entities(&self) -> DbResult<Vec<Entity>> {
        self.inner.list_entities().await
    }

    async fn create_pii_record(&self, record: PiiRecord) -> DbResult<PiiRecord> {
        self.inner.create_pii_record(record).await
    }

    async fn get_pii_record(&self, id: &str) -> DbResult<PiiRecord> {
        // PiiRecord values are encrypted at the AI layer (vault primitive)
        // before reaching the DB — this decorator passes through.
        self.inner.get_pii_record(id).await
    }

    async fn list_pii_records(
        &self,
        entity_id: Option<&str>,
        review_state: Option<ReviewState>,
        stored_secret: Option<bool>,
    ) -> DbResult<Vec<PiiRecord>> {
        self.inner
            .list_pii_records(entity_id, review_state, stored_secret)
            .await
    }

    async fn update_pii_record_review_state(
        &self,
        id: &str,
        review_state: ReviewState,
    ) -> DbResult<()> {
        self.inner.update_pii_record_review_state(id, review_state).await
    }

    async fn update_pii_record_review(
        &self,
        id: &str,
        review_state: ReviewState,
        review_stamp: Option<&str>,
    ) -> DbResult<()> {
        self.inner.update_pii_record_review(id, review_state, review_stamp).await
    }

    async fn update_pii_record_value(
        &self,
        id: &str,
        value_encrypted: &str,
        value_nonce: &str,
    ) -> DbResult<()> {
        self.inner
            .update_pii_record_value(id, value_encrypted, value_nonce)
            .await
    }

    async fn soft_delete_pii_record(&self, id: &str) -> DbResult<()> {
        self.inner.soft_delete_pii_record(id).await
    }

    async fn get_entity(&self, id: &str) -> DbResult<Entity> {
        self.inner.get_entity(id).await
    }

    async fn update_entity(
        &self,
        id: &str,
        name: Option<&str>,
        kind: Option<EntityKind>,
        domains: Option<Vec<String>>,
        contact_ids: Option<Vec<String>>,
        notes: Option<&str>,
        is_owned: Option<bool>,
        deleted_at: Option<Option<String>>,
    ) -> DbResult<Entity> {
        // Entity fields are not metadata-encrypted at this layer (parity
        // with create_entity/get_entity) — pass through.
        self.inner
            .update_entity(id, name, kind, domains, contact_ids, notes, is_owned, deleted_at)
            .await
    }

    async fn create_share_record(&self, record: ShareRecord) -> DbResult<ShareRecord> {
        // Capture the plaintext via_url before the create, so we can re-encrypt
        // afterward (the DB-assigned ID is needed to mint the per-record key).
        // H-db2: blank it before the raw insert so the URL never lands plaintext.
        let plain_url = record.via_url.clone();
        let plain_address = record.to_address.clone();
        let mut blanked = record;
        blanked.via_url = blanked.via_url.as_ref().map(|_| String::new());
        blanked.to_address = blanked.to_address.as_ref().map(|_| String::new());
        let mut created = self.inner.create_share_record(blanked).await?;

        let id = created.id.as_ref()
            .map(|t| crate::schema::thing_to_raw(t))
            .unwrap_or_default();
        if let Some(url) = &plain_url {
            let (url_ct, url_nonce) = self.encrypt_with(
                &self.share_records_key_db, &id, url.as_bytes(),
            ).await?;
            self.inner.set_share_record_via_url_encryption(&id, &url_ct, &url_nonce).await?;
        }
        if let Some(address) = &plain_address {
            let (ct, nonce) = self.encrypt_with(
                &self.share_records_key_db, &address_key_name(&id), address.as_bytes(),
            ).await?;
            self.inner.set_share_record_to_address_encryption(&id, &ct, &nonce).await?;
        }

        created.via_url = plain_url;
        created.to_address = plain_address;
        created.to_address_nonce = None;
        Ok(created)
    }

    async fn list_share_records_for_entity(
        &self,
        entity_id: &str,
    ) -> DbResult<Vec<ShareRecord>> {
        let recs = self.inner.list_share_records_for_entity(entity_id).await?;
        self.decrypt_share_records(recs).await
    }

    async fn list_all_share_records(&self) -> DbResult<Vec<ShareRecord>> {
        let recs = self.inner.list_all_share_records().await?;
        self.decrypt_share_records(recs).await
    }

    async fn get_share_record(&self, id: &str) -> DbResult<ShareRecord> {
        let rec = self.inner.get_share_record(id).await?;
        self.decrypt_share_record(rec).await
    }

    async fn set_share_record_via_url_encryption(
        &self,
        id: &str,
        via_url_ciphertext: &str,
        via_url_nonce: &str,
    ) -> DbResult<()> {
        self.inner.set_share_record_via_url_encryption(id, via_url_ciphertext, via_url_nonce).await
    }

    async fn set_share_record_to_address_encryption(
        &self,
        id: &str,
        to_address_ciphertext: &str,
        to_address_nonce: &str,
    ) -> DbResult<()> {
        self.inner.set_share_record_to_address_encryption(id, to_address_ciphertext, to_address_nonce).await
    }

    async fn update_pii_record_sources(
        &self,
        id: &str,
        sources: Vec<SourceRef>,
    ) -> DbResult<()> {
        self.inner.update_pii_record_sources(id, sources).await
    }

    async fn update_pii_record_revealed_at(
        &self,
        id: &str,
        last_revealed_at: chrono::DateTime<chrono::Utc>,
    ) -> DbResult<()> {
        self.inner.update_pii_record_revealed_at(id, last_revealed_at).await
    }

    async fn update_document_pii_fields(
        &self,
        id: &str,
        body_raw_encrypted: Option<&str>,
        body_raw_nonce: Option<&str>,
        pii_scanned_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> DbResult<()> {
        self.inner
            .update_document_pii_fields(id, body_raw_encrypted, body_raw_nonce, pii_scanned_at)
            .await
    }

    async fn update_message_body(
        &self,
        id: &str,
        body: &str,
        body_html: Option<&str>,
    ) -> DbResult<()> {
        // PII pipeline rewrites the canonical body in place. To preserve the
        // Phase-2a invariants we must: (a) re-encrypt the new plaintext body
        // and body_html under the existing per-message key with fresh nonces,
        // (b) recompute the blind-index hashes from the new plaintext body
        // plus the unchanged plaintext subject, and (c) leave the subject
        // ciphertext+nonce on disk unchanged.
        let raw = self.inner.get_message(id).await?;
        let plaintext_subject = match (&raw.subject, &raw.subject_nonce) {
            (Some(ct), Some(nonce)) => Some(
                self.decrypt_with(&self.messages_key_db, id, ct, nonce).await?,
            ),
            (Some(plain), None) => Some(plain.clone()), // legacy plaintext row
            _ => None,
        };

        let (body_ct, body_nonce) = self.encrypt_with(
            &self.messages_key_db, id, body.as_bytes(),
        ).await?;
        let html_enc = if let Some(h) = body_html {
            let (ct, n) = self.encrypt_with(
                &self.messages_key_db, id, h.as_bytes(),
            ).await?;
            Some((ct, n))
        } else {
            None
        };

        let mut combined = String::new();
        if let Some(s) = &plaintext_subject {
            combined.push_str(s);
            combined.push(' ');
        }
        combined.push_str(body);
        let token_hashes = self.token_hashes(&combined);

        self.inner.set_message_encryption(
            id,
            &body_ct, &body_nonce,
            raw.subject.as_deref(),
            raw.subject_nonce.as_deref(),
            html_enc.as_ref().map(|(ct, _)| ct.as_str()),
            html_enc.as_ref().map(|(_, n)| n.as_str()),
            &token_hashes,
        ).await
    }

    async fn update_message_pii_fields(
        &self,
        id: &str,
        body_raw_encrypted: Option<&str>,
        body_raw_nonce: Option<&str>,
        pii_scanned_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> DbResult<()> {
        // body_raw_* is already ciphertext from the AI layer's vault
        // primitive — pass through.
        self.inner
            .update_message_pii_fields(id, body_raw_encrypted, body_raw_nonce, pii_scanned_at)
            .await
    }

    async fn update_contact_pii_fields(
        &self,
        id: &str,
        pii_scanned_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> DbResult<()> {
        self.inner.update_contact_pii_fields(id, pii_scanned_at).await
    }

    // -- Id-preserving inserts for P2P sync (P2) ---
    //
    // Rows arrive with PLAINTEXT user-content fields from the sync
    // boundary. Same pattern as create_document_with_id (H-db2): the
    // sensitive fields are BLANKED before the raw insert so plaintext never
    // lands at rest, then filled with ciphertext through the dedicated
    // setters under the origin id.

    async fn create_thread_with_id(&self, thread: Thread) -> DbResult<bool> {
        let id = thread
            .id_string()
            .ok_or_else(|| DbError::Query("create_thread_with_id: id unset".into()))?;
        let name_hashes = self.token_hashes(&thread.name);
        let plain_name = thread.name.clone();
        let plain_desc = thread.description.clone();

        let mut blanked = thread;
        blanked.name = String::new();
        blanked.description = String::new();
        let inserted = self.inner.create_thread_with_id(blanked).await?;
        if !inserted {
            return Ok(false);
        }

        let (name_ct, name_nonce) = self
            .encrypt_with(&self.threads_key_db, &id, plain_name.as_bytes())
            .await?;
        let (desc_ct, desc_nonce) = self
            .encrypt_with(&self.threads_key_db, &id, plain_desc.as_bytes())
            .await?;
        self.inner
            .set_thread_encryption(&id, &name_ct, &name_nonce, &desc_ct, &desc_nonce, &name_hashes)
            .await?;
        Ok(true)
    }

    /// THREAD-sync S1: the whole record, name and description given in clear
    /// and sealed here with a fresh nonce, the blind index recomputed. An
    /// empty field is stored empty, with no nonce and no index entry, so a
    /// thread marker (S6) holds neither its name nor anything derived from it.
    async fn put_thread(&self, thread: Thread) -> DbResult<()> {
        let id = thread
            .id_string()
            .ok_or_else(|| DbError::Query("put_thread: id unset".into()))?;
        let mut sealed = thread;
        sealed.name_token_hashes = self.token_hashes(&sealed.name);
        sealed.name_nonce = None;
        sealed.description_nonce = None;
        if !sealed.name.is_empty() {
            let (ct, nonce) = self.encrypt_with(&self.threads_key_db, &id, sealed.name.as_bytes()).await?;
            sealed.name = ct;
            sealed.name_nonce = Some(nonce);
        }
        if !sealed.description.is_empty() {
            let (ct, nonce) = self.encrypt_with(&self.threads_key_db, &id, sealed.description.as_bytes()).await?;
            sealed.description = ct;
            sealed.description_nonce = Some(nonce);
        }
        self.inner.put_thread(sealed).await
    }

    async fn create_entity_with_id(&self, entity: Entity) -> DbResult<bool> {
        // Entity has no encrypted fields at this layer — pass through.
        self.inner.create_entity_with_id(entity).await
    }

    async fn create_pii_record_with_id(&self, record: PiiRecord) -> DbResult<bool> {
        // PiiRecord values are already ciphertext (vault primitive).
        self.inner.create_pii_record_with_id(record).await
    }

    async fn create_share_record_with_id(&self, record: ShareRecord) -> DbResult<bool> {
        let plain_url = record.via_url.clone();
        let id = record
            .id_string()
            .ok_or_else(|| DbError::Query("create_share_record_with_id: id unset".into()))?;
        let plain_address = record.to_address.clone();
        let mut blanked = record;
        blanked.via_url = blanked.via_url.as_ref().map(|_| String::new());
        blanked.to_address = blanked.to_address.as_ref().map(|_| String::new());
        blanked.to_address_nonce = None;
        let inserted = self.inner.create_share_record_with_id(blanked).await?;
        if !inserted {
            return Ok(false);
        }
        if let Some(url) = plain_url {
            let (url_ct, url_nonce) = self
                .encrypt_with(&self.share_records_key_db, &id, url.as_bytes())
                .await?;
            self.inner
                .set_share_record_via_url_encryption(&id, &url_ct, &url_nonce)
                .await?;
        }
        if let Some(address) = plain_address {
            let (ct, nonce) = self
                .encrypt_with(&self.share_records_key_db, &address_key_name(&id), address.as_bytes())
                .await?;
            self.inner
                .set_share_record_to_address_encryption(&id, &ct, &nonce)
                .await?;
        }
        Ok(true)
    }

    async fn create_contact_with_id(&self, contact: Contact) -> DbResult<bool> {
        let id = contact
            .id_string()
            .ok_or_else(|| DbError::Query("create_contact_with_id: id unset".into()))?;
        let plain_name = contact.name.clone();
        let plain_notes = contact.notes.clone();
        let plain_addresses = contact.addresses.clone();

        let mut blanked = contact;
        blanked.name = String::new();
        blanked.notes = String::new();
        blanked.addresses = Vec::new();
        let inserted = self.inner.create_contact_with_id(blanked).await?;
        if !inserted {
            return Ok(false);
        }

        let (name_ct, name_nonce) = self
            .encrypt_with(&self.contacts_key_db, &id, plain_name.as_bytes())
            .await?;
        self.inner
            .set_contact_name_encryption(&id, &name_ct, &name_nonce)
            .await?;
        if !plain_notes.is_empty() {
            let (notes_ct, notes_nonce) = self
                .encrypt_with(&self.contacts_key_db, &id, plain_notes.as_bytes())
                .await?;
            self.inner
                .set_contact_notes_encryption(&id, &notes_ct, &notes_nonce)
                .await?;
        }
        // ATREST-002: encrypt addresses for synced contacts too.
        self.encrypt_contact_addresses(&id, &plain_addresses).await?;
        Ok(true)
    }

    async fn create_message_with_id(&self, message: Message) -> DbResult<bool> {
        let id = message
            .id_string()
            .ok_or_else(|| DbError::Query("create_message_with_id: id unset".into()))?;
        let mut combined = String::with_capacity(
            message.body.len() + message.subject.as_deref().map(|s| s.len() + 1).unwrap_or(0),
        );
        if let Some(s) = &message.subject {
            combined.push_str(s);
            combined.push(' ');
        }
        combined.push_str(&message.body);
        let token_hashes = self.token_hashes(&combined);
        let plain_body = message.body.clone();
        let plain_subject = message.subject.clone();
        let plain_html = message.body_html.clone();

        let mut blanked = message;
        blanked.body = String::new();
        blanked.subject = blanked.subject.as_ref().map(|_| String::new());
        blanked.body_html = blanked.body_html.as_ref().map(|_| String::new());
        let inserted = self.inner.create_message_with_id(blanked).await?;
        if !inserted {
            return Ok(false);
        }

        let (body_ct, body_nonce) = self
            .encrypt_with(&self.messages_key_db, &id, plain_body.as_bytes())
            .await?;
        let subject_enc = if let Some(s) = &plain_subject {
            Some(self.encrypt_with(&self.messages_key_db, &id, s.as_bytes()).await?)
        } else {
            None
        };
        let html_enc = if let Some(h) = &plain_html {
            Some(self.encrypt_with(&self.messages_key_db, &id, h.as_bytes()).await?)
        } else {
            None
        };
        self.inner
            .set_message_encryption(
                &id,
                &body_ct,
                &body_nonce,
                subject_enc.as_ref().map(|(ct, _)| ct.as_str()),
                subject_enc.as_ref().map(|(_, n)| n.as_str()),
                html_enc.as_ref().map(|(ct, _)| ct.as_str()),
                html_enc.as_ref().map(|(_, n)| n.as_str()),
                &token_hashes,
            )
            .await?;
        Ok(true)
    }

    async fn create_conversation_with_id(&self, conversation: Conversation) -> DbResult<bool> {
        let id = conversation
            .id_string()
            .ok_or_else(|| DbError::Query("create_conversation_with_id: id unset".into()))?;
        let plain_title = conversation.title.clone();

        let inserted = self.inner.create_conversation_with_id(conversation).await?;
        if !inserted {
            return Ok(false);
        }

        let (title_ct, title_nonce) = self
            .encrypt_with(&self.conversations_key_db, &id, plain_title.as_bytes())
            .await?;
        self.inner
            .set_conversation_title_encryption(&id, &title_ct, &title_nonce)
            .await?;
        Ok(true)
    }

    async fn create_milestone_with_id(&self, milestone: Milestone) -> DbResult<bool> {
        self.inner.create_milestone_with_id(milestone).await
    }

    async fn create_relationship_with_id(&self, rel: RelatedTo) -> DbResult<bool> {
        self.inner.create_relationship_with_id(rel).await
    }

    async fn create_suggested_link_with_id(&self, link: SuggestedLink) -> DbResult<bool> {
        self.inner.create_suggested_link_with_id(link).await
    }

    // -- Per-row reads + raw status setter for P2P sync (P2) ---
    // Milestones, relationships, and suggested links carry no
    // field-encrypted content at this layer — pass through.

    async fn get_milestone(&self, id: &str) -> DbResult<Milestone> {
        self.inner.get_milestone(id).await
    }

    async fn get_relationship(&self, id: &str) -> DbResult<RelatedTo> {
        self.inner.get_relationship(id).await
    }

    async fn get_suggested_link(&self, id: &str) -> DbResult<SuggestedLink> {
        self.inner.get_suggested_link(id).await
    }

    async fn list_all_suggested_links(&self) -> DbResult<Vec<SuggestedLink>> {
        self.inner.list_all_suggested_links().await
    }

    async fn set_suggested_link_status(
        &self,
        id: &str,
        status: SuggestionStatus,
        resolved_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> DbResult<()> {
        self.inner.set_suggested_link_status(id, status, resolved_at).await
    }

    // -- Sync-scope lists (tombstones included, H-p2p1): delegate + decrypt.
    // The list decrypt helpers skip undecryptable rows (DB-M1).

    async fn list_documents_including_deleted(&self) -> DbResult<Vec<Document>> {
        let docs = self.inner.list_documents_including_deleted().await?;
        self.decrypt_documents(docs).await
    }

    async fn list_threads_including_deleted(&self) -> DbResult<Vec<Thread>> {
        let threads = self.inner.list_threads_including_deleted().await?;
        self.decrypt_threads(threads).await
    }

    // FC3 (spec ch. 03; item 9): a remembered answer is sealed at rest as a
    // thread's name is. The inner store receives, for the name, a blind index
    // under this persona's index key (other keys find nothing), and, as the
    // chosen thread, the sealed body: the name, the thread chosen and the
    // threads it was chosen among. Nothing of them is in the clear.
    async fn remember_thread_choice(&self, choice: &crate::schema::ThreadChoice) -> DbResult<()> {
        let blind = self.choice_index(&choice.name);
        let body = serde_json::to_vec(choice).map_err(|e| DbError::Query(format!("thread choice: {e}")))?;
        let (ct, nonce) = self.encrypt_with(&self.threads_key_db, &choice_entity(&blind), &body).await?;
        let sealed = crate::schema::ThreadChoice { name: blind, chosen: format!("{nonce}.{ct}"), among: Vec::new() };
        self.inner.remember_thread_choice(&sealed).await
    }

    async fn thread_choice(&self, name: &str) -> DbResult<Option<crate::schema::ThreadChoice>> {
        let blind = self.choice_index(name);
        let Some(sealed) = self.inner.thread_choice(&blind).await? else { return Ok(None) };
        let Some((nonce, ct)) = sealed.chosen.split_once('.') else {
            self.count_undecryptable();
            return Ok(None);
        };
        // A row this persona cannot open is not its own: nothing is remembered.
        let Ok(body) = self.decrypt_with(&self.threads_key_db, &choice_entity(&blind), ct, nonce).await else {
            return Ok(None);
        };
        let choice: crate::schema::ThreadChoice =
            serde_json::from_str(&body).map_err(|e| DbError::Query(format!("thread choice: {e}")))?;
        Ok(Some(choice))
    }

    async fn forget_thread_choice(&self, name: &str) -> DbResult<()> {
        self.inner.forget_thread_choice(&self.choice_index(name)).await
    }

    async fn list_thread_choices_raw(&self) -> DbResult<Vec<serde_json::Value>> {
        self.inner.list_thread_choices_raw().await
    }

    async fn list_entities_including_deleted(&self) -> DbResult<Vec<Entity>> {
        // Entities carry no field-encrypted content at this layer (DB-M6 is a
        // separate, open finding) — pass through.
        self.inner.list_entities_including_deleted().await
    }

    async fn list_pii_records_including_deleted(&self) -> DbResult<Vec<PiiRecord>> {
        // PiiRecord.value_encrypted is sealed by the caller (device/account
        // key), not by this layer — pass through, same as list_pii_records.
        self.inner.list_pii_records_including_deleted().await
    }

    async fn list_contacts_including_deleted(&self) -> DbResult<Vec<Contact>> {
        let contacts = self.inner.list_contacts_including_deleted().await?;
        self.decrypt_contacts(contacts).await
    }

    async fn list_messages_including_deleted(&self) -> DbResult<Vec<Message>> {
        let msgs = self.inner.list_messages_including_deleted().await?;
        self.decrypt_messages(msgs).await
    }

    async fn list_conversations_including_deleted(&self) -> DbResult<Vec<Conversation>> {
        let convs = self.inner.list_conversations_including_deleted().await?;
        self.decrypt_conversations(convs).await
    }

    // -- Document service support (C-DOC) --

    async fn update_document_fields(&self, id: &str, patch: DocumentPatch) -> DbResult<()> {
        // Nonces and the title's blind index are this layer's to set: seal the
        // plaintext title/content first, then hand the inner store ONE
        // statement carrying ciphertext and nonces together.
        let mut p = patch;
        p.title_nonce = None;
        p.title_token_hashes = None;
        p.encryption_nonce = None;
        if let Some(plain) = p.title.take() {
            let hashes = self.token_hashes(&plain);
            let (ct, nonce) = self.encrypt_with(&self.key_db, id, plain.as_bytes()).await?;
            p.title = Some(ct);
            p.title_nonce = Some(Some(nonce));
            p.title_token_hashes = Some(hashes);
        }
        if let Some(plain) = p.content.take() {
            let (ct, nonce) = self.encrypt_content(id, &plain).await?;
            p.content = Some(ct);
            p.encryption_nonce = Some(Some(nonce));
        }
        self.inner.update_document_fields(id, p).await
    }

    async fn insert_commit(&self, commit: Commit) -> DbResult<Commit> {
        // `commit.snapshot` arrives in plaintext. Seal it under the document's
        // key (with its nonces and title blind index, C1), stamp the MAC over
        // the at-rest fields (AUTOCOMMIT-001), and insert the whole commit in
        // one statement: no window in which an unsigned commit exists.
        let doc_id = commit.document_id.clone();
        let plain_title = commit.snapshot.title.clone();
        let plain_content = commit.snapshot.content.clone();
        let mut sealed = commit;
        sealed.id = None;
        let (title_ct, title_nonce) =
            self.encrypt_with(&self.key_db, &doc_id, plain_title.as_bytes()).await?;
        let (content_ct, content_nonce) = self.encrypt_content(&doc_id, &plain_content).await?;
        sealed.snapshot.title_token_hashes = self.token_hashes(&plain_title);
        sealed.snapshot.title = title_ct;
        sealed.snapshot.title_nonce = Some(title_nonce);
        sealed.snapshot.content = content_ct;
        sealed.snapshot.content_nonce = Some(content_nonce);
        let mac = sovereign_crypto::mac::device_mac(&self.device_key, &Self::commit_mac_bytes(&sealed));
        sealed.signature = Some(mac);
        let mut created = self.inner.insert_commit(sealed).await?;
        // The caller's plaintext view.
        created.snapshot.title = plain_title;
        created.snapshot.content = plain_content;
        created.snapshot.title_nonce = None;
        created.snapshot.content_nonce = None;
        created.snapshot.title_token_hashes.clear();
        Ok(created)
    }

    async fn delete_document_commits(&self, doc_id: &str) -> DbResult<u64> {
        self.inner.delete_document_commits(doc_id).await
    }

    async fn delete_document_relationships(&self, doc_id: &str) -> DbResult<u64> {
        self.inner.delete_document_relationships(doc_id).await
    }

    async fn delete_document_suggested_links(&self, doc_id: &str) -> DbResult<u64> {
        self.inner.delete_document_suggested_links(doc_id).await
    }

    async fn delete_pii_record(&self, id: &str) -> DbResult<()> {
        self.inner.delete_pii_record(id).await
    }

    async fn set_purge_marker(&self, marker: PurgeMarker) -> DbResult<()> {
        // A marker holds an id, times and a stamp only (v0.0.12 item 3, L12:
        // the fingerprint v0.0.11 stored is erased at unlock and never
        // written again).
        self.inner.set_purge_marker(marker).await
    }

    async fn get_purge_marker(&self, document_id: &str) -> DbResult<Option<PurgeMarker>> {
        self.inner.get_purge_marker(document_id).await
    }

    async fn list_purge_markers(&self) -> DbResult<Vec<PurgeMarker>> {
        self.inner.list_purge_markers().await
    }

    // Store records are sealed (C-DOC adoption step 6, M8; a second reader's
    // finding): the one-time migration's
    // record says how many documents the persona had, which is owed to whoever
    // holds the key, not to whoever holds the disk. Unlike a purge marker it is
    // read only after unlock, so the keys are there.
    //
    // Key database: the documents' (`key_db`). The only record today describes
    // the persona's documents and is written and read only by the document
    // service, so its key lives and is recovered with the document keys (sealed
    // under the KEK, reopened by guardian recovery like them). A dedicated key
    // database would change `EncryptedGraphDB::new` for every host and test;
    // the entity id `store_record:<key>` cannot collide with a document id
    // (`document:<id>`).

    async fn get_store_record(&self, key: &str) -> DbResult<Option<String>> {
        match self.inner.get_store_record_sealed(key).await? {
            None => Ok(None),
            // A value in clear below this layer was not written through it
            // (only the unreleased step-6 build wrote records unsealed). It is
            // not trusted and reads as absent: the one-time migration then
            // runs again, which is idempotent, and its record is rewritten
            // sealed.
            Some((_, None)) => Ok(None),
            Some((ciphertext, Some(nonce))) => {
                let entity = store_record_entity(key);
                self.decrypt_with(&self.key_db, &entity, &ciphertext, &nonce).await.map(Some)
            }
        }
    }

    async fn put_store_record(&self, key: &str, value: &str) -> DbResult<()> {
        check_store_record_key(key)?;
        let entity = store_record_entity(key);
        let (ciphertext, nonce) = self.encrypt_with(&self.key_db, &entity, value.as_bytes()).await?;
        self.inner.put_store_record_sealed(key, &ciphertext, &nonce).await
    }

    async fn put_store_record_sealed(&self, key: &str, ciphertext: &str, nonce: &str) -> DbResult<()> {
        self.inner.put_store_record_sealed(key, ciphertext, nonce).await
    }

    async fn get_store_record_sealed(&self, key: &str) -> DbResult<Option<(String, Option<String>)>> {
        self.inner.get_store_record_sealed(key).await
    }

    // The person's mail additions (C-COMMS CM15): their value sealed under a key of the contacts'
    // key database, by the row's id (`mail_addition:<hash>`, which cannot collide with a contact's
    // `contact:<id>`). A tombstone's value is empty and stays in clear.

    async fn put_mail_addition(&self, id: &str, row: MailAddition) -> DbResult<()> {
        let mut row = row;
        if row.value.is_empty() {
            row.value_nonce = None;
        } else {
            let (ct, nonce) = self.encrypt_with(&self.contacts_key_db, id, row.value.as_bytes()).await?;
            row.value = ct;
            row.value_nonce = Some(nonce);
        }
        self.inner.put_mail_addition(id, row).await
    }

    async fn get_mail_addition(&self, id: &str) -> DbResult<MailAddition> {
        let row = self.inner.get_mail_addition(id).await?;
        self.open_mail_addition(row).await
    }

    async fn list_mail_additions_including_deleted(&self) -> DbResult<Vec<MailAddition>> {
        let mut out = Vec::new();
        for row in self.inner.list_mail_additions_including_deleted().await? {
            out.push(self.open_mail_addition(row).await?);
        }
        Ok(out)
    }

    async fn update_conversation_title(&self, id: &str, title: &str) -> DbResult<()> {
        let (ct, nonce) = self.encrypt_with(&self.conversations_key_db, id, title.as_bytes()).await?;
        self.inner.set_conversation_title_encryption(id, &ct, &nonce).await
    }

    async fn remove_contact_address(
        &self,
        contact_id: &str,
        channel: ChannelType,
        address: &str,
    ) -> DbResult<Contact> {
        // ATREST-002: addresses are one sealed Vec; edit the decrypted set and
        // re-seal it whole (as add_contact_address does).
        let mut contact = self.get_contact(contact_id).await?;
        contact.addresses.retain(|a| !(a.channel == channel && a.address == address));
        self.encrypt_contact_addresses(contact_id, &contact.addresses).await?;
        Ok(contact)
    }
}

/// The key-database entity of a store record (M8).
fn store_record_entity(key: &str) -> String {
    format!("store_record:{key}")
}

/// A store record's key, checked before sealing (lowercase ASCII letters,
/// digits, `_`), so that no key is minted for a record the store would refuse.
fn check_store_record_key(key: &str) -> DbResult<()> {
    if key.is_empty() || !key.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_') {
        return Err(DbError::Query(format!("invalid store record key: {key:?}")));
    }
    Ok(())
}

impl sovereign_crypto::media_seal::MediaKeys for EncryptedGraphDB {
    fn new_medium_key(
        &self,
    ) -> std::io::Result<(sovereign_crypto::document_key::DocumentKey, sovereign_crypto::document_key::WrappedDocumentKey)>
    {
        EncryptedGraphDB::new_medium_key(self)
    }

    fn unwrap_medium_key(
        &self,
        wrapped: &sovereign_crypto::document_key::WrappedDocumentKey,
    ) -> std::io::Result<sovereign_crypto::document_key::DocumentKey> {
        EncryptedGraphDB::unwrap_medium_key(self, wrapped)
    }

    fn medium_name_key(&self) -> [u8; 32] {
        EncryptedGraphDB::medium_name_key(self)
    }
}

#[cfg(test)]
mod tests {
    /// A key-database path unique to this process and call. Fixed names in the
    /// shared temp dir collide between parallel tests and between concurrent
    /// test runs (their `.tmp` writes race on Windows).
    fn unique_tmp(name: &str) -> std::path::PathBuf {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        std::env::temp_dir().join(format!("{}-{n}-{name}", std::process::id()))
    }
    use super::*;
    use sovereign_crypto::kek::Kek;
    use sovereign_crypto::key_db::KeyDatabase;

    fn test_kek() -> Kek {
        Kek::generate()
    }

    fn test_key_db() -> KeyDatabase {
        KeyDatabase::new(unique_tmp("test-encrypted-db-keys.db"))
    }

    fn test_device_key() -> sovereign_crypto::device_key::DeviceKey {
        use sovereign_crypto::master_key::MasterKey;
        let mk = MasterKey::from_passphrase(b"test", b"salt").unwrap();
        sovereign_crypto::device_key::DeviceKey::derive(&mk, "test-device").unwrap()
    }

    #[test]
    fn encrypted_graph_db_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<EncryptedGraphDB>();
    }

    fn encrypted_over_mock() -> EncryptedGraphDB {
        let kek = test_kek();
        EncryptedGraphDB {
            inner: Arc::new(crate::mock::MockGraphDB::new()),
            key_db: Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("p2p-cdwi-doc.db")))),
            messages_key_db: Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("p2p-cdwi-msg.db")))),
            threads_key_db: Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("p2p-cdwi-thr.db")))),
            conversations_key_db: Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("p2p-cdwi-conv.db")))),
            contacts_key_db: Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("p2p-cdwi-con.db")))),
            share_records_key_db: Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("p2p-cdwi-shr.db")))),
            kek: Arc::new(Kek::from_bytes(*kek.as_bytes())),
            index_key: Arc::new(IndexKey::generate()),
            device_key: Arc::new(test_device_key()),
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn create_document_with_id_encrypts_then_roundtrips() {
        // The P2P sync receive path: a peer's plaintext document is stored
        // under its origin id, encrypted at rest with THIS device's local
        // key, and reads back as plaintext (P2P-004 + plaintext-boundary).
        let db = encrypted_over_mock();
        let mut doc = Document::new("Remote Title".into(), "default".into(), false);
        doc.id = Some(crate::schema::raw_to_thing("document:origin_xyz").unwrap());
        doc.content = "secret remote body".into();

        let inserted = db.create_document_with_id(doc).await.unwrap();
        assert!(inserted);

        // At rest (inner), the content is ciphertext — not the plaintext.
        let raw = db.inner.get_document("document:origin_xyz").await.unwrap();
        assert_ne!(raw.content, "secret remote body");
        assert!(raw.encryption_nonce.is_some());

        // Through the decrypting layer, it reads back as plaintext.
        let got = db.get_document("document:origin_xyz").await.unwrap();
        assert_eq!(got.content, "secret remote body");
        assert_eq!(got.title, "Remote Title");

        // Idempotent: a second insert under the same id is a no-op.
        let mut dup = Document::new("Other".into(), "default".into(), false);
        dup.id = Some(crate::schema::raw_to_thing("document:origin_xyz").unwrap());
        assert!(!db.create_document_with_id(dup).await.unwrap());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn encrypt_decrypt_content_roundtrip() {
        let kek = test_kek();
        let key_db = Arc::new(RwLock::new(test_key_db()));

        // Create a mock "inner" — we just test the encrypt/decrypt helpers
        let encrypted_db = EncryptedGraphDB {
            inner: Arc::new(MockDb),
            key_db: key_db.clone(),
            messages_key_db: Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("test-encrypted-db-msgkeys.db")))),
            threads_key_db: Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("test-encrypted-db-thrkeys-a.db")))),
            conversations_key_db: Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("test-encrypted-db-convkeys-a.db")))),
            contacts_key_db: Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("test-encrypted-db-conkeys-a.db")))),
            share_records_key_db: Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("test-encrypted-db-shrkeys-a.db")))),
            kek: Arc::new(Kek::from_bytes(*kek.as_bytes())),
            index_key: Arc::new(IndexKey::generate()),
            device_key: Arc::new(test_device_key()),
        };

        let plaintext = r#"{"body":"Hello, encrypted world!","images":[]}"#;
        let (ct, nonce) = encrypted_db.encrypt_content("document:test1", plaintext).await.unwrap();

        // Ciphertext should differ from plaintext
        assert_ne!(ct, plaintext);

        let decrypted = encrypted_db.decrypt_content("document:test1", &ct, &nonce).await.unwrap();
        assert_eq!(decrypted, plaintext);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn decrypt_unencrypted_document_passes_through() {
        let kek = test_kek();
        let key_db = Arc::new(RwLock::new(test_key_db()));

        let encrypted_db = EncryptedGraphDB {
            inner: Arc::new(MockDb),
            key_db,
            messages_key_db: Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("test-encrypted-db-msgkeys2.db")))),
            threads_key_db: Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("test-encrypted-db-thrkeys-b.db")))),
            conversations_key_db: Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("test-encrypted-db-convkeys-b.db")))),
            contacts_key_db: Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("test-encrypted-db-conkeys-b.db")))),
            share_records_key_db: Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("test-encrypted-db-shrkeys-b.db")))),
            kek: Arc::new(Kek::from_bytes(*kek.as_bytes())),
            index_key: Arc::new(IndexKey::generate()),
            device_key: Arc::new(test_device_key()),
        };

        let doc = Document::new("test".into(), "thread:1".into(), true);
        // No encryption_nonce → should pass through
        let result = encrypted_db.decrypt_document(doc.clone()).await.unwrap();
        assert_eq!(result.content, doc.content);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn wrong_kek_cannot_decrypt() {
        let kek1 = Kek::generate();
        let kek2 = Kek::generate();
        let key_db = Arc::new(RwLock::new(test_key_db()));

        let msg_db1 = Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("test-encrypted-db-msgkeys3.db"))));
        let thr_db1 = Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("test-encrypted-db-thrkeys-c.db"))));
        let conv_db1 = Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("test-encrypted-db-convkeys-c.db"))));
        let con_db1 = Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("test-encrypted-db-conkeys-c.db"))));
        let shr_db1 = Arc::new(RwLock::new(KeyDatabase::new(unique_tmp("test-encrypted-db-shrkeys-c.db"))));
        let db1 = EncryptedGraphDB {
            inner: Arc::new(MockDb),
            key_db: key_db.clone(),
            messages_key_db: msg_db1.clone(),
            threads_key_db: thr_db1.clone(),
            conversations_key_db: conv_db1.clone(),
            contacts_key_db: con_db1.clone(),
            share_records_key_db: shr_db1.clone(),
            kek: Arc::new(Kek::from_bytes(*kek1.as_bytes())),
            index_key: Arc::new(IndexKey::generate()),
            device_key: Arc::new(test_device_key()),
        };

        let (ct, nonce) = db1.encrypt_content("document:wrongkey", "secret").await.unwrap();

        // Try to decrypt with a different KEK — the key_db has the key wrapped with kek1
        let db2 = EncryptedGraphDB {
            inner: Arc::new(MockDb),
            key_db: key_db.clone(), // same key_db but different KEK
            messages_key_db: msg_db1.clone(),
            threads_key_db: thr_db1.clone(),
            conversations_key_db: conv_db1.clone(),
            contacts_key_db: con_db1.clone(),
            share_records_key_db: shr_db1.clone(),
            kek: Arc::new(Kek::from_bytes(*kek2.as_bytes())),
            index_key: Arc::new(IndexKey::generate()),
            device_key: Arc::new(test_device_key()),
        };

        let result = db2.decrypt_content("document:wrongkey", &ct, &nonce).await;
        assert!(result.is_err());
    }

    // Minimal mock DB for testing encrypt/decrypt helpers
    struct MockDb;

    #[async_trait]
    impl GraphDB for MockDb {
        async fn connect(&self) -> DbResult<()> { Ok(()) }
        async fn init_schema(&self) -> DbResult<()> { Ok(()) }
        async fn create_document(&self, doc: Document) -> DbResult<Document> { Ok(doc) }
        async fn create_document_with_id(&self, _doc: Document) -> DbResult<bool> { Ok(true) }
        async fn get_document(&self, _id: &str) -> DbResult<Document> { Err(DbError::NotFound("mock".into())) }
        async fn list_documents(&self, _thread_id: Option<&str>) -> DbResult<Vec<Document>> { Ok(vec![]) }
        async fn update_document(&self, _id: &str, _title: Option<&str>, _content: Option<&str>) -> DbResult<Document> { Err(DbError::NotFound("mock".into())) }
        async fn delete_document(&self, _id: &str) -> DbResult<()> { Ok(()) }
        async fn update_document_position(&self, _id: &str, _x: f32, _y: f32) -> DbResult<()> { Ok(()) }
        async fn set_document_pinned(&self, _id: &str, _pinned: bool) -> DbResult<()> { Ok(()) }
        async fn search_documents_by_title(&self, _query: &str) -> DbResult<Vec<Document>> { Ok(vec![]) }
        async fn search_documents_by_title_token_hashes(&self, _hashes: &[String]) -> DbResult<Vec<Document>> { Ok(vec![]) }
        async fn set_document_title_encryption(&self, _id: &str, _title_ciphertext: &str, _title_nonce: &str, _title_token_hashes: &[String]) -> DbResult<()> { Ok(()) }
        async fn set_document_content_encryption(&self, _id: &str, _content_ciphertext: &str, _content_nonce: &str) -> DbResult<()> { Ok(()) }
        async fn update_document_reliability(&self, _id: &str, _source_url: Option<&str>, _classification: Option<&str>, _score: Option<f32>, _assessment_json: Option<&str>) -> DbResult<Document> { Err(DbError::NotFound("mock".into())) }
        async fn set_document_peer_review(&self, _doc_id: &str, _peer: &str, _prior_commit: Option<&str>) -> DbResult<()> { Ok(()) }
        async fn set_document_peer_review_assessment(&self, _doc_id: &str, _assessment_json: &str) -> DbResult<()> { Ok(()) }
        async fn clear_document_peer_review(&self, _doc_id: &str) -> DbResult<()> { Ok(()) }
        async fn list_documents_pending_peer_review(&self) -> DbResult<Vec<Document>> { Ok(vec![]) }
        async fn stash_row_recovery(&self, _row_id: &str, _table: &str, _prior_ciphertext: &str, _prior_nonce: &str, _peer: &str) -> DbResult<String> { Ok("row_recovery:mock".into()) }
        async fn set_row_recovery_assessment(&self, _recovery_id: &str, _assessment_json: &str) -> DbResult<()> { Ok(()) }
        async fn list_pending_row_recoveries(&self) -> DbResult<Vec<RowRecovery>> { Ok(vec![]) }
        async fn get_row_recovery(&self, _recovery_id: &str) -> DbResult<RowRecovery> { Err(DbError::NotFound("mock".into())) }
        async fn resolve_row_recovery(&self, _recovery_id: &str) -> DbResult<()> { Ok(()) }
        async fn create_suggested_link(&self, _from_id: &str, _to_id: &str, _relation_type: RelationType, _strength: f32, _rationale: &str, _source: SuggestionSource) -> DbResult<SuggestedLink> { Err(DbError::NotFound("mock".into())) }
        async fn list_pending_suggestions(&self) -> DbResult<Vec<SuggestedLink>> { Ok(vec![]) }
        async fn list_suggestions_for_document(&self, _doc_id: &str) -> DbResult<Vec<SuggestedLink>> { Ok(vec![]) }
        async fn resolve_suggestion(&self, _id: &str, _status: SuggestionStatus) -> DbResult<SuggestedLink> { Err(DbError::NotFound("mock".into())) }
        async fn suggestion_exists(&self, _from_id: &str, _to_id: &str) -> DbResult<bool> { Ok(false) }
        async fn create_thread(&self, thread: Thread) -> DbResult<Thread> { Ok(thread) }
        async fn get_thread(&self, _id: &str) -> DbResult<Thread> { Err(DbError::NotFound("mock".into())) }
        async fn list_threads(&self) -> DbResult<Vec<Thread>> { Ok(vec![]) }
        async fn update_thread(&self, _id: &str, _name: Option<&str>, _description: Option<&str>) -> DbResult<Thread> { Err(DbError::NotFound("mock".into())) }
        async fn delete_thread(&self, _id: &str) -> DbResult<()> { Ok(()) }
        async fn find_thread_by_name(&self, _name: &str) -> DbResult<Option<Thread>> { Ok(None) }
        async fn find_thread_by_name_token_hashes(&self, _hashes: &[String]) -> DbResult<Option<Thread>> { Ok(None) }
        async fn set_thread_encryption(&self, _id: &str, _name_ciphertext: &str, _name_nonce: &str, _description_ciphertext: &str, _description_nonce: &str, _name_token_hashes: &[String]) -> DbResult<()> { Ok(()) }
        async fn move_document_to_thread(&self, _doc_id: &str, _new_thread_id: &str) -> DbResult<Document> { Err(DbError::NotFound("mock".into())) }
        async fn create_relationship(&self, _from_id: &str, _to_id: &str, _relation_type: RelationType, _strength: f32) -> DbResult<RelatedTo> { Err(DbError::NotFound("mock".into())) }
        async fn list_outgoing_relationships(&self, _doc_id: &str) -> DbResult<Vec<RelatedTo>> { Ok(vec![]) }
        async fn list_incoming_relationships(&self, _doc_id: &str) -> DbResult<Vec<RelatedTo>> { Ok(vec![]) }
        async fn list_all_relationships(&self) -> DbResult<Vec<RelatedTo>> { Ok(vec![]) }
        async fn traverse(&self, _doc_id: &str, _depth: u32, _limit: u32) -> DbResult<Vec<Document>> { Ok(vec![]) }
        async fn adopt_document(&self, _id: &str) -> DbResult<Document> { Err(DbError::NotFound("mock".into())) }
        async fn merge_threads(&self, _target_id: &str, _source_id: &str) -> DbResult<()> { Ok(()) }
        async fn split_thread(&self, _thread_id: &str, _doc_ids: &[String], _new_name: &str) -> DbResult<Thread> { Err(DbError::NotFound("mock".into())) }
        async fn soft_delete_document(&self, _id: &str) -> DbResult<()> { Ok(()) }
        async fn restore_soft_deleted_document(&self, _id: &str) -> DbResult<Document> { Err(DbError::NotFound("mock".into())) }
        async fn soft_delete_thread(&self, _id: &str) -> DbResult<()> { Ok(()) }
        async fn restore_soft_deleted_thread(&self, _id: &str) -> DbResult<Thread> { Err(DbError::NotFound("mock".into())) }
        async fn purge_deleted(&self, _max_age: std::time::Duration) -> DbResult<u64> { Ok(0) }
        async fn commit_document(&self, _doc_id: &str, _message: &str) -> DbResult<Commit> { Err(DbError::NotFound("mock".into())) }
        async fn list_document_commits(&self, _doc_id: &str) -> DbResult<Vec<Commit>> { Ok(vec![]) }
        async fn get_commit(&self, _commit_id: &str) -> DbResult<Commit> { Err(DbError::NotFound("mock".into())) }
        async fn restore_document(&self, _doc_id: &str, _commit_id: &str) -> DbResult<Document> { Err(DbError::NotFound("mock".into())) }
        async fn restore_document_state(&self, _doc_id: &str, _commit_id: &str) -> DbResult<Document> { Err(DbError::NotFound("mock".into())) }
        async fn set_commit_signature(&self, _commit_id: &str, _signature: &str) -> DbResult<()> { Ok(()) }
        async fn create_milestone(&self, milestone: Milestone) -> DbResult<Milestone> { Ok(milestone) }
        async fn list_milestones(&self, _thread_id: &str) -> DbResult<Vec<Milestone>> { Ok(vec![]) }
        async fn list_all_milestones(&self) -> DbResult<Vec<Milestone>> { Ok(vec![]) }
        async fn delete_milestone(&self, _id: &str) -> DbResult<()> { Ok(()) }
        // Contacts
        async fn create_contact(&self, contact: Contact) -> DbResult<Contact> { Ok(contact) }
        async fn get_contact(&self, _id: &str) -> DbResult<Contact> { Err(DbError::NotFound("mock".into())) }
        async fn list_contacts(&self) -> DbResult<Vec<Contact>> { Ok(vec![]) }
        async fn update_contact(&self, _id: &str, _name: Option<&str>, _notes: Option<&str>, _avatar: Option<&str>) -> DbResult<Contact> { Err(DbError::NotFound("mock".into())) }
        async fn delete_contact(&self, _id: &str) -> DbResult<()> { Ok(()) }
        async fn soft_delete_contact(&self, _id: &str) -> DbResult<()> { Ok(()) }
        async fn find_contact_by_address(&self, _address: &str) -> DbResult<Option<Contact>> { Ok(None) }
        async fn add_contact_address(&self, _contact_id: &str, _address: crate::schema::ChannelAddress) -> DbResult<Contact> { Err(DbError::NotFound("mock".into())) }
        async fn set_contact_name_encryption(&self, _id: &str, _name_ciphertext: &str, _name_nonce: &str) -> DbResult<()> { Ok(()) }
        async fn set_contact_addresses_encryption(&self, _id: &str, _ciphertext: &str, _nonce: &str) -> DbResult<()> { Ok(()) }
        async fn set_contact_notes_encryption(&self, _id: &str, _notes_ciphertext: &str, _notes_nonce: &str) -> DbResult<()> { Ok(()) }
        // Messages
        async fn create_message(&self, message: Message) -> DbResult<Message> { Ok(message) }
        async fn get_message(&self, _id: &str) -> DbResult<Message> { Err(DbError::NotFound("mock".into())) }
        async fn list_messages(&self, _conversation_id: &str, _before: Option<chrono::DateTime<chrono::Utc>>, _limit: u32) -> DbResult<Vec<Message>> { Ok(vec![]) }
        async fn update_message_read_status(&self, _id: &str, _status: ReadStatus) -> DbResult<Message> { Err(DbError::NotFound("mock".into())) }
        async fn delete_message(&self, _id: &str) -> DbResult<()> { Ok(()) }
        async fn list_all_messages(&self) -> DbResult<Vec<Message>> { Ok(vec![]) }
        async fn list_messages_in_time_range(&self, _after: chrono::DateTime<chrono::Utc>, _before: chrono::DateTime<chrono::Utc>, _limit: u32) -> DbResult<Vec<Message>> { Ok(vec![]) }
        async fn search_messages(&self, _query: &str) -> DbResult<Vec<Message>> { Ok(vec![]) }
        async fn search_messages_by_token_hashes(&self, _hashes: &[String]) -> DbResult<Vec<Message>> { Ok(vec![]) }
        async fn find_message_by_external_id(&self, _external_id: &str) -> DbResult<Option<Message>> { Ok(None) }
        async fn set_message_encryption(
            &self,
            _id: &str,
            _body_ciphertext: &str,
            _body_nonce: &str,
            _subject_ciphertext: Option<&str>,
            _subject_nonce: Option<&str>,
            _body_html_ciphertext: Option<&str>,
            _body_html_nonce: Option<&str>,
            _body_token_hashes: &[String],
        ) -> DbResult<()> { Ok(()) }
        // Conversations
        async fn create_conversation(&self, conversation: Conversation) -> DbResult<Conversation> { Ok(conversation) }
        async fn get_conversation(&self, _id: &str) -> DbResult<Conversation> { Err(DbError::NotFound("mock".into())) }
        async fn list_conversations(&self, _channel: Option<&ChannelType>) -> DbResult<Vec<Conversation>> { Ok(vec![]) }
        async fn update_conversation_unread(&self, _id: &str, _unread_count: u32) -> DbResult<Conversation> { Err(DbError::NotFound("mock".into())) }
        async fn update_conversation_last_message_at(&self, _id: &str, _at: chrono::DateTime<chrono::Utc>) -> DbResult<Conversation> { Err(DbError::NotFound("mock".into())) }
        async fn delete_conversation(&self, _id: &str) -> DbResult<()> { Ok(()) }
        async fn link_conversation_to_thread(&self, _conversation_id: &str, _thread_id: &str) -> DbResult<Conversation> { Err(DbError::NotFound("mock".into())) }
        async fn set_conversation_title_encryption(&self, _id: &str, _title_ciphertext: &str, _title_nonce: &str) -> DbResult<()> { Ok(()) }
        // Entities + PII records
        async fn create_entity(&self, entity: Entity) -> DbResult<Entity> { Ok(entity) }
        async fn list_entities(&self) -> DbResult<Vec<Entity>> { Ok(vec![]) }
        async fn create_pii_record(&self, record: PiiRecord) -> DbResult<PiiRecord> { Ok(record) }
        async fn get_pii_record(&self, _id: &str) -> DbResult<PiiRecord> { Err(DbError::NotFound("mock".into())) }
        async fn list_pii_records(&self, _entity_id: Option<&str>, _review_state: Option<ReviewState>, _stored_secret: Option<bool>) -> DbResult<Vec<PiiRecord>> { Ok(vec![]) }
        async fn update_pii_record_review_state(&self, _id: &str, _review_state: ReviewState) -> DbResult<()> { Ok(()) }
        async fn update_pii_record_value(&self, _id: &str, _value_encrypted: &str, _value_nonce: &str) -> DbResult<()> { Ok(()) }
        async fn soft_delete_pii_record(&self, _id: &str) -> DbResult<()> { Ok(()) }
        async fn get_entity(&self, _id: &str) -> DbResult<Entity> { Err(DbError::NotFound("mock".into())) }
        async fn update_entity(&self, _id: &str, _name: Option<&str>, _kind: Option<EntityKind>, _domains: Option<Vec<String>>, _contact_ids: Option<Vec<String>>, _notes: Option<&str>, _is_owned: Option<bool>, _deleted_at: Option<Option<String>>) -> DbResult<Entity> { Err(DbError::NotFound("mock".into())) }
        async fn create_share_record(&self, record: ShareRecord) -> DbResult<ShareRecord> { Ok(record) }
        async fn set_share_record_via_url_encryption(&self, _id: &str, _via_url_ciphertext: &str, _via_url_nonce: &str) -> DbResult<()> { Ok(()) }
        async fn list_share_records_for_entity(&self, _entity_id: &str) -> DbResult<Vec<ShareRecord>> { Ok(vec![]) }
        async fn list_all_share_records(&self) -> DbResult<Vec<ShareRecord>> { Ok(vec![]) }
        async fn get_share_record(&self, _id: &str) -> DbResult<ShareRecord> { Err(DbError::NotFound("mock".into())) }
        async fn update_pii_record_sources(&self, _id: &str, _sources: Vec<SourceRef>) -> DbResult<()> { Ok(()) }
        async fn update_pii_record_revealed_at(&self, _id: &str, _last_revealed_at: chrono::DateTime<chrono::Utc>) -> DbResult<()> { Ok(()) }
        async fn update_document_pii_fields(&self, _id: &str, _body_raw_encrypted: Option<&str>, _body_raw_nonce: Option<&str>, _pii_scanned_at: Option<chrono::DateTime<chrono::Utc>>) -> DbResult<()> { Ok(()) }
        async fn update_message_body(&self, _id: &str, _body: &str, _body_html: Option<&str>) -> DbResult<()> { Ok(()) }
        async fn update_message_pii_fields(&self, _id: &str, _body_raw_encrypted: Option<&str>, _body_raw_nonce: Option<&str>, _pii_scanned_at: Option<chrono::DateTime<chrono::Utc>>) -> DbResult<()> { Ok(()) }
        async fn update_contact_pii_fields(&self, _id: &str, _pii_scanned_at: Option<chrono::DateTime<chrono::Utc>>) -> DbResult<()> { Ok(()) }
        async fn create_thread_with_id(&self, _thread: Thread) -> DbResult<bool> { Ok(true) }
        async fn create_entity_with_id(&self, _entity: Entity) -> DbResult<bool> { Ok(true) }
        async fn create_pii_record_with_id(&self, _record: PiiRecord) -> DbResult<bool> { Ok(true) }
        async fn create_share_record_with_id(&self, _record: ShareRecord) -> DbResult<bool> { Ok(true) }
        async fn create_contact_with_id(&self, _contact: Contact) -> DbResult<bool> { Ok(true) }
        async fn create_message_with_id(&self, _message: Message) -> DbResult<bool> { Ok(true) }
        async fn create_conversation_with_id(&self, _conversation: Conversation) -> DbResult<bool> { Ok(true) }
        async fn create_milestone_with_id(&self, _milestone: Milestone) -> DbResult<bool> { Ok(true) }
        async fn create_relationship_with_id(&self, _rel: RelatedTo) -> DbResult<bool> { Ok(true) }
        async fn create_suggested_link_with_id(&self, _link: SuggestedLink) -> DbResult<bool> { Ok(true) }
        async fn get_milestone(&self, _id: &str) -> DbResult<Milestone> { Err(DbError::NotFound("mock".into())) }
        async fn get_relationship(&self, _id: &str) -> DbResult<RelatedTo> { Err(DbError::NotFound("mock".into())) }
        async fn get_suggested_link(&self, _id: &str) -> DbResult<SuggestedLink> { Err(DbError::NotFound("mock".into())) }
        async fn list_all_suggested_links(&self) -> DbResult<Vec<SuggestedLink>> { Ok(vec![]) }
        async fn set_suggested_link_status(&self, _id: &str, _status: SuggestionStatus, _resolved_at: Option<chrono::DateTime<chrono::Utc>>) -> DbResult<()> { Ok(()) }
    }

    // ── Phase 2a behavioural tests: Message.body + subject encryption + blind-index search ──

    use crate::mock::MockGraphDB;
    use crate::schema::{ChannelType, Message, MessageDirection};

    /// Builder: an EncryptedGraphDB wrapping a fresh MockGraphDB with unique
    /// scratch paths for the per-entity key DBs. Per-test isolation.
    fn build_encrypted_db(tag: &str) -> (Arc<MockGraphDB>, EncryptedGraphDB) {
        let inner = Arc::new(MockGraphDB::new());
        let kek = Kek::generate();
        let mk_kdb = |suffix: &str| {
            Arc::new(RwLock::new(KeyDatabase::new(
                std::env::temp_dir().join(format!("test-{tag}-{suffix}-keys.db")),
            )))
        };
        let edb = EncryptedGraphDB {
            inner: inner.clone(),
            key_db: mk_kdb("doc"),
            messages_key_db: mk_kdb("msg"),
            threads_key_db: mk_kdb("thr"),
            conversations_key_db: mk_kdb("conv"),
            contacts_key_db: mk_kdb("con"),
            share_records_key_db: mk_kdb("shr"),
            kek: Arc::new(Kek::from_bytes(*kek.as_bytes())),
            index_key: Arc::new(IndexKey::generate()),
            device_key: Arc::new(test_device_key()),
        };
        (inner, edb)
    }

    fn sample_message(conv: &str, body: &str, subject: Option<&str>) -> Message {
        let mut m = Message::new(
            conv.to_string(),
            ChannelType::Email,
            MessageDirection::Inbound,
            "contact:from".to_string(),
            vec!["contact:to".to_string()],
            body.to_string(),
        );
        m.subject = subject.map(|s| s.to_string());
        m
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn message_body_and_subject_roundtrip() {
        let (inner, edb) = build_encrypted_db("roundtrip");
        let msg = sample_message(
            "conv:1",
            "The quarterly numbers landed and they look strong.",
            Some("Q4 results"),
        );
        let created = edb.create_message(msg.clone()).await.unwrap();
        let id = created.id_string().unwrap();

        // Caller sees plaintext
        let got = edb.get_message(&id).await.unwrap();
        assert_eq!(got.body, msg.body);
        assert_eq!(got.subject.as_deref(), Some("Q4 results"));
        assert!(got.body_nonce.is_none(), "decrypted view exposes no body_nonce");
        assert!(got.subject_nonce.is_none());
        assert!(got.body_token_hashes.is_empty(), "decrypted view clears index hashes");

        // Inner row is ciphertext
        let raw = inner.get_message(&id).await.unwrap();
        assert_ne!(raw.body, msg.body, "body at rest must be ciphertext");
        assert_ne!(raw.subject.as_deref(), Some("Q4 results"), "subject at rest must be ciphertext");
        assert!(raw.body_nonce.is_some(), "body_nonce must be set after encryption");
        assert!(raw.subject_nonce.is_some(), "subject_nonce must be set after encryption");
        assert!(!raw.body_token_hashes.is_empty(), "token hashes must populate for search");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn search_returns_messages_with_matching_tokens() {
        let (_, edb) = build_encrypted_db("search-hit");
        edb.create_message(sample_message("conv:1", "let us discuss the budget tomorrow", None)).await.unwrap();
        edb.create_message(sample_message("conv:1", "weather is nice today", None)).await.unwrap();
        edb.create_message(sample_message("conv:1", "budget approval needed", Some("urgent"))).await.unwrap();

        let hits = edb.search_messages("budget").await.unwrap();
        assert_eq!(hits.len(), 2);
        for hit in &hits {
            assert!(hit.body.contains("budget"), "got plaintext body containing match");
            assert!(hit.body_nonce.is_none(), "search results are decrypted");
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn search_subject_only_match() {
        let (_, edb) = build_encrypted_db("search-subj");
        edb.create_message(sample_message(
            "conv:1",
            "see attached",
            Some("invoice from supplier"),
        )).await.unwrap();

        let hits = edb.search_messages("invoice").await.unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].subject.as_deref(), Some("invoice from supplier"));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn search_miss_returns_empty() {
        let (_, edb) = build_encrypted_db("search-miss");
        edb.create_message(sample_message("conv:1", "lunch tomorrow", None)).await.unwrap();
        let hits = edb.search_messages("zebrafish").await.unwrap();
        assert!(hits.is_empty());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn search_empty_query_returns_empty() {
        let (_, edb) = build_encrypted_db("search-empty");
        edb.create_message(sample_message("conv:1", "anything at all", None)).await.unwrap();
        let hits = edb.search_messages("").await.unwrap();
        assert!(hits.is_empty(), "empty query has no tokens, must not return the world");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn search_requires_all_tokens() {
        // CONTAINSALL semantics: every query token must appear.
        let (_, edb) = build_encrypted_db("search-all");
        edb.create_message(sample_message("conv:1", "alpha beta gamma", None)).await.unwrap();
        edb.create_message(sample_message("conv:1", "alpha delta", None)).await.unwrap();

        let both = edb.search_messages("alpha beta").await.unwrap();
        assert_eq!(both.len(), 1, "only the alpha+beta row should match");
        assert!(both[0].body.contains("beta"));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn search_skips_soft_deleted_messages() {
        let (inner, edb) = build_encrypted_db("search-deleted");
        let created = edb.create_message(sample_message("conv:1", "secret plan", None)).await.unwrap();
        let id = created.id_string().unwrap();

        // soft-delete via the inner DB (sets deleted_at on the row)
        inner.delete_message(&id).await.unwrap();

        let hits = edb.search_messages("secret").await.unwrap();
        assert!(hits.is_empty(), "deleted_at IS NOT NONE rows must be excluded");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn different_index_keys_produce_different_hashes_on_disk() {
        let (inner_a, edb_a) = build_encrypted_db("idx-a");
        let (inner_b, edb_b) = build_encrypted_db("idx-b");
        edb_a.create_message(sample_message("conv:1", "shared text here", None)).await.unwrap();
        edb_b.create_message(sample_message("conv:1", "shared text here", None)).await.unwrap();

        let a_rows = inner_a.list_all_messages().await.unwrap();
        let b_rows = inner_b.list_all_messages().await.unwrap();
        assert_eq!(a_rows.len(), 1);
        assert_eq!(b_rows.len(), 1);
        assert_ne!(
            a_rows[0].body_token_hashes,
            b_rows[0].body_token_hashes,
            "same plaintext under different index keys must hash differently",
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn list_messages_decrypts_all() {
        let (_, edb) = build_encrypted_db("list");
        for body in ["one", "two three four", "five six seven eight"] {
            edb.create_message(sample_message("conv:1", body, None)).await.unwrap();
        }
        let listed = edb.list_messages("conv:1", None, 100).await.unwrap();
        assert_eq!(listed.len(), 3);
        for m in &listed {
            assert!(m.body_nonce.is_none(), "list_messages returns decrypted views");
            // Plaintext bodies are short ASCII words — never base64.
            assert!(!m.body.contains('='), "no base64 padding leaked through");
        }
    }

    // ── Phase 2b: Thread / Conversation / Contact / ShareRecord / Document.title ──

    use crate::schema::{Conversation, Document, ShareChannel, ShareRecord, Thread};

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn document_title_roundtrip_and_search() {
        let (inner, edb) = build_encrypted_db("doc-title");
        let d1 = edb.create_document(Document::new("Quarterly Budget Report".into(), "thread:1".into(), true)).await.unwrap();
        let _ = edb.create_document(Document::new("Holiday Plans".into(), "thread:1".into(), true)).await.unwrap();

        // Read returns plaintext title; ciphertext lives in the inner row.
        let got = edb.get_document(&d1.id_string().unwrap()).await.unwrap();
        assert_eq!(got.title, "Quarterly Budget Report");
        let raw = inner.get_document(&d1.id_string().unwrap()).await.unwrap();
        assert_ne!(raw.title, "Quarterly Budget Report", "title at rest must be ciphertext");
        assert!(raw.title_nonce.is_some());
        assert!(!raw.title_token_hashes.is_empty());

        // Search hits via token blind-index.
        let hits = edb.search_documents_by_title("budget").await.unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "Quarterly Budget Report");

        let miss = edb.search_documents_by_title("submarine").await.unwrap();
        assert!(miss.is_empty());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn document_content_roundtrip_persists_nonce() {
        let (inner, edb) = build_encrypted_db("doc-content");
        let mut doc = Document::new("Ledger".into(), "thread:1".into(), true);
        doc.content = "the secret content".into();
        let d = edb.create_document(doc).await.unwrap();
        let id = d.id_string().unwrap();

        // Read returns plaintext; the inner row holds ciphertext + its nonce.
        let got = edb.get_document(&id).await.unwrap();
        assert_eq!(got.content, "the secret content");
        let raw = inner.get_document(&id).await.unwrap();
        assert_ne!(raw.content, "the secret content", "content at rest must be ciphertext");
        assert!(
            raw.encryption_nonce.is_some(),
            "content nonce must be persisted with the ciphertext (pre-v0.0.7 bug: \
             the nonce was discarded, leaving the row unreadable)"
        );

        // Same guarantees through the update path.
        let updated = edb.update_document(&id, None, Some("rewritten secret")).await.unwrap();
        assert_eq!(updated.content, "rewritten secret");
        let raw = inner.get_document(&id).await.unwrap();
        assert_ne!(raw.content, "rewritten secret");
        assert!(raw.encryption_nonce.is_some());
        assert_eq!(edb.get_document(&id).await.unwrap().content, "rewritten secret");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn document_update_rewrites_title_hashes() {
        let (_, edb) = build_encrypted_db("doc-update");
        let d = edb.create_document(Document::new("alpha beta".into(), "thread:1".into(), true)).await.unwrap();
        let id = d.id_string().unwrap();

        edb.update_document(&id, Some("gamma delta"), None).await.unwrap();

        // Old tokens no longer match; new ones do.
        assert!(edb.search_documents_by_title("alpha").await.unwrap().is_empty());
        let hits = edb.search_documents_by_title("gamma").await.unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "gamma delta");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn thread_name_and_description_roundtrip_and_lookup() {
        let (inner, edb) = build_encrypted_db("thread");
        let t = edb.create_thread(Thread::new("Operations 2026".into(), "logistics + ops".into())).await.unwrap();
        let id = t.id_string().unwrap();

        let got = edb.get_thread(&id).await.unwrap();
        assert_eq!(got.name, "Operations 2026");
        assert_eq!(got.description, "logistics + ops");

        // Ciphertext at rest, nonces populated, blind-index emitted.
        let raw = inner.get_thread(&id).await.unwrap();
        assert_ne!(raw.name, "Operations 2026");
        assert_ne!(raw.description, "logistics + ops");
        assert!(raw.name_nonce.is_some());
        assert!(raw.description_nonce.is_some());
        assert!(!raw.name_token_hashes.is_empty());

        // find_thread_by_name traverses the blind-index.
        let found = edb.find_thread_by_name("operations").await.unwrap().unwrap();
        assert_eq!(found.name, "Operations 2026");

        let missing = edb.find_thread_by_name("submarine").await.unwrap();
        assert!(missing.is_none());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn thread_update_rewrites_name_hashes() {
        let (_, edb) = build_encrypted_db("thread-update");
        let t = edb.create_thread(Thread::new("first name".into(), "desc".into())).await.unwrap();
        let id = t.id_string().unwrap();

        edb.update_thread(&id, Some("renamed thing"), None).await.unwrap();

        assert!(edb.find_thread_by_name("first").await.unwrap().is_none());
        let found = edb.find_thread_by_name("renamed").await.unwrap().unwrap();
        assert_eq!(found.name, "renamed thing");
        // description should still decrypt correctly even though we didn't change it.
        assert_eq!(found.description, "desc");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn conversation_title_roundtrip() {
        let (inner, edb) = build_encrypted_db("conv");
        let conv = edb.create_conversation(Conversation::new(
            "Tax planning with accountant".into(),
            ChannelType::Email,
            vec!["contact:a".into(), "contact:b".into()],
        )).await.unwrap();
        let id = conv.id_string().unwrap();

        let got = edb.get_conversation(&id).await.unwrap();
        assert_eq!(got.title, "Tax planning with accountant");
        let raw = inner.get_conversation(&id).await.unwrap();
        assert_ne!(raw.title, "Tax planning with accountant");
        assert!(raw.title_nonce.is_some());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn contact_name_and_notes_roundtrip() {
        let (inner, edb) = build_encrypted_db("contact");
        let mut c = Contact::new("Alice Example".into(), false);
        c.notes = "private debrief notes".into();
        let created = edb.create_contact(c).await.unwrap();
        let id = created.id_string().unwrap();

        let got = edb.get_contact(&id).await.unwrap();
        assert_eq!(got.name, "Alice Example");
        assert_eq!(got.notes, "private debrief notes");

        // Both fields ciphertext at rest with paired nonces.
        let raw = inner.get_contact(&id).await.unwrap();
        assert_ne!(raw.name, "Alice Example", "name at rest must be ciphertext");
        assert_ne!(raw.notes, "private debrief notes", "notes at rest must be ciphertext");
        assert!(raw.name_nonce.is_some());
        assert!(raw.encryption_nonce.is_some(), "notes nonce companion must be set (pre-2b bug fix)");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn contact_addresses_encrypted_at_rest_roundtrip() {
        // ATREST-002: contact addresses (email/phone) must be ciphertext at rest
        // and restored on read; find / add must still work.
        use crate::schema::{ChannelAddress, ChannelType};
        let (inner, edb) = build_encrypted_db("contact-addrs");
        let mut c = Contact::new("Bob Example".into(), false);
        c.addresses.push(ChannelAddress {
            channel: ChannelType::Email,
            address: "bob@example.com".into(),
            display_name: None,
            is_primary: true,
        });
        let created = edb.create_contact(c).await.unwrap();
        let id = created.id_string().unwrap();

        // Read back through the encrypted layer: addresses restored.
        let got = edb.get_contact(&id).await.unwrap();
        assert_eq!(got.addresses.len(), 1);
        assert_eq!(got.addresses[0].address, "bob@example.com");

        // At rest: plaintext addresses cleared, encrypted blob + nonce present,
        // and the stored blob does NOT contain the address in the clear.
        let raw = inner.get_contact(&id).await.unwrap();
        assert!(raw.addresses.is_empty(), "plaintext addresses must be cleared at rest");
        assert!(raw.addresses_nonce.is_some(), "addresses nonce must be set");
        let blob = raw.addresses_encrypted.clone().unwrap_or_default();
        assert!(!blob.contains("bob@example.com"), "address must not be plaintext in the blob");

        // find_contact_by_address resolves via decrypt-scan.
        let found = edb.find_contact_by_address("bob@example.com").await.unwrap();
        assert!(found.is_some(), "find_contact_by_address must resolve via decrypt-scan");
        assert_eq!(found.unwrap().id_string().unwrap(), id);

        // add_contact_address appends and re-encrypts the whole set.
        let c2 = edb
            .add_contact_address(
                &id,
                ChannelAddress {
                    channel: ChannelType::Phone,
                    address: "+41791234567".into(),
                    display_name: None,
                    is_primary: false,
                },
            )
            .await
            .unwrap();
        assert_eq!(c2.addresses.len(), 2);
        let got2 = edb.get_contact(&id).await.unwrap();
        assert_eq!(got2.addresses.len(), 2);
        let raw2 = inner.get_contact(&id).await.unwrap();
        assert!(raw2.addresses.is_empty(), "addresses still cleared at rest after add");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn commit_mac_roundtrip_and_tamper_detection() {
        // AUTOCOMMIT-001: local commits get a device-keyed MAC; tampering the
        // stored snapshot invalidates it, and legacy unsigned commits are
        // tolerated.
        let (_inner, edb) = build_encrypted_db("commit-mac");
        let doc = edb
            .create_document(Document::new("D".into(), "thread:t".into(), true))
            .await
            .unwrap();
        let doc_id = doc.id_string().unwrap();
        edb.update_document(&doc_id, Some("D"), Some("body v1")).await.unwrap();

        let commit = edb.commit_document(&doc_id, "snapshot").await.unwrap();
        assert!(commit.signature.is_some(), "commit must be MAC-stamped");
        assert!(edb.commit_mac_ok(&commit), "a fresh commit's MAC must verify");

        // Tamper: alter the snapshot content but keep the old MAC → must fail.
        let mut tampered = commit.clone();
        tampered.snapshot.content = "evil rewrite".into();
        assert!(!edb.commit_mac_ok(&tampered), "a tampered commit MAC must fail");

        // Legacy unsigned commit (no MAC) is tolerated so old history still reads.
        let mut legacy = commit.clone();
        legacy.signature = None;
        assert!(edb.commit_mac_ok(&legacy), "legacy unsigned commit is tolerated");
    }

    /// Lot 0.11 (N2) invariant: after a restore through the encrypted layer,
    /// every commit of the document — the restore commit included — is
    /// MAC-stamped and verifies. Checked over the at-rest rows of the inner DB.
    async fn assert_restore_commit_is_macd(inner: Arc<dyn GraphDB>, edb: EncryptedGraphDB) {
        let doc = edb
            .create_document(Document::new("D".into(), "thread:t".into(), true))
            .await
            .unwrap();
        let doc_id = doc.id_string().unwrap();
        edb.update_document(&doc_id, Some("D"), Some("body v1")).await.unwrap();
        let c1 = edb.commit_document(&doc_id, "v1").await.unwrap();
        edb.update_document(&doc_id, Some("D"), Some("body v2")).await.unwrap();
        edb.commit_document(&doc_id, "v2").await.unwrap();

        let restored = edb.restore_document(&doc_id, &c1.id_string().unwrap()).await.unwrap();
        assert_eq!(restored.content, "body v1");

        let commits = inner.list_document_commits(&doc_id).await.unwrap();
        assert!(
            commits.iter().any(|c| c.message.starts_with("Restored from")),
            "a restore must record a commit"
        );
        assert_eq!(commits.len(), 3, "exactly one restore commit");
        for c in &commits {
            assert!(c.signature.is_some(), "commit '{}' carries no MAC", c.message);
            assert!(edb.commit_mac_ok(c), "commit '{}' MAC must verify", c.message);
        }
        // And the restore commit can itself be restored from (it verifies).
        let restore_commit = commits.iter().find(|c| c.message.starts_with("Restored from")).unwrap();
        edb.restore_document(&doc_id, &restore_commit.id_string().unwrap()).await.unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn restore_commit_is_macd_over_mock() {
        let (inner, edb) = build_encrypted_db("restore-mac-mock");
        assert_restore_commit_is_macd(inner, edb).await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn restore_commit_is_macd_over_surreal() {
        use crate::surreal::{StorageMode, SurrealGraphDB};
        let raw = SurrealGraphDB::new(StorageMode::Memory).await.unwrap();
        raw.connect().await.unwrap();
        raw.init_schema().await.unwrap();
        let inner: Arc<dyn GraphDB> = Arc::new(raw);
        let (_, template) = build_encrypted_db("restore-mac-surreal");
        let edb = EncryptedGraphDB { inner: inner.clone(), ..template };
        assert_restore_commit_is_macd(inner, edb).await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn contact_update_re_encrypts_fields() {
        let (_, edb) = build_encrypted_db("contact-update");
        let c = edb.create_contact(Contact::new("Original Name".into(), false)).await.unwrap();
        let id = c.id_string().unwrap();

        let after = edb.update_contact(&id, Some("New Name"), Some("now with notes"), None).await.unwrap();
        assert_eq!(after.name, "New Name");
        assert_eq!(after.notes, "now with notes");

        // Notes field can be empty if cleared (passing Some("") at the trait layer).
        let cleared = edb.update_contact(&id, None, Some(""), None).await.unwrap();
        assert_eq!(cleared.notes, "");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn contact_create_with_empty_notes_no_notes_nonce() {
        // Notes empty at create time: we skip the encryption write, so the
        // encryption_nonce stays None and reads see the empty plaintext.
        let (inner, edb) = build_encrypted_db("contact-empty-notes");
        let c = edb.create_contact(Contact::new("No Notes".into(), false)).await.unwrap();
        let id = c.id_string().unwrap();

        let raw = inner.get_contact(&id).await.unwrap();
        assert_eq!(raw.notes, "", "no ciphertext written when notes was empty");
        assert!(raw.encryption_nonce.is_none());
        // But name IS encrypted unconditionally.
        assert!(raw.name_nonce.is_some());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn share_record_via_url_roundtrip() {
        let (inner, edb) = build_encrypted_db("share");
        let rec = ShareRecord {
            id: None,
            pii_record_id: "pii_record:abc".into(),
            to_entity_id: "entity:acme".into(),
            via_message_id: None,
            via_url: Some("https://acme.com/signup".into()),
            shared_at: chrono::Utc::now(),
            channel: ShareChannel::Web,
            via_url_nonce: None,
            to_address: None,
            to_address_nonce: None,
            not_confirmed: false,
        };
        let created = edb.create_share_record(rec).await.unwrap();
        let id = created.id_string().unwrap();

        let got = edb.get_share_record(&id).await.unwrap();
        assert_eq!(got.via_url.as_deref(), Some("https://acme.com/signup"));

        let raw = inner.get_share_record(&id).await.unwrap();
        assert!(raw.via_url.is_some());
        assert_ne!(raw.via_url.as_deref(), Some("https://acme.com/signup"), "url at rest must be ciphertext");
        assert!(raw.via_url_nonce.is_some());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn share_record_without_via_url_passes_through() {
        // Common case for IM/email channels: pii_record_id + via_message_id only;
        // no via_url to encrypt.
        let (inner, edb) = build_encrypted_db("share-nourl");
        let rec = ShareRecord {
            id: None,
            pii_record_id: "pii_record:abc".into(),
            to_entity_id: "entity:acme".into(),
            via_message_id: Some("message:1".into()),
            via_url: None,
            shared_at: chrono::Utc::now(),
            channel: ShareChannel::Email,
            via_url_nonce: None,
            to_address: None,
            to_address_nonce: None,
            not_confirmed: false,
        };
        let created = edb.create_share_record(rec).await.unwrap();
        let id = created.id_string().unwrap();

        let raw = inner.get_share_record(&id).await.unwrap();
        assert!(raw.via_url.is_none());
        assert!(raw.via_url_nonce.is_none(), "no nonce written when via_url was None");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn search_documents_skips_soft_deleted() {
        let (inner, edb) = build_encrypted_db("doc-deleted");
        let d = edb.create_document(Document::new("secret document".into(), "thread:1".into(), true)).await.unwrap();
        let id = d.id_string().unwrap();
        inner.soft_delete_document(&id).await.unwrap();
        let hits = edb.search_documents_by_title("secret").await.unwrap();
        assert!(hits.is_empty(), "soft-deleted rows must be excluded from blind-index search");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn find_thread_skips_soft_deleted() {
        let (inner, edb) = build_encrypted_db("thread-deleted");
        let t = edb.create_thread(Thread::new("Confidential project".into(), "d".into())).await.unwrap();
        let id = t.id_string().unwrap();
        inner.soft_delete_thread(&id).await.unwrap();
        let found = edb.find_thread_by_name("confidential").await.unwrap();
        assert!(found.is_none());
    }

    // ── Key-DB persistence guard ───────────────────────────────────────
    //
    // Regression for the Phase 2c on-device finding: encrypt_with mints a
    // per-entity key into the in-memory KeyDatabase, but used to never call
    // KeyDatabase::save(). Without persistence, the key vanished on app
    // restart and any encrypted row became permanently unreadable. These
    // tests pin the post-fix behaviour: minting a key persists the
    // KeyDatabase file to disk, and a fresh layer reading that file can
    // decrypt the row.

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn mint_persists_key_db_to_disk() {
        // Use a unique dir so we own the keys.threads.db file.
        let tag = "persist-keydb";
        let dir = std::env::temp_dir().join(format!("test-{tag}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let threads_kdb_path = dir.join("keys.threads.db");

        let inner = Arc::new(crate::mock::MockGraphDB::new());
        let kek = Kek::generate();
        let dk = test_device_key();
        let dk_arc = Arc::new(test_device_key()); // same secret (deterministic from "test"/"salt"/"test-device")
        assert_eq!(dk.as_bytes(), dk_arc.as_bytes());

        let edb = EncryptedGraphDB {
            inner: inner.clone(),
            key_db: Arc::new(RwLock::new(KeyDatabase::new(dir.join("keys.db")))),
            messages_key_db: Arc::new(RwLock::new(KeyDatabase::new(dir.join("keys.messages.db")))),
            threads_key_db: Arc::new(RwLock::new(KeyDatabase::new(threads_kdb_path.clone()))),
            conversations_key_db: Arc::new(RwLock::new(KeyDatabase::new(dir.join("keys.conv.db")))),
            contacts_key_db: Arc::new(RwLock::new(KeyDatabase::new(dir.join("keys.contacts.db")))),
            share_records_key_db: Arc::new(RwLock::new(KeyDatabase::new(dir.join("keys.shares.db")))),
            kek: Arc::new(Kek::from_bytes(*kek.as_bytes())),
            index_key: Arc::new(IndexKey::generate()),
            device_key: dk_arc,
        };

        // Sanity: file does not exist before any write.
        assert!(!threads_kdb_path.exists());

        // Create a thread — this mints a per-thread key and should persist.
        edb.create_thread(Thread::new("any thread".into(), "x".into())).await.unwrap();

        // The threads key DB file now lives on disk under the KEK.
        assert!(threads_kdb_path.exists(), "keys.threads.db must be persisted after a key is minted");
        let bytes_on_disk = std::fs::metadata(&threads_kdb_path).unwrap().len();
        assert!(bytes_on_disk > 0, "persisted key DB must be non-empty");

        // And the wire format is recoverable by another reader with the same KEK
        // (the content-chain root — what guardian recovery restores).
        let _ = &dk; // DeviceKey no longer seals the store; kept for the MAC field above
        let recovered = KeyDatabase::load(&threads_kdb_path, &kek).unwrap();
        assert!(!recovered.is_empty(), "loaded key DB must contain the minted thread key");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn restart_simulation_recovers_encrypted_thread() {
        // Full "create on session A → reload on session B with the same keys"
        // simulation. The MockGraphDB is shared across both sessions to
        // simulate the underlying SurrealDB persisting rows; the KeyDatabase
        // file IS the only encryption-state bridge.
        let tag = "persist-restart";
        let dir = std::env::temp_dir().join(format!("test-{tag}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let inner = Arc::new(crate::mock::MockGraphDB::new());
        let kek = Kek::generate();
        let kek_bytes = *kek.as_bytes();
        let dk_bytes = *test_device_key().as_bytes();
        let _ = dk_bytes; // (DeviceKey::derive is deterministic from passphrase + device_id, so we just rebuild)

        let mk_layer = || EncryptedGraphDB {
            inner: inner.clone(),
            key_db: Arc::new(RwLock::new(
                if dir.join("keys.db").exists() {
                    KeyDatabase::load(&dir.join("keys.db"), &Kek::from_bytes(kek_bytes)).unwrap()
                } else { KeyDatabase::new(dir.join("keys.db")) }
            )),
            messages_key_db: Arc::new(RwLock::new(KeyDatabase::new(dir.join("keys.messages.db")))),
            threads_key_db: Arc::new(RwLock::new(
                if dir.join("keys.threads.db").exists() {
                    KeyDatabase::load(&dir.join("keys.threads.db"), &Kek::from_bytes(kek_bytes)).unwrap()
                } else { KeyDatabase::new(dir.join("keys.threads.db")) }
            )),
            conversations_key_db: Arc::new(RwLock::new(KeyDatabase::new(dir.join("keys.conv.db")))),
            contacts_key_db: Arc::new(RwLock::new(KeyDatabase::new(dir.join("keys.contacts.db")))),
            share_records_key_db: Arc::new(RwLock::new(KeyDatabase::new(dir.join("keys.shares.db")))),
            kek: Arc::new(Kek::from_bytes(kek_bytes)),
            index_key: Arc::new(IndexKey::generate()), // index key is irrelevant for raw decrypt
            device_key: Arc::new(test_device_key()),
        };

        // Session A: create the thread, verify it round-trips.
        let id = {
            let edb_a = mk_layer();
            let created = edb_a.create_thread(Thread::new("Secret Plan".into(), "private".into())).await.unwrap();
            let id = created.id_string().unwrap();
            let got = edb_a.get_thread(&id).await.unwrap();
            assert_eq!(got.name, "Secret Plan");
            assert_eq!(got.description, "private");
            id
            // edb_a goes out of scope: simulates the app being killed.
        };

        // Session B: brand new layer, reloading the keys from disk. The
        // underlying MockGraphDB row still holds ciphertext + nonces.
        let edb_b = mk_layer();
        let recovered = edb_b.get_thread(&id).await.unwrap();
        assert_eq!(recovered.name, "Secret Plan", "session B must decrypt name with the persisted key");
        assert_eq!(recovered.description, "private");

        let _ = std::fs::remove_dir_all(&dir);
    }
}


/// FC3: the key database entry a remembered choice is sealed under.
fn choice_entity(blind: &str) -> String {
    format!("thread_choice:{blind}")
}
