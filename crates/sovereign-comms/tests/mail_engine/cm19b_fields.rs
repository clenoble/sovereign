//! **CM19b — What a sender wrote stays inside the message: the engine's and the store's part**
//! (spec ch. 13, *Email, read-only — contract (C-COMMS)*, at v2.0.209; step L4d).
//!
//! « The subject and the attachments' names are scanned for personal data as the body is. **They
//! are stored in their tokenised form beside the body,** by the ingest at fetch and by the sweep,
//! and a finding in them is keyed by its field as well as its span (ch. 09, SW2: « within its field
//! »), so equal spans in two fields make two records; the body's findings keep the keys they have. »
//!
//! **Held here:**
//! - at the fetch, with the persona's ingest: the subject (decoded, as the inbox shows it) and each
//!   attachment's name are given to the ingest as their own fields, with the message's identity,
//!   and the store keeps the text the ingest answers for each, beside the body; the body is given as
//!   before (`tokenise`), so its keys are unchanged;
//! - without the ingest (the persona's key absent), the subject and the names are « not scanned »,
//!   as the body is; the sweep then gives them to the ingest and keeps its answers;
//! - what is kept survives a reopening of the store.
//! The keys of the records (field and span) are the ingest's, held in `sovereign-ai`,
//! `src/pii/c_comms_cm19b_tests.rs`; the inbox that shows them, in `sovereign-shell`,
//! `src/c_comms_l4d_tests.rs`.
//!
//! **The seams** (module `sovereign_comms::mail`, mail feature, and `sovereign_comms::pii_hook`):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `pii_hook::MailField`, `MailIngestHook::tokenise_field` | as `sovereign-ai`'s `c_comms_cm19b_tests.rs` names them | the engine gives the body to `tokenise` (as before: the existing fakes count those calls) and the subject and each attachment's name to `tokenise_field`, each with the message's identity (CM7) |
//! | `MailStore::subject` | `pub fn subject(&self, identity: &MessageIdentity) -> Option<StoredBody>` | the subject the store keeps for a message it lists: `Tokenised(text)`, the ingest's answer for the subject as decoded; `NotScanned` until an ingest answers; `NoText` for a message with no subject (or an empty one); `None` for a message not listed |
//! | `MailStore::attachment_names` | `pub fn attachment_names(&self, identity: &MessageIdentity) -> Option<Vec<StoredBody>>` | one entry per attachment, in the walk's order (CM8): `Tokenised(text)` the ingest's answer for its name, `NotScanned` until an ingest answers, `NoText` for an attachment with no name; empty for a message with no attachment; `None` for a message not listed |
//!
//! **Readings chosen** (the implementer may report one as wrong, not edit it):
//! - « Scanned as the body is » covers the moments the body is scanned: at the fetch when the ingest
//!   is given, by the sweep otherwise; the message is analysed as a whole (one « not scanned » state
//!   for its body, subject and names), so a message the sweep analyses has all three kept.
//! - The subject given to the ingest is the subject decoded (encoded words, RFC 2047), its folding
//!   undone, as the inbox shows it.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use sovereign_comms::mail::{MailStore, StoredBody};
use sovereign_comms::pii_hook::{MailField, MailIngestHook};

use crate::support::*;

const VALUE: &str = "alice.private@example.test";

/// What a field's text becomes: each occurrence of the value replaced by a token naming the field
/// and the place, so that one field's answer is told from another's.
fn token_for(field: &str, at: usize) -> String {
    format!("[pii:{field}-at{at}]")
}

fn tokenised(field: &str, text: &str) -> String {
    let mut out = text.to_string();
    while let Some(at) = out.find(VALUE) {
        out.replace_range(at..at + VALUE.len(), &token_for(field, at));
    }
    out
}

fn field_name(f: MailField) -> String {
    match f {
        MailField::Body => "body".into(),
        MailField::Subject => "subject".into(),
        MailField::AttachmentName(i) => format!("attachment{i}"),
    }
}

/// One call the engine made: identity, field (the body's calls through `tokenise` named `Body`),
/// text.
#[derive(Clone, Debug)]
struct Call {
    identity: Vec<u8>,
    field: MailField,
    text: String,
}

