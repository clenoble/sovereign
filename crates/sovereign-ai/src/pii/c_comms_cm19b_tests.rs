//! **C-COMMS CM19b, the personal-data side** (spec ch. 13, *Email, read-only — contract (C-COMMS)*,
//! at v2.0.209; step L4d of the plan `v0.0.14-scope.md`, « L4 in steps, for the chain »).
//!
//! « The subject and the attachments' names are scanned for personal data as the body is. **They
//! are stored in their tokenised form beside the body,** by the ingest at fetch and by the sweep,
//! and a finding in them is keyed by its field as well as its span (ch. 09, SW2: « within its field
//! »), so equal spans in two fields make two records; the body's findings keep the keys they have.
//! They are built with the inbox that shows them, since nothing before it shows or reads a
//! subject. »
//!
//! **Held here** (the ingest, in this crate; what the engine and the store do with it is held in
//! `sovereign-comms`, `tests/mail_engine/cm19b_fields.rs`; what the inbox shows, in
//! `sovereign-shell`, `src/c_comms_l4d_tests.rs`):
//! - a subject and an attachment's name are tokenised as a body is: no value found left in the
//!   text, each token naming a record of the store that holds the value encrypted;
//! - a value at the same span in the subject and in the body makes two records, two tokens;
//! - the body's findings keep the keys they have: the body given as a field answers the same text,
//!   with the same records, as the ingest of a body always did, and its tokens are the ones the
//!   ingest made before this step (read on `main` at `7147974c`, below);
//! - two devices give a subject the same tokens and the same records (SW2, CM10: ingest converges);
//!   ingesting it again writes no second record.
//!
//! **The seams** (module `sovereign_comms::pii_hook`, not behind the mail feature):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `MailField` | `#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub enum MailField { Body, Subject, AttachmentName(usize) }` | a field of a message, where a value is found; `AttachmentName(i)` the name of its `i`-th attachment in the walk's order (CM8) |
//! | `MailIngestHook::tokenise_field` | `async fn tokenise_field(&self, identity: &[u8], field: MailField, text: &str) -> Result<String, String>`, with a default body (the trait's existing implementations, the engine tests' fakes among them, do not write it; the default never calls `tokenise`) | `field`'s text with each value found replaced by its token, its record keyed by the message's identity, the field and the span; for `MailField::Body`, exactly what `tokenise` answers, with the same records |
//! | `RegexMailIngest` | implements `tokenise_field` | as above, by patterns, as its `tokenise` |
//!
//! **Readings chosen** (the implementer may report one as wrong, not edit it):
//! - Each attachment's name is a field of its own: two attachments of one message with the same
//!   name, a value at the same span in each, make two records.
//! - « Keep the keys they have » is read on the tokens: the body's tokens for a fixed identity and
//!   text are the ones `main` gave before this step (constants below, read by running the ingest on
//!   `main` at `7147974c`, 2026-11-28).
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::collections::BTreeMap;
use std::sync::Arc;

use sovereign_comms::pii_hook::{MailField, MailIngestHook};
use sovereign_crypto::vault::EncryptedBlob;
use sovereign_db::schema::PiiKind;
use sovereign_db::traits::GraphDB;

use crate::docs_host::testing::{account_key, encrypted_memory_store};
use crate::pii::mail::RegexMailIngest;

const EMAIL_VALUE: &str = "alice.private@example.test";

/// A message's identity, as the engine gives it (CM7's keyed hash: 32 bytes).
const IDENTITY: [u8; 32] = [0x5A; 32];

/// A text whose value is at its very start, so that the subject, the body and the attachments'
/// names below hold it at the same span.
fn at_start(rest: &str) -> String {
    format!("{EMAIL_VALUE}{rest}")
}

/// The body this file pins, and the record ids `main` gave its tokens before this step.
const PINNED_BODY: &str = "alice.private@example.test wrote to us on Friday.";
const PINNED_BODY_IDS: [&str; 1] = [PINNED_BODY_ID_0];
const PINNED_BODY_ID_0: &str = "pii_record:521837c8bc2c087061c45c27da85285a";

/// The record ids named by the tokens of `text`, in order.
fn token_ids(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("[pii:") {
        let after = &rest[at + 5..];
        let end = after.find(']').expect("a token closes");
        out.push(after[..end].to_string());
        rest = &after[end + 1..];
    }
    out
}

/// Each record of the store, by id: its kind and its value decrypted under the account key.
async fn records_by_id(db: &dyn GraphDB) -> BTreeMap<String, (PiiKind, String)> {
    let key = account_key();
    let mut out = BTreeMap::new();
    for r in db.list_pii_records(None, None, None).await.unwrap() {
        let value = EncryptedBlob::from_pair(r.value_encrypted.clone(), r.value_nonce.clone())
            .decrypt_to_string(&key)
            .expect("a record's value opens under the account key");
        out.insert(r.id_string().expect("a stored record has an id"), (r.kind.clone(), value));
    }
    out
}

