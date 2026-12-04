use std::sync::{Arc, Mutex};

use libp2p::identity::{Keypair, PublicKey};
use libp2p::PeerId;
use sha2::{Digest, Sha256};
use sovereign_db::schema::{
    Contact, Conversation, Entity, MailAddition, Message, Milestone, PiiRecord, RelatedTo,
    ShareRecord, SuggestedLink, Thread,
};
#[cfg(test)]
use sovereign_db::schema::Commit;
use sovereign_db::GraphDB;

use crate::error::{P2pError, P2pResult};
use crate::protocol::manifest::{
    DocumentManifestEntry, EntityManifestEntry, PiiRecordManifestEntry, RowManifestEntry,
    ShareRecordManifestEntry, SyncManifest, ThreadManifestEntry,
};
use crate::protocol::sync::{EncryptedCommit, EncryptedRow, SyncTable};
use crate::version_store::{RowVersion, VersionStore};

/// Maximum tolerated clock skew into the future for a remote row's LWW
/// timestamp (P2P-003, cheap mitigation). Timestamps are attacker-influenced,
/// so a far-future value would otherwise silently win last-writer-wins. We
/// reject any remote row whose timestamp is more than this far ahead of our
/// own clock. The deep fix (signed monotonic counters) is deferred.
const MAX_FUTURE_SKEW: chrono::Duration = chrono::Duration::hours(24);

/// Maximum amount a remote row's Lamport `version_counter` may exceed our
/// local high-water (`VersionStore::own_counter`) in a single apply.
///
/// `p2p-no-per-doc-authz`: the envelope signature only proves the *sender*
/// signed the row, and a paired peer freely chooses `version_counter` and
/// signs it with its own key — so neither the signature nor the
/// `version_device == sender` gate stops a forged-high counter (e.g.
/// `u64::MAX`) from winning every `(counter, device_id)` LWW race and
/// silently overwriting any record cluster-wide. We bound the trusted
/// advance: an honest device's counter is a Lamport clock that bumps by one
/// per local edit and merges to the max it has seen, so it never leaps this
/// far ahead of what we've already synced. This kills the instant-win forge;
/// the non-destructive apply path (preserve prior version + LLM audit +
/// surface) covers the residual bounded-overwrite case.
const MAX_COUNTER_ADVANCE: u64 = 1_000_000;

/// Whether a line of Previous values offers « Restore » (ch. 05, v2.0.214): a thread's, a contact's
/// and a live PII record's do; a PII record she removed does not, nor a table restore is not wired
/// for. Both hosts take their « Restore » from here.
pub async fn previous_value_offers_restore(db: &dyn GraphDB, recovery_id: &str) -> bool {
    let Ok(rec) = db.get_row_recovery(recovery_id).await else { return false };
    match rec.table.as_str() {
        "thread" | "contact" => true,
        "pii_record" => db.get_pii_record(&rec.row_id).await.is_ok_and(|r| r.deleted_at.is_none()),
        _ => false,
    }
}

/// What a restore from Previous values did, for the host that offered it
/// (spec ch. 05, *A restore that fails is said*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoreOutcome {
    /// The previous value is back, and the entry left Previous values.
    Restored,
    /// Nothing changed: the entry stays, the current value stays.
    NotRestored {
        /// The row, named as the person sees it: the thread's name, the
        /// contact's name, the PII record's label.
        what: String,
        why: NotRestoredReason,
    },
    /// The host's wait for the node's answer ran out: the node may still carry
    /// the restore out, so this is never « Not restored » (spec ch. 05, a
    /// restore that answers late).
    NoAnswerYet {
        /// The row, named as for `NotRestored`.
        what: String,
    },
}

/// Why a restore did not happen, in the plain words the notice gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotRestoredReason {
    /// The host could not reach the sync layer.
    SyncNotRunning,
    /// The previous value could not be unsealed or decoded.
    PreviousUnreadable,
    /// The write was refused, for any reason that has no sentence of its own;
    /// its detail goes to the log, never to the notice.
    WriteRefused,
}

impl NotRestoredReason {
    /// « sync is not running », « the previous value could not be read », « the
    /// write was refused ».
    pub fn sentence(self) -> &'static str {
        match self {
            NotRestoredReason::SyncNotRunning => "sync is not running",
            NotRestoredReason::PreviousUnreadable => "the previous value could not be read",
            NotRestoredReason::WriteRefused => "the write was refused",
        }
    }
}

impl RestoreOutcome {
    /// The notice a failure shows, « Not restored: {what} — {why} », or a late
    /// answer, « No answer from sync yet for {what}. It may still be
    /// restored. »; none for a restore that worked.
    pub fn notice(&self) -> Option<String> {
        match self {
            RestoreOutcome::Restored => None,
            RestoreOutcome::NotRestored { what, why } => {
                Some(format!("Not restored: {what} \u{2014} {}", why.sentence()))
            }
            RestoreOutcome::NoAnswerYet { what } => {
                Some(format!("No answer from sync yet for {what}. It may still be restored."))
            }
        }
    }
}

/// Why the restore of a previous value stopped, with the detail that goes to
/// the log only.
enum RestoreFailure {
    /// Nothing changed.
    Not(NotRestoredReason, String),
    /// The previous value is back; only its entry could not leave Previous
    /// values.
    EntryKept(String),
}

impl RestoreFailure {
    fn unreadable(detail: String) -> Self {
        RestoreFailure::Not(NotRestoredReason::PreviousUnreadable, detail)
    }

    fn refused(detail: String) -> Self {
        RestoreFailure::Not(NotRestoredReason::WriteRefused, detail)
    }

    fn detail(self) -> String {
        match self {
            RestoreFailure::Not(_, d) | RestoreFailure::EntryKept(d) => d,
        }
    }
}

/// The row a previous value belongs to, named as the person sees it now: the
/// thread's name, the contact's name, the PII record's label; a plain noun when
/// the row has no name or cannot be read. Used for the notice of a restore that
/// fails, also by a host that names the row itself because sync is not running.
pub async fn previous_value_name(db: &dyn GraphDB, recovery_id: &str) -> String {
    match db.get_row_recovery(recovery_id).await {
        Ok(rec) => row_name(db, &rec.table, &rec.row_id).await,
        Err(_) => "an item".into(),
    }
}

async fn row_name(db: &dyn GraphDB, table: &str, row_id: &str) -> String {
    fn named(name: Option<String>, otherwise: &str) -> String {
        name.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| otherwise.to_string())
    }
    match table {
        "thread" => named(db.get_thread(row_id).await.ok().map(|t| t.name), "a thread"),
        "contact" => named(db.get_contact(row_id).await.ok().map(|c| c.name), "a contact"),
        "pii_record" => named(db.get_pii_record(row_id).await.ok().and_then(|p| p.label), "a personal-data record"),
        "entity" => "a person or organisation".into(),
        "message" => "a message".into(),
        "conversation" => "a conversation".into(),
        "suggested_link" => "a suggested link".into(),
        "mail_addition" => "an addition to your mail".into(),
        _ => "an item".into(),
    }
}

/// Middleware between the P2P networking layer and the database.
///
/// Owns an `Arc<dyn GraphDB>` and exposes async methods for building
/// manifests, fetching/applying commits, and checking commit ancestry.
pub struct SyncService {
    db: Arc<dyn GraphDB>,
    device_id: String,
    /// Per-account key that AEAD-seals the **manifest** envelope (P2P-002).
    /// Derived from the shared AccountKey
    /// ([`AccountKey::derive_transport_key`]), so every paired device has
    /// the same one. Row/commit envelopes use the per-pair keys instead
    /// (P1.4 / P2P-005).
    transport_key: [u8; 32],
    /// This device's libp2p identity keypair. Every outgoing row envelope
    /// is Ed25519-signed with it (P1.3 / P2P-003); receivers verify
    /// against the public key embedded in the sender's PeerId.
    pub(crate) keypair: Keypair,
    /// Per-device Lamport clock + per-row version map (P1.3). Guards the
    /// row-level LWW so resolution orders by signed `(counter, device_id)`
    /// stamps instead of forgeable wall-clock timestamps. std Mutex —
    /// never held across an await.
    versions: Mutex<VersionStore>,
    /// `peer_id → pair key` (P1.4 / P2P-005): the AEAD key sealing every
    /// row/commit envelope exchanged with that specific peer. Populated
    /// from the PairingManager at startup and on pairing changes via
    /// [`Self::set_pair_keys`]. A peer with no entry fails CLOSED — no
    /// data can be sealed for or unsealed from it.
    pair_keys: std::sync::RwLock<std::collections::HashMap<String, [u8; 32]>>,
    /// The persona's document service (C-WIRE, step 4): every document state
    /// is read from it and applied through it. Without one, this device
    /// exchanges no documents (rows only).
    pub(crate) documents: Option<Arc<sovereign_docs::DocumentService>>,
    /// The incoming-change analysis (C-WIRE 13), run on every applied
    /// document change.
    pub(crate) analysis: Option<Arc<dyn crate::wire::IncomingAnalysis>>,
    /// The model's verdict, run in the background (C-WIRE 13, v2.0.22).
    pub(crate) model_verdicts: std::sync::RwLock<Option<Arc<crate::wire::ModelVerdicts>>>,
    /// What this device does when reviews of personal data arrive (C-SWEEP SW5, v2.0.205).
    pii_review_hook: std::sync::RwLock<Option<Arc<dyn PiiReviewArrived>>>,
    /// What this device does when a change is refused for its counter (ch. 05, v2.0.218).
    rows_refused_hook: std::sync::RwLock<Option<Arc<dyn RowsRefused>>>,
    /// The devices already told of, this service's life (once per device and per session).
    refused_told: Mutex<std::collections::HashSet<String>>,
}

/// What a device does when a paired device's change is refused for its counter (spec ch. 05,
/// v2.0.218): said to her once per device and per session, nothing applied.
pub trait RowsRefused: Send + Sync {
    /// Called at the first row of `device` (its peer id) refused for its counter this session.
    fn rows_refused(&self, device: &str);
}

/// What a device does when reviews of personal data arrive by sync (spec ch. 09, C-SWEEP SW5,
/// v2.0.205): a device that holds a message applies the review to its stored body.
#[async_trait::async_trait]
pub trait PiiReviewArrived: Send + Sync {
    /// Called after a sync applied rows of the personal-data records, with the ids of the records
    /// whose review state a received row changed on this device (or created here).
    async fn review_arrived(&self, record_ids: Vec<String>);
}

impl SyncService {
    /// The hook called after a sync applies personal-data records whose review state changed.
    /// The hook told when a change is refused for its counter, once per device (ch. 05).
    pub fn on_rows_refused(&self, hook: Arc<dyn RowsRefused>) {
        if let Ok(mut g) = self.rows_refused_hook.write() {
            *g = Some(hook);
        }
    }

    /// Ch. 05: whether a counter is implausibly far beyond what this device has seen. Checked for
    /// every row, in every table, new here or held, before it is applied.
    fn counter_past_bound(&self, counter: u64) -> bool {
        let high_water = self.versions.lock().unwrap_or_else(|e| e.into_inner()).own_counter();
        counter > high_water.saturating_add(MAX_COUNTER_ADVANCE)
    }

    /// A row of `device` refused for its counter: told once per device in this service's life.
    fn tell_refused(&self, device: &str) {
        let first = self.refused_told.lock().unwrap_or_else(|e| e.into_inner()).insert(device.to_string());
        if first {
            if let Some(h) = self.rows_refused_hook.read().ok().and_then(|g| g.clone()) {
                h.rows_refused(device);
            }
        }
    }

    pub fn on_pii_review_arrived(&self, hook: Arc<dyn PiiReviewArrived>) {
        if let Ok(mut g) = self.pii_review_hook.write() {
            *g = Some(hook);
        }
    }

    pub fn new(
        db: Arc<dyn GraphDB>,
        device_id: String,
        transport_key: [u8; 32],
        keypair: Keypair,
        versions: VersionStore,
    ) -> Self {
        Self {
            db,
            device_id,
            transport_key,
            keypair,
            versions: Mutex::new(versions),
            pair_keys: std::sync::RwLock::new(std::collections::HashMap::new()),
            documents: None,
            analysis: None,
            pii_review_hook: std::sync::RwLock::new(None),
            rows_refused_hook: std::sync::RwLock::new(None),
            refused_told: Mutex::new(std::collections::HashSet::new()),
            model_verdicts: std::sync::RwLock::new(None),
        }
    }

    /// The per-account sync transport key (P2P-002). Used by the node to
    /// encrypt/decrypt the manifest envelope.
    pub fn transport_key(&self) -> &[u8; 32] {
        &self.transport_key
    }

    /// Replace the per-pair key map (P1.4). Called at startup from the
    /// persisted PairingManager and whenever a device is paired/unpaired.
    pub fn set_pair_keys(&self, keys: std::collections::HashMap<String, [u8; 32]>) {
        *self.pair_keys.write().expect("pair key lock poisoned") = keys;
    }

    /// Install a single pair key without disturbing the rest of the map.
    /// Used by the P3.1 pairing handshake so a freshly paired device can
    /// sync immediately, before the app has persisted the pairing list.
    pub fn add_pair_key(&self, peer_id: String, key: [u8; 32]) {
        self.pair_keys
            .write()
            .expect("pair key lock poisoned")
            .insert(peer_id, key);
    }

    /// The sealing key for envelopes exchanged with `peer`. Fails closed:
    /// without a pair key no row or commit can leave for — or be accepted
    /// from — that peer.
    pub(crate) fn pair_key_for(&self, peer: &PeerId) -> P2pResult<[u8; 32]> {
        self.pair_keys
            .read()
            .expect("pair key lock poisoned")
            .get(&peer.to_string())
            .copied()
            .ok_or_else(|| {
                P2pError::SyncError(format!(
                    "no pair key for peer {peer}; refusing to seal/unseal sync data (P2P-005)"
                ))
            })
    }

    /// Build a SyncManifest from all syncable tables in the database.
    /// Documents track via commit chain; threads/entities/pii_records/
    /// share_records use the row-level last-writer-wins protocol.
    ///
    /// H-p2p1: soft-deleted rows are INCLUDED (via the `*_including_deleted`
    /// sync-scope lists) with their LWW timestamp advanced to the deletion
    /// time. A tombstone omitted from the manifest looks merely absent, so a
    /// peer still holding the row live re-pushes it and resurrects deleted
    /// data — including deleted PII.
    pub async fn build_manifest(&self) -> P2pResult<SyncManifest> {
        let mut manifest = SyncManifest::new(self.device_id.clone());
        manifest.wire_version = Some(crate::wire::WIRE_VERSION);

        // --- Documents (C-WIRE: normalised hashes, stamps, purge markers,
        // from the document service). The pre-step-4 entries are not sent
        // then: an older build exchanges no documents with this one (C-WIRE
        // 12). Without a document service (tests of the row protocol), the
        // documents are listed as before, read-only.
        if let Some(docs) = self.documents.clone() {
            self.manifest_documents(&docs, &mut manifest).await?;
        } else {
            self.manifest_legacy_documents(&mut manifest).await?;
        }
        self.manifest_rows(manifest).await
    }

    async fn manifest_legacy_documents(&self, manifest: &mut SyncManifest) -> P2pResult<()> {
        let docs = self
            .db
            .list_documents_including_deleted()
            .await
            .map_err(|e| P2pError::SyncError(format!("failed to list documents: {e}")))?;
        for doc in &docs {
            let doc_id = match doc.id_string() {
                Some(id) => id,
                None => continue,
            };
            let commits = self
                .db
                .list_document_commits(&doc_id)
                .await
                .unwrap_or_default();
            // The deleted state must be part of the content identity, or two
            // copies with equal content but different deleted state read as
            // "in sync" and the deletion never propagates.
            let mut ch = content_hash(&doc.content);
            if doc.deleted_at.is_some() {
                ch.push_str(":tombstone");
            }
            manifest.documents.push(DocumentManifestEntry {
                doc_id,
                head_commit: doc.head_commit.clone(),
                commit_count: commits.len() as u32,
                content_hash: ch,
                modified_at: lww_ts(doc.modified_at.to_rfc3339(), &doc.deleted_at),
                deleted_at: doc.deleted_at.clone(),
            });
        }
        Ok(())
    }

    async fn manifest_rows(&self, mut manifest: SyncManifest) -> P2pResult<SyncManifest> {
        // --- Threads ---
        let threads = self
            .db
            .list_threads_including_deleted()
            .await
            .map_err(|e| P2pError::SyncError(format!("failed to list threads: {e}")))?;
        for t in &threads {
            let id = match t.id_string() {
                Some(id) => id,
                None => continue,
            };
            manifest.threads.push(ThreadManifestEntry {
                thread_id: id,
                modified_at: lww_ts(t.modified_at.to_rfc3339(), &t.deleted_at),
                content_hash: hash_thread(t),
                deleted_at: t.deleted_at.clone(),
            });
            if let Some(st) = t.stamp.as_deref().and_then(sovereign_docs::parse_thread_stamp) {
                manifest.thread_stamps.push(crate::protocol::manifest::ThreadStampEntry {
                    thread_id: t.id_string().unwrap_or_default(),
                    stamp: crate::protocol::manifest::WireStamp {
                        wall_ms: st.wall_ms,
                        counter: st.counter,
                        device: st.device,
                    },
                });
            }
        }

        // C-MERGE MG4: the merge stamps travel beside the thread stamps, as a
        // list of their own; `hash_thread` does not change, so an older peer
        // (which sends no such list) never re-requests a merged thread.
        let mut merge_stamps = Vec::new();
        for t in &threads {
            let (Some(id), Some(st)) =
                (t.id_string(), t.merge_stamp.as_deref().and_then(sovereign_docs::parse_thread_stamp))
            else {
                continue;
            };
            merge_stamps.push(crate::protocol::manifest::ThreadStampEntry {
                thread_id: id,
                stamp: crate::protocol::manifest::WireStamp { wall_ms: st.wall_ms, counter: st.counter, device: st.device },
            });
        }
        manifest.thread_merge_stamps = Some(merge_stamps);

        // --- Entities ---
        let entities = self
            .db
            .list_entities_including_deleted()
            .await
            .map_err(|e| P2pError::SyncError(format!("failed to list entities: {e}")))?;
        for e in &entities {
            let id = match e.id_string() {
                Some(id) => id,
                None => continue,
            };
            manifest.entities.push(EntityManifestEntry {
                entity_id: id,
                modified_at: lww_ts(e.modified_at.to_rfc3339(), &e.deleted_at),
                content_hash: hash_entity(e),
                deleted_at: e.deleted_at.clone(),
            });
        }

        // --- PII records ---
        let pii_records = self
            .db
            .list_pii_records_including_deleted()
            .await
            .map_err(|e| P2pError::SyncError(format!("failed to list pii_records: {e}")))?;
        for r in &pii_records {
            let id = match r.id_string() {
                Some(id) => id,
                None => continue,
            };
            manifest.pii_records.push(PiiRecordManifestEntry {
                record_id: id,
                discovered_at: lww_ts(r.discovered_at.to_rfc3339(), &r.deleted_at),
                content_hash: hash_pii_record(r),
                deleted_at: r.deleted_at.clone(),
            });
        }

        // --- Share records (append-only) ---
        let share_records = self
            .db
            .list_all_share_records()
            .await
            .map_err(|e| P2pError::SyncError(format!("failed to list share_records: {e}")))?;
        for s in &share_records {
            let id = match s.id_string() {
                Some(id) => id,
                None => continue,
            };
            manifest.share_records.push(ShareRecordManifestEntry {
                record_id: id,
                shared_at: s.shared_at.to_rfc3339(),
                content_hash: hash_share_record(s),
            });
        }

        // --- P2 tables (generic row entries) ---

        let contacts = self
            .db
            .list_contacts_including_deleted()
            .await
            .map_err(|e| P2pError::SyncError(format!("failed to list contacts: {e}")))?;
        for c in &contacts {
            let Some(id) = c.id_string() else { continue };
            manifest.contacts.push(RowManifestEntry {
                id,
                modified_at: lww_ts(c.modified_at.to_rfc3339(), &c.deleted_at),
                content_hash: hash_contact(c),
                deleted_at: c.deleted_at.clone(),
            });
        }

        let messages = self
            .db
            .list_messages_including_deleted()
            .await
            .map_err(|e| P2pError::SyncError(format!("failed to list messages: {e}")))?;
        for m in &messages {
            let Some(id) = m.id_string() else { continue };
            manifest.messages.push(RowManifestEntry {
                id,
                modified_at: lww_ts(m.created_at.to_rfc3339(), &m.deleted_at),
                content_hash: hash_message(m),
                deleted_at: m.deleted_at.clone(),
            });
        }

        let conversations = self
            .db
            .list_conversations_including_deleted()
            .await
            .map_err(|e| P2pError::SyncError(format!("failed to list conversations: {e}")))?;
        for v in &conversations {
            let Some(id) = v.id_string() else { continue };
            manifest.conversations.push(RowManifestEntry {
                id,
                modified_at: lww_ts(
                    v.last_message_at.unwrap_or(v.created_at).to_rfc3339(),
                    &v.deleted_at,
                ),
                content_hash: hash_conversation(v),
                deleted_at: v.deleted_at.clone(),
            });
        }

        let milestones = self
            .db
            .list_all_milestones()
            .await
            .map_err(|e| P2pError::SyncError(format!("failed to list milestones: {e}")))?;
        for ms in &milestones {
            let Some(id) = ms.id_string() else { continue };
            manifest.milestones.push(RowManifestEntry {
                id,
                modified_at: ms.timestamp.to_rfc3339(),
                content_hash: hash_milestone(ms),
                deleted_at: None,
            });
        }

        let relationships = self
            .db
            .list_all_relationships()
            .await
            .map_err(|e| P2pError::SyncError(format!("failed to list relationships: {e}")))?;
        for r in &relationships {
            let Some(id) = r.id_string() else { continue };
            manifest.relationships.push(RowManifestEntry {
                id,
                modified_at: r.created_at.to_rfc3339(),
                content_hash: hash_relationship(r),
                deleted_at: None,
            });
        }

        let suggested_links = self
            .db
            .list_all_suggested_links()
            .await
            .map_err(|e| P2pError::SyncError(format!("failed to list suggested_links: {e}")))?;
        for l in &suggested_links {
            let Some(id) = l.id_string() else { continue };
            manifest.suggested_links.push(RowManifestEntry {
                id,
                modified_at: l.resolved_at.unwrap_or(l.created_at).to_rfc3339(),
                content_hash: hash_suggested_link(l),
                deleted_at: None,
            });
        }

        // The person's mail additions (C-COMMS CM15), her undoing as a tombstone.
        let additions = self
            .db
            .list_mail_additions_including_deleted()
            .await
            .map_err(|e| P2pError::SyncError(format!("failed to list mail additions: {e}")))?;
        for a in &additions {
            let Some(id) = a.id_string() else { continue };
            manifest.mail_additions.push(RowManifestEntry {
                id,
                modified_at: lww_ts(a.modified_at.to_rfc3339(), &a.deleted_at),
                content_hash: hash_mail_addition(a),
                deleted_at: a.deleted_at.clone(),
            });
        }

        Ok(manifest)
    }

