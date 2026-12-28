//! Schema definitions for Sovereign GE document graph

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
// Re-exported so id-handling code in dependents (e.g. sovereign-p2p's
// id-preserving sync creates) can name the type without a surrealdb dep.
pub use surrealdb::sql::Thing;

/// Format a Thing ID as "table:key" without backtick escaping.
///
/// Uses `Id::to_raw()` to extract the unescaped key — the default `Display`
/// impl on `Id` quotes special characters (e.g. colons) with backticks,
/// which would break round-trips with `raw_to_thing` and produce surprising
/// IDs in frontend DTOs.
pub fn thing_to_raw(t: &Thing) -> String {
    format!("{}:{}", t.tb, t.id.to_raw())
}

/// Parse a `"table:key"` string back into a Thing. Splits on the first
/// colon; everything after it is the key. Returns None if the input has
/// no colon, an empty table, or an empty key.
pub fn raw_to_thing(s: &str) -> Option<Thing> {
    let (table, key) = s.split_once(':')?;
    if table.is_empty() || key.is_empty() {
        return None;
    }
    Some(Thing::from((table.to_string(), key.to_string())))
}

/// Document node in the graph
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: Option<Thing>,
    pub title: String,
    pub content: String,
    pub thread_id: String,
    pub is_owned: bool,
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
    pub spatial_x: f32,
    pub spatial_y: f32,
    #[serde(default)]
    pub head_commit: Option<String>,
    /// Soft-delete timestamp (ISO 8601). None means the document is active.
    #[serde(default)]
    pub deleted_at: Option<String>,
    /// Base64-encoded XChaCha20 nonce paired with the encrypted `content`.
    /// None means content is plaintext.
    #[serde(default)]
    pub encryption_nonce: Option<String>,
    /// Base64-encoded XChaCha20 nonce paired with the encrypted `title`.
    /// None means title is plaintext.
    #[serde(default)]
    pub title_nonce: Option<String>,
    /// Per-DB HMAC hashes of title tokens, used for blind-index search via
    /// `search_documents_by_title`. Empty when title is plaintext.
    #[serde(default)]
    pub title_token_hashes: Vec<String>,
    /// Source URL if this document was fetched from the web.
    #[serde(default)]
    pub source_url: Option<String>,
    /// Content classification: "Factual", "Opinion", or "Fiction".
    #[serde(default)]
    pub reliability_classification: Option<String>,
    /// Reliability score (0.0–5.0, CRABE scale).
    #[serde(default)]
    pub reliability_score: Option<f32>,
    /// JSON array of rubric scores: [{indicator, analysis, score}].
    #[serde(default)]
    pub reliability_assessment: Option<String>,
    /// When the reliability assessment was last run.
    #[serde(default)]
    pub assessed_at: Option<DateTime<Utc>>,
    // --- PII pipeline fields (see doc/plans/archive/plans/pii-management-dashboard.md) ---
    /// Base64-encoded ciphertext of the original (pre-tokenization) body.
    /// `content.body` holds the canonical (tokenized) form; this preserves
    /// the original for L3-gated reveal, surviving LLM-NER false positives.
    #[serde(default)]
    pub body_raw_encrypted: Option<String>,
    /// Base64-encoded XChaCha20 nonce paired with `body_raw_encrypted`.
    #[serde(default)]
    pub body_raw_nonce: Option<String>,
    /// When this document was last processed by the PII pipeline. None means
    /// the document has not yet been scanned.
    #[serde(default)]
    pub pii_scanned_at: Option<DateTime<Utc>>,
    /// User-pinned flag (keeps a document surfaced on the canvas). Plaintext
    /// metadata — not encrypted.
    #[serde(default)]
    pub pinned: bool,
    // --- P2P peer-write review (p2p-no-per-doc-authz) ---
    /// Set when a paired peer's sync overwrote this document. The prior local
    /// version is preserved as a commit (`peer_review_prior_commit`) and the
    /// change is surfaced for review when the user next opens the doc, rather
    /// than silently replacing their content. Cleared once reviewed. Plaintext
    /// metadata — not encrypted (mirrors the reliability/PII-scan markers).
    #[serde(default)]
    pub peer_review_pending: bool,
    /// PeerId of the device whose sync produced the pending change.
    #[serde(default)]
    pub peer_review_peer: Option<String>,
    /// When the peer change was applied.
    #[serde(default)]
    pub peer_review_at: Option<DateTime<Utc>>,
    /// Commit id of the pre-overwrite local version, for one-click restore.
    #[serde(default)]
    pub peer_review_prior_commit: Option<String>,
    /// JSON verdict from the async LLM audit of the incoming change
    /// (`{classification, risk, reasons[]}`). None until audited, or when no
    /// local model is available (the change is still surfaced, sans verdict).
    #[serde(default)]
    pub peer_review_assessment: Option<String>,
    // --- Document service (C-DOC, spec ch. 03 / ch. 04) ---
    // Rows written before the service have none of these: trust then reads
    // from `is_owned` and provenance as "unrecorded" (serde defaults).
    /// Trust state: `"owned"`, `"external"` or `"undetermined"`. `None` on rows
    /// written before the service; `is_owned` is kept in agreement (owned only
    /// when owned) for the readers that still use it.
    #[serde(default)]
    pub trust: Option<String>,
    /// Where the content came from: `"written"`, `"assistant"`, `"web"`,
    /// `"import"` or `"peer"`. `None` = unrecorded (rows from before the service).
    #[serde(default)]
    pub provenance_kind: Option<String>,
    /// The URL (web), source path (import) or device (peer) of the provenance.
    #[serde(default)]
    pub provenance_detail: Option<String>,
    /// The user's last explicit trust decision (`set_trust`, here or on a
    /// paired device): the trust chosen, the device, the time.
    #[serde(default)]
    pub trust_decision: Option<String>,
    #[serde(default)]
    pub trust_decision_device: Option<String>,
    #[serde(default)]
    pub trust_decision_at: Option<DateTime<Utc>>,
    /// Bumped by the document service on every write of title or content: part
    /// of the revision a writer must name to save (C-DOC G11).
    #[serde(default)]
    pub write_seq: u64,
    /// Who wrote the current state (`"editor:<session>"`, `"assistant"`,
    /// `"skill:<name>"`, …): the restore-point rule (C-DOC G4) versions a state
    /// before anyone else replaces it.
    #[serde(default)]
    pub last_writer: Option<String>,
    // --- Sync wire (C-WIRE, C-DOC G24–G31, step 4) ---
    // Rows written before step 4 have none of these; the document service
    // derives a stamp for them on read (from `modified_at`) without writing it.
    /// Hybrid-logical-clock stamp of the write that produced this state,
    /// encoded `wall_ms:counter:device`.
    #[serde(default)]
    pub stamp: Option<String>,
    /// The stamp of the state this one replaced.
    #[serde(default)]
    pub prev_stamp: Option<String>,
    /// Earlier stamps of this document (bounded): what this state descends
    /// from, and concurrent states already kept as versions.
    #[serde(default)]
    pub stamp_history: Vec<String>,
    /// The device on which the current state was written.
    #[serde(default)]
    pub author_device: Option<String>,
    /// The stamp of the last trust decision (`trust_decision_*`).
    #[serde(default)]
    pub decision_stamp: Option<String>,
    /// Concurrent local states this device lost to a remote state with a
    /// greater stamp, kept as versions and relayed to peers (bounded):
    /// `stamp<US>commit id`.
    #[serde(default)]
    pub kept_versions: Vec<String>,
    /// An open alert from the incoming-change analysis (C-WIRE 13): the
    /// device the change came from, what was found (no document text), the
    /// version before the change, and when.
    #[serde(default)]
    pub alert_device: Option<String>,
    #[serde(default)]
    pub alert_finding: Option<String>,
    #[serde(default)]
    pub alert_previous_version: Option<String>,
    #[serde(default)]
    pub alert_raised_at: Option<DateTime<Utc>>,
    /// A received change still waiting for the model's verdict (C-WIRE 13,
    /// spec v2.0.22: the model runs in the background, off the sync path).
    /// JSON: the sending device, the version before the change and the stamp
    /// of the received state. No document text. Survives a restart, so a
    /// verdict not reached before the app quits is taken up at next start.
    #[serde(default)]
    pub model_check: Option<String>,
}

