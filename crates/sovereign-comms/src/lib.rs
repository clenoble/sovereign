pub mod channel;
pub mod channels;
pub mod config;
pub mod error;
#[cfg(feature = "email")]
pub mod gate;
#[cfg(feature = "email")]
pub mod mail;
pub mod mail_for_model;
pub mod pii_hook;
#[cfg(feature = "email")]
pub mod survey;
pub mod sync_engine;

/// Sending mail is switched on (ch. 13, C-SEND SN1): a release's decision, apart from reading's
/// switch, recorded on a line of that release's checklist, which the release check compares with
/// this one. Written as a literal on one line, so that the check reads it in the source.
pub const SENDING_ENABLED: bool = true;

pub use channel::{ChannelStatus, CommunicationChannel, OutgoingMessage, SyncResult};
pub use config::{CommsConfig, EmailAccountConfig, SignalAccountConfig, WhatsAppAccountConfig};
pub use error::CommsError;
pub use pii_hook::{ContactIngestHook, MessageIngestHook, ShareIngestHook};
pub use sync_engine::{CommsEvent, CommsSync};
