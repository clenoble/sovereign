//! Hook trait invoked after a message has been persisted, to give the
//! PII pipeline a chance to scan + tokenize the body.
//!
//! Defined here so `sovereign-comms` doesn't depend on `sovereign-ai`
//! (which transitively pulls in `llama-cpp-2` — a heavy build dep that
//! the comms layer should not require). The default Sovereign GE
//! integration provides an implementation in `sovereign-app` that
//! reuses the same `ingest_text` orchestrator that the Document path
//! uses (`sovereign-ai/pii/ingest.rs`).
//!
//! Best-effort: hook errors are logged by the implementation, never
//! propagated. A failed ingest leaves the message body in raw form;
//! the plan's idle-sweep mechanism rescans messages with no
//! `pii_scanned_at` marker.

use async_trait::async_trait;
use sovereign_db::schema::{Contact, Message};

/// Invoked by each channel's `send_message` after the outbound
/// `Message` has been persisted AND the per-message PII pipeline
/// (`MessageIngestHook`) has tokenized its body.
///
/// Implementations parse the canonical body for `[pii:<record_id>]`
/// tokens and write a `ShareRecord` per (token × recipient entity)
/// pair, building the sharing ledger. Outbound-only — inbound
/// messages don't fire this hook because receiving PII isn't a
/// disclosure.
///
/// Lives in `sovereign-comms` (alongside the message + contact
/// hooks) so the comms layer can fire it without depending on
/// `sovereign-ai`.
#[async_trait]
pub trait ShareIngestHook: Send + Sync {
    async fn after_outbound_message(&self, message: &Message);
}

/// Invoked once per `Message` after `db.create_message` has assigned an
/// ID. Implementations typically call `db.update_message_body` and
/// `db.update_message_pii_fields` to persist canonical body + encrypted
/// raw body + scan timestamp.
///
/// The hook receives the persisted message (with ID set) so it can use
/// the ID as the `source_id` for the PII pipeline's `SourceRef`s.
#[async_trait]
pub trait MessageIngestHook: Send + Sync {
    async fn after_message_created(&self, message: &Message);
}

/// Invoked once per `Contact` after `db.create_contact` has assigned an
/// ID. Channels create stub contacts whenever they encounter a new
/// address (resolve_contact_id), so this fires on first sight of every
/// counterparty.
///
/// Implementations typically:
///   - write a `PiiRecord` per `ChannelAddress` (Email / Phone kind)
///     so the dashboard inventory knows the contact's identifiers
///     without modifying the addresses themselves (addresses ARE the
///     identifier — they stay raw, per the plan)
///   - if `notes` is non-empty, scan + tokenize and rewrite via
///     `db.update_contact`
///   - call `db.update_contact_pii_fields` to set `pii_scanned_at`.
#[async_trait]
pub trait ContactIngestHook: Send + Sync {
    async fn after_contact_created(&self, contact: &Contact);
}

/// The personal-data ingest of a fetched message (spec ch. 13, C-COMMS, CM10), given the message's
/// identity (its keyed hash, CM7) and the text the MIME walk shows. It returns the text with each
/// value found replaced by its token, the record of each keyed by that identity and the span, so
/// that two devices that ingest the same message make the same records and tokens. An error leaves
/// the message « not scanned », retried at the next fetch.
///
/// Not behind the mail feature, so that the crate holding the personal-data pipeline implements it
/// without the engine.
#[async_trait]
pub trait MailIngestHook: Send + Sync {
    async fn tokenise(&self, identity: &[u8], text: &str) -> Result<String, String>;

    /// A field of the message (CM19b): its text with each value found replaced by its token, the
    /// record keyed by the message's identity, the field and the span; for [`MailField::Body`],
    /// exactly what [`Self::tokenise`] answers. The default, for an ingest that scans no field,
    /// answers the text as it is and never calls `tokenise`.
    async fn tokenise_field(&self, identity: &[u8], field: MailField, text: &str) -> Result<String, String> {
        let _ = (identity, field);
        Ok(text.to_string())
    }
}

/// A field of a message, where a value is found (CM19b): its body, its subject, or the name of its
/// `i`-th attachment in the walk's order (CM8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MailField {
    Body,
    Subject,
    AttachmentName(usize),
}

/// The stored bodies of a persona's messages on this device, by the message's identity (CM7's bytes,
/// as the ingest was given them): what her review rewrites when she dismisses a value found in a
/// message, or takes the dismissal back (spec ch. 09, C-SWEEP SW5; ch. 13, CM10). Not behind the mail
/// feature, so that the crate holding the review uses it without the engine.
pub trait MailBodies: Send + Sync {
    /// The body the store keeps when it is the tokenised form; none for a message it does not list,
    /// or « not scanned », or with no text.
    fn tokenised_body(&self, identity: &[u8]) -> Option<String>;
    /// Replaces that body; an error when it cannot (a message not listed, a body not tokenised),
    /// nothing changed then. The message's original is never changed.
    fn rewrite_body(&self, identity: &[u8], body: &str) -> Result<(), String>;
}