/// A partial update of a document row, applied **in one statement**
/// (`GraphDB::update_document_fields`): every `Some` field is written, every
/// `None` field is left as it is, and either all of them land or none does
/// (C-DOC G4: a write lands whole). `Some(None)` clears an optional field.
///
/// Under `EncryptedGraphDB`, `title` and `content` are plaintext on the way in
/// and are sealed (with their nonces and the title's blind index) before the
/// one statement runs; the nonce and hash fields are set by that layer, never
/// by callers. No `Debug`: it carries document text.
#[derive(Clone, Default, Serialize)]
pub struct DocumentPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_nonce: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_token_hashes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encryption_nonce: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_owned: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_commit: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted_at: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pii_scanned_at: Option<Option<DateTime<Utc>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trust: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trust_decision: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trust_decision_device: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trust_decision_at: Option<Option<DateTime<Utc>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub write_seq: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_writer: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peer_review_pending: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peer_review_peer: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peer_review_at: Option<Option<DateTime<Utc>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peer_review_prior_commit: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peer_review_assessment: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stamp: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev_stamp: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stamp_history: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_device: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision_stamp: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kept_versions: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert_device: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert_finding: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert_previous_version: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert_raised_at: Option<Option<DateTime<Utc>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_check: Option<Option<String>>,
}

/// What stays of a purged document (C-DOC G13, decided by Céline 2026-10-11):
/// its id and nothing of its content, so that a purge sticks — the document is
/// never listed, read, restored or brought back by sync. `complete == false`
/// while the purge is under way: a purge interrupted at any point is finished
/// by the next run. Stored as `purge_marker:<document key>`. How it travels to
/// paired devices is open (C-WIRE).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurgeMarker {
    pub id: Option<Thing>,
    pub document_id: String,
    pub purged_at: DateTime<Utc>,
    pub complete: bool,
    /// The stamp of the deletion the purge removed (C-WIRE; v0.0.12 item 3,
    /// L2: the trashed state's stamp, or a received deletion's), encoded as on
    /// `Document::stamp`.
    #[serde(default)]
    pub stamp: Option<String>,
    /// Read only so a v0.0.11 row still decodes: v0.0.11 stored a hash of the
    /// purged title and content here. This build never writes one and erases
    /// any it finds at unlock (v0.0.12 item 3, L12); always `None` once erased.
    #[serde(default)]
    pub fingerprint: Option<String>,
    /// The id came back live with a later stamp (v0.0.12 item 3, L6): the
    /// marker no longer applies; kept only so the record of the purge is not
    /// silently lost.
    #[serde(default)]
    pub revoked: bool,
}

/// FC3 (spec ch. 03, *Two threads of the name sought: asked once,
/// remembered*; v0.0.13, item 9): a remembered answer to « which one? ».
/// `name` is the name as find-or-create compares it, `chosen` the id of the
/// thread chosen, `among` the ids of the live threads of that name it was
/// chosen among. Kept in the persona's own store, sealed at rest as a
/// thread's name is; never synced. Seam named by item 9's implementer
/// (2026-11-18), declared by the test author.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThreadChoice {
    pub name: String,
    pub chosen: String,
    pub among: Vec<String>,
}