    /// Check if `potential_ancestor` is in the commit chain of `doc_id`.
    ///
    /// Walks the chain from `descendant` backwards through parent_commit links.
    /// Returns true if `potential_ancestor` is found in the chain.
    pub async fn is_ancestor(
        &self,
        doc_id: &str,
        potential_ancestor: &str,
        descendant: &str,
    ) -> bool {
        let commits = match self.db.list_document_commits(doc_id).await {
            Ok(c) => c,
            Err(_) => return false,
        };

        // Build a map from commit_id -> parent_commit for fast lookup
        let parent_map: std::collections::HashMap<String, Option<String>> = commits
            .iter()
            .filter_map(|c| {
                c.id_string()
                    .map(|id| (id, c.parent_commit.clone()))
            })
            .collect();

        // Walk from descendant backwards
        let mut current = Some(descendant.to_string());
        while let Some(ref commit_id) = current {
            if commit_id == potential_ancestor {
                return true;
            }
            current = parent_map
                .get(commit_id)
                .and_then(|parent| parent.clone());
        }

        false
    }

    /// Package the current plaintext state of the documents owning the
    /// given head-commit ids, for transport to `peer`.
    ///
    /// Plaintext-on-sync-boundary model: content is read decrypted (the db
    /// handle is the encrypting layer), then the snapshot is AEAD-sealed
    /// under the pair key for that peer (P1.4 / P2P-005). The receiver
    /// re-encrypts under its own local keys. `commit_ids` are the remote
    /// manifest's per-document head commits; each maps back to its document.
    pub async fn get_commits(
        &self,
        commit_ids: &[String],
        peer: &PeerId,
    ) -> P2pResult<Vec<EncryptedCommit>> {
        let key = self.pair_key_for(peer)?;
        let mut result = Vec::with_capacity(commit_ids.len());
        if let Some(docs) = self.documents.clone() {
            // C-WIRE: a round asks for documents by id (a pre-step-4 peer
            // asked by head commit; it is refused documents, C-WIRE 12).
            for id in commit_ids {
                let doc_id = if id.starts_with("document:") {
                    id.clone()
                } else {
                    match self.db.get_commit(id).await {
                        Ok(c) => c.document_id,
                        Err(_) => continue,
                    }
                };
                match self.seal_wire_states(&docs, &doc_id, &key).await {
                    Ok(cs) => result.extend(cs),
                    Err(e) => tracing::warn!("not sending {doc_id}: {e}"),
                }
            }
            return Ok(result);
        }
        for commit_id in commit_ids {
            let commit = self
                .db
                .get_commit(commit_id)
                .await
                .map_err(|e| P2pError::SyncError(format!("failed to get commit {commit_id}: {e}")))?;
            result.push(
                self.seal_document_state(&commit.document_id, Some(commit_id), &key)
                    .await?,
            );
        }
        Ok(result)
    }

    /// Package the current plaintext state of a single document for
    /// transport to `peer`. `since_commit` is accepted for protocol
    /// compatibility but is unused — documents sync as content-LWW
    /// (current state), not as a replayed commit chain (which can't cross
    /// the per-device at-rest key boundary). Per-device commit history
    /// stays local.
    pub async fn get_commits_since(
        &self,
        doc_id: &str,
        _since_commit: Option<&str>,
        peer: &PeerId,
    ) -> P2pResult<Vec<EncryptedCommit>> {
        let key = self.pair_key_for(peer)?;
        if let Some(docs) = self.documents.clone() {
            return self.seal_wire_states(&docs, doc_id, &key).await;
        }
        Ok(vec![self.seal_document_state(doc_id, None, &key).await?])
    }

    /// Read a document's current decrypted state and seal it as an
    /// `EncryptedCommit` under the given pair key.
    async fn seal_document_state(
        &self,
        doc_id: &str,
        head_commit: Option<&str>,
        key: &[u8; 32],
    ) -> P2pResult<EncryptedCommit> {
        let doc = self
            .db
            .get_document(doc_id)
            .await
            .map_err(|e| P2pError::SyncError(format!("get_document {doc_id}: {e}")))?;
        let snapshot = sovereign_db::schema::DocumentSnapshot {
            document_id: doc_id.to_string(),
            title: doc.title,
            content: doc.content,
            thread_id: doc.thread_id,
            // Transport snapshots carry PLAINTEXT state (sealed under the
            // pair key, re-encrypted by the receiver under its own keys) —
            // the at-rest nonce fields (C1) don't apply here.
            content_nonce: None,
            title_nonce: None,
            title_token_hashes: Vec::new(),
            // H-p2p1: the deleted state travels with the snapshot so the
            // receiving device converges on the deletion.
            deleted_at: doc.deleted_at.clone(),
        };
        let mut commit = seal_snapshot(
            head_commit.unwrap_or("").to_string(),
            doc_id.to_string(),
            doc.modified_at.to_rfc3339(),
            snapshot,
            key,
        )?;
        // AUTOCOMMIT-001 / P2P-001: stamp our authoring identity (PeerId) and
        // sign the envelope so the receiver can verify authorship — a paired
        // peer can't forge a document update "from" another device.
        commit.version_device = self.device_id.clone();
        sign_commit(&mut commit, &self.keypair)?;
        Ok(commit)
    }

    /// Apply received document states through the document service (C-WIRE,
    /// step 4 of the C-DOC adoption): the envelopes must unseal under the
    /// pair key shared with `sender`, carry the sender's valid signature and
    /// authorship, and carry a wire state (a peer on an older build is
    /// refused documents, C-WIRE 12). Sync writes no document itself.
    /// Without a document service no document is applied. Returns the number
    /// of documents changed here.
    pub async fn apply_commits(
        &self,
        commits: Vec<EncryptedCommit>,
        sender: &PeerId,
    ) -> P2pResult<u32> {
        let Some(docs) = self.documents.clone() else {
            return Err(P2pError::SyncError(
                "no document service: documents are not applied on this device".into(),
            ));
        };
        self.apply_wire_commits(&docs, commits, sender).await
    }

    // ----- Row-level sync (non-document tables, Phase 3 v0.0.5) -----

