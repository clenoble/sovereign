//! C-SWEEP SW5 (spec ch. 09): her review of personal data, grouped by type,
//! the same on both hosts.
//!
//! - Any record can be confirmed or dismissed, whether the sweep suspected it
//!   or a save replaced it: one, or several selected at once. No gesture acts
//!   on a whole type (Céline, 2026-11-17).
//! - Confirming a suspected value keeps its token and makes it confirmed.
//! - Dismissing a value restores it as written from the encrypted original,
//!   one new version per document (origin [`sovereign_docs::Origin::PiiReview`]).
//!   The dismissal holds for as long as that value stands in that content: its
//!   key is the content's identity and a keyed hash of the value under the
//!   persona's account key, and ingest reads it at every save, on every device.
//! - Both can be taken back. A dismissal taken back puts the token back,
//!   confirmed, one new version per document; a confirmation taken back,
//!   whoever confirmed it, makes the value suspected again, and its token
//!   stays (v2.0.112).
//! - The review state and the dismissals travel by sync.
//! - A value found in a message is reviewed the same way (v2.0.204): its message counts among the
//!   row's sources and the gesture's outcome as a document does, by the record's source id for it,
//!   and its stored body is rewritten once through [`MailBodies`]; its original is never changed.
//!
//! *Signatures by the test author of lot LS(a); the bodies are the implementer's.*
//!
//! **As built here:** the dismissal is the record itself, in state
//! `Dismissed`, linked to the document by its sources and holding the value
//! encrypted under the account key; ingest matches a value against it by
//! decrypting it (`docs_host::RegexDocumentIngest`). No separate keyed hash is
//! stored.

use std::sync::Arc;

use sovereign_crypto::account_key::AccountKey;
use sovereign_crypto::vault::EncryptedBlob;
use sovereign_comms::pii_hook::MailBodies;
use sovereign_db::schema::{PiiKind, PiiRecord, ReviewState, SourceKind};
use sovereign_db::traits::GraphDB;
use sovereign_docs::{DocumentService, Edit, EditContent, Origin, TextField, Writable};

/// SW10 (v0.0.14): what a host says when a review gesture left documents it
/// could not rewrite, `None` when it left none. No title, no value. It names
/// the button she pressed, by its word on that host (`button`), since pressing
/// it again is what tries them again. The sentence (decision made by Claude
/// Fable 5.2 (2026-11-24), based on principles set by the project owner
/// (2026-11-14)): « {n} documents could not be changed. Press « {button} »
/// again to try them again. », and for one, « 1 document could not be
/// changed. Press « {button} » again to try it again. » *Signature by the test
/// author of lot F; the body is the implementer's.*
pub fn left_words(left: usize, button: &str) -> Option<String> {
    match left {
        0 => None,
        1 => Some(format!("1 document could not be changed. Press \u{ab} {button} \u{bb} again to try it again.")),
        n => Some(format!("{n} documents could not be changed. Press \u{ab} {button} \u{bb} again to try them again.")),
    }
}

/// SW10 with messages (v2.0.205): what a host says when a gesture left documents or messages it
/// could not rewrite, each counted with its own number: « 2 documents and 1 message could not be
/// changed. Press « {button} » again to try them again. », « 1 message could not be changed. Press
/// « {button} » again to try it again. »; documents alone read as [`left_words`] says.
pub fn left_words_with_messages(documents: usize, messages: usize, button: &str) -> Option<String> {
    let count = |n: usize, one: &str, many: &str| if n == 1 { format!("1 {one}") } else { format!("{n} {many}") };
    let what = match (documents, messages) {
        (0, 0) => return None,
        (d, 0) => return left_words(d, button),
        (0, m) => count(m, "message", "messages"),
        (d, m) => format!("{} and {}", count(d, "document", "documents"), count(m, "message", "messages")),
    };
    let them = if documents + messages == 1 { "it" } else { "them" };
    Some(format!("{what} could not be changed. Press \u{ab} {button} \u{bb} again to try {them} again."))
}

/// The words of a record's state, on each row and in the accessibility line:
/// `PII suspected - TBC`, `PII confirmed`, `PII dismissed` (Céline,
/// 2026-11-17: « je préfère mon libellé, Suspected seul ne dit pas ce qui est
/// suspected »).
pub fn state_words(state: &ReviewState) -> &'static str {
    match state {
        ReviewState::Unreviewed => "PII suspected - TBC",
        ReviewState::Confirmed => "PII confirmed",
        ReviewState::Dismissed => "PII dismissed",
    }
}