/// Thread (project/topic grouping)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Thread {
    pub id: Option<Thing>,
    pub name: String,
    pub description: String,
    pub created_at: DateTime<Utc>,
    /// Last-modified timestamp, used for last-writer-wins conflict
    /// resolution during cross-device sync. Defaults to `Utc::now()`
    /// for v0.0.4 rows that pre-date sync — first sync round will
    /// then bump it on the latest writer.
    #[serde(default = "Utc::now")]
    pub modified_at: DateTime<Utc>,
    /// Soft-delete timestamp (ISO 8601). None means the thread is active.
    #[serde(default)]
    pub deleted_at: Option<String>,
    /// Base64 XChaCha20 nonce paired with encrypted `name`. None = plaintext.
    #[serde(default)]
    pub name_nonce: Option<String>,
    /// Base64 XChaCha20 nonce paired with encrypted `description`. None = plaintext.
    #[serde(default)]
    pub description_nonce: Option<String>,
    /// Per-DB HMAC hashes of name tokens, used for blind-index lookup via
    /// `find_thread_by_name`. Empty when name is plaintext.
    #[serde(default)]
    pub name_token_hashes: Vec<String>,
    /// The hybrid-logical-clock stamp of the thread's current state (its last
    /// create, rename or deletion, made here or received), as
    /// `wall_ms:counter:device` (THREAD-sync S1). Written only by the
    /// document service's thread path; `None` for a row written before
    /// stamps existed. Travels inside the sealed row (a field with a default,
    /// C-WIRE).
    #[serde(default)]
    pub stamp: Option<String>,
    /// C-MERGE (spec ch. 03, MG1): when this thread was merged into another,
    /// its end date — the merge stamp's time (MG2). `None`: not ended. Written
    /// with `merged_into` and `merge_stamp`, by the document service's thread
    /// path only.
    #[serde(default)]
    pub ended_at: Option<DateTime<Utc>>,
    /// C-MERGE (MG1): the raw id of the thread this one was merged into.
    /// `None`: not merged (never, or the merge was undone, MG5).
    #[serde(default)]
    pub merged_into: Option<String>,
    /// C-MERGE (MG4): the stamp of the last merge or undo of a merge of this
    /// thread (`wall_ms:counter:device`), separate from `stamp`. A received
    /// row changes `ended_at` and `merged_into` only by this stamp; a row
    /// without it never changes them.
    #[serde(default)]
    pub merge_stamp: Option<String>,
}

/// Relationship edge between documents
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelatedTo {
    pub id: Option<Thing>,
    #[serde(rename = "in")]
    pub in_: Option<Thing>,
    pub out: Option<Thing>,
    pub relation_type: RelationType,
    pub strength: f32,
    pub created_at: DateTime<Utc>,
}

impl RelatedTo {
    pub fn id_string(&self) -> Option<String> {
        self.id.as_ref().map(|t| thing_to_raw(t))
    }
}

/// Relationship type classification
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum RelationType {
    References,
    DerivedFrom,
    Continues,
    Contradicts,
    Supports,
    BranchesFrom,
    ContactOf,
    AttachedTo,
}

impl std::fmt::Display for RelationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::References => write!(f, "references"),
            Self::DerivedFrom => write!(f, "derivedfrom"),
            Self::Continues => write!(f, "continues"),
            Self::Contradicts => write!(f, "contradicts"),
            Self::Supports => write!(f, "supports"),
            Self::BranchesFrom => write!(f, "branchesfrom"),
            Self::ContactOf => write!(f, "contactof"),
            Self::AttachedTo => write!(f, "attachedto"),
        }
    }
}

impl std::str::FromStr for RelationType {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "references" => Ok(Self::References),
            "derivedfrom" | "derived_from" => Ok(Self::DerivedFrom),
            "continues" => Ok(Self::Continues),
            "contradicts" => Ok(Self::Contradicts),
            "supports" => Ok(Self::Supports),
            "branchesfrom" | "branches_from" => Ok(Self::BranchesFrom),
            "contactof" | "contact_of" => Ok(Self::ContactOf),
            "attachedto" | "attached_to" => Ok(Self::AttachedTo),
            _ => Err(format!("Unknown relation type: {s}")),
        }
    }
}

// --- AI-suggested links ---

/// Source of a suggested link.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SuggestionSource {
    /// Background memory consolidation
    Consolidation,
    /// Suggested during a chat interaction
    Chat,
}

/// Lifecycle status of a suggested link.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SuggestionStatus {
    Pending,
    Accepted,
    Dismissed,
}

/// AI-suggested relationship between two documents.
///
/// Stored in a separate `suggested_link` edge table, structurally distinct
/// from user-created `related_to` edges. Carries provenance (source, rationale)
/// and lifecycle status.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuggestedLink {
    pub id: Option<Thing>,
    #[serde(rename = "in")]
    pub in_: Option<Thing>,
    pub out: Option<Thing>,
    pub relation_type: RelationType,
    pub strength: f32,
    /// LLM's explanation of why these documents are related.
    pub rationale: String,
    pub source: SuggestionSource,
    pub status: SuggestionStatus,
    pub created_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
}

impl SuggestedLink {
    pub fn id_string(&self) -> Option<String> {
        self.id.as_ref().map(|t| thing_to_raw(t))
    }
}

/// A snapshot of a single document at commit time
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DocumentSnapshot {
    pub document_id: String,
    pub title: String,
    pub content: String,
    /// Thread (lane) the document belonged to when the snapshot was taken.
    /// Transported in the sealed commit so a synced document lands in its
    /// real thread instead of `"default"`. `#[serde(default)]` keeps older
    /// commits (which predate this field) deserializable — they decode to an
    /// empty string and the apply path falls back to `"default"`.
    #[serde(default)]
    pub thread_id: String,
    /// Nonce paired with `content` when the snapshotted row was encrypted
    /// (v0.0.8 review C1: without it, restore pairs old ciphertext with the
    /// live row's newer nonce → AEAD failure and unrecoverable data loss).
    /// `None` on snapshots of plaintext rows and on pre-fix legacy commits —
    /// the encrypted layer refuses to restore an encrypted row from a legacy
    /// nonce-less snapshot rather than corrupt it.
    #[serde(default)]
    pub content_nonce: Option<String>,
    /// Nonce paired with `title` at snapshot time (same C1 contract).
    #[serde(default)]
    pub title_nonce: Option<String>,
    /// Blind-index token hashes for the snapshotted title, restored together
    /// with the title ciphertext so encrypted title search keeps matching the
    /// restored document.
    #[serde(default)]
    pub title_token_hashes: Vec<String>,
    /// Soft-delete marker at snapshot time. Used by P2P transport snapshots
    /// so document deletions propagate to paired devices (H-p2p1); local
    /// version-history commits leave it `None` (restoring a version is not
    /// an un/delete operation).
    #[serde(default)]
    pub deleted_at: Option<String>,
}