    /// Fetch rows from the local DB and package them as `EncryptedRow`s
    /// for transport to `peer`: AEAD-sealed under the pair key (P1.4 /
    /// P2P-005), stamped with this device's Lamport version for the row
    /// (P1.3 — a locally-edited row gets the next counter), and
    /// Ed25519-signed with the device identity key.
    pub async fn get_rows(
        &self,
        table: SyncTable,
        ids: &[String],
        peer: &PeerId,
    ) -> P2pResult<Vec<EncryptedRow>> {
        let key = self.pair_key_for(peer)?;
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            let (mut row, content_hash) = match table {
                SyncTable::Thread => match self.db.get_thread(id).await {
                    Ok(t) => (row_from_thread(&t, &key)?, thread_version_hash(&t)),
                    Err(_) => continue,
                },
                SyncTable::Entity => match self.db.get_entity(id).await {
                    Ok(e) => (row_from_entity(&e, &key)?, hash_entity(&e)),
                    Err(_) => continue,
                },
                SyncTable::PiiRecord => match self.db.get_pii_record(id).await {
                    Ok(r) => (
                        row_from_pii_record(&r, &key)?,
                        hash_pii_record(&r),
                    ),
                    Err(_) => continue,
                },
                SyncTable::ShareRecord => match self.db.get_share_record(id).await {
                    Ok(s) => (
                        row_from_share_record(&s, &key)?,
                        hash_share_record(&s),
                    ),
                    Err(_) => continue,
                },
                SyncTable::Contact => match self.db.get_contact(id).await {
                    Ok(c) => (row_from_contact(&c, &key)?, hash_contact(&c)),
                    Err(_) => continue,
                },
                SyncTable::Message => match self.db.get_message(id).await {
                    Ok(m) => (row_from_message(&m, &key)?, hash_message(&m)),
                    Err(_) => continue,
                },
                SyncTable::Conversation => match self.db.get_conversation(id).await {
                    Ok(v) => (row_from_conversation(&v, &key)?, hash_conversation(&v)),
                    Err(_) => continue,
                },
                SyncTable::Milestone => match self.db.get_milestone(id).await {
                    Ok(ms) => (row_from_milestone(&ms, &key)?, hash_milestone(&ms)),
                    Err(_) => continue,
                },
                SyncTable::Relationship => match self.db.get_relationship(id).await {
                    Ok(r) => (row_from_relationship(&r, &key)?, hash_relationship(&r)),
                    Err(_) => continue,
                },
                SyncTable::SuggestedLink => match self.db.get_suggested_link(id).await {
                    Ok(l) => (row_from_suggested_link(&l, &key)?, hash_suggested_link(&l)),
                    Err(_) => continue,
                },
                SyncTable::MailAddition => match self.db.get_mail_addition(id).await {
                    Ok(a) => (row_from_mail_addition(&a, &key)?, hash_mail_addition(&a)),
                    Err(_) => continue,
                },
            };
            let version = self
                .versions
                .lock()
                .expect("version store lock poisoned")
                .current_version(&row.id, &content_hash, &self.device_id);
            row.version_counter = version.counter;
            row.version_device = version.device_id;
            sign_row(&mut row, table, &self.keypair)?;
            out.push(row);
        }
        // Persist any freshly minted counters BEFORE the rows leave this
        // device — a stamp that's on the wire must never be re-mintable
        // for different content after a restart.
        self.versions
            .lock()
            .expect("version store lock poisoned")
            .save()?;
        Ok(out)
    }

    /// Apply rows received from a peer.
    ///
    /// Every row must unseal under the pair key shared with `sender`
    /// (P1.4 / P2P-005) and carry a valid Ed25519 signature by `sender`'s
    /// identity key (P1.3 / P2P-003) — unsigned or mis-signed rows are
    /// skipped, never applied. Conflict resolution orders by the signed
    /// `(version_counter, version_device)` stamp, not by `modified_at`;
    /// the 24h future-skew bound on timestamps stays as belt-and-
    /// suspenders.
    pub async fn apply_rows(
        &self,
        table: SyncTable,
        rows: Vec<EncryptedRow>,
        sender: &PeerId,
    ) -> P2pResult<RowApplyReport> {
        let key = self.pair_key_for(sender)?;
        let sender_key = match public_key_from_peer_id(sender) {
            Some(k) => k,
            None => {
                return Err(P2pError::SyncError(format!(
                    "cannot extract a public key from sender peer id {sender}; rejecting rows"
                )));
            }
        };
        let sender_id = sender.to_string();
        let mut written = 0u32;
        let mut skipped = 0u32;
        let mut review_flagged = 0u32;
        let mut reviews_changed: Vec<String> = Vec::new();
        for row in rows {
            if !verify_row(&row, table, &sender_key) {
                tracing::warn!(
                    "rejecting row {} from {}: missing or invalid envelope signature (P2P-003)",
                    row.id,
                    sender
                );
                skipped += 1;
                continue;
            }
            // P2P-001: the signature only proves the SENDER signed this envelope
            // — it does NOT stop the sender from claiming authorship by a
            // different (ghost) device with an inflated counter, which would win
            // the (counter, device) LWW race and overwrite any row on every
            // paired device. Bind authorship to the verified sender: the row's
            // version_device MUST equal the sender's peer id (our version
            // identity IS the PeerId). This holds for the pairwise sync we do
            // today; multi-hop relay would instead require the ORIGINAL author's
            // signature over the row, verified against their pinned key.
            if row.version_device != sender_id {
                tracing::warn!(
                    "rejecting row {} from {}: version_device '{}' != verified sender (P2P-001 authorship forgery)",
                    row.id,
                    sender,
                    row.version_device
                );
                skipped += 1;
                continue;
            }
            // Ch. 05 (v2.0.218): the counter's bound, for a row new here as for one held, in every
            // table: a row numbered past it is refused before anything of it is applied, so it
            // never moves this device's clock; she is told once per device.
            if self.counter_past_bound(row.version_counter) {
                tracing::warn!(
                    "rejecting row {} from {}: version_counter {} past the bound (forged-counter attempt)",
                    row.id,
                    sender,
                    row.version_counter
                );
                skipped += 1;
                self.tell_refused(&sender_id);
                continue;
            }
            // p2p-no-per-doc-authz: rows have no commit history, so before a
            // peer overwrite REPLACES an existing row we capture its prior
            // serialized state. We only stash it (sealed) if the apply actually
            // overwrote (Ok(true) AND the row pre-existed) — a fresh create has
            // nothing to recover, and a lost LWW race never touched the row.
            let prior = self.capture_prior_row(table, &row.id).await;
            // C-SWEEP SW5: a review state this row changes here is told to the device's hook.
            let state_before = match table {
                SyncTable::PiiRecord => Some(self.db.get_pii_record(&row.id).await.ok().map(|r| r.review_state)),
                _ => None,
            };
            let row_id = row.id.clone();
            let result = match table {
                SyncTable::Thread => self.apply_thread_row(&row, &key).await,
                SyncTable::Entity => self.apply_entity_row(&row, &key).await,
                SyncTable::PiiRecord => self.apply_pii_record_row(&row, &key).await,
                SyncTable::ShareRecord => self.apply_share_record_row(&row, &key).await,
                SyncTable::Contact => self.apply_contact_row(&row, &key).await,
                SyncTable::Message => self.apply_message_row(&row, &key).await,
                SyncTable::Conversation => self.apply_conversation_row(&row, &key).await,
                SyncTable::Milestone => self.apply_milestone_row(&row, &key).await,
                SyncTable::Relationship => self.apply_relationship_row(&row, &key).await,
                SyncTable::SuggestedLink => self.apply_suggested_link_row(&row, &key).await,
                SyncTable::MailAddition => self.apply_mail_addition_row(&row, &key).await,
            };
            if let (Ok(true), Some(before)) = (&result, &state_before) {
                let after = self.db.get_pii_record(&row_id).await.ok().map(|r| r.review_state);
                if after != *before {
                    reviews_changed.push(row_id.clone());
                }
            }
            match result {
                Ok(true) => {
                    written += 1;
                    if let Some(prior_json) = prior {
                        self.stash_prior_row(&row.id, table, &prior_json, &sender_id).await;
                        review_flagged += 1;
                    }
                }
                Ok(false) => skipped += 1,
                Err(e) => {
                    tracing::warn!(
                        "apply_rows({:?}) row {} failed: {}",
                        table,
                        row.id,
                        e
                    );
                    skipped += 1;
                }
            }
        }
        // Best-effort persistence of merged counters/applied versions. The
        // rows are already in the DB; failing to persist only means some
        // stamps are re-evaluated (idempotently) on the next sync.
        if let Err(e) = self
            .versions
            .lock()
            .expect("version store lock poisoned")
            .save()
        {
            tracing::warn!("version store save after apply_rows failed: {e}");
        }
        if !reviews_changed.is_empty() {
            let hook = self.pii_review_hook.read().ok().and_then(|g| g.clone());
            if let Some(hook) = hook {
                hook.review_arrived(reviews_changed).await;
            }
        }
        Ok(RowApplyReport {
            written,
            skipped,
            review_flagged,
        })
    }

    /// Decide whether a remote row version beats the local one, stamping
    /// the local row lazily if it was edited since its last stamp. Returns
    /// `Some(remote_version)` to apply (the caller records it via
    /// [`Self::record_row_applied`] after the DB write succeeds), `None`
    /// to skip. Never holds the version lock across an await.
    fn resolve_row_version(
        &self,
        row_id: &str,
        remote_counter: u64,
        remote_device: &str,
        remote_hash: String,
        local_hash: &str,
    ) -> Option<RowVersion> {
        let remote = RowVersion {
            counter: remote_counter,
            device_id: remote_device.to_string(),
            content_hash: remote_hash,
        };
        let mut versions = self.versions.lock().expect("version store lock poisoned");
        // p2p-no-per-doc-authz: bound how far a remote counter may jump beyond
        // our Lamport high-water. A paired peer signs its OWN counter, so the
        // signature/authorship gates can't stop a forged-high value (u64::MAX)
        // from winning the LWW race and overwriting any row. An honest device
        // never leaps this far ahead of what we've already synced.
        let high_water = versions.own_counter();
        if remote.counter > high_water.saturating_add(MAX_COUNTER_ADVANCE) {
            tracing::warn!(
                "rejecting row {} from {}: version_counter {} exceeds high-water {} + cap {} (forged-counter overwrite attempt, p2p-no-per-doc-authz)",
                row_id,
                remote.device_id,
                remote.counter,
                high_water,
                MAX_COUNTER_ADVANCE
            );
            return None;
        }
        let local = versions.current_version(row_id, local_hash, &self.device_id);
        if remote.ordering_key() > local.ordering_key() {
            Some(remote)
        } else {
            if remote.ordering_key() < local.ordering_key() {
                tracing::debug!(
                    "row {} from {} loses version race ({} < {}); possible stale or replayed row",
                    row_id,
                    remote.device_id,
                    remote.counter,
                    local.counter
                );
            }
            None
        }
    }

    /// Record that `version` was applied to `row_id` (merges the Lamport
    /// clock). Called after the DB write succeeded.
    fn record_row_applied(&self, row_id: &str, version: RowVersion) {
        self.versions
            .lock()
            .expect("version store lock poisoned")
            .record_applied(row_id, version);
    }

    /// Capture the current local copy of an overwritable row as serialized
    /// JSON, BEFORE a peer overwrite replaces it (p2p-no-per-doc-authz row
    /// shadow-recovery). Returns `None` if the row doesn't exist locally (a
    /// fresh create — nothing to preserve) or for the append-only tables
    /// (ShareRecord / Milestone / Relationship), which the apply path never
    /// overwrites. SuggestedLink IS overwritable (status/resolved_at) — C2.
    async fn capture_prior_row(&self, table: SyncTable, row_id: &str) -> Option<Vec<u8>> {
        match table {
            SyncTable::Thread => self.db.get_thread(row_id).await.ok().and_then(|r| serde_json::to_vec(&r).ok()),
            SyncTable::Entity => self.db.get_entity(row_id).await.ok().and_then(|r| serde_json::to_vec(&r).ok()),
            SyncTable::PiiRecord => self.db.get_pii_record(row_id).await.ok().and_then(|r| serde_json::to_vec(&r).ok()),
            SyncTable::Contact => self.db.get_contact(row_id).await.ok().and_then(|r| serde_json::to_vec(&r).ok()),
            SyncTable::Message => self.db.get_message(row_id).await.ok().and_then(|r| serde_json::to_vec(&r).ok()),
            SyncTable::Conversation => self.db.get_conversation(row_id).await.ok().and_then(|r| serde_json::to_vec(&r).ok()),
            SyncTable::SuggestedLink => self.db.get_suggested_link(row_id).await.ok().and_then(|r| serde_json::to_vec(&r).ok()),
            SyncTable::MailAddition => self.db.get_mail_addition(row_id).await.ok().and_then(|r| serde_json::to_vec(&r).ok()),
            SyncTable::ShareRecord
            | SyncTable::Milestone
            | SyncTable::Relationship => None,
        }
    }

    /// Seal a captured prior row (under the account transport key, so it is
    /// never plaintext at rest) and stash it as a recovery entry. Best-effort:
    /// a failure here must not abort the sync — the row is already updated, and
    /// losing the shadow only forfeits one-click restore, never correctness.
    async fn stash_prior_row(&self, row_id: &str, table: SyncTable, prior_json: &[u8], peer: &str) {
        use base64::Engine;
        // Ch. 05 (v2.0.214): the copy that arrived is a PII record she removed on another device: the
        // line is kept, which device and when, without the value it replaced.
        if table == SyncTable::PiiRecord && self.db.get_pii_record(row_id).await.is_ok_and(|r| r.deleted_at.is_some()) {
            if let Err(e) = self.db.stash_row_recovery(row_id, table.as_str(), "", "", peer).await {
                tracing::warn!("row-recovery stash {row_id} failed: {e}");
            }
            return;
        }
        let (ct, nonce) = match sovereign_crypto::aead::encrypt(prior_json, &self.transport_key) {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!("row-recovery seal {row_id} failed: {e}");
                return;
            }
        };
        let ct_b64 = base64::engine::general_purpose::STANDARD.encode(&ct);
        let nonce_b64 = base64::engine::general_purpose::STANDARD.encode(nonce);
        if let Err(e) = self
            .db
            .stash_row_recovery(row_id, table.as_str(), &ct_b64, &nonce_b64, peer)
            .await
        {
            tracing::warn!("row-recovery stash {row_id} failed: {e}");
        }
    }

    /// A restore from Previous values, with its outcome for the host that asked
    /// (spec ch. 05, *A restore that fails is said*): the restore of
    /// [`Self::restore_row_recovery`], whose failure is said, and changes
    /// nothing. {what} names the row as it is now, before the restore.
    ///
    /// A store's error never reaches the notice: it goes to the log, and the
    /// notice says « the write was refused ». A restore whose value is back but
    /// whose entry could not leave Previous values is restored (the value did
    /// change); the entry stays listed, and the log says why.
    pub async fn restore_previous_value(&self, recovery_id: &str) -> RestoreOutcome {
        // Named before the restore: a failure leaves the row as it is now.
        let what = previous_value_name(self.db.as_ref(), recovery_id).await;
        match self.restore_row(recovery_id).await {
            Ok(()) => RestoreOutcome::Restored,
            Err(RestoreFailure::EntryKept(detail)) => {
                tracing::warn!("restored row recovery {recovery_id}, but its entry stays listed: {detail}");
                RestoreOutcome::Restored
            }
            Err(RestoreFailure::Not(why, detail)) => {
                tracing::warn!("restore of row recovery {recovery_id} failed ({}): {detail}", why.sentence());
                RestoreOutcome::NotRestored { what, why }
            }
        }
    }

    /// Re-apply the preserved prior value of a row recovery, undoing a peer
    /// overwrite (p2p-no-per-doc-authz). Unseals the stashed prior (under the
    /// account transport key — this is the only place that key lives), restores
    /// the record's content fields via the per-table setter, and marks the
    /// recovery reviewed. Restore for the content-bearing sensitive tables
    /// (PII vault, threads, contacts) is wired; other tables return an error
    /// (their prior is still preserved and inspectable for manual recovery).
    /// The hosts go through [`Self::restore_previous_value`], which says the
    /// outcome.
    pub async fn restore_row_recovery(&self, recovery_id: &str) -> P2pResult<()> {
        self.restore_row(recovery_id).await.map_err(|f| P2pError::SyncError(f.detail()))
    }

    /// The restore itself, its failure classed by what the notice says.
    async fn restore_row(&self, recovery_id: &str) -> Result<(), RestoreFailure> {
        use base64::Engine;
        let rec = self
            .db
            .get_row_recovery(recovery_id)
            .await
            .map_err(|e| RestoreFailure::refused(format!("get_row_recovery {recovery_id}: {e}")))?;
        let ct = base64::engine::general_purpose::STANDARD
            .decode(&rec.prior_ciphertext)
            .map_err(|e| RestoreFailure::unreadable(format!("recovery base64 ct: {e}")))?;
        let nonce_v = base64::engine::general_purpose::STANDARD
            .decode(&rec.prior_nonce)
            .map_err(|e| RestoreFailure::unreadable(format!("recovery base64 nonce: {e}")))?;
        if nonce_v.len() != 24 {
            return Err(RestoreFailure::unreadable(format!(
                "recovery nonce wrong length: {}",
                nonce_v.len()
            )));
        }
        let mut nonce = [0u8; 24];
        nonce.copy_from_slice(&nonce_v);
        let prior_json = sovereign_crypto::aead::decrypt(&ct, &nonce, &self.transport_key)
            .map_err(|e| RestoreFailure::unreadable(format!("recovery unseal: {e}")))?;

        match rec.table.as_str() {
            "thread" => {
                let t: Thread = serde_json::from_slice(&prior_json)
                    .map_err(|e| RestoreFailure::unreadable(format!("recovery decode thread: {e}")))?;
                // Through the one thread-write path (THREAD-sync S1): putting
                // a previous name back is a new action here, stamped, so it
                // wins over the overwrite it undoes. Without a document
                // service nothing is written.
                let docs = self.documents.clone().ok_or_else(|| {
                    RestoreFailure::refused("restore thread: no document service on this device".into())
                })?;
                // A thread the peer deleted comes back live, with its name,
                // through the stamped restore (v0.0.12 item 6, A4; review
                // v0.0.11 finding 10: `thread_update` refuses a deleted
                // thread); its documents in the trash stay there.
                let deleted = self
                    .db
                    .get_thread(&rec.row_id)
                    .await
                    .map(|cur| cur.deleted_at.is_some())
                    .map_err(|e| RestoreFailure::refused(format!("restore thread: {e}")))?;
                let restored = if deleted {
                    docs.thread_restore(&rec.row_id, &t.name, &t.description).await
                } else {
                    docs.thread_update(&rec.row_id, Some(&t.name), Some(&t.description)).await
                };
                restored.map_err(|e| RestoreFailure::refused(format!("restore thread: {e}")))?;
            }
            "contact" => {
                let c: Contact = serde_json::from_slice(&prior_json)
                    .map_err(|e| RestoreFailure::unreadable(format!("recovery decode contact: {e}")))?;
                self.db
                    .update_contact(&rec.row_id, Some(&c.name), Some(&c.notes), c.avatar.as_deref())
                    .await
                    .map_err(|e| RestoreFailure::refused(format!("restore contact: {e}")))?;
            }
            "pii_record" => {
                // A restore never writes a value into a record she removed (ch. 05, v2.0.214).
                if self.db.get_pii_record(&rec.row_id).await.is_ok_and(|r| r.deleted_at.is_some()) {
                    return Err(RestoreFailure::refused(format!("restore pii value: {} was removed", rec.row_id)));
                }
                let p: PiiRecord = serde_json::from_slice(&prior_json)
                    .map_err(|e| RestoreFailure::unreadable(format!("recovery decode pii: {e}")))?;
                self.db
                    .update_pii_record_value(&rec.row_id, &p.value_encrypted, &p.value_nonce)
                    .await
                    .map_err(|e| RestoreFailure::refused(format!("restore pii value: {e}")))?;
            }
            "entity" => {
                let en: Entity = serde_json::from_slice(&prior_json)
                    .map_err(|e| RestoreFailure::unreadable(format!("recovery decode entity: {e}")))?;
                self.db
                    .update_entity(
                        &rec.row_id,
                        Some(&en.name),
                        Some(en.kind.clone()),
                        Some(en.domains.clone()),
                        Some(en.contact_ids.clone()),
                        Some(&en.notes),
                        Some(en.is_owned),
                        Some(en.deleted_at.clone()),
                    )
                    .await
                    .map_err(|e| RestoreFailure::refused(format!("restore entity: {e}")))?;
            }
            "message" => {
                let m: Message = serde_json::from_slice(&prior_json)
                    .map_err(|e| RestoreFailure::unreadable(format!("recovery decode message: {e}")))?;
                // The mutable message fields are the body (canonical PII
                // rewrite) and the read status — restore both.
                self.db
                    .update_message_body(&rec.row_id, &m.body, m.body_html.as_deref())
                    .await
                    .map_err(|e| RestoreFailure::refused(format!("restore message body: {e}")))?;
                self.db
                    .update_message_read_status(&rec.row_id, m.read_status.clone())
                    .await
                    .map_err(|e| RestoreFailure::refused(format!("restore message status: {e}")))?;
            }
            "conversation" => {
                let v: Conversation = serde_json::from_slice(&prior_json)
                    .map_err(|e| RestoreFailure::unreadable(format!("recovery decode conversation: {e}")))?;
                // Restore the fields the apply path can overwrite: unread
                // count, last_message_at, thread link.
                self.db
                    .update_conversation_unread(&rec.row_id, v.unread_count)
                    .await
                    .map_err(|e| RestoreFailure::refused(format!("restore conversation unread: {e}")))?;
                if let Some(at) = v.last_message_at {
                    self.db
                        .update_conversation_last_message_at(&rec.row_id, at)
                        .await
                        .map_err(|e| {
                            RestoreFailure::refused(format!("restore conversation last_message_at: {e}"))
                        })?;
                }
                if let Some(tid) = v.linked_thread_id.as_deref() {
                    self.db
                        .link_conversation_to_thread(&rec.row_id, tid)
                        .await
                        .map_err(|e| {
                            RestoreFailure::refused(format!("restore conversation thread link: {e}"))
                        })?;
                }
            }
            "suggested_link" => {
                let l: SuggestedLink = serde_json::from_slice(&prior_json)
                    .map_err(|e| RestoreFailure::unreadable(format!("recovery decode suggested_link: {e}")))?;
                // Status + resolved_at are the only peer-overwritable fields.
                self.db
                    .set_suggested_link_status(&rec.row_id, l.status.clone(), l.resolved_at)
                    .await
                    .map_err(|e| RestoreFailure::refused(format!("restore suggested_link: {e}")))?;
            }
            "mail_addition" => {
                let a: MailAddition = serde_json::from_slice(&prior_json)
                    .map_err(|e| RestoreFailure::unreadable(format!("recovery decode mail_addition: {e}")))?;
                // Putting her earlier addition back is a new act here: its time is now, so it wins
                // over the overwrite it undoes.
                let back = MailAddition { modified_at: chrono::Utc::now(), ..a };
                self.db
                    .put_mail_addition(&rec.row_id, back)
                    .await
                    .map_err(|e| RestoreFailure::refused(format!("restore mail_addition: {e}")))?;
            }
            other => {
                return Err(RestoreFailure::refused(format!(
                    "restore not yet supported for table '{other}'; the prior value is preserved \
                     in recovery {recovery_id} and can be inspected manually"
                )));
            }
        }

        self.db
            .resolve_row_recovery(recovery_id)
            .await
            .map_err(|e| RestoreFailure::EntryKept(format!("resolve_row_recovery: {e}")))?;
        Ok(())
    }

    /// A received thread row (THREAD-sync S1–S6, S8): applied through the
    /// document service's thread path, which orders it by its stamp — or, from
    /// an older build, by its modification time — against the local row, and
    /// refuses one more than 5 minutes ahead of this device's clock. The row
    /// counters do not decide (S2); the applied version is still recorded so
    /// this device's counters keep following what it has seen (an older peer
    /// orders by them). Without a document service nothing is written.
    async fn apply_thread_row(&self, row: &EncryptedRow, key: &[u8; 32]) -> P2pResult<bool> {
        let remote: Thread = decode_row_inner(row, key)?;
        let Some(docs) = self.documents.clone() else {
            tracing::warn!(
                "thread row {} not applied: no document service on this device (threads are written only through it)",
                row.id
            );
            return Ok(false);
        };
        let hash = thread_version_hash(&remote);
        let applied = docs
            .thread_apply_remote(&row.id, remote, &row.version_device)
            .await
            .map_err(|e| P2pError::SyncError(format!("apply thread row: {e}")))?;
        if applied {
            self.record_row_applied(
                &row.id,
                RowVersion { counter: row.version_counter, device_id: row.version_device.clone(), content_hash: hash },
            );
        }
        Ok(applied)
    }

    async fn apply_entity_row(&self, row: &EncryptedRow, key: &[u8; 32]) -> P2pResult<bool> {
        let remote: Entity = decode_row_inner(row, key)?;

        // P2P-003 belt-and-suspenders (see apply_thread_row).
        if remote.modified_at > chrono::Utc::now() + MAX_FUTURE_SKEW {
            tracing::warn!(
                "rejecting entity row {}: modified_at {} is beyond max future skew",
                row.id,
                remote.modified_at
            );
            return Ok(false);
        }

        match self.db.get_entity(&row.id).await {
            Ok(local) => {
                let winner = self.resolve_row_version(
                    &row.id,
                    row.version_counter,
                    &row.version_device,
                    hash_entity(&remote),
                    &hash_entity(&local),
                );
                let Some(version) = winner else {
                    return Ok(false);
                };
                tracing::warn!(
                    "entity row {} overwriting local copy (remote version {}@{} wins)",
                    row.id,
                    version.counter,
                    version.device_id
                );
                self.db
                    .update_entity(
                        &row.id,
                        Some(&remote.name),
                        Some(remote.kind.clone()),
                        Some(remote.domains.clone()),
                        Some(remote.contact_ids.clone()),
                        Some(&remote.notes),
                        Some(remote.is_owned),
                        Some(remote.deleted_at.clone()),
                    )
                    .await
                    .map_err(|e| P2pError::SyncError(format!("update_entity: {e}")))?;
                self.record_row_applied(&row.id, version);
                Ok(true)
            }
            Err(_) => {
                let version = RowVersion {
                    counter: row.version_counter,
                    device_id: row.version_device.clone(),
                    content_hash: hash_entity(&remote),
                };
                let mut remote = remote;
                remote.id = Some(envelope_thing(&row.id)?);
                let inserted = self
                    .db
                    .create_entity_with_id(remote)
                    .await
                    .map_err(|e| P2pError::SyncError(format!("create_entity_with_id: {e}")))?;
                self.record_row_applied(&row.id, version);
                Ok(inserted)
            }
        }
    }

    async fn apply_pii_record_row(&self, row: &EncryptedRow, key: &[u8; 32]) -> P2pResult<bool> {
        let remote: PiiRecord = decode_row_inner(row, key)?;

        // P2P-003 belt-and-suspenders (see apply_thread_row).
        if remote.discovered_at > chrono::Utc::now() + MAX_FUTURE_SKEW {
            tracing::warn!(
                "rejecting pii record {}: discovered_at {} is beyond max future skew",
                row.id,
                remote.discovered_at
            );
            return Ok(false);
        }

        match self.db.get_pii_record(&row.id).await {
            Ok(local) => {
                let winner = self.resolve_row_version(
                    &row.id,
                    row.version_counter,
                    &row.version_device,
                    hash_pii_record(&remote),
                    &hash_pii_record(&local),
                );
                // C-SWEEP SW1, SW5: the review state merges by its own stamp,
                // whichever copy wins the rest.
                let mut reviewed = false;
                if let Some((state, stamp)) = merged_review(&local, &remote) {
                    self.db
                        .update_pii_record_review(&row.id, state, stamp.as_deref())
                        .await
                        .map_err(|e| P2pError::SyncError(format!("update_pii_record_review: {e}")))?;
                    reviewed = true;
                }
                let Some(version) = winner else {
                    return Ok(reviewed);
                };
                // Refresh the encrypted value (the only field we have an
                // update method for). Other field changes ride along in
                // a later pass.
                tracing::warn!(
                    "pii record {} overwriting local copy (remote version {}@{} wins)",
                    row.id,
                    version.counter,
                    version.device_id
                );
                // A removed record takes no value, from either side (ch. 05, ch. 09, v2.0.214).
                if remote.deleted_at.is_none() && local.deleted_at.is_none() {
                    self.db
                        .update_pii_record_value(&row.id, &remote.value_encrypted, &remote.value_nonce)
                        .await
                        .map_err(|e| P2pError::SyncError(format!("update_pii_record_value: {e}")))?;
                }
                // H-p2p1: a redacted (soft-deleted) PII record must not stay
                // live on other devices — the review's headline resurrection
                // case. Forward-only: PiiRecord has no restore method, so an
                // un-delete does not propagate (the redact action is L5 and
                // deliberate; resurrecting PII by sync would be worse). The
                // removal empties the value and every previous value of it.
                if remote.deleted_at.is_some() || local.deleted_at.is_some() {
                    self.db
                        .soft_delete_pii_record(&row.id)
                        .await
                        .map_err(|e| P2pError::SyncError(format!("soft_delete_pii_record: {e}")))?;
                }
                self.record_row_applied(&row.id, version);
                Ok(true)
            }
            Err(_) => {
                let version = RowVersion {
                    counter: row.version_counter,
                    device_id: row.version_device.clone(),
                    content_hash: hash_pii_record(&remote),
                };
                let mut remote = remote;
                remote.id = Some(envelope_thing(&row.id)?);
                // A removed record arrives with no value, whatever sent it (ch. 09, v2.0.214).
                if remote.deleted_at.is_some() {
                    remote.value_encrypted.clear();
                    remote.value_nonce.clear();
                }
                // SW5: a review whose stamp is not taken is not kept on a
                // new record either; the record arrives unreviewed, for her
                // to review on this device.
                if remote.review_stamp.as_deref().is_some_and(|s| !review_stamp_taken(s, chrono::Utc::now())) {
                    remote.review_state = sovereign_db::schema::ReviewState::Unreviewed;
                    remote.review_stamp = None;
                }
                let inserted = self
                    .db
                    .create_pii_record_with_id(remote)
                    .await
                    .map_err(|e| P2pError::SyncError(format!("create_pii_record_with_id: {e}")))?;
                self.record_row_applied(&row.id, version);
                Ok(inserted)
            }
        }
    }

    async fn apply_share_record_row(&self, row: &EncryptedRow, key: &[u8; 32]) -> P2pResult<bool> {
        let mut remote: ShareRecord = decode_row_inner(row, key)?;
        // Append-only: skip if already present, otherwise create under
        // its origin id (P2 — see apply_thread_row).
        if self.db.get_share_record(&row.id).await.is_ok() {
            return Ok(false);
        }
        remote.id = Some(envelope_thing(&row.id)?);
        let inserted = self
            .db
            .create_share_record_with_id(remote)
            .await
            .map_err(|e| P2pError::SyncError(format!("create_share_record_with_id: {e}")))?;
        Ok(inserted)
    }

    // ----- P2 table apply fns -----

    async fn apply_contact_row(&self, row: &EncryptedRow, key: &[u8; 32]) -> P2pResult<bool> {
        let remote: Contact = decode_row_inner(row, key)?;

        if remote.modified_at > chrono::Utc::now() + MAX_FUTURE_SKEW {
            tracing::warn!(
                "rejecting contact row {}: modified_at beyond max future skew",
                row.id
            );
            return Ok(false);
        }

        match self.db.get_contact(&row.id).await {
            Ok(local) => {
                let winner = self.resolve_row_version(
                    &row.id,
                    row.version_counter,
                    &row.version_device,
                    hash_contact(&remote),
                    &hash_contact(&local),
                );
                let Some(version) = winner else {
                    return Ok(false);
                };
                self.db
                    .update_contact(
                        &row.id,
                        Some(&remote.name),
                        Some(&remote.notes),
                        remote.avatar.as_deref(),
                    )
                    .await
                    .map_err(|e| P2pError::SyncError(format!("update_contact: {e}")))?;
                // Addresses as a set (C-WIRE 15): remove what the winner no
                // longer has, then append what the local copy lacks.
                for addr in &local.addresses {
                    let kept = remote
                        .addresses
                        .iter()
                        .any(|a| a.address == addr.address && a.channel == addr.channel);
                    if !kept {
                        self.db
                            .remove_contact_address(&row.id, addr.channel.clone(), &addr.address)
                            .await
                            .map_err(|e| {
                                P2pError::SyncError(format!("remove_contact_address: {e}"))
                            })?;
                    }
                }
                for addr in &remote.addresses {
                    let have = local
                        .addresses
                        .iter()
                        .any(|a| a.address == addr.address && a.channel == addr.channel);
                    if !have {
                        self.db
                            .add_contact_address(&row.id, addr.clone())
                            .await
                            .map_err(|e| {
                                P2pError::SyncError(format!("add_contact_address: {e}"))
                            })?;
                    }
                }
                // Soft-delete propagation.
                if remote.deleted_at.is_some() && local.deleted_at.is_none() {
                    self.db
                        .soft_delete_contact(&row.id)
                        .await
                        .map_err(|e| P2pError::SyncError(format!("soft_delete_contact: {e}")))?;
                }
                self.record_row_applied(&row.id, version);
                Ok(true)
            }
            Err(_) => {
                let version = RowVersion {
                    counter: row.version_counter,
                    device_id: row.version_device.clone(),
                    content_hash: hash_contact(&remote),
                };
                let mut remote = remote;
                remote.id = Some(envelope_thing(&row.id)?);
                let inserted = self
                    .db
                    .create_contact_with_id(remote)
                    .await
                    .map_err(|e| P2pError::SyncError(format!("create_contact_with_id: {e}")))?;
                self.record_row_applied(&row.id, version);
                Ok(inserted)
            }
        }
    }

    async fn apply_message_row(&self, row: &EncryptedRow, key: &[u8; 32]) -> P2pResult<bool> {
        let remote: Message = decode_row_inner(row, key)?;

        if remote.created_at > chrono::Utc::now() + MAX_FUTURE_SKEW {
            tracing::warn!(
                "rejecting message row {}: created_at beyond max future skew",
                row.id
            );
            return Ok(false);
        }

        match self.db.get_message(&row.id).await {
            Ok(local) => {
                let winner = self.resolve_row_version(
                    &row.id,
                    row.version_counter,
                    &row.version_device,
                    hash_message(&remote),
                    &hash_message(&local),
                );
                let Some(version) = winner else {
                    return Ok(false);
                };
                // Messages are near-immutable; the mutable parts are the
                // read status and the canonical body (PII tokenization
                // rewrites it post-ingest).
                if remote.read_status != local.read_status {
                    self.db
                        .update_message_read_status(&row.id, remote.read_status.clone())
                        .await
                        .map_err(|e| {
                            P2pError::SyncError(format!("update_message_read_status: {e}"))
                        })?;
                }
                if remote.body != local.body || remote.body_html != local.body_html {
                    self.db
                        .update_message_body(&row.id, &remote.body, remote.body_html.as_deref())
                        .await
                        .map_err(|e| P2pError::SyncError(format!("update_message_body: {e}")))?;
                }
                self.record_row_applied(&row.id, version);
                Ok(true)
            }
            Err(_) => {
                let version = RowVersion {
                    counter: row.version_counter,
                    device_id: row.version_device.clone(),
                    content_hash: hash_message(&remote),
                };
                let mut remote = remote;
                remote.id = Some(envelope_thing(&row.id)?);
                let inserted = self
                    .db
                    .create_message_with_id(remote)
                    .await
                    .map_err(|e| P2pError::SyncError(format!("create_message_with_id: {e}")))?;
                self.record_row_applied(&row.id, version);
                Ok(inserted)
            }
        }
    }

    async fn apply_conversation_row(&self, row: &EncryptedRow, key: &[u8; 32]) -> P2pResult<bool> {
        let remote: Conversation = decode_row_inner(row, key)?;

        if remote.created_at > chrono::Utc::now() + MAX_FUTURE_SKEW {
            tracing::warn!(
                "rejecting conversation row {}: created_at beyond max future skew",
                row.id
            );
            return Ok(false);
        }

        match self.db.get_conversation(&row.id).await {
            Ok(local) => {
                let winner = self.resolve_row_version(
                    &row.id,
                    row.version_counter,
                    &row.version_device,
                    hash_conversation(&remote),
                    &hash_conversation(&local),
                );
                let Some(version) = winner else {
                    return Ok(false);
                };
                // Mutable fields with dedicated setters: title (C-WIRE 15),
                // unread count, last_message_at, thread link.
                if remote.title != local.title {
                    self.db
                        .update_conversation_title(&row.id, &remote.title)
                        .await
                        .map_err(|e| P2pError::SyncError(format!("update_conversation_title: {e}")))?;
                }
                if remote.unread_count != local.unread_count {
                    self.db
                        .update_conversation_unread(&row.id, remote.unread_count)
                        .await
                        .map_err(|e| {
                            P2pError::SyncError(format!("update_conversation_unread: {e}"))
                        })?;
                }
                if let Some(at) = remote.last_message_at {
                    if local.last_message_at.map_or(true, |l| at > l) {
                        self.db
                            .update_conversation_last_message_at(&row.id, at)
                            .await
                            .map_err(|e| {
                                P2pError::SyncError(format!(
                                    "update_conversation_last_message_at: {e}"
                                ))
                            })?;
                    }
                }
                if let Some(ref tid) = remote.linked_thread_id {
                    if local.linked_thread_id.as_deref() != Some(tid.as_str()) {
                        self.db
                            .link_conversation_to_thread(&row.id, tid)
                            .await
                            .map_err(|e| {
                                P2pError::SyncError(format!("link_conversation_to_thread: {e}"))
                            })?;
                    }
                }
                self.record_row_applied(&row.id, version);
                Ok(true)
            }
            Err(_) => {
                let version = RowVersion {
                    counter: row.version_counter,
                    device_id: row.version_device.clone(),
                    content_hash: hash_conversation(&remote),
                };
                let mut remote = remote;
                remote.id = Some(envelope_thing(&row.id)?);
                let inserted = self
                    .db
                    .create_conversation_with_id(remote)
                    .await
                    .map_err(|e| {
                        P2pError::SyncError(format!("create_conversation_with_id: {e}"))
                    })?;
                self.record_row_applied(&row.id, version);
                Ok(inserted)
            }
        }
    }

    async fn apply_milestone_row(&self, row: &EncryptedRow, key: &[u8; 32]) -> P2pResult<bool> {
        let mut remote: Milestone = decode_row_inner(row, key)?;

        if remote.timestamp > chrono::Utc::now() + MAX_FUTURE_SKEW {
            tracing::warn!(
                "rejecting milestone row {}: timestamp beyond max future skew",
                row.id
            );
            return Ok(false);
        }

        // Append-only (milestones are immutable; deletions are hard
        // deletes and don't propagate yet).
        if self.db.get_milestone(&row.id).await.is_ok() {
            return Ok(false);
        }
        remote.id = Some(envelope_thing(&row.id)?);
        let inserted = self
            .db
            .create_milestone_with_id(remote)
            .await
            .map_err(|e| P2pError::SyncError(format!("create_milestone_with_id: {e}")))?;
        Ok(inserted)
    }

    async fn apply_relationship_row(&self, row: &EncryptedRow, key: &[u8; 32]) -> P2pResult<bool> {
        let mut remote: RelatedTo = decode_row_inner(row, key)?;

        if remote.created_at > chrono::Utc::now() + MAX_FUTURE_SKEW {
            tracing::warn!(
                "rejecting relationship row {}: created_at beyond max future skew",
                row.id
            );
            return Ok(false);
        }

        // Append-only edge.
        if self.db.get_relationship(&row.id).await.is_ok() {
            return Ok(false);
        }
        remote.id = Some(envelope_thing(&row.id)?);
        let inserted = self
            .db
            .create_relationship_with_id(remote)
            .await
            .map_err(|e| P2pError::SyncError(format!("create_relationship_with_id: {e}")))?;
        Ok(inserted)
    }

    /// A mail addition from a peer (C-COMMS CM15): last writer wins by the row's version, her undoing
    /// included; the row is written whole, as the peer holds it.
    async fn apply_mail_addition_row(&self, row: &EncryptedRow, key: &[u8; 32]) -> P2pResult<bool> {
        let mut remote: MailAddition = decode_row_inner(row, key)?;
        if !row.id.starts_with("mail_addition:") {
            tracing::warn!("rejecting mail addition row {}: not a mail addition's id", row.id);
            return Ok(false);
        }
        if remote.modified_at > chrono::Utc::now() + MAX_FUTURE_SKEW {
            tracing::warn!("rejecting mail addition row {}: modified_at beyond max future skew", row.id);
            return Ok(false);
        }
        // The value travels readable inside the sealed row; it is sealed again here at rest.
        remote.value_nonce = None;
        let version = match self.db.get_mail_addition(&row.id).await {
            Ok(local) => {
                let winner = self.resolve_row_version(
                    &row.id,
                    row.version_counter,
                    &row.version_device,
                    hash_mail_addition(&remote),
                    &hash_mail_addition(&local),
                );
                let Some(version) = winner else {
                    return Ok(false);
                };
                version
            }
            Err(_) => RowVersion {
                counter: row.version_counter,
                device_id: row.version_device.clone(),
                content_hash: hash_mail_addition(&remote),
            },
        };
        self.db
            .put_mail_addition(&row.id, remote)
            .await
            .map_err(|e| P2pError::SyncError(format!("put_mail_addition: {e}")))?;
        self.record_row_applied(&row.id, version);
        Ok(true)
    }

    async fn apply_suggested_link_row(&self, row: &EncryptedRow, key: &[u8; 32]) -> P2pResult<bool> {
        let remote: SuggestedLink = decode_row_inner(row, key)?;

        if remote.created_at > chrono::Utc::now() + MAX_FUTURE_SKEW {
            tracing::warn!(
                "rejecting suggested link row {}: created_at beyond max future skew",
                row.id
            );
            return Ok(false);
        }

        match self.db.get_suggested_link(&row.id).await {
            Ok(local) => {
                let winner = self.resolve_row_version(
                    &row.id,
                    row.version_counter,
                    &row.version_device,
                    hash_suggested_link(&remote),
                    &hash_suggested_link(&local),
                );
                let Some(version) = winner else {
                    return Ok(false);
                };
                // The only mutable bits are status + resolved_at. Raw
                // setter — the accepted-link promotion to a related_to
                // edge synced separately as its own row.
                self.db
                    .set_suggested_link_status(
                        &row.id,
                        remote.status.clone(),
                        remote.resolved_at,
                    )
                    .await
                    .map_err(|e| {
                        P2pError::SyncError(format!("set_suggested_link_status: {e}"))
                    })?;
                self.record_row_applied(&row.id, version);
                Ok(true)
            }
            Err(_) => {
                let version = RowVersion {
                    counter: row.version_counter,
                    device_id: row.version_device.clone(),
                    content_hash: hash_suggested_link(&remote),
                };
                let mut remote = remote;
                remote.id = Some(envelope_thing(&row.id)?);
                let inserted = self
                    .db
                    .create_suggested_link_with_id(remote)
                    .await
                    .map_err(|e| {
                        P2pError::SyncError(format!("create_suggested_link_with_id: {e}"))
                    })?;
                self.record_row_applied(&row.id, version);
                Ok(inserted)
            }
        }
    }

    /// Get the device ID for this sync service.
    pub fn device_id(&self) -> &str {
        &self.device_id
    }
}

