//! Sending a message from an account (spec ch. 13, C-SEND): through the gate only, to the submission
//! server its provider derives from its reading server, over the gate's stream (SN2, SN3); the message
//! built by Sovereign (SN5, SN7); kept at once and written to the sharing ledger when the server
//! accepted it (SN8); each failure told apart (SN9).
//!
//! The library speaks SMTP on the stream the gate handed out; it opens no connection of its own, and
//! its `tracing` feature is off, so nothing of the conversation, the login's included, is logged.
//! Each step is driven here, so that a recipient the server refuses stops the send before the message's
//! text is given (SN9), and an answer that does not come is told from a refusal.

use std::collections::BTreeSet;
use std::io;
use std::str::FromStr;

use chrono::Utc;
use lettre::transport::smtp::authentication::{Credentials, Mechanism};
use lettre::transport::smtp::client::{AsyncSmtpConnection, AsyncTokioStream};
use lettre::transport::smtp::commands::{Data, Mail, Rcpt};
use lettre::transport::smtp::extension::{ClientId, Extension, MailParameter};
use lettre::Address;
use sovereign_db::schema::{ShareChannel, ShareRecord};

use super::email::EmailChannel;
use crate::gate::{GateStream, Purpose, Request};
use crate::mail::{scan_message_for_send, OutgoingMail, SendFailure, Sent, StoredBody};

impl AsyncTokioStream for GateStream {
    fn peer_addr(&self) -> io::Result<std::net::SocketAddr> {
        // The connection is the gate's; its address is not handed out with the stream.
        Err(io::Error::other("the gate's stream does not give its server's address"))
    }
}

/// The token a personal value stands as in a text (ch. 09): `[pii:<record id>]`.
const TOKEN_OPEN: &str = "[pii:";

/// The record ids of the tokens in a text, in order of first appearance, each once.
fn tokens_in(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(a) = rest.find(TOKEN_OPEN) {
        let after = &rest[a + TOKEN_OPEN.len()..];
        let Some(b) = after.find(']') else { break };
        let id = &after[..b];
        if !id.is_empty() && !out.iter().any(|x: &String| x == id) {
            out.push(id.to_string());
        }
        rest = &after[b + 1..];
    }
    out
}

/// Whether the server answered: a refusal it gave, as opposed to an answer that never came.
fn answered(e: &lettre::transport::smtp::Error) -> bool {
    e.is_permanent() || e.is_transient()
}

impl EmailChannel {
    /// Sends `mail` from this account (C-SEND). See the module's head; each outcome is a
    /// [`SendFailure`] but one, the message the server accepted, stored, with its identity.
    pub async fn send(&self, mail: &OutgoingMail) -> Result<Sent, SendFailure> {
        self.send_with_known(mail, &[]).await
    }

    /// [`EmailChannel::send`], with the records of hers whose values the host found in the message
    /// (SN6, « known »): each is a personal item of the send, recorded in the ledger as the
    /// patterns' items are, so that the ledger holds every item the question named (SN8).
    pub async fn send_with_known(&self, mail: &OutgoingMail, known_records: &[String]) -> Result<Sent, SendFailure> {
        let (gate, persona, consent) = self.gate_parts().ok_or(SendFailure::NotSent)?;
        let store = self.mail_store_ref().ok_or(SendFailure::NotSent)?;
        let config = self.config_ref();

        // Who it goes from, and through which server: her provider's, derived from her reading server;
        // the account's own SMTP fields decide nothing (SN3).
        let server = gate.submission_server(&config.imap_host).ok_or(SendFailure::CannotSendFromThisAccount)?;
        let from = config.username.trim().to_string();
        let from_address = Address::from_str(&from).map_err(|_| SendFailure::CannotSendFromThisAccount)?;
        let domain = from_address.domain().to_ascii_lowercase();

        // What it carries (SN5): her recipients read whole, each once, at most a hundred.
        let recipients = crate::mail::recipients_of(mail)?;
        let mut envelope = Vec::new();
        for a in recipients.all() {
            envelope.push((a.clone(), Address::from_str(a).map_err(|_| SendFailure::Address(a.clone()))?));
        }
        let subject = self.labelled(&mail.subject).await;
        let body = self.labelled(&mail.body).await;
        let threading = match &mail.replying_to {
            Some(id) => store.threading(id).unwrap_or_default(),
            None => Default::default(),
        };
        let now = Utc::now();
        let raw = crate::mail::build_message(from_address.as_ref(), &recipients, &subject, &body, &threading, &domain, now);

        // Through the gate only (SN2).
        let request = Request {
            persona: Some(*persona),
            purpose: Some(Purpose::SendMail),
            consent: Some(consent.clone()),
            server: server.clone(),
        };
        let stream = gate.open(request).await.map_err(SendFailure::Gate)?;

        // The greeting is her address's domain, never the machine's name (SN5).
        let hello = ClientId::Domain(domain.clone());
        let mut conn = AsyncSmtpConnection::connect_with_transport(Box::new(stream), &hello)
            .await
            .map_err(|_| SendFailure::NotSent)?;
        let outcome = self.converse(&mut conn, from_address, &envelope, &raw).await;
        match &outcome {
            Ok(()) => {
                let _ = conn.quit().await;
            }
            Err(_) => conn.abort().await,
        }
        match outcome {
            Ok(()) => {
                let account = crate::mail::AccountId::of(config);
                let identity = store.identity_of(&account, &raw);
                let scanned = scan_message_for_send(identity.as_bytes(), &raw, self.mail_ingest_ref()).await;
                let mut items = items_of(&scanned.0, &scanned.1);
                items.extend(known_records.iter().cloned());
                // Kept at once (SN8); a failure to keep it does not unsay that it left.
                let identity = store.keep_sent(&account, &raw, scanned.2, now).unwrap_or(identity);
                let ledger_written = self.record_shares(&items, &recipients.all().cloned().collect::<Vec<_>>(), now, false).await;
                Ok(Sent { identity, ledger_written })
            }
            Err(SendFailure::MayNotHaveBeenSent) => {
                // It may have left: its entries are written, each saying the send was not confirmed;
                // nothing is stored as sent (SN8, SN9).
                let account = crate::mail::AccountId::of(config);
                let identity = store.identity_of(&account, &raw);
                let scanned = scan_message_for_send(identity.as_bytes(), &raw, self.mail_ingest_ref()).await;
                let mut items = items_of(&scanned.0, &scanned.1);
                items.extend(known_records.iter().cloned());
                self.record_shares(&items, &recipients.all().cloned().collect::<Vec<_>>(), now, true).await;
                Err(SendFailure::MayNotHaveBeenSent)
            }
            Err(e) => Err(e),
        }
    }