/// A per-document version control commit with parent chain.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Commit {
    pub id: Option<Thing>,
    pub document_id: String,
    pub parent_commit: Option<String>,
    pub message: String,
    pub timestamp: DateTime<Utc>,
    pub snapshot: DocumentSnapshot,
    /// AUTOCOMMIT-001: base64 device-keyed HMAC over the commit's canonical
    /// fields (see EncryptedGraphDB::commit_mac_bytes), making the local version
    /// history tamper-evident. `None` = a legacy pre-MAC commit; verification is
    /// skipped for those.
    #[serde(default)]
    pub signature: Option<String>,
}

/// The pre-overwrite copy of a non-document row, preserved before a paired
/// peer's sync overwrote it (`p2p-no-per-doc-authz`). Rows (PII vault,
/// contacts, threads, messages, conversations) have no commit history, so this
/// is their non-destructive shadow: the prior value is kept and surfaced for
/// review instead of being silently lost.
///
/// `prior_ciphertext`/`prior_nonce` hold the serialized prior record AEAD-
/// sealed by the sync layer (under the account transport key) — never plaintext
/// at rest, mirroring the field-encryption threat model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RowRecovery {
    pub id: Option<Thing>,
    /// The overwritten record's id, e.g. `pii:abc` / `contact:xyz`.
    pub row_id: String,
    /// The `SyncTable` the row belongs to (e.g. `"PiiRecord"`), so a restore
    /// knows which apply path to re-run.
    pub table: String,
    /// Base64 AEAD ciphertext of the serialized prior record.
    pub prior_ciphertext: String,
    /// Base64 nonce paired with `prior_ciphertext`.
    pub prior_nonce: String,
    /// PeerId of the device whose sync overwrote the row.
    pub peer: String,
    pub overwritten_at: DateTime<Utc>,
    /// Cleared once the user reviews (restores or accepts) the change.
    #[serde(default = "default_true")]
    pub review_pending: bool,
    /// JSON verdict from the async LLM audit; None until audited / no model.
    #[serde(default)]
    pub assessment: Option<String>,
}

impl RowRecovery {
    pub fn id_string(&self) -> Option<String> {
        self.id.as_ref().map(|t| thing_to_raw(t))
    }
}

fn default_true() -> bool {
    true
}

impl Document {
    pub fn new(title: String, thread_id: String, is_owned: bool) -> Self {
        let now = Utc::now();
        Self {
            id: None,
            title,
            content: r#"{"body":"","images":[]}"#.to_string(),
            thread_id,
            is_owned,
            created_at: now,
            modified_at: now,
            spatial_x: 0.0,
            spatial_y: 0.0,
            head_commit: None,
            deleted_at: None,
            encryption_nonce: None,
            title_nonce: None,
            title_token_hashes: Vec::new(),
            source_url: None,
            reliability_classification: None,
            reliability_score: None,
            reliability_assessment: None,
            assessed_at: None,
            body_raw_encrypted: None,
            body_raw_nonce: None,
            pii_scanned_at: None,
            pinned: false,
            peer_review_pending: false,
            peer_review_peer: None,
            peer_review_at: None,
            peer_review_prior_commit: None,
            peer_review_assessment: None,
            trust: None,
            provenance_kind: None,
            provenance_detail: None,
            trust_decision: None,
            trust_decision_device: None,
            trust_decision_at: None,
            write_seq: 0,
            last_writer: None,
            stamp: None,
            prev_stamp: None,
            stamp_history: Vec::new(),
            author_device: None,
            decision_stamp: None,
            kept_versions: Vec::new(),
            alert_device: None,
            alert_finding: None,
            alert_previous_version: None,
            alert_raised_at: None,
            model_check: None,
        }
    }

    pub fn id_string(&self) -> Option<String> {
        self.id.as_ref().map(|t| thing_to_raw(t))
    }
}

impl Commit {
    pub fn id_string(&self) -> Option<String> {
        self.id.as_ref().map(|t| thing_to_raw(t))
    }
}

/// A timeline milestone marking a significant point in a thread's history.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Milestone {
    pub id: Option<Thing>,
    pub title: String,
    pub timestamp: DateTime<Utc>,
    pub thread_id: String,
    #[serde(default)]
    pub description: String,
}

impl Milestone {
    pub fn new(title: String, thread_id: String, description: String) -> Self {
        Self {
            id: None,
            title,
            timestamp: Utc::now(),
            thread_id,
            description,
        }
    }

    pub fn id_string(&self) -> Option<String> {
        self.id.as_ref().map(|t| thing_to_raw(t))
    }
}

impl Thread {
    pub fn new(name: String, description: String) -> Self {
        let now = Utc::now();
        Self {
            id: None,
            name,
            description,
            created_at: now,
            modified_at: now,
            deleted_at: None,
            name_nonce: None,
            description_nonce: None,
            name_token_hashes: Vec::new(),
            stamp: None,
            ended_at: None,
            merged_into: None,
            merge_stamp: None,
        }
    }

    pub fn id_string(&self) -> Option<String> {
        self.id.as_ref().map(|t| thing_to_raw(t))
    }

    /// C-MERGE (spec ch. 03, MG1): this thread was merged into another and
    /// has ended. It stays live by `deleted_at`, but takes no new document.
    pub fn is_ended(&self) -> bool {
        self.merged_into.is_some()
    }

    /// A thread a document can be put in: neither deleted nor ended.
    pub fn takes_documents(&self) -> bool {
        self.deleted_at.is_none() && !self.is_ended()
    }
}

// --- Unified Communications types ---

/// Communication channel type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ChannelType {
    Email,
    Sms,
    Signal,
    WhatsApp,
    Matrix,
    Phone,
    Custom(String),
}

impl std::fmt::Display for ChannelType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Email => write!(f, "email"),
            Self::Sms => write!(f, "sms"),
            Self::Signal => write!(f, "signal"),
            Self::WhatsApp => write!(f, "whatsapp"),
            Self::Matrix => write!(f, "matrix"),
            Self::Phone => write!(f, "phone"),
            Self::Custom(s) => write!(f, "custom:{s}"),
        }
    }
}