/// Parse the (signed) envelope id into a Thing for an id-preserving
/// create. The envelope id is covered by the row signature, so it is the
/// authoritative identity — the embedded `id` inside the decrypted body
/// is overwritten with it.
fn envelope_thing(raw_id: &str) -> P2pResult<sovereign_db::schema::Thing> {
    sovereign_db::schema::raw_to_thing(raw_id)
        .ok_or_else(|| P2pError::SyncError(format!("malformed row id '{raw_id}'")))
}

// --- Row encode/decode helpers (Phase 3 plaintext-marker shape) ---

fn row_from_thread(t: &Thread, key: &[u8; 32]) -> P2pResult<EncryptedRow> {
    encode_row(t.id_string().unwrap_or_default(), t, t.modified_at.to_rfc3339(), t.deleted_at.clone(), key)
}

fn row_from_entity(e: &Entity, key: &[u8; 32]) -> P2pResult<EncryptedRow> {
    encode_row(e.id_string().unwrap_or_default(), e, e.modified_at.to_rfc3339(), e.deleted_at.clone(), key)
}

fn row_from_pii_record(r: &PiiRecord, key: &[u8; 32]) -> P2pResult<EncryptedRow> {
    encode_row(r.id_string().unwrap_or_default(), r, r.discovered_at.to_rfc3339(), r.deleted_at.clone(), key)
}

fn row_from_share_record(s: &ShareRecord, key: &[u8; 32]) -> P2pResult<EncryptedRow> {
    encode_row(s.id_string().unwrap_or_default(), s, s.shared_at.to_rfc3339(), None, key)
}

fn row_from_contact(c: &Contact, key: &[u8; 32]) -> P2pResult<EncryptedRow> {
    encode_row(c.id_string().unwrap_or_default(), c, c.modified_at.to_rfc3339(), c.deleted_at.clone(), key)
}

fn row_from_message(m: &Message, key: &[u8; 32]) -> P2pResult<EncryptedRow> {
    encode_row(m.id_string().unwrap_or_default(), m, m.created_at.to_rfc3339(), m.deleted_at.clone(), key)
}

fn row_from_conversation(v: &Conversation, key: &[u8; 32]) -> P2pResult<EncryptedRow> {
    let lww = v.last_message_at.unwrap_or(v.created_at).to_rfc3339();
    encode_row(v.id_string().unwrap_or_default(), v, lww, v.deleted_at.clone(), key)
}

fn row_from_milestone(ms: &Milestone, key: &[u8; 32]) -> P2pResult<EncryptedRow> {
    encode_row(ms.id_string().unwrap_or_default(), ms, ms.timestamp.to_rfc3339(), None, key)
}

fn row_from_relationship(r: &RelatedTo, key: &[u8; 32]) -> P2pResult<EncryptedRow> {
    encode_row(r.id_string().unwrap_or_default(), r, r.created_at.to_rfc3339(), None, key)
}

fn row_from_mail_addition(a: &MailAddition, key: &[u8; 32]) -> P2pResult<EncryptedRow> {
    encode_row(a.id_string().unwrap_or_default(), a, a.modified_at.to_rfc3339(), a.deleted_at.clone(), key)
}

fn row_from_suggested_link(l: &SuggestedLink, key: &[u8; 32]) -> P2pResult<EncryptedRow> {
    let lww = l.resolved_at.unwrap_or(l.created_at).to_rfc3339();
    encode_row(l.id_string().unwrap_or_default(), l, lww, None, key)
}

/// AEAD-seal a row's JSON under the transport key (P2P-002). The body is
/// XChaCha20-Poly1305 ciphertext + a real random nonce; only `id`,
/// `modified_at`, and the soft-delete marker stay in the clear (the
/// receiver needs them for LWW without decrypting).
fn encode_row<T: serde::Serialize>(
    id: String,
    row: &T,
    modified_at: String,
    deleted_at: Option<String>,
    key: &[u8; 32],
) -> P2pResult<EncryptedRow> {
    use base64::Engine;
    let json = serde_json::to_vec(row)
        .map_err(|e| P2pError::SyncError(format!("row serialize: {e}")))?;
    let (ciphertext, nonce) = sovereign_crypto::aead::encrypt(&json, key)
        .map_err(|e| P2pError::SyncError(format!("row encrypt: {e}")))?;
    Ok(EncryptedRow {
        id,
        ciphertext: base64::engine::general_purpose::STANDARD.encode(&ciphertext),
        nonce: base64::engine::general_purpose::STANDARD.encode(nonce),
        modified_at,
        deleted_at,
        version_counter: 0,
        version_device: String::new(),
        signature: String::new(),
    })
}

// --- Row envelope signing (P1.3 / P2P-003 deep fix) ---

/// Canonical byte encoding of a row envelope for signing. Every field is
/// length-prefixed (no delimiter ambiguity), the table is bound in (a row
/// can't be replayed into another table), and the version stamp is covered
/// (a relay can't inflate someone else's counter).
fn row_sig_bytes(table: SyncTable, row: &EncryptedRow) -> Vec<u8> {
    let mut out = Vec::with_capacity(128 + row.ciphertext.len());
    out.extend_from_slice(b"sovereign-row-sig:v1");
    for field in [
        table.as_str(),
        row.id.as_str(),
        row.ciphertext.as_str(),
        row.nonce.as_str(),
        row.modified_at.as_str(),
        row.deleted_at.as_deref().unwrap_or(""),
        row.version_device.as_str(),
    ] {
        out.extend_from_slice(&(field.len() as u32).to_le_bytes());
        out.extend_from_slice(field.as_bytes());
    }
    // Disambiguate deleted_at: None vs Some("").
    out.push(row.deleted_at.is_some() as u8);
    out.extend_from_slice(&row.version_counter.to_le_bytes());
    out
}

/// Sign a row envelope with the sending device's identity keypair. The
/// version fields must already be set.
fn sign_row(row: &mut EncryptedRow, table: SyncTable, keypair: &Keypair) -> P2pResult<()> {
    use base64::Engine;
    let sig = keypair
        .sign(&row_sig_bytes(table, row))
        .map_err(|e| P2pError::SyncError(format!("row sign: {e}")))?;
    row.signature = base64::engine::general_purpose::STANDARD.encode(sig);
    Ok(())
}

/// Verify a row envelope's signature against the sender's public key.
/// An absent signature fails (pre-P1.3 rows are rejected, like the
/// empty-nonce plaintext shape under P2P-002).
fn verify_row(row: &EncryptedRow, table: SyncTable, sender_key: &PublicKey) -> bool {
    use base64::Engine;
    if row.signature.is_empty() {
        return false;
    }
    let Ok(sig) = base64::engine::general_purpose::STANDARD.decode(&row.signature) else {
        return false;
    };
    sender_key.verify(&row_sig_bytes(table, row), &sig)
}

// --- Document-commit envelope signing (AUTOCOMMIT-001 / P2P-001 doc path) ---

/// Canonical byte encoding of a commit envelope for signing. Binds the
/// document id, the sealed snapshot (ciphertext + nonce), the chain metadata,
/// and the author device — so a peer can't swap content, re-parent, or claim
/// authorship by a different device. (Like rows, this signs over the
/// pair-key ciphertext, so verification is pairwise: author == sender.)
fn commit_sig_bytes(commit: &EncryptedCommit) -> Vec<u8> {
    let mut out = Vec::with_capacity(128 + commit.encrypted_snapshot.len());
    out.extend_from_slice(b"sovereign-commit-sig:v1");
    for field in [
        commit.document_id.as_str(),
        commit.commit_id.as_str(),
        commit.parent_commit.as_deref().unwrap_or(""),
        commit.encrypted_snapshot.as_str(),
        commit.nonce.as_str(),
        commit.message.as_str(),
        commit.timestamp.as_str(),
        commit.version_device.as_str(),
    ] {
        out.extend_from_slice(&(field.len() as u32).to_le_bytes());
        out.extend_from_slice(field.as_bytes());
    }
    // Disambiguate parent_commit None vs Some("").
    out.push(commit.parent_commit.is_some() as u8);
    // C-WIRE 16: the sealed wire state is covered too (appended only when
    // present, so an envelope from an older build still verifies — and is
    // then refused for carrying no wire state).
    if !commit.sealed_wire.is_empty() || !commit.wire_nonce.is_empty() {
        out.extend_from_slice(b"wire:v1");
        for field in [commit.sealed_wire.as_str(), commit.wire_nonce.as_str()] {
            out.extend_from_slice(&(field.len() as u32).to_le_bytes());
            out.extend_from_slice(field.as_bytes());
        }
    }
    out
}

/// Sign a commit envelope with the sending device's identity keypair.
/// `version_device` must already be set.
pub(crate) fn sign_commit(commit: &mut EncryptedCommit, keypair: &Keypair) -> P2pResult<()> {
    use base64::Engine;
    let sig = keypair
        .sign(&commit_sig_bytes(commit))
        .map_err(|e| P2pError::SyncError(format!("commit sign: {e}")))?;
    commit.signature = base64::engine::general_purpose::STANDARD.encode(sig);
    Ok(())
}

/// Verify a commit envelope's signature against the sender's public key.
/// An absent signature fails (pre-signing commits are rejected).
pub(crate) fn verify_commit(commit: &EncryptedCommit, sender_key: &PublicKey) -> bool {
    use base64::Engine;
    if commit.signature.is_empty() {
        return false;
    }
    let Ok(sig) = base64::engine::general_purpose::STANDARD.decode(&commit.signature) else {
        return false;
    };
    sender_key.verify(&commit_sig_bytes(commit), &sig)
}

/// Extract the Ed25519 public key embedded in a libp2p PeerId. Ed25519
/// peer ids use an identity multihash whose digest IS the protobuf-encoded
/// public key; non-inline (sha256) peer ids return None and the sender's
/// rows are rejected.
pub fn public_key_from_peer_id(peer_id: &PeerId) -> Option<PublicKey> {
    let mh: &libp2p::multihash::Multihash<64> = peer_id.as_ref();
    const MULTIHASH_IDENTITY_CODE: u64 = 0;
    if mh.code() != MULTIHASH_IDENTITY_CODE {
        return None;
    }
    PublicKey::try_decode_protobuf(mh.digest()).ok()
}