fn ingest_of(db: Arc<dyn GraphDB>) -> RegexMailIngest {
    RegexMailIngest::new(db, account_key())
}

async fn field(db: Arc<dyn GraphDB>, f: MailField, text: &str) -> String {
    ingest_of(db).tokenise_field(&IDENTITY, f, text).await.expect("the ingest runs")
}

#[tokio::test]
async fn cm19b_a_subject_and_an_attachments_name_are_tokenised_as_a_body_is() {
    let store = encrypted_memory_store("cm19b-tokenised").await;
    for (f, text) in [
        (MailField::Subject, at_start(" asked about the invoice")),
        (MailField::AttachmentName(0), at_start(" notes.txt")),
    ] {
        let out = field(store.clone(), f, &text).await;
        assert!(!out.contains(EMAIL_VALUE), "CM19b: the value found is left in the {f:?}: {out}");
        let ids = token_ids(&out);
        assert_eq!(ids.len(), 1, "CM19b: the {f:?} holds one token for its one value: {out}");
        let records = records_by_id(store.as_ref()).await;
        assert_eq!(
            records.get(&ids[0]),
            Some(&(PiiKind::Email, EMAIL_VALUE.to_string())),
            "CM19b: the {f:?}'s token names a record that holds the value, encrypted"
        );
    }
}

#[tokio::test]
async fn cm19b_equal_spans_in_two_fields_make_two_records() {
    let store = encrypted_memory_store("cm19b-two-fields").await;
    let subject = field(store.clone(), MailField::Subject, &at_start(" asked about the invoice")).await;
    let body = field(store.clone(), MailField::Body, &at_start(" wrote to us on Friday.")).await;
    let first = field(store.clone(), MailField::AttachmentName(0), &at_start(" notes.txt")).await;
    let second = field(store.clone(), MailField::AttachmentName(1), &at_start(" notes.txt")).await;
    let ids: Vec<String> = [&subject, &body, &first, &second].iter().map(|t| token_ids(t).remove(0)).collect();
    for i in 0..ids.len() {
        for j in i + 1..ids.len() {
            assert_ne!(
                ids[i], ids[j],
                "CM19b: a value at the same span in two fields took one token (fields {i} and {j} of subject, body, first and second attachment's name)"
            );
        }
    }
    let records = records_by_id(store.as_ref()).await;
    assert_eq!(records.len(), 4, "CM19b: equal spans in four fields make four records: {records:?}");
    for id in &ids {
        assert_eq!(records.get(id).map(|r| r.1.as_str()), Some(EMAIL_VALUE), "each field's record holds the value");
    }
}

#[tokio::test]
async fn cm19b_the_bodys_findings_keep_the_keys_they_have() {
    // The body given as a field answers what the ingest of a body answers, with the same records.
    let a = encrypted_memory_store("cm19b-body-field").await;
    let b = encrypted_memory_store("cm19b-body-plain").await;
    let as_field = field(a.clone(), MailField::Body, PINNED_BODY).await;
    let plain = ingest_of(b.clone()).tokenise(&IDENTITY, PINNED_BODY).await.expect("the ingest runs");
    assert_eq!(as_field, plain, "CM19b: the body given as a field is tokenised otherwise than a body");
    assert_eq!(records_by_id(a.as_ref()).await, records_by_id(b.as_ref()).await, "CM19b: the body as a field made other records");

    // And its tokens are the ones the ingest gave before this step.
    assert_eq!(token_ids(&plain), PINNED_BODY_IDS.to_vec(), "CM19b: the body's findings changed their keys: {plain}");
}

#[tokio::test]
async fn cm19b_a_subject_converges_on_two_devices_and_is_not_recorded_twice() {
    let first = encrypted_memory_store("cm19b-device-one").await;
    let second = encrypted_memory_store("cm19b-device-two").await;
    let subject = at_start(" asked about the invoice");
    let a = field(first.clone(), MailField::Subject, &subject).await;
    let b = field(second.clone(), MailField::Subject, &subject).await;
    assert_eq!(a, b, "CM19b (SW2): two devices tokenised the same subject into another text");
    assert_eq!(records_by_id(first.as_ref()).await, records_by_id(second.as_ref()).await, "two devices made other records for a subject");
    let again = field(first.clone(), MailField::Subject, &subject).await;
    assert_eq!(again, a, "the same subject ingested again answers another text");
    assert_eq!(records_by_id(first.as_ref()).await.len(), 1, "the same subject ingested again wrote a second record");
}
