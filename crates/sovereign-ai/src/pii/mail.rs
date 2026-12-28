//! The personal-data ingest of mail, and the form the inbox shows of a stored body (spec ch. 13,
//! C-COMMS, CM10).
//!
//! A fetched message's text is scanned by patterns only (ch. 09: no named-entity model at ingest).
//! Each value found is replaced by a token, `[pii:<record id>]`, whose record holds the value
//! encrypted under the account key. A record's id is derived from the message's identity (CM7) and
//! the value's first span, one record per value in a message, as for a document: two devices that
//! ingest the same message make the same records and the same tokens, and ingesting it again writes
//! no second record. Records take ch. 09's review threshold, as a document's do.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;
use sha2::{Digest, Sha256};
use sovereign_comms::pii_hook::{MailField, MailIngestHook};
use sovereign_crypto::account_key::AccountKey;
use sovereign_crypto::vault::EncryptedBlob;
use sovereign_db::schema::{raw_to_thing, PiiRecord, ReviewState, SourceKind, SourceRef};
use sovereign_db::traits::GraphDB;

use super::commit::{substitute_record_ids, tokenize};
use super::pipeline::{run_pipeline, PipelineConfig};

/// The persona's mail ingest, by patterns, its records written to the persona's store.
pub struct RegexMailIngest {
    db: Arc<dyn GraphDB>,
    account_key: Arc<AccountKey>,
    config: PipelineConfig,
}

impl RegexMailIngest {
    /// The ingest with a document's settings: its locale and ch. 09's review threshold.
    pub fn new(db: Arc<dyn GraphDB>, account_key: Arc<AccountKey>) -> Self {
        let config = PipelineConfig { locale: crate::docs_host::SAVE_LOCALE, ..PipelineConfig::default() };
        Self { db, account_key, config }
    }

