use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::error::DbResult;
use crate::error::DbError;
use crate::schema::{
    ChannelType, Commit, Contact, Conversation, Document, DocumentPatch, Entity, EntityKind,
    MailAddition, Message, Milestone, PiiRecord, PurgeMarker, ReadStatus, RelatedTo, RelationType, ReviewState, RowRecovery, ShareRecord,
    SourceRef, SuggestedLink, SuggestionSource, SuggestionStatus, Thread,
};

/// Core database abstraction for the Sovereign GE document graph.
///
/// Uses `async-trait` for object safety (`dyn GraphDB`).
#[async_trait]
pub trait GraphDB: Send + Sync {
    /// Connect to the database backend.
    async fn connect(&self) -> DbResult<()>;

    /// Initialize schema (tables, indexes).
    async fn init_schema(&self) -> DbResult<()>;

    // -- Documents ---

    async fn create_document(&self, doc: Document) -> DbResult<Document>;

    /// Insert a document **under its own embedded id** (not a freshly minted
    /// one), preserving identity across devices for P2P sync (P2P-004).
    /// Idempotent: returns `Ok(false)` if a document with that id already
    /// exists, `Ok(true)` if newly inserted. The `doc.id` must be set.
    async fn create_document_with_id(&self, doc: Document) -> DbResult<bool>;

    async fn get_document(&self, id: &str) -> DbResult<Document>;
    async fn list_documents(&self, thread_id: Option<&str>) -> DbResult<Vec<Document>>;
    async fn update_document(
        &self,
        id: &str,
        title: Option<&str>,
        content: Option<&str>,
    ) -> DbResult<Document>;
    async fn delete_document(&self, id: &str) -> DbResult<()>;

    /// Set a document's user-pinned flag (plaintext metadata).
    async fn set_document_pinned(&self, id: &str, pinned: bool) -> DbResult<()>;

    /// Update a document's spatial canvas position.
    async fn update_document_position(&self, id: &str, x: f32, y: f32) -> DbResult<()>;

    /// Search documents by title (case-insensitive substring match).
    /// On `EncryptedGraphDB`, tokenizes + hashes the query and delegates to
    /// `search_documents_by_title_token_hashes`. On raw `SurrealGraphDB`,
    /// does a SurrealQL `string::lowercase(title) CONTAINS …` query.
    async fn search_documents_by_title(&self, query: &str) -> DbResult<Vec<Document>>;

    /// Blind-index lookup over `document.title_token_hashes` (CONTAINSALL).
    async fn search_documents_by_title_token_hashes(
        &self,
        hashes: &[String],
    ) -> DbResult<Vec<Document>>;

    /// Every live document the title lookup offers as a candidate for
    /// `title`: all of them, with no limit (v0.0.12 item 23, T1), where
    /// `search_documents_by_title` stops at 20. On `EncryptedGraphDB` the
    /// candidates come from the blind index (every document whose title
    /// tokens include the title's), decrypted; on a plaintext store, every
    /// live document whose title contains `title` ignoring case. Candidates
    /// are not matches: [`crate::resolve_document_title`] compares their
    /// titles.
    ///
    /// The default reads every live document (correct on any plaintext
    /// store); stores with an index override it.
    async fn document_title_candidates(&self, title: &str) -> DbResult<Vec<Document>> {
        let needle = title.trim().to_lowercase();
        Ok(self
            .list_documents(None)
            .await?
            .into_iter()
            .filter(|d| d.deleted_at.is_none() && d.title.to_lowercase().contains(&needle))
            .collect())
    }

    /// Blind-index candidates over `document.title_token_hashes`
    /// (CONTAINSALL): every live document that carries all of `hashes`, with
    /// no limit.
    async fn document_title_candidates_by_token_hashes(&self, hashes: &[String]) -> DbResult<Vec<Document>> {
        if hashes.is_empty() {
            return Ok(vec![]);
        }
        Ok(self
            .list_documents(None)
            .await?
            .into_iter()
            .filter(|d| d.deleted_at.is_none() && hashes.iter().all(|h| d.title_token_hashes.contains(h)))
            .collect())
    }

    /// Internal setter used by `EncryptedGraphDB::create_document` /
    /// `update_document` to write back encrypted title fields. The id-passed-in
    /// must already exist in the DB.
    async fn set_document_title_encryption(
        &self,
        id: &str,
        title_ciphertext: &str,
        title_nonce: &str,
        title_token_hashes: &[String],
    ) -> DbResult<()>;

    /// Internal setter used by `EncryptedGraphDB` to write back encrypted
    /// document content together with its nonce — without the nonce persisted
    /// alongside, the ciphertext is unreadable on decrypt.
    async fn set_document_content_encryption(
        &self,
        id: &str,
        content_ciphertext: &str,
        content_nonce: &str,
    ) -> DbResult<()>;

    /// Update a document's reliability assessment fields.
    async fn update_document_reliability(
        &self,
        id: &str,
        source_url: Option<&str>,
        classification: Option<&str>,
        score: Option<f32>,
        assessment_json: Option<&str>,
    ) -> DbResult<Document>;