/// One type of personal data in the review window, with its records.
#[derive(Debug, Clone)]
pub struct ReviewGroup {
    pub kind: PiiKind,
    pub rows: Vec<ReviewRow>,
}

/// One record in the review window. Its value is never shown raw here.
#[derive(Debug, Clone)]
pub struct ReviewRow {
    pub record_id: String,
    pub state: ReviewState,
    /// [`state_words`] of `state`.
    pub state_words: String,
    /// The documents the record is found in (their ids), then the messages, by the record's
    /// source id for each (`mail:<identity>`).
    pub documents: Vec<String>,
}

/// What a review gesture did.
#[derive(Debug, Clone, Default)]
pub struct ReviewOutcome {
    /// The documents that got one new version (tagged `pii-review`).
    pub rewritten: Vec<String>,
    /// SW10 (v0.0.14): the documents that could not be rewritten now (changed
    /// since the review read them, or unreadable). The others were tried all
    /// the same; doing the gesture again completes these. *Field by the test
    /// author of lot F (SW10); filling it is the implementer's.*
    pub left: Vec<String>,
}

/// SW10's test seam: called with a document's id after the review has read
/// it for a rewrite and before it saves it, so a test can change the
/// document in between, as another window or device would. *By the test
/// author of lot F (SW10); it changes nothing outside tests.*
#[cfg(test)]
pub(crate) type BetweenReadAndSave =
    Arc<dyn Fn(String) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>> + Send + Sync>;

/// The review of one persona's personal data, over its document service (its
/// store) and its account key.
pub struct PiiReview {
    docs: Arc<DocumentService>,
    account_key: Arc<AccountKey>,
    /// The persona's message bodies on this device, when it holds mail.
    mail: Option<Arc<dyn MailBodies>>,
    #[cfg(test)]
    between_read_and_save: Option<BetweenReadAndSave>,
}

/// A selected record, with its value.
struct Selected {
    id: String,
    record: PiiRecord,
    value: String,
}

impl PiiReview {
    pub fn new(docs: Arc<DocumentService>, account_key: Arc<AccountKey>) -> Self {
        Self {
            docs,
            account_key,
            mail: None,
            #[cfg(test)]
            between_read_and_save: None,
        }
    }

    /// The review reaches the persona's message bodies: a value found in a message is confirmed,
    /// dismissed or taken back as one found in a document is, its message rewritten through `mail`.
    pub fn with_mail(mut self, mail: Arc<dyn MailBodies>) -> Self {
        self.mail = Some(mail);
        self
    }

    /// SW10's test seam: see [`BetweenReadAndSave`].
    #[cfg(test)]
    pub(crate) fn with_between_read_and_save(mut self, f: BetweenReadAndSave) -> Self {
        self.between_read_and_save = Some(f);
        self
    }

    fn store(&self) -> &dyn GraphDB {
        self.docs.store()
    }

    /// The review window: every discovered record of this persona (not the
    /// vault's, not deleted), whatever its state, grouped by type.
    ///
    /// Groups come in the order of their type's label; rows, newest first, as
    /// the store lists them.
    pub async fn groups(&self) -> anyhow::Result<Vec<ReviewGroup>> {
        let records = self
            .store()
            .list_pii_records(None, None, Some(false))
            .await
            .map_err(|e| anyhow::anyhow!("list_pii_records: {e}"))?;
        let mut groups: Vec<ReviewGroup> = vec![];
        for r in records.into_iter().filter(|r| r.deleted_at.is_none() && !r.stored_secret) {
            let Some(record_id) = r.id_string() else { continue };
            let row = ReviewRow {
                record_id,
                state: r.review_state.clone(),
                state_words: state_words(&r.review_state).to_string(),
                documents: documents_of(&r).into_iter().chain(messages_of(&r)).collect(),
            };
            match groups.iter_mut().find(|g| g.kind == r.kind) {
                Some(g) => g.rows.push(row),
                None => groups.push(ReviewGroup { kind: r.kind.clone(), rows: vec![row] }),
            }
        }
        groups.sort_by_key(|g| crate::pii::resolve::preview_label_for_kind(&g.kind));
        Ok(groups)
    }

