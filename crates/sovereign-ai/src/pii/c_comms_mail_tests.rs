//! **C-COMMS CM10** (spec ch. 13, *Email, read-only — contract (C-COMMS)*), the personal-data side:
//! the ingest the mail engine is given, and the form the inbox shows of a stored body.
//!
//! « The body Sovereign stores is its tokenised form, and the inbox shows each token by its label,
//! never the raw token (through v0.0.13 the shell drew the stored body as it was). That body is
//! written once at ingest (ch. 09, the ingest invariant) […].
//! - Ingest on every device converges: a personal-data record found in a message is keyed by the
//!   message's identity (CM7) and the value's first span, one record per value in a message, as for
//!   a document, so two devices that ingest the same message make the same record and the same
//!   token, and both occurrences of a value take that token.
//! - Its records take ch. 09's review threshold, as a document's do: under it, unreviewed, the value
//!   left readable and masked at read; at or above it, tokenised.
//! - Detection is by patterns only (ch. 09: no named-entity model at ingest). »
//!
//! And ch. 09, the ingest invariant: « After ingest, a body holds tokens, not raw PII values, and its
//! raw form exists only encrypted. » (spec v2.0.193)
//!
//! **The seams** (module `crate::pii::mail`; this crate depends on `sovereign-comms` without its mail
//! feature, for the hook's trait):
//!
//! | Seam | Signature | Needed by |
//! |---|---|---|
//! | `RegexMailIngest` | `pub struct RegexMailIngest`; `pub fn new(db: Arc<dyn GraphDB>, account_key: Arc<AccountKey>) -> Self`; `impl sovereign_comms::pii_hook::MailIngestHook for RegexMailIngest`: the persona's mail ingest, by patterns, its records written to `db`, keyed by the message's identity and the value's first span, one record per value in a message | CM10 |
//! | `RegexMailIngest::with_config` | `pub fn with_config(self, config: crate::pii::pipeline::PipelineConfig) -> Self`: the pipeline's settings, its review threshold among them (`PipelineConfig::default()` without it, as a document's ingest) | CM10 |
//! | `body_for_display` | `pub fn body_for_display(tokenised: &str, records: &[PiiRecord]) -> String`: the form the inbox shows of a stored body, each token by its label (`PiiKind::label`), never the raw token; in this crate, which the shell links, tested without a window | CM10 |
//!
//! What is held here:
//! - the ingest's text holds no value it found, and holds tokens; each token names a record of the
//!   store whose value, encrypted under the account key, is the value found (« its raw form exists
//!   only encrypted »);
//! - two devices (two stores, one account key) given the same identity and text answer the same
//!   text, with the same records: same ids, same kinds, same values;
//! - the records are keyed by the identity and the value: another message's identity gives other
//!   tokens, and the same value at two places of one message gives one token, one record, the same
//!   on two devices;
//! - the review threshold (a regex finding's confidence is 1.0, so the threshold is set through the
//!   pipeline's settings, as the documents' pipeline tests do): at or above it, the value is
//!   tokenised; under it, its record is written « unreviewed », the value left readable in the
//!   text, and masked when read for the model (`orchestrator_c_comms_tests.rs`);
//! - ingesting the same message again on one device (a retry, a restart) answers the same text and
//!   writes no second record;
//! - a value is found by patterns, with no model: the ingest needs none to be given;
//! - the inbox's form: each token by its label, the rest of the text as it is, no raw token, a
//!   token whose record is not there by a label too.
//!
//! **For other tests, with the clause:** the engine's half (each new message ingested once, its
//! body stored, « not scanned » and its retry, the original kept as received) is in
//! `sovereign-comms`, `tests/mail_engine/cm10_original_and_body.rs`; drawing the inbox is its own
//! lot's. « or after the person's confirmation for what the sweep finds » is lot LS(b)'s.
//!
//! Written before the code by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::collections::BTreeMap;
use std::sync::Arc;

use sovereign_comms::pii_hook::MailIngestHook;
use sovereign_crypto::vault::EncryptedBlob;
use sovereign_db::schema::{PiiKind, PiiRecord};
use sovereign_db::traits::GraphDB;

use crate::docs_host::testing::{account_key, encrypted_memory_store};
use crate::pii::mail::{body_for_display, RegexMailIngest};

const EMAIL_VALUE: &str = "alice.private@example.test";
const IBAN_VALUE: &str = "CH93 0076 2011 6238 5295 7";
const TEXT: &str = "Please write to alice.private@example.test, and pay to CH93 0076 2011 6238 5295 7 by Friday.";