/// A field-aware ingest the test reads: it records every call and answers `tokenised`.
#[derive(Default)]
struct FieldIngest {
    calls: Mutex<Vec<Call>>,
}

impl FieldIngest {
    fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }
    fn calls_with(&self, identity: &[u8], field: MailField) -> Vec<Call> {
        self.calls().into_iter().filter(|c| c.identity == identity && c.field == field).collect()
    }
}

#[async_trait]
impl MailIngestHook for FieldIngest {
    async fn tokenise(&self, identity: &[u8], text: &str) -> Result<String, String> {
        self.calls.lock().unwrap().push(Call { identity: identity.to_vec(), field: MailField::Body, text: text.to_string() });
        Ok(tokenised("body", text))
    }
    async fn tokenise_field(&self, identity: &[u8], field: MailField, text: &str) -> Result<String, String> {
        self.calls.lock().unwrap().push(Call { identity: identity.to_vec(), field, text: text.to_string() });
        Ok(tokenised(&field_name(field), text))
    }
}

/// `=?UTF-8?B?…?=` of `s`.
fn encoded_word(s: &str) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let b = s.as_bytes();
    let mut out = String::new();
    for chunk in b.chunks(3) {
        let n = (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    format!("=?UTF-8?B?{out}?=")
}

/// The decoded subject of the mail below.
fn subject_of(marker: &str) -> String {
    format!("Caf\u{e9} {VALUE} {marker}")
}

const FIRST_NAME: &str = "alice.private@example.test notes.txt";
const SECOND_NAME: &str = "summary.pdf";

/// A verified mail whose subject (an encoded word, folded) and first attachment's name hold the
/// value; a second attachment named without it; a third with no name.
fn mail(marker: &str) -> Vec<u8> {
    format!(
        "{}\r\n\
         From: Alice <alice@good.test>\r\n\
         To: person@one.test\r\n\
         Subject: {}\r\n {marker}\r\n\
         Date: {}\r\n\
         Message-ID: <{}@good.test>\r\n\
         MIME-Version: 1.0\r\n\
         Content-Type: multipart/mixed; boundary=\"b1\"\r\n\
         \r\n\
         --b1\r\n\
         Content-Type: text/plain; charset=UTF-8\r\n\
         \r\n\
         The body of {marker}, from {VALUE}.\r\n\
         --b1\r\n\
         Content-Type: text/plain; name=\"{FIRST_NAME}\"\r\n\
         Content-Disposition: attachment; filename=\"{FIRST_NAME}\"\r\n\
         \r\n\
         first attachment\r\n\
         --b1\r\n\
         Content-Type: application/pdf; name=\"{SECOND_NAME}\"\r\n\
         Content-Disposition: attachment; filename=\"{SECOND_NAME}\"\r\n\
         Content-Transfer-Encoding: base64\r\n\
         \r\n\
         JVBERi0xLjQK\r\n\
         --b1\r\n\
         Content-Type: application/octet-stream\r\n\
         Content-Disposition: attachment\r\n\
         \r\n\
         nameless\r\n\
         --b1--\r\n",
        dmarc_pass("good.test"),
        encoded_word(&format!("Caf\u{e9} {VALUE}")),
        ago(2).to_rfc2822(),
        marker.replace(' ', "-")
    )
    .into_bytes()
}

fn expected_names() -> Vec<StoredBody> {
    vec![
        StoredBody::Tokenised(tokenised("attachment0", FIRST_NAME)),
        StoredBody::Tokenised(tokenised("attachment1", SECOND_NAME)),
        StoredBody::NoText,
    ]
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm19b_at_the_fetch_the_subject_and_the_attachments_names_are_tokenised_beside_the_body() {
    let servers = Servers::start().await;
    let one = &servers.one;
    one.deliver(USER_ONE, "INBOX", &mail("cm19b fetched"), ago(2));
    let device = Device::new("cm19b-fetch", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let hook = Arc::new(FieldIngest::default());
    let Account { id, channel } = persona.account_verified_by(one, USER_ONE, PROVIDER_ONE);
    let mut account = Account { id, channel: channel.with_mail_ingest(hook.clone()) };
    account.sync().await;

    let s = the_stored(&persona.store, "cm19b fetched");
    let identity = s.identity.as_bytes();
    let subject = hook.calls_with(identity, MailField::Subject);
    assert_eq!(subject.len(), 1, "CM19b: the subject is given to the ingest once, as its own field: {:?}", hook.calls());
    assert_eq!(subject[0].text, subject_of("cm19b fetched"), "CM19b: the subject given is not the subject as decoded");
    for (i, name) in [(0, FIRST_NAME), (1, SECOND_NAME)] {
        let c = hook.calls_with(identity, MailField::AttachmentName(i));
        assert_eq!(c.len(), 1, "CM19b: attachment {i}'s name is given to the ingest once, as its own field: {:?}", hook.calls());
        assert_eq!(c[0].text, name, "CM19b: attachment {i}'s name given is not its name");
    }
    assert_eq!(hook.calls_with(identity, MailField::Body).len(), 1, "the body is given to the ingest as before, once");

    assert_eq!(
        persona.store.subject(&s.identity),
        Some(StoredBody::Tokenised(tokenised("subject", &subject_of("cm19b fetched")))),
        "CM19b: the subject is stored in its tokenised form, the ingest's answer"
    );
    assert_eq!(persona.store.attachment_names(&s.identity), Some(expected_names()), "CM19b: the attachments' names are stored tokenised");
    assert_eq!(
        persona.store.body(&s.identity),
        Some(StoredBody::Tokenised(tokenised("body", &format!("The body of cm19b fetched, from {VALUE}.")))),
        "the body is stored as before"
    );

    let reopened = MailStore::open(&device.base(), A, MAIL_KEY_A).expect("the store opens again");
    assert_eq!(reopened.subject(&s.identity), persona.store.subject(&s.identity), "the stored subject is not kept across a reopening");
    assert_eq!(reopened.attachment_names(&s.identity), Some(expected_names()), "the stored names are not kept across a reopening");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm19b_without_the_ingest_they_are_not_scanned_and_the_sweep_tokenises_them() {
    let servers = Servers::start().await;
    let one = &servers.one;
    one.deliver(USER_ONE, "INBOX", &mail("cm19b swept"), ago(2));
    one.deliver(USER_ONE, "INBOX", &received("cm19b plain", "Bob <bob@good.test>", &[&dmarc_pass("good.test")], ago(1)), ago(1));
    let device = Device::new("cm19b-sweep", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;

    let s = the_stored(&persona.store, "cm19b swept");
    assert_eq!(persona.store.subject(&s.identity), Some(StoredBody::NotScanned), "CM19b: a subject no ingest answered is « not scanned »");
    assert_eq!(
        persona.store.attachment_names(&s.identity),
        Some(vec![StoredBody::NotScanned, StoredBody::NotScanned, StoredBody::NoText]),
        "CM19b: names no ingest answered are « not scanned » (a nameless attachment has no text)"
    );
    let plain = the_stored(&persona.store, "cm19b plain");
    assert_eq!(persona.store.attachment_names(&plain.identity), Some(Vec::new()), "a message with no attachment has no names");

    let hook = FieldIngest::default();
    let report = persona.store.sweep_unanalysed(&hook, 10).await;
    assert!(report.analysed.contains(&s.identity), "precondition: the sweep analyses the message: {report:?}");
    let identity = s.identity.as_bytes();
    assert_eq!(hook.calls_with(identity, MailField::Subject).len(), 1, "CM19b: the sweep gives the subject to the ingest: {:?}", hook.calls());
    assert_eq!(
        persona.store.subject(&s.identity),
        Some(StoredBody::Tokenised(tokenised("subject", &subject_of("cm19b swept")))),
        "CM19b: the sweep keeps the subject's tokenised form"
    );
    assert_eq!(persona.store.attachment_names(&s.identity), Some(expected_names()), "CM19b: the sweep keeps the names' tokenised form");
    assert_eq!(
        persona.store.subject(&plain.identity),
        Some(StoredBody::Tokenised(tokenised("subject", "cm19b plain"))),
        "a subject with no value found is kept as the ingest answered it"
    );
}