    // -- P2P peer-write review (p2p-no-per-doc-authz) --
    /// Mark a document as overwritten by a paired peer's sync, preserving the
    /// prior local version's commit id for one-click restore. The change is
    /// surfaced for review on next open instead of silently replacing content.
    async fn set_document_peer_review(
        &self,
        doc_id: &str,
        peer: &str,
        prior_commit: Option<&str>,
    ) -> DbResult<()>;
    /// Attach the async LLM audit verdict to a pending peer-review.
    async fn set_document_peer_review_assessment(
        &self,
        doc_id: &str,
        assessment_json: &str,
    ) -> DbResult<()>;
    /// Clear the peer-review flag once the user has reviewed the change.
    async fn clear_document_peer_review(&self, doc_id: &str) -> DbResult<()>;
    /// Documents with an unreviewed peer change, for the review queue.
    async fn list_documents_pending_peer_review(&self) -> DbResult<Vec<Document>>;

    // -- Row shadow-recovery (p2p-no-per-doc-authz; rows have no commit history) --
    /// Preserve the pre-overwrite copy of a row before a paired peer's sync
    /// replaces it. `prior_ciphertext`/`prior_nonce` are the serialized prior
    /// record, already AEAD-sealed by the sync layer (never plaintext at rest).
    /// Returns the recovery row id.
    async fn stash_row_recovery(
        &self,
        row_id: &str,
        table: &str,
        prior_ciphertext: &str,
        prior_nonce: &str,
        peer: &str,
    ) -> DbResult<String>;
    /// Attach the async LLM audit verdict to a pending row recovery.
    async fn set_row_recovery_assessment(
        &self,
        recovery_id: &str,
        assessment_json: &str,
    ) -> DbResult<()>;
    /// Row recoveries awaiting review, newest first.
    async fn list_pending_row_recoveries(&self) -> DbResult<Vec<RowRecovery>>;
    /// Fetch one recovery (e.g. to re-apply the prior value on restore).
    async fn get_row_recovery(&self, recovery_id: &str) -> DbResult<RowRecovery>;
    /// Mark a recovery reviewed (the user restored or accepted the change).
    async fn resolve_row_recovery(&self, recovery_id: &str) -> DbResult<()>;

    // -- Threads ---

    async fn create_thread(&self, thread: Thread) -> DbResult<Thread>;
    async fn get_thread(&self, id: &str) -> DbResult<Thread>;
    async fn list_threads(&self) -> DbResult<Vec<Thread>>;
    async fn update_thread(
        &self,
        id: &str,
        name: Option<&str>,
        description: Option<&str>,
    ) -> DbResult<Thread>;
    async fn delete_thread(&self, id: &str) -> DbResult<()>;

    /// Find a thread by name (case-insensitive substring match). Returns first match.
    /// On `EncryptedGraphDB`, tokenizes + hashes the name and delegates to
    /// `find_thread_by_name_token_hashes`.
    async fn find_thread_by_name(&self, name: &str) -> DbResult<Option<Thread>>;

    /// Blind-index lookup over `thread.name_token_hashes` (CONTAINSALL).
    /// Returns first matching active thread, or None.
    async fn find_thread_by_name_token_hashes(
        &self,
        hashes: &[String],
    ) -> DbResult<Option<Thread>>;

    /// Every live thread the name lookup offers as a candidate for `name`:
    /// all of them, not one (v0.0.12 item 6, A1). On `EncryptedGraphDB` the
    /// candidates come from the blind index (every thread whose name tokens
    /// include the name's), decrypted; on a plaintext store, every live
    /// thread whose name contains `name` ignoring case. Candidates are not
    /// matches: [`crate::resolve_thread_name`] compares their names.
    ///
    /// The default reads every live thread (correct on any plaintext store);
    /// stores with an index override it.
    async fn thread_name_candidates(&self, name: &str) -> DbResult<Vec<Thread>> {
        let needle = name.trim().to_lowercase();
        Ok(self
            .list_threads()
            .await?
            .into_iter()
            .filter(|t| t.deleted_at.is_none() && t.name.to_lowercase().contains(&needle))
            .collect())
    }

    /// Blind-index candidates over `thread.name_token_hashes` (CONTAINSALL):
    /// every live thread that carries all of `hashes`, with no limit.
    async fn thread_name_candidates_by_token_hashes(&self, hashes: &[String]) -> DbResult<Vec<Thread>> {
        if hashes.is_empty() {
            return Ok(vec![]);
        }
        Ok(self
            .list_threads()
            .await?
            .into_iter()
            .filter(|t| t.deleted_at.is_none() && hashes.iter().all(|h| t.name_token_hashes.contains(h)))
            .collect())
    }

    /// Internal setter used by `EncryptedGraphDB` after `create_thread` /
    /// `update_thread`. Writes encrypted name + description and name token hashes.
    async fn set_thread_encryption(
        &self,
        id: &str,
        name_ciphertext: &str,
        name_nonce: &str,
        description_ciphertext: &str,
        description_nonce: &str,
        name_token_hashes: &[String],
    ) -> DbResult<()>;

    async fn move_document_to_thread(
        &self,
        doc_id: &str,
        new_thread_id: &str,
    ) -> DbResult<Document>;

    // -- Relationships ---

    async fn create_relationship(
        &self,
        from_id: &str,
        to_id: &str,
        relation_type: RelationType,
        strength: f32,
    ) -> DbResult<RelatedTo>;

    /// List edges where this document is the source (outgoing).
    async fn list_outgoing_relationships(&self, doc_id: &str) -> DbResult<Vec<RelatedTo>>;

    /// List edges where this document is the target (incoming / backlinks).
    async fn list_incoming_relationships(&self, doc_id: &str) -> DbResult<Vec<RelatedTo>>;

    /// List all relationships in the database.
    async fn list_all_relationships(&self) -> DbResult<Vec<RelatedTo>>;