fn decode_row_inner<T: serde::de::DeserializeOwned>(
    row: &EncryptedRow,
    key: &[u8; 32],
) -> P2pResult<T> {
    use base64::Engine;
    // P2P-002: encryption is mandatory. An empty nonce is the old
    // plaintext-marker shape — reject it rather than trust unsealed data.
    if row.nonce.is_empty() {
        return Err(P2pError::SyncError(
            "rejecting plaintext sync row (empty nonce); transport encryption is mandatory".into(),
        ));
    }
    let ciphertext = base64::engine::general_purpose::STANDARD
        .decode(&row.ciphertext)
        .map_err(|e| P2pError::SyncError(format!("row base64 ct: {e}")))?;
    let nonce_bytes = base64::engine::general_purpose::STANDARD
        .decode(&row.nonce)
        .map_err(|e| P2pError::SyncError(format!("row base64 nonce: {e}")))?;
    if nonce_bytes.len() != 24 {
        return Err(P2pError::SyncError(format!(
            "row nonce wrong length: {}",
            nonce_bytes.len()
        )));
    }
    let mut nonce = [0u8; 24];
    nonce.copy_from_slice(&nonce_bytes);
    let plaintext = sovereign_crypto::aead::decrypt(&ciphertext, &nonce, key)
        .map_err(|e| P2pError::SyncError(format!("row decrypt: {e}")))?;
    serde_json::from_slice(&plaintext)
        .map_err(|e| P2pError::SyncError(format!("row decode: {e}")))
}

/// Outcome of applying one batch of peer rows (returned by
/// [`SyncService::apply_rows`]).
#[derive(Debug, Clone, Copy, Default)]
pub struct RowApplyReport {
    pub written: u32,
    pub skipped: u32,
    /// Rows whose prior local value was kept (a `RowRecovery`) because a
    /// peer overwrote an existing row. Restorable from the list of previous
    /// values; no badge since C-WIRE 13 (the count is only reported).
    pub review_flagged: u32,
}

/// Effective LWW timestamp for a manifest entry: the deletion time when it
/// is the latest state change. A soft-delete doesn't bump `modified_at`, so
/// without this a tombstone always loses the manifest diff to the peer's
/// live copy and the deletion never propagates (H-p2p1). Both values are
/// RFC3339 UTC strings, so lexicographic comparison is chronological.
fn lww_ts(modified: String, deleted_at: &Option<String>) -> String {
    match deleted_at {
        Some(d) if *d > modified => d.clone(),
        _ => modified,
    }
}

/// Compute a SHA-256 hash of document content.
pub fn content_hash(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    format!("{:x}", hasher.finalize())
}

/// SHA-256 of a row's syncable fields. Excludes timestamps used for
/// LWW so two devices that converged on the same value via different
/// histories produce the same hash and short-circuit the diff to
/// "in sync".
///
/// Threads (THREAD-sync S10): a deleted thread compares on its deleted state
/// and its stamp only — name and description left out, so a marker (S6) and
/// a tombstone not yet shrunk with the same deletion stamp are the same row.
/// A live stamped thread adds its stamp, so two devices converge on one
/// stamp, not only on one name. A row without a stamp hashes as before (an
/// older build computes the same hash for it).
/// The hash a thread row's version is keyed by (the row counters, P2P-001):
/// [`hash_thread`], and the merge stamp when the thread has one (C-MERGE
/// MG4). The manifest compares rows by `hash_thread`, which leaves the merge
/// out so that an older peer sees a merged thread as the same row; but a
/// merge or its undo is new content of this device, and needs a version of
/// its own: under the manifest hash alone, an undo of a merge received from
/// another device would be sent under that device's version, and refused as
/// not the sender's.
fn thread_version_hash(t: &Thread) -> String {
    match &t.merge_stamp {
        None => hash_thread(t),
        Some(ms) => {
            let mut h = Sha256::new();
            h.update(hash_thread(t).as_bytes());
            h.update(b"|merge-stamp:");
            h.update(ms.as_bytes());
            format!("{:x}", h.finalize())
        }
    }
}

fn hash_thread(t: &Thread) -> String {
    let mut h = Sha256::new();
    match (&t.deleted_at, &t.stamp) {
        (Some(_), Some(stamp)) => {
            h.update(b"thread-deleted|stamp:");
            h.update(stamp.as_bytes());
        }
        (None, Some(stamp)) => {
            h.update(t.name.as_bytes());
            h.update(t.description.as_bytes());
            h.update(b"|stamp:");
            h.update(stamp.as_bytes());
        }
        (deleted, None) => {
            h.update(t.name.as_bytes());
            h.update(t.description.as_bytes());
            if let Some(d) = deleted {
                h.update(b"|deleted:");
                h.update(d.as_bytes());
            }
        }
    }
    format!("{:x}", h.finalize())
}

fn hash_entity(e: &Entity) -> String {
    let mut h = Sha256::new();
    h.update(e.name.as_bytes());
    // Stable serialization for collections — sort first.
    let mut domains = e.domains.clone();
    domains.sort();
    for d in &domains {
        h.update(b"|d:");
        h.update(d.as_bytes());
    }
    h.update(b"|kind:");
    h.update(format!("{:?}", e.kind).as_bytes());
    h.update(b"|owned:");
    h.update(if e.is_owned { b"1" as &[u8] } else { b"0" });
    if let Some(ref d) = e.deleted_at {
        h.update(b"|deleted:");
        h.update(d.as_bytes());
    }
    format!("{:x}", h.finalize())
}

/// C-SWEEP SW1, SW5 (spec ch. 09): the review state a record holds after a
/// copy of it arrives from another of her devices; `None` when the local one
/// stands. Her review (a `review_stamp`, which ingest never writes) wins over
/// a state ingest wrote, and a later review over an earlier one: so a
/// take-back travels. Between two states ingest wrote, the higher wins
/// (dismissed, then confirmed, then suspected): another device's ingest never
/// lowers a state (« A state is never lowered by another device's ingest »).
pub(crate) fn merged_review(
    local: &PiiRecord,
    remote: &PiiRecord,
) -> Option<(sovereign_db::schema::ReviewState, Option<String>)> {
    use sovereign_db::schema::ReviewState;
    // SW5: a received stamp is read as a time before it can win; one that is
    // not, and the review it carries, are ignored.
    if remote.review_stamp.as_deref().is_some_and(|s| !review_stamp_taken(s, chrono::Utc::now())) {
        return None;
    }
    let rank = |s: &ReviewState| match s {
        ReviewState::Unreviewed => 0,
        ReviewState::Confirmed => 1,
        ReviewState::Dismissed => 2,
    };
    let remote_wins = match (&local.review_stamp, &remote.review_stamp) {
        (_, None) if local.review_stamp.is_some() => false,
        (None, Some(_)) => true,
        (Some(l), Some(r)) => r > l,
        _ => rank(&remote.review_state) > rank(&local.review_state),
    };
    let changes = remote.review_state != local.review_state || remote.review_stamp != local.review_stamp;
    (remote_wins && changes).then(|| (remote.review_state.clone(), remote.review_stamp.clone()))
}

/// C-SWEEP SW5 (spec ch. 09): whether a review stamp received from another
/// device is taken. It must be in the one form a review writes
/// (`review_stamp_now`: RFC 3339, UTC, six digits of fraction, `Z`), checked
/// by reading it as a time and writing it back, since stamps compare as
/// strings. And it must be no later than the bound every synced time has
/// (`MAX_FUTURE_SKEW`, ch. 05).
pub(crate) fn review_stamp_taken(stamp: &str, now: chrono::DateTime<chrono::Utc>) -> bool {
    const FORM: &str = "%Y-%m-%dT%H:%M:%S%.6fZ";
    let Ok(at) = chrono::NaiveDateTime::parse_from_str(stamp, "%Y-%m-%dT%H:%M:%S%.fZ") else {
        return false;
    };
    at.format(FORM).to_string() == stamp && at.and_utc() <= now + MAX_FUTURE_SKEW
}

fn hash_pii_record(r: &PiiRecord) -> String {
    let mut h = Sha256::new();
    h.update(format!("{:?}", r.kind).as_bytes());
    h.update(b"|enc:");
    h.update(r.value_encrypted.as_bytes());
    h.update(b"|nonce:");
    h.update(r.value_nonce.as_bytes());
    h.update(b"|entity:");
    h.update(r.entity_id.as_deref().unwrap_or("").as_bytes());
    h.update(b"|review:");
    h.update(format!("{:?}", r.review_state).as_bytes());
    if let Some(ref s) = r.review_stamp {
        h.update(b"|reviewed:");
        h.update(s.as_bytes());
    }
    if let Some(ref d) = r.deleted_at {
        h.update(b"|deleted:");
        h.update(d.as_bytes());
    }
    format!("{:x}", h.finalize())
}

fn hash_share_record(s: &ShareRecord) -> String {
    let mut h = Sha256::new();
    h.update(s.pii_record_id.as_bytes());
    h.update(b"|to:");
    h.update(s.to_entity_id.as_bytes());
    h.update(b"|chan:");
    h.update(format!("{:?}", s.channel).as_bytes());
    format!("{:x}", h.finalize())
}

// ----- P2 table hashes. Same convention as above: cover the synced
// fields, exclude the table's LWW timestamp. -----

/// A mail addition's content: its value and its deleted state (its time decides nothing here: two
/// devices holding the same addition hold the same content).
fn hash_mail_addition(a: &MailAddition) -> String {
    let mut h = Sha256::new();
    h.update(a.value.as_bytes());
    h.update(b"|deleted:");
    h.update(if a.deleted_at.is_some() { b"1" as &[u8] } else { b"0" });
    format!("{:x}", h.finalize())
}

fn hash_contact(c: &Contact) -> String {
    let mut h = Sha256::new();
    h.update(c.name.as_bytes());
    h.update(b"|notes:");
    h.update(c.notes.as_bytes());
    h.update(b"|avatar:");
    h.update(c.avatar.as_deref().unwrap_or("").as_bytes());
    h.update(b"|entity:");
    h.update(c.entity_id.as_deref().unwrap_or("").as_bytes());
    h.update(b"|owned:");
    h.update(if c.is_owned { b"1" as &[u8] } else { b"0" });
    // Addresses order-insensitively (devices may append in different order).
    let mut addrs: Vec<String> = c
        .addresses
        .iter()
        .map(|a| format!("{}@{}", a.channel, a.address))
        .collect();
    addrs.sort();
    for a in &addrs {
        h.update(b"|a:");
        h.update(a.as_bytes());
    }
    if let Some(ref d) = c.deleted_at {
        h.update(b"|deleted:");
        h.update(d.as_bytes());
    }
    format!("{:x}", h.finalize())
}

fn hash_message(m: &Message) -> String {
    let mut h = Sha256::new();
    h.update(m.conversation_id.as_bytes());
    h.update(b"|chan:");
    h.update(m.channel.to_string().as_bytes());
    h.update(b"|dir:");
    h.update(format!("{:?}", m.direction).as_bytes());
    h.update(b"|from:");
    h.update(m.from_contact_id.as_bytes());
    for to in &m.to_contact_ids {
        h.update(b"|to:");
        h.update(to.as_bytes());
    }
    h.update(b"|subj:");
    h.update(m.subject.as_deref().unwrap_or("").as_bytes());
    h.update(b"|body:");
    h.update(m.body.as_bytes());
    h.update(b"|read:");
    h.update(format!("{:?}", m.read_status).as_bytes());
    h.update(b"|ext:");
    h.update(m.external_id.as_deref().unwrap_or("").as_bytes());
    if let Some(ref d) = m.deleted_at {
        h.update(b"|deleted:");
        h.update(d.as_bytes());
    }
    format!("{:x}", h.finalize())
}

fn hash_conversation(v: &Conversation) -> String {
    let mut h = Sha256::new();
    h.update(v.title.as_bytes());
    h.update(b"|chan:");
    h.update(v.channel.to_string().as_bytes());
    let mut parts = v.participant_contact_ids.clone();
    parts.sort();
    for p in &parts {
        h.update(b"|p:");
        h.update(p.as_bytes());
    }
    h.update(b"|unread:");
    h.update(v.unread_count.to_string().as_bytes());
    h.update(b"|thread:");
    h.update(v.linked_thread_id.as_deref().unwrap_or("").as_bytes());
    if let Some(ref d) = v.deleted_at {
        h.update(b"|deleted:");
        h.update(d.as_bytes());
    }
    format!("{:x}", h.finalize())
}

fn hash_milestone(ms: &Milestone) -> String {
    let mut h = Sha256::new();
    h.update(ms.title.as_bytes());
    h.update(b"|thread:");
    h.update(ms.thread_id.as_bytes());
    h.update(b"|desc:");
    h.update(ms.description.as_bytes());
    format!("{:x}", h.finalize())
}

fn hash_relationship(r: &RelatedTo) -> String {
    let mut h = Sha256::new();
    h.update(r.in_.as_ref().map(sovereign_db::schema::thing_to_raw).unwrap_or_default().as_bytes());
    h.update(b"|out:");
    h.update(r.out.as_ref().map(sovereign_db::schema::thing_to_raw).unwrap_or_default().as_bytes());
    h.update(b"|type:");
    h.update(r.relation_type.to_string().as_bytes());
    h.update(b"|strength:");
    h.update(r.strength.to_bits().to_le_bytes());
    format!("{:x}", h.finalize())
}

fn hash_suggested_link(l: &SuggestedLink) -> String {
    let mut h = Sha256::new();
    h.update(l.in_.as_ref().map(sovereign_db::schema::thing_to_raw).unwrap_or_default().as_bytes());
    h.update(b"|out:");
    h.update(l.out.as_ref().map(sovereign_db::schema::thing_to_raw).unwrap_or_default().as_bytes());
    h.update(b"|type:");
    h.update(l.relation_type.to_string().as_bytes());
    h.update(b"|strength:");
    h.update(l.strength.to_bits().to_le_bytes());
    h.update(b"|rationale:");
    h.update(l.rationale.as_bytes());
    h.update(b"|source:");
    h.update(format!("{:?}", l.source).as_bytes());
    h.update(b"|status:");
    h.update(format!("{:?}", l.status).as_bytes());
    format!("{:x}", h.finalize())
}

/// AEAD-seal a (plaintext) document snapshot under the transport key for
/// the wire. `commit_id`/`document_id`/`timestamp` stay in the clear as
/// metadata; the title + content are sealed (P2P-002).
pub(crate) fn seal_snapshot(
    commit_id: String,
    document_id: String,
    timestamp: String,
    snapshot: sovereign_db::schema::DocumentSnapshot,
    key: &[u8; 32],
) -> P2pResult<EncryptedCommit> {
    use base64::Engine;
    let snapshot_json = serde_json::to_vec(&snapshot)
        .map_err(|e| P2pError::SyncError(format!("snapshot serialize: {e}")))?;
    let (ciphertext, nonce) = sovereign_crypto::aead::encrypt(&snapshot_json, key)
        .map_err(|e| P2pError::SyncError(format!("snapshot encrypt: {e}")))?;
    Ok(EncryptedCommit {
        commit_id,
        document_id,
        parent_commit: None,
        encrypted_snapshot: base64::engine::general_purpose::STANDARD.encode(&ciphertext),
        nonce: base64::engine::general_purpose::STANDARD.encode(nonce),
        message: "sync".to_string(),
        timestamp,
        version_device: String::new(),
        signature: String::new(),
        sealed_wire: String::new(),
        wire_nonce: String::new(),
    })
}

/// Convert a DB Commit to the transport format, AEAD-sealing the snapshot
/// under the transport key (P2P-002). `message`/`timestamp`/parent stay in
/// the clear as commit-chain metadata; the document title + content (the
/// snapshot) are encrypted.
#[cfg(test)]
fn commit_to_transport(commit: &Commit, key: &[u8; 32]) -> P2pResult<EncryptedCommit> {
    use base64::Engine;
    let snapshot_json = serde_json::to_vec(&commit.snapshot)
        .map_err(|e| P2pError::SyncError(format!("snapshot serialize: {e}")))?;
    let (ciphertext, nonce) = sovereign_crypto::aead::encrypt(&snapshot_json, key)
        .map_err(|e| P2pError::SyncError(format!("snapshot encrypt: {e}")))?;
    Ok(EncryptedCommit {
        commit_id: commit.id_string().unwrap_or_default(),
        document_id: commit.document_id.clone(),
        parent_commit: commit.parent_commit.clone(),
        encrypted_snapshot: base64::engine::general_purpose::STANDARD.encode(&ciphertext),
        nonce: base64::engine::general_purpose::STANDARD.encode(nonce),
        message: commit.message.clone(),
        timestamp: commit.timestamp.to_rfc3339(),
        version_device: String::new(),
        signature: String::new(),
        sealed_wire: String::new(),
        wire_nonce: String::new(),
    })
}

