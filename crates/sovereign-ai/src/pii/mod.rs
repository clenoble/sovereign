//! PII detection pipeline.
//!
//! Three stages, each producing a uniform [`Finding`]:
//!   1. [`regex`]            — deterministic, synchronous, confidence 1.0.
//!   2. [`ner`]              — LLM-NER for free-form names, orgs, addresses.
//!                             Confidence 0.0–1.0 from the model.
//!   3. [`entity_disambig`]  — auto-link a finding to an `Entity` by domain,
//!                             contact lookup, or fuzzy name match.
//!
//! The [`pipeline`] module wires the three stages together and produces the
//! per-source result that the ingest hooks (step 4) commit to the database.
//!
//! See `doc/plans/archive/plans/pii-management-dashboard.md` for the design.

pub mod commit;
pub mod entity_disambig;
pub mod finding_id;
pub mod ingest;
pub mod mail;
pub mod ner;
pub mod pipeline;
pub mod phone;
pub mod read_mask;
pub mod regex;
pub mod resolve;
pub mod review;
pub mod signal;
pub mod sweep;

// C-SWEEP (lot LS(a)): written before the code by its test author.
#[cfg(test)]
#[path = "c_sweep_tests.rs"]
mod c_sweep_tests;

// SW10 (lot F, v0.0.14): written before the code by its test author.
#[cfg(test)]
#[path = "c_sweep_sw10_tests.rs"]
mod c_sweep_sw10_tests;

// C-COMMS CM10 (lot L2, v0.0.14): the mail ingest and the inbox's form of a
// stored body, written before the code by its test author.
#[cfg(test)]
#[path = "c_comms_mail_tests.rs"]
mod c_comms_mail_tests;
// C-COMMS CM19b (spec ch. 13, step L4d): the subject and the attachments' names tokenised as
// the body is, a finding keyed by its field as well as its span; written before the code by its
// test author.
#[cfg(test)]
#[path = "c_comms_cm19b_tests.rs"]
mod c_comms_cm19b_tests;

// C-SWEEP, the message half (step LS(b), v0.0.14): written before the code by
// its test author.
#[cfg(test)]
#[path = "c_sweep_messages_tests.rs"]
mod c_sweep_messages_tests;

pub use sovereign_db::schema::PiiKind;
pub use sovereign_skills::skills::pii_detector::Locale;

/// A single PII finding from any stage of the pipeline.
///
/// Spans are UTF-8 byte offsets into the source text; samples are the
/// matched substring for traceability and review-queue display. The kind
/// is the typed [`PiiKind`] used by the schema, not the string-tagged
/// representation that lives inside the regex layer in `sovereign-skills`.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub kind: PiiKind,
    pub start: usize,
    pub end: usize,
    pub sample: String,
    /// 1.0 for regex, 0.0–1.0 for LLM-NER. Below the pipeline's review
    /// threshold (default 0.7) the finding is staged as `Unreviewed`
    /// rather than committed eagerly.
    pub confidence: f32,
}
