//! Email (IMAP/SMTP) wiring for the native shell — Batch 6.
//!
//! `sovereign-comms` implements the engine (IMAP fetch + SMTP send) but it was
//! never wired into a running app; this is the first place it actually runs.
//! Config (host/port/username) persists to `comms.toml`; the password is held in
//! memory for the session only (plaintext in `comms.toml` would violate the
//! field-encrypted at-rest model — vault-backed storage is a follow-up).

#[cfg(feature = "mail-compose")]
use std::sync::Arc;

#[cfg(feature = "mail-compose")]
use sovereign_comms::channel::{CommunicationChannel, OutgoingMessage};
#[cfg(feature = "mail-compose")]
use sovereign_comms::channels::email::EmailChannel;
use sovereign_comms::config::{CommsConfig, EmailAccountConfig};
#[cfg(feature = "mail-compose")]
use sovereign_comms::error::CommsError;
use sovereign_core::auth::PersonaKind as CorePersona;
#[cfg(feature = "mail-compose")]
use sovereign_db::traits::GraphDB;


/// Email is **disabled for v0.0.9**. The IMAP/SMTP engine below stays compiled
/// (and unit-tested) but is never reached from the running shell — no
/// `EmailChannel::new`, no network, no mail fetched. The plan deferred email to
/// v0.0.10; it briefly went live here and shipped nothing hardened, so it is
/// gated back to dormant. It returns in **v0.0.10** across all surfaces together
/// with the COMMS work the audit deferred on the (now-corrected) belief that
/// email was already dormant: the PII fence (COMMS-003 — the shell builds
/// `EmailChannel` without `.with_pii_hook()`, so synced mail bypasses the
/// vault/dashboard), TLS pinning (COMMS-002), Message-ID dedup (COMMS-004), raw
/// addresses (COMMS-008). One runtime flag rather than a cargo feature keeps the
/// engine + tests building and makes the v0.0.10 re-enable a one-line change.
pub(crate) const EMAIL_ENABLED: bool = true;

/// Path to the primary's comms config file (host/port/username; never the
/// password), as before v0.0.13.
fn comms_config_path() -> std::path::PathBuf {
    sovereign_core::sovereign_dir().join("comms.toml")
}

/// Path to `persona`'s comms config file (C-AREA AR2: « comms.toml: into the
/// area », it holds the mail address): the primary's is [`comms_config_path`],
/// so an existing one is the primary's; the duress persona's is in its
/// identity directory. No persona (before any login), no file (v2.0.87).
fn comms_config_path_of(persona: Option<CorePersona>) -> Option<std::path::PathBuf> {
    match persona {
        Some(CorePersona::Duress) => Some(
            sovereign_core::auth::identity_profile_dir(&sovereign_core::sovereign_dir(), CorePersona::Duress)
                .join("comms.toml"),
        ),
        Some(CorePersona::Primary) => Some(comms_config_path()),
        None => None,
    }
}

/// The persona's mail area: the folder of her `comms.toml` (C-AREA AR2). The mail store and the
/// gate's consents open under it, each naming its own files by persona.
pub(crate) fn mail_area(persona: CorePersona) -> Option<std::path::PathBuf> {
    comms_config_path_of(Some(persona))?.parent().map(std::path::Path::to_path_buf)
}

/// Load `persona`'s saved email account config (host/port/username), if any;
/// none before any login.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn load_email_config(persona: Option<CorePersona>) -> Option<EmailAccountConfig> {
    let text = std::fs::read_to_string(comms_config_path_of(persona)?).ok()?;
    let cfg: CommsConfig = toml::from_str(&text).ok()?;
    cfg.email
}

/// Persist the email account config to `comms.toml` (merging into any existing
/// CommsConfig so Signal/WhatsApp settings aren't clobbered). Never writes the
/// password.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn save_email_config(persona: Option<CorePersona>, email: &EmailAccountConfig) -> Result<(), String> {
    let path = comms_config_path_of(persona).ok_or_else(|| "the workspace is locked: log in to save the mail settings".to_string())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let mut cfg: CommsConfig = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| toml::from_str(&t).ok())
        .unwrap_or_default();
    cfg.enabled = true;
    cfg.email = Some(email.clone());
    let serialized = toml::to_string(&cfg).map_err(|e| e.to_string())?;
    std::fs::write(&path, serialized).map_err(|e| e.to_string())
}

/// Send one email via SMTP (the channel opens its own transport). Returns the
/// provider message id. C-COMMS CM23: compose and send stay compiled off; no build turns the
/// feature on.
#[cfg(feature = "mail-compose")]
pub(crate) async fn send_email(
    db: Arc<dyn GraphDB>,
    cfg: EmailAccountConfig,
    password: String,
    msg: OutgoingMessage,
) -> Result<String, CommsError> {
    let channel = EmailChannel::new(cfg, db, password);
    channel.send_message(&msg).await
}
