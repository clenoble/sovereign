use async_trait::async_trait;
use chrono::{DateTime, Utc};
use surrealdb::engine::local::{Db, Mem};
#[cfg(feature = "rocksdb")]
use surrealdb::engine::local::RocksDb;
#[cfg(all(feature = "surrealkv", not(feature = "rocksdb")))]
use surrealdb::engine::local::SurrealKv;
use surrealdb::sql::Thing;
use surrealdb::Surreal;

use crate::error::{DbError, DbResult};
use crate::schema::{
    ChannelType, Commit, Contact, Conversation, Document, DocumentPatch, DocumentSnapshot,
    Entity, EntityKind, MailAddition, Message, Milestone, PiiRecord, ReadStatus, RelatedTo, RelationType,
    PurgeMarker, ReviewState, RowRecovery, ShareRecord, SourceRef, SuggestedLink,
    SuggestionSource, SuggestionStatus, Thread,
};
use crate::traits::GraphDB;

/// Storage mode for SurrealDB
pub enum StorageMode {
    Memory,
    Persistent(String),
}

/// SurrealDB implementation of the GraphDB trait
pub struct SurrealGraphDB {
    db: Surreal<Db>,
}

impl SurrealGraphDB {
    /// Create a new SurrealGraphDB with the given storage mode.
    ///
    /// Backend selection priority for `StorageMode::Persistent`:
    /// 1. `rocksdb` feature on  → RocksDB (desktop default; mature LSM engine).
    /// 2. `surrealkv` feature on (and rocksdb off) → SurrealKV (mobile;
    ///    pure-Rust, no native deps, cross-compiles to Android trivially).
    /// 3. Neither feature on → falls back to in-memory with a stderr warning.
    ///    This is only hit by misconfigured builds.
    pub async fn new(mode: StorageMode) -> DbResult<Self> {
        let db = match mode {
            StorageMode::Memory => Surreal::new::<Mem>(()).await?,
            #[cfg(feature = "rocksdb")]
            StorageMode::Persistent(ref path) => Surreal::new::<RocksDb>(path).await?,
            #[cfg(all(feature = "surrealkv", not(feature = "rocksdb")))]
            StorageMode::Persistent(ref path) => Surreal::new::<SurrealKv>(path).await?,
            #[cfg(not(any(feature = "rocksdb", feature = "surrealkv")))]
            StorageMode::Persistent(_) => {
                // No persistent backend compiled in — shouldn't happen in
                // shipped builds (desktop has rocksdb, mobile has surrealkv).
                eprintln!(
                    "[sovereign-db] persistent storage requested but neither rocksdb \
                     nor surrealkv features are enabled — falling back to in-memory"
                );
                Surreal::new::<Mem>(()).await?
            }
        };
        Ok(Self { db })
    }
}

/// Parse a SurrealDB thing string like "document:abc123" into ("document", "abc123").
fn parse_thing(id: &str) -> DbResult<(&str, &str)> {
    id.split_once(':')
        .ok_or_else(|| DbError::InvalidId(format!("Expected 'table:id' format, got: {id}")))
}

/// Parse and validate that an ID belongs to the expected table.
fn parse_and_validate<'a>(id: &'a str, expected: &str) -> DbResult<(&'a str, &'a str)> {
    let (table, key) = parse_thing(id)?;
    if table != expected {
        return Err(DbError::InvalidId(format!(
            "Expected {expected} ID, got table: {table}"
        )));
    }
    Ok((table, key))
}

/// Parse an ID string into a SurrealDB `Thing`, defaulting to "document" table if no colon.
fn id_to_thing(s: &str) -> Thing {
    if let Some((tb, id)) = s.split_once(':') {
        Thing::from((tb.to_string(), id.to_string()))
    } else {
        Thing::from(("document".to_string(), s.to_string()))
    }
}

#[async_trait]
impl GraphDB for SurrealGraphDB {
    async fn connect(&self) -> DbResult<()> {
        self.db
            .use_ns("sovereign")
            .use_db("main")
            .await
            .map_err(|e| DbError::Connection(e.to_string()))
    }

    async fn init_schema(&self) -> DbResult<()> {
        // Batch all index definitions into a single round-trip
        let schema = "\
            DEFINE INDEX IF NOT EXISTS idx_thread_id ON document FIELDS thread_id;\
            DEFINE INDEX IF NOT EXISTS idx_doc_title ON document FIELDS title;\
            DEFINE INDEX IF NOT EXISTS idx_doc_created ON document FIELDS created_at;\
            DEFINE INDEX IF NOT EXISTS idx_commit_timestamp ON commit FIELDS timestamp;\
            DEFINE INDEX IF NOT EXISTS idx_commit_doc ON commit FIELDS document_id;\
            DEFINE INDEX IF NOT EXISTS idx_contact_name ON contact FIELDS name;\
            DEFINE INDEX IF NOT EXISTS idx_milestone_thread ON milestone FIELDS thread_id;\
            DEFINE INDEX IF NOT EXISTS idx_message_conversation ON message FIELDS conversation_id;\
            DEFINE INDEX IF NOT EXISTS idx_message_sent_at ON message FIELDS sent_at;\
            DEFINE INDEX IF NOT EXISTS idx_message_from ON message FIELDS from_contact_id;\
            DEFINE INDEX IF NOT EXISTS idx_message_external ON message FIELDS external_id;\
            DEFINE INDEX IF NOT EXISTS idx_conversation_channel ON conversation FIELDS channel;\
            DEFINE INDEX IF NOT EXISTS idx_conversation_last_msg ON conversation FIELDS last_message_at;\
            DEFINE INDEX IF NOT EXISTS idx_suggestion_status ON suggested_link FIELDS status;\
            DEFINE INDEX IF NOT EXISTS idx_doc_is_owned ON document FIELDS is_owned;\
            DEFINE INDEX IF NOT EXISTS idx_doc_deleted_at ON document FIELDS deleted_at;\
            DEFINE INDEX IF NOT EXISTS idx_thread_deleted_at ON thread FIELDS deleted_at;\
            DEFINE INDEX IF NOT EXISTS idx_doc_pii_scanned ON document FIELDS pii_scanned_at;\
            DEFINE INDEX IF NOT EXISTS idx_msg_pii_scanned ON message FIELDS pii_scanned_at;\
            DEFINE INDEX IF NOT EXISTS idx_contact_entity ON contact FIELDS entity_id;\
            DEFINE INDEX IF NOT EXISTS idx_contact_pii_scanned ON contact FIELDS pii_scanned_at;\
            DEFINE INDEX IF NOT EXISTS idx_entity_name ON entity FIELDS name;\
            DEFINE INDEX IF NOT EXISTS idx_entity_kind ON entity FIELDS kind;\
            DEFINE INDEX IF NOT EXISTS idx_entity_deleted_at ON entity FIELDS deleted_at;\
            DEFINE INDEX IF NOT EXISTS idx_pii_entity ON pii_record FIELDS entity_id;\
            DEFINE INDEX IF NOT EXISTS idx_pii_kind ON pii_record FIELDS kind;\
            DEFINE INDEX IF NOT EXISTS idx_pii_stored_secret ON pii_record FIELDS stored_secret;\
            DEFINE INDEX IF NOT EXISTS idx_pii_review_state ON pii_record FIELDS review_state;\
            DEFINE INDEX IF NOT EXISTS idx_pii_deleted_at ON pii_record FIELDS deleted_at;\
            DEFINE INDEX IF NOT EXISTS idx_share_pii ON share_record FIELDS pii_record_id;\
            DEFINE INDEX IF NOT EXISTS idx_share_entity ON share_record FIELDS to_entity_id;\
            DEFINE INDEX IF NOT EXISTS idx_share_at ON share_record FIELDS shared_at;\
        ";
        self.db
            .query(schema)
            .await
            .map_err(|e| DbError::SchemaInit(e.to_string()))?;
        Ok(())
    }

    // -- Documents ---

    async fn create_document(&self, doc: Document) -> DbResult<Document> {
        let created: Option<Document> = self.db.create("document").content(doc).await?;
        created.ok_or_else(|| DbError::Query("Failed to create document".into()))
    }

    async fn create_document_with_id(&self, doc: Document) -> DbResult<bool> {
        let id = doc
            .id_string()
            .ok_or_else(|| DbError::Query("create_document_with_id: doc.id unset".into()))?;
        let (table, key) = parse_and_validate(&id, "document")?;

        let existing: Option<Document> = self.db.select((table, key)).await?;
        if existing.is_some() {
            return Ok(false);
        }
        let mut payload = doc;
        payload.id = None;
        let created: Option<Document> = self.db.create((table, key)).content(payload).await?;
        created.ok_or_else(|| DbError::Query("Failed to insert document with id".into()))?;
        Ok(true)
    }

    async fn get_document(&self, id: &str) -> DbResult<Document> {
        let (table, key) = parse_and_validate(id, "document")?;
        let doc: Option<Document> = self.db.select((table, key)).await?;
        doc.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_documents(&self, thread_id: Option<&str>) -> DbResult<Vec<Document>> {
        match thread_id {
            Some(tid) => {
                let tid = tid.to_string();
                let mut result = self
                    .db
                    .query("SELECT * FROM document WHERE thread_id = $tid AND deleted_at IS NONE ORDER BY created_at DESC")
                    .bind(("tid", tid))
                    .await?;
                let docs: Vec<Document> = result.take(0)?;
                Ok(docs)
            }
            None => {
                let mut result = self
                    .db
                    .query("SELECT * FROM document WHERE deleted_at IS NONE ORDER BY created_at DESC")
                    .await?;
                let docs: Vec<Document> = result.take(0)?;
                Ok(docs)
            }
        }
    }

    async fn search_documents_by_title(&self, query: &str) -> DbResult<Vec<Document>> {
        let q = query.to_string();
        let mut result = self
            .db
            .query("SELECT * FROM document WHERE deleted_at IS NONE AND string::lowercase(title) CONTAINS string::lowercase($q) ORDER BY created_at DESC LIMIT 20")
            .bind(("q", q))
            .await?;
        let docs: Vec<Document> = result.take(0)?;
        Ok(docs)
    }

    async fn search_documents_by_title_token_hashes(
        &self,
        hashes: &[String],
    ) -> DbResult<Vec<Document>> {
        if hashes.is_empty() {
            return Ok(Vec::new());
        }
        let hashes_vec: Vec<String> = hashes.to_vec();
        let mut result = self
            .db
            .query("SELECT * FROM document WHERE deleted_at IS NONE AND title_token_hashes CONTAINSALL $hashes ORDER BY created_at DESC LIMIT 20")
            .bind(("hashes", hashes_vec))
            .await?;
        let docs: Vec<Document> = result.take(0)?;
        Ok(docs)
    }

    async fn document_title_candidates(&self, title: &str) -> DbResult<Vec<Document>> {
        let t = title.trim().to_string();
        let mut result = self
            .db
            .query("SELECT * FROM document WHERE deleted_at IS NONE AND string::lowercase(title) CONTAINS string::lowercase($t) ORDER BY created_at DESC")
            .bind(("t", t))
            .await?;
        let docs: Vec<Document> = result.take(0)?;
        Ok(docs)
    }

    async fn document_title_candidates_by_token_hashes(&self, hashes: &[String]) -> DbResult<Vec<Document>> {
        if hashes.is_empty() {
            return Ok(Vec::new());
        }
        let hashes_vec: Vec<String> = hashes.to_vec();
        let mut result = self
            .db
            .query("SELECT * FROM document WHERE deleted_at IS NONE AND title_token_hashes CONTAINSALL $hashes ORDER BY created_at DESC")
            .bind(("hashes", hashes_vec))
            .await?;
        let docs: Vec<Document> = result.take(0)?;
        Ok(docs)
    }

    async fn set_document_title_encryption(
        &self,
        id: &str,
        title_ciphertext: &str,
        title_nonce: &str,
        title_token_hashes: &[String],
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "document")?;
        let _: Option<Document> = self
            .db
            .query(
                "UPDATE type::thing($table, $key) SET \
                 title = $title, title_nonce = $title_nonce, \
                 title_token_hashes = $hashes",
            )
            .bind(("table", table.to_string()))
            .bind(("key", key.to_string()))
            .bind(("title", title_ciphertext.to_string()))
            .bind(("title_nonce", title_nonce.to_string()))
            .bind(("hashes", title_token_hashes.to_vec()))
            .await?
            .take(0)?;
        Ok(())
    }