    /// Confirms the records selected.
    ///
    /// A suspected record becomes confirmed, its token kept, no version. A
    /// dismissed record confirmed is a dismissal taken back
    /// ([`Self::take_back_dismissal`]): its token again, one version per
    /// document. A confirmed one is left as it is.
    pub async fn confirm(&self, record_ids: &[String]) -> anyhow::Result<ReviewOutcome> {
        let mut to_tokenise = vec![];
        for s in self.selected(record_ids).await? {
            match s.record.review_state {
                ReviewState::Unreviewed => self.set_state(&s.id, ReviewState::Confirmed).await?,
                // A dismissal taken back; and a confirmed record, so that
                // pressing « Confirm » again completes a take-back that left
                // documents (SW10). A document already tokenised is not touched.
                ReviewState::Dismissed | ReviewState::Confirmed => to_tokenise.push(s.id),
            }
        }
        if to_tokenise.is_empty() {
            return Ok(ReviewOutcome::default());
        }
        self.take_back_dismissal(&to_tokenise).await
    }

    /// Dismisses the records selected: each value restored as written, one new
    /// version per document, the dismissal recorded.
    ///
    /// A record already dismissed is passed through again (SW10): a document
    /// that still holds its token is rewritten, one already as written is not
    /// touched.
    pub async fn dismiss(&self, record_ids: &[String]) -> anyhow::Result<ReviewOutcome> {
        let selected: Vec<Selected> = self.selected(record_ids).await?;
        // Dismissed first: the review's own save, which runs ingest, then
        // leaves the value as written.
        for s in selected.iter().filter(|s| s.record.review_state != ReviewState::Dismissed) {
            self.set_state(&s.id, ReviewState::Dismissed).await?;
        }
        let restore = |text: &str| -> String {
            let mut out = text.to_string();
            for s in &selected {
                out = out.replace(&format!("[pii:{}]", s.id), &s.value);
            }
            out
        };
        self.rewrite_documents(&selected, restore).await
    }

    /// Takes back the dismissal of the records selected: the token again,
    /// confirmed, one new version per document.
    ///
    /// A dismissal already taken back (a confirmed record) is passed through
    /// again (SW10): a value still written as it was gets its token, a document
    /// already tokenised is not touched. A suspected record is left as it is.
    pub async fn take_back_dismissal(&self, record_ids: &[String]) -> anyhow::Result<ReviewOutcome> {
        let selected: Vec<Selected> = self
            .selected(record_ids)
            .await?
            .into_iter()
            .filter(|s| matches!(s.record.review_state, ReviewState::Dismissed | ReviewState::Confirmed))
            .collect();
        for s in selected.iter().filter(|s| s.record.review_state == ReviewState::Dismissed) {
            self.set_state(&s.id, ReviewState::Confirmed).await?;
        }
        // Each value found where it stands, by the same detection as ingest,
        // replaced by its record's token.
        let tokenise = |text: &str| -> String {
            let findings = crate::pii::regex::regex_stage(text, crate::pii::Locale::Swiss);
            let mut out = text.to_string();
            for f in findings.iter().rev() {
                let Some(s) = selected.iter().find(|s| s.record.kind == f.kind && s.value == f.sample) else {
                    continue;
                };
                if f.end <= out.len() && out.is_char_boundary(f.start) && out.is_char_boundary(f.end) {
                    out.replace_range(f.start..f.end, &format!("[pii:{}]", s.id));
                }
            }
            out
        };
        self.rewrite_documents(&selected, tokenise).await
    }