    /// Traverse the graph from a document, returning connected documents up to `depth` hops.
    async fn traverse(&self, doc_id: &str, depth: u32, limit: u32) -> DbResult<Vec<Document>>;

    // -- Suggested Links (AI-created, separate from user relationships) ---

    /// Create an AI-suggested link between two documents.
    async fn create_suggested_link(
        &self,
        from_id: &str,
        to_id: &str,
        relation_type: RelationType,
        strength: f32,
        rationale: &str,
        source: SuggestionSource,
    ) -> DbResult<SuggestedLink>;

    /// List all pending (unresolved) suggested links, except those from or to
    /// a document in the trash (C-DOC G13: a trashed document leaves the
    /// pending suggestions until it is restored; the links themselves are kept).
    async fn list_pending_suggestions(&self) -> DbResult<Vec<SuggestedLink>>;

    /// List all suggested links for a specific document (any status).
    async fn list_suggestions_for_document(&self, doc_id: &str) -> DbResult<Vec<SuggestedLink>>;

    /// Resolve a suggestion: Accepted promotes to a real `related_to` edge,
    /// Dismissed marks it as rejected. Both set `resolved_at`.
    async fn resolve_suggestion(
        &self,
        id: &str,
        status: SuggestionStatus,
    ) -> DbResult<SuggestedLink>;

    /// Check if a suggestion already exists for this document pair (any status, bidirectional).
    async fn suggestion_exists(&self, from_id: &str, to_id: &str) -> DbResult<bool>;

    // -- Adopt ---

    /// Mark a document as owned (adopt external content).
    async fn adopt_document(&self, id: &str) -> DbResult<Document>;

    // -- Thread merge/split ---

    /// Merge source thread into target: move all docs from source to target, soft-delete source.
    async fn merge_threads(&self, target_id: &str, source_id: &str) -> DbResult<()>;

    /// Split specified docs out of a thread into a new thread with the given name.
    async fn split_thread(
        &self,
        thread_id: &str,
        doc_ids: &[String],
        new_name: &str,
    ) -> DbResult<Thread>;

    // -- Soft delete ---

    /// Mark a document as deleted (soft delete). Sets deleted_at timestamp.
    async fn soft_delete_document(&self, id: &str) -> DbResult<()>;

    /// Restore a soft-deleted document (clear deleted_at).
    async fn restore_soft_deleted_document(&self, id: &str) -> DbResult<Document>;

    /// Mark a thread as deleted (soft delete). Sets deleted_at timestamp.
    async fn soft_delete_thread(&self, id: &str) -> DbResult<()>;

    /// Restore a soft-deleted thread (clear deleted_at).
    async fn restore_soft_deleted_thread(&self, id: &str) -> DbResult<Thread>;

    /// Permanently remove records whose deleted_at is older than `max_age`.
    async fn purge_deleted(&self, max_age: std::time::Duration) -> DbResult<u64>;

    // -- Version control ---

    /// Snapshot a single document into a commit, linked to its parent commit.
    async fn commit_document(&self, doc_id: &str, message: &str) -> DbResult<Commit>;

    /// List commits for a specific document, most recent first.
    async fn list_document_commits(&self, doc_id: &str) -> DbResult<Vec<Commit>>;

    /// Get a single commit by ID.
    async fn get_commit(&self, commit_id: &str) -> DbResult<Commit>;

    /// Restore a document to a previous commit's snapshot.
    async fn restore_document(&self, doc_id: &str, commit_id: &str) -> DbResult<Document>;

    /// Write a commit's snapshot back into the document WITHOUT recording a
    /// commit. The building block of `restore_document` for a decorating
    /// layer that must create the restore commit itself — the encrypted layer
    /// does, so the restore commit carries its MAC like every other commit
    /// (lot 0.11). Callers that want a restore call `restore_document`.
    async fn restore_document_state(&self, doc_id: &str, commit_id: &str) -> DbResult<Document>;

    /// AUTOCOMMIT-001: store the tamper-evidence MAC on a commit row.
    async fn set_commit_signature(&self, commit_id: &str, signature: &str) -> DbResult<()>;

    // -- Milestones ---

    /// Create a milestone on a thread's timeline.
    async fn create_milestone(&self, milestone: Milestone) -> DbResult<Milestone>;

    /// List milestones for a thread, most recent first.
    async fn list_milestones(&self, thread_id: &str) -> DbResult<Vec<Milestone>>;

    /// List all milestones across all threads, most recent first.
    async fn list_all_milestones(&self) -> DbResult<Vec<Milestone>>;

    /// Delete a milestone by ID.
    async fn delete_milestone(&self, id: &str) -> DbResult<()>;

    // -- Contacts ---

    /// Create a new contact.
    async fn create_contact(&self, contact: Contact) -> DbResult<Contact>;

    /// Get a contact by ID.
    async fn get_contact(&self, id: &str) -> DbResult<Contact>;

    /// List all contacts (excludes soft-deleted).
    async fn list_contacts(&self) -> DbResult<Vec<Contact>>;

    /// Update a contact's name, notes, or avatar.
    async fn update_contact(
        &self,
        id: &str,
        name: Option<&str>,
        notes: Option<&str>,
        avatar: Option<&str>,
    ) -> DbResult<Contact>;

    /// Hard-delete a contact.
    async fn delete_contact(&self, id: &str) -> DbResult<()>;

    /// Internal setter for the encrypted `name` field on Contact. Writes
    /// ciphertext and the paired nonce; leaves `notes` and its nonce untouched.
    async fn set_contact_name_encryption(
        &self,
        id: &str,
        name_ciphertext: &str,
        name_nonce: &str,
    ) -> DbResult<()>;