/// A message's identity, as the engine gives it (CM7's keyed hash: 32 bytes).
const IDENTITY: [u8; 32] = [0x5A; 32];
const OTHER_IDENTITY: [u8; 32] = [0x6B; 32];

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

async fn ingest(db: Arc<dyn GraphDB>, identity: &[u8], text: &str) -> String {
    RegexMailIngest::new(db, account_key()).tokenise(identity, text).await.expect("the ingest runs")
}

#[tokio::test]
async fn cm10_the_ingest_replaces_each_value_found_by_a_token_whose_record_holds_it_encrypted() {
    let store = encrypted_memory_store("cm10-tokenise").await;
    let out = ingest(store.clone(), &IDENTITY, TEXT).await;

    assert!(!out.contains(EMAIL_VALUE), "the e-mail address is in the ingest's text: {out}");
    assert!(!out.contains(IBAN_VALUE), "the IBAN is in the ingest's text: {out}");
    assert!(out.starts_with("Please write to "), "the text around the values is not kept: {out}");
    assert!(out.ends_with(" by Friday."), "the text around the values is not kept: {out}");
    let ids = token_ids(&out);
    assert!(!ids.is_empty(), "the ingest's text holds no token: {out}");

    let records = records_by_id(store.as_ref()).await;
    for id in &ids {
        assert!(records.contains_key(id), "a token names no record of the store: {id}");
    }
    let values: Vec<&(PiiKind, String)> = ids.iter().map(|id| &records[id]).collect();
    assert!(
        values.iter().any(|(k, v)| *k == PiiKind::Email && v == EMAIL_VALUE),
        "no token's record holds the e-mail address, kind Email: {values:?}"
    );
    assert!(values.iter().any(|(_, v)| IBAN_VALUE.contains(v.as_str()) && v.len() >= 10), "no token's record holds the IBAN: {values:?}");
    for (_, v) in values {
        assert!(TEXT.contains(v.as_str()), "a token's record holds a value that is not in the text: {v:?}");
    }
}

#[tokio::test]
async fn cm10_two_devices_that_ingest_the_same_message_make_the_same_records_and_the_same_tokens() {
    let first = encrypted_memory_store("cm10-device-one").await;
    let second = encrypted_memory_store("cm10-device-two").await;
    let a = ingest(first.clone(), &IDENTITY, TEXT).await;
    let b = ingest(second.clone(), &IDENTITY, TEXT).await;
    assert_eq!(a, b, "two devices tokenised the same message into another text");

    let ra = records_by_id(first.as_ref()).await;
    let rb = records_by_id(second.as_ref()).await;
    assert!(!ra.is_empty(), "the control: the ingest wrote records");
    assert_eq!(ra, rb, "two devices made other records (ids, kinds or values) for the same message");
}

#[tokio::test]
async fn cm10_one_record_per_value_in_a_message_keyed_by_the_messages_identity() {
    let store = encrypted_memory_store("cm10-keyed").await;
    let a = ingest(store.clone(), &IDENTITY, TEXT).await;
    let b = ingest(store.clone(), &OTHER_IDENTITY, TEXT).await;
    let (ia, ib) = (token_ids(&a), token_ids(&b));
    assert!(!ia.is_empty() && !ib.is_empty(), "precondition: both texts hold tokens");
    for id in &ia {
        assert!(!ib.contains(id), "another message's identity gave the same token: {id}");
    }
    let records = records_by_id(store.as_ref()).await;
    for id in ia.iter().chain(ib.iter()) {
        assert!(records.contains_key(id), "a token's record is gone after another message's ingest: {id}");
    }

    // The same value at two places of one message: both take one token, one record.
    let twice = format!("First {EMAIL_VALUE}, and again {EMAIL_VALUE}.");
    let before = records_by_id(store.as_ref()).await.len();
    let t = ingest(store.clone(), &[0x7C; 32], &twice).await;
    let it = token_ids(&t);
    assert_eq!(it.len(), 2, "two occurrences, {} tokens: {t}", it.len());
    assert_eq!(it[0], it[1], "the same value at two places of one message took two tokens: {t}");
    assert!(!t.contains(EMAIL_VALUE), "an occurrence of the value is left in the text: {t}");
    let after = records_by_id(store.as_ref()).await;
    assert_eq!(after.len(), before + 1, "the same value at two places of one message made {} records", after.len() - before);

    // And the same on another device.
    let other = encrypted_memory_store("cm10-keyed-other").await;
    let t2 = ingest(other.clone(), &[0x7C; 32], &twice).await;
    assert_eq!(t2, t, "another device tokenised a repeated value otherwise");
    let r2 = records_by_id(other.as_ref()).await;
    assert_eq!(r2.get(&it[0]), after.get(&it[0]), "another device made another record for a repeated value");
}

