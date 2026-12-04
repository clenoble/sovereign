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

pub use channel::{ChannelStatus, CommunicationChannel, OutgoingMessage, SyncResult};
pub use config::{CommsConfig, EmailAccountConfig, SignalAccountConfig, WhatsAppAccountConfig};
pub use error::CommsError;
pub use pii_hook::{ContactIngestHook, MessageIngestHook, ShareIngestHook};
pub use sync_engine::{CommsEvent, CommsSync};
