use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sovereign_db::schema::{ChannelAddress, ChannelType, Contact, Message};
use sovereign_db::GraphDB;
use zeroize::Zeroizing;

use crate::channel::{ChannelStatus, CommunicationChannel, OutgoingMessage, SyncResult};
use crate::config::EmailAccountConfig;
use crate::error::CommsError;
use crate::pii_hook::ContactIngestHook;

/// Email channel, read-only (spec ch. 13, C-COMMS): IMAP fetch through the mail gate (ch. 02, LG)
/// into the persona's mail store. It opens no socket of its own, it does not send, and it writes
/// nothing to the server.
pub struct EmailChannel {
    config: EmailAccountConfig,
    db: Arc<dyn GraphDB>,
    password: Zeroizing<String>,
    status: ChannelStatus,
    pii_contact_hook: Option<Arc<dyn ContactIngestHook>>,
    /// The gate every connection is asked of, with the persona whose account this is and her
    /// consent. Without it, nothing connects.
        gate: Option<(Arc<crate::gate::Gate>, sovereign_core::auth::PersonaKind, crate::gate::ConsentId)>,
    /// Where this account's messages and cursors are kept: the persona's mail store.
        mail_store: Option<crate::mail::MailStore>,
    /// The provider's identifier the account's configuration names (CM24): without it, no sender
    /// of this account is verified.
    provider_identifier: Option<crate::mail::ProviderIdentifier>,
    /// The persona's personal-data ingest, given when her key is present (CM10): without it every
    /// new message is stored « not scanned ».
    mail_ingest: Option<Arc<dyn crate::pii_hook::MailIngestHook>>,
    /// Where the gate's refusal of this account's connection is kept, for the host that asks her
    /// (LG4: a new authority is her question).
    refusal: Option<Arc<std::sync::Mutex<Option<crate::gate::Refusal>>>>,
}

impl EmailChannel {
    pub fn new(config: EmailAccountConfig, db: Arc<dyn GraphDB>, password: String) -> Self {
        Self {
            config,
            db,
            password: Zeroizing::new(password),
            status: ChannelStatus::Disconnected,
            pii_contact_hook: None,
                        gate: None,
                        mail_store: None,
            provider_identifier: None,
            mail_ingest: None,
            refusal: None,
        }
    }

    /// Where the gate's refusal of a connection is kept, so that the host can put a new authority
    /// to her (LG4) instead of a sentence.
    /// The gate, the persona and the account's consent, when the account is reached through the gate.
    pub(crate) fn gate_parts(&self) -> Option<&(Arc<crate::gate::Gate>, sovereign_core::auth::PersonaKind, crate::gate::ConsentId)> {
        self.gate.as_ref()
    }

    pub(crate) fn mail_store_ref(&self) -> Option<&crate::mail::MailStore> {
        self.mail_store.as_ref()
    }

    pub(crate) fn config_ref(&self) -> &EmailAccountConfig {
        &self.config
    }

    pub(crate) fn mail_ingest_ref(&self) -> Option<&dyn crate::pii_hook::MailIngestHook> {
        self.mail_ingest.as_deref()
    }

    pub(crate) fn password_str(&self) -> &str {
        self.password.as_str()
    }

    pub(crate) fn db_ref(&self) -> &Arc<dyn GraphDB> {
        &self.db
    }

    pub fn with_refusal_slot(mut self, slot: Arc<std::sync::Mutex<Option<crate::gate::Refusal>>>) -> Self {
        self.refusal = Some(slot);
        self
    }

    /// The gate this account's connections are asked of, the persona whose account it is, and
    /// the consent she gave by adding it.
        pub fn with_gate(
        mut self,
        gate: Arc<crate::gate::Gate>,
        persona: sovereign_core::auth::PersonaKind,
        consent: crate::gate::ConsentId,
    ) -> Self {
        self.gate = Some((gate, persona, consent));
        self
    }

    /// Where this account's messages and cursors are kept; the persona is the store's.
        pub fn with_mail_store(mut self, store: crate::mail::MailStore) -> Self {
        self.mail_store = Some(store);
        self
    }

    /// The provider's identifier the account's configuration names, as its receiving servers write
    /// it at the head of the `Authentication-Results` header they add. Without it the provider is
    /// not known, and every sender of this account is « not verified » (CM24).
    pub fn with_provider_identifier(mut self, identifier: &str) -> Self {
        self.provider_identifier = Some(crate::mail::ProviderIdentifier::Name(identifier.to_string()));
        self
    }