/// Message read status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ReadStatus {
    Unread,
    Read,
    Archived,
}

impl Default for ReadStatus {
    fn default() -> Self {
        Self::Unread
    }
}

/// Message direction
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MessageDirection {
    Inbound,
    Outbound,
}

/// A contact's address on a specific channel
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelAddress {
    pub channel: ChannelType,
    pub address: String,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub is_primary: bool,
}

/// Contact node in the graph
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contact {
    pub id: Option<Thing>,
    pub name: String,
    #[serde(default)]
    pub avatar: Option<String>,
    #[serde(default)]
    pub notes: String,
    pub addresses: Vec<ChannelAddress>,
    pub is_owned: bool,
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
    #[serde(default)]
    pub deleted_at: Option<String>,
    /// Base64 XChaCha20 nonce paired with the encrypted `notes` field.
    /// Predates Phase 2b; retained for backward compat. None = notes is
    /// plaintext / empty.
    #[serde(default)]
    pub encryption_nonce: Option<String>,
    /// Base64 XChaCha20 nonce paired with the encrypted `name` field.
    /// None = name is plaintext.
    #[serde(default)]
    pub name_nonce: Option<String>,
    /// ATREST-002: base64 XChaCha20 ciphertext of the JSON-serialized
    /// `addresses` Vec, encrypted under the contacts key DB. When
    /// `addresses_nonce` is Some, the plaintext `addresses` field above is
    /// empty on disk and the real addresses live here.
    #[serde(default)]
    pub addresses_encrypted: Option<String>,
    /// Base64 nonce paired with `addresses_encrypted`. None = addresses are
    /// stored plaintext (pre-2c rows, or no addresses).
    #[serde(default)]
    pub addresses_nonce: Option<String>,
    /// Entity this contact belongs to (e.g. an employee at an org).
    /// None means the contact is unassigned.
    #[serde(default)]
    pub entity_id: Option<String>,
    /// When this contact was last processed by the PII pipeline.
    #[serde(default)]
    pub pii_scanned_at: Option<DateTime<Utc>>,
}

impl Contact {
    pub fn new(name: String, is_owned: bool) -> Self {
        let now = Utc::now();
        Self {
            id: None,
            name,
            avatar: None,
            notes: String::new(),
            addresses: Vec::new(),
            is_owned,
            created_at: now,
            modified_at: now,
            deleted_at: None,
            encryption_nonce: None,
            name_nonce: None,
            addresses_encrypted: None,
            addresses_nonce: None,
            entity_id: None,
            pii_scanned_at: None,
        }
    }

    pub fn id_string(&self) -> Option<String> {
        self.id.as_ref().map(|t| thing_to_raw(t))
    }
}

/// Message node in the graph
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: Option<Thing>,
    pub conversation_id: String,
    pub channel: ChannelType,
    pub direction: MessageDirection,
    pub from_contact_id: String,
    pub to_contact_ids: Vec<String>,
    #[serde(default)]
    pub subject: Option<String>,
    pub body: String,
    #[serde(default)]
    pub body_html: Option<String>,
    pub sent_at: DateTime<Utc>,
    #[serde(default)]
    pub received_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub read_status: ReadStatus,
    #[serde(default)]
    pub attachment_doc_ids: Vec<String>,
    #[serde(default)]
    pub external_id: Option<String>,
    #[serde(default)]
    pub headers: Option<String>,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub deleted_at: Option<String>,
    // --- At-rest encryption (Phase 2a). Each ciphertext field gets its own nonce. ---
    /// Base64 XChaCha20 nonce paired with `body` ciphertext. None = plaintext.
    #[serde(default)]
    pub body_nonce: Option<String>,
    /// Base64 XChaCha20 nonce paired with `subject` ciphertext. None = plaintext / absent.
    #[serde(default)]
    pub subject_nonce: Option<String>,
    /// Base64 XChaCha20 nonce paired with `body_html` ciphertext. None = plaintext / absent.
    #[serde(default)]
    pub body_html_nonce: Option<String>,
    /// Per-DB HMAC hashes of body+subject tokens, used for blind-index search.
    #[serde(default)]
    pub body_token_hashes: Vec<String>,
    // --- PII pipeline fields ---
    /// Base64-encoded ciphertext of the original (pre-tokenization) body.
    /// `body` holds the canonical (tokenized) form.
    #[serde(default)]
    pub body_raw_encrypted: Option<String>,
    /// Base64-encoded XChaCha20 nonce paired with `body_raw_encrypted`.
    #[serde(default)]
    pub body_raw_nonce: Option<String>,
    /// When this message was last processed by the PII pipeline.
    #[serde(default)]
    pub pii_scanned_at: Option<DateTime<Utc>>,
}

impl Message {
    pub fn new(
        conversation_id: String,
        channel: ChannelType,
        direction: MessageDirection,
        from_contact_id: String,
        to_contact_ids: Vec<String>,
        body: String,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: None,
            conversation_id,
            channel,
            direction,
            from_contact_id,
            to_contact_ids,
            subject: None,
            body,
            body_html: None,
            sent_at: now,
            received_at: None,
            read_status: ReadStatus::Unread,
            attachment_doc_ids: Vec::new(),
            external_id: None,
            headers: None,
            created_at: now,
            deleted_at: None,
            body_nonce: None,
            subject_nonce: None,
            body_html_nonce: None,
            body_token_hashes: Vec::new(),
            body_raw_encrypted: None,
            body_raw_nonce: None,
            pii_scanned_at: None,
        }
    }

    pub fn id_string(&self) -> Option<String> {
        self.id.as_ref().map(|t| thing_to_raw(t))
    }
}

/// Conversation node in the graph
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conversation {
    pub id: Option<Thing>,
    pub title: String,
    pub channel: ChannelType,
    pub participant_contact_ids: Vec<String>,
    #[serde(default)]
    pub last_message_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub unread_count: u32,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub deleted_at: Option<String>,
    #[serde(default)]
    pub linked_thread_id: Option<String>,
    /// Base64 XChaCha20 nonce paired with encrypted `title`. None = plaintext.
    #[serde(default)]
    pub title_nonce: Option<String>,
}