    async fn set_document_content_encryption(
        &self,
        id: &str,
        content_ciphertext: &str,
        content_nonce: &str,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "document")?;
        let _: Option<Document> = self
            .db
            .query(
                "UPDATE type::thing($table, $key) SET \
                 content = $content, encryption_nonce = $nonce",
            )
            .bind(("table", table.to_string()))
            .bind(("key", key.to_string()))
            .bind(("content", content_ciphertext.to_string()))
            .bind(("nonce", content_nonce.to_string()))
            .await?
            .take(0)?;
        Ok(())
    }

    async fn update_document(
        &self,
        id: &str,
        title: Option<&str>,
        content: Option<&str>,
    ) -> DbResult<Document> {
        let (table, key) = parse_and_validate(id, "document")?;

        // Fetch current document
        let current: Option<Document> = self.db.select((table, key)).await?;
        let mut doc = current.ok_or_else(|| DbError::NotFound(id.to_string()))?;

        if let Some(t) = title {
            doc.title = t.to_string();
        }
        if let Some(c) = content {
            doc.content = c.to_string();
        }
        doc.modified_at = Utc::now();

        let updated: Option<Document> = self.db.update((table, key)).content(doc).await?;
        updated.ok_or_else(|| DbError::Query("Failed to update document".into()))
    }

    async fn update_document_reliability(
        &self,
        id: &str,
        source_url: Option<&str>,
        classification: Option<&str>,
        score: Option<f32>,
        assessment_json: Option<&str>,
    ) -> DbResult<Document> {
        let (table, key) = parse_and_validate(id, "document")?;

        let current: Option<Document> = self.db.select((table, key)).await?;
        let mut doc = current.ok_or_else(|| DbError::NotFound(id.to_string()))?;

        if let Some(u) = source_url {
            doc.source_url = Some(u.to_string());
        }
        if let Some(c) = classification {
            doc.reliability_classification = Some(c.to_string());
        }
        if let Some(s) = score {
            doc.reliability_score = Some(s);
        }
        if let Some(a) = assessment_json {
            doc.reliability_assessment = Some(a.to_string());
        }
        if classification.is_some() || score.is_some() {
            doc.assessed_at = Some(Utc::now());
        }

        let updated: Option<Document> = self.db.update((table, key)).content(doc).await?;
        updated.ok_or_else(|| DbError::Query("Failed to update document reliability".into()))
    }

    async fn set_document_peer_review(
        &self,
        doc_id: &str,
        peer: &str,
        prior_commit: Option<&str>,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(doc_id, "document")?;
        let current: Option<Document> = self.db.select((table, key)).await?;
        let mut doc = current.ok_or_else(|| DbError::NotFound(doc_id.to_string()))?;
        doc.peer_review_pending = true;
        doc.peer_review_peer = Some(peer.to_string());
        doc.peer_review_at = Some(Utc::now());
        doc.peer_review_prior_commit = prior_commit.map(|c| c.to_string());
        doc.peer_review_assessment = None;
        let _: Option<Document> = self.db.update((table, key)).content(doc).await?;
        Ok(())
    }

    async fn set_document_peer_review_assessment(
        &self,
        doc_id: &str,
        assessment_json: &str,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(doc_id, "document")?;
        let current: Option<Document> = self.db.select((table, key)).await?;
        let mut doc = current.ok_or_else(|| DbError::NotFound(doc_id.to_string()))?;
        doc.peer_review_assessment = Some(assessment_json.to_string());
        let _: Option<Document> = self.db.update((table, key)).content(doc).await?;
        Ok(())
    }

    async fn clear_document_peer_review(&self, doc_id: &str) -> DbResult<()> {
        let (table, key) = parse_and_validate(doc_id, "document")?;
        let current: Option<Document> = self.db.select((table, key)).await?;
        let mut doc = current.ok_or_else(|| DbError::NotFound(doc_id.to_string()))?;
        doc.peer_review_pending = false;
        doc.peer_review_peer = None;
        doc.peer_review_at = None;
        doc.peer_review_prior_commit = None;
        doc.peer_review_assessment = None;
        let _: Option<Document> = self.db.update((table, key)).content(doc).await?;
        Ok(())
    }

    async fn list_documents_pending_peer_review(&self) -> DbResult<Vec<Document>> {
        let mut result = self
            .db
            .query("SELECT * FROM document WHERE peer_review_pending = true AND deleted_at IS NONE ORDER BY peer_review_at DESC")
            .await?;
        let docs: Vec<Document> = result.take(0)?;
        Ok(docs)
    }

    async fn stash_row_recovery(
        &self,
        row_id: &str,
        table: &str,
        prior_ciphertext: &str,
        prior_nonce: &str,
        peer: &str,
    ) -> DbResult<String> {
        let rec = RowRecovery {
            id: None,
            row_id: row_id.to_string(),
            table: table.to_string(),
            prior_ciphertext: prior_ciphertext.to_string(),
            prior_nonce: prior_nonce.to_string(),
            peer: peer.to_string(),
            overwritten_at: Utc::now(),
            review_pending: true,
            assessment: None,
        };
        let created: Option<RowRecovery> = self.db.create("row_recovery").content(rec).await?;
        created
            .and_then(|r| r.id_string())
            .ok_or_else(|| DbError::Query("Failed to create row recovery".into()))
    }

    async fn set_row_recovery_assessment(
        &self,
        recovery_id: &str,
        assessment_json: &str,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(recovery_id, "row_recovery")?;
        let current: Option<RowRecovery> = self.db.select((table, key)).await?;
        let mut rec = current.ok_or_else(|| DbError::NotFound(recovery_id.to_string()))?;
        rec.assessment = Some(assessment_json.to_string());
        let _: Option<RowRecovery> = self.db.update((table, key)).content(rec).await?;
        Ok(())
    }

    async fn list_pending_row_recoveries(&self) -> DbResult<Vec<RowRecovery>> {
        let mut result = self
            .db
            .query("SELECT * FROM row_recovery WHERE review_pending = true ORDER BY overwritten_at DESC")
            .await?;
        let recs: Vec<RowRecovery> = result.take(0)?;
        Ok(recs)
    }

    async fn get_row_recovery(&self, recovery_id: &str) -> DbResult<RowRecovery> {
        let (table, key) = parse_and_validate(recovery_id, "row_recovery")?;
        let rec: Option<RowRecovery> = self.db.select((table, key)).await?;
        rec.ok_or_else(|| DbError::NotFound(recovery_id.to_string()))
    }

    async fn resolve_row_recovery(&self, recovery_id: &str) -> DbResult<()> {
        let (table, key) = parse_and_validate(recovery_id, "row_recovery")?;
        let current: Option<RowRecovery> = self.db.select((table, key)).await?;
        let mut rec = current.ok_or_else(|| DbError::NotFound(recovery_id.to_string()))?;
        rec.review_pending = false;
        let _: Option<RowRecovery> = self.db.update((table, key)).content(rec).await?;
        Ok(())
    }

    async fn update_document_position(&self, id: &str, x: f32, y: f32) -> DbResult<()> {
        // H-db1: `UPDATE $id` with a string bind is not a record pointer — it
        // silently updates nothing. Address the record via type::thing and
        // .check() so statement errors surface instead of vanishing.
        let (_, key) = parse_and_validate(id, "document")?;
        self.db
            .query("UPDATE type::thing('document', $key) SET spatial_x = $x, spatial_y = $y")
            .bind(("key", key.to_string()))
            .bind(("x", x))
            .bind(("y", y))
            .await?
            .check()?;
        Ok(())
    }

    async fn set_document_pinned(&self, id: &str, pinned: bool) -> DbResult<()> {
        let (_, key) = parse_and_validate(id, "document")?;
        self.db
            .query("UPDATE type::thing('document', $key) SET pinned = $pinned")
            .bind(("key", key.to_string()))
            .bind(("pinned", pinned))
            .await?
            .check()?;
        Ok(())
    }

    async fn delete_document(&self, id: &str) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "document")?;
        let _: Option<Document> = self.db.delete((table, key)).await?;
        Ok(())
    }

    // -- Threads ---

    async fn create_thread(&self, thread: Thread) -> DbResult<Thread> {
        let created: Option<Thread> = self.db.create("thread").content(thread).await?;
        created.ok_or_else(|| DbError::Query("Failed to create thread".into()))
    }

    async fn get_thread(&self, id: &str) -> DbResult<Thread> {
        let (table, key) = parse_and_validate(id, "thread")?;
        let thread: Option<Thread> = self.db.select((table, key)).await?;
        thread.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_threads(&self) -> DbResult<Vec<Thread>> {
        let mut result = self
            .db
            .query("SELECT * FROM thread WHERE deleted_at IS NONE ORDER BY created_at ASC")
            .await?;
        let threads: Vec<Thread> = result.take(0)?;
        Ok(threads)
    }

    async fn find_thread_by_name(&self, name: &str) -> DbResult<Option<Thread>> {
        let n = name.to_string();
        let mut result = self
            .db
            .query("SELECT * FROM thread WHERE deleted_at IS NONE AND string::lowercase(name) CONTAINS string::lowercase($n) LIMIT 1")
            .bind(("n", n))
            .await?;
        let threads: Vec<Thread> = result.take(0)?;
        Ok(threads.into_iter().next())
    }

    async fn find_thread_by_name_token_hashes(
        &self,
        hashes: &[String],
    ) -> DbResult<Option<Thread>> {
        if hashes.is_empty() {
            return Ok(None);
        }
        let hashes_vec: Vec<String> = hashes.to_vec();
        let mut result = self
            .db
            .query("SELECT * FROM thread WHERE deleted_at IS NONE AND name_token_hashes CONTAINSALL $hashes LIMIT 1")
            .bind(("hashes", hashes_vec))
            .await?;
        let threads: Vec<Thread> = result.take(0)?;
        Ok(threads.into_iter().next())
    }

    async fn thread_name_candidates(&self, name: &str) -> DbResult<Vec<Thread>> {
        let n = name.trim().to_string();
        let mut result = self
            .db
            .query("SELECT * FROM thread WHERE deleted_at IS NONE AND string::lowercase(name) CONTAINS string::lowercase($n) ORDER BY created_at ASC")
            .bind(("n", n))
            .await?;
        let threads: Vec<Thread> = result.take(0)?;
        Ok(threads)
    }

    async fn thread_name_candidates_by_token_hashes(&self, hashes: &[String]) -> DbResult<Vec<Thread>> {
        if hashes.is_empty() {
            return Ok(vec![]);
        }
        let hashes_vec: Vec<String> = hashes.to_vec();
        let mut result = self
            .db
            .query("SELECT * FROM thread WHERE deleted_at IS NONE AND name_token_hashes CONTAINSALL $hashes ORDER BY created_at ASC")
            .bind(("hashes", hashes_vec))
            .await?;
        let threads: Vec<Thread> = result.take(0)?;
        Ok(threads)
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
        let (table, key) = parse_and_validate(id, "thread")?;
        let _: Option<Thread> = self
            .db
            .query(
                "UPDATE type::thing($table, $key) SET \
                 name = $name, name_nonce = $name_nonce, \
                 description = $description, description_nonce = $description_nonce, \
                 name_token_hashes = $hashes",
            )
            .bind(("table", table.to_string()))
            .bind(("key", key.to_string()))
            .bind(("name", name_ciphertext.to_string()))
            .bind(("name_nonce", name_nonce.to_string()))
            .bind(("description", description_ciphertext.to_string()))
            .bind(("description_nonce", description_nonce.to_string()))
            .bind(("hashes", name_token_hashes.to_vec()))
            .await?
            .take(0)?;
        Ok(())
    }

    async fn update_thread(
        &self,
        id: &str,
        name: Option<&str>,
        description: Option<&str>,
    ) -> DbResult<Thread> {
        let (table, key) = parse_and_validate(id, "thread")?;

        let current: Option<Thread> = self.db.select((table, key)).await?;
        let mut thread = current.ok_or_else(|| DbError::NotFound(id.to_string()))?;

        if let Some(n) = name {
            thread.name = n.to_string();
        }
        if let Some(d) = description {
            thread.description = d.to_string();
        }
        thread.modified_at = Utc::now();
        // A write outside the stamped path (THREAD-sync S1) leaves no stamp:
        // the row is then ordered by its `modified_at`, as an older build's.
        thread.stamp = None;

        let updated: Option<Thread> = self.db.update((table, key)).content(thread).await?;
        updated.ok_or_else(|| DbError::Query("Failed to update thread".into()))
    }

    async fn delete_thread(&self, id: &str) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "thread")?;
        let _: Option<Thread> = self.db.delete((table, key)).await?;
        Ok(())
    }

    async fn move_document_to_thread(
        &self,
        doc_id: &str,
        new_thread_id: &str,
    ) -> DbResult<Document> {
        let (table, key) = parse_and_validate(doc_id, "document")?;

        let updated: Option<Document> = self.db
            .update((table, key))
            .merge(serde_json::json!({
                "thread_id": new_thread_id,
                "modified_at": Utc::now(),
            }))
            .await?;
        updated.ok_or_else(|| DbError::NotFound(doc_id.to_string()))
    }

    // -- Adopt ---

    async fn adopt_document(&self, id: &str) -> DbResult<Document> {
        let (table, key) = parse_and_validate(id, "document")?;
        let updated: Option<Document> = self.db
            .update((table, key))
            .merge(serde_json::json!({
                "is_owned": true,
                "modified_at": Utc::now(),
            }))
            .await?;
        updated.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    // -- Thread merge/split ---

    async fn merge_threads(&self, target_id: &str, source_id: &str) -> DbResult<()> {
        // Move all documents from source to target
        let source_id_str = source_id.to_string();
        let target_id_str = target_id.to_string();
        self.db
            .query("UPDATE document SET thread_id = $target WHERE thread_id = $source")
            .bind(("target", target_id_str))
            .bind(("source", source_id_str))
            .await?
            .check()?;

        // Soft-delete the source thread
        self.soft_delete_thread(source_id).await?;
        Ok(())
    }

    async fn split_thread(
        &self,
        _thread_id: &str,
        doc_ids: &[String],
        new_name: &str,
    ) -> DbResult<Thread> {
        // Create new thread
        let new_thread = Thread::new(new_name.to_string(), String::new());
        let created = self.create_thread(new_thread).await?;
        let new_tid = created.id_string().unwrap_or_default();

        // Move each specified doc to the new thread
        if !doc_ids.is_empty() {
            let now = Utc::now();
            for doc_id in doc_ids {
                let (_, key) = parse_thing(doc_id)?;
                self.db
                    .query("UPDATE type::thing('document', $key) SET thread_id = $tid, modified_at = $now")
                    .bind(("key", key.to_string()))
                    .bind(("tid", new_tid.clone()))
                    .bind(("now", now))
                    .await?
                    .check()?;
            }
        }

        Ok(created)
    }

    // -- Soft delete ---

    async fn soft_delete_document(&self, id: &str) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "document")?;
        let result: Option<Document> = self.db
            .update((table, key))
            .merge(serde_json::json!({ "deleted_at": Utc::now().to_rfc3339() }))
            .await?;
        if result.is_none() {
            return Err(DbError::NotFound(id.to_string()));
        }
        Ok(())
    }

    async fn restore_soft_deleted_document(&self, id: &str) -> DbResult<Document> {
        let (table, key) = parse_and_validate(id, "document")?;
        let updated: Option<Document> = self.db
            .update((table, key))
            .merge(serde_json::json!({ "deleted_at": null }))
            .await?;
        updated.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn soft_delete_thread(&self, id: &str) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "thread")?;
        let result: Option<Thread> = self.db
            .update((table, key))
            .merge(serde_json::json!({ "deleted_at": Utc::now().to_rfc3339(), "stamp": null }))
            .await?;
        if result.is_none() {
            return Err(DbError::NotFound(id.to_string()));
        }
        Ok(())
    }

    async fn restore_soft_deleted_thread(&self, id: &str) -> DbResult<Thread> {
        let (table, key) = parse_and_validate(id, "thread")?;
        let updated: Option<Thread> = self.db
            .update((table, key))
            .merge(serde_json::json!({ "deleted_at": null, "stamp": null }))
            .await?;
        updated.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn purge_deleted(&self, max_age: std::time::Duration) -> DbResult<u64> {
        let cutoff =
            Utc::now() - chrono::Duration::seconds(max_age.as_secs() as i64);
        let cutoff_str = cutoff.to_rfc3339();

        // Delete documents and threads older than cutoff in a single round-trip.
        let mut resp = self.db
            .query("DELETE FROM document WHERE deleted_at IS NOT NONE AND deleted_at < $cutoff RETURN BEFORE;\
                    DELETE FROM thread WHERE deleted_at IS NOT NONE AND deleted_at < $cutoff RETURN BEFORE")
            .bind(("cutoff", cutoff_str))
            .await
            .map_err(|e| DbError::Query(e.to_string()))?;

        let deleted_docs: Vec<serde_json::Value> = resp.take(0).unwrap_or_default();
        let deleted_threads: Vec<serde_json::Value> = resp.take(1).unwrap_or_default();
        Ok((deleted_docs.len() + deleted_threads.len()) as u64)
    }

    // -- Milestones ---

    async fn create_milestone(&self, milestone: Milestone) -> DbResult<Milestone> {
        let created: Option<Milestone> = self.db.create("milestone").content(milestone).await?;
        created.ok_or_else(|| DbError::Query("Failed to create milestone".into()))
    }

    async fn list_milestones(&self, thread_id: &str) -> DbResult<Vec<Milestone>> {
        let tid = thread_id.to_string();
        let mut result = self
            .db
            .query("SELECT * FROM milestone WHERE thread_id = $tid ORDER BY timestamp DESC")
            .bind(("tid", tid))
            .await?;
        let milestones: Vec<Milestone> = result.take(0)?;
        Ok(milestones)
    }

    async fn list_all_milestones(&self) -> DbResult<Vec<Milestone>> {
        let mut result = self
            .db
            .query("SELECT * FROM milestone ORDER BY timestamp DESC")
            .await?;
        let milestones: Vec<Milestone> = result.take(0)?;
        Ok(milestones)
    }

    async fn delete_milestone(&self, id: &str) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "milestone")?;
        let _: Option<Milestone> = self.db.delete((table, key)).await?;
        Ok(())
    }

    // -- Relationships ---

    async fn create_relationship(
        &self,
        from_id: &str,
        to_id: &str,
        relation_type: RelationType,
        strength: f32,
    ) -> DbResult<RelatedTo> {
        let now = Utc::now();
        let relation_type_str = relation_type.to_string();

        // Parse "table:id" strings into Thing records for RELATE
        let from = id_to_thing(from_id);
        let to = id_to_thing(to_id);

        let mut result = self
            .db
            .query(
                "RELATE $from->related_to->$to SET \
                 relation_type = $rtype, \
                 strength = $strength, \
                 created_at = $created_at \
                 RETURN AFTER",
            )
            .bind(("from", from))
            .bind(("to", to))
            .bind(("rtype", relation_type_str))
            .bind(("strength", strength))
            .bind(("created_at", now))
            .await?;

        let rels: Vec<RelatedTo> = result.take(0)?;
        rels.into_iter()
            .next()
            .ok_or_else(|| DbError::Query("Failed to create relationship".into()))
    }

    async fn list_outgoing_relationships(&self, doc_id: &str) -> DbResult<Vec<RelatedTo>> {
        let doc = id_to_thing(doc_id);
        let mut result = self
            .db
            .query("SELECT VALUE ->related_to.* FROM $doc")
            .bind(("doc", doc))
            .await?;
        // SELECT VALUE on a graph traversal yields one inner array per matched
        // FROM row; when $doc resolves to a single record the outer Vec has
        // length 0 or 1. Flatten to a flat list of edges.
        let nested: Vec<Vec<RelatedTo>> = result.take(0)?;
        Ok(nested.into_iter().flatten().collect())
    }

    async fn list_incoming_relationships(&self, doc_id: &str) -> DbResult<Vec<RelatedTo>> {
        let doc = id_to_thing(doc_id);
        let mut result = self
            .db
            .query("SELECT VALUE <-related_to.* FROM $doc")
            .bind(("doc", doc))
            .await?;
        let nested: Vec<Vec<RelatedTo>> = result.take(0)?;
        Ok(nested.into_iter().flatten().collect())
    }

    async fn list_all_relationships(&self) -> DbResult<Vec<RelatedTo>> {
        let mut result = self.db.query("SELECT * FROM related_to").await?;
        let rels: Vec<RelatedTo> = result.take(0)?;
        Ok(rels)
    }

    async fn traverse(&self, doc_id: &str, depth: u32, limit: u32) -> DbResult<Vec<Document>> {
        // M4: the old `SELECT ->related_to->document...` returned projection
        // objects, not Document rows — deserialization failed on the real
        // backend (`missing field title`). BFS hop-by-hop instead: each hop
        // resolves neighbor record links (the same working pattern as
        // list_outgoing_relationships), then the documents are fetched by id.
        let mut visited: std::collections::HashSet<String> = std::collections::HashSet::new();
        visited.insert(doc_id.to_string());
        let mut frontier: Vec<Thing> = vec![id_to_thing(doc_id)];
        let mut out: Vec<Document> = Vec::new();

        'hops: for _ in 0..depth {
            if frontier.is_empty() {
                break;
            }
            let mut next: Vec<Thing> = Vec::new();
            for node in frontier {
                let mut result = self
                    .db
                    .query("SELECT VALUE ->related_to->document FROM $doc")
                    .bind(("doc", node))
                    .await?;
                let nested: Vec<Vec<Thing>> = result.take(0)?;
                for neighbor in nested.into_iter().flatten() {
                    let raw = crate::schema::thing_to_raw(&neighbor);
                    if !visited.insert(raw) {
                        continue;
                    }
                    let doc: Option<Document> = self
                        .db
                        .select((neighbor.tb.clone(), neighbor.id.to_raw()))
                        .await?;
                    if let Some(doc) = doc {
                        if doc.deleted_at.is_none() {
                            out.push(doc);
                            if out.len() >= limit as usize {
                                break 'hops;
                            }
                        }
                    }
                    next.push(neighbor);
                }
            }
            frontier = next;
        }
        Ok(out)
    }

    // -- Suggested Links ---

    async fn create_suggested_link(
        &self,
        from_id: &str,
        to_id: &str,
        relation_type: RelationType,
        strength: f32,
        rationale: &str,
        source: SuggestionSource,
    ) -> DbResult<SuggestedLink> {
        let now = Utc::now();
        let from = id_to_thing(from_id);
        let to = id_to_thing(to_id);

        // C2: bind the enum DIRECTLY (serde → bare "consolidation"/"chat").
        // serde_json::to_string binds a JSON-*quoted* string, which fails
        // RETURN AFTER deserialization AND persists a malformed row whose
        // status never matches queries. Same pitfall documented on
        // create_suggested_link_with_id below.
        let mut result = self
            .db
            .query(
                "RELATE $from->suggested_link->$to SET \
                 relation_type = $rtype, \
                 strength = $strength, \
                 rationale = $rationale, \
                 source = $source, \
                 status = 'pending', \
                 created_at = $created_at, \
                 resolved_at = NONE \
                 RETURN AFTER",
            )
            .bind(("from", from))
            .bind(("to", to))
            .bind(("rtype", relation_type.to_string()))
            .bind(("strength", strength))
            .bind(("rationale", rationale.to_string()))
            .bind(("source", source))
            .bind(("created_at", now))
            .await?
            .check()?;

        let links: Vec<SuggestedLink> = result.take(0)?;
        links
            .into_iter()
            .next()
            .ok_or_else(|| DbError::Query("Failed to create suggested link".into()))
    }

    async fn list_pending_suggestions(&self) -> DbResult<Vec<SuggestedLink>> {
        let mut result = self
            .db
            // C-DOC G13: a link from or to a trashed document leaves the
            // pending suggestions while it is in the trash (the link is kept).
            .query(
                "SELECT * FROM suggested_link WHERE status = 'pending'                  AND in.deleted_at IS NONE AND out.deleted_at IS NONE                  ORDER BY created_at DESC",
            )
            .await?;
        let links: Vec<SuggestedLink> = result.take(0)?;
        Ok(links)
    }

    async fn list_suggestions_for_document(&self, doc_id: &str) -> DbResult<Vec<SuggestedLink>> {
        // C2: `in`/`out` are record links — compare against a Thing, not a
        // bound string (string comparison is always false on the real backend).
        let id = id_to_thing(doc_id);
        let mut result = self
            .db
            .query("SELECT * FROM suggested_link WHERE in = $id OR out = $id ORDER BY created_at DESC")
            .bind(("id", id))
            .await?;
        let links: Vec<SuggestedLink> = result.take(0)?;
        Ok(links)
    }

    async fn resolve_suggestion(
        &self,
        id: &str,
        status: SuggestionStatus,
    ) -> DbResult<SuggestedLink> {
        let now = Utc::now();

        // Fetch the suggestion first
        let link: Option<SuggestedLink> = self.db.select(("suggested_link", id)).await?;
        let link = link.ok_or_else(|| DbError::NotFound(id.to_string()))?;

        // Update status and resolved_at. C2: bind the enum directly — a
        // serde_json string binds *quoted* and breaks read-back forever.
        let mut result = self
            .db
            .query(
                "UPDATE type::thing('suggested_link', $key) SET status = $status, resolved_at = $resolved_at RETURN AFTER",
            )
            .bind(("key", id.to_string()))
            .bind(("status", status.clone()))
            .bind(("resolved_at", now))
            .await?
            .check()?;

        let updated: Vec<SuggestedLink> = result.take(0)?;
        let updated = updated
            .into_iter()
            .next()
            .ok_or_else(|| DbError::Query("Failed to update suggestion".into()))?;

        // If accepted, promote to a real relationship. DB-M3: RELATE stores
        // in = from, out = to — promote in the SUGGESTED direction (in → out),
        // not inverted.
        if status == SuggestionStatus::Accepted {
            if let (Some(in_thing), Some(out_thing)) = (&link.in_, &link.out) {
                let from_str = crate::schema::thing_to_raw(in_thing);
                let to_str = crate::schema::thing_to_raw(out_thing);
                self.create_relationship(&from_str, &to_str, link.relation_type, link.strength)
                    .await?;
            }
        }

        Ok(updated)
    }

    async fn suggestion_exists(&self, from_id: &str, to_id: &str) -> DbResult<bool> {
        // C2: record-link fields compare against Things, not strings —
        // string binds made this always-false, so consolidation dedup never
        // suppressed re-suggestions.
        let from = id_to_thing(from_id);
        let to = id_to_thing(to_id);
        let mut result = self
            .db
            .query(
                "SELECT count() AS c FROM suggested_link \
                 WHERE (in = $from AND out = $to) OR (in = $to AND out = $from) \
                 GROUP ALL",
            )
            .bind(("from", from))
            .bind(("to", to))
            .await?;

        // SurrealDB returns [{c: N}] for GROUP ALL
        let counts: Vec<serde_json::Value> = result.take(0)?;
        let count = counts
            .first()
            .and_then(|v| v.get("c"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        Ok(count > 0)
    }

    // -- Version control ---

    async fn commit_document(&self, doc_id: &str, message: &str) -> DbResult<Commit> {
        let doc = self.get_document(doc_id).await?;

        // C1: the snapshot copies the at-rest row, which may be ciphertext —
        // the nonces (and the title blind-index) must travel with it, or a
        // restore after any post-commit edit pairs old ciphertext with a
        // newer nonce and destroys the document.
        let snapshot = DocumentSnapshot {
            document_id: doc_id.to_string(),
            title: doc.title,
            content: doc.content,
            thread_id: doc.thread_id,
            content_nonce: doc.encryption_nonce,
            title_nonce: doc.title_nonce,
            title_token_hashes: doc.title_token_hashes,
            deleted_at: None,
        };

        let commit = Commit {
            id: None,
            document_id: doc_id.to_string(),
            parent_commit: doc.head_commit,
            message: message.to_string(),
            timestamp: Utc::now(),
            snapshot,
            signature: None,
        };

        let created: Option<Commit> = self.db.create("commit").content(commit).await?;
        let created = created.ok_or_else(|| DbError::Query("Failed to create commit".into()))?;

        // Update only the head_commit pointer — no need to rewrite the full document
        let commit_id = created.id_string().unwrap_or_default();
        self.db
            .query("UPDATE type::thing('document', $key) SET head_commit = $cid")
            .bind(("key", parse_thing(doc_id)?.1.to_string()))
            .bind(("cid", commit_id))
            .await?
            .check()?;

        Ok(created)
    }

    async fn list_document_commits(&self, doc_id: &str) -> DbResult<Vec<Commit>> {
        let doc_id_owned = doc_id.to_string();
        let mut result = self
            .db
            .query("SELECT * FROM commit WHERE document_id = $doc_id ORDER BY timestamp DESC")
            .bind(("doc_id", doc_id_owned))
            .await?;
        let commits: Vec<Commit> = result.take(0)?;
        Ok(commits)
    }

    async fn get_commit(&self, commit_id: &str) -> DbResult<Commit> {
        let (table, key) = parse_and_validate(commit_id, "commit")?;
        let commit: Option<Commit> = self.db.select((table, key)).await?;
        commit.ok_or_else(|| DbError::NotFound(commit_id.to_string()))
    }

    async fn restore_document(&self, doc_id: &str, commit_id: &str) -> DbResult<Document> {
        let restored = self.restore_document_state(doc_id, commit_id).await?;

        // Create a new commit recording the restore
        let restore_msg = format!("Restored from {}", commit_id);
        self.commit_document(doc_id, &restore_msg).await?;

        Ok(restored)
    }

    async fn restore_document_state(&self, doc_id: &str, commit_id: &str) -> DbResult<Document> {
        let commit = self.get_commit(commit_id).await?;

        // Update document to the snapshot's state
        let (table, key) = parse_and_validate(doc_id, "document")?;
        let current: Option<Document> = self.db.select((table, key)).await?;
        let mut doc = current.ok_or_else(|| DbError::NotFound(doc_id.to_string()))?;
        doc.title = commit.snapshot.title.clone();
        doc.content = commit.snapshot.content.clone();
        // C1: ciphertext is only readable with the nonce it was sealed under —
        // restore them as a pair (None for plaintext-row snapshots).
        doc.encryption_nonce = commit.snapshot.content_nonce.clone();
        doc.title_nonce = commit.snapshot.title_nonce.clone();
        doc.title_token_hashes = commit.snapshot.title_token_hashes.clone();
        doc.modified_at = Utc::now();

        let updated: Option<Document> = self.db.update((table, key)).content(doc).await?;
        updated.ok_or_else(|| DbError::Query("Failed to restore document".into()))
    }

    async fn set_commit_signature(&self, commit_id: &str, signature: &str) -> DbResult<()> {
        let (table, key) = parse_and_validate(commit_id, "commit")?;
        let _: Option<Commit> = self
            .db
            .query("UPDATE type::thing($table, $key) SET signature = $sig")
            .bind(("table", table.to_string()))
            .bind(("key", key.to_string()))
            .bind(("sig", signature.to_string()))
            .await?
            .take(0)?;
        Ok(())
    }

    // -- Contacts ---

    async fn create_contact(&self, contact: Contact) -> DbResult<Contact> {
        let created: Option<Contact> = self.db.create("contact").content(contact).await?;
        created.ok_or_else(|| DbError::Query("Failed to create contact".into()))
    }

    async fn get_contact(&self, id: &str) -> DbResult<Contact> {
        let (table, key) = parse_and_validate(id, "contact")?;
        let contact: Option<Contact> = self.db.select((table, key)).await?;
        contact.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_contacts(&self) -> DbResult<Vec<Contact>> {
        let mut result = self
            .db
            .query("SELECT * FROM contact WHERE deleted_at IS NONE ORDER BY name ASC")
            .await?;
        let contacts: Vec<Contact> = result.take(0)?;
        Ok(contacts)
    }

    async fn update_contact(
        &self,
        id: &str,
        name: Option<&str>,
        notes: Option<&str>,
        avatar: Option<&str>,
    ) -> DbResult<Contact> {
        let (table, key) = parse_and_validate(id, "contact")?;
        let current: Option<Contact> = self.db.select((table, key)).await?;
        let mut contact = current.ok_or_else(|| DbError::NotFound(id.to_string()))?;

        if let Some(n) = name {
            contact.name = n.to_string();
        }
        if let Some(n) = notes {
            contact.notes = n.to_string();
        }
        if let Some(a) = avatar {
            contact.avatar = Some(a.to_string());
        }
        contact.modified_at = Utc::now();

        let updated: Option<Contact> = self.db.update((table, key)).content(contact).await?;
        updated.ok_or_else(|| DbError::Query("Failed to update contact".into()))
    }

    async fn delete_contact(&self, id: &str) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "contact")?;
        let _: Option<Contact> = self.db.delete((table, key)).await?;
        Ok(())
    }

    async fn set_contact_name_encryption(
        &self,
        id: &str,
        name_ciphertext: &str,
        name_nonce: &str,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "contact")?;
        let _: Option<Contact> = self
            .db
            .query("UPDATE type::thing($table, $key) SET name = $name, name_nonce = $name_nonce")
            .bind(("table", table.to_string()))
            .bind(("key", key.to_string()))
            .bind(("name", name_ciphertext.to_string()))
            .bind(("name_nonce", name_nonce.to_string()))
            .await?
            .take(0)?;
        Ok(())
    }

    async fn set_contact_notes_encryption(
        &self,
        id: &str,
        notes_ciphertext: &str,
        notes_nonce: &str,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "contact")?;
        let _: Option<Contact> = self
            .db
            .query("UPDATE type::thing($table, $key) SET notes = $notes, encryption_nonce = $nonce")
            .bind(("table", table.to_string()))
            .bind(("key", key.to_string()))
            .bind(("notes", notes_ciphertext.to_string()))
            .bind(("nonce", notes_nonce.to_string()))
            .await?
            .take(0)?;
        Ok(())
    }

    async fn set_contact_addresses_encryption(
        &self,
        id: &str,
        addresses_ciphertext: &str,
        addresses_nonce: &str,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "contact")?;
        // ATREST-002: clear the plaintext addresses and store the encrypted blob.
        let _: Option<Contact> = self
            .db
            .query("UPDATE type::thing($table, $key) SET addresses = [], addresses_encrypted = $ct, addresses_nonce = $nonce")
            .bind(("table", table.to_string()))
            .bind(("key", key.to_string()))
            .bind(("ct", addresses_ciphertext.to_string()))
            .bind(("nonce", addresses_nonce.to_string()))
            .await?
            .take(0)?;
        Ok(())
    }

    async fn soft_delete_contact(&self, id: &str) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "contact")?;
        let result: Option<Contact> = self.db
            .update((table, key))
            .merge(serde_json::json!({ "deleted_at": Utc::now().to_rfc3339() }))
            .await?;
        if result.is_none() {
            return Err(DbError::NotFound(id.to_string()));
        }
        Ok(())
    }

    async fn find_contact_by_address(&self, address: &str) -> DbResult<Option<Contact>> {
        let addr = address.to_string();
        let mut result = self
            .db
            .query("SELECT * FROM contact WHERE deleted_at IS NONE AND addresses[*].address CONTAINS $addr")
            .bind(("addr", addr))
            .await?;
        let contacts: Vec<Contact> = result.take(0)?;
        Ok(contacts.into_iter().next())
    }

    async fn add_contact_address(
        &self,
        contact_id: &str,
        address: crate::schema::ChannelAddress,
    ) -> DbResult<Contact> {
        let (table, key) = parse_and_validate(contact_id, "contact")?;
        let current: Option<Contact> = self.db.select((table, key)).await?;
        let mut contact = current.ok_or_else(|| DbError::NotFound(contact_id.to_string()))?;
        contact.addresses.push(address);
        contact.modified_at = Utc::now();

        let updated: Option<Contact> = self.db.update((table, key)).content(contact).await?;
        updated.ok_or_else(|| DbError::Query("Failed to add contact address".into()))
    }

    // -- Messages ---

    async fn create_message(&self, message: Message) -> DbResult<Message> {
        let created: Option<Message> = self.db.create("message").content(message).await?;
        created.ok_or_else(|| DbError::Query("Failed to create message".into()))
    }

    async fn get_message(&self, id: &str) -> DbResult<Message> {
        let (table, key) = parse_and_validate(id, "message")?;
        let message: Option<Message> = self.db.select((table, key)).await?;
        message.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_messages(
        &self,
        conversation_id: &str,
        before: Option<chrono::DateTime<Utc>>,
        limit: u32,
    ) -> DbResult<Vec<Message>> {
        let cid = conversation_id.to_string();
        match before {
            Some(ts) => {
                let mut result = self
                    .db
                    .query("SELECT * FROM message WHERE conversation_id = $cid AND deleted_at IS NONE AND sent_at < $before ORDER BY sent_at DESC LIMIT $limit")
                    .bind(("cid", cid))
                    .bind(("before", ts))
                    .bind(("limit", limit))
                    .await?;
                let msgs: Vec<Message> = result.take(0)?;
                Ok(msgs)
            }
            None => {
                let mut result = self
                    .db
                    .query("SELECT * FROM message WHERE conversation_id = $cid AND deleted_at IS NONE ORDER BY sent_at DESC LIMIT $limit")
                    .bind(("cid", cid))
                    .bind(("limit", limit))
                    .await?;
                let msgs: Vec<Message> = result.take(0)?;
                Ok(msgs)
            }
        }
    }

    async fn update_message_read_status(
        &self,
        id: &str,
        status: ReadStatus,
    ) -> DbResult<Message> {
        let (table, key) = parse_and_validate(id, "message")?;
        let updated: Option<Message> = self.db
            .update((table, key))
            .merge(serde_json::json!({ "read_status": status }))
            .await?;
        updated.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn delete_message(&self, id: &str) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "message")?;
        let _: Option<Message> = self.db.delete((table, key)).await?;
        Ok(())
    }

    async fn list_all_messages(&self) -> DbResult<Vec<Message>> {
        let mut result = self
            .db
            .query("SELECT * FROM message WHERE deleted_at IS NONE ORDER BY sent_at DESC")
            .await?;
        let msgs: Vec<Message> = result.take(0)?;
        Ok(msgs)
    }

    async fn list_messages_in_time_range(
        &self,
        after: DateTime<Utc>,
        before: DateTime<Utc>,
        limit: u32,
    ) -> DbResult<Vec<Message>> {
        let mut result = self
            .db
            .query("SELECT * FROM message WHERE deleted_at IS NONE AND sent_at >= $after AND sent_at <= $before ORDER BY sent_at DESC LIMIT $limit")
            .bind(("after", after))
            .bind(("before", before))
            .bind(("limit", limit))
            .await?;
        let msgs: Vec<Message> = result.take(0)?;
        Ok(msgs)
    }

    async fn search_messages(&self, query: &str) -> DbResult<Vec<Message>> {
        let q = query.to_string();
        let mut result = self
            .db
            .query("SELECT * FROM message WHERE deleted_at IS NONE AND (body CONTAINS $q OR subject CONTAINS $q) ORDER BY sent_at DESC LIMIT 50")
            .bind(("q", q))
            .await?;
        let msgs: Vec<Message> = result.take(0)?;
        Ok(msgs)
    }

    async fn find_message_by_external_id(
        &self,
        external_id: &str,
    ) -> DbResult<Option<Message>> {
        let mut result = self
            .db
            .query("SELECT * FROM message WHERE deleted_at IS NONE AND external_id = $ext LIMIT 1")
            .bind(("ext", external_id.to_string()))
            .await?;
        let mut msgs: Vec<Message> = result.take(0)?;
        Ok(msgs.pop())
    }

    async fn search_messages_by_token_hashes(
        &self,
        hashes: &[String],
    ) -> DbResult<Vec<Message>> {
        if hashes.is_empty() {
            return Ok(Vec::new());
        }
        // CONTAINSALL: every supplied hash must be present in body_token_hashes.
        // SurrealDB infers the array element type from the bound value.
        let hashes_vec: Vec<String> = hashes.to_vec();
        let mut result = self
            .db
            .query("SELECT * FROM message WHERE deleted_at IS NONE AND body_token_hashes CONTAINSALL $hashes ORDER BY sent_at DESC LIMIT 50")
            .bind(("hashes", hashes_vec))
            .await?;
        let msgs: Vec<Message> = result.take(0)?;
        Ok(msgs)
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
        let (table, key) = parse_and_validate(id, "message")?;
        let _: Option<Message> = self
            .db
            .query(
                "UPDATE type::thing($table, $key) SET \
                 body = $body, body_nonce = $body_nonce, \
                 subject = $subject, subject_nonce = $subject_nonce, \
                 body_html = $body_html, body_html_nonce = $body_html_nonce, \
                 body_token_hashes = $hashes",
            )
            .bind(("table", table.to_string()))
            .bind(("key", key.to_string()))
            .bind(("body", body_ciphertext.to_string()))
            .bind(("body_nonce", body_nonce.to_string()))
            .bind(("subject", subject_ciphertext.map(|s| s.to_string())))
            .bind(("subject_nonce", subject_nonce.map(|s| s.to_string())))
            .bind(("body_html", body_html_ciphertext.map(|s| s.to_string())))
            .bind(("body_html_nonce", body_html_nonce.map(|s| s.to_string())))
            .bind(("hashes", body_token_hashes.to_vec()))
            .await?
            .take(0)?;
        Ok(())
    }

    // -- Conversations ---

    async fn create_conversation(&self, conversation: Conversation) -> DbResult<Conversation> {
        let created: Option<Conversation> = self.db.create("conversation").content(conversation).await?;
        created.ok_or_else(|| DbError::Query("Failed to create conversation".into()))
    }

    async fn get_conversation(&self, id: &str) -> DbResult<Conversation> {
        let (table, key) = parse_and_validate(id, "conversation")?;
        let conv: Option<Conversation> = self.db.select((table, key)).await?;
        conv.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_conversations(
        &self,
        channel: Option<&ChannelType>,
    ) -> DbResult<Vec<Conversation>> {
        match channel {
            Some(ch) => {
                let ch_val = ch.to_string();
                let mut result = self
                    .db
                    .query("SELECT * FROM conversation WHERE deleted_at IS NONE AND channel = $ch ORDER BY last_message_at DESC")
                    .bind(("ch", ch_val))
                    .await?;
                let convs: Vec<Conversation> = result.take(0)?;
                Ok(convs)
            }
            None => {
                let mut result = self
                    .db
                    .query("SELECT * FROM conversation WHERE deleted_at IS NONE ORDER BY last_message_at DESC")
                    .await?;
                let convs: Vec<Conversation> = result.take(0)?;
                Ok(convs)
            }
        }
    }

    async fn update_conversation_unread(
        &self,
        id: &str,
        unread_count: u32,
    ) -> DbResult<Conversation> {
        let (table, key) = parse_and_validate(id, "conversation")?;
        let updated: Option<Conversation> = self.db
            .update((table, key))
            .merge(serde_json::json!({ "unread_count": unread_count }))
            .await?;
        updated.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn update_conversation_last_message_at(
        &self,
        id: &str,
        at: chrono::DateTime<chrono::Utc>,
    ) -> DbResult<Conversation> {
        let (table, key) = parse_and_validate(id, "conversation")?;
        let updated: Option<Conversation> = self.db
            .update((table, key))
            .merge(serde_json::json!({ "last_message_at": at.to_rfc3339() }))
            .await?;
        updated.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn delete_conversation(&self, id: &str) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "conversation")?;
        let _: Option<Conversation> = self.db.delete((table, key)).await?;
        Ok(())
    }

    async fn set_conversation_title_encryption(
        &self,
        id: &str,
        title_ciphertext: &str,
        title_nonce: &str,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "conversation")?;
        let _: Option<Conversation> = self
            .db
            .query("UPDATE type::thing($table, $key) SET title = $title, title_nonce = $title_nonce")
            .bind(("table", table.to_string()))
            .bind(("key", key.to_string()))
            .bind(("title", title_ciphertext.to_string()))
            .bind(("title_nonce", title_nonce.to_string()))
            .await?
            .take(0)?;
        Ok(())
    }

    async fn link_conversation_to_thread(
        &self,
        conversation_id: &str,
        thread_id: &str,
    ) -> DbResult<Conversation> {
        let (table, key) = parse_and_validate(conversation_id, "conversation")?;
        let updated: Option<Conversation> = self.db
            .update((table, key))
            .merge(serde_json::json!({ "linked_thread_id": thread_id }))
            .await?;
        updated.ok_or_else(|| DbError::NotFound(conversation_id.to_string()))
    }

    // -- Entities ---

    async fn create_entity(&self, entity: Entity) -> DbResult<Entity> {
        let created: Option<Entity> = self.db.create("entity").content(entity).await?;
        created.ok_or_else(|| DbError::Query("Failed to create entity".into()))
    }

    async fn list_entities(&self) -> DbResult<Vec<Entity>> {
        let mut result = self
            .db
            .query("SELECT * FROM entity WHERE deleted_at IS NONE ORDER BY name ASC")
            .await?;
        let entities: Vec<Entity> = result.take(0)?;
        Ok(entities)
    }

    // -- PII Records ---

    async fn create_pii_record(&self, record: PiiRecord) -> DbResult<PiiRecord> {
        let created: Option<PiiRecord> = self.db.create("pii_record").content(record).await?;
        created.ok_or_else(|| DbError::Query("Failed to create pii_record".into()))
    }

    async fn get_pii_record(&self, id: &str) -> DbResult<PiiRecord> {
        let (table, key) = parse_and_validate(id, "pii_record")?;
        let rec: Option<PiiRecord> = self.db.select((table, key)).await?;
        rec.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_pii_records(
        &self,
        entity_id: Option<&str>,
        review_state: Option<ReviewState>,
        stored_secret: Option<bool>,
    ) -> DbResult<Vec<PiiRecord>> {
        // Build the WHERE clause dynamically: deleted_at IS NONE is
        // always included, plus one clause per supplied filter.
        let mut clauses: Vec<&str> = vec!["deleted_at IS NONE"];
        if entity_id.is_some() {
            clauses.push("entity_id = $entity_id");
        }
        if review_state.is_some() {
            clauses.push("review_state = $review_state");
        }
        if stored_secret.is_some() {
            clauses.push("stored_secret = $stored_secret");
        }
        let sql = format!(
            "SELECT * FROM pii_record WHERE {} ORDER BY discovered_at DESC",
            clauses.join(" AND ")
        );

        let mut q = self.db.query(sql);
        if let Some(eid) = entity_id {
            q = q.bind(("entity_id", eid.to_string()));
        }
        if let Some(rs) = review_state {
            q = q.bind(("review_state", rs));
        }
        if let Some(ss) = stored_secret {
            q = q.bind(("stored_secret", ss));
        }
        let mut result = q.await?;
        let records: Vec<PiiRecord> = result.take(0)?;
        Ok(records)
    }

    async fn update_pii_record_review_state(
        &self,
        id: &str,
        review_state: ReviewState,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "pii_record")?;
        let updated: Option<PiiRecord> = self.db
            .update((table, key))
            .merge(serde_json::json!({ "review_state": review_state }))
            .await?;
        if updated.is_none() {
            return Err(DbError::NotFound(id.to_string()));
        }
        Ok(())
    }

    async fn update_pii_record_review(
        &self,
        id: &str,
        review_state: ReviewState,
        review_stamp: Option<&str>,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "pii_record")?;
        let updated: Option<PiiRecord> = self.db
            .update((table, key))
            .merge(serde_json::json!({ "review_state": review_state, "review_stamp": review_stamp }))
            .await?;
        if updated.is_none() {
            return Err(DbError::NotFound(id.to_string()));
        }
        Ok(())
    }

    async fn update_pii_record_value(
        &self,
        id: &str,
        value_encrypted: &str,
        value_nonce: &str,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "pii_record")?;
        let updated: Option<PiiRecord> = self.db
            .update((table, key))
            .merge(serde_json::json!({
                "value_encrypted": value_encrypted,
                "value_nonce": value_nonce,
            }))
            .await?;
        if updated.is_none() {
            return Err(DbError::NotFound(id.to_string()));
        }
        Ok(())
    }

    async fn soft_delete_pii_record(&self, id: &str) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "pii_record")?;
        // Ch. 09, redact; ch. 05 (v2.0.214): marked deleted and emptied in the same write, so that
        // nothing carries the value to another device.
        let updated: Option<PiiRecord> = self.db
            .update((table, key))
            .merge(serde_json::json!({ "deleted_at": Utc::now().to_rfc3339(), "value_encrypted": "", "value_nonce": "" }))
            .await?;
        if updated.is_none() {
            return Err(DbError::NotFound(id.to_string()));
        }
        // And no previous value of it keeps the value either, on this device as on the others
        // (decided by delegation 2026-11-28): each line stays, which device and when, emptied.
        self.db
            .query("UPDATE row_recovery SET prior_ciphertext = '', prior_nonce = '' WHERE row_id = $id AND `table` = 'pii_record'")
            .bind(("id", id.to_string()))
            .await?
            .check()?;
        Ok(())
    }

    async fn get_entity(&self, id: &str) -> DbResult<Entity> {
        let (table, key) = parse_and_validate(id, "entity")?;
        let entity: Option<Entity> = self.db.select((table, key)).await?;
        entity.ok_or_else(|| DbError::NotFound(id.to_string()))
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
        let (table, key) = parse_and_validate(id, "entity")?;

        let current: Option<Entity> = self.db.select((table, key)).await?;
        let mut entity = current.ok_or_else(|| DbError::NotFound(id.to_string()))?;

        if let Some(n) = name {
            entity.name = n.to_string();
        }
        if let Some(k) = kind {
            entity.kind = k;
        }
        if let Some(d) = domains {
            entity.domains = d;
        }
        if let Some(c) = contact_ids {
            entity.contact_ids = c;
        }
        if let Some(nt) = notes {
            entity.notes = nt.to_string();
        }
        if let Some(o) = is_owned {
            entity.is_owned = o;
        }
        if let Some(d) = deleted_at {
            entity.deleted_at = d;
        }
        entity.modified_at = Utc::now();

        let updated: Option<Entity> = self.db.update((table, key)).content(entity).await?;
        updated.ok_or_else(|| DbError::Query("Failed to update entity".into()))
    }

    async fn create_share_record(&self, record: ShareRecord) -> DbResult<ShareRecord> {
        let created: Option<ShareRecord> = self
            .db
            .create("share_record")
            .content(record)
            .await?;
        created.ok_or_else(|| DbError::Query("Failed to create share_record".into()))
    }

    async fn set_share_record_via_url_encryption(
        &self,
        id: &str,
        via_url_ciphertext: &str,
        via_url_nonce: &str,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "share_record")?;
        let _: Option<ShareRecord> = self
            .db
            .query("UPDATE type::thing($table, $key) SET via_url = $url, via_url_nonce = $nonce")
            .bind(("table", table.to_string()))
            .bind(("key", key.to_string()))
            .bind(("url", via_url_ciphertext.to_string()))
            .bind(("nonce", via_url_nonce.to_string()))
            .await?
            .take(0)?;
        Ok(())
    }

    async fn set_share_record_to_address_encryption(
        &self,
        id: &str,
        to_address_ciphertext: &str,
        to_address_nonce: &str,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "share_record")?;
        let _: Option<ShareRecord> = self
            .db
            .query("UPDATE type::thing($table, $key) SET to_address = $address, to_address_nonce = $nonce")
            .bind(("table", table.to_string()))
            .bind(("key", key.to_string()))
            .bind(("address", to_address_ciphertext.to_string()))
            .bind(("nonce", to_address_nonce.to_string()))
            .await?
            .take(0)?;
        Ok(())
    }

    async fn list_all_share_records(&self) -> DbResult<Vec<ShareRecord>> {
        let mut result = self
            .db
            .query("SELECT * FROM share_record ORDER BY shared_at DESC")
            .await?;
        let records: Vec<ShareRecord> = result.take(0)?;
        Ok(records)
    }

    async fn get_share_record(&self, id: &str) -> DbResult<ShareRecord> {
        let (table, key) = parse_and_validate(id, "share_record")?;
        let record: Option<ShareRecord> = self.db.select((table, key)).await?;
        record.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_share_records_for_entity(
        &self,
        entity_id: &str,
    ) -> DbResult<Vec<ShareRecord>> {
        let eid = entity_id.to_string();
        let mut result = self
            .db
            .query(
                "SELECT * FROM share_record WHERE to_entity_id = $eid ORDER BY shared_at DESC",
            )
            .bind(("eid", eid))
            .await?;
        let records: Vec<ShareRecord> = result.take(0)?;
        Ok(records)
    }

    async fn update_pii_record_sources(
        &self,
        id: &str,
        sources: Vec<SourceRef>,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "pii_record")?;
        let updated: Option<PiiRecord> = self.db
            .update((table, key))
            .merge(serde_json::json!({ "sources": sources }))
            .await?;
        if updated.is_none() {
            return Err(DbError::NotFound(id.to_string()));
        }
        Ok(())
    }

    async fn update_pii_record_revealed_at(
        &self,
        id: &str,
        last_revealed_at: DateTime<Utc>,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "pii_record")?;
        let updated: Option<PiiRecord> = self.db
            .update((table, key))
            .merge(serde_json::json!({ "last_revealed_at": last_revealed_at }))
            .await?;
        if updated.is_none() {
            return Err(DbError::NotFound(id.to_string()));
        }
        Ok(())
    }

    async fn update_document_pii_fields(
        &self,
        id: &str,
        body_raw_encrypted: Option<&str>,
        body_raw_nonce: Option<&str>,
        pii_scanned_at: Option<DateTime<Utc>>,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "document")?;
        let patch = serde_json::json!({
            "body_raw_encrypted": body_raw_encrypted,
            "body_raw_nonce": body_raw_nonce,
            "pii_scanned_at": pii_scanned_at,
        });
        let updated: Option<Document> = self.db.update((table, key)).merge(patch).await?;
        if updated.is_none() {
            return Err(DbError::NotFound(id.to_string()));
        }
        Ok(())
    }

    async fn update_message_body(
        &self,
        id: &str,
        body: &str,
        body_html: Option<&str>,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "message")?;
        let patch = serde_json::json!({
            "body": body,
            "body_html": body_html,
        });
        let updated: Option<Message> = self.db.update((table, key)).merge(patch).await?;
        if updated.is_none() {
            return Err(DbError::NotFound(id.to_string()));
        }
        Ok(())
    }

    async fn update_message_pii_fields(
        &self,
        id: &str,
        body_raw_encrypted: Option<&str>,
        body_raw_nonce: Option<&str>,
        pii_scanned_at: Option<DateTime<Utc>>,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "message")?;
        let patch = serde_json::json!({
            "body_raw_encrypted": body_raw_encrypted,
            "body_raw_nonce": body_raw_nonce,
            "pii_scanned_at": pii_scanned_at,
        });
        let updated: Option<Message> = self.db.update((table, key)).merge(patch).await?;
        if updated.is_none() {
            return Err(DbError::NotFound(id.to_string()));
        }
        Ok(())
    }

    async fn update_contact_pii_fields(
        &self,
        id: &str,
        pii_scanned_at: Option<DateTime<Utc>>,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "contact")?;
        let patch = serde_json::json!({
            "pii_scanned_at": pii_scanned_at,
        });
        let updated: Option<Contact> = self.db.update((table, key)).merge(patch).await?;
        if updated.is_none() {
            return Err(DbError::NotFound(id.to_string()));
        }
        Ok(())
    }

    // -- Id-preserving inserts for P2P sync (P2) ---
    // Same pattern as create_document_with_id: check-then-insert under the
    // row's own (table, key) so the origin id survives the device boundary.

    async fn create_thread_with_id(&self, thread: Thread) -> DbResult<bool> {
        let id = thread
            .id_string()
            .ok_or_else(|| DbError::Query("create_thread_with_id: id unset".into()))?;
        let (table, key) = parse_and_validate(&id, "thread")?;
        let existing: Option<Thread> = self.db.select((table, key)).await?;
        if existing.is_some() {
            return Ok(false);
        }
        let mut payload = thread;
        payload.id = None;
        let created: Option<Thread> = self.db.create((table, key)).content(payload).await?;
        created.ok_or_else(|| DbError::Query("Failed to insert thread with id".into()))?;
        Ok(true)
    }

    async fn put_thread(&self, thread: Thread) -> DbResult<()> {
        let id = thread
            .id_string()
            .ok_or_else(|| DbError::Query("put_thread: id unset".into()))?;
        let (table, key) = parse_and_validate(&id, "thread")?;
        let mut payload = thread;
        payload.id = None;
        let existing: Option<Thread> = self.db.select((table, key)).await?;
        let written: Option<Thread> = if existing.is_some() {
            self.db.update((table, key)).content(payload).await?
        } else {
            self.db.create((table, key)).content(payload).await?
        };
        written.ok_or_else(|| DbError::Query(format!("put_thread: {id} could not be written")))?;
        Ok(())
    }

    async fn create_entity_with_id(&self, entity: Entity) -> DbResult<bool> {
        let id = entity
            .id_string()
            .ok_or_else(|| DbError::Query("create_entity_with_id: id unset".into()))?;
        let (table, key) = parse_and_validate(&id, "entity")?;
        let existing: Option<Entity> = self.db.select((table, key)).await?;
        if existing.is_some() {
            return Ok(false);
        }
        let mut payload = entity;
        payload.id = None;
        let created: Option<Entity> = self.db.create((table, key)).content(payload).await?;
        created.ok_or_else(|| DbError::Query("Failed to insert entity with id".into()))?;
        Ok(true)
    }

    async fn create_pii_record_with_id(&self, record: PiiRecord) -> DbResult<bool> {
        let id = record
            .id_string()
            .ok_or_else(|| DbError::Query("create_pii_record_with_id: id unset".into()))?;
        let (table, key) = parse_and_validate(&id, "pii_record")?;
        let existing: Option<PiiRecord> = self.db.select((table, key)).await?;
        if existing.is_some() {
            return Ok(false);
        }
        let mut payload = record;
        payload.id = None;
        let created: Option<PiiRecord> = self.db.create((table, key)).content(payload).await?;
        created.ok_or_else(|| DbError::Query("Failed to insert pii_record with id".into()))?;
        Ok(true)
    }

    async fn create_share_record_with_id(&self, record: ShareRecord) -> DbResult<bool> {
        let id = record
            .id_string()
            .ok_or_else(|| DbError::Query("create_share_record_with_id: id unset".into()))?;
        let (table, key) = parse_and_validate(&id, "share_record")?;
        let existing: Option<ShareRecord> = self.db.select((table, key)).await?;
        if existing.is_some() {
            return Ok(false);
        }
        let mut payload = record;
        payload.id = None;
        let created: Option<ShareRecord> = self.db.create((table, key)).content(payload).await?;
        created.ok_or_else(|| DbError::Query("Failed to insert share_record with id".into()))?;
        Ok(true)
    }

    async fn create_contact_with_id(&self, contact: Contact) -> DbResult<bool> {
        let id = contact
            .id_string()
            .ok_or_else(|| DbError::Query("create_contact_with_id: id unset".into()))?;
        let (table, key) = parse_and_validate(&id, "contact")?;
        let existing: Option<Contact> = self.db.select((table, key)).await?;
        if existing.is_some() {
            return Ok(false);
        }
        let mut payload = contact;
        payload.id = None;
        let created: Option<Contact> = self.db.create((table, key)).content(payload).await?;
        created.ok_or_else(|| DbError::Query("Failed to insert contact with id".into()))?;
        Ok(true)
    }

    async fn create_message_with_id(&self, message: Message) -> DbResult<bool> {
        let id = message
            .id_string()
            .ok_or_else(|| DbError::Query("create_message_with_id: id unset".into()))?;
        let (table, key) = parse_and_validate(&id, "message")?;
        let existing: Option<Message> = self.db.select((table, key)).await?;
        if existing.is_some() {
            return Ok(false);
        }
        let mut payload = message;
        payload.id = None;
        let created: Option<Message> = self.db.create((table, key)).content(payload).await?;
        created.ok_or_else(|| DbError::Query("Failed to insert message with id".into()))?;
        Ok(true)
    }

    async fn create_conversation_with_id(&self, conversation: Conversation) -> DbResult<bool> {
        let id = conversation
            .id_string()
            .ok_or_else(|| DbError::Query("create_conversation_with_id: id unset".into()))?;
        let (table, key) = parse_and_validate(&id, "conversation")?;
        let existing: Option<Conversation> = self.db.select((table, key)).await?;
        if existing.is_some() {
            return Ok(false);
        }
        let mut payload = conversation;
        payload.id = None;
        let created: Option<Conversation> =
            self.db.create((table, key)).content(payload).await?;
        created.ok_or_else(|| DbError::Query("Failed to insert conversation with id".into()))?;
        Ok(true)
    }

    async fn create_milestone_with_id(&self, milestone: Milestone) -> DbResult<bool> {
        let id = milestone
            .id_string()
            .ok_or_else(|| DbError::Query("create_milestone_with_id: id unset".into()))?;
        let (table, key) = parse_and_validate(&id, "milestone")?;
        let existing: Option<Milestone> = self.db.select((table, key)).await?;
        if existing.is_some() {
            return Ok(false);
        }
        let mut payload = milestone;
        payload.id = None;
        let created: Option<Milestone> = self.db.create((table, key)).content(payload).await?;
        created.ok_or_else(|| DbError::Query("Failed to insert milestone with id".into()))?;
        Ok(true)
    }

    async fn create_relationship_with_id(&self, rel: RelatedTo) -> DbResult<bool> {
        let id = rel
            .id_string()
            .ok_or_else(|| DbError::Query("create_relationship_with_id: id unset".into()))?;
        let (table, key) = parse_and_validate(&id, "related_to")?;
        let existing: Option<RelatedTo> = self.db.select((table, key)).await?;
        if existing.is_some() {
            return Ok(false);
        }
        let in_thing = rel
            .in_
            .clone()
            .ok_or_else(|| DbError::Query("create_relationship_with_id: in unset".into()))?;
        let out_thing = rel
            .out
            .clone()
            .ok_or_else(|| DbError::Query("create_relationship_with_id: out unset".into()))?;
        // INSERT RELATION keeps the row a real graph edge (traversable via
        // ->related_to->) while letting us pin the id — RELATE can't bind a
        // parameterized id in the edge position.
        self.db
            .query(
                "INSERT RELATION INTO related_to {
                    id: $id, in: $in, out: $out,
                    relation_type: $rtype, strength: $strength, created_at: $created_at
                }",
            )
            .bind(("id", Thing::from((table.to_string(), key.to_string()))))
            .bind(("in", in_thing))
            .bind(("out", out_thing))
            .bind(("rtype", rel.relation_type.to_string()))
            .bind(("strength", rel.strength))
            .bind(("created_at", rel.created_at))
            .await?
            .check()?;
        Ok(true)
    }

    async fn create_suggested_link_with_id(&self, link: SuggestedLink) -> DbResult<bool> {
        let id = link
            .id_string()
            .ok_or_else(|| DbError::Query("create_suggested_link_with_id: id unset".into()))?;
        let (table, key) = parse_and_validate(&id, "suggested_link")?;
        let existing: Option<SuggestedLink> = self.db.select((table, key)).await?;
        if existing.is_some() {
            return Ok(false);
        }
        let in_thing = link
            .in_
            .clone()
            .ok_or_else(|| DbError::Query("create_suggested_link_with_id: in unset".into()))?;
        let out_thing = link
            .out
            .clone()
            .ok_or_else(|| DbError::Query("create_suggested_link_with_id: out unset".into()))?;
        self.db
            .query(
                "INSERT RELATION INTO suggested_link {
                    id: $id, in: $in, out: $out,
                    relation_type: $rtype, strength: $strength, rationale: $rationale,
                    source: $source, status: $status,
                    created_at: $created_at, resolved_at: $resolved_at
                }",
            )
            .bind(("id", Thing::from((table.to_string(), key.to_string()))))
            .bind(("in", in_thing))
            .bind(("out", out_thing))
            .bind(("rtype", link.relation_type.to_string()))
            .bind(("strength", link.strength))
            .bind(("rationale", link.rationale.clone()))
            // Bind the enums directly (serde → bare "consolidation"/"pending"
            // strings). serde_json::to_string would bind a QUOTED string,
            // which then fails enum deserialization on read-back.
            .bind(("source", link.source.clone()))
            .bind(("status", link.status.clone()))
            .bind(("created_at", link.created_at))
            .bind(("resolved_at", link.resolved_at))
            .await?
            .check()?;
        Ok(true)
    }

    // -- Per-row reads + raw status setter for P2P sync (P2) ---

    async fn get_milestone(&self, id: &str) -> DbResult<Milestone> {
        let (table, key) = parse_and_validate(id, "milestone")?;
        let m: Option<Milestone> = self.db.select((table, key)).await?;
        m.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn get_relationship(&self, id: &str) -> DbResult<RelatedTo> {
        let (table, key) = parse_and_validate(id, "related_to")?;
        let r: Option<RelatedTo> = self.db.select((table, key)).await?;
        r.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn get_suggested_link(&self, id: &str) -> DbResult<SuggestedLink> {
        let (table, key) = parse_and_validate(id, "suggested_link")?;
        let l: Option<SuggestedLink> = self.db.select((table, key)).await?;
        l.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_all_suggested_links(&self) -> DbResult<Vec<SuggestedLink>> {
        let mut result = self.db.query("SELECT * FROM suggested_link").await?;
        let links: Vec<SuggestedLink> = result.take(0)?;
        Ok(links)
    }

    async fn set_suggested_link_status(
        &self,
        id: &str,
        status: SuggestionStatus,
        resolved_at: Option<DateTime<Utc>>,
    ) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "suggested_link")?;
        let mut result = self
            .db
            .query("UPDATE type::thing($table, $key) SET status = $status, resolved_at = $resolved_at RETURN AFTER")
            .bind(("table", table.to_string()))
            .bind(("key", key.to_string()))
            // Bind the enum directly — see create_suggested_link_with_id.
            .bind(("status", status))
            .bind(("resolved_at", resolved_at))
            .await?;
        let updated: Vec<SuggestedLink> = result.take(0)?;
        if updated.is_empty() {
            return Err(DbError::NotFound(id.to_string()));
        }
        Ok(())
    }

    // -- Sync-scope lists (tombstones included, H-p2p1) --

    async fn list_documents_including_deleted(&self) -> DbResult<Vec<Document>> {
        let mut result = self
            .db
            .query("SELECT * FROM document ORDER BY created_at DESC")
            .await?;
        let docs: Vec<Document> = result.take(0)?;
        Ok(docs)
    }

    async fn list_threads_including_deleted(&self) -> DbResult<Vec<Thread>> {
        let mut result = self.db.query("SELECT * FROM thread").await?;
        let threads: Vec<Thread> = result.take(0)?;
        Ok(threads)
    }

    // FC3 (spec ch. 03; item 9): the remembered answers to « which one? »,
    // one row per name, in table `thread_choice`. This store keeps what it is
    // given: through the encrypted layer, a blind index for the name and a
    // sealed body. Table `thread_choice` is not in the sync manifest.
    async fn remember_thread_choice(&self, choice: &crate::schema::ThreadChoice) -> DbResult<()> {
        let mut row = choice.clone();
        row.name = choice_key(&choice.name);
        self.db
            .query("DELETE thread_choice WHERE name = $name; CREATE thread_choice CONTENT $row")
            .bind(("name", row.name.clone()))
            .bind(("row", row))
            .await?
            .check()?;
        Ok(())
    }

    async fn thread_choice(&self, name: &str) -> DbResult<Option<crate::schema::ThreadChoice>> {
        let mut result = self
            .db
            .query("SELECT name, chosen, among FROM thread_choice WHERE name = $name LIMIT 1")
            .bind(("name", choice_key(name)))
            .await?;
        let rows: Vec<crate::schema::ThreadChoice> = result.take(0)?;
        Ok(rows.into_iter().next())
    }

    async fn forget_thread_choice(&self, name: &str) -> DbResult<()> {
        self.db
            .query("DELETE thread_choice WHERE name = $name")
            .bind(("name", choice_key(name)))
            .await?
            .check()?;
        Ok(())
    }

    async fn list_thread_choices_raw(&self) -> DbResult<Vec<serde_json::Value>> {
        let mut result = self.db.query("SELECT name, chosen, among FROM thread_choice").await?;
        let rows: Vec<crate::schema::ThreadChoice> = result.take(0)?;
        rows.into_iter()
            .map(|r| serde_json::to_value(r).map_err(|e| DbError::Query(format!("thread_choice row: {e}"))))
            .collect()
    }

    async fn list_entities_including_deleted(&self) -> DbResult<Vec<Entity>> {
        let mut result = self.db.query("SELECT * FROM entity ORDER BY name ASC").await?;
        let entities: Vec<Entity> = result.take(0)?;
        Ok(entities)
    }

    async fn list_pii_records_including_deleted(&self) -> DbResult<Vec<PiiRecord>> {
        let mut result = self
            .db
            .query("SELECT * FROM pii_record ORDER BY discovered_at DESC")
            .await?;
        let recs: Vec<PiiRecord> = result.take(0)?;
        Ok(recs)
    }

    async fn put_mail_addition(&self, id: &str, row: MailAddition) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "mail_addition")?;
        let mut payload = row;
        payload.id = None;
        let _: Option<MailAddition> = self.db.upsert((table, key)).content(payload).await?;
        Ok(())
    }

    async fn get_mail_addition(&self, id: &str) -> DbResult<MailAddition> {
        let (table, key) = parse_and_validate(id, "mail_addition")?;
        let row: Option<MailAddition> = self.db.select((table, key)).await?;
        row.ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_mail_additions_including_deleted(&self) -> DbResult<Vec<MailAddition>> {
        let mut result = self.db.query("SELECT * FROM mail_addition").await?;
        let rows: Vec<MailAddition> = result.take(0)?;
        Ok(rows)
    }

    async fn list_contacts_including_deleted(&self) -> DbResult<Vec<Contact>> {
        let mut result = self.db.query("SELECT * FROM contact ORDER BY name ASC").await?;
        let contacts: Vec<Contact> = result.take(0)?;
        Ok(contacts)
    }

    async fn list_messages_including_deleted(&self) -> DbResult<Vec<Message>> {
        let mut result = self
            .db
            .query("SELECT * FROM message ORDER BY sent_at DESC")
            .await?;
        let msgs: Vec<Message> = result.take(0)?;
        Ok(msgs)
    }

    async fn list_conversations_including_deleted(&self) -> DbResult<Vec<Conversation>> {
        let mut result = self.db.query("SELECT * FROM conversation").await?;
        let convs: Vec<Conversation> = result.take(0)?;
        Ok(convs)
    }

    // -- Document service support (C-DOC) ---

    async fn update_document_fields(&self, id: &str, patch: DocumentPatch) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "document")?;
        // One MERGE statement: every field of the patch lands, or none does.
        let updated: Option<Document> = self.db.update((table, key)).merge(patch).await?;
        updated.map(|_| ()).ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn insert_commit(&self, commit: Commit) -> DbResult<Commit> {
        let mut c = commit;
        c.id = None;
        let created: Option<Commit> = self.db.create("commit").content(c).await?;
        created.ok_or_else(|| DbError::Query("Failed to insert commit".into()))
    }

    async fn delete_document_commits(&self, doc_id: &str) -> DbResult<u64> {
        let mut resp = self
            .db
            .query("DELETE FROM commit WHERE document_id = $doc_id RETURN BEFORE")
            .bind(("doc_id", doc_id.to_string()))
            .await?
            .check()?;
        let gone: Vec<Commit> = resp.take(0)?;
        Ok(gone.len() as u64)
    }

    async fn delete_document_relationships(&self, doc_id: &str) -> DbResult<u64> {
        // Record links compare against a Thing, not a bound string (C2).
        let id = id_to_thing(doc_id);
        let mut resp = self
            .db
            .query("DELETE FROM related_to WHERE in = $id OR out = $id RETURN BEFORE")
            .bind(("id", id))
            .await?
            .check()?;
        let gone: Vec<RelatedTo> = resp.take(0)?;
        Ok(gone.len() as u64)
    }

    async fn delete_document_suggested_links(&self, doc_id: &str) -> DbResult<u64> {
        let id = id_to_thing(doc_id);
        let mut resp = self
            .db
            .query("DELETE FROM suggested_link WHERE in = $id OR out = $id RETURN BEFORE")
            .bind(("id", id))
            .await?
            .check()?;
        let gone: Vec<SuggestedLink> = resp.take(0)?;
        Ok(gone.len() as u64)
    }

    async fn delete_pii_record(&self, id: &str) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "pii_record")?;
        let _: Option<PiiRecord> = self.db.delete((table, key)).await?;
        Ok(())
    }

    async fn set_purge_marker(&self, marker: PurgeMarker) -> DbResult<()> {
        let key = purge_marker_key(&marker.document_id);
        let mut m = marker;
        m.id = None;
        let _: Option<PurgeMarker> = self.db.upsert(("purge_marker", key)).content(m).await?;
        Ok(())
    }

    async fn get_purge_marker(&self, document_id: &str) -> DbResult<Option<PurgeMarker>> {
        let key = purge_marker_key(document_id);
        let m: Option<PurgeMarker> = self.db.select(("purge_marker", key)).await?;
        Ok(m)
    }

    async fn list_purge_markers(&self) -> DbResult<Vec<PurgeMarker>> {
        let mut result = self.db.query("SELECT * FROM purge_marker").await?;
        let markers: Vec<PurgeMarker> = result.take(0)?;
        Ok(markers)
    }

    async fn get_store_record(&self, key: &str) -> DbResult<Option<String>> {
        let key = store_record_key(key)?;
        let r: Option<StoreRecordRow> = self.db.select(("store_record", key)).await?;
        Ok(r.map(|r| r.value))
    }

    async fn put_store_record(&self, key: &str, value: &str) -> DbResult<()> {
        let key = store_record_key(key)?;
        let _: Option<StoreRecordRow> = self
            .db
            .upsert(("store_record", key))
            .content(StoreRecordRow { value: value.to_string(), value_nonce: None })
            .await?;
        Ok(())
    }

    async fn put_store_record_sealed(&self, key: &str, ciphertext: &str, nonce: &str) -> DbResult<()> {
        let key = store_record_key(key)?;
        let _: Option<StoreRecordRow> = self
            .db
            .upsert(("store_record", key))
            .content(StoreRecordRow { value: ciphertext.to_string(), value_nonce: Some(nonce.to_string()) })
            .await?;
        Ok(())
    }

    async fn get_store_record_sealed(&self, key: &str) -> DbResult<Option<(String, Option<String>)>> {
        let key = store_record_key(key)?;
        let r: Option<StoreRecordRow> = self.db.select(("store_record", key)).await?;
        Ok(r.map(|r| (r.value, r.value_nonce)))
    }

    async fn update_conversation_title(&self, id: &str, title: &str) -> DbResult<()> {
        let (table, key) = parse_and_validate(id, "conversation")?;
        let updated: Option<Conversation> = self
            .db
            .update((table, key))
            .merge(serde_json::json!({ "title": title, "title_nonce": null }))
            .await?;
        updated.map(|_| ()).ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn remove_contact_address(
        &self,
        contact_id: &str,
        channel: ChannelType,
        address: &str,
    ) -> DbResult<Contact> {
        let (table, key) = parse_and_validate(contact_id, "contact")?;
        let current: Option<Contact> = self.db.select((table, key)).await?;
        let mut contact = current.ok_or_else(|| DbError::NotFound(contact_id.to_string()))?;
        contact.addresses.retain(|a| !(a.channel == channel && a.address == address));
        contact.modified_at = Utc::now();
        let updated: Option<Contact> = self.db.update((table, key)).content(contact).await?;
        updated.ok_or_else(|| DbError::Query("Failed to remove contact address".into()))
    }
}