    /// A review received from another device (SW5, v2.0.205): this device's stored message bodies
    /// brought in line with each record's state as it stands now (dismissed, the value as written;
    /// confirmed or suspected, its token). A body is written only when it changes; no document is
    /// touched (a document's review travels as its own version). A message this device does not
    /// hold, or a review with no mail, is counted neither rewritten nor left.
    pub async fn apply_received_review(&self, record_ids: &[String]) -> anyhow::Result<ReviewOutcome> {
        let Some(mail) = &self.mail else { return Ok(ReviewOutcome::default()) };
        let selected = self.selected(record_ids).await?;
        let dismissed: Vec<&Selected> = selected.iter().filter(|s| s.record.review_state == ReviewState::Dismissed).collect();
        let kept: Vec<&Selected> = selected.iter().filter(|s| s.record.review_state != ReviewState::Dismissed).collect();
        let change = |text: &str| -> String {
            let mut out = text.to_string();
            for s in &dismissed {
                out = out.replace(&format!("[pii:{}]", s.id), &s.value);
            }
            let findings = crate::pii::regex::regex_stage(&out, crate::pii::Locale::Swiss);
            for f in findings.iter().rev() {
                let Some(s) = kept.iter().find(|s| s.record.kind == f.kind && s.value == f.sample) else { continue };
                if f.end <= out.len() && out.is_char_boundary(f.start) && out.is_char_boundary(f.end) {
                    out.replace_range(f.start..f.end, &format!("[pii:{}]", s.id));
                }
            }
            out
        };
        let mut outcome = ReviewOutcome::default();
        let mut messages: Vec<String> = vec![];
        for s in &selected {
            for m in messages_of(&s.record) {
                if !messages.contains(&m) {
                    messages.push(m);
                }
            }
        }
        for source in messages {
            let Some(identity) = message_identity(&source) else { continue };
            let Some(body) = mail.tokenised_body(&identity) else { continue };
            let changed = change(&body);
            if changed == body {
                continue;
            }
            match mail.rewrite_body(&identity, &changed) {
                Ok(()) => outcome.rewritten.push(source),
                Err(e) => {
                    tracing::warn!("personal-data review received: a message was left: {e}");
                    outcome.left.push(source);
                }
            }
        }
        Ok(outcome)
    }

    /// Takes back the confirmation of the records selected, whoever confirmed
    /// them (her review, or a save in the editor; v2.0.112): suspected again,
    /// the token kept, no version. A record not confirmed is left as it is.
    pub async fn take_back_confirmation(&self, record_ids: &[String]) -> anyhow::Result<ReviewOutcome> {
        for s in self.selected(record_ids).await? {
            if s.record.review_state == ReviewState::Confirmed {
                self.set_state(&s.id, ReviewState::Unreviewed).await?;
            }
        }
        Ok(ReviewOutcome::default())
    }

    // ------------------------------------------------------------ helpers --

    /// The discovered, live records among `record_ids`, each once, with their
    /// values. An id that names no record is an error; a vault entry or a
    /// deleted record is left out.
    async fn selected(&self, record_ids: &[String]) -> anyhow::Result<Vec<Selected>> {
        let mut out: Vec<Selected> = vec![];
        for id in record_ids {
            if out.iter().any(|s| &s.id == id) {
                continue;
            }
            let record = self.store().get_pii_record(id).await.map_err(|e| anyhow::anyhow!("get_pii_record: {e}"))?;
            if record.stored_secret || record.deleted_at.is_some() {
                continue;
            }
            let value = EncryptedBlob::from_pair(record.value_encrypted.clone(), record.value_nonce.clone())
                .decrypt_to_string(&self.account_key)
                .map_err(|e| anyhow::anyhow!("a record's value could not be decrypted: {e}"))?;
            out.push(Selected { id: id.clone(), record, value });
        }
        Ok(out)
    }

    /// Her review sets the state with its own stamp (`review_stamp`), which
    /// ingest never writes: so the review travels by sync, a later review wins,
    /// and a state ingest wrote never replaces it (SW1, SW5).
    async fn set_state(&self, id: &str, state: ReviewState) -> anyhow::Result<()> {
        let stamp = review_stamp_now();
        self.store()
            .update_pii_record_review(id, state, Some(&stamp))
            .await
            .map_err(|e| anyhow::anyhow!("update_pii_record_review: {e}"))
    }