#[tokio::test]
async fn cm10_ingesting_the_same_message_again_answers_the_same_text_and_writes_no_second_record() {
    let store = encrypted_memory_store("cm10-again").await;
    let a = ingest(store.clone(), &IDENTITY, TEXT).await;
    let before = records_by_id(store.as_ref()).await;
    let b = ingest(store.clone(), &IDENTITY, TEXT).await;
    let after = records_by_id(store.as_ref()).await;
    assert_eq!(a, b, "a second ingest of the same message answered another text");
    assert_eq!(before, after, "a second ingest of the same message changed the records");
}

#[tokio::test]
async fn cm10_the_inbox_shows_each_token_by_its_label_never_the_raw_token() {
    let store = encrypted_memory_store("cm10-display").await;
    let out = ingest(store.clone(), &IDENTITY, TEXT).await;
    let records: Vec<PiiRecord> = store.list_pii_records(None, None, None).await.unwrap();

    let shown = body_for_display(&out, &records);
    assert!(!shown.contains("[pii:"), "the inbox's form holds a raw token: {shown}");
    assert!(!shown.contains(EMAIL_VALUE) && !shown.contains(IBAN_VALUE), "the inbox's form holds a value: {shown}");
    assert!(
        shown.starts_with(&format!("Please write to {}", PiiKind::Email.label())),
        "the e-mail address is not shown by its label: {shown}"
    );
    assert!(shown.ends_with(" by Friday."), "the text around the tokens is not shown as it is: {shown}");

    // A token whose record is not there (not yet received by sync): a label, never the raw token.
    let lone = "See [pii:pii_record:abcdefghabcdefghabcdefghabcdefgh] soon.";
    let shown = body_for_display(lone, &records);
    assert!(!shown.contains("[pii:") && !shown.contains("abcdefgh"), "a token without its record is shown raw: {shown}");
    assert!(shown.starts_with("See ") && shown.ends_with(" soon."), "the text around it is not kept: {shown}");
}

/// The pipeline's settings with `threshold` as its review threshold.
fn with_threshold(threshold: f32) -> crate::pii::pipeline::PipelineConfig {
    crate::pii::pipeline::PipelineConfig { review_threshold: threshold, ..Default::default() }
}

#[tokio::test]
async fn cm10_at_the_review_threshold_a_value_is_tokenised() {
    // A regex finding's confidence is 1.0: a threshold of 1.0 is « at it ».
    let store = encrypted_memory_store("cm10-at-threshold").await;
    let out = RegexMailIngest::new(store.clone(), account_key())
        .with_config(with_threshold(1.0))
        .tokenise(&IDENTITY, TEXT)
        .await
        .expect("the ingest runs");
    assert!(!out.contains(EMAIL_VALUE), "a value at the threshold was left in the text: {out}");
    assert!(!token_ids(&out).is_empty(), "a value at the threshold was not tokenised: {out}");
}

#[tokio::test]
async fn cm10_under_the_review_threshold_a_value_is_left_readable_and_its_record_unreviewed() {
    let store = encrypted_memory_store("cm10-under-threshold").await;
    let out = RegexMailIngest::new(store.clone(), account_key())
        .with_config(with_threshold(1.5))
        .tokenise(&IDENTITY, TEXT)
        .await
        .expect("the ingest runs");
    assert_eq!(out, TEXT, "a value under the threshold was not left readable");
    let records: Vec<PiiRecord> = store.list_pii_records(None, None, None).await.unwrap();
    let key = account_key();
    let email = records
        .iter()
        .find(|r| {
            EncryptedBlob::from_pair(r.value_encrypted.clone(), r.value_nonce.clone()).decrypt_to_string(&key).ok().as_deref()
                == Some(EMAIL_VALUE)
        })
        .expect("a value under the threshold has its record, its value encrypted");
    assert_eq!(email.review_state, sovereign_db::schema::ReviewState::Unreviewed, "a value under the threshold is not « unreviewed »");
    for r in &records {
        assert_eq!(r.review_state, sovereign_db::schema::ReviewState::Unreviewed, "a record under the threshold is {:?}", r.review_state);
    }
}