impl Conversation {
    pub fn new(title: String, channel: ChannelType, participant_contact_ids: Vec<String>) -> Self {
        Self {
            id: None,
            title,
            channel,
            participant_contact_ids,
            last_message_at: None,
            unread_count: 0,
            created_at: Utc::now(),
            deleted_at: None,
            linked_thread_id: None,
            title_nonce: None,
        }
    }

    pub fn id_string(&self) -> Option<String> {
        self.id.as_ref().map(|t| thing_to_raw(t))
    }
}

// === PII Management & Dashboard schemas ===
//
// See doc/plans/archive/plans/pii-management-dashboard.md for the design.
// Invariant: at-rest, document/message bodies hold reference tokens of the
// form `[pii:<record_id>]`; raw values live encrypted in `PiiRecord` and in
// the per-source `body_raw_encrypted` / `body_raw_nonce` blobs.

/// Kind of business / personal entity that aggregates PII, contacts,
/// stored secrets, and sharing records.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum EntityKind {
    /// The user themselves — sentinel entity for self-PII (own bank account,
    /// own passport, etc.).
    #[serde(rename = "self")]
    SelfEntity,
    /// An organization or business (Acme Corp, my bank, my insurance).
    Org,
    /// A person who isn't an organization (a doctor, a friend).
    Person,
    /// A service or platform (GitHub, an API provider, a SaaS).
    Service,
}

impl Default for EntityKind {
    fn default() -> Self {
        Self::Org
    }
}

/// Aggregating node: a business entity, organization, person, or service that
/// PII belongs to or is shared with. The organizing axis of the dashboard.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: Option<Thing>,
    pub name: String,
    pub kind: EntityKind,
    /// Domains associated with this entity (e.g. `acme.com`, `acme.ch`).
    /// Used for auto-attribution when scanning email addresses or browser URLs.
    #[serde(default)]
    pub domains: Vec<String>,
    /// Linked Contact node IDs (raw `contact:abc` strings).
    #[serde(default)]
    pub contact_ids: Vec<String>,
    #[serde(default)]
    pub notes: String,
    pub is_owned: bool,
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
    #[serde(default)]
    pub deleted_at: Option<String>,
}

impl Entity {
    pub fn new(name: String, kind: EntityKind) -> Self {
        let now = Utc::now();
        Self {
            id: None,
            name,
            kind,
            domains: Vec::new(),
            contact_ids: Vec::new(),
            notes: String::new(),
            is_owned: true,
            created_at: now,
            modified_at: now,
            deleted_at: None,
        }
    }

    pub fn id_string(&self) -> Option<String> {
        self.id.as_ref().map(|t| thing_to_raw(t))
    }
}

/// Category of a PII finding or stored secret.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PiiKind {
    Email,
    Phone,
    /// US Social Security Number.
    Ssn,
    CreditCard,
    Ipv4,
    /// Swiss AVS / AHV social-insurance number.
    Avs,
    /// ISO 13616 international bank account number.
    Iban,
    Passport,
    /// Date of birth.
    Dob,
    Address,
    PersonName,
    OrgName,
    Password,
    ApiToken,
    BankAccount,
    /// Free-form government-issued ID (national ID card, driver's licence, etc.).
    DocumentId,
    /// Free-form vault note.
    Note,
    Other,
}

impl PiiKind {
    /// The label a token of this type shows as, everywhere a label is shown:
    /// titles, cards, the phone and the model's text (spec ch. 09, SW5: one
    /// form, the model's; a code's own name such as `Iban` is never shown).
    pub fn label(&self) -> &'static str {
        match self {
            PiiKind::Email => "[Email]",
            PiiKind::Phone => "[Phone]",
            PiiKind::Ssn => "[SSN]",
            PiiKind::CreditCard => "[Card]",
            PiiKind::Ipv4 => "[IP]",
            PiiKind::Avs => "[AVS]",
            PiiKind::Iban => "[IBAN]",
            PiiKind::Passport => "[Passport]",
            PiiKind::Dob => "[DOB]",
            PiiKind::Address => "[Address]",
            PiiKind::PersonName => "[Name]",
            PiiKind::OrgName => "[Org]",
            PiiKind::Password => "[Password]",
            PiiKind::ApiToken => "[API Token]",
            PiiKind::BankAccount => "[Bank Account]",
            PiiKind::DocumentId => "[Document ID]",
            PiiKind::Note => "[Note]",
            PiiKind::Other => "[PII]",
        }
    }
}

/// What kind of node a `SourceRef` points at.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Document,
    Message,
    Contact,
    /// File-based session log (orchestrator chat history). source_id
    /// is a synthetic `"session:<rfc3339>"` since the log is JSONL,
    /// not a SurrealDB row.
    SessionLog,
    /// Vault entries created directly by the user have no body source.
    /// Reserved for future use.
    UserInput,
}

/// Reference back to a span in source content where a PII finding was
/// discovered. Offsets are into the source's tokenized canonical body.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SourceRef {
    pub source_kind: SourceKind,
    pub source_id: String,
    /// UTF-8 byte offset of the reference token's start.
    pub span_start: usize,
    /// UTF-8 byte offset of the reference token's end (exclusive).
    pub span_end: usize,
}

/// Lifecycle of a PII finding from detection through user review.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ReviewState {
    /// Detected but not confirmed by the user (typically below NER confidence
    /// threshold, or new-domain entity awaiting confirmation).
    Unreviewed,
    /// User confirmed this is real PII attributable to this entity.
    Confirmed,
    /// User dismissed as a false positive.
    Dismissed,
}

impl Default for ReviewState {
    fn default() -> Self {
        Self::Unreviewed
    }
}