    /// The pipeline's settings, its review threshold among them.
    pub fn with_config(mut self, config: PipelineConfig) -> Self {
        self.config = config;
        self
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A record's id: the message's identity, the field (CM19b: the body's keys unchanged, a subject's or
/// an attachment's name's keyed by its field too) and the value's first span, hashed. The identity
/// is already a keyed hash under the persona's key, so the id names nothing outside her devices.
fn field_record_id(identity: &[u8], field: MailField, start: usize, end: usize) -> String {
    let tag = match field {
        MailField::Body => return record_id(identity, start, end),
        MailField::Subject => "subject".to_string(),
        MailField::AttachmentName(i) => format!("attachment {i}"),
    };
    let mut h = Sha256::new();
    h.update(b"sovereign mail pii record v1, field\n");
    h.update((identity.len() as u64).to_be_bytes());
    h.update(identity);
    h.update((tag.len() as u64).to_be_bytes());
    h.update(tag.as_bytes());
    h.update((start as u64).to_be_bytes());
    h.update((end as u64).to_be_bytes());
    let digest = h.finalize();
    format!("pii_record:{}", &hex(&digest)[..32])
}

/// The source a record names for the field it is found in: the message, for its body (the review
/// rewrites that body); the message and the field otherwise.
fn field_source(identity: &[u8], field: MailField) -> String {
    match field {
        MailField::Body => format!("mail:{}", hex(identity)),
        MailField::Subject => format!("mail:{}:subject", hex(identity)),
        MailField::AttachmentName(i) => format!("mail:{}:attachment{i}", hex(identity)),
    }
}

fn record_id(identity: &[u8], start: usize, end: usize) -> String {
    let mut h = Sha256::new();
    h.update(b"sovereign mail pii record v1\n");
    h.update((identity.len() as u64).to_be_bytes());
    h.update(identity);
    h.update((start as u64).to_be_bytes());
    h.update((end as u64).to_be_bytes());
    let digest = h.finalize();
    format!("pii_record:{}", &hex(&digest)[..32])
}

#[async_trait]
impl MailIngestHook for RegexMailIngest {
    async fn tokenise(&self, identity: &[u8], text: &str) -> Result<String, String> {
        self.scan(identity, MailField::Body, text).await
    }

    /// CM19b: a subject or an attachment's name, scanned as a body is, its records keyed by the field
    /// too; the body exactly as [`Self::tokenise`].
    async fn tokenise_field(&self, identity: &[u8], field: MailField, text: &str) -> Result<String, String> {
        self.scan(identity, field, text).await
    }
}

impl RegexMailIngest {
    async fn scan(&self, identity: &[u8], field: MailField, text: &str) -> Result<String, String> {
        // Patterns only: no model is given, and no entity or contact is matched here.
        let found = run_pipeline(text, &self.config, None, None, &[], &[]).await;
        // A value she dismissed in this message, on any device, is left as written (C-SWEEP SW5):
        // its record, named by the value's first span, says so.
        let mut first_span: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for sf in &found.findings {
            let f = &sf.finding;
            let e = first_span.entry(f.sample.as_str()).or_insert((f.start, f.end));
            if f.start < e.0 {
                *e = (f.start, f.end);
            }
        }
        let mut dismissed: std::collections::HashSet<&str> = std::collections::HashSet::new();
        for (sample, (start, end)) in &first_span {
            let id = field_record_id(identity, field, *start, *end);
            if let Ok(r) = self.db.get_pii_record(&id).await {
                if r.review_state == ReviewState::Dismissed && r.deleted_at.is_none() {
                    dismissed.insert(sample);
                }
            }
        }
        let findings: Vec<_> = found.findings.iter().filter(|sf| !dismissed.contains(sf.finding.sample.as_str())).cloned().collect();
        let tokenized = tokenize(text, &findings);
        let source_id = field_source(identity, field);

        // One record per value in the message, named by the value's first span.
        let mut by_value: BTreeMap<String, String> = BTreeMap::new();
        let mut first: Vec<(String, &super::pipeline::ScannedFinding)> = Vec::new();
        let mut slot_ids = Vec::with_capacity(tokenized.slots.len());
        for slot in &tokenized.slots {
            let f = &slot.scanned.finding;
            let id = by_value
                .entry(f.sample.clone())
                .or_insert_with(|| {
                    let id = field_record_id(identity, field, f.start, f.end);
                    first.push((id.clone(), &slot.scanned));
                    id
                })
                .clone();
            slot_ids.push(id);
        }
        let (canonical, final_slots) = substitute_record_ids(&tokenized.canonical, &tokenized.slots, &slot_ids);

        // Each record with every place its token stands in the stored body, gathered in one pass over
        // the slots, so that the cost grows with the slots, not with the values times the slots.
        let now = Utc::now();
        let mut places: std::collections::HashMap<&str, Vec<SourceRef>> = std::collections::HashMap::new();
        for (s, sid) in final_slots.iter().zip(slot_ids.iter()) {
            places.entry(sid.as_str()).or_default().push(SourceRef {
                source_kind: SourceKind::Message,
                source_id: source_id.clone(),
                span_start: s.canonical_start,
                span_end: s.canonical_end,
            });
        }
        for (id, scanned) in &first {
            let sources = places.remove(id.as_str()).unwrap_or_default();
            // A message is fetched, not written in her editor: what its scan replaces waits for her
            // review, suspected (C-SWEEP SW1).
            self.write(id, scanned, ReviewState::Unreviewed, sources, now).await?;
        }
        // Findings below the review threshold: recorded, the value left as written (ch. 09).
        for d in &tokenized.deferred {
            let id = by_value.get(&d.finding.sample).cloned().unwrap_or_else(|| field_record_id(identity, field, d.finding.start, d.finding.end));
            let source = SourceRef {
                source_kind: SourceKind::Message,
                source_id: source_id.clone(),
                span_start: d.finding.start,
                span_end: d.finding.end,
            };
            self.write(&id, d, d.review_state.clone(), vec![source], now).await?;
        }
        Ok(canonical)
    }
}

impl RegexMailIngest {
    /// Writes a record under its id, in `state`; a record already there (the same message ingested
    /// again, or received from another device) is left as it is, its state never lowered (SW1).
    async fn write(
        &self,
        id: &str,
        scanned: &super::pipeline::ScannedFinding,
        state: ReviewState,
        sources: Vec<SourceRef>,
        now: chrono::DateTime<Utc>,
    ) -> Result<(), String> {
        let blob = EncryptedBlob::encrypt_str(&scanned.finding.sample, &self.account_key)
            .map_err(|e| format!("the value could not be sealed: {e}"))?;
        let record = PiiRecord {
            id: raw_to_thing(id),
            kind: scanned.finding.kind.clone(),
            value_encrypted: blob.ciphertext_b64,
            value_nonce: blob.nonce_b64,
            label: None,
            entity_id: scanned.entity_id.clone(),
            stored_secret: false,
            confidence: scanned.finding.confidence,
            sources,
            discovered_at: now,
            last_revealed_at: None,
            use_count: 0,
            review_state: state,
            review_stamp: None,
            deleted_at: None,
        };
        self.db.create_pii_record_with_id(record).await.map(|_| ()).map_err(|e| format!("the record could not be written: {e}"))
    }
}

/// The form the inbox shows of a stored body: each token by its label (`PiiKind::label`), never the
/// raw token; a token whose record is not there (not yet received by sync) by a label too.
pub fn body_for_display(tokenised: &str, records: &[PiiRecord]) -> String {
    const UNKNOWN: &str = "[PII]";
    // Made at the first token only: a body with none costs nothing more.
    let mut kinds = None;
    let mut out = String::with_capacity(tokenised.len());
    let mut rest = tokenised;
    while let Some(at) = rest.find("[pii:") {
        out.push_str(&rest[..at]);
        let after = &rest[at + 5..];
        let Some(end) = after.find(']') else {
            out.push_str(UNKNOWN);
            rest = "";
            break;
        };
        let id = &after[..end];
        let kinds = kinds.get_or_insert_with(|| super::resolve::kinds_by_id(records));
        let label = kinds.get(id).map(|kind| kind.label()).unwrap_or(UNKNOWN);
        out.push_str(label);
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}