    /// Internal setter for the encrypted `notes` field on Contact. Writes
    /// ciphertext and the paired `encryption_nonce`. Fixes a pre-Phase-2b path
    /// where notes ciphertext landed in the row but the nonce never did
    /// (`update_contact` doesn't write `encryption_nonce`), so subsequent
    /// reads returned ciphertext as plaintext.
    async fn set_contact_notes_encryption(
        &self,
        id: &str,
        notes_ciphertext: &str,
        notes_nonce: &str,
    ) -> DbResult<()>;

    /// ATREST-002: persist the contact's addresses as an encrypted blob,
    /// clearing the plaintext `addresses` field on disk.
    async fn set_contact_addresses_encryption(
        &self,
        id: &str,
        addresses_ciphertext: &str,
        addresses_nonce: &str,
    ) -> DbResult<()>;

    /// Soft-delete a contact.
    async fn soft_delete_contact(&self, id: &str) -> DbResult<()>;

    /// Find a contact by channel address.
    async fn find_contact_by_address(&self, address: &str) -> DbResult<Option<Contact>>;

    /// Add an address to an existing contact.
    async fn add_contact_address(
        &self,
        contact_id: &str,
        address: crate::schema::ChannelAddress,
    ) -> DbResult<Contact>;

    // -- Messages ---

    /// Create a new message.
    async fn create_message(&self, message: Message) -> DbResult<Message>;

    /// Get a message by ID.
    async fn get_message(&self, id: &str) -> DbResult<Message>;

    /// List messages in a conversation, ordered by sent_at descending.
    /// `before` enables cursor-based pagination (messages sent before this time).
    /// `limit` caps the result count.
    async fn list_messages(
        &self,
        conversation_id: &str,
        before: Option<DateTime<Utc>>,
        limit: u32,
    ) -> DbResult<Vec<Message>>;

    /// Update a message's read status.
    async fn update_message_read_status(
        &self,
        id: &str,
        status: ReadStatus,
    ) -> DbResult<Message>;

    /// Hard-delete a message.
    async fn delete_message(&self, id: &str) -> DbResult<()>;

    /// List all messages across all conversations, ordered by sent_at descending.
    async fn list_all_messages(&self) -> DbResult<Vec<Message>>;

    /// List messages within a time range, ordered by sent_at descending.
    async fn list_messages_in_time_range(
        &self,
        after: DateTime<Utc>,
        before: DateTime<Utc>,
        limit: u32,
    ) -> DbResult<Vec<Message>>;

    /// Search messages by body or subject text.
    ///
    /// On an `EncryptedGraphDB`, this tokenizes the query, hashes the tokens
    /// against the per-DB index key, and delegates to
    /// `search_messages_by_token_hashes` on the inner DB. On a raw `SurrealGraphDB`
    /// it does a plaintext CONTAINS query against body/subject (used for tests
    /// against unencrypted DBs and for any inner DB whose data is still plaintext).
    async fn search_messages(&self, query: &str) -> DbResult<Vec<Message>>;

    /// Search messages by precomputed blind-index token hashes (CONTAINSALL semantics).
    ///
    /// All supplied hashes must be present in a row's `body_token_hashes` for it
    /// to match. An empty `hashes` slice matches nothing (callers should short-circuit).
    async fn search_messages_by_token_hashes(
        &self,
        hashes: &[String],
    ) -> DbResult<Vec<Message>>;

    /// Exact lookup on `message.external_id` (backed by `idx_message_external`).
    /// This is the dedup primitive for channel sync — token-search dedup can
    /// both miss duplicates and falsely match unrelated messages.
    async fn find_message_by_external_id(
        &self,
        external_id: &str,
    ) -> DbResult<Option<Message>>;