/// One of the person's mail additions (spec ch. 13, C-COMMS, CM15): a favourite, a contact's
/// nature, a filing rule, one message's filing, a document linked to a contact. Its id
/// (`mail_addition:<hash>`) is a hash of what it is about, computed by the mail crate from the
/// identities it names (never a local record id); device sync carries the row. `value` is the mail
/// crate's, opaque here, sealed at rest by the field-encryption layer (`value_nonce` set there);
/// an undone addition is a tombstone, `deleted_at` set and its value empty.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MailAddition {
    pub id: Option<Thing>,
    pub value: String,
    #[serde(default)]
    pub value_nonce: Option<String>,
    pub modified_at: DateTime<Utc>,
    #[serde(default)]
    pub deleted_at: Option<String>,
}

impl MailAddition {
    pub fn id_string(&self) -> Option<String> {
        self.id.as_ref().map(thing_to_raw)
    }
}

/// A piece of personal information — either discovered during scanning
/// (`stored_secret = false`) or deliberately stored by the user
/// (`stored_secret = true`, the KeePass role). Value is encrypted at rest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PiiRecord {
    pub id: Option<Thing>,
    pub kind: PiiKind,
    /// Base64-encoded ciphertext of the PII value (XChaCha20-Poly1305 AEAD).
    pub value_encrypted: String,
    /// Base64-encoded 24-byte XChaCha20 nonce.
    pub value_nonce: String,
    /// Optional human label (e.g. "main bank password"). Plaintext.
    #[serde(default)]
    pub label: Option<String>,
    /// Entity this PII belongs to or is associated with.
    #[serde(default)]
    pub entity_id: Option<String>,
    /// True = user-entered vault entry. False = discovered via scan.
    #[serde(default)]
    pub stored_secret: bool,
    /// Detection confidence (1.0 for regex, 0.0–1.0 for LLM-NER).
    /// Vault entries default to 1.0.
    pub confidence: f32,
    /// All source locations referencing this record. Vault entries default to
    /// empty.
    #[serde(default)]
    pub sources: Vec<SourceRef>,
    pub discovered_at: DateTime<Utc>,
    /// Last time the value was decrypted and shown to the user.
    #[serde(default)]
    pub last_revealed_at: Option<DateTime<Utc>>,
    /// Number of times the value has been used (e.g. autofilled into a form).
    /// Useful staleness signal.
    #[serde(default)]
    pub use_count: u32,
    pub review_state: ReviewState,
    /// C-SWEEP SW1, SW5 (spec ch. 09): when her review last set
    /// `review_state` (RFC 3339, UTC, microseconds), so that a review travels
    /// by sync and a later review wins. Ingest never writes it: a state written
    /// by ingest alone (`None`) never replaces a state her review set, and
    /// between two such states the higher wins (a suspected one never lowers a
    /// confirmed one).
    #[serde(default)]
    pub review_stamp: Option<String>,
    #[serde(default)]
    pub deleted_at: Option<String>,
}

impl PiiRecord {
    pub fn id_string(&self) -> Option<String> {
        self.id.as_ref().map(|t| thing_to_raw(t))
    }
}

/// Channel through which a PII disclosure occurred.
///
/// Broader than `ChannelType` because signup-via-web is a disclosure that
/// doesn't correspond to any `Message`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ShareChannel {
    Email,
    Sms,
    Signal,
    WhatsApp,
    Matrix,
    Phone,
    /// Web form submission (signup, contact form, etc.).
    Web,
    /// Manual log entry by the user (e.g. recording a phone disclosure).
    Other,
}

/// Edge: PiiRecord → Entity. Records that a PII value was disclosed to an
/// entity at a moment in time. Always outbound; receiving PII isn't tracked
/// here (those become `PiiRecord`s with `entity_id = sender`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareRecord {
    pub id: Option<Thing>,
    pub pii_record_id: String,
    pub to_entity_id: String,
    /// Optional Message that carried the disclosure. None for web-form or
    /// manual disclosures.
    #[serde(default)]
    pub via_message_id: Option<String>,
    /// Optional URL where the disclosure happened (e.g. signup form URL).
    #[serde(default)]
    pub via_url: Option<String>,
    pub shared_at: DateTime<Utc>,
    pub channel: ShareChannel,
    /// Base64 XChaCha20 nonce paired with encrypted `via_url`. None = via_url
    /// is plaintext or absent.
    #[serde(default)]
    pub via_url_nonce: Option<String>,
    /// The recipient's address, normalised, for an entry no contact holds: a message sent to an
    /// address the ledger cannot tie to anyone (ch. 13, C-SEND SN8). The encrypted store seals it
    /// at rest, as it seals `via_url`.
    #[serde(default)]
    pub to_address: Option<String>,
    /// Base64 XChaCha20 nonce paired with an encrypted `to_address`. None = plaintext or absent.
    #[serde(default)]
    pub to_address_nonce: Option<String>,
    /// The send that disclosed it was not confirmed: the server's last answer did not come, so the
    /// disclosure may have happened (ch. 13, C-SEND SN8 and SN9). False for every entry written
    /// before it existed.
    #[serde(default)]
    pub not_confirmed: bool,
}

