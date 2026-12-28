//! In-memory mock implementation of GraphDB for testing.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::RwLock;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use surrealdb::sql::Thing;

use crate::error::{DbError, DbResult};
use crate::schema::*;
use crate::traits::GraphDB;

/// In-memory GraphDB implementation for unit testing.
pub struct MockGraphDB {
    documents: RwLock<HashMap<String, Document>>,
    threads: RwLock<HashMap<String, Thread>>,
    contacts: RwLock<HashMap<String, Contact>>,
    messages: RwLock<HashMap<String, Message>>,
    conversations: RwLock<HashMap<String, Conversation>>,
    commits: RwLock<HashMap<String, Vec<Commit>>>,
    relationships: RwLock<Vec<RelatedTo>>,
    suggested_links: RwLock<Vec<SuggestedLink>>,
    entities: RwLock<HashMap<String, Entity>>,
    pii_records: RwLock<HashMap<String, PiiRecord>>,
    share_records: RwLock<HashMap<String, ShareRecord>>,
    milestones: RwLock<HashMap<String, Milestone>>,
    row_recoveries: RwLock<HashMap<String, RowRecovery>>,
    thread_choices: RwLock<HashMap<String, ThreadChoice>>,
    mail_additions: RwLock<HashMap<String, MailAddition>>,
    next_id: AtomicU64,
}

impl MockGraphDB {
    pub fn new() -> Self {
        Self {
            documents: RwLock::new(HashMap::new()),
            threads: RwLock::new(HashMap::new()),
            contacts: RwLock::new(HashMap::new()),
            messages: RwLock::new(HashMap::new()),
            conversations: RwLock::new(HashMap::new()),
            commits: RwLock::new(HashMap::new()),
            relationships: RwLock::new(Vec::new()),
            suggested_links: RwLock::new(Vec::new()),
            entities: RwLock::new(HashMap::new()),
            pii_records: RwLock::new(HashMap::new()),
            share_records: RwLock::new(HashMap::new()),
            milestones: RwLock::new(HashMap::new()),
            row_recoveries: RwLock::new(HashMap::new()),
            thread_choices: RwLock::new(HashMap::new()),
            mail_additions: RwLock::new(HashMap::new()),
            next_id: AtomicU64::new(1),
        }
    }

    fn next_key(&self) -> String {
        self.next_id.fetch_add(1, Ordering::Relaxed).to_string()
    }

    fn make_thing(table: &str, key: &str) -> Thing {
        Thing::from((table.to_string(), key.to_string()))
    }
}

#[async_trait]
impl GraphDB for MockGraphDB {
    async fn connect(&self) -> DbResult<()> { Ok(()) }
    async fn init_schema(&self) -> DbResult<()> { Ok(()) }

    async fn create_document(&self, mut doc: Document) -> DbResult<Document> {
        let key = self.next_key();
        let thing = Self::make_thing("document", &key);
        let id_str = thing_to_raw(&thing);
        doc.id = Some(thing);
        self.documents.write().unwrap().insert(id_str, doc.clone());
        Ok(doc)
    }

    async fn create_document_with_id(&self, doc: Document) -> DbResult<bool> {
        let id = doc
            .id_string()
            .ok_or_else(|| DbError::Query("create_document_with_id: doc.id unset".into()))?;
        let mut docs = self.documents.write().unwrap();
        if docs.contains_key(&id) {
            return Ok(false);
        }
        docs.insert(id, doc);
        Ok(true)
    }