/// Decrypt a transport EncryptedCommit back to a DocumentSnapshot.
/// Rejects the old empty-nonce plaintext shape (P2P-002).
pub(crate) fn transport_to_snapshot(
    ec: &EncryptedCommit,
    key: &[u8; 32],
) -> P2pResult<sovereign_db::schema::DocumentSnapshot> {
    use base64::Engine;
    if ec.nonce.is_empty() {
        return Err(P2pError::SyncError(
            "rejecting plaintext commit snapshot (empty nonce); transport encryption is mandatory"
                .into(),
        ));
    }
    let ciphertext = base64::engine::general_purpose::STANDARD
        .decode(&ec.encrypted_snapshot)
        .map_err(|e| P2pError::SyncError(format!("snapshot base64 ct: {e}")))?;
    let nonce_bytes = base64::engine::general_purpose::STANDARD
        .decode(&ec.nonce)
        .map_err(|e| P2pError::SyncError(format!("snapshot base64 nonce: {e}")))?;
    if nonce_bytes.len() != 24 {
        return Err(P2pError::SyncError(format!(
            "snapshot nonce wrong length: {}",
            nonce_bytes.len()
        )));
    }
    let mut nonce = [0u8; 24];
    nonce.copy_from_slice(&nonce_bytes);
    let plaintext = sovereign_crypto::aead::decrypt(&ciphertext, &nonce, key)
        .map_err(|e| P2pError::SyncError(format!("snapshot decrypt: {e}")))?;
    serde_json::from_slice(&plaintext)
        .map_err(|e| P2pError::SyncError(format!("snapshot decode: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sovereign_db::mock::MockGraphDB;
    use sovereign_db::schema::{Document, Thread};

    // At src/sync_service/tests/, where an inline `mod tests` of this file
    // looks for its children on every platform (no `..` in a path).
    mod restore_said_tests;

    /// The pair key shared between test peers (P1.4). Same value the mock
    /// services use as their transport key, so rows/commits hand-sealed
    /// with `[7u8; 32]` in older tests decode under it unchanged.
    const TEST_PAIR_KEY: [u8; 32] = [7u8; 32];

    fn test_keypair(seed: u8) -> Keypair {
        Keypair::ed25519_from_bytes([seed; 32]).expect("32-byte seed")
    }

    /// Register `peer` on `svc` with TEST_PAIR_KEY so the per-pair
    /// seal/unseal paths resolve a key for it (P1.4 fails closed without).
    fn register_peer(svc: &SyncService, peer: &PeerId) {
        let mut m = std::collections::HashMap::new();
        m.insert(peer.to_string(), TEST_PAIR_KEY);
        svc.set_pair_keys(m);
    }

    /// A throwaway peer id for tests that only need SOME paired remote.
    fn remote_peer() -> PeerId {
        test_keypair(0xD9).public().to_peer_id()
    }

    fn mock_sync_service() -> (Arc<MockGraphDB>, SyncService) {
        mock_sync_service_with(0xE1, "device-1")
    }

    fn mock_sync_service_with(seed: u8, _device: &str) -> (Arc<MockGraphDB>, SyncService) {
        let db = Arc::new(MockGraphDB::new());
        // P2P-001: the version/authorship identity must be the verifiable
        // PeerId (apply_rows rejects rows whose version_device != sender peer
        // id), so derive it from the same keypair the service signs with.
        let peer_id = test_keypair(seed).public().to_peer_id().to_string();
        let svc = SyncService::new(
            db.clone(),
            peer_id,
            [7u8; 32],
            test_keypair(seed),
            VersionStore::ephemeral(),
        );
        (db, svc)
    }

    /// Stamp a hand-built row with a version, the way a remote device's
    /// `get_rows` would. Tests that call `apply_*_row` directly bypass the
    /// signature gate (that's `apply_rows`' job) but still need a stamp to
    /// win version resolution.
    fn stamp(mut row: EncryptedRow, counter: u64, device: &str) -> EncryptedRow {
        row.version_counter = counter;
        row.version_device = device.into();
        row
    }

    // ── Threads through the document service (THREAD-sync S1) ──────────
    //
    // Since S1 (decided by Céline 2026-10-18) a thread is written only through
    // the document service's stamped thread-write path, and a received thread
    // row is applied through it (none: nothing written). The thread tests
    // below therefore run over an encrypted in-memory store with a document
    // service, the way a device runs; migrated by the THREAD-sync test author,
    // each keeping the property it checked (or, where S2/S5 replaced the
    // property — "the version counter decides" — checking its replacement,
    // said in the test).

    /// A device: an encrypted in-memory store, its document service and a
    /// sync service over both, identity `seed`.
    struct ThreadDev {
        db: Arc<sovereign_db::encrypted::EncryptedGraphDB>,
        docs: Arc<sovereign_docs::DocumentService>,
        svc: SyncService,
        peer: PeerId,
    }

    async fn service_device(seed: u8, tag: &str) -> ThreadDev {
        use sovereign_db::surreal::{StorageMode, SurrealGraphDB};
        let raw = SurrealGraphDB::new(StorageMode::Memory).await.unwrap();
        raw.connect().await.unwrap();
        raw.init_schema().await.unwrap();
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let stem = format!("sovereign-p2p-unit-{}-{n}-{nanos}-{tag}", std::process::id());
        let kdb = |s: &str| {
            Arc::new(tokio::sync::RwLock::new(sovereign_crypto::key_db::KeyDatabase::new(
                std::env::temp_dir().join(format!("{stem}-{s}.db")),
            )))
        };
        let mk = sovereign_crypto::master_key::MasterKey::generate();
        let db = Arc::new(sovereign_db::encrypted::EncryptedGraphDB::new(
            Arc::new(raw) as Arc<dyn GraphDB>,
            kdb("doc"),
            kdb("msg"),
            kdb("thr"),
            kdb("conv"),
            kdb("con"),
            kdb("shr"),
            Arc::new(sovereign_crypto::kek::Kek::generate()),
            Arc::new(sovereign_crypto::index_key::IndexKey::generate()),
            Arc::new(sovereign_crypto::device_key::DeviceKey::derive(&mk, tag).unwrap()),
        ));
        struct SystemClock;
        impl sovereign_docs::Clock for SystemClock {
            fn now(&self) -> chrono::DateTime<chrono::Utc> {
                chrono::Utc::now()
            }
        }
        struct NoEvents;
        impl sovereign_docs::DocumentEvents for NoEvents {
            fn emit(&self, _e: sovereign_docs::DocumentChanged) {}
        }
        struct NoMedia;
        impl sovereign_docs::MediaFiles for NoMedia {
            fn sha256(&self, _p: &str) -> Option<String> {
                None
            }
            fn copy_into_store(&self, _p: &str, _mark: Option<sovereign_docs::MediaMark>) -> Result<sovereign_docs::StoredMedium, sovereign_docs::MediaError> {
                Err(sovereign_docs::MediaError::Unreadable("no media in this test".into()))
            }
            fn copy_into_store_checked(&self, _: &str, _: &str, _: Option<sovereign_docs::MediaMark>) -> Result<sovereign_docs::StoredMedium, sovereign_docs::MediaError> {
                Err(sovereign_docs::MediaError::Unreadable("no media in this test".into()))
            }
            fn first_bytes(&self, _: &str, _: usize) -> Result<Vec<u8>, sovereign_docs::MediaError> {
                Err(sovereign_docs::MediaError::Unreadable("no media in this test".into()))
            }
            fn store_name_for(&self, _: &str) -> Option<String> {
                None
            }
        }
        struct PassThrough;
        #[async_trait::async_trait]
        impl sovereign_docs::PiiIngest for PassThrough {
            async fn ingest(
                &self,
                r: sovereign_docs::IngestRequest,
            ) -> Result<Vec<sovereign_docs::IngestedItem>, sovereign_docs::PiiError> {
                Ok(r.items.into_iter().map(|i| sovereign_docs::IngestedItem { field: i.field, text: i.text }).collect())
            }
        }
        let peer = test_keypair(seed).public().to_peer_id();
        let docs = Arc::new(sovereign_docs::DocumentService::new(sovereign_docs::ServiceDeps {
            store: db.clone(),
            commit_policy: Arc::new(sovereign_docs::DefaultCommitPolicy::default()),
            pii: Arc::new(PassThrough),
            media: Arc::new(NoMedia),
            clock: Arc::new(SystemClock),
            events: Arc::new(NoEvents),
            device: peer.to_string(),
        }));
        let svc = SyncService::new(
            db.clone() as Arc<dyn GraphDB>,
            peer.to_string(),
            [7u8; 32],
            test_keypair(seed),
            VersionStore::ephemeral(),
        )
        .with_documents(docs.clone());
        ThreadDev { db, docs, svc, peer }
    }

    /// Two devices, paired both ways.
    async fn service_pair(tag: &str) -> (ThreadDev, ThreadDev) {
        let a = service_device(0xA1, &format!("{tag}-a")).await;
        let b = service_device(0xB2, &format!("{tag}-b")).await;
        register_peer(&a.svc, &b.peer);
        register_peer(&b.svc, &a.peer);
        (a, b)
    }

    /// A thread stamp as stored on a thread record (`wall_ms:counter:device`).
    fn thread_stamp_str(wall_ms: i64, counter: u32, device: &str) -> String {
        format!("{wall_ms}:{counter}:{device}")
    }

    /// The stamp of thread `id` on `d`.
    async fn stamp_of(d: &ThreadDev, id: &str) -> sovereign_docs::Stamp {
        d.docs.thread_stamp(id).await.unwrap().expect("stamped")
    }

    /// Thread `id` on `d` as a remote device would send it after renaming it
    /// to `name` with the stamp `(wall_ms, 0, device)`.
    async fn remote_thread(d: &ThreadDev, id: &str, name: &str, wall_ms: i64, device: &str) -> Thread {
        let mut t = d.db.get_thread(id).await.unwrap();
        t.name = name.into();
        t.stamp = Some(thread_stamp_str(wall_ms, 0, device));
        t
    }

    /// Pulls rows of `table` from `from` into `to`; (written, skipped).
    async fn pull(from: &ThreadDev, to: &ThreadDev, table: SyncTable, ids: &[String]) -> (u32, u32) {
        let rows = from.svc.get_rows(table, ids, &to.peer).await.unwrap();
        assert_eq!(rows.len(), ids.len(), "every requested {table:?} row must be served");
        let r = to.svc.apply_rows(table, rows, &from.peer).await.unwrap();
        (r.written, r.skipped)
    }

    #[tokio::test]
    async fn build_manifest_includes_all_docs() {
        let (db, svc) = mock_sync_service();
        let t = db.create_thread(Thread::new("T".into(), "".into())).await.unwrap();
        let tid = t.id_string().unwrap();

        db.create_document(Document::new("Doc A".into(), tid.clone(), true)).await.unwrap();
        db.create_document(Document::new("Doc B".into(), tid.clone(), true)).await.unwrap();

        let manifest = svc.build_manifest().await.unwrap();
        // P2P-001: the manifest identity is the service's verifiable PeerId.
        assert_eq!(manifest.device_id, svc.device_id());
        assert_eq!(manifest.documents.len(), 2);
    }

    /// C-WIRE 11: without a document service, sync applies no document
    /// (it never writes one itself).
    #[tokio::test]
    async fn apply_commits_without_a_document_service_applies_nothing() {
        let (db, svc) = mock_sync_service();
        let peer = remote_peer();
        register_peer(&svc, &peer);
        assert!(svc.apply_commits(vec![], &peer).await.is_err());
        assert!(db.list_documents(None).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn build_manifest_empty_db() {
        let (_db, svc) = mock_sync_service();
        let manifest = svc.build_manifest().await.unwrap();
        assert!(manifest.documents.is_empty());
        assert!(manifest.threads.is_empty());
        assert!(manifest.entities.is_empty());
        assert!(manifest.pii_records.is_empty());
        assert!(manifest.share_records.is_empty());
    }

    #[tokio::test]
    async fn is_ancestor_true_for_parent() {
        let (db, svc) = mock_sync_service();
        let t = db.create_thread(Thread::new("T".into(), "".into())).await.unwrap();
        let tid = t.id_string().unwrap();

        let doc = db.create_document(Document::new("Doc".into(), tid, true)).await.unwrap();
        let doc_id = doc.id_string().unwrap();

        let c1 = db.commit_document(&doc_id, "first").await.unwrap();
        let c1_id = c1.id_string().unwrap();
        let c2 = db.commit_document(&doc_id, "second").await.unwrap();
        let c2_id = c2.id_string().unwrap();

        assert!(svc.is_ancestor(&doc_id, &c1_id, &c2_id).await);
    }

    #[tokio::test]
    async fn is_ancestor_false_for_unrelated() {
        let (db, svc) = mock_sync_service();
        let t = db.create_thread(Thread::new("T".into(), "".into())).await.unwrap();
        let tid = t.id_string().unwrap();

        let doc = db.create_document(Document::new("Doc".into(), tid, true)).await.unwrap();
        let doc_id = doc.id_string().unwrap();

        let c1 = db.commit_document(&doc_id, "first").await.unwrap();
        let c1_id = c1.id_string().unwrap();

        // c1 is not an ancestor of itself in the parent chain (it IS itself, not its ancestor)
        // A commit with no parent should return false for a non-existent ancestor
        assert!(!svc.is_ancestor(&doc_id, "commit:nonexistent", &c1_id).await);
    }

    #[tokio::test]
    async fn get_commits_seals_current_document_state() {
        // Content-LWW model: get_commits returns the document's CURRENT
        // decrypted state sealed for transport, keyed by the head commit id.
        let (db, svc) = mock_sync_service();
        let t = db.create_thread(Thread::new("T".into(), "".into())).await.unwrap();
        let tid = t.id_string().unwrap();

        let doc = db.create_document(Document::new("Doc".into(), tid, true)).await.unwrap();
        let doc_id = doc.id_string().unwrap();
        db.update_document(&doc_id, Some("Doc"), Some("current body")).await.unwrap();

        let c = db.commit_document(&doc_id, "snapshot").await.unwrap();
        let cid = c.id_string().unwrap();

        let peer = remote_peer();
        register_peer(&svc, &peer);
        let result = svc.get_commits(&[cid.clone()], &peer).await.unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].commit_id, cid);
        assert_eq!(result[0].document_id, doc_id);

        // The sealed snapshot decrypts back under the PAIR key (P1.4).
        let snap = transport_to_snapshot(&result[0], &TEST_PAIR_KEY).unwrap();
        assert_eq!(snap.content, "current body");

        // Without a pair key for the peer, nothing can be sealed for it.
        svc.set_pair_keys(std::collections::HashMap::new());
        assert!(
            svc.get_commits(&[cid], &peer).await.is_err(),
            "missing pair key must fail closed (P2P-005)"
        );
    }

    #[tokio::test]
    async fn get_commits_since_returns_current_state() {
        // Documents sync as current state, not a replayed chain — one entry.
        let (db, svc) = mock_sync_service();
        let t = db.create_thread(Thread::new("T".into(), "".into())).await.unwrap();
        let tid = t.id_string().unwrap();

        let doc = db.create_document(Document::new("Doc".into(), tid, true)).await.unwrap();
        let doc_id = doc.id_string().unwrap();

        db.commit_document(&doc_id, "first").await.unwrap();
        db.commit_document(&doc_id, "second").await.unwrap();

        let peer = remote_peer();
        register_peer(&svc, &peer);
        let result = svc.get_commits_since(&doc_id, None, &peer).await.unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].document_id, doc_id);
    }

    #[test]
    fn content_hash_deterministic() {
        let h1 = content_hash(r#"{"body":"hello","images":[]}"#);
        let h2 = content_hash(r#"{"body":"hello","images":[]}"#);
        assert_eq!(h1, h2);
    }

    #[test]
    fn content_hash_differs_for_different_content() {
        let h1 = content_hash("hello");
        let h2 = content_hash("world");
        assert_ne!(h1, h2);
    }

    #[test]
    fn commit_transport_roundtrip() {
        use sovereign_db::schema::DocumentSnapshot;

        let commit = Commit {
            id: None,
            document_id: "document:abc".into(),
            parent_commit: None,
            message: "initial".into(),
            timestamp: chrono::Utc::now(),
            snapshot: DocumentSnapshot {
                document_id: "document:abc".into(),
                title: "Test Doc".into(),
                content: r#"{"body":"hello","images":[]}"#.into(),
                thread_id: "default".into(),
                ..Default::default()
            },
            signature: None,
        };

        let key = [9u8; 32];
        let transport = commit_to_transport(&commit, &key).unwrap();
        assert_eq!(transport.document_id, "document:abc");
        assert_eq!(transport.message, "initial");
        assert!(!transport.nonce.is_empty(), "snapshot is AEAD-sealed (P2P-002)");

        let snapshot = transport_to_snapshot(&transport, &key).unwrap();
        assert_eq!(snapshot.title, "Test Doc");
        assert_eq!(snapshot.content, r#"{"body":"hello","images":[]}"#);

        // Wrong key cannot decrypt; plaintext (empty nonce) is refused.
        assert!(transport_to_snapshot(&transport, &[0u8; 32]).is_err());
        let mut plain = transport.clone();
        plain.nonce = String::new();
        assert!(transport_to_snapshot(&plain, &key).is_err());
    }

    #[test]
    fn row_encrypt_roundtrip_hides_plaintext_and_rejects_unsealed() {
        // P2P-002: a row's body is AEAD-sealed on the wire — the plaintext
        // never appears in the ciphertext, a wrong key can't open it, and an
        // empty-nonce (plaintext-marker) row is refused.
        use base64::Engine;
        let key = [5u8; 32];
        let t = Thread::new("Secret-Name".into(), "desc".into());
        let row = encode_row(
            "thread:1".into(),
            &t,
            "2026-01-01T00:00:00Z".into(),
            None,
            &key,
        )
        .unwrap();
        assert!(!row.nonce.is_empty(), "row must carry a real nonce");
        let ct = base64::engine::general_purpose::STANDARD
            .decode(&row.ciphertext)
            .unwrap();
        assert!(
            !String::from_utf8_lossy(&ct).contains("Secret-Name"),
            "row name must not appear in the ciphertext"
        );

        let back: Thread = decode_row_inner(&row, &key).unwrap();
        assert_eq!(back.name, "Secret-Name");

        assert!(
            decode_row_inner::<Thread>(&row, &[6u8; 32]).is_err(),
            "wrong key must fail to decrypt"
        );

        let mut plain = row.clone();
        plain.nonce = String::new();
        assert!(
            decode_row_inner::<Thread>(&plain, &key).is_err(),
            "plaintext-marker row must be rejected"
        );
    }

    // ── P2P-003: future-skew clock-forge mitigation ──────────────────────

    #[tokio::test]
    async fn apply_thread_row_rejects_far_future_timestamp() {
        // Through the service (S1): without one, every thread row is skipped
        // and this test would pass without checking the bound. The bound is
        // now 5 minutes for threads (S5, S8), so 48 h ahead is refused both as
        // a modification time (a row without a stamp) and as a stamp.
        let d = service_device(0xE1, "far-future").await;
        let tid = d.docs.thread_create("Original", "orig desc").await.unwrap();

        // Forge a remote row whose modified_at is 48h in the future. Even
        // with a winning version counter, the skew bound must reject it.
        let mut forged = d.db.get_thread(&tid).await.unwrap();
        forged.name = "Forged".into();
        forged.stamp = None;
        forged.modified_at = chrono::Utc::now() + chrono::Duration::hours(48);
        let row = stamp(row_from_thread(&forged, &[7u8; 32]).unwrap(), 99, "device-2");
        let applied = d.svc.apply_thread_row(&row, &TEST_PAIR_KEY).await.unwrap();
        assert!(!applied, "far-future row must be rejected (skipped)");

        // The same, as a stamp 48 h ahead (a sane modification time).
        let ahead = (chrono::Utc::now() + chrono::Duration::hours(48)).timestamp_millis();
        let forged = remote_thread(&d, &tid, "Forged", ahead, "device-2").await;
        let row = stamp(row_from_thread(&forged, &[7u8; 32]).unwrap(), 99, "device-2");
        assert!(!d.svc.apply_thread_row(&row, &TEST_PAIR_KEY).await.unwrap(), "far-future stamp must be rejected");

        // Local row must be unchanged.
        let after = d.db.get_thread(&tid).await.unwrap();
        assert_eq!(after.name, "Original");
    }

    #[tokio::test]
    async fn apply_thread_row_accepts_newer_version_within_skew() {
        // S2: the newer version is the higher stamp (here 5 s after the local
        // one, within the bound); it wins.
        let d = service_device(0xE1, "newer-within-skew").await;
        let tid = d.docs.thread_create("Original", "orig desc").await.unwrap();
        let local = stamp_of(&d, &tid).await;

        let mut newer = remote_thread(&d, &tid, "Updated", local.wall_ms + 5_000, "device-2").await;
        newer.modified_at = chrono::Utc::now() + chrono::Duration::seconds(5);
        let row = stamp(row_from_thread(&newer, &[7u8; 32]).unwrap(), 99, "device-2");

        let applied = d.svc.apply_thread_row(&row, &TEST_PAIR_KEY).await.unwrap();
        assert!(applied, "higher-version row should apply");
        let after = d.db.get_thread(&tid).await.unwrap();
        assert_eq!(after.name, "Updated");
    }

    #[tokio::test]
    async fn apply_entity_row_applies_newer_update() {
        use sovereign_db::schema::{Entity, EntityKind};

        let (db, svc) = mock_sync_service();
        let local = db
            .create_entity(Entity::new("Acme".into(), EntityKind::Org))
            .await
            .unwrap();
        let eid = local.id_string().unwrap();

        // Remote update: higher version stamp, new name + domain.
        let mut newer = db.get_entity(&eid).await.unwrap();
        newer.name = "Acme Corp".into();
        newer.domains = vec!["acme.com".into()];
        newer.modified_at = chrono::Utc::now() + chrono::Duration::seconds(5);
        let row = stamp(row_from_entity(&newer, &[7u8; 32]).unwrap(), 99, "device-2");

        let applied = svc.apply_entity_row(&row, &TEST_PAIR_KEY).await.unwrap();
        assert!(applied, "newer entity row should apply (P1.1: update_entity)");
        let after = db.get_entity(&eid).await.unwrap();
        assert_eq!(after.name, "Acme Corp");
        assert_eq!(after.domains, vec!["acme.com".to_string()]);
    }

    #[tokio::test]
    async fn apply_entity_row_rejects_far_future_timestamp() {
        use sovereign_db::schema::{Entity, EntityKind};

        let (db, svc) = mock_sync_service();
        let local = db
            .create_entity(Entity::new("Original".into(), EntityKind::Org))
            .await
            .unwrap();
        let eid = local.id_string().unwrap();

        let mut forged = db.get_entity(&eid).await.unwrap();
        forged.name = "Forged".into();
        forged.modified_at = chrono::Utc::now() + chrono::Duration::hours(48);
        let row = stamp(row_from_entity(&forged, &[7u8; 32]).unwrap(), 99, "device-2");

        let applied = svc.apply_entity_row(&row, &TEST_PAIR_KEY).await.unwrap();
        assert!(!applied, "far-future entity row must be rejected");
        let after = db.get_entity(&eid).await.unwrap();
        assert_eq!(after.name, "Original");
    }

    #[tokio::test]
    async fn apply_pii_record_row_rejects_far_future_timestamp() {
        use sovereign_db::schema::{PiiKind, ReviewState};

        let (db, svc) = mock_sync_service();
        let local = db
            .create_pii_record(PiiRecord {
                id: None,
                kind: PiiKind::Email,
                value_encrypted: "ENC_ORIGINAL".into(),
                value_nonce: "NONCE_ORIGINAL".into(),
                label: None,
                entity_id: None,
                stored_secret: true,
                confidence: 1.0,
                sources: vec![],
                discovered_at: chrono::Utc::now(),
                last_revealed_at: None,
                use_count: 0,
                review_state: ReviewState::Confirmed,
                review_stamp: None,
                deleted_at: None,
            })
            .await
            .unwrap();
        let pid = local.id_string().unwrap();

        // Forge a remote row 48h in the future trying to overwrite the value.
        let mut forged = db.get_pii_record(&pid).await.unwrap();
        forged.value_encrypted = "ENC_FORGED".into();
        forged.discovered_at = chrono::Utc::now() + chrono::Duration::hours(48);
        let row = stamp(row_from_pii_record(&forged, &[7u8; 32]).unwrap(), 99, "device-2");

        let applied = svc.apply_pii_record_row(&row, &TEST_PAIR_KEY).await.unwrap();
        assert!(!applied, "far-future pii row must be rejected (skipped)");

        let after = db.get_pii_record(&pid).await.unwrap();
        assert_eq!(after.value_encrypted, "ENC_ORIGINAL");
    }

    // ── P1.3: signed Lamport version stamps (P2P-003 deep fix) ──────────

    #[tokio::test]
    async fn version_stamp_decides_not_timestamp() {
        // What decides is the signed stamp inside the row, never the
        // wall-clock modification time (forgeable). Before THREAD-sync that
        // stamp was the row counter; under S2 it is the thread's clock stamp,
        // so the remote stamps here are thread stamps (the counters, 50 and
        // 99, decide nothing). The old second half — "a newer timestamp with no
        // stamp loses" — no longer holds by design (S5: a row without a stamp
        // is ordered by its modification time); its replacement is the third
        // half: with no stamp, a counter does not make an older row win.
        let d = service_device(0xE1, "stamp-decides").await;
        let tid = d.docs.thread_create("Original", "").await.unwrap();
        let local = stamp_of(&d, &tid).await;

        // Remote row with an OLDER wall-clock timestamp but a HIGHER stamp
        // must win.
        let mut remote = remote_thread(&d, &tid, "From remote", local.wall_ms + 1_000, "device-2").await;
        remote.modified_at = chrono::Utc::now() - chrono::Duration::hours(3);
        let row = stamp(row_from_thread(&remote, &[7u8; 32]).unwrap(), 50, "device-2");
        assert!(d.svc.apply_thread_row(&row, &TEST_PAIR_KEY).await.unwrap());
        assert_eq!(d.db.get_thread(&tid).await.unwrap().name, "From remote");

        // Remote row with a NEWER timestamp but a LOWER stamp must lose.
        let mut forged = remote_thread(&d, &tid, "Timestamp forger", local.wall_ms + 500, "device-2").await;
        forged.modified_at = chrono::Utc::now() + chrono::Duration::seconds(30);
        let row = stamp(row_from_thread(&forged, &[7u8; 32]).unwrap(), 99, "device-2");
        assert!(!d.svc.apply_thread_row(&row, &TEST_PAIR_KEY).await.unwrap());
        assert_eq!(d.db.get_thread(&tid).await.unwrap().name, "From remote");

        // A row without a stamp, older than the local state, with a high
        // counter: the counter does not decide, it loses.
        let mut unstamped = d.db.get_thread(&tid).await.unwrap();
        unstamped.name = "Counter forger".into();
        unstamped.stamp = None;
        unstamped.modified_at = chrono::Utc::now() - chrono::Duration::hours(1);
        let row = stamp(row_from_thread(&unstamped, &[7u8; 32]).unwrap(), 999, "device-2");
        assert!(!d.svc.apply_thread_row(&row, &TEST_PAIR_KEY).await.unwrap());
        assert_eq!(d.db.get_thread(&tid).await.unwrap().name, "From remote");
    }

    #[tokio::test]
    async fn replayed_and_stale_rows_are_rejected() {
        // Same property with thread stamps (S2): a replay (equal stamp) and a
        // stale earlier write (lower stamp, same device) are skipped.
        let d = service_device(0xE1, "replay-stale").await;
        let tid = d.docs.thread_create("Original", "").await.unwrap();
        let base = stamp_of(&d, &tid).await.wall_ms;

        let v5 = remote_thread(&d, &tid, "Fifth write", base + 5_000, "device-2").await;
        let row_v5 = stamp(row_from_thread(&v5, &[7u8; 32]).unwrap(), 5, "device-2");
        assert!(d.svc.apply_thread_row(&row_v5, &TEST_PAIR_KEY).await.unwrap());

        // Exact replay of the same row: same stamp → not strictly greater
        // → skipped.
        assert!(
            !d.svc.apply_thread_row(&row_v5, &TEST_PAIR_KEY).await.unwrap(),
            "replayed row must be skipped"
        );

        // A stale (rolled-back) earlier write from the same device.
        let v4 = remote_thread(&d, &tid, "Fourth write (rollback attempt)", base + 4_000, "device-2").await;
        let row_v4 = stamp(row_from_thread(&v4, &[7u8; 32]).unwrap(), 4, "device-2");
        assert!(
            !d.svc.apply_thread_row(&row_v4, &TEST_PAIR_KEY).await.unwrap(),
            "stale row must be rejected"
        );
        assert_eq!(d.db.get_thread(&tid).await.unwrap().name, "Fifth write");
    }

    #[tokio::test]
    async fn local_edit_outranks_already_seen_remote_version() {
        // Same property with the thread clock (S1, S2): a received stamp
        // moves this device's clock, so a local edit made after it is stamped
        // above it, and a replay of the received row no longer wins.
        let d = service_device(0xE1, "local-outranks").await;
        let tid = d.docs.thread_create("Original", "").await.unwrap();
        let base = stamp_of(&d, &tid).await.wall_ms;

        // Apply a remote write stamped 10 s ahead (within the bound).
        let remote = remote_thread(&d, &tid, "Remote v10", base + 10_000, "device-2").await;
        let row = stamp(row_from_thread(&remote, &[7u8; 32]).unwrap(), 10, "device-2");
        assert!(d.svc.apply_thread_row(&row, &TEST_PAIR_KEY).await.unwrap());

        // User edits locally (through the one path) — its stamp must come
        // after the remote's, so a replay of the remote row no longer wins.
        d.docs.thread_update(&tid, Some("Local edit after sync"), None).await.unwrap();
        assert!(
            !d.svc.apply_thread_row(&row, &TEST_PAIR_KEY).await.unwrap(),
            "local edit must outrank the previously applied remote version"
        );
        assert_eq!(
            d.db.get_thread(&tid).await.unwrap().name,
            "Local edit after sync"
        );
    }

    #[tokio::test]
    async fn apply_rows_rejects_unsigned_and_wrong_signer() {
        // Through the service on both devices (S1): without one, B would skip
        // every thread row whatever its signature.
        let (a, b) = service_pair("unsigned-wrong-signer").await;
        let (db_b, svc_a, svc_b) = (&b.db, &a.svc, &b.svc);
        let (a_peer, b_peer) = (a.peer, b.peer);

        // Seed A with a thread and let A package it for B (stamps + signs).
        let tid = a.docs.thread_create("Signed", "").await.unwrap();
        let signed_rows = svc_a
            .get_rows(SyncTable::Thread, &[tid.clone()], &b_peer)
            .await
            .unwrap();
        assert_eq!(signed_rows.len(), 1);
        assert!(!signed_rows[0].signature.is_empty());
        assert_eq!(signed_rows[0].version_counter, 1);
        // P2P-001: version_device is now the author's verifiable peer id.
        assert_eq!(signed_rows[0].version_device, a_peer.to_string());

        // 1. Valid: signed by A, presented as coming from A's peer id.
        let RowApplyReport { written, skipped, .. } = svc_b
            .apply_rows(SyncTable::Thread, signed_rows.clone(), &a_peer)
            .await
            .unwrap();
        assert_eq!((written, skipped), (1, 0));
        assert_eq!(db_b.list_threads().await.unwrap().len(), 1);

        // 2. Unsigned: same envelope with the signature stripped (the shape
        // a pre-P1.3 build would send).
        let mut unsigned = signed_rows[0].clone();
        unsigned.signature = String::new();
        let RowApplyReport { written, skipped, .. } = svc_b
            .apply_rows(SyncTable::Thread, vec![unsigned], &a_peer)
            .await
            .unwrap();
        assert_eq!((written, skipped), (0, 1), "unsigned row must be skipped");

        // 3. Wrong signer: signed with a key that is NOT the one embedded
        // in the claimed sender peer id.
        let t2 = Thread::new("Imposter".into(), String::new());
        let mut forged = row_from_thread(&t2, &[7u8; 32]).unwrap();
        forged.id = "thread:imposter".into();
        forged.version_counter = 9;
        forged.version_device = "device-x".into();
        sign_row(&mut forged, SyncTable::Thread, &test_keypair(0xC7)).unwrap();
        let RowApplyReport { written, skipped, .. } = svc_b
            .apply_rows(SyncTable::Thread, vec![forged], &a_peer)
            .await
            .unwrap();
        assert_eq!(
            (written, skipped),
            (0, 1),
            "row signed by a different key than the sender's peer id must be skipped"
        );
    }

    #[tokio::test]
    async fn apply_rows_rejects_forged_version_device() {
        // P2P-001: a row CORRECTLY signed by the sender but claiming authorship
        // by a device id that isn't the sender's verified peer id must be
        // rejected — otherwise a paired peer forges a ghost device + inflated
        // counter and overwrites any row cluster-wide via the LWW race.
        // Through the service (S1), so that without the gate the forged row
        // would apply (its modification time is later than the victim's
        // stamp): the rejection is the gate's.
        let b = service_device(0xB2, "forged-version-device").await;
        let (db_b, svc_b) = (&b.db, &b.svc);
        let a_peer = test_keypair(0xA1).public().to_peer_id();
        register_peer(svc_b, &a_peer);

        // B already holds a thread.
        let tid = b.docs.thread_create("Victim", "").await.unwrap();

        // A honestly signs a row for B's thread id, but forges the version
        // stamp: a ghost device with the maximum counter.
        let mut pwned = Thread::new("PWNED".into(), String::new());
        pwned.modified_at = chrono::Utc::now() + chrono::Duration::seconds(1);
        let mut forged = row_from_thread(&pwned, &TEST_PAIR_KEY).unwrap();
        forged.id = tid.clone();
        forged.version_counter = u64::MAX;
        forged.version_device = "ghost-device-never-existed".into();
        sign_row(&mut forged, SyncTable::Thread, &test_keypair(0xA1)).unwrap();

        let RowApplyReport { written, skipped, .. } = svc_b
            .apply_rows(SyncTable::Thread, vec![forged], &a_peer)
            .await
            .unwrap();
        assert_eq!(
            (written, skipped),
            (0, 1),
            "a forged version_device (not the sender's peer id) must be rejected"
        );
        assert_eq!(
            db_b.get_thread(&tid).await.unwrap().name,
            "Victim",
            "the victim's row must be untouched"
        );
    }

    #[tokio::test]
    async fn apply_rows_caps_forged_high_counter_from_paired_peer() {
        // p2p-no-per-doc-authz: a row CORRECTLY signed by the sender AND claiming
        // authorship by the sender's REAL peer id (so it passes both the
        // signature and the version_device==sender gates) but carrying a
        // forged-high counter must be rejected by the counter-delta cap —
        // otherwise it wins the (counter, device) LWW race and silently
        // overwrites the victim's row. This is the bypass the two earlier
        // defensive tests do NOT cover (they use a ghost device / post-sign
        // tamper, both caught earlier in apply_rows).
        //
        // THREAD-sync: thread rows no longer order by the counter (S2), so
        // the counter cap is checked on a table that still does (entities —
        // the property unchanged); the thread equivalent, a forged far-ahead
        // stamp, is `apply_rows_refuses_a_forged_far_ahead_thread_stamp`.
        let (db_b, svc_b) = mock_sync_service_with(0xB2, "b");
        let a_keypair = test_keypair(0xA1);
        let a_peer = a_keypair.public().to_peer_id();
        register_peer(&svc_b, &a_peer);

        let e = db_b.create_entity(Entity::new("Victim".into(), EntityKind::Org)).await.unwrap();
        let eid = e.id_string().unwrap();

        // A signs a row for B's entity id with its REAL peer id as
        // version_device (passes the authorship gate) and a u64::MAX counter.
        let mut pwned = db_b.get_entity(&eid).await.unwrap();
        pwned.name = "PWNED".into();
        let mut forged = row_from_entity(&pwned, &TEST_PAIR_KEY).unwrap();
        forged.id = eid.clone();
        forged.version_counter = u64::MAX;
        forged.version_device = a_peer.to_string();
        sign_row(&mut forged, SyncTable::Entity, &a_keypair).unwrap();

        let RowApplyReport { written, skipped, .. } = svc_b
            .apply_rows(SyncTable::Entity, vec![forged], &a_peer)
            .await
            .unwrap();
        assert_eq!(
            (written, skipped),
            (0, 1),
            "a forged-high counter from a legitimately-paired peer must be capped"
        );
        assert_eq!(
            db_b.get_entity(&eid).await.unwrap().name,
            "Victim",
            "the victim's row must be untouched"
        );
    }

    #[tokio::test]
    async fn apply_rows_refuses_a_forged_far_ahead_thread_stamp() {
        // The thread equivalent of the counter cap (THREAD-sync S2, S8): a row
        // correctly signed by a paired peer under its real peer id, with a
        // u64::MAX counter, cannot win by a stamp far in the future (refused
        // beyond 5 minutes), nor by its counter with an older stamp.
        let b = service_device(0xB2, "far-ahead-stamp").await;
        let a_keypair = test_keypair(0xA1);
        let a_peer = a_keypair.public().to_peer_id();
        register_peer(&b.svc, &a_peer);
        let tid = b.docs.thread_create("Victim", "").await.unwrap();
        let victim = stamp_of(&b, &tid).await.wall_ms;

        for (wall, why) in [
            ((chrono::Utc::now() + chrono::Duration::days(365)).timestamp_millis(), "a stamp a year ahead"),
            (victim - 1_000, "an older stamp with a u64::MAX counter"),
        ] {
            let pwned = remote_thread(&b, &tid, "PWNED", wall, &a_peer.to_string()).await;
            let mut forged = row_from_thread(&pwned, &TEST_PAIR_KEY).unwrap();
            forged.id = tid.clone();
            forged.version_counter = u64::MAX;
            forged.version_device = a_peer.to_string();
            sign_row(&mut forged, SyncTable::Thread, &a_keypair).unwrap();
            let RowApplyReport { written, skipped, .. } =
                b.svc.apply_rows(SyncTable::Thread, vec![forged], &a_peer).await.unwrap();
            assert_eq!((written, skipped), (0, 1), "{why}: refused");
            assert_eq!(b.db.get_thread(&tid).await.unwrap().name, "Victim", "{why}: the victim's row untouched");
        }
    }

    #[tokio::test]
    async fn peer_overwrite_of_row_stashes_sealed_recovery() {
        // p2p-no-per-doc-authz row shadow-recovery: when a peer overwrites an
        // existing row, the prior value is preserved (sealed, pending review)
        // so it's never silently lost. A fresh create stashes nothing.
        use base64::Engine;
        // Threads written and applied through the service (S1).
        let (a, b) = service_pair("overwrite-stash").await;
        let (db_b, svc_a, svc_b) = (&b.db, &a.svc, &b.svc);
        let (a_peer, b_peer) = (a.peer, b.peer);

        // A creates a thread; B receives it (create — no recovery).
        let tid = a.docs.thread_create("Original", "").await.unwrap();
        let rows = svc_a
            .get_rows(SyncTable::Thread, &[tid.clone()], &b_peer)
            .await
            .unwrap();
        let RowApplyReport { written: w, .. } = svc_b.apply_rows(SyncTable::Thread, rows, &a_peer).await.unwrap();
        assert_eq!(w, 1);
        assert!(
            db_b.list_pending_row_recoveries().await.unwrap().is_empty(),
            "a fresh create must not stash a recovery"
        );

        // A edits the thread; B applies the overwrite → prior preserved.
        a.docs.thread_update(&tid, Some("Updated"), None).await.unwrap();
        let rows2 = svc_a
            .get_rows(SyncTable::Thread, &[tid.clone()], &b_peer)
            .await
            .unwrap();
        let RowApplyReport { written: w2, .. } = svc_b.apply_rows(SyncTable::Thread, rows2, &a_peer).await.unwrap();
        assert_eq!(w2, 1, "overwrite must apply");
        assert_eq!(db_b.get_thread(&tid).await.unwrap().name, "Updated");

        let recs = db_b.list_pending_row_recoveries().await.unwrap();
        assert_eq!(recs.len(), 1, "overwrite must stash exactly one recovery");
        let rec = &recs[0];
        assert_eq!(rec.row_id, tid);
        assert_eq!(rec.table, "thread");
        assert_eq!(rec.peer, a_peer.to_string());
        assert!(rec.review_pending);

        // The sealed prior round-trips to the pre-overwrite value (and is NOT
        // plaintext on disk — it only decrypts under the transport key).
        let ct = base64::engine::general_purpose::STANDARD
            .decode(&rec.prior_ciphertext)
            .unwrap();
        let nonce_v = base64::engine::general_purpose::STANDARD
            .decode(&rec.prior_nonce)
            .unwrap();
        let mut nonce = [0u8; 24];
        nonce.copy_from_slice(&nonce_v);
        let plain = sovereign_crypto::aead::decrypt(&ct, &nonce, &TEST_PAIR_KEY).unwrap();
        let prior: Thread = serde_json::from_slice(&plain).unwrap();
        assert_eq!(prior.name, "Original", "prior value must be recoverable");
    }

    #[tokio::test]
    async fn restore_row_recovery_reverts_to_prior() {
        // The shadow-recovery is actually recoverable: restore re-applies the
        // sealed prior value and resolves the recovery. Threads written and
        // applied through the service (S1); the restore is a stamped write.
        let (a, b) = service_pair("restore-recovery").await;
        let (db_b, svc_a, svc_b) = (&b.db, &a.svc, &b.svc);
        let (a_peer, b_peer) = (a.peer, b.peer);

        let tid = a.docs.thread_create("Original", "orig desc").await.unwrap();
        let rows = svc_a
            .get_rows(SyncTable::Thread, &[tid.clone()], &b_peer)
            .await
            .unwrap();
        svc_b.apply_rows(SyncTable::Thread, rows, &a_peer).await.unwrap();

        // Peer overwrites the thread → recovery stashed.
        a.docs.thread_update(&tid, Some("Hijacked"), Some("bad desc")).await.unwrap();
        let rows2 = svc_a
            .get_rows(SyncTable::Thread, &[tid.clone()], &b_peer)
            .await
            .unwrap();
        svc_b.apply_rows(SyncTable::Thread, rows2, &a_peer).await.unwrap();
        assert_eq!(db_b.get_thread(&tid).await.unwrap().name, "Hijacked");

        let recs = db_b.list_pending_row_recoveries().await.unwrap();
        let rec_id = recs[0].id_string().unwrap();
        svc_b.restore_row_recovery(&rec_id).await.unwrap();

        assert_eq!(
            db_b.get_thread(&tid).await.unwrap().name,
            "Original",
            "restore must revert the row to its prior value"
        );
        assert_eq!(db_b.get_thread(&tid).await.unwrap().description, "orig desc", "the description too");
        assert!(
            db_b.list_pending_row_recoveries().await.unwrap().is_empty(),
            "the recovery must be resolved after restore"
        );
    }

    #[tokio::test]
    async fn tampered_signed_row_fails_verification() {
        // Through the service on B (S1), so the untampered row would apply:
        // the rejection is the signature check's.
        let (a, b) = service_pair("tampered").await;
        let (db_b, svc_a, svc_b) = (&b.db, &a.svc, &b.svc);
        let (a_peer, b_peer) = (a.peer, b.peer);

        let tid = a.docs.thread_create("Genuine", "").await.unwrap();
        let rows = svc_a.get_rows(SyncTable::Thread, &[tid], &b_peer).await.unwrap();

        // Inflate the signed counter — signature must no longer verify.
        let mut tampered = rows[0].clone();
        tampered.version_counter = 999;
        let RowApplyReport { written, skipped, .. } = svc_b
            .apply_rows(SyncTable::Thread, vec![tampered], &a_peer)
            .await
            .unwrap();
        assert_eq!((written, skipped), (0, 1), "tampered stamp must be rejected");
        assert!(db_b.list_threads().await.unwrap().is_empty());
        // The control: the untampered row applies.
        let r = svc_b.apply_rows(SyncTable::Thread, rows, &a_peer).await.unwrap();
        assert_eq!((r.written, r.skipped), (1, 0), "the genuine row applies");
    }

    #[test]
    fn row_sig_binds_table_and_delete_marker() {
        let key = [7u8; 32];
        let t = Thread::new("X".into(), String::new());
        let mut row = row_from_thread(&t, &key).unwrap();
        row.version_counter = 3;
        row.version_device = "device-a".into();
        let kp = test_keypair(0xA1);
        sign_row(&mut row, SyncTable::Thread, &kp).unwrap();
        let pubkey = kp.public();

        assert!(verify_row(&row, SyncTable::Thread, &pubkey));
        // Same envelope replayed against another table must fail.
        assert!(!verify_row(&row, SyncTable::Entity, &pubkey));
        // Flipping the soft-delete marker must fail.
        let mut deleted = row.clone();
        deleted.deleted_at = Some(String::new());
        assert!(!verify_row(&deleted, SyncTable::Thread, &pubkey));
    }

    #[test]
    fn peer_id_pubkey_roundtrip() {
        let kp = test_keypair(0x42);
        let peer = kp.public().to_peer_id();
        let extracted = public_key_from_peer_id(&peer).expect("ed25519 peer ids embed the key");
        assert_eq!(extracted, kp.public());
    }

    // ── P2: all-tables sync ──────────────────────────────────────────────

    use sovereign_db::schema::{
        ChannelType, EntityKind, MessageDirection, RelationType, SuggestionSource,
        SuggestionStatus,
    };

    struct SyncPair {
        db_a: Arc<MockGraphDB>,
        svc_a: SyncService,
        db_b: Arc<MockGraphDB>,
        svc_b: SyncService,
        a_peer: PeerId,
        b_peer: PeerId,
    }

    fn sync_pair() -> SyncPair {
        let (db_a, svc_a) = mock_sync_service_with(0xA1, "device-a");
        let (db_b, svc_b) = mock_sync_service_with(0xB2, "device-b");
        let a_peer = test_keypair(0xA1).public().to_peer_id();
        let b_peer = test_keypair(0xB2).public().to_peer_id();
        register_peer(&svc_a, &b_peer);
        register_peer(&svc_b, &a_peer);
        SyncPair { db_a, svc_a, db_b, svc_b, a_peer, b_peer }
    }

    /// Pull every row of `table` from A into B, returning (written, skipped).
    async fn pull_table(p: &SyncPair, table: SyncTable, ids: &[String]) -> (u32, u32) {
        let rows = p.svc_a.get_rows(table, ids, &p.b_peer).await.unwrap();
        assert_eq!(rows.len(), ids.len(), "every requested {table:?} row must be served");
        let r = p.svc_b.apply_rows(table, rows, &p.a_peer).await.unwrap();
        (r.written, r.skipped)
    }

    /// Per-table id lists from a manifest, in a fixed order.
    fn manifest_row_ids(m: &SyncManifest) -> Vec<(SyncTable, Vec<String>)> {
        vec![
            (SyncTable::Thread, m.threads.iter().map(|e| e.thread_id.clone()).collect()),
            (SyncTable::Entity, m.entities.iter().map(|e| e.entity_id.clone()).collect()),
            (SyncTable::PiiRecord, m.pii_records.iter().map(|e| e.record_id.clone()).collect()),
            (SyncTable::ShareRecord, m.share_records.iter().map(|e| e.record_id.clone()).collect()),
            (SyncTable::Contact, m.contacts.iter().map(|e| e.id.clone()).collect()),
            (SyncTable::Message, m.messages.iter().map(|e| e.id.clone()).collect()),
            (SyncTable::Conversation, m.conversations.iter().map(|e| e.id.clone()).collect()),
            (SyncTable::Milestone, m.milestones.iter().map(|e| e.id.clone()).collect()),
            (SyncTable::Relationship, m.relationships.iter().map(|e| e.id.clone()).collect()),
            (SyncTable::SuggestedLink, m.suggested_links.iter().map(|e| e.id.clone()).collect()),
            (SyncTable::MailAddition, m.mail_additions.iter().map(|e| e.id.clone()).collect()),
        ]
    }

    #[tokio::test]
    async fn full_table_sync_converges_without_duplication() {
        // Over two devices with a document service (THREAD-sync S1: threads
        // are written and applied only through it); the other tables'
        // rows are written to the same encrypted stores as before.
        let (a, b) = service_pair("full-table").await;

        // Seed A with one row of every row-synced table.
        let tid = a.docs.thread_create("T", "d").await.unwrap();
        a.db.create_entity(Entity::new("Acme".into(), EntityKind::Org)).await.unwrap();
        let contact = a.db.create_contact(Contact::new("Alice".into(), true)).await.unwrap();
        let cid = contact.id_string().unwrap();
        let conv = a
            .db
            .create_conversation(Conversation::new("Chat".into(), ChannelType::Email, vec![cid.clone()]))
            .await
            .unwrap();
        let vid = conv.id_string().unwrap();
        a.db
            .create_message(Message::new(
                vid.clone(),
                ChannelType::Email,
                MessageDirection::Inbound,
                cid.clone(),
                vec![],
                "hello".into(),
            ))
            .await
            .unwrap();
        a.db
            .create_milestone(Milestone::new("Shipped".into(), tid.clone(), "v1".into()))
            .await
            .unwrap();
        let d1 = a.db.create_document(Document::new("A".into(), tid.clone(), true)).await.unwrap();
        let d2 = a.db.create_document(Document::new("B".into(), tid.clone(), true)).await.unwrap();
        let d1_id = d1.id_string().unwrap();
        let d2_id = d2.id_string().unwrap();
        a.db
            .create_relationship(&d1_id, &d2_id, RelationType::References, 0.9)
            .await
            .unwrap();
        a.db
            .create_suggested_link(&d1_id, &d2_id, RelationType::Supports, 0.7, "related", SuggestionSource::Consolidation)
            .await
            .unwrap();

        // Round 1: pull every row table A → B.
        let manifest_a = a.svc.build_manifest().await.unwrap();
        assert_eq!(manifest_a.threads.len(), 1);
        assert_eq!(manifest_a.contacts.len(), 1);
        assert_eq!(manifest_a.messages.len(), 1);
        assert_eq!(manifest_a.conversations.len(), 1);
        assert_eq!(manifest_a.milestones.len(), 1);
        assert_eq!(manifest_a.relationships.len(), 1);
        assert_eq!(manifest_a.suggested_links.len(), 1);
        for (table, ids) in manifest_row_ids(&manifest_a) {
            let (written, skipped) = pull(&a, &b, table, &ids).await;
            assert_eq!((written as usize, skipped), (ids.len(), 0), "round 1: {table:?}");
        }

        // Every row landed on B under its ORIGIN id.
        assert!(b.db.get_thread(&tid).await.is_ok());
        assert_eq!(b.db.get_contact(&cid).await.unwrap().name, "Alice");
        assert_eq!(b.db.get_conversation(&vid).await.unwrap().title, "Chat");
        assert_eq!(b.db.list_all_messages().await.unwrap().len(), 1);
        assert_eq!(b.db.list_all_milestones().await.unwrap().len(), 1);
        let rels_b = b.db.list_all_relationships().await.unwrap();
        assert_eq!(rels_b.len(), 1);
        assert_eq!(
            rels_b[0].in_.as_ref().map(sovereign_db::schema::thing_to_raw),
            Some(d1_id.clone()),
            "edge endpoints must survive the device boundary"
        );
        assert_eq!(b.db.list_all_suggested_links().await.unwrap().len(), 1);

        // The manifests now agree: no row table has any diff work. (The
        // pre-P2 minted-id bug made this loop re-fetch rows forever.)
        let manifest_b = b.svc.build_manifest().await.unwrap();
        let manifest_a2 = a.svc.build_manifest().await.unwrap();
        let diffs = crate::sync_engine::compute_all_row_diffs(&manifest_b, &manifest_a2);
        assert!(
            diffs.is_empty(),
            "all row tables must converge after one round, still dirty: {:?}",
            diffs.keys()
        );

        // Round 2: replaying the same rows is a no-op everywhere.
        for (table, ids) in manifest_row_ids(&manifest_a2) {
            let (written, _skipped) = pull(&a, &b, table, &ids).await;
            assert_eq!(written, 0, "round 2 must write nothing for {table:?}");
        }
        assert_eq!(b.db.list_threads().await.unwrap().len(), 1);
        assert_eq!(b.db.list_contacts().await.unwrap().len(), 1);
        assert_eq!(b.db.list_all_messages().await.unwrap().len(), 1);
        assert_eq!(b.db.list_all_milestones().await.unwrap().len(), 1);
        assert_eq!(b.db.list_all_relationships().await.unwrap().len(), 1);
        assert_eq!(b.db.list_all_suggested_links().await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn contact_update_and_soft_delete_propagate() {
        let p = sync_pair();
        let contact = p.db_a.create_contact(Contact::new("Alice".into(), true)).await.unwrap();
        let cid = contact.id_string().unwrap();

        // Initial sync.
        let (w, _) = pull_table(&p, SyncTable::Contact, &[cid.clone()]).await;
        assert_eq!(w, 1);

        // A renames + adds an address; the row re-syncs with a fresh stamp.
        p.db_a.update_contact(&cid, Some("Alice Smith"), None, None).await.unwrap();
        p.db_a
            .add_contact_address(
                &cid,
                sovereign_db::schema::ChannelAddress {
                    channel: ChannelType::Email,
                    address: "alice@example.com".into(),
                    display_name: None,
                    is_primary: true,
                },
            )
            .await
            .unwrap();
        let (w, s) = pull_table(&p, SyncTable::Contact, &[cid.clone()]).await;
        assert_eq!((w, s), (1, 0), "edited contact must re-apply");
        let on_b = p.db_b.get_contact(&cid).await.unwrap();
        assert_eq!(on_b.name, "Alice Smith");
        assert_eq!(on_b.addresses.len(), 1);
        assert_eq!(on_b.addresses[0].address, "alice@example.com");

        // A deleted-contact row soft-deletes B's copy.
        p.db_a.soft_delete_contact(&cid).await.unwrap();
        let row = row_from_contact(&p.db_a.get_contact(&cid).await.unwrap(), &TEST_PAIR_KEY).unwrap();
        // P2P-001: this row goes through apply_rows as sender A, so its
        // version_device must be A's verified peer id.
        let mut row = stamp(row, 99, &p.a_peer.to_string());
        sign_row(&mut row, SyncTable::Contact, &test_keypair(0xA1)).unwrap();
        let RowApplyReport { written: w, .. } = p
            .svc_b
            .apply_rows(SyncTable::Contact, vec![row], &p.a_peer)
            .await
            .unwrap();
        assert_eq!(w, 1);
        assert!(
            p.db_b.get_contact(&cid).await.unwrap().deleted_at.is_some(),
            "soft delete must propagate when the row is applied"
        );
    }

    // ── Deletion convergence (v0.0.9 H-p2p1: no resurrection of deleted data) ──

    #[tokio::test]
    async fn manifest_includes_tombstones() {
        let (db, svc) = mock_sync_service();
        let t = db.create_thread(Thread::new("T".into(), "".into())).await.unwrap();
        let tid = t.id_string().unwrap();
        let doc = db
            .create_document(Document::new("D".into(), tid.clone(), true))
            .await
            .unwrap();
        let did = doc.id_string().unwrap();

        db.soft_delete_document(&did).await.unwrap();
        db.soft_delete_thread(&tid).await.unwrap();

        let m = svc.build_manifest().await.unwrap();
        let de = m
            .documents
            .iter()
            .find(|e| e.doc_id == did)
            .expect("a deleted document must STAY in the manifest (H-p2p1)");
        assert!(de.deleted_at.is_some());
        assert!(
            de.content_hash.ends_with(":tombstone"),
            "deleted state must be part of the document's content identity"
        );
        let te = m
            .threads
            .iter()
            .find(|e| e.thread_id == tid)
            .expect("a deleted thread must stay in the manifest");
        assert!(te.deleted_at.is_some());
        // The LWW timestamp must advance to the deletion time, or the
        // tombstone loses every diff to the peer's live copy.
        let thread_row = db.get_thread(&tid).await.unwrap();
        let expected = std::cmp::max(
            thread_row.modified_at.to_rfc3339(),
            thread_row.deleted_at.clone().unwrap_or_default(),
        );
        assert_eq!(te.modified_at, expected);
    }

    #[tokio::test]
    async fn thread_deletion_converges_via_full_row_loop() {
        // Through the service (S1): the thread is created through the path
        // and deleted the way a host deletes it (`delete_thread_to_trash`).
        let (a, b) = service_pair("thread-deletion").await;
        let tid = a.docs.thread_create("Doomed", "").await.unwrap();

        // Round 1: B receives the live thread.
        let (w, _) = pull(&a, &b, SyncTable::Thread, &[tid.clone()]).await;
        assert_eq!(w, 1);
        assert!(b.db.get_thread(&tid).await.unwrap().deleted_at.is_none());

        // A deletes; round 2 re-pulls the same id (the manifest still lists
        // it — see manifest_includes_tombstones). The tombstone row carries a
        // later stamp (S1) and must win (S2).
        sovereign_docs::delete_thread_to_trash(&a.docs, a.db.as_ref(), &tid).await.unwrap();
        assert!(a.svc.build_manifest().await.unwrap().threads.iter().any(|t| t.thread_id == tid && t.deleted_at.is_some()));
        let (w, s) = pull(&a, &b, SyncTable::Thread, &[tid.clone()]).await;
        assert_eq!((w, s), (1, 0), "the tombstone row must apply");
        assert!(
            b.db.get_thread(&tid).await.unwrap().deleted_at.is_some(),
            "thread deletion must converge instead of B keeping the live copy"
        );
        assert!(
            b.db.list_threads().await.unwrap().iter().all(|x| x.id_string() != Some(tid.clone())),
            "the deleted thread must not list on B"
        );
    }

    #[tokio::test]
    async fn pii_redaction_converges_and_does_not_resurrect() {
        use sovereign_db::schema::{PiiKind, ReviewState};
        let p = sync_pair();
        let rec = p
            .db_a
            .create_pii_record(PiiRecord {
                id: None,
                kind: PiiKind::Email,
                value_encrypted: "ENC_SECRET".into(),
                value_nonce: "NONCE".into(),
                label: Some("work email".into()),
                entity_id: None,
                stored_secret: true,
                confidence: 1.0,
                sources: vec![],
                discovered_at: chrono::Utc::now(),
                last_revealed_at: None,
                use_count: 0,
                review_state: ReviewState::Confirmed,
                review_stamp: None,
                deleted_at: None,
            })
            .await
            .unwrap();
        let pid = rec.id_string().unwrap();

        let (w, _) = pull_table(&p, SyncTable::PiiRecord, &[pid.clone()]).await;
        assert_eq!(w, 1);

        // The user redacts (L5) on A — the review's headline resurrection
        // case: B's live copy must not survive, let alone flow back.
        p.db_a.soft_delete_pii_record(&pid).await.unwrap();
        let (w, s) = pull_table(&p, SyncTable::PiiRecord, &[pid.clone()]).await;
        assert_eq!((w, s), (1, 0), "the redaction tombstone must apply");
        assert!(
            p.db_b.get_pii_record(&pid).await.unwrap().deleted_at.is_some(),
            "redacted PII must be soft-deleted on the peer too"
        );
    }

    #[tokio::test]
    async fn message_read_status_propagates() {
        let p = sync_pair();
        let msg = p
            .db_a
            .create_message(Message::new(
                "conversation:c1".into(),
                ChannelType::Email,
                MessageDirection::Inbound,
                "contact:alice".into(),
                vec![],
                "unread mail".into(),
            ))
            .await
            .unwrap();
        let mid = msg.id_string().unwrap();

        let (w, _) = pull_table(&p, SyncTable::Message, &[mid.clone()]).await;
        assert_eq!(w, 1);
        assert_eq!(
            p.db_b.get_message(&mid).await.unwrap().read_status,
            sovereign_db::schema::ReadStatus::Unread
        );

        // A reads the message; the change re-syncs.
        p.db_a
            .update_message_read_status(&mid, sovereign_db::schema::ReadStatus::Read)
            .await
            .unwrap();
        let (w, s) = pull_table(&p, SyncTable::Message, &[mid.clone()]).await;
        assert_eq!((w, s), (1, 0));
        assert_eq!(
            p.db_b.get_message(&mid).await.unwrap().read_status,
            sovereign_db::schema::ReadStatus::Read
        );
        // Body rode along unchanged.
        assert_eq!(p.db_b.get_message(&mid).await.unwrap().body, "unread mail");
    }

    #[tokio::test]
    async fn suggested_link_status_propagates_without_promotion() {
        let p = sync_pair();
        let link = p
            .db_a
            .create_suggested_link(
                "document:a",
                "document:b",
                RelationType::Supports,
                0.7,
                "related topics",
                SuggestionSource::Consolidation,
            )
            .await
            .unwrap();
        let lid = link.id_string().unwrap();

        let (w, _) = pull_table(&p, SyncTable::SuggestedLink, &[lid.clone()]).await;
        assert_eq!(w, 1);
        assert_eq!(
            p.db_b.get_suggested_link(&lid).await.unwrap().status,
            SuggestionStatus::Pending
        );

        // User accepts on A (resolve_suggestion promotes A's edge locally).
        let bare_key = lid.split(':').nth(1).unwrap().to_string();
        p.db_a
            .resolve_suggestion(&bare_key, SuggestionStatus::Accepted)
            .await
            .unwrap();
        assert_eq!(p.db_a.list_all_relationships().await.unwrap().len(), 1);

        // Status change syncs to B WITHOUT re-promoting an edge there —
        // the promoted edge arrives separately through Relationship rows.
        let (w, s) = pull_table(&p, SyncTable::SuggestedLink, &[lid.clone()]).await;
        assert_eq!((w, s), (1, 0));
        let on_b = p.db_b.get_suggested_link(&lid).await.unwrap();
        assert_eq!(on_b.status, SuggestionStatus::Accepted);
        assert!(on_b.resolved_at.is_some());
        assert!(
            p.db_b.list_all_relationships().await.unwrap().is_empty(),
            "apply must not promote; the edge syncs as its own row"
        );
    }

    #[tokio::test]
    async fn milestones_and_relationships_are_append_only() {
        let p = sync_pair();
        let ms = p
            .db_a
            .create_milestone(Milestone::new("M1".into(), "thread:t".into(), String::new()))
            .await
            .unwrap();
        let mid = ms.id_string().unwrap();
        let rel = p
            .db_a
            .create_relationship("document:a", "document:b", RelationType::References, 0.5)
            .await
            .unwrap();
        let rid = rel.id_string().unwrap();

        let (w, _) = pull_table(&p, SyncTable::Milestone, &[mid.clone()]).await;
        assert_eq!(w, 1);
        let (w, _) = pull_table(&p, SyncTable::Relationship, &[rid.clone()]).await;
        assert_eq!(w, 1);

        // Replays are skipped, not duplicated.
        let (w, s) = pull_table(&p, SyncTable::Milestone, &[mid]).await;
        assert_eq!((w, s), (0, 1));
        let (w, s) = pull_table(&p, SyncTable::Relationship, &[rid]).await;
        assert_eq!((w, s), (0, 1));
        assert_eq!(p.db_b.list_all_milestones().await.unwrap().len(), 1);
        assert_eq!(p.db_b.list_all_relationships().await.unwrap().len(), 1);
    }

    // ── v0.0.12 item 6, A4 (doc/plans/V0012-lot-assistant.md) ──────────
    //
    // "Restoring a thread a peer deleted works. The sync alert's restore
    // brings the thread back live, with its name, through the document
    // service's stamped thread write (as any thread write travels), and its
    // documents in the trash stay there until restored." Cloud review
    // v0.0.11, finding 10: the alert offers the deleted thread's previous
    // value, and the restore calls `thread_update`, which refuses a deleted
    // thread. Written before the code by another author; the implementer
    // does not edit this test.
    //
    // Read (marked): "as any thread write travels" — the restored row, pulled
    // back by the peer that deleted the thread, brings it back there too (a
    // later stamp wins, THREAD-sync S2).
    #[tokio::test]
    async fn a4_restoring_a_thread_a_peer_deleted_brings_it_back_live() {
        let (a, b) = service_pair("a4-restore-deleted").await;
        let tid = a.docs.thread_create("Work", "the work thread").await.unwrap();
        assert_eq!(pull(&a, &b, SyncTable::Thread, &[tid.clone()]).await, (1, 0));

        // On B, two documents of the thread, in the trash (as the peer's
        // deletion sends them there).
        let mut trashed = vec![];
        for title in ["Plan", "Memo"] {
            let new = sovereign_docs::NewDocument {
                title: title.into(),
                thread_id: tid.clone(),
                content: sovereign_docs::NewContent::Text(format!("{title} text")),
                trust: sovereign_docs::Trust::Owned,
                provenance: sovereign_docs::Provenance::Written,
                origin: sovereign_docs::Origin::Editor { session: sovereign_docs::EditSession(7) },
                created_at: None,
                modified_at: None,
            };
            let id = b.docs.create(new).await.unwrap().id;
            b.docs.trash(&id).await.unwrap();
            let at = b.docs.read(&id).await.unwrap().trashed_at;
            assert!(at.is_some());
            trashed.push((id, at));
        }

        // A deletes the thread; B receives the deletion and keeps the prior
        // value for the alert.
        sovereign_docs::delete_thread_to_trash(&a.docs, a.db.as_ref(), &tid).await.unwrap();
        assert_eq!(pull(&a, &b, SyncTable::Thread, &[tid.clone()]).await, (1, 0));
        assert!(b.db.get_thread(&tid).await.unwrap().deleted_at.is_some(), "the deletion applied on B");
        let deleted_stamp = stamp_of(&b, &tid).await;
        let rec = b
            .db
            .list_pending_row_recoveries()
            .await
            .unwrap()
            .into_iter()
            .find(|r| r.row_id == tid && r.table == "thread")
            .expect("the alert offers the deleted thread's previous value");

        // The alert's restore.
        b.svc.restore_row_recovery(&rec.id_string().unwrap()).await.expect("restoring a peer-deleted thread works");

        let t = b.db.get_thread(&tid).await.unwrap();
        assert!(t.deleted_at.is_none(), "the thread is live again");
        assert_eq!(t.name, "Work", "with its name");
        assert_eq!(t.description, "the work thread", "and its description");
        let restored_stamp = stamp_of(&b, &tid).await;
        assert!(
            (restored_stamp.wall_ms, restored_stamp.counter) > (deleted_stamp.wall_ms, deleted_stamp.counter),
            "the restore is a new stamped write, after the deletion it undoes"
        );
        for (id, at) in &trashed {
            assert_eq!(b.docs.read(id).await.unwrap().trashed_at, *at, "its documents stay in the trash until restored");
        }
        assert!(
            !b.db.list_pending_row_recoveries().await.unwrap().iter().any(|r| r.row_id == tid),
            "the alert is resolved"
        );

        // The restore travels: A, which deleted it, gets it back.
        assert_eq!(pull(&b, &a, SyncTable::Thread, &[tid.clone()]).await, (1, 0), "A applies the restored row");
        let back = a.db.get_thread(&tid).await.unwrap();
        assert!(back.deleted_at.is_none() && back.name == "Work", "live again on A, with its name");
    }
}