    /// The account's provider identifier, a name matched whole or a domain (CM24, v2.0.208).
    pub fn with_provider(mut self, provider: crate::mail::ProviderIdentifier) -> Self {
        self.provider_identifier = Some(provider);
        self
    }

    /// The persona's personal-data ingest of each new message (CM10), given when her key is
    /// present. Without it every new message is stored « not scanned », and retried at the next
    /// fetch that has it.
    pub fn with_mail_ingest(mut self, hook: Arc<dyn crate::pii_hook::MailIngestHook>) -> Self {
        self.mail_ingest = Some(hook);
        self
    }

    /// Attach a PII contact-ingest hook, invoked once per freshly-created contact.
    pub fn with_pii_contact_hook(mut self, hook: Arc<dyn ContactIngestHook>) -> Self {
        self.pii_contact_hook = Some(hook);
        self
    }

    async fn run_pii_contact_hook(&self, contact: &Contact) {
        if let Some(hook) = &self.pii_contact_hook {
            hook.after_contact_created(contact).await;
        }
    }

    /// An IMAP session, asked of the gate (TLS from the first byte, both validations passed),
    /// greeted and logged in.
        async fn imap_session(&self) -> Result<async_imap::Session<super::imap_bound::MailStream>, CommsError> {
        let (gate, persona, consent) = self
            .gate
            .as_ref()
            .ok_or_else(|| CommsError::NotConnected("no mail gate: mail is not reached without it".into()))?;
        let request = crate::gate::Request {
            persona: Some(*persona),
            purpose: Some(crate::gate::Purpose::FetchMail),
            consent: Some(consent.clone()),
            server: crate::gate::Server { host: self.config.imap_host.clone(), port: self.config.imap_port },
        };
        let stream = match gate.open(request).await {
            Ok(s) => s,
            Err(r) => {
                let said = r.to_string();
                if let Some(slot) = &self.refusal {
                    if let Ok(mut g) = slot.lock() {
                        *g = Some(r);
                    }
                }
                return Err(CommsError::NotConnected(said));
            }
        };
        // CM8b: what the server sends is read within bounds before the library reads it.
        let mut client = async_imap::Client::new(super::imap_bound::Bounded::new(stream));
        client
            .read_response()
            .await
            .map_err(|e| CommsError::NotConnected(e.to_string()))?
            .ok_or_else(|| CommsError::NotConnected("the server closed before its greeting".into()))?;
        client
            .login(&self.config.username, self.password.as_str())
            .await
            .map_err(|(e, _)| CommsError::AuthFailed(e.to_string()))
    }
}

#[async_trait]
impl CommunicationChannel for EmailChannel {
    async fn connect(&mut self) -> Result<(), CommsError> {
        self.status = ChannelStatus::Connecting;
        if self.config.imap_host.is_empty() || self.config.username.is_empty() {
            self.status = ChannelStatus::Error("Missing IMAP configuration".into());
            return Err(CommsError::ConfigError("IMAP host and username required".into()));
        }

        // The account's connection test: greeting, login, logout.
                {
            match self.imap_session().await {
                Ok(mut session) => {
                    let _ = session.logout().await;
                    self.status = ChannelStatus::Connected;
                }
                Err(e) => {
                    self.status = ChannelStatus::Error(e.to_string());
                    return Err(e);
                }
            }
        }

        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), CommsError> {
        self.status = ChannelStatus::Disconnected;
        Ok(())
    }

    fn status(&self) -> ChannelStatus {
        self.status.clone()
    }

    fn channel_type(&self) -> ChannelType {
        ChannelType::Email
    }

    /// Mail is fetched by [`CommunicationChannel::sync`] into the persona's mail store; this path
    /// fetches nothing.
    async fn fetch_messages(&self, _since: Option<DateTime<Utc>>) -> Result<Vec<Message>, CommsError> {
        Err(CommsError::FetchFailed("mail is fetched by a sync, into the persona's mail store".into()))
    }

    async fn send_message(&self, msg: &OutgoingMessage) -> Result<String, CommsError> {
        // Mail is read-only (spec ch. 13, C-COMMS; ch. 02, LG3): nothing is sent, and the gate
        // refuses a sending purpose and the submission ports as well.
        let _ = msg;
        Err(CommsError::SendFailed("sending is not available: mail is read-only".into()))
    }