impl ShareRecord {
    pub fn id_string(&self) -> Option<String> {
        self.id.as_ref().map(|t| thing_to_raw(t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_to_thing_round_trip() {
        let t = raw_to_thing("entity:abc123").unwrap();
        assert_eq!(thing_to_raw(&t), "entity:abc123");
    }

    #[test]
    fn raw_to_thing_rejects_malformed() {
        assert!(raw_to_thing("noseparator").is_none());
        assert!(raw_to_thing(":noTable").is_none());
        assert!(raw_to_thing("noKey:").is_none());
    }

    #[test]
    fn raw_to_thing_handles_keys_with_colons() {
        // Keys can themselves contain colons; split_once is correct here.
        let t = raw_to_thing("entity:abc:def").unwrap();
        assert_eq!(thing_to_raw(&t), "entity:abc:def");
    }

    #[test]
    fn branches_from_display_and_parse() {
        let rt = RelationType::BranchesFrom;
        assert_eq!(rt.to_string(), "branchesfrom");

        let parsed: RelationType = "branchesfrom".parse().unwrap();
        assert_eq!(parsed, RelationType::BranchesFrom);

        let parsed2: RelationType = "branches_from".parse().unwrap();
        assert_eq!(parsed2, RelationType::BranchesFrom);
    }

    #[test]
    fn branches_from_serde_roundtrip() {
        let rt = RelationType::BranchesFrom;
        let json = serde_json::to_string(&rt).unwrap();
        assert_eq!(json, "\"branchesfrom\"");
        let back: RelationType = serde_json::from_str(&json).unwrap();
        assert_eq!(back, RelationType::BranchesFrom);
    }

    // === PII schema tests ===

    #[test]
    fn entity_kind_self_serializes_lowercase() {
        // The variant is named `SelfEntity` to avoid the reserved keyword,
        // but it must serialize as "self" to match user-facing semantics.
        let json = serde_json::to_string(&EntityKind::SelfEntity).unwrap();
        assert_eq!(json, "\"self\"");
        let back: EntityKind = serde_json::from_str(&json).unwrap();
        assert_eq!(back, EntityKind::SelfEntity);
    }

    #[test]
    fn entity_kind_default_is_org() {
        assert_eq!(EntityKind::default(), EntityKind::Org);
    }

    #[test]
    fn entity_new_sets_sane_defaults() {
        let e = Entity::new("Acme Corp".to_string(), EntityKind::Org);
        assert_eq!(e.name, "Acme Corp");
        assert_eq!(e.kind, EntityKind::Org);
        assert!(e.domains.is_empty());
        assert!(e.contact_ids.is_empty());
        assert!(e.is_owned);
        assert!(e.deleted_at.is_none());
    }

    #[test]
    fn pii_kind_avs_iban_round_trip() {
        let json = serde_json::to_string(&PiiKind::Avs).unwrap();
        assert_eq!(json, "\"avs\"");
        let json2 = serde_json::to_string(&PiiKind::Iban).unwrap();
        assert_eq!(json2, "\"iban\"");
        let back: PiiKind = serde_json::from_str("\"credit_card\"").unwrap();
        assert_eq!(back, PiiKind::CreditCard);
    }

    #[test]
    fn review_state_default_is_unreviewed() {
        assert_eq!(ReviewState::default(), ReviewState::Unreviewed);
    }

    #[test]
    fn pii_record_round_trip() {
        let rec = PiiRecord {
            id: None,
            kind: PiiKind::Email,
            value_encrypted: "ZXhhbXBsZQ==".into(),
            value_nonce: "bm9uY2U=".into(),
            label: Some("work email".into()),
            entity_id: Some("entity:acme".into()),
            stored_secret: false,
            confidence: 1.0,
            sources: vec![SourceRef {
                source_kind: SourceKind::Document,
                source_id: "document:abc".into(),
                span_start: 10,
                span_end: 30,
            }],
            discovered_at: Utc::now(),
            last_revealed_at: None,
            use_count: 0,
            review_state: ReviewState::Confirmed,
            review_stamp: None,
            deleted_at: None,
        };
        let json = serde_json::to_string(&rec).unwrap();
        let back: PiiRecord = serde_json::from_str(&json).unwrap();
        assert_eq!(back.kind, PiiKind::Email);
        assert_eq!(back.label.as_deref(), Some("work email"));
        assert_eq!(back.sources.len(), 1);
        assert_eq!(back.sources[0].span_start, 10);
        assert_eq!(back.review_state, ReviewState::Confirmed);
    }

    #[test]
    fn share_channel_web_round_trip() {
        let json = serde_json::to_string(&ShareChannel::Web).unwrap();
        assert_eq!(json, "\"web\"");
        let back: ShareChannel = serde_json::from_str(&json).unwrap();
        assert_eq!(back, ShareChannel::Web);
    }

    #[test]
    fn share_record_round_trip_without_message() {
        // Web-form disclosures have no Message but should still serialize.
        let rec = ShareRecord {
            id: None,
            pii_record_id: "pii_record:xyz".into(),
            to_entity_id: "entity:acme".into(),
            via_message_id: None,
            via_url: Some("https://acme.com/signup".into()),
            shared_at: Utc::now(),
            channel: ShareChannel::Web,
            via_url_nonce: None,
            to_address: None,
            to_address_nonce: None,
            not_confirmed: false,
        };
        let json = serde_json::to_string(&rec).unwrap();
        let back: ShareRecord = serde_json::from_str(&json).unwrap();
        assert_eq!(back.channel, ShareChannel::Web);
        assert!(back.via_message_id.is_none());
        assert_eq!(back.via_url.as_deref(), Some("https://acme.com/signup"));
    }

    #[test]
    fn document_new_defaults_pii_fields_to_none() {
        let doc = Document::new("test".into(), "thread:t1".into(), true);
        assert!(doc.body_raw_encrypted.is_none());
        assert!(doc.body_raw_nonce.is_none());
        assert!(doc.pii_scanned_at.is_none());
    }

    #[test]
    fn message_new_defaults_pii_fields_to_none() {
        let msg = Message::new(
            "conv:c1".into(),
            ChannelType::Email,
            MessageDirection::Outbound,
            "contact:from".into(),
            vec!["contact:to".into()],
            "hello".into(),
        );
        assert!(msg.body_raw_encrypted.is_none());
        assert!(msg.body_raw_nonce.is_none());
        assert!(msg.pii_scanned_at.is_none());
    }

    #[test]
    fn contact_new_defaults_pii_fields_to_none() {
        let c = Contact::new("Alice".into(), false);
        assert!(c.entity_id.is_none());
        assert!(c.pii_scanned_at.is_none());
    }

    #[test]
    fn document_deserializes_old_payload_without_pii_fields() {
        // Backward-compat: existing on-disk documents without PII fields must
        // deserialize cleanly with the new fields defaulted.
        let old_json = r#"{
            "id": null,
            "title": "Legacy",
            "content": "{}",
            "thread_id": "thread:1",
            "is_owned": true,
            "created_at": "2026-01-01T00:00:00Z",
            "modified_at": "2026-01-01T00:00:00Z",
            "spatial_x": 0.0,
            "spatial_y": 0.0
        }"#;
        let doc: Document = serde_json::from_str(old_json).unwrap();
        assert_eq!(doc.title, "Legacy");
        assert!(doc.body_raw_encrypted.is_none());
        assert!(doc.pii_scanned_at.is_none());
    }
}