    /// Every document the selected records are found in gets its text fields
    /// passed through `change`, and one version if anything changed (a save
    /// whose origin is her review). A document in the trash or read-only is
    /// left as it is.
    async fn rewrite_documents(
        &self,
        selected: &[Selected],
        change: impl Fn(&str) -> String,
    ) -> anyhow::Result<ReviewOutcome> {
        let mut documents: Vec<String> = vec![];
        for s in selected {
            for d in documents_of(&s.record) {
                if !documents.contains(&d) {
                    documents.push(d);
                }
            }
        }
        // A document that cannot be rewritten now (changed since it was read,
        // or unreadable) does not stop the others: it is left, and the gesture
        // done again tries it again (SW10).
        let mut outcome = ReviewOutcome::default();
        for id in documents {
            match self.rewrite(&id, &change).await {
                Ok(true) => outcome.rewritten.push(id),
                Ok(false) => {}
                Err(e) => {
                    // The service's error names the document's id, never its text.
                    tracing::warn!("personal-data review: a document was left, to try again: {e}");
                    outcome.left.push(id);
                }
            }
        }
        // The messages, the same way: their stored body passed through `change`, written once if it
        // changed. A message this device does not hold, or whose body is not its scanned form, is
        // not touched; one whose write is refused is left, for the gesture done again.
        let Some(mail) = &self.mail else { return Ok(outcome) };
        let mut messages: Vec<String> = vec![];
        for s in selected {
            for m in messages_of(&s.record) {
                if !messages.contains(&m) {
                    messages.push(m);
                }
            }
        }
        for source in messages {
            let Some(identity) = message_identity(&source) else { continue };
            let Some(body) = mail.tokenised_body(&identity) else { continue };
            let changed = change(&body);
            if changed == body {
                continue;
            }
            match mail.rewrite_body(&identity, &changed) {
                Ok(()) => outcome.rewritten.push(source),
                Err(e) => {
                    tracing::warn!("personal-data review: a message was left, to try again: {e}");
                    outcome.left.push(source);
                }
            }
        }
        Ok(outcome)
    }

    async fn rewrite(&self, id: &str, change: &impl Fn(&str) -> String) -> anyhow::Result<bool> {
        let view = match self.docs.read(id).await {
            Ok(v) => v,
            Err(sovereign_docs::DocError::NotFound(_)) | Err(sovereign_docs::DocError::Purged(_)) => return Ok(false),
            Err(e) => return Err(anyhow::anyhow!("{id}: {e}")),
        };
        if view.trashed_at.is_some() || !matches!(view.writable, Writable::Yes) {
            return Ok(false);
        }
        let revision = view.revision.clone();
        let old_title = view.title.clone();
        let Some(mut doc) = view.doc else { return Ok(false) };
        let title = change(&old_title);
        let mut edits: Vec<(TextField, String)> = vec![];
        for b in doc.blocks() {
            let fields = [
                (TextField::Text(b.id()), b.text()),
                (TextField::Caption(b.id()), b.caption()),
                (TextField::Alt(b.id()), b.image_alt()),
            ];
            for (field, text) in fields {
                if let Some(text) = text {
                    let changed = change(text);
                    if changed != text {
                        edits.push((field, changed));
                    }
                }
            }
        }
        if title == old_title && edits.is_empty() {
            return Ok(false);
        }
        for (field, text) in &edits {
            let r = match field {
                TextField::Text(b) => doc.set_text(*b, text),
                TextField::Caption(b) => doc.set_caption(*b, text),
                TextField::Alt(b) => doc.set_image_alt(*b, text),
                TextField::Title => Ok(()),
            };
            r.map_err(|e| anyhow::anyhow!("{id}: {e:?}"))?;
        }
        // SW10's test seam (by the test author of lot F): between the read
        // above and the save below.
        #[cfg(test)]
        if let Some(f) = &self.between_read_and_save {
            f(id.to_string()).await;
        }
        let edit = Edit {
            base: revision,
            title: (title != old_title).then_some(title),
            content: Some(EditContent::V2(doc.to_json_string())),
            origin: Origin::PiiReview,
            explicit: false,
            pasted_tokens: vec![],
        };
        let out = self.docs.save(id, edit).await.map_err(|e| anyhow::anyhow!("{id}: {e}"))?;
        Ok(out.changed)
    }
}

/// A review's stamp: now, RFC 3339, UTC, to the microsecond, so that two
/// stamps compare as strings.
pub fn review_stamp_now() -> String {
    sovereign_core::clock::now().format("%Y-%m-%dT%H:%M:%S%.6fZ").to_string()
}

/// The messages a record is found in, each once, by the record's source id for it.
fn messages_of(r: &PiiRecord) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for s in &r.sources {
        if s.source_kind == SourceKind::Message && !out.contains(&s.source_id) {
            out.push(s.source_id.clone());
        }
    }
    out
}

/// A message's identity from the source id the mail ingest gives it (`mail:<hex>`).
fn message_identity(source: &str) -> Option<Vec<u8>> {
    let hex = source.strip_prefix("mail:")?;
    if hex.len() % 2 != 0 {
        return None;
    }
    (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok()).collect()
}

/// The documents a record is found in, each once.
fn documents_of(r: &PiiRecord) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for s in &r.sources {
        if s.source_kind == SourceKind::Document && !out.contains(&s.source_id) {
            out.push(s.source_id.clone());
        }
    }
    out
}
