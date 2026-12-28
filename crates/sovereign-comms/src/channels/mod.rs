pub mod helpers;

#[cfg(feature = "email")]
pub mod email;
#[cfg(feature = "email")]
mod email_send;
#[cfg(feature = "email")]
mod email_sync;
#[cfg(feature = "email")]
pub(crate) mod imap_bound;

#[cfg(feature = "signal")]
pub mod signal;

#[cfg(feature = "whatsapp")]
pub mod whatsapp;