    async fn get_document(&self, id: &str) -> DbResult<Document> {
        self.documents.read().unwrap()
            .get(id)
            .cloned()
            .ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_documents(&self, thread_id: Option<&str>) -> DbResult<Vec<Document>> {
        let docs = self.documents.read().unwrap();
        let mut result: Vec<Document> = docs.values()
            .filter(|d| d.deleted_at.is_none())
            .filter(|d| thread_id.map_or(true, |tid| d.thread_id == tid))
            .cloned()
            .collect();
        result.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(result)
    }

    async fn update_document(&self, id: &str, title: Option<&str>, content: Option<&str>) -> DbResult<Document> {
        let mut docs = self.documents.write().unwrap();
        let doc = docs.get_mut(id).ok_or_else(|| DbError::NotFound(id.to_string()))?;
        if let Some(t) = title { doc.title = t.to_string(); }
        if let Some(c) = content { doc.content = c.to_string(); }
        doc.modified_at = Utc::now();
        Ok(doc.clone())
    }

    async fn update_document_reliability(
        &self,
        id: &str,
        source_url: Option<&str>,
        classification: Option<&str>,
        score: Option<f32>,
        assessment_json: Option<&str>,
    ) -> DbResult<Document> {
        let mut docs = self.documents.write().unwrap();
        let doc = docs.get_mut(id).ok_or_else(|| DbError::NotFound(id.to_string()))?;
        if let Some(u) = source_url { doc.source_url = Some(u.to_string()); }
        if let Some(c) = classification { doc.reliability_classification = Some(c.to_string()); }
        if let Some(s) = score { doc.reliability_score = Some(s); }
        if let Some(a) = assessment_json { doc.reliability_assessment = Some(a.to_string()); }
        if classification.is_some() || score.is_some() {
            doc.assessed_at = Some(Utc::now());
        }
        Ok(doc.clone())
    }

    async fn set_document_peer_review(
        &self,
        doc_id: &str,
        peer: &str,
        prior_commit: Option<&str>,
    ) -> DbResult<()> {
        let mut docs = self.documents.write().unwrap();
        let doc = docs.get_mut(doc_id).ok_or_else(|| DbError::NotFound(doc_id.to_string()))?;
        doc.peer_review_pending = true;
        doc.peer_review_peer = Some(peer.to_string());
        doc.peer_review_at = Some(Utc::now());
        doc.peer_review_prior_commit = prior_commit.map(|c| c.to_string());
        doc.peer_review_assessment = None;
        Ok(())
    }

    async fn set_document_peer_review_assessment(
        &self,
        doc_id: &str,
        assessment_json: &str,
    ) -> DbResult<()> {
        let mut docs = self.documents.write().unwrap();
        let doc = docs.get_mut(doc_id).ok_or_else(|| DbError::NotFound(doc_id.to_string()))?;
        doc.peer_review_assessment = Some(assessment_json.to_string());
        Ok(())
    }

    async fn clear_document_peer_review(&self, doc_id: &str) -> DbResult<()> {
        let mut docs = self.documents.write().unwrap();
        let doc = docs.get_mut(doc_id).ok_or_else(|| DbError::NotFound(doc_id.to_string()))?;
        doc.peer_review_pending = false;
        doc.peer_review_peer = None;
        doc.peer_review_at = None;
        doc.peer_review_prior_commit = None;
        doc.peer_review_assessment = None;
        Ok(())
    }

    async fn list_documents_pending_peer_review(&self) -> DbResult<Vec<Document>> {
        let docs = self.documents.read().unwrap();
        Ok(docs
            .values()
            .filter(|d| d.peer_review_pending && d.deleted_at.is_none())
            .cloned()
            .collect())
    }

    async fn stash_row_recovery(
        &self,
        row_id: &str,
        table: &str,
        prior_ciphertext: &str,
        prior_nonce: &str,
        peer: &str,
    ) -> DbResult<String> {
        let key = self.next_key();
        let id = format!("row_recovery:{key}");
        let rec = RowRecovery {
            id: Some(Self::make_thing("row_recovery", &key)),
            row_id: row_id.to_string(),
            table: table.to_string(),
            prior_ciphertext: prior_ciphertext.to_string(),
            prior_nonce: prior_nonce.to_string(),
            peer: peer.to_string(),
            overwritten_at: Utc::now(),
            review_pending: true,
            assessment: None,
        };
        self.row_recoveries.write().unwrap().insert(id.clone(), rec);
        Ok(id)
    }

    async fn set_row_recovery_assessment(
        &self,
        recovery_id: &str,
        assessment_json: &str,
    ) -> DbResult<()> {
        let mut recs = self.row_recoveries.write().unwrap();
        let rec = recs.get_mut(recovery_id).ok_or_else(|| DbError::NotFound(recovery_id.to_string()))?;
        rec.assessment = Some(assessment_json.to_string());
        Ok(())
    }

    // FC3: one remembered choice per name as compared.
    async fn remember_thread_choice(&self, choice: &ThreadChoice) -> DbResult<()> {
        let key = choice.name.trim().to_lowercase();
        self.thread_choices.write().unwrap().insert(key, choice.clone());
        Ok(())
    }

    async fn thread_choice(&self, name: &str) -> DbResult<Option<ThreadChoice>> {
        Ok(self.thread_choices.read().unwrap().get(&name.trim().to_lowercase()).cloned())
    }

    async fn forget_thread_choice(&self, name: &str) -> DbResult<()> {
        self.thread_choices.write().unwrap().remove(&name.trim().to_lowercase());
        Ok(())
    }

    async fn list_thread_choices_raw(&self) -> DbResult<Vec<serde_json::Value>> {
        self.thread_choices
            .read()
            .unwrap()
            .values()
            .map(|c| serde_json::to_value(c).map_err(|e| DbError::Query(e.to_string())))
            .collect()
    }

    async fn list_pending_row_recoveries(&self) -> DbResult<Vec<RowRecovery>> {
        let recs = self.row_recoveries.read().unwrap();
        Ok(recs.values().filter(|r| r.review_pending).cloned().collect())
    }

    async fn get_row_recovery(&self, recovery_id: &str) -> DbResult<RowRecovery> {
        let recs = self.row_recoveries.read().unwrap();
        recs.get(recovery_id).cloned().ok_or_else(|| DbError::NotFound(recovery_id.to_string()))
    }

    async fn resolve_row_recovery(&self, recovery_id: &str) -> DbResult<()> {
        let mut recs = self.row_recoveries.write().unwrap();
        let rec = recs.get_mut(recovery_id).ok_or_else(|| DbError::NotFound(recovery_id.to_string()))?;
        rec.review_pending = false;
        Ok(())
    }

    async fn update_document_position(&self, id: &str, x: f32, y: f32) -> DbResult<()> {
        let mut docs = self.documents.write().unwrap();
        let doc = docs.get_mut(id).ok_or_else(|| DbError::NotFound(id.to_string()))?;
        doc.spatial_x = x;
        doc.spatial_y = y;
        Ok(())
    }

    async fn set_document_pinned(&self, id: &str, pinned: bool) -> DbResult<()> {
        let mut docs = self.documents.write().unwrap();
        let doc = docs.get_mut(id).ok_or_else(|| DbError::NotFound(id.to_string()))?;
        doc.pinned = pinned;
        Ok(())
    }

    async fn delete_document(&self, id: &str) -> DbResult<()> {
        self.documents.write().unwrap().remove(id);
        Ok(())
    }

    async fn search_documents_by_title(&self, query: &str) -> DbResult<Vec<Document>> {
        let q = query.to_lowercase();
        let docs = self.documents.read().unwrap();
        let mut result: Vec<Document> = docs.values()
            .filter(|d| d.deleted_at.is_none())
            .filter(|d| d.title.to_lowercase().contains(&q))
            .cloned()
            .collect();
        result.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        if result.len() > 20 { result.truncate(20); }
        Ok(result)
    }

    async fn search_documents_by_title_token_hashes(
        &self,
        hashes: &[String],
    ) -> DbResult<Vec<Document>> {
        if hashes.is_empty() {
            return Ok(Vec::new());
        }
        let docs = self.documents.read().unwrap();
        let mut result: Vec<Document> = docs.values()
            .filter(|d| {
                d.deleted_at.is_none()
                    && hashes.iter().all(|h| d.title_token_hashes.contains(h))
            })
            .cloned()
            .collect();
        result.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        if result.len() > 20 { result.truncate(20); }
        Ok(result)
    }

    async fn set_document_title_encryption(
        &self,
        id: &str,
        title_ciphertext: &str,
        title_nonce: &str,
        title_token_hashes: &[String],
    ) -> DbResult<()> {
        let mut docs = self.documents.write().unwrap();
        let doc = docs.get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        doc.title = title_ciphertext.to_string();
        doc.title_nonce = Some(title_nonce.to_string());
        doc.title_token_hashes = title_token_hashes.to_vec();
        Ok(())
    }

    async fn set_document_content_encryption(
        &self,
        id: &str,
        content_ciphertext: &str,
        content_nonce: &str,
    ) -> DbResult<()> {
        let mut docs = self.documents.write().unwrap();
        let doc = docs.get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        doc.content = content_ciphertext.to_string();
        doc.encryption_nonce = Some(content_nonce.to_string());
        Ok(())
    }

    async fn create_thread(&self, mut thread: Thread) -> DbResult<Thread> {
        let key = self.next_key();
        let thing = Self::make_thing("thread", &key);
        let id_str = thing_to_raw(&thing);
        thread.id = Some(thing);
        self.threads.write().unwrap().insert(id_str, thread.clone());
        Ok(thread)
    }

    async fn get_thread(&self, id: &str) -> DbResult<Thread> {
        self.threads.read().unwrap()
            .get(id)
            .cloned()
            .ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_threads(&self) -> DbResult<Vec<Thread>> {
        let threads = self.threads.read().unwrap();
        Ok(threads.values()
            .filter(|t| t.deleted_at.is_none())
            .cloned()
            .collect())
    }

    async fn update_thread(&self, id: &str, name: Option<&str>, description: Option<&str>) -> DbResult<Thread> {
        let mut threads = self.threads.write().unwrap();
        let thread = threads.get_mut(id).ok_or_else(|| DbError::NotFound(id.to_string()))?;
        if let Some(n) = name { thread.name = n.to_string(); }
        if let Some(d) = description { thread.description = d.to_string(); }
        thread.modified_at = Utc::now();
        // A write outside the stamped path (THREAD-sync S1) leaves no stamp.
        thread.stamp = None;
        Ok(thread.clone())
    }

    async fn delete_thread(&self, id: &str) -> DbResult<()> {
        self.threads.write().unwrap().remove(id);
        Ok(())
    }

    async fn find_thread_by_name(&self, name: &str) -> DbResult<Option<Thread>> {
        let n = name.to_lowercase();
        let threads = self.threads.read().unwrap();
        Ok(threads.values()
            .find(|t| t.deleted_at.is_none() && t.name.to_lowercase().contains(&n))
            .cloned())
    }

    async fn find_thread_by_name_token_hashes(
        &self,
        hashes: &[String],
    ) -> DbResult<Option<Thread>> {
        if hashes.is_empty() {
            return Ok(None);
        }
        let threads = self.threads.read().unwrap();
        Ok(threads.values()
            .find(|t| {
                t.deleted_at.is_none()
                    && hashes.iter().all(|h| t.name_token_hashes.contains(h))
            })
            .cloned())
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
        let mut threads = self.threads.write().unwrap();
        let t = threads.get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        t.name = name_ciphertext.to_string();
        t.name_nonce = Some(name_nonce.to_string());
        t.description = description_ciphertext.to_string();
        t.description_nonce = Some(description_nonce.to_string());
        t.name_token_hashes = name_token_hashes.to_vec();
        Ok(())
    }

    async fn move_document_to_thread(&self, doc_id: &str, new_thread_id: &str) -> DbResult<Document> {
        let mut docs = self.documents.write().unwrap();
        let doc = docs.get_mut(doc_id).ok_or_else(|| DbError::NotFound(doc_id.to_string()))?;
        doc.thread_id = new_thread_id.to_string();
        doc.modified_at = Utc::now();
        Ok(doc.clone())
    }

    async fn create_relationship(&self, from_id: &str, to_id: &str, relation_type: RelationType, strength: f32) -> DbResult<RelatedTo> {
        let key = self.next_key();
        let rel = RelatedTo {
            id: Some(Self::make_thing("related_to", &key)),
            // RELATE $from->related_to->$to: `in` is the source, `out` the target.
            in_: raw_to_thing(from_id),
            out: raw_to_thing(to_id),
            relation_type,
            strength,
            created_at: Utc::now(),
        };
        self.relationships.write().unwrap().push(rel.clone());
        Ok(rel)
    }

    async fn list_outgoing_relationships(&self, _doc_id: &str) -> DbResult<Vec<RelatedTo>> { Ok(vec![]) }
    async fn list_incoming_relationships(&self, _doc_id: &str) -> DbResult<Vec<RelatedTo>> { Ok(vec![]) }
    async fn list_all_relationships(&self) -> DbResult<Vec<RelatedTo>> {
        Ok(self.relationships.read().unwrap().clone())
    }
    async fn traverse(&self, _doc_id: &str, _depth: u32, _limit: u32) -> DbResult<Vec<Document>> { Ok(vec![]) }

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
        let key = self.next_key();
        // Mirror SurrealDB's RELATE convention: `RELATE from->edge->to` stores
        // in = from, out = to. The mock used to encode the opposite, which
        // masked the real backend's inverted-promotion bug (v0.0.8 review
        // DB-M3 / Theme 2).
        let link = SuggestedLink {
            id: Some(Self::make_thing("suggested_link", &key)),
            in_: Some(Self::make_thing("document", from_id.split(':').last().unwrap_or(from_id))),
            out: Some(Self::make_thing("document", to_id.split(':').last().unwrap_or(to_id))),
            relation_type,
            strength,
            rationale: rationale.to_string(),
            source,
            status: SuggestionStatus::Pending,
            created_at: Utc::now(),
            resolved_at: None,
        };
        self.suggested_links.write().unwrap().push(link.clone());
        Ok(link)
    }

    async fn list_pending_suggestions(&self) -> DbResult<Vec<SuggestedLink>> {
        let links = self.suggested_links.read().unwrap();
        Ok(links.iter().filter(|l| l.status == SuggestionStatus::Pending).cloned().collect())
    }

    async fn list_suggestions_for_document(&self, doc_id: &str) -> DbResult<Vec<SuggestedLink>> {
        let links = self.suggested_links.read().unwrap();
        let id_part = doc_id.split(':').last().unwrap_or(doc_id);
        Ok(links
            .iter()
            .filter(|l| {
                let in_match = l.in_.as_ref().map(|t| t.id.to_raw() == id_part).unwrap_or(false);
                let out_match = l.out.as_ref().map(|t| t.id.to_raw() == id_part).unwrap_or(false);
                in_match || out_match
            })
            .cloned()
            .collect())
    }

    async fn resolve_suggestion(
        &self,
        id: &str,
        status: SuggestionStatus,
    ) -> DbResult<SuggestedLink> {
        let result = {
            let mut links = self.suggested_links.write().unwrap();
            let link = links
                .iter_mut()
                .find(|l| l.id.as_ref().map(|t| t.id.to_raw() == id).unwrap_or(false))
                .ok_or_else(|| DbError::NotFound(id.to_string()))?;

            link.status = status.clone();
            link.resolved_at = Some(Utc::now());
            link.clone()
        }; // write lock dropped here

        // If accepted, promote in the suggested direction in → out (matches
        // the fixed SurrealGraphDB; see DB-M3).
        if status == SuggestionStatus::Accepted {
            if let (Some(in_thing), Some(out_thing)) = (&result.in_, &result.out) {
                let from_str = crate::schema::thing_to_raw(in_thing);
                let to_str = crate::schema::thing_to_raw(out_thing);
                self.create_relationship(&from_str, &to_str, result.relation_type.clone(), result.strength).await?;
            }
        }
        Ok(result)
    }

    async fn suggestion_exists(&self, from_id: &str, to_id: &str) -> DbResult<bool> {
        let links = self.suggested_links.read().unwrap();
        let from_part = from_id.split(':').last().unwrap_or(from_id);
        let to_part = to_id.split(':').last().unwrap_or(to_id);
        let exists = links.iter().any(|l| {
            let in_id = l.in_.as_ref().map(|t| t.id.to_raw()).unwrap_or_default();
            let out_id = l.out.as_ref().map(|t| t.id.to_raw()).unwrap_or_default();
            (in_id == to_part && out_id == from_part) || (in_id == from_part && out_id == to_part)
        });
        Ok(exists)
    }

    async fn adopt_document(&self, id: &str) -> DbResult<Document> {
        let mut docs = self.documents.write().unwrap();
        let doc = docs.get_mut(id).ok_or_else(|| DbError::NotFound(id.to_string()))?;
        doc.is_owned = true;
        Ok(doc.clone())
    }

    async fn merge_threads(&self, target_id: &str, source_id: &str) -> DbResult<()> {
        {
            let mut docs = self.documents.write().unwrap();
            for doc in docs.values_mut() {
                if doc.thread_id == source_id {
                    doc.thread_id = target_id.to_string();
                }
            }
        } // guard dropped here before .await
        self.soft_delete_thread(source_id).await
    }

    async fn split_thread(&self, _thread_id: &str, doc_ids: &[String], new_name: &str) -> DbResult<Thread> {
        let new_thread = self.create_thread(Thread::new(new_name.to_string(), String::new())).await?;
        let new_tid = new_thread.id.as_ref().map(thing_to_raw).unwrap_or_default();
        let mut docs = self.documents.write().unwrap();
        for doc in docs.values_mut() {
            let doc_id = doc.id.as_ref().map(thing_to_raw).unwrap_or_default();
            if doc_ids.contains(&doc_id) {
                doc.thread_id = new_tid.clone();
            }
        }
        Ok(new_thread)
    }

    async fn soft_delete_document(&self, id: &str) -> DbResult<()> {
        let mut docs = self.documents.write().unwrap();
        if let Some(doc) = docs.get_mut(id) {
            doc.deleted_at = Some(Utc::now().to_rfc3339());
        }
        Ok(())
    }

    async fn restore_soft_deleted_document(&self, id: &str) -> DbResult<Document> {
        let mut docs = self.documents.write().unwrap();
        let doc = docs.get_mut(id).ok_or_else(|| DbError::NotFound(id.to_string()))?;
        doc.deleted_at = None;
        Ok(doc.clone())
    }

    async fn soft_delete_thread(&self, id: &str) -> DbResult<()> {
        let mut threads = self.threads.write().unwrap();
        if let Some(thread) = threads.get_mut(id) {
            thread.deleted_at = Some(Utc::now().to_rfc3339());
            thread.stamp = None;
        }
        Ok(())
    }

    async fn restore_soft_deleted_thread(&self, id: &str) -> DbResult<Thread> {
        let mut threads = self.threads.write().unwrap();
        let thread = threads.get_mut(id).ok_or_else(|| DbError::NotFound(id.to_string()))?;
        thread.deleted_at = None;
        thread.stamp = None;
        Ok(thread.clone())
    }

    async fn purge_deleted(&self, _max_age: std::time::Duration) -> DbResult<u64> { Ok(0) }

    async fn commit_document(&self, doc_id: &str, message: &str) -> DbResult<Commit> {
        let docs = self.documents.read().unwrap();
        let doc = docs.get(doc_id).ok_or_else(|| DbError::NotFound(doc_id.to_string()))?;

        let key = self.next_key();
        let doc_title = doc.title.clone();
        let doc_content = doc.content.clone();
        let doc_thread_id = doc.thread_id.clone();
        let doc_content_nonce = doc.encryption_nonce.clone();
        let doc_title_nonce = doc.title_nonce.clone();
        let doc_title_token_hashes = doc.title_token_hashes.clone();

        let existing = self.commits.read().unwrap();
        let parent = existing.get(doc_id)
            .and_then(|v| v.last())
            .and_then(|c| c.id.as_ref().map(thing_to_raw));

        drop(existing);
        drop(docs);

        let commit = Commit {
            id: Some(Self::make_thing("commit", &key)),
            document_id: doc_id.to_string(),
            parent_commit: parent,
            message: message.to_string(),
            snapshot: DocumentSnapshot {
                document_id: doc_id.to_string(),
                title: doc_title,
                content: doc_content,
                thread_id: doc_thread_id,
                // C1: nonces travel with the snapshotted ciphertext.
                content_nonce: doc_content_nonce,
                title_nonce: doc_title_nonce,
                title_token_hashes: doc_title_token_hashes,
                deleted_at: None,
            },
            timestamp: Utc::now(),
            signature: None,
        };

        let mut commits = self.commits.write().unwrap();
        commits.entry(doc_id.to_string()).or_default().push(commit.clone());

        // Update head_commit on the document
        let commit_id_str = commit.id.as_ref().map(thing_to_raw).unwrap_or_default();
        let mut docs = self.documents.write().unwrap();
        if let Some(doc) = docs.get_mut(doc_id) {
            doc.head_commit = Some(commit_id_str);
        }

        Ok(commit)
    }

    async fn list_document_commits(&self, doc_id: &str) -> DbResult<Vec<Commit>> {
        let commits = self.commits.read().unwrap();
        let mut result = commits.get(doc_id).cloned().unwrap_or_default();
        result.reverse();
        Ok(result)
    }

    async fn get_commit(&self, commit_id: &str) -> DbResult<Commit> {
        let commits = self.commits.read().unwrap();
        for doc_commits in commits.values() {
            for c in doc_commits {
                if c.id.as_ref().map(thing_to_raw).as_deref() == Some(commit_id) {
                    return Ok(c.clone());
                }
            }
        }
        Err(DbError::NotFound(commit_id.to_string()))
    }

    async fn restore_document(&self, doc_id: &str, commit_id: &str) -> DbResult<Document> {
        self.restore_document_state(doc_id, commit_id).await
    }

    async fn restore_document_state(&self, doc_id: &str, commit_id: &str) -> DbResult<Document> {
        let commit = self.get_commit(commit_id).await?;
        let mut docs = self.documents.write().unwrap();
        let doc = docs.get_mut(doc_id).ok_or_else(|| DbError::NotFound(doc_id.to_string()))?;
        doc.title = commit.snapshot.title;
        doc.content = commit.snapshot.content;
        // C1: restore the nonces paired with the snapshotted ciphertext.
        doc.encryption_nonce = commit.snapshot.content_nonce;
        doc.title_nonce = commit.snapshot.title_nonce;
        doc.title_token_hashes = commit.snapshot.title_token_hashes;
        Ok(doc.clone())
    }

    async fn set_commit_signature(&self, commit_id: &str, signature: &str) -> DbResult<()> {
        let mut commits = self.commits.write().unwrap();
        for list in commits.values_mut() {
            for c in list.iter_mut() {
                if c.id.as_ref().map(thing_to_raw).as_deref() == Some(commit_id) {
                    c.signature = Some(signature.to_string());
                    return Ok(());
                }
            }
        }
        Err(DbError::NotFound(commit_id.to_string()))
    }

    async fn create_milestone(&self, mut milestone: Milestone) -> DbResult<Milestone> {
        let key = self.next_key();
        let thing = Self::make_thing("milestone", &key);
        let id_str = thing_to_raw(&thing);
        milestone.id = Some(thing);
        self.milestones.write().unwrap().insert(id_str, milestone.clone());
        Ok(milestone)
    }

    async fn list_milestones(&self, thread_id: &str) -> DbResult<Vec<Milestone>> {
        let ms = self.milestones.read().unwrap();
        let mut out: Vec<Milestone> = ms.values()
            .filter(|m| m.thread_id == thread_id)
            .cloned()
            .collect();
        out.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        Ok(out)
    }

    async fn list_all_milestones(&self) -> DbResult<Vec<Milestone>> {
        let ms = self.milestones.read().unwrap();
        let mut out: Vec<Milestone> = ms.values().cloned().collect();
        out.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        Ok(out)
    }

    async fn delete_milestone(&self, id: &str) -> DbResult<()> {
        self.milestones.write().unwrap().remove(id);
        Ok(())
    }

    async fn create_contact(&self, mut contact: Contact) -> DbResult<Contact> {
        let key = self.next_key();
        let thing = Self::make_thing("contact", &key);
        let id_str = thing_to_raw(&thing);
        contact.id = Some(thing);
        self.contacts.write().unwrap().insert(id_str, contact.clone());
        Ok(contact)
    }

    async fn get_contact(&self, id: &str) -> DbResult<Contact> {
        self.contacts.read().unwrap()
            .get(id)
            .cloned()
            .ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_contacts(&self) -> DbResult<Vec<Contact>> {
        let contacts = self.contacts.read().unwrap();
        Ok(contacts.values()
            .filter(|c| c.deleted_at.is_none())
            .cloned()
            .collect())
    }

    async fn update_contact(&self, id: &str, name: Option<&str>, notes: Option<&str>, _avatar: Option<&str>) -> DbResult<Contact> {
        let mut contacts = self.contacts.write().unwrap();
        let contact = contacts.get_mut(id).ok_or_else(|| DbError::NotFound(id.to_string()))?;
        if let Some(n) = name { contact.name = n.to_string(); }
        if let Some(n) = notes { contact.notes = n.to_string(); }
        Ok(contact.clone())
    }

    async fn delete_contact(&self, id: &str) -> DbResult<()> {
        self.contacts.write().unwrap().remove(id);
        Ok(())
    }

    async fn set_contact_name_encryption(
        &self,
        id: &str,
        name_ciphertext: &str,
        name_nonce: &str,
    ) -> DbResult<()> {
        let mut contacts = self.contacts.write().unwrap();
        let c = contacts.get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        c.name = name_ciphertext.to_string();
        c.name_nonce = Some(name_nonce.to_string());
        Ok(())
    }

    async fn set_contact_notes_encryption(
        &self,
        id: &str,
        notes_ciphertext: &str,
        notes_nonce: &str,
    ) -> DbResult<()> {
        let mut contacts = self.contacts.write().unwrap();
        let c = contacts.get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        c.notes = notes_ciphertext.to_string();
        c.encryption_nonce = Some(notes_nonce.to_string());
        Ok(())
    }

    async fn set_contact_addresses_encryption(
        &self,
        id: &str,
        addresses_ciphertext: &str,
        addresses_nonce: &str,
    ) -> DbResult<()> {
        let mut contacts = self.contacts.write().unwrap();
        let c = contacts
            .get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        c.addresses = Vec::new();
        c.addresses_encrypted = Some(addresses_ciphertext.to_string());
        c.addresses_nonce = Some(addresses_nonce.to_string());
        Ok(())
    }

    async fn soft_delete_contact(&self, id: &str) -> DbResult<()> {
        let mut contacts = self.contacts.write().unwrap();
        if let Some(c) = contacts.get_mut(id) {
            c.deleted_at = Some(Utc::now().to_rfc3339());
        }
        Ok(())
    }

    async fn find_contact_by_address(&self, address: &str) -> DbResult<Option<Contact>> {
        let contacts = self.contacts.read().unwrap();
        Ok(contacts.values()
            .find(|c| c.addresses.iter().any(|a| a.address == address))
            .cloned())
    }

    async fn add_contact_address(&self, contact_id: &str, address: ChannelAddress) -> DbResult<Contact> {
        let mut contacts = self.contacts.write().unwrap();
        let contact = contacts.get_mut(contact_id).ok_or_else(|| DbError::NotFound(contact_id.to_string()))?;
        contact.addresses.push(address);
        Ok(contact.clone())
    }

    async fn remove_contact_address(
        &self,
        contact_id: &str,
        channel: ChannelType,
        address: &str,
    ) -> DbResult<Contact> {
        let mut contacts = self.contacts.write().unwrap();
        let contact = contacts.get_mut(contact_id).ok_or_else(|| DbError::NotFound(contact_id.to_string()))?;
        contact.addresses.retain(|a| !(a.channel == channel && a.address == address));
        Ok(contact.clone())
    }

    async fn update_conversation_title(&self, id: &str, title: &str) -> DbResult<()> {
        let mut convs = self.conversations.write().unwrap();
        let conv = convs.get_mut(id).ok_or_else(|| DbError::NotFound(id.to_string()))?;
        conv.title = title.to_string();
        Ok(())
    }

    async fn create_message(&self, mut message: Message) -> DbResult<Message> {
        let key = self.next_key();
        let thing = Self::make_thing("message", &key);
        let id_str = thing_to_raw(&thing);
        message.id = Some(thing);
        self.messages.write().unwrap().insert(id_str, message.clone());
        Ok(message)
    }

    async fn get_message(&self, id: &str) -> DbResult<Message> {
        self.messages.read().unwrap()
            .get(id)
            .cloned()
            .ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_messages(&self, conversation_id: &str, _before: Option<DateTime<Utc>>, limit: u32) -> DbResult<Vec<Message>> {
        let msgs = self.messages.read().unwrap();
        let mut result: Vec<Message> = msgs.values()
            .filter(|m| m.conversation_id == conversation_id)
            .cloned()
            .collect();
        result.sort_by(|a, b| b.sent_at.cmp(&a.sent_at));
        result.truncate(limit as usize);
        Ok(result)
    }

    async fn update_message_read_status(&self, id: &str, status: ReadStatus) -> DbResult<Message> {
        let mut msgs = self.messages.write().unwrap();
        let msg = msgs.get_mut(id).ok_or_else(|| DbError::NotFound(id.to_string()))?;
        msg.read_status = status;
        Ok(msg.clone())
    }

    async fn delete_message(&self, id: &str) -> DbResult<()> {
        self.messages.write().unwrap().remove(id);
        Ok(())
    }

    async fn list_all_messages(&self) -> DbResult<Vec<Message>> {
        let msgs = self.messages.read().unwrap();
        let mut all: Vec<Message> = msgs.values().cloned().collect();
        all.sort_by(|a, b| b.sent_at.cmp(&a.sent_at));
        Ok(all)
    }

    async fn list_messages_in_time_range(
        &self,
        after: DateTime<Utc>,
        before: DateTime<Utc>,
        limit: u32,
    ) -> DbResult<Vec<Message>> {
        let msgs = self.messages.read().unwrap();
        let mut result: Vec<Message> = msgs.values()
            .filter(|m| m.deleted_at.is_none() && m.sent_at >= after && m.sent_at <= before)
            .cloned()
            .collect();
        result.sort_by(|a, b| b.sent_at.cmp(&a.sent_at));
        result.truncate(limit as usize);
        Ok(result)
    }

    async fn search_messages(&self, query: &str) -> DbResult<Vec<Message>> {
        let q = query.to_lowercase();
        let msgs = self.messages.read().unwrap();
        Ok(msgs.values()
            .filter(|m| m.body.to_lowercase().contains(&q))
            .cloned()
            .collect())
    }

    async fn find_message_by_external_id(
        &self,
        external_id: &str,
    ) -> DbResult<Option<Message>> {
        let msgs = self.messages.read().unwrap();
        Ok(msgs
            .values()
            .find(|m| m.external_id.as_deref() == Some(external_id))
            .cloned())
    }

    async fn search_messages_by_token_hashes(
        &self,
        hashes: &[String],
    ) -> DbResult<Vec<Message>> {
        if hashes.is_empty() {
            return Ok(Vec::new());
        }
        let msgs = self.messages.read().unwrap();
        Ok(msgs.values()
            .filter(|m| {
                m.deleted_at.is_none()
                    && hashes.iter().all(|h| m.body_token_hashes.contains(h))
            })
            .cloned()
            .collect())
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
        let mut msgs = self.messages.write().unwrap();
        let msg = msgs.get_mut(id)
            .ok_or_else(|| crate::error::DbError::NotFound(id.to_string()))?;
        msg.body = body_ciphertext.to_string();
        msg.body_nonce = Some(body_nonce.to_string());
        msg.subject = subject_ciphertext.map(|s| s.to_string());
        msg.subject_nonce = subject_nonce.map(|s| s.to_string());
        msg.body_html = body_html_ciphertext.map(|s| s.to_string());
        msg.body_html_nonce = body_html_nonce.map(|s| s.to_string());
        msg.body_token_hashes = body_token_hashes.to_vec();
        Ok(())
    }

    async fn create_conversation(&self, mut conv: Conversation) -> DbResult<Conversation> {
        let key = self.next_key();
        let thing = Self::make_thing("conversation", &key);
        let id_str = thing_to_raw(&thing);
        conv.id = Some(thing);
        self.conversations.write().unwrap().insert(id_str, conv.clone());
        Ok(conv)
    }

    async fn get_conversation(&self, id: &str) -> DbResult<Conversation> {
        self.conversations.read().unwrap()
            .get(id)
            .cloned()
            .ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_conversations(&self, channel: Option<&ChannelType>) -> DbResult<Vec<Conversation>> {
        let convs = self.conversations.read().unwrap();
        Ok(convs.values()
            .filter(|c| c.deleted_at.is_none())
            .filter(|c| channel.map_or(true, |ch| &c.channel == ch))
            .cloned()
            .collect())
    }

    async fn update_conversation_unread(&self, id: &str, unread_count: u32) -> DbResult<Conversation> {
        let mut convs = self.conversations.write().unwrap();
        let conv = convs.get_mut(id).ok_or_else(|| DbError::NotFound(id.to_string()))?;
        conv.unread_count = unread_count;
        Ok(conv.clone())
    }

    async fn update_conversation_last_message_at(&self, id: &str, at: DateTime<Utc>) -> DbResult<Conversation> {
        let mut convs = self.conversations.write().unwrap();
        let conv = convs.get_mut(id).ok_or_else(|| DbError::NotFound(id.to_string()))?;
        conv.last_message_at = Some(at);
        Ok(conv.clone())
    }

    async fn delete_conversation(&self, id: &str) -> DbResult<()> {
        self.conversations.write().unwrap().remove(id);
        Ok(())
    }

    async fn set_conversation_title_encryption(
        &self,
        id: &str,
        title_ciphertext: &str,
        title_nonce: &str,
    ) -> DbResult<()> {
        let mut convs = self.conversations.write().unwrap();
        let c = convs.get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        c.title = title_ciphertext.to_string();
        c.title_nonce = Some(title_nonce.to_string());
        Ok(())
    }

    async fn link_conversation_to_thread(&self, conversation_id: &str, thread_id: &str) -> DbResult<Conversation> {
        let mut convs = self.conversations.write().unwrap();
        let conv = convs.get_mut(conversation_id).ok_or_else(|| DbError::NotFound(conversation_id.to_string()))?;
        conv.linked_thread_id = Some(thread_id.to_string());
        Ok(conv.clone())
    }

    async fn create_entity(&self, mut entity: Entity) -> DbResult<Entity> {
        let key = self.next_key();
        let thing = Self::make_thing("entity", &key);
        let id_str = thing_to_raw(&thing);
        entity.id = Some(thing);
        self.entities.write().unwrap().insert(id_str, entity.clone());
        Ok(entity)
    }

    async fn list_entities(&self) -> DbResult<Vec<Entity>> {
        let entities = self.entities.read().unwrap();
        let mut out: Vec<Entity> = entities
            .values()
            .filter(|e| e.deleted_at.is_none())
            .cloned()
            .collect();
        out.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(out)
    }

    async fn create_pii_record(&self, mut record: PiiRecord) -> DbResult<PiiRecord> {
        let key = self.next_key();
        let thing = Self::make_thing("pii_record", &key);
        let id_str = thing_to_raw(&thing);
        record.id = Some(thing);
        self.pii_records.write().unwrap().insert(id_str, record.clone());
        Ok(record)
    }

    async fn get_pii_record(&self, id: &str) -> DbResult<PiiRecord> {
        self.pii_records
            .read()
            .unwrap()
            .get(id)
            .cloned()
            .ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_pii_records(
        &self,
        entity_id: Option<&str>,
        review_state: Option<ReviewState>,
        stored_secret: Option<bool>,
    ) -> DbResult<Vec<PiiRecord>> {
        let records = self.pii_records.read().unwrap();
        let mut out: Vec<PiiRecord> = records
            .values()
            .filter(|r| r.deleted_at.is_none())
            .filter(|r| match entity_id {
                Some(eid) => r.entity_id.as_deref() == Some(eid),
                None => true,
            })
            .filter(|r| match &review_state {
                Some(rs) => &r.review_state == rs,
                None => true,
            })
            .filter(|r| match stored_secret {
                Some(ss) => r.stored_secret == ss,
                None => true,
            })
            .cloned()
            .collect();
        out.sort_by(|a, b| b.discovered_at.cmp(&a.discovered_at));
        Ok(out)
    }

    async fn update_pii_record_review_state(
        &self,
        id: &str,
        review_state: ReviewState,
    ) -> DbResult<()> {
        let mut records = self.pii_records.write().unwrap();
        let record = records
            .get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        record.review_state = review_state;
        Ok(())
    }

    async fn update_pii_record_review(
        &self,
        id: &str,
        review_state: ReviewState,
        review_stamp: Option<&str>,
    ) -> DbResult<()> {
        let mut records = self.pii_records.write().unwrap();
        let record = records
            .get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        record.review_state = review_state;
        record.review_stamp = review_stamp.map(str::to_string);
        Ok(())
    }

    async fn update_pii_record_value(
        &self,
        id: &str,
        value_encrypted: &str,
        value_nonce: &str,
    ) -> DbResult<()> {
        let mut records = self.pii_records.write().unwrap();
        let record = records
            .get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        record.value_encrypted = value_encrypted.to_string();
        record.value_nonce = value_nonce.to_string();
        Ok(())
    }

    async fn soft_delete_pii_record(&self, id: &str) -> DbResult<()> {
        let mut records = self.pii_records.write().unwrap();
        let record = records
            .get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        record.deleted_at = Some(Utc::now().to_rfc3339());
        // Ch. 09, redact; ch. 05 (v2.0.214): a removed secret keeps nothing, here or in what travels,
        // and no previous value of it keeps the value either (decided by delegation 2026-11-28).
        record.value_encrypted.clear();
        record.value_nonce.clear();
        drop(records);
        for rec in self.row_recoveries.write().unwrap().values_mut() {
            if rec.row_id == id && rec.table == "pii_record" {
                rec.prior_ciphertext.clear();
                rec.prior_nonce.clear();
            }
        }
        Ok(())
    }

    async fn get_entity(&self, id: &str) -> DbResult<Entity> {
        self.entities
            .read()
            .unwrap()
            .get(id)
            .cloned()
            .ok_or_else(|| DbError::NotFound(id.to_string()))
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
        let mut entities = self.entities.write().unwrap();
        let entity = entities
            .get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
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
        Ok(entity.clone())
    }

    async fn create_share_record(&self, mut record: ShareRecord) -> DbResult<ShareRecord> {
        let key = self.next_key();
        let thing = Self::make_thing("share_record", &key);
        let id_str = thing_to_raw(&thing);
        record.id = Some(thing);
        self.share_records.write().unwrap().insert(id_str, record.clone());
        Ok(record)
    }

    async fn set_share_record_via_url_encryption(
        &self,
        id: &str,
        via_url_ciphertext: &str,
        via_url_nonce: &str,
    ) -> DbResult<()> {
        let mut records = self.share_records.write().unwrap();
        let r = records.get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        r.via_url = Some(via_url_ciphertext.to_string());
        r.via_url_nonce = Some(via_url_nonce.to_string());
        Ok(())
    }

    async fn set_share_record_to_address_encryption(
        &self,
        id: &str,
        to_address_ciphertext: &str,
        to_address_nonce: &str,
    ) -> DbResult<()> {
        let mut records = self.share_records.write().unwrap();
        let r = records.get_mut(id).ok_or_else(|| DbError::NotFound(id.to_string()))?;
        r.to_address = Some(to_address_ciphertext.to_string());
        r.to_address_nonce = Some(to_address_nonce.to_string());
        Ok(())
    }

    async fn list_share_records_for_entity(
        &self,
        entity_id: &str,
    ) -> DbResult<Vec<ShareRecord>> {
        let records = self.share_records.read().unwrap();
        let mut out: Vec<ShareRecord> = records
            .values()
            .filter(|r| r.to_entity_id == entity_id)
            .cloned()
            .collect();
        out.sort_by(|a, b| b.shared_at.cmp(&a.shared_at));
        Ok(out)
    }

    async fn list_all_share_records(&self) -> DbResult<Vec<ShareRecord>> {
        let records = self.share_records.read().unwrap();
        let mut out: Vec<ShareRecord> = records.values().cloned().collect();
        out.sort_by(|a, b| b.shared_at.cmp(&a.shared_at));
        Ok(out)
    }

    async fn get_share_record(&self, id: &str) -> DbResult<ShareRecord> {
        let records = self.share_records.read().unwrap();
        records
            .get(id)
            .cloned()
            .ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn update_pii_record_sources(
        &self,
        id: &str,
        sources: Vec<SourceRef>,
    ) -> DbResult<()> {
        let mut records = self.pii_records.write().unwrap();
        let record = records
            .get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        record.sources = sources;
        Ok(())
    }

    async fn update_pii_record_revealed_at(
        &self,
        id: &str,
        last_revealed_at: DateTime<Utc>,
    ) -> DbResult<()> {
        let mut records = self.pii_records.write().unwrap();
        let record = records
            .get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        record.last_revealed_at = Some(last_revealed_at);
        Ok(())
    }

    async fn update_document_pii_fields(
        &self,
        id: &str,
        body_raw_encrypted: Option<&str>,
        body_raw_nonce: Option<&str>,
        pii_scanned_at: Option<DateTime<Utc>>,
    ) -> DbResult<()> {
        let mut docs = self.documents.write().unwrap();
        let doc = docs
            .get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        doc.body_raw_encrypted = body_raw_encrypted.map(str::to_string);
        doc.body_raw_nonce = body_raw_nonce.map(str::to_string);
        doc.pii_scanned_at = pii_scanned_at;
        Ok(())
    }

    async fn update_message_body(
        &self,
        id: &str,
        body: &str,
        body_html: Option<&str>,
    ) -> DbResult<()> {
        let mut messages = self.messages.write().unwrap();
        let msg = messages
            .get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        msg.body = body.to_string();
        if let Some(h) = body_html {
            msg.body_html = Some(h.to_string());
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
        let mut messages = self.messages.write().unwrap();
        let msg = messages
            .get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        msg.body_raw_encrypted = body_raw_encrypted.map(str::to_string);
        msg.body_raw_nonce = body_raw_nonce.map(str::to_string);
        msg.pii_scanned_at = pii_scanned_at;
        Ok(())
    }

    async fn update_contact_pii_fields(
        &self,
        id: &str,
        pii_scanned_at: Option<DateTime<Utc>>,
    ) -> DbResult<()> {
        let mut contacts = self.contacts.write().unwrap();
        let c = contacts
            .get_mut(id)
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        c.pii_scanned_at = pii_scanned_at;
        Ok(())
    }

    // -- Id-preserving inserts for P2P sync (P2) ---

    async fn create_thread_with_id(&self, thread: Thread) -> DbResult<bool> {
        let id = thread
            .id_string()
            .ok_or_else(|| DbError::Query("create_thread_with_id: id unset".into()))?;
        let mut map = self.threads.write().unwrap();
        if map.contains_key(&id) {
            return Ok(false);
        }
        map.insert(id, thread);
        Ok(true)
    }

    async fn put_thread(&self, thread: Thread) -> DbResult<()> {
        let id = thread
            .id_string()
            .ok_or_else(|| DbError::Query("put_thread: id unset".into()))?;
        self.threads.write().unwrap().insert(id, thread);
        Ok(())
    }

    async fn create_entity_with_id(&self, entity: Entity) -> DbResult<bool> {
        let id = entity
            .id_string()
            .ok_or_else(|| DbError::Query("create_entity_with_id: id unset".into()))?;
        let mut map = self.entities.write().unwrap();
        if map.contains_key(&id) {
            return Ok(false);
        }
        map.insert(id, entity);
        Ok(true)
    }

    async fn create_pii_record_with_id(&self, record: PiiRecord) -> DbResult<bool> {
        let id = record
            .id_string()
            .ok_or_else(|| DbError::Query("create_pii_record_with_id: id unset".into()))?;
        let mut map = self.pii_records.write().unwrap();
        if map.contains_key(&id) {
            return Ok(false);
        }
        map.insert(id, record);
        Ok(true)
    }

    async fn create_share_record_with_id(&self, record: ShareRecord) -> DbResult<bool> {
        let id = record
            .id_string()
            .ok_or_else(|| DbError::Query("create_share_record_with_id: id unset".into()))?;
        let mut map = self.share_records.write().unwrap();
        if map.contains_key(&id) {
            return Ok(false);
        }
        map.insert(id, record);
        Ok(true)
    }

    async fn create_contact_with_id(&self, contact: Contact) -> DbResult<bool> {
        let id = contact
            .id_string()
            .ok_or_else(|| DbError::Query("create_contact_with_id: id unset".into()))?;
        let mut map = self.contacts.write().unwrap();
        if map.contains_key(&id) {
            return Ok(false);
        }
        map.insert(id, contact);
        Ok(true)
    }

    async fn create_message_with_id(&self, message: Message) -> DbResult<bool> {
        let id = message
            .id_string()
            .ok_or_else(|| DbError::Query("create_message_with_id: id unset".into()))?;
        let mut map = self.messages.write().unwrap();
        if map.contains_key(&id) {
            return Ok(false);
        }
        map.insert(id, message);
        Ok(true)
    }

    async fn create_conversation_with_id(&self, conversation: Conversation) -> DbResult<bool> {
        let id = conversation
            .id_string()
            .ok_or_else(|| DbError::Query("create_conversation_with_id: id unset".into()))?;
        let mut map = self.conversations.write().unwrap();
        if map.contains_key(&id) {
            return Ok(false);
        }
        map.insert(id, conversation);
        Ok(true)
    }

    async fn create_milestone_with_id(&self, milestone: Milestone) -> DbResult<bool> {
        let id = milestone
            .id_string()
            .ok_or_else(|| DbError::Query("create_milestone_with_id: id unset".into()))?;
        let mut map = self.milestones.write().unwrap();
        if map.contains_key(&id) {
            return Ok(false);
        }
        map.insert(id, milestone);
        Ok(true)
    }

    async fn create_relationship_with_id(&self, rel: RelatedTo) -> DbResult<bool> {
        let id = rel
            .id_string()
            .ok_or_else(|| DbError::Query("create_relationship_with_id: id unset".into()))?;
        let mut rels = self.relationships.write().unwrap();
        if rels.iter().any(|r| r.id_string().as_deref() == Some(&id)) {
            return Ok(false);
        }
        rels.push(rel);
        Ok(true)
    }

    async fn create_suggested_link_with_id(&self, link: SuggestedLink) -> DbResult<bool> {
        let id = link
            .id_string()
            .ok_or_else(|| DbError::Query("create_suggested_link_with_id: id unset".into()))?;
        let mut links = self.suggested_links.write().unwrap();
        if links.iter().any(|l| l.id_string().as_deref() == Some(&id)) {
            return Ok(false);
        }
        links.push(link);
        Ok(true)
    }

    // -- Per-row reads + raw status setter for P2P sync (P2) ---

    async fn get_milestone(&self, id: &str) -> DbResult<Milestone> {
        self.milestones
            .read()
            .unwrap()
            .get(id)
            .cloned()
            .ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn get_relationship(&self, id: &str) -> DbResult<RelatedTo> {
        self.relationships
            .read()
            .unwrap()
            .iter()
            .find(|r| r.id_string().as_deref() == Some(id))
            .cloned()
            .ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn get_suggested_link(&self, id: &str) -> DbResult<SuggestedLink> {
        self.suggested_links
            .read()
            .unwrap()
            .iter()
            .find(|l| l.id_string().as_deref() == Some(id))
            .cloned()
            .ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_all_suggested_links(&self) -> DbResult<Vec<SuggestedLink>> {
        Ok(self.suggested_links.read().unwrap().clone())
    }

    async fn set_suggested_link_status(
        &self,
        id: &str,
        status: SuggestionStatus,
        resolved_at: Option<DateTime<Utc>>,
    ) -> DbResult<()> {
        let mut links = self.suggested_links.write().unwrap();
        let link = links
            .iter_mut()
            .find(|l| l.id_string().as_deref() == Some(id))
            .ok_or_else(|| DbError::NotFound(id.to_string()))?;
        link.status = status;
        link.resolved_at = resolved_at;
        Ok(())
    }

    // -- Sync-scope lists (tombstones included, H-p2p1) --

    async fn list_documents_including_deleted(&self) -> DbResult<Vec<Document>> {
        let docs = self.documents.read().unwrap();
        let mut result: Vec<Document> = docs.values().cloned().collect();
        result.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(result)
    }

    async fn list_threads_including_deleted(&self) -> DbResult<Vec<Thread>> {
        Ok(self.threads.read().unwrap().values().cloned().collect())
    }

    async fn list_entities_including_deleted(&self) -> DbResult<Vec<Entity>> {
        let mut out: Vec<Entity> = self.entities.read().unwrap().values().cloned().collect();
        out.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(out)
    }

    async fn list_pii_records_including_deleted(&self) -> DbResult<Vec<PiiRecord>> {
        Ok(self.pii_records.read().unwrap().values().cloned().collect())
    }

    async fn put_mail_addition(&self, id: &str, row: MailAddition) -> DbResult<()> {
        let mut row = row;
        row.id = Some(raw_to_thing(id).ok_or_else(|| DbError::InvalidId(id.to_string()))?);
        self.mail_additions.write().unwrap().insert(id.to_string(), row);
        Ok(())
    }

    async fn get_mail_addition(&self, id: &str) -> DbResult<MailAddition> {
        self.mail_additions.read().unwrap().get(id).cloned().ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    async fn list_mail_additions_including_deleted(&self) -> DbResult<Vec<MailAddition>> {
        Ok(self.mail_additions.read().unwrap().values().cloned().collect())
    }

    async fn list_contacts_including_deleted(&self) -> DbResult<Vec<Contact>> {
        Ok(self.contacts.read().unwrap().values().cloned().collect())
    }

    async fn list_messages_including_deleted(&self) -> DbResult<Vec<Message>> {
        let mut all: Vec<Message> = self.messages.read().unwrap().values().cloned().collect();
        all.sort_by(|a, b| b.sent_at.cmp(&a.sent_at));
        Ok(all)
    }

    async fn list_conversations_including_deleted(&self) -> DbResult<Vec<Conversation>> {
        Ok(self.conversations.read().unwrap().values().cloned().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn mock_create_and_list_documents() {
        let db = MockGraphDB::new();
        let t = db.create_thread(Thread::new("T".into(), "".into())).await.unwrap();
        let tid = t.id.as_ref().map(thing_to_raw).unwrap();

        let d1 = Document::new("Alpha".into(), tid.clone(), true);
        db.create_document(d1).await.unwrap();
        let d2 = Document::new("Beta".into(), tid.clone(), true);
        db.create_document(d2).await.unwrap();

        let all = db.list_documents(None).await.unwrap();
        assert_eq!(all.len(), 2);

        let by_thread = db.list_documents(Some(&tid)).await.unwrap();
        assert_eq!(by_thread.len(), 2);
    }

    #[tokio::test]
    async fn mock_search_documents_by_title() {
        let db = MockGraphDB::new();
        let d1 = Document::new("Meeting Notes".into(), "thread:1".into(), true);
        db.create_document(d1).await.unwrap();
        let d2 = Document::new("Grocery List".into(), "thread:1".into(), true);
        db.create_document(d2).await.unwrap();

        let results = db.search_documents_by_title("meeting").await.unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "Meeting Notes");

        let empty = db.search_documents_by_title("nonexistent").await.unwrap();
        assert!(empty.is_empty());
    }

    #[tokio::test]
    async fn mock_find_thread_by_name() {
        let db = MockGraphDB::new();
        db.create_thread(Thread::new("Work".into(), "".into())).await.unwrap();
        db.create_thread(Thread::new("Personal".into(), "".into())).await.unwrap();

        let found = db.find_thread_by_name("work").await.unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().name, "Work");

        let not_found = db.find_thread_by_name("missing").await.unwrap();
        assert!(not_found.is_none());
    }

    #[tokio::test]
    async fn mock_create_and_list_threads() {
        let db = MockGraphDB::new();
        db.create_thread(Thread::new("A".into(), "".into())).await.unwrap();
        db.create_thread(Thread::new("B".into(), "".into())).await.unwrap();

        let all = db.list_threads().await.unwrap();
        assert_eq!(all.len(), 2);
    }

    #[tokio::test]
    async fn mock_create_and_list_suggested_links() {
        let db = MockGraphDB::new();
        let link = db
            .create_suggested_link(
                "document:a",
                "document:b",
                RelationType::References,
                0.8,
                "Both discuss CRDTs",
                SuggestionSource::Consolidation,
            )
            .await
            .unwrap();
        assert_eq!(link.status, SuggestionStatus::Pending);
        assert!(link.resolved_at.is_none());

        let pending = db.list_pending_suggestions().await.unwrap();
        assert_eq!(pending.len(), 1);
    }

    #[tokio::test]
    async fn mock_resolve_suggestion_accepted_creates_relationship() {
        let db = MockGraphDB::new();
        let link = db
            .create_suggested_link(
                "document:a",
                "document:b",
                RelationType::Supports,
                0.7,
                "Related topics",
                SuggestionSource::Consolidation,
            )
            .await
            .unwrap();
        let link_id = link.id.as_ref().unwrap().id.to_raw();

        let resolved = db.resolve_suggestion(&link_id, SuggestionStatus::Accepted).await.unwrap();
        assert_eq!(resolved.status, SuggestionStatus::Accepted);
        assert!(resolved.resolved_at.is_some());

        // Should have created a real relationship
        let rels = db.list_all_relationships().await.unwrap();
        assert_eq!(rels.len(), 1);

        // Pending list should be empty
        let pending = db.list_pending_suggestions().await.unwrap();
        assert!(pending.is_empty());
    }

    #[tokio::test]
    async fn mock_resolve_suggestion_dismissed_no_relationship() {
        let db = MockGraphDB::new();
        let link = db
            .create_suggested_link(
                "document:x",
                "document:y",
                RelationType::Contradicts,
                0.5,
                "Opposing views",
                SuggestionSource::Chat,
            )
            .await
            .unwrap();
        let link_id = link.id.as_ref().unwrap().id.to_raw();

        db.resolve_suggestion(&link_id, SuggestionStatus::Dismissed).await.unwrap();

        let rels = db.list_all_relationships().await.unwrap();
        assert!(rels.is_empty());

        let pending = db.list_pending_suggestions().await.unwrap();
        assert!(pending.is_empty());
    }

    #[tokio::test]
    async fn mock_suggestion_exists_bidirectional() {
        let db = MockGraphDB::new();
        db.create_suggested_link(
            "document:a",
            "document:b",
            RelationType::References,
            0.6,
            "test",
            SuggestionSource::Consolidation,
        )
        .await
        .unwrap();

        // Forward
        assert!(db.suggestion_exists("document:a", "document:b").await.unwrap());
        // Reverse
        assert!(db.suggestion_exists("document:b", "document:a").await.unwrap());
        // Unrelated
        assert!(!db.suggestion_exists("document:a", "document:c").await.unwrap());
    }

    #[tokio::test]
    async fn mock_list_pending_excludes_resolved() {
        let db = MockGraphDB::new();
        let l1 = db
            .create_suggested_link("document:a", "document:b", RelationType::Supports, 0.8, "r1", SuggestionSource::Consolidation)
            .await
            .unwrap();
        db.create_suggested_link("document:c", "document:d", RelationType::References, 0.6, "r2", SuggestionSource::Consolidation)
            .await
            .unwrap();

        let l1_id = l1.id.as_ref().unwrap().id.to_raw();
        db.resolve_suggestion(&l1_id, SuggestionStatus::Accepted).await.unwrap();

        let pending = db.list_pending_suggestions().await.unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].rationale, "r2");
    }
}