    /// The conversation with the submission server, from the login to the server's answer to the
    /// message (SN9).
    async fn converse(
        &self,
        conn: &mut AsyncSmtpConnection,
        from: Address,
        envelope: &[(String, Address)],
        raw: &[u8],
    ) -> Result<(), SendFailure> {
        let config = self.config_ref();
        {
            let credentials = Credentials::new(config.username.clone(), self.password_str().to_string());
            match conn.auth(&[Mechanism::Plain, Mechanism::Login], &credentials).await {
                Ok(_) => {}
                Err(e) if answered(&e) => return Err(SendFailure::LoginRefused),
                Err(_) => return Err(SendFailure::NotSent),
            }
        }
        let mut options = Vec::new();
        if envelope.iter().any(|(a, _)| !a.is_ascii()) || !from.to_string().is_ascii() {
            if !conn.server_info().supports_feature(Extension::SmtpUtfEight) {
                return Err(SendFailure::NotSent);
            }
            options.push(MailParameter::SmtpUtfEight);
        }
        conn.command(Mail::new(Some(from), options)).await.map_err(|_| SendFailure::NotSent)?;
        for (written, address) in envelope {
            match conn.command(Rcpt::new(address.clone(), vec![])).await {
                Ok(_) => {}
                // A recipient refused stops the send before the message's text is given (SN9).
                Err(e) if answered(&e) => return Err(SendFailure::RecipientRefused(written.clone())),
                Err(_) => return Err(SendFailure::NotSent),
            }
        }
        conn.command(Data).await.map_err(|_| SendFailure::NotSent)?;
        match conn.message(raw).await {
            Ok(_) => Ok(()),
            Err(e) if answered(&e) => Err(SendFailure::NotSent),
            // No answer came after the message: it may have been accepted (SN9).
            Err(_) => Err(SendFailure::MayNotHaveBeenSent),
        }
    }

    /// A text with each personal-data token as its kind's label (SN5): the message is not among
    /// any record's sources, so no token resolves in it, and its value does not leave. A token whose
    /// record the store does not hold goes as the label of a value of no known kind.
    async fn labelled(&self, text: &str) -> String {
        let ids = tokens_in(text);
        if ids.is_empty() {
            return text.to_string();
        }
        let mut out = text.to_string();
        for id in ids {
            let label = match self.db_ref().get_pii_record(&id).await {
                Ok(record) => record.kind.label(),
                Err(_) => sovereign_db::schema::PiiKind::Other.label(),
            };
            out = out.replace(&format!("{TOKEN_OPEN}{id}]"), label);
        }
        out
    }

    /// The sharing ledger's entries of a send (SN8): one per personal item and per recipient, a
    /// recipient a contact holds under that contact, another by its address. False when an entry
    /// could not be written.
    async fn record_shares(&self, items: &BTreeSet<String>, recipients: &[String], at: chrono::DateTime<Utc>, not_confirmed: bool) -> bool {
        if items.is_empty() {
            return true;
        }
        let mut written = true;
        let db = self.db_ref();
        for address in recipients {
            let contact = db.find_contact_by_address(address).await.ok().flatten();
            let (to_entity_id, to_address) = match contact {
                Some(c) => (c.entity_id.clone().or_else(|| c.id_string()).unwrap_or_default(), None),
                None => (String::new(), Some(address.clone())),
            };
            for item in items {
                let record = ShareRecord {
                    id: None,
                    pii_record_id: item.clone(),
                    to_entity_id: to_entity_id.clone(),
                    via_message_id: None,
                    via_url: None,
                    shared_at: at,
                    channel: ShareChannel::Email,
                    via_url_nonce: None,
                    to_address: to_address.clone(),
                    to_address_nonce: None,
                    not_confirmed,
                };
                written &= db.create_share_record(record).await.is_ok();
            }
        }
        written
    }
}

/// The personal items of a message as its persona's ingest gave its subject and body: the records
/// its tokens name, each once.
fn items_of(subject: &StoredBody, body: &StoredBody) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for part in [subject, body] {
        if let StoredBody::Tokenised(t) = part {
            out.extend(tokens_in(t));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_read_once_each_in_order() {
        let t = "a [pii:pii_record:x] b [pii:pii_record:y] c [pii:pii_record:x] [pii:";
        assert_eq!(tokens_in(t), vec!["pii_record:x".to_string(), "pii_record:y".to_string()]);
        assert!(tokens_in("no token here").is_empty());
    }
}