/// A store record (`store_record:<key>`, `GraphDB::get_store_record`). Sealed
/// by the encrypted layer (M8): `value` is then the ciphertext and
/// `value_nonce` its nonce; `None` for a value written in clear.
#[derive(serde::Serialize, serde::Deserialize)]
struct StoreRecordRow {
    value: String,
    #[serde(default)]
    value_nonce: Option<String>,
}

/// A store record's key, checked: lowercase ASCII letters, digits and `_`.
fn store_record_key(key: &str) -> DbResult<String> {
    if key.is_empty() || !key.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_') {
        return Err(DbError::Query(format!("invalid store record key: {key:?}")));
    }
    Ok(key.to_string())
}

/// The record key of a document's purge marker: the document id's key, so a
/// marker is found by the document id alone.
fn purge_marker_key(document_id: &str) -> String {
    match document_id.split_once(':') {
        Some(("document", key)) => key.to_string(),
        _ => document_id.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn setup_db() -> SurrealGraphDB {
        let db = SurrealGraphDB::new(StorageMode::Memory).await.unwrap();
        db.connect().await.unwrap();
        db.init_schema().await.unwrap();
        db
    }

    /// A store record (C-DOC adoption step 6): absent until written, replaced
    /// by a later write, one per key; a key outside `[a-z0-9_]` is refused.
    #[tokio::test]
    async fn store_records_are_kept_per_key_and_replaced() {
        let db = setup_db().await;
        assert_eq!(db.get_store_record("doc_format_v2_migration").await.unwrap(), None);
        db.put_store_record("doc_format_v2_migration", r#"{"converted":2}"#).await.unwrap();
        db.put_store_record("other_record", "x").await.unwrap();
        db.put_store_record("doc_format_v2_migration", r#"{"converted":3}"#).await.unwrap();
        assert_eq!(
            db.get_store_record("doc_format_v2_migration").await.unwrap().as_deref(),
            Some(r#"{"converted":3}"#)
        );
        assert_eq!(db.get_store_record("other_record").await.unwrap().as_deref(), Some("x"));
        // Sealed (M8): ciphertext and nonce in the row; a clear write replaces
        // both, so no stale nonce is left beside a clear value.
        db.put_store_record_sealed("other_record", "Y3Q=", "bm9uY2U=").await.unwrap();
        assert_eq!(
            db.get_store_record_sealed("other_record").await.unwrap(),
            Some(("Y3Q=".to_string(), Some("bm9uY2U=".to_string())))
        );
        db.put_store_record("other_record", "x").await.unwrap();
        assert_eq!(db.get_store_record_sealed("other_record").await.unwrap(), Some(("x".to_string(), None)));
        assert_eq!(db.get_store_record_sealed("absent").await.unwrap(), None);
        for bad in ["", "Upper", "a:b", "a-b", "x y"] {
            assert!(db.put_store_record(bad, "v").await.is_err(), "{bad:?}");
            assert!(db.get_store_record(bad).await.is_err(), "{bad:?}");
        }
    }

    #[tokio::test]
    async fn test_create_and_get_document() {
        let db = setup_db().await;
        let doc = Document::new(
            "Test Doc".into(),
            "thread:test".into(),
            true,
        );
        let created = db.create_document(doc).await.unwrap();
        assert!(created.id.is_some());
        assert_eq!(created.title, "Test Doc");

        let id = created.id_string().unwrap();
        let fetched = db.get_document(&id).await.unwrap();
        assert_eq!(fetched.title, "Test Doc");
        assert!(fetched.is_owned);
    }

    #[tokio::test]
    async fn test_list_documents_all() {
        let db = setup_db().await;
        for i in 0..3 {
            let doc = Document::new(
                format!("Doc {i}"),
                "thread:test".into(),
                true,
            );
            db.create_document(doc).await.unwrap();
        }
        let docs = db.list_documents(None).await.unwrap();
        assert_eq!(docs.len(), 3);
    }

    #[tokio::test]
    async fn test_list_documents_by_thread() {
        let db = setup_db().await;
        let doc_a = Document::new("A".into(), "thread:alpha".into(), true);
        let doc_b = Document::new("B".into(), "thread:beta".into(), true);
        db.create_document(doc_a).await.unwrap();
        db.create_document(doc_b).await.unwrap();

        let alpha_docs = db.list_documents(Some("thread:alpha")).await.unwrap();
        assert_eq!(alpha_docs.len(), 1);
        assert_eq!(alpha_docs[0].title, "A");
    }

    #[tokio::test]
    async fn test_update_document() {
        let db = setup_db().await;
        let doc = Document::new("Original".into(), "thread:t".into(), true);
        let created = db.create_document(doc).await.unwrap();
        let id = created.id_string().unwrap();

        let updated = db
            .update_document(&id, Some("Updated Title"), Some("New content"))
            .await
            .unwrap();
        assert_eq!(updated.title, "Updated Title");
        assert_eq!(updated.content, "New content");
    }

    #[tokio::test]
    async fn test_delete_document() {
        let db = setup_db().await;
        let doc = Document::new("ToDelete".into(), "thread:t".into(), true);
        let created = db.create_document(doc).await.unwrap();
        let id = created.id_string().unwrap();

        db.delete_document(&id).await.unwrap();

        let result = db.get_document(&id).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_create_and_list_threads() {
        let db = setup_db().await;
        let t1 = Thread::new("Research".into(), "Research notes".into());
        let t2 = Thread::new("Development".into(), "Dev stuff".into());
        db.create_thread(t1).await.unwrap();
        db.create_thread(t2).await.unwrap();

        let threads = db.list_threads().await.unwrap();
        assert_eq!(threads.len(), 2);
    }

    #[tokio::test]
    async fn test_get_thread() {
        let db = setup_db().await;
        let t = Thread::new("MyThread".into(), "desc".into());
        let created = db.create_thread(t).await.unwrap();
        let id = created.id_string().unwrap();

        let fetched = db.get_thread(&id).await.unwrap();
        assert_eq!(fetched.name, "MyThread");
    }

    #[tokio::test]
    async fn test_create_and_list_relationships() {
        let db = setup_db().await;
        let doc1 = Document::new("Doc1".into(), "thread:t".into(), true);
        let doc2 = Document::new("Doc2".into(), "thread:t".into(), true);
        let d1 = db.create_document(doc1).await.unwrap();
        let d2 = db.create_document(doc2).await.unwrap();
        let id1 = d1.id_string().unwrap();
        let id2 = d2.id_string().unwrap();

        let rel = db
            .create_relationship(&id1, &id2, RelationType::References, 0.8)
            .await
            .unwrap();
        assert!(rel.id.is_some());

        let outgoing = db.list_outgoing_relationships(&id1).await.unwrap();
        assert_eq!(outgoing.len(), 1);
        let incoming = db.list_incoming_relationships(&id2).await.unwrap();
        assert_eq!(incoming.len(), 1);
    }

    #[tokio::test]
    async fn test_commit_document() {
        let db = setup_db().await;
        let doc = Document::new("Snap".into(), "thread:t".into(), true);
        let created = db.create_document(doc).await.unwrap();
        let doc_id = created.id_string().unwrap();

        let commit = db.commit_document(&doc_id, "Initial commit").await.unwrap();
        assert!(commit.id.is_some());
        assert_eq!(commit.message, "Initial commit");
        assert_eq!(commit.document_id, doc_id);
        assert_eq!(commit.snapshot.title, "Snap");
        assert!(commit.parent_commit.is_none());

        // head_commit should be updated
        let fetched = db.get_document(&doc_id).await.unwrap();
        assert_eq!(fetched.head_commit, commit.id_string());
    }

    #[tokio::test]
    async fn test_commit_document_creates_chain() {
        let db = setup_db().await;
        let doc = Document::new("Chain".into(), "thread:t".into(), true);
        let created = db.create_document(doc).await.unwrap();
        let doc_id = created.id_string().unwrap();

        let c1 = db.commit_document(&doc_id, "First").await.unwrap();
        let c1_id = c1.id_string().unwrap();
        assert!(c1.parent_commit.is_none());

        let c2 = db.commit_document(&doc_id, "Second").await.unwrap();
        assert_eq!(c2.parent_commit, Some(c1_id));
    }

    #[tokio::test]
    async fn test_list_document_commits() {
        let db = setup_db().await;
        let doc = Document::new("D".into(), "thread:t".into(), true);
        let created = db.create_document(doc).await.unwrap();
        let doc_id = created.id_string().unwrap();

        db.commit_document(&doc_id, "First").await.unwrap();
        db.commit_document(&doc_id, "Second").await.unwrap();

        let commits = db.list_document_commits(&doc_id).await.unwrap();
        assert_eq!(commits.len(), 2);
        assert_eq!(commits[0].message, "Second");
    }

    #[tokio::test]
    async fn test_get_commit() {
        let db = setup_db().await;
        let doc = Document::new("G".into(), "thread:t".into(), true);
        let created = db.create_document(doc).await.unwrap();
        let doc_id = created.id_string().unwrap();

        let commit = db.commit_document(&doc_id, "Snapshot").await.unwrap();
        let commit_id = commit.id_string().unwrap();

        let fetched = db.get_commit(&commit_id).await.unwrap();
        assert_eq!(fetched.message, "Snapshot");
        assert_eq!(fetched.snapshot.title, "G");
    }

    #[tokio::test]
    async fn test_restore_document() {
        let db = setup_db().await;
        let doc = Document::new("Original".into(), "thread:t".into(), true);
        let created = db.create_document(doc).await.unwrap();
        let doc_id = created.id_string().unwrap();

        // Commit v1
        let c1 = db.commit_document(&doc_id, "v1").await.unwrap();
        let c1_id = c1.id_string().unwrap();

        // Modify document
        db.update_document(&doc_id, Some("Modified"), None).await.unwrap();
        db.commit_document(&doc_id, "v2").await.unwrap();

        // Restore to v1
        let restored = db.restore_document(&doc_id, &c1_id).await.unwrap();
        assert_eq!(restored.title, "Original");

        // Should have created a restore commit
        let commits = db.list_document_commits(&doc_id).await.unwrap();
        assert!(commits[0].message.contains("Restored from"));
    }

    #[tokio::test]
    async fn test_update_thread() {
        let db = setup_db().await;
        let t = Thread::new("Original".into(), "desc".into());
        let created = db.create_thread(t).await.unwrap();
        let id = created.id_string().unwrap();

        let updated = db
            .update_thread(&id, Some("Renamed"), None)
            .await
            .unwrap();
        assert_eq!(updated.name, "Renamed");
        assert_eq!(updated.description, "desc");
    }

    #[tokio::test]
    async fn test_delete_thread() {
        let db = setup_db().await;
        let t = Thread::new("ToDelete".into(), "d".into());
        let created = db.create_thread(t).await.unwrap();
        let id = created.id_string().unwrap();

        db.delete_thread(&id).await.unwrap();

        let result = db.get_thread(&id).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_move_document_to_thread() {
        let db = setup_db().await;
        let t1 = Thread::new("Thread A".into(), "".into());
        let t2 = Thread::new("Thread B".into(), "".into());
        let created_t1 = db.create_thread(t1).await.unwrap();
        let created_t2 = db.create_thread(t2).await.unwrap();
        let tid1 = created_t1.id_string().unwrap();
        let tid2 = created_t2.id_string().unwrap();

        let doc = Document::new("Movable".into(), tid1.clone(), true);
        let created = db.create_document(doc).await.unwrap();
        let doc_id = created.id_string().unwrap();
        assert_eq!(created.thread_id, tid1);

        let moved = db.move_document_to_thread(&doc_id, &tid2).await.unwrap();
        assert_eq!(moved.thread_id, tid2);

        let fetched = db.get_document(&doc_id).await.unwrap();
        assert_eq!(fetched.thread_id, tid2);
    }

    #[tokio::test]
    async fn test_get_nonexistent_document() {
        let db = setup_db().await;
        let result = db.get_document("document:nonexistent").await;
        assert!(result.is_err());
        match result.unwrap_err() {
            DbError::NotFound(_) => {}
            other => panic!("Expected NotFound, got: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_invalid_id_format() {
        let db = setup_db().await;
        let result = db.get_document("nocolon").await;
        assert!(result.is_err());
        match result.unwrap_err() {
            DbError::InvalidId(_) => {}
            other => panic!("Expected InvalidId, got: {other:?}"),
        }
    }

    // -- Soft delete tests ---

    #[tokio::test]
    async fn test_soft_delete_document() {
        let db = setup_db().await;
        let doc = Document::new("SoftDel".into(), "thread:t".into(), true);
        let created = db.create_document(doc).await.unwrap();
        let id = created.id_string().unwrap();

        db.soft_delete_document(&id).await.unwrap();

        // Document should not appear in list
        let docs = db.list_documents(None).await.unwrap();
        assert!(docs.iter().all(|d| d.id_string().as_deref() != Some(id.as_str())));

        // But get_document still works (it doesn't filter)
        let fetched = db.get_document(&id).await.unwrap();
        assert!(fetched.deleted_at.is_some());
    }

    #[tokio::test]
    async fn test_restore_soft_deleted_document() {
        let db = setup_db().await;
        let doc = Document::new("Restore".into(), "thread:t".into(), true);
        let created = db.create_document(doc).await.unwrap();
        let id = created.id_string().unwrap();

        db.soft_delete_document(&id).await.unwrap();
        let restored = db.restore_soft_deleted_document(&id).await.unwrap();
        assert!(restored.deleted_at.is_none());

        // Should appear in list again
        let docs = db.list_documents(None).await.unwrap();
        assert!(docs.iter().any(|d| d.id_string().as_deref() == Some(id.as_str())));
    }

    #[tokio::test]
    async fn test_soft_delete_thread() {
        let db = setup_db().await;
        let t = Thread::new("SoftDelThread".into(), "d".into());
        let created = db.create_thread(t).await.unwrap();
        let id = created.id_string().unwrap();

        db.soft_delete_thread(&id).await.unwrap();

        let threads = db.list_threads().await.unwrap();
        assert!(threads.iter().all(|t| t.id_string().as_deref() != Some(id.as_str())));
    }

    #[tokio::test]
    async fn test_restore_soft_deleted_thread() {
        let db = setup_db().await;
        let t = Thread::new("RestoreThread".into(), "d".into());
        let created = db.create_thread(t).await.unwrap();
        let id = created.id_string().unwrap();

        db.soft_delete_thread(&id).await.unwrap();
        let restored = db.restore_soft_deleted_thread(&id).await.unwrap();
        assert!(restored.deleted_at.is_none());

        let threads = db.list_threads().await.unwrap();
        assert!(threads.iter().any(|t| t.id_string().as_deref() == Some(id.as_str())));
    }

    /// C-MERGE MG1 (spec ch. 03, v2.0.109; B1 test author): the store keeps a
    /// merged thread's three fields — its end date, the thread it was merged
    /// into and the merge stamp — through a whole-record write, and lists the
    /// thread among the live ones (« the source is not deleted »). Replaces
    /// `test_merge_threads`, which held the merge of v0.0.12 (documents moved,
    /// source soft-deleted), contradicted by MG1.
    #[tokio::test]
    async fn test_a_merged_thread_keeps_its_merge_fields() {
        let db = setup_db().await;
        let target = db.create_thread(Thread::new("Target".into(), "".into())).await.unwrap();
        let source = db.create_thread(Thread::new("Source".into(), "".into())).await.unwrap();
        let tid = target.id_string().unwrap();
        let sid = source.id_string().unwrap();
        let at = chrono::DateTime::parse_from_rfc3339("2026-11-17T10:00:00.123Z").unwrap().with_timezone(&Utc);
        let mut ended = db.get_thread(&sid).await.unwrap();
        ended.ended_at = Some(at);
        ended.merged_into = Some(tid.clone());
        ended.merge_stamp = Some(format!("{}:0:device-a", at.timestamp_millis()));
        db.put_thread(ended).await.unwrap();

        let back = db.get_thread(&sid).await.unwrap();
        assert_eq!(back.ended_at, Some(at));
        assert_eq!(back.merged_into.as_deref(), Some(tid.as_str()));
        assert_eq!(back.merge_stamp, Some(format!("{}:0:device-a", at.timestamp_millis())));
        let live: Vec<String> = db.list_threads().await.unwrap().iter().filter_map(|t| t.id_string()).collect();
        assert!(live.contains(&sid) && live.contains(&tid), "both threads are listed: {live:?}");
        let target_back = db.get_thread(&tid).await.unwrap();
        assert_eq!((target_back.ended_at, target_back.merged_into, target_back.merge_stamp), (None, None, None));
    }

    #[tokio::test]
    async fn test_split_thread() {
        let db = setup_db().await;
        let t = Thread::new("Original".into(), "".into());
        let ct = db.create_thread(t).await.unwrap();
        let tid = ct.id_string().unwrap();

        let d1 = Document::new("Keep".into(), tid.clone(), true);
        let d2 = Document::new("Split".into(), tid.clone(), true);
        let cd1 = db.create_document(d1).await.unwrap();
        let cd2 = db.create_document(d2).await.unwrap();
        let did2 = cd2.id_string().unwrap();
        let _did1 = cd1.id_string().unwrap();

        let new_thread = db
            .split_thread(&tid, &[did2.clone()], "New Thread")
            .await
            .unwrap();
        let new_tid = new_thread.id_string().unwrap();
        assert_eq!(new_thread.name, "New Thread");

        // Original thread should have 1 doc
        let orig_docs = db.list_documents(Some(&tid)).await.unwrap();
        assert_eq!(orig_docs.len(), 1);
        assert_eq!(orig_docs[0].title, "Keep");

        // New thread should have 1 doc
        let new_docs = db.list_documents(Some(&new_tid)).await.unwrap();
        assert_eq!(new_docs.len(), 1);
        assert_eq!(new_docs[0].title, "Split");
    }

    #[tokio::test]
    async fn test_list_documents_excludes_soft_deleted() {
        let db = setup_db().await;
        let doc1 = Document::new("Active".into(), "thread:t".into(), true);
        let doc2 = Document::new("Deleted".into(), "thread:t".into(), true);
        db.create_document(doc1).await.unwrap();
        let created2 = db.create_document(doc2).await.unwrap();
        let id2 = created2.id_string().unwrap();

        db.soft_delete_document(&id2).await.unwrap();

        let docs = db.list_documents(None).await.unwrap();
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].title, "Active");
    }

    #[tokio::test]
    async fn test_list_documents_by_thread_excludes_soft_deleted() {
        let db = setup_db().await;
        let doc1 = Document::new("A".into(), "thread:alpha".into(), true);
        let doc2 = Document::new("B".into(), "thread:alpha".into(), true);
        db.create_document(doc1).await.unwrap();
        let created2 = db.create_document(doc2).await.unwrap();
        let id2 = created2.id_string().unwrap();

        db.soft_delete_document(&id2).await.unwrap();

        let docs = db.list_documents(Some("thread:alpha")).await.unwrap();
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].title, "A");
    }

    #[tokio::test]
    async fn test_create_and_list_milestones() {
        let db = setup_db().await;
        let t = Thread::new("Research".into(), "".into());
        let ct = db.create_thread(t).await.unwrap();
        let tid = ct.id_string().unwrap();

        let m1 = Milestone::new("Alpha release".into(), tid.clone(), "First release".into());
        let m2 = Milestone::new("Beta release".into(), tid.clone(), "Second release".into());
        let cm1 = db.create_milestone(m1).await.unwrap();
        db.create_milestone(m2).await.unwrap();

        assert!(cm1.id.is_some());
        assert_eq!(cm1.title, "Alpha release");

        let milestones = db.list_milestones(&tid).await.unwrap();
        assert_eq!(milestones.len(), 2);
    }

    #[tokio::test]
    async fn test_delete_milestone() {
        let db = setup_db().await;
        let t = Thread::new("Dev".into(), "".into());
        let ct = db.create_thread(t).await.unwrap();
        let tid = ct.id_string().unwrap();

        let m = Milestone::new("v1.0".into(), tid.clone(), "".into());
        let created = db.create_milestone(m).await.unwrap();
        let mid = created.id_string().unwrap();

        db.delete_milestone(&mid).await.unwrap();

        let milestones = db.list_milestones(&tid).await.unwrap();
        assert!(milestones.is_empty());
    }

    #[tokio::test]
    async fn test_purge_deleted() {
        let db = setup_db().await;
        let doc = Document::new("PurgeMe".into(), "thread:t".into(), true);
        let created = db.create_document(doc).await.unwrap();
        let id = created.id_string().unwrap();

        // Soft delete with a past timestamp to simulate expiry
        let (table, key) = id.split_once(':').unwrap();
        let mut fetched: Document = db.get_document(&id).await.unwrap();
        let old_time = chrono::Utc::now() - chrono::Duration::days(31);
        fetched.deleted_at = Some(old_time.to_rfc3339());
        let _: Option<Document> = db.db.update((table, key)).content(fetched).await.unwrap();

        // Purge with 30-day max age
        let _ = db
            .purge_deleted(std::time::Duration::from_secs(30 * 24 * 3600))
            .await
            .unwrap();

        // Document should be gone
        let result = db.get_document(&id).await;
        assert!(result.is_err());
    }

    // -- Contact tests ---

    #[tokio::test]
    async fn test_create_and_get_contact() {
        let db = setup_db().await;
        let contact = Contact::new("Alice".into(), false);
        let created = db.create_contact(contact).await.unwrap();
        assert!(created.id.is_some());
        assert_eq!(created.name, "Alice");

        let id = created.id_string().unwrap();
        let fetched = db.get_contact(&id).await.unwrap();
        assert_eq!(fetched.name, "Alice");
        assert!(!fetched.is_owned);
    }

    #[tokio::test]
    async fn test_list_contacts() {
        let db = setup_db().await;
        db.create_contact(Contact::new("Alice".into(), false)).await.unwrap();
        db.create_contact(Contact::new("Bob".into(), false)).await.unwrap();

        let contacts = db.list_contacts().await.unwrap();
        assert_eq!(contacts.len(), 2);
    }

    #[tokio::test]
    async fn test_update_contact() {
        let db = setup_db().await;
        let created = db.create_contact(Contact::new("Alice".into(), false)).await.unwrap();
        let id = created.id_string().unwrap();

        let updated = db.update_contact(&id, Some("Alicia"), Some("A friend"), None).await.unwrap();
        assert_eq!(updated.name, "Alicia");
        assert_eq!(updated.notes, "A friend");
    }

    #[tokio::test]
    async fn test_soft_delete_contact() {
        let db = setup_db().await;
        let created = db.create_contact(Contact::new("ToDelete".into(), false)).await.unwrap();
        let id = created.id_string().unwrap();

        db.soft_delete_contact(&id).await.unwrap();

        let contacts = db.list_contacts().await.unwrap();
        assert!(contacts.is_empty());

        // Still fetchable directly
        let fetched = db.get_contact(&id).await.unwrap();
        assert!(fetched.deleted_at.is_some());
    }

    #[tokio::test]
    async fn test_add_contact_address_and_find() {
        use crate::schema::{ChannelAddress, ChannelType};
        let db = setup_db().await;
        let created = db.create_contact(Contact::new("Alice".into(), false)).await.unwrap();
        let id = created.id_string().unwrap();

        let addr = ChannelAddress {
            channel: ChannelType::Email,
            address: "alice@example.com".into(),
            display_name: Some("Alice".into()),
            is_primary: true,
        };
        let updated = db.add_contact_address(&id, addr).await.unwrap();
        assert_eq!(updated.addresses.len(), 1);
        assert_eq!(updated.addresses[0].address, "alice@example.com");

        let found = db.find_contact_by_address("alice@example.com").await.unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().name, "Alice");

        let not_found = db.find_contact_by_address("nobody@example.com").await.unwrap();
        assert!(not_found.is_none());
    }

    #[tokio::test]
    async fn test_delete_contact() {
        let db = setup_db().await;
        let created = db.create_contact(Contact::new("Delete".into(), false)).await.unwrap();
        let id = created.id_string().unwrap();

        db.delete_contact(&id).await.unwrap();
        assert!(db.get_contact(&id).await.is_err());
    }

    // -- Message tests ---

    #[tokio::test]
    async fn test_create_and_get_message() {
        use crate::schema::{ChannelType, MessageDirection};
        let db = setup_db().await;
        let msg = Message::new(
            "conversation:1".into(),
            ChannelType::Email,
            MessageDirection::Inbound,
            "contact:alice".into(),
            vec!["contact:me".into()],
            "Hello!".into(),
        );
        let created = db.create_message(msg).await.unwrap();
        assert!(created.id.is_some());
        assert_eq!(created.body, "Hello!");

        let id = created.id_string().unwrap();
        let fetched = db.get_message(&id).await.unwrap();
        assert_eq!(fetched.body, "Hello!");
        assert_eq!(fetched.read_status, ReadStatus::Unread);
    }

    #[tokio::test]
    async fn test_list_messages_pagination() {
        use crate::schema::{ChannelType, MessageDirection};
        let db = setup_db().await;

        for i in 0..5 {
            let msg = Message::new(
                "conversation:1".into(),
                ChannelType::Email,
                MessageDirection::Inbound,
                "contact:alice".into(),
                vec!["contact:me".into()],
                format!("Message {i}"),
            );
            db.create_message(msg).await.unwrap();
        }

        // List with limit
        let msgs = db.list_messages("conversation:1", None, 3).await.unwrap();
        assert_eq!(msgs.len(), 3);

        // List all
        let all = db.list_messages("conversation:1", None, 100).await.unwrap();
        assert_eq!(all.len(), 5);
    }

    #[tokio::test]
    async fn test_update_message_read_status() {
        use crate::schema::{ChannelType, MessageDirection};
        let db = setup_db().await;
        let msg = Message::new(
            "conversation:1".into(),
            ChannelType::Email,
            MessageDirection::Inbound,
            "contact:alice".into(),
            vec!["contact:me".into()],
            "Read me".into(),
        );
        let created = db.create_message(msg).await.unwrap();
        let id = created.id_string().unwrap();
        assert_eq!(created.read_status, ReadStatus::Unread);

        let updated = db.update_message_read_status(&id, ReadStatus::Read).await.unwrap();
        assert_eq!(updated.read_status, ReadStatus::Read);
    }

    #[tokio::test]
    async fn test_search_messages() {
        use crate::schema::{ChannelType, MessageDirection};
        let db = setup_db().await;

        let msg1 = Message::new(
            "conversation:1".into(),
            ChannelType::Email,
            MessageDirection::Inbound,
            "contact:alice".into(),
            vec!["contact:me".into()],
            "Meeting tomorrow at 3pm".into(),
        );
        let msg2 = Message::new(
            "conversation:1".into(),
            ChannelType::Email,
            MessageDirection::Outbound,
            "contact:me".into(),
            vec!["contact:alice".into()],
            "Sounds good!".into(),
        );
        db.create_message(msg1).await.unwrap();
        db.create_message(msg2).await.unwrap();

        let found = db.search_messages("Meeting").await.unwrap();
        assert_eq!(found.len(), 1);
        assert!(found[0].body.contains("Meeting"));

        let none = db.search_messages("nonexistent").await.unwrap();
        assert!(none.is_empty());
    }

    #[tokio::test]
    async fn test_delete_message() {
        use crate::schema::{ChannelType, MessageDirection};
        let db = setup_db().await;
        let msg = Message::new(
            "conversation:1".into(),
            ChannelType::Email,
            MessageDirection::Inbound,
            "contact:alice".into(),
            vec!["contact:me".into()],
            "Delete me".into(),
        );
        let created = db.create_message(msg).await.unwrap();
        let id = created.id_string().unwrap();

        db.delete_message(&id).await.unwrap();
        assert!(db.get_message(&id).await.is_err());
    }

    // -- Conversation tests ---

    #[tokio::test]
    async fn test_create_and_get_conversation() {
        use crate::schema::ChannelType;
        let db = setup_db().await;
        let conv = Conversation::new(
            "Chat with Alice".into(),
            ChannelType::Email,
            vec!["contact:alice".into(), "contact:me".into()],
        );
        let created = db.create_conversation(conv).await.unwrap();
        assert!(created.id.is_some());
        assert_eq!(created.title, "Chat with Alice");

        let id = created.id_string().unwrap();
        let fetched = db.get_conversation(&id).await.unwrap();
        assert_eq!(fetched.title, "Chat with Alice");
        assert_eq!(fetched.participant_contact_ids.len(), 2);
    }

    #[tokio::test]
    async fn test_list_conversations() {
        use crate::schema::ChannelType;
        let db = setup_db().await;
        db.create_conversation(Conversation::new(
            "Email chat".into(),
            ChannelType::Email,
            vec!["contact:alice".into()],
        )).await.unwrap();
        db.create_conversation(Conversation::new(
            "SMS chat".into(),
            ChannelType::Sms,
            vec!["contact:bob".into()],
        )).await.unwrap();

        let all = db.list_conversations(None).await.unwrap();
        assert_eq!(all.len(), 2);

        let email_only = db.list_conversations(Some(&ChannelType::Email)).await.unwrap();
        assert_eq!(email_only.len(), 1);
        assert_eq!(email_only[0].title, "Email chat");
    }

    #[tokio::test]
    async fn test_update_conversation_unread() {
        use crate::schema::ChannelType;
        let db = setup_db().await;
        let conv = Conversation::new(
            "Test".into(),
            ChannelType::Email,
            vec!["contact:alice".into()],
        );
        let created = db.create_conversation(conv).await.unwrap();
        let id = created.id_string().unwrap();
        assert_eq!(created.unread_count, 0);

        let updated = db.update_conversation_unread(&id, 5).await.unwrap();
        assert_eq!(updated.unread_count, 5);
    }

    #[tokio::test]
    async fn test_link_conversation_to_thread() {
        use crate::schema::ChannelType;
        let db = setup_db().await;
        let thread = db.create_thread(Thread::new("Linked".into(), "".into())).await.unwrap();
        let tid = thread.id_string().unwrap();

        let conv = Conversation::new(
            "Linkable".into(),
            ChannelType::Email,
            vec!["contact:alice".into()],
        );
        let created = db.create_conversation(conv).await.unwrap();
        let cid = created.id_string().unwrap();
        assert!(created.linked_thread_id.is_none());

        let linked = db.link_conversation_to_thread(&cid, &tid).await.unwrap();
        assert_eq!(linked.linked_thread_id.as_deref(), Some(tid.as_str()));
    }

    #[tokio::test]
    async fn test_delete_conversation() {
        use crate::schema::ChannelType;
        let db = setup_db().await;
        let conv = Conversation::new(
            "Delete me".into(),
            ChannelType::Email,
            vec!["contact:alice".into()],
        );
        let created = db.create_conversation(conv).await.unwrap();
        let id = created.id_string().unwrap();

        db.delete_conversation(&id).await.unwrap();
        assert!(db.get_conversation(&id).await.is_err());
    }

    #[tokio::test]
    async fn test_relation_type_contactof_attachedto() {
        let rt1 = RelationType::ContactOf;
        assert_eq!(rt1.to_string(), "contactof");
        let parsed: RelationType = "contactof".parse().unwrap();
        assert_eq!(parsed, RelationType::ContactOf);

        let rt2 = RelationType::AttachedTo;
        assert_eq!(rt2.to_string(), "attachedto");
        let parsed2: RelationType = "attached_to".parse().unwrap();
        assert_eq!(parsed2, RelationType::AttachedTo);
    }

    #[tokio::test]
    async fn search_documents_by_title_finds_match() {
        let db = setup_db().await;
        let t = Thread::new("T".into(), "".into());
        let t = db.create_thread(t).await.unwrap();
        let tid = t.id_string().unwrap();

        let mut d1 = Document::new("Meeting Notes".into(), tid.clone(), true);
        d1.content = "some content".into();
        db.create_document(d1).await.unwrap();

        let mut d2 = Document::new("Grocery List".into(), tid.clone(), true);
        d2.content = "milk, eggs".into();
        db.create_document(d2).await.unwrap();

        let mut d3 = Document::new("Meeting Agenda".into(), tid.clone(), true);
        d3.content = "agenda items".into();
        db.create_document(d3).await.unwrap();

        let results = db.search_documents_by_title("meeting").await.unwrap();
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|d| d.title.to_lowercase().contains("meeting")));

        let empty = db.search_documents_by_title("nonexistent").await.unwrap();
        assert!(empty.is_empty());
    }

    #[tokio::test]
    async fn find_thread_by_name_returns_match() {
        let db = setup_db().await;
        let t1 = Thread::new("Work Projects".into(), "work stuff".into());
        db.create_thread(t1).await.unwrap();

        let t2 = Thread::new("Personal Notes".into(), "personal".into());
        db.create_thread(t2).await.unwrap();

        let found = db.find_thread_by_name("work").await.unwrap();
        assert!(found.is_some());
        assert!(found.unwrap().name.to_lowercase().contains("work"));

        let found2 = db.find_thread_by_name("personal").await.unwrap();
        assert!(found2.is_some());

        let not_found = db.find_thread_by_name("nonexistent").await.unwrap();
        assert!(not_found.is_none());
    }

    // ── P2: id-preserving inserts for sync ──────────────────────────────

    use crate::schema::{thing_to_raw, MessageDirection};

    #[tokio::test]
    async fn create_thread_with_id_preserves_identity_and_is_idempotent() {
        let db = setup_db().await;
        let mut t = Thread::new("Synced".into(), "from remote".into());
        t.id = Some(Thing::from(("thread".to_string(), "origin123".to_string())));

        assert!(db.create_thread_with_id(t.clone()).await.unwrap());
        let got = db.get_thread("thread:origin123").await.unwrap();
        assert_eq!(got.name, "Synced");

        // Second insert under the same id is a no-op.
        assert!(!db.create_thread_with_id(t).await.unwrap());
        assert_eq!(db.list_threads().await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn create_relationship_with_id_yields_traversable_edge() {
        let db = setup_db().await;
        let d1 = db.create_document(Document::new("A".into(), "thread:t".into(), true)).await.unwrap();
        let d2 = db.create_document(Document::new("B".into(), "thread:t".into(), true)).await.unwrap();
        let d1_id = d1.id_string().unwrap();
        let d2_id = d2.id_string().unwrap();

        let rel = RelatedTo {
            id: Some(Thing::from(("related_to".to_string(), "syncedge1".to_string()))),
            in_: d1.id.clone(),
            out: d2.id.clone(),
            relation_type: RelationType::References,
            strength: 0.9,
            created_at: Utc::now(),
        };
        assert!(db.create_relationship_with_id(rel.clone()).await.unwrap());
        // Idempotent on replay.
        assert!(!db.create_relationship_with_id(rel).await.unwrap());

        // Readable by id with in/out intact.
        let got = db.get_relationship("related_to:syncedge1").await.unwrap();
        assert_eq!(got.in_.as_ref().map(thing_to_raw), Some(d1_id.clone()));
        assert_eq!(got.out.as_ref().map(thing_to_raw), Some(d2_id.clone()));
        assert_eq!(got.relation_type, RelationType::References);

        // Still a real graph edge: traversal from d1 must see it.
        let outgoing = db.list_outgoing_relationships(&d1_id).await.unwrap();
        assert_eq!(outgoing.len(), 1, "synced edge must be traversable");
        assert_eq!(db.list_all_relationships().await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn create_suggested_link_with_id_and_status_setter() {
        let db = setup_db().await;
        let d1 = db.create_document(Document::new("A".into(), "thread:t".into(), true)).await.unwrap();
        let d2 = db.create_document(Document::new("B".into(), "thread:t".into(), true)).await.unwrap();

        let link = SuggestedLink {
            id: Some(Thing::from(("suggested_link".to_string(), "syncsl1".to_string()))),
            in_: d2.id.clone(),
            out: d1.id.clone(),
            relation_type: RelationType::Supports,
            strength: 0.7,
            rationale: "remote rationale".into(),
            source: SuggestionSource::Consolidation,
            status: SuggestionStatus::Pending,
            created_at: Utc::now(),
            resolved_at: None,
        };
        assert!(db.create_suggested_link_with_id(link.clone()).await.unwrap());
        assert!(!db.create_suggested_link_with_id(link).await.unwrap());

        let got = db.get_suggested_link("suggested_link:syncsl1").await.unwrap();
        assert_eq!(got.rationale, "remote rationale");
        assert_eq!(got.status, SuggestionStatus::Pending);
        assert_eq!(db.list_all_suggested_links().await.unwrap().len(), 1);

        // Raw status setter: no promotion side effect.
        let resolved_at = Utc::now();
        db.set_suggested_link_status(
            "suggested_link:syncsl1",
            SuggestionStatus::Accepted,
            Some(resolved_at),
        )
        .await
        .unwrap();
        let after = db.get_suggested_link("suggested_link:syncsl1").await.unwrap();
        assert_eq!(after.status, SuggestionStatus::Accepted);
        assert!(after.resolved_at.is_some());
        assert!(
            db.list_all_relationships().await.unwrap().is_empty(),
            "set_suggested_link_status must NOT promote to a related_to edge"
        );
    }

    #[tokio::test]
    async fn create_rows_with_id_for_remaining_sync_tables() {
        let db = setup_db().await;

        // Contact
        let mut c = Contact::new("Alice".into(), true);
        c.id = Some(Thing::from(("contact".to_string(), "csync1".to_string())));
        assert!(db.create_contact_with_id(c.clone()).await.unwrap());
        assert!(!db.create_contact_with_id(c).await.unwrap());
        assert_eq!(db.get_contact("contact:csync1").await.unwrap().name, "Alice");

        // Conversation
        let mut conv = Conversation::new("Chat".into(), ChannelType::Email, vec!["contact:csync1".into()]);
        conv.id = Some(Thing::from(("conversation".to_string(), "vsync1".to_string())));
        assert!(db.create_conversation_with_id(conv).await.unwrap());
        assert_eq!(db.get_conversation("conversation:vsync1").await.unwrap().title, "Chat");

        // Message
        let mut m = Message::new(
            "conversation:vsync1".into(),
            ChannelType::Email,
            MessageDirection::Inbound,
            "contact:csync1".into(),
            vec![],
            "hello".into(),
        );
        m.id = Some(Thing::from(("message".to_string(), "msync1".to_string())));
        assert!(db.create_message_with_id(m).await.unwrap());
        assert_eq!(db.get_message("message:msync1").await.unwrap().body, "hello");

        // Milestone
        let mut ms = Milestone::new("Shipped".into(), "thread:t".into(), String::new());
        ms.id = Some(Thing::from(("milestone".to_string(), "misync1".to_string())));
        assert!(db.create_milestone_with_id(ms).await.unwrap());
        assert_eq!(db.get_milestone("milestone:misync1").await.unwrap().title, "Shipped");
        assert_eq!(db.list_all_milestones().await.unwrap().len(), 1);

        // Entity + PII + share record (the pre-P2 sync tables get the same fix)
        let mut e = Entity::new("Acme".into(), EntityKind::Org);
        e.id = Some(Thing::from(("entity".to_string(), "esync1".to_string())));
        assert!(db.create_entity_with_id(e).await.unwrap());
        assert_eq!(db.get_entity("entity:esync1").await.unwrap().name, "Acme");
    }
}

/// FC3: a choice's row is found by its name as find-or-create compares it
/// (ignoring case and surrounding spaces).
fn choice_key(name: &str) -> String {
    name.trim().to_lowercase()
}