    /// Internal setter used by `EncryptedGraphDB` to write back the ciphertext
    /// fields after a message is created. Updates body, subject, body_html and
    /// their nonces, plus the body_token_hashes index array. The id-passed-in
    /// must already exist in the DB. Not intended to be called by application
    /// code — use `create_message` / `EncryptedGraphDB::create_message`.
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
    ) -> DbResult<()>;

    // -- Conversations ---

    /// Create a new conversation.
    async fn create_conversation(&self, conversation: Conversation) -> DbResult<Conversation>;

    /// Internal setter for the encrypted `title` field on Conversation.
    async fn set_conversation_title_encryption(
        &self,
        id: &str,
        title_ciphertext: &str,
        title_nonce: &str,
    ) -> DbResult<()>;

    /// Get a conversation by ID.
    async fn get_conversation(&self, id: &str) -> DbResult<Conversation>;

    /// List conversations, optionally filtered by channel type.
    async fn list_conversations(
        &self,
        channel: Option<&ChannelType>,
    ) -> DbResult<Vec<Conversation>>;

    /// Update a conversation's unread count.
    async fn update_conversation_unread(
        &self,
        id: &str,
        unread_count: u32,
    ) -> DbResult<Conversation>;

    /// Update a conversation's last_message_at timestamp.
    async fn update_conversation_last_message_at(
        &self,
        id: &str,
        at: DateTime<Utc>,
    ) -> DbResult<Conversation>;

    /// Hard-delete a conversation.
    async fn delete_conversation(&self, id: &str) -> DbResult<()>;

    /// Link a conversation to a thread.
    async fn link_conversation_to_thread(
        &self,
        conversation_id: &str,
        thread_id: &str,
    ) -> DbResult<Conversation>;

    // -- Entities (PII management) ---

    /// Create a new business / personal entity. Used by the PII pipeline
    /// to write disambiguator-proposed entities (`is_owned == false`)
    /// and by the dashboard's "new entity" flow (`is_owned == true`).
    async fn create_entity(&self, entity: Entity) -> DbResult<Entity>;

    /// List all entities (excludes soft-deleted), ordered by name.
    async fn list_entities(&self) -> DbResult<Vec<Entity>>;

    // -- PII Records ---

    /// Insert a new PiiRecord. Discovered findings (`stored_secret == false`)
    /// arrive here from the ingest pipeline; vault entries
    /// (`stored_secret == true`) arrive from the dashboard "new secret" flow.
    async fn create_pii_record(&self, record: PiiRecord) -> DbResult<PiiRecord>;

    /// Fetch a `PiiRecord` by ID. The returned record's `value_encrypted`
    /// is still ciphertext — callers decrypt via `EncryptedBlob` and the
    /// `DeviceKey`. Used by the resolution API (step 5) when expanding
    /// `[pii:<record_id>]` tokens.
    async fn get_pii_record(&self, id: &str) -> DbResult<PiiRecord>;

    /// List PiiRecords with optional filters. Excludes soft-deleted
    /// records. Order: most-recently-discovered first.
    ///
    /// All filter args are AND-combined: passing `entity_id = Some(...)`,
    /// `review_state = Some(Confirmed)`, `stored_secret = Some(false)`
    /// returns confirmed discovered findings for that entity.
    async fn list_pii_records(
        &self,
        entity_id: Option<&str>,
        review_state: Option<ReviewState>,
        stored_secret: Option<bool>,
    ) -> DbResult<Vec<PiiRecord>>;

    /// Set a record's `review_state`. Used by the dashboard's review
    /// queue when the user confirms or dismisses an Unreviewed finding.
    async fn update_pii_record_review_state(
        &self,
        id: &str,
        review_state: ReviewState,
    ) -> DbResult<()>;

    /// C-SWEEP SW5 (spec ch. 09): sets a record's `review_state` and its
    /// `review_stamp` in one statement: her review's gesture, or a review
    /// received by sync. The default refuses, so test stubs keep compiling;
    /// the real backends implement it.
    async fn update_pii_record_review(
        &self,
        id: &str,
        review_state: ReviewState,
        review_stamp: Option<&str>,
    ) -> DbResult<()> {
        let _ = (id, review_state, review_stamp);
        Err(DbError::Query("update_pii_record_review: not supported by this store".into()))
    }

    /// Replace a PiiRecord's encrypted value + nonce in place. Used by
    /// the v0.0.4 → v0.0.5 migration to re-encrypt vault entries from
    /// the per-device DeviceKey to the user-scoped AccountKey, and by
    /// any future re-key flow. Other fields are untouched.
    async fn update_pii_record_value(
        &self,
        id: &str,
        value_encrypted: &str,
        value_nonce: &str,
    ) -> DbResult<()>;

    /// Soft-delete a PiiRecord. Sets `deleted_at` so the record falls
    /// out of `list_pii_records` but remains in the DB for audit / undo.
    /// Used by the dashboard's redact (L5) action.
    async fn soft_delete_pii_record(&self, id: &str) -> DbResult<()>;

    // -- Entity reads ---

    /// Fetch an `Entity` by ID.
    async fn get_entity(&self, id: &str) -> DbResult<Entity>;

    /// Replace an entity's mutable fields in place (name, kind, domains,
    /// contact_ids, notes, is_owned, deleted_at) and bump `modified_at`.
    /// Used by P2P sync to apply a remote last-writer-wins update, and by
    /// the dashboard's entity-edit flow. `None` args leave that field as-is.
    #[allow(clippy::too_many_arguments)]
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
    ) -> DbResult<Entity>;

    // -- Share Records (PII sharing ledger) ---

    /// Insert a new `ShareRecord` documenting that a `PiiRecord` was
    /// disclosed to an `Entity` at a moment in time. Always outbound;
    /// receiving PII isn't tracked here.
    async fn create_share_record(&self, record: ShareRecord) -> DbResult<ShareRecord>;

    /// Internal setter for the encrypted `via_url` field on ShareRecord.
    /// No-op when `via_url` was None at create time (nothing to encrypt).
    async fn set_share_record_via_url_encryption(
        &self,
        id: &str,
        via_url_ciphertext: &str,
        via_url_nonce: &str,
    ) -> DbResult<()>;

    /// Internal setter for the encrypted `to_address` field on ShareRecord (ch. 13, C-SEND SN8).
    /// A store that seals nothing never needs it.
    async fn set_share_record_to_address_encryption(
        &self,
        _id: &str,
        _to_address_ciphertext: &str,
        _to_address_nonce: &str,
    ) -> DbResult<()> {
        Err(DbError::Query("this store does not seal a share record's address".into()))
    }

    /// List share records where `to_entity_id == entity_id`. Used by
    /// the dashboard's Shared tab on the entity-detail panel. Order:
    /// most-recently-shared first.
    async fn list_share_records_for_entity(
        &self,
        entity_id: &str,
    ) -> DbResult<Vec<ShareRecord>>;

    /// Return every share record (across all entities). Used by the
    /// cross-device sync engine to build the share-ledger manifest;
    /// share records are append-only so the full list isn't pruned.
    async fn list_all_share_records(&self) -> DbResult<Vec<ShareRecord>>;

    /// Fetch a single share record by ID. Used by the sync engine when
    /// a remote peer requests specific share records via `GetRows`.
    async fn get_share_record(&self, id: &str) -> DbResult<ShareRecord>;

    /// Replace a record's `sources` list. Used by the ingest hook after
    /// canonical-body substitution to update spans from indexed
    /// placeholders to the post-substitution placeholder spans.
    async fn update_pii_record_sources(
        &self,
        id: &str,
        sources: Vec<SourceRef>,
    ) -> DbResult<()>;

    /// Set `last_revealed_at` on a PiiRecord. Called by the resolution
    /// API every time the user reveals a value (L3 Modify), so the
    /// dashboard can show "this PII was last viewed N hours ago".
    async fn update_pii_record_revealed_at(
        &self,
        id: &str,
        last_revealed_at: chrono::DateTime<Utc>,
    ) -> DbResult<()>;

    /// Set the PII-pipeline-managed fields on a Document: encrypted raw
    /// body + nonce, plus the scan timestamp. Caller is responsible for
    /// updating `content` separately (via `update_document`) since the
    /// ingest hook returns the canonical body for the same write path.
    async fn update_document_pii_fields(
        &self,
        id: &str,
        body_raw_encrypted: Option<&str>,
        body_raw_nonce: Option<&str>,
        pii_scanned_at: Option<chrono::DateTime<Utc>>,
    ) -> DbResult<()>;

    /// Replace a Message's `body` (and optionally `body_html`) — used
    /// after PII ingest to rewrite the body in canonical form with
    /// `[pii:<record_id>]` tokens. There is no general-purpose
    /// `update_message` method because the body is the only field we
    /// rewrite post-ingest; everything else is set at create time.
    async fn update_message_body(
        &self,
        id: &str,
        body: &str,
        body_html: Option<&str>,
    ) -> DbResult<()>;

    /// Set the PII-pipeline-managed fields on a Message: encrypted raw
    /// body + nonce, plus the scan timestamp. Mirrors
    /// `update_document_pii_fields` for the Message table.
    async fn update_message_pii_fields(
        &self,
        id: &str,
        body_raw_encrypted: Option<&str>,
        body_raw_nonce: Option<&str>,
        pii_scanned_at: Option<chrono::DateTime<Utc>>,
    ) -> DbResult<()>;

    /// Set the PII-pipeline-managed fields on a Contact. Contact has no
    /// `body_raw_encrypted` (notes are already encrypted via the per-doc
    /// key by `EncryptedGraphDB`); only `pii_scanned_at` is set here.
    /// Caller uses the existing `update_contact` method to rewrite
    /// `notes` with canonical-form tokens.
    async fn update_contact_pii_fields(
        &self,
        id: &str,
        pii_scanned_at: Option<chrono::DateTime<Utc>>,
    ) -> DbResult<()>;

    // -- Id-preserving inserts for P2P sync (P2) ---
    //
    // Every synced row must land on the receiving device **under its origin
    // id** (same contract as `create_document_with_id`), otherwise the next
    // manifest exchange sees the remote id as still-missing and re-fetches
    // it forever, duplicating the row on every sync round. All are
    // idempotent: `Ok(false)` if a row with that id already exists,
    // `Ok(true)` if newly inserted. The row's `id` must be set.

    async fn create_thread_with_id(&self, thread: Thread) -> DbResult<bool>;
    async fn create_entity_with_id(&self, entity: Entity) -> DbResult<bool>;
    async fn create_pii_record_with_id(&self, record: PiiRecord) -> DbResult<bool>;
    async fn create_share_record_with_id(&self, record: ShareRecord) -> DbResult<bool>;
    async fn create_contact_with_id(&self, contact: Contact) -> DbResult<bool>;
    async fn create_message_with_id(&self, message: Message) -> DbResult<bool>;
    async fn create_conversation_with_id(&self, conversation: Conversation) -> DbResult<bool>;
    async fn create_milestone_with_id(&self, milestone: Milestone) -> DbResult<bool>;

    /// Insert a relationship edge under its origin id, with `in_`/`out`
    /// preserved so graph traversal keeps working on the receiving device.
    async fn create_relationship_with_id(&self, rel: RelatedTo) -> DbResult<bool>;

    /// Insert a suggested-link edge under its origin id (full record,
    /// including status/rationale/resolved_at — unlike
    /// `create_suggested_link`, which mints a fresh pending suggestion).
    async fn create_suggested_link_with_id(&self, link: SuggestedLink) -> DbResult<bool>;

    // -- Per-row reads + raw status setter for P2P sync (P2) ---

    /// Fetch a milestone by raw id (`milestone:key`).
    async fn get_milestone(&self, id: &str) -> DbResult<Milestone>;

    /// Fetch a relationship edge by raw id (`related_to:key`).
    async fn get_relationship(&self, id: &str) -> DbResult<RelatedTo>;

    /// Fetch a suggested link by raw id (`suggested_link:key`).
    async fn get_suggested_link(&self, id: &str) -> DbResult<SuggestedLink>;

    /// Every suggested link regardless of status. Used by the sync engine
    /// to build the manifest (status changes must propagate, so resolved
    /// links can't be filtered out the way `list_pending_suggestions` does).
    async fn list_all_suggested_links(&self) -> DbResult<Vec<SuggestedLink>>;

    /// Set a suggested link's status + resolved_at WITHOUT the
    /// `resolve_suggestion` side effect of promoting an accepted link to a
    /// `related_to` edge. P2P sync applies remote status changes through
    /// this — the promoted edge syncs separately as its own row, so
    /// re-promoting here would duplicate it. Takes a raw id
    /// (`suggested_link:key`).
    async fn set_suggested_link_status(
        &self,
        id: &str,
        status: SuggestionStatus,
        resolved_at: Option<DateTime<Utc>>,
    ) -> DbResult<()>;

    // -- Sync-scope lists: tombstones INCLUDED (v0.0.9 H-p2p1) --
    //
    // The regular list_* methods hide soft-deleted rows (correct for the UI).
    // The sync layer must see them: a deleted row omitted from the manifest
    // looks merely absent, so a peer that still holds it live re-pushes it
    // and resurrects deleted data — including deleted PII. Default impls
    // fall back to the filtered lists so test stubs keep compiling; every
    // real backend overrides them.

    async fn list_documents_including_deleted(&self) -> DbResult<Vec<Document>> {
        self.list_documents(None).await
    }
    async fn list_threads_including_deleted(&self) -> DbResult<Vec<Thread>> {
        self.list_threads().await
    }

    // FC3 (spec ch. 03; v0.0.13, item 9): the remembered answers to « which
    // one? », in table `thread_choice`. Signatures named by item 9's
    // implementer (2026-11-18), declared by the test author; the bodies are
    // the implementer's (these defaults are not an implementation).

    /// Keeps `choice`, replacing any earlier one for that name.
    async fn remember_thread_choice(&self, choice: &crate::schema::ThreadChoice) -> DbResult<()> {
        let _ = choice;
        unimplemented!("GraphDB::remember_thread_choice")
    }
    /// The choice kept for `name` (any case and surrounding spaces), if any.
    async fn thread_choice(&self, name: &str) -> DbResult<Option<crate::schema::ThreadChoice>> {
        let _ = name;
        unimplemented!("GraphDB::thread_choice")
    }
    /// Forgets the choice kept for `name`, if any.
    async fn forget_thread_choice(&self, name: &str) -> DbResult<()> {
        let _ = name;
        unimplemented!("GraphDB::forget_thread_choice")
    }
    /// For tests of FC3: the rows of table `thread_choice` as stored. On the
    /// plain store, what was written; through the encrypted layer it need not
    /// be implemented.
    async fn list_thread_choices_raw(&self) -> DbResult<Vec<serde_json::Value>> {
        unimplemented!("GraphDB::list_thread_choices_raw")
    }
    async fn list_entities_including_deleted(&self) -> DbResult<Vec<Entity>> {
        self.list_entities().await
    }
    async fn list_pii_records_including_deleted(&self) -> DbResult<Vec<PiiRecord>> {
        self.list_pii_records(None, None, None).await
    }
    async fn list_contacts_including_deleted(&self) -> DbResult<Vec<Contact>> {
        self.list_contacts().await
    }
    async fn list_messages_including_deleted(&self) -> DbResult<Vec<Message>> {
        self.list_all_messages().await
    }
    async fn list_conversations_including_deleted(&self) -> DbResult<Vec<Conversation>> {
        self.list_conversations(None).await
    }

    // -- Document service support (C-DOC, lot 2b) --
    //
    // What the document service (`sovereign-docs`) needs that the methods
    // above cannot give: a write that lands whole, a commit inserted fully
    // formed (signed) in one statement, the pieces of a purge, and the purge
    // marker. Defaults refuse, so test stubs keep compiling; the real
    // backends (Surreal, Encrypted, Layered) implement them.

    /// Writes the `Some` fields of `patch` to document `id` **in one
    /// statement**: all of them land or none does. `NotFound` if there is no
    /// such row (never creates one).
    async fn update_document_fields(&self, id: &str, patch: DocumentPatch) -> DbResult<()> {
        let _ = (id, patch);
        Err(DbError::Query("update_document_fields: not supported by this store".into()))
    }

    /// Inserts a commit exactly as given (snapshot, parent, message, time,
    /// signature) in one statement, under a fresh id. Unlike
    /// `commit_document` it neither reads the document nor moves its
    /// `head_commit`: the caller does that with the document write.
    async fn insert_commit(&self, commit: Commit) -> DbResult<Commit> {
        let _ = commit;
        Err(DbError::Query("insert_commit: not supported by this store".into()))
    }

    /// Hard-deletes every commit of a document. Returns how many.
    async fn delete_document_commits(&self, doc_id: &str) -> DbResult<u64> {
        let _ = doc_id;
        Err(DbError::Query("delete_document_commits: not supported by this store".into()))
    }

    /// Hard-deletes every `related_to` edge from or to a document. Returns how many.
    async fn delete_document_relationships(&self, doc_id: &str) -> DbResult<u64> {
        let _ = doc_id;
        Err(DbError::Query("delete_document_relationships: not supported by this store".into()))
    }

    /// Hard-deletes every suggested link from or to a document, any status.
    /// Returns how many.
    async fn delete_document_suggested_links(&self, doc_id: &str) -> DbResult<u64> {
        let _ = doc_id;
        Err(DbError::Query("delete_document_suggested_links: not supported by this store".into()))
    }

    /// Hard-deletes a personal-data record (a purge removing a discovered
    /// record left with no source). Unlike `soft_delete_pii_record`, nothing
    /// remains.
    async fn delete_pii_record(&self, id: &str) -> DbResult<()> {
        let _ = id;
        Err(DbError::Query("delete_pii_record: not supported by this store".into()))
    }

    /// Writes (creates or replaces) the purge marker of `marker.document_id`.
    async fn set_purge_marker(&self, marker: PurgeMarker) -> DbResult<()> {
        let _ = marker;
        Err(DbError::Query("set_purge_marker: not supported by this store".into()))
    }

    /// The purge marker of a document id, if it was purged (or is being purged).
    async fn get_purge_marker(&self, document_id: &str) -> DbResult<Option<PurgeMarker>> {
        let _ = document_id;
        Err(DbError::Query("get_purge_marker: not supported by this store".into()))
    }

    /// Every purge marker.
    async fn list_purge_markers(&self) -> DbResult<Vec<PurgeMarker>> {
        Err(DbError::Query("list_purge_markers: not supported by this store".into()))
    }

    // -- The store's own records (C-DOC adoption step 6) --
    //
    // A small named value kept **in this store**, about this store: the
    // one-time migration's completion record (its counts and whether its
    // notice was shown, `sovereign-docs/src/unlock_migration.rs`). It lives
    // in the persona's store, so each persona has its own and nothing outside
    // the store says which persona it is (M5). It never syncs and is never
    // backed up: it describes this copy of the store, not its documents.
    // `key` is lowercase ASCII letters, digits and `_`.

    /// The value recorded under `key`, if any.
    async fn get_store_record(&self, key: &str) -> DbResult<Option<String>> {
        let _ = key;
        Err(DbError::Query("get_store_record: not supported by this store".into()))
    }

    /// Records `value` under `key`, replacing any earlier value, in one
    /// statement.
    async fn put_store_record(&self, key: &str, value: &str) -> DbResult<()> {
        let _ = (key, value);
        Err(DbError::Query("put_store_record: not supported by this store".into()))
    }

    /// Internal setter for a **sealed** store record (M8): the encrypted layer
    /// stores the value's ciphertext and its nonce, replacing any earlier
    /// value, in one statement. Below that layer the row holds no readable
    /// value.
    async fn put_store_record_sealed(&self, key: &str, ciphertext: &str, nonce: &str) -> DbResult<()> {
        let _ = (key, ciphertext, nonce);
        Err(DbError::Query("put_store_record_sealed: not supported by this store".into()))
    }

    /// The row of a store record as stored: its value (the ciphertext when
    /// sealed) and the nonce, `None` for a value written in clear.
    async fn get_store_record_sealed(&self, key: &str) -> DbResult<Option<(String, Option<String>)>> {
        let _ = key;
        Err(DbError::Query("get_store_record_sealed: not supported by this store".into()))
    }

    // -- The person's mail additions (spec ch. 13, C-COMMS, CM15) --
    //
    // One row per addition, `mail_addition:<hash>`, the hash the mail crate's. Device sync carries
    // them; an undone addition is a tombstone. Stores that do not keep them list none.

    /// Writes the addition `id` whole as given (its value, its time, its deleted state), replacing
    /// any earlier row; `row.id` is not read.
    async fn put_mail_addition(&self, id: &str, row: MailAddition) -> DbResult<()> {
        let _ = (id, row);
        Err(DbError::Query("put_mail_addition: not supported by this store".into()))
    }

    /// The addition `id`, its value readable.
    async fn get_mail_addition(&self, id: &str) -> DbResult<MailAddition> {
        Err(DbError::NotFound(id.to_string()))
    }

    /// Every addition, the undone ones included, their values readable.
    async fn list_mail_additions_including_deleted(&self) -> DbResult<Vec<MailAddition>> {
        Ok(Vec::new())
    }

    // -- The one thread-write path (THREAD-sync S1) --

    /// Writes thread `thread.id`'s whole record as given — name, description,
    /// times, deleted state, stamp — replacing the record if there is one,
    /// creating it under that id if not. Only the document service's thread
    /// path (`sovereign-docs/src/threads.rs`) calls it: every thread write
    /// there is stamped. On `EncryptedGraphDB` the name and description are
    /// given in clear and sealed (an empty field is stored empty, with no
    /// nonce and no blind index: a thread marker keeps no name on disk).
    ///
    /// The default composes the existing writers (delete, then an
    /// id-preserving insert), so a store that forwards only those keeps
    /// working; the real backends replace the record in one statement.
    async fn put_thread(&self, thread: Thread) -> DbResult<()> {
        let id = thread
            .id_string()
            .ok_or_else(|| DbError::Query("put_thread: id unset".into()))?;
        match self.get_thread(&id).await {
            Ok(_) => self.delete_thread(&id).await?,
            Err(DbError::NotFound(_)) => {}
            Err(e) => return Err(e),
        }
        if self.create_thread_with_id(thread).await? {
            Ok(())
        } else {
            Err(DbError::Query(format!("put_thread: {id} could not be written")))
        }
    }

    // -- Row semantics sync needs (C-WIRE guarantee 15) --

    /// Replace a conversation's title (sync applies a peer's title change;
    /// a restore puts a previous title back). Encrypted at rest under the
    /// encrypted layer.
    async fn update_conversation_title(&self, id: &str, title: &str) -> DbResult<()> {
        let _ = (id, title);
        Err(DbError::Query("update_conversation_title: not supported by this store".into()))
    }

    /// Remove one address (by channel and address) from a contact. A missing
    /// address is not an error. Returns the contact as it is after.
    async fn remove_contact_address(
        &self,
        contact_id: &str,
        channel: ChannelType,
        address: &str,
    ) -> DbResult<Contact> {
        let _ = (contact_id, channel, address);
        Err(DbError::Query("remove_contact_address: not supported by this store".into()))
    }
}
