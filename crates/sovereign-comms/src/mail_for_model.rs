//! What the assistant's mail tools read of the persona's mail (spec ch. 13, C-COMMS, CM11): the
//! tokenised body, or the walk's text of a message not yet scanned, which the tools mask at read;
//! each message's provenance, so that a sender not verified is said so (CM24); and the contact
//! stubs, by their address.
//!
//! Not behind the mail feature: the tools live in `sovereign-ai`, which reads this surface without
//! the engine. The persona's mail store gives it, behind the feature.

/// A message as the assistant's tools are given it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MailForModel {
    pub body: MailBody,
    pub provenance: MailProvenance,
}

/// The body the tools are given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MailBody {
    /// The tokenised body the ingest stored.
    Tokenised(String),
    /// Not yet scanned: the text the MIME walk shows, which the tools mask at read.
    NotScanned(String),
    /// A message whose walk yields no text: the line Sovereign shows in its place (CM8).
    InPlace(String),
}

/// Who a message is from, as far as anyone can tell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MailProvenance {
    /// Her own mail.
    Hers,
    /// A sender her provider verified.
    Verified,
    /// A sender nobody verified; `provider` is the identifier the account's configuration names,
    /// none where it names none.
    NotVerified { provider: Option<String> },
}

/// A contact stub, by its normalised address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MailContact {
    pub address: String,
}

/// The persona's mail as the assistant's tools read it.
pub trait MailSource: Send + Sync {
    /// The messages whose text holds `query` (ignoring case); every message for an empty query.
    fn search_mail(&self, query: &str) -> Vec<MailForModel>;
    /// The contact stubs, by their address.
    fn mail_contacts(&self) -> Vec<MailContact>;
}