    /// One sync of the account, every folder but spam and trash (CM1, CM5, CM6, CM7).
    async fn sync(&mut self) -> Result<SyncResult, CommsError> {
                {
            let store = self
                .mail_store
                .clone()
                .ok_or_else(|| CommsError::FetchFailed("no mail store: the persona's store is not open".into()))?;
            let mut session = self.imap_session().await?;
            let result = super::email_sync::sync_account(
                &mut session,
                &store,
                &self.config,
                self.provider_identifier.as_ref(),
                self.mail_ingest.as_deref(),
            )
            .await;
            let _ = session.logout().await;
            // A message kept at the send whose provider's copy came takes its place with what she
            // added to it (C-SEND SN8): her filing goes to the copy.
            let replaced = store.take_replaced();
            if !replaced.is_empty() {
                let additions = crate::mail::MailAdditions::new(self.db.clone());
                if let Ok(read) = additions.read().await {
                    for (old, new) in replaced {
                        if let Some(thread) = read.message_filing(&old) {
                            if additions.file_message(&new, &thread).await.is_ok() {
                                let _ = additions.unfile_message(&old).await;
                            }
                        }
                    }
                }
            }
            let new_messages = result?;
            Ok(SyncResult { new_messages, updated_conversations: 0, new_contacts: 0 })
        }

    }

    async fn resolve_contact(&self, address: &str) -> Result<Contact, CommsError> {
        if let Some(contact) = self.db.find_contact_by_address(address).await? {
            return Ok(contact);
        }

        let mut contact = Contact::new(address.to_string(), false);
        contact.addresses.push(ChannelAddress {
            channel: ChannelType::Email,
            address: address.to_string(),
            display_name: None,
            is_primary: true,
        });
        let created = self.db.create_contact(contact).await.map_err(CommsError::from)?;
        self.run_pii_contact_hook(&created).await;
        Ok(created)
    }
}

// The sender's address and name, read from a header: for the contacts (C-COMMS CM14), not yet
// called by the engine.
#[allow(dead_code)]
/// Extract the email address from a "Display Name <email>" string.
///
/// Returns `None` when the header is malformed and yields no usable address.
/// A crafted `From:` header where `>` precedes `<` (e.g. `>attacker<evil`)
/// previously caused a slice-out-of-order panic that crashed the whole sync
/// (COMMS-001); we now guard `start < end` and reject such headers.
fn extract_email_address(header: &str) -> Option<String> {
    if let (Some(start), Some(end)) = (header.find('<'), header.find('>')) {
        // Only trust angle-bracketed form when the brackets are ordered.
        if start < end {
            let addr = header[start + 1..end].trim();
            if !addr.is_empty() {
                return Some(addr.to_string());
            }
        }
        // Malformed bracketing (e.g. ">x<y") — no usable address.
        return None;
    }
    // No angle brackets: treat the whole trimmed header as the address.
    let trimmed = header.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Extract the display name from a "Display Name <email>" string.
#[allow(dead_code)]
fn extract_display_name(header: &str) -> Option<String> {
    if let Some(start) = header.find('<') {
        let name = header[..start].trim().trim_matches('"').to_string();
        if !name.is_empty() {
            return Some(name);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_email_simple() {
        assert_eq!(
            extract_email_address("alice@example.com"),
            Some("alice@example.com".to_string())
        );
    }

    #[test]
    fn extract_email_with_name() {
        assert_eq!(
            extract_email_address("Alice Smith <alice@example.com>"),
            Some("alice@example.com".to_string())
        );
    }

    #[test]
    fn extract_email_quoted_name() {
        assert_eq!(
            extract_email_address("\"Alice Smith\" <alice@example.com>"),
            Some("alice@example.com".to_string())
        );
    }

    #[test]
    fn extract_email_malformed_brackets_no_panic() {
        // COMMS-001: '>' before '<' must not panic; it yields None.
        assert_eq!(extract_email_address(">attacker<evil"), None);
    }

    #[test]
    fn extract_email_empty_header() {
        assert_eq!(extract_email_address("   "), None);
        assert_eq!(extract_email_address("Name <>"), None);
    }

    #[test]
    fn extract_display_name_present() {
        assert_eq!(
            extract_display_name("Alice Smith <alice@example.com>"),
            Some("Alice Smith".into())
        );
    }

    #[test]
    fn extract_display_name_quoted() {
        assert_eq!(
            extract_display_name("\"Alice Smith\" <alice@example.com>"),
            Some("Alice Smith".into())
        );
    }

    #[test]
    fn extract_display_name_absent() {
        assert_eq!(extract_display_name("alice@example.com"), None);
    }

    #[test]
    fn extract_display_name_empty_before_bracket() {
        assert_eq!(extract_display_name("<alice@example.com>"), None);
    }

    #[test]
    fn channel_type_is_email() {
        // Just verify the struct can be constructed (no real connection)
        // We can't easily test connect/send without a real IMAP/SMTP server
    }
}
