//! **Sending mail — contract C-SEND, the engine's part** (spec ch. 13, *Email, sending — contract
//! (C-SEND)*, specified 2026-12-10; first read at v2.0.277, `df41dbdd`; brought to v2.0.278,
//! `aa229222`, which settles the first round's readings): SN1, SN2,
//! SN3, SN5, SN7, SN8, SN9 and SN11, as far as the engine (`sovereign-comms`) holds them. The compose
//! window, its dialogs, the Chat's copy and the personas' walk are the shell's round (SN3's sentence,
//! SN4, SN6, SN9's sentences, SN10's copy, SN11's walk). SN10's tools are held in `sovereign-ai`
//! (`tests/c_send_sn10_assistant.rs`); SN1's release check and SN2's source scan of the library in
//! `tests/mail_send_release_check.rs`, which compiles today.
//!
//! The engine runs against the mail engine's world (`mail_engine/support.rs` and its recording IMAP
//! server, unchanged) and a scripted submission server of the tests' own (`smtp_server.rs`: SMTP over
//! implicit TLS, recording the greeting, the login, the envelope and the message's bytes; able to
//! refuse a login, a recipient or a message, or to cut before its last answer), behind the mail gate
//! (ch. 02, LG) with the loopback allowance for tests. Nothing leaves loopback. Run with the mail
//! feature: `cargo test -p sovereign-comms --features email --test mail_send`.
//!
//! - `sn1_switch`: the shipped gate's sending is the sending switch; with it off, nothing sends, the
//!   gate refuses (in the persona's log), nothing is stored, and reading still works.
//! - `sn2_gate`: the shipped submission servers (Gmail's, Fastmail's, pinned, port 465); a sending
//!   purpose through the gate's stream; 25 and 587, another port, a server not pinned (even with a
//!   consent for it), the reading server, no consent, another account's or persona's consent, a
//!   closed session, a chain outside the pin, an address that is not public: each refused before any
//!   connection, each with its control.
//! - `sn3_provider`: the shipped derivation from the reading server; an account's own SMTP fields
//!   decide nothing; an account on another provider does not send and still reads.
//! - `sn5_what_leaves`: an address refused and named, 101 recipients refused and 100 sent, the
//!   subject's line ends, the body's line ends, the headers and no other (the three plain-text MIME
//!   fields among them), a name written with an address not sent, an address given twice sent and
//!   counted once, a personal-data token sent as its kind's label, the greeting the account's domain
//!   and the `Message-ID` made on it, no machine name.
//! - `sn7_reply`: what « Reply » fills (the address shown, never `Reply-To`; « Re: » unless it starts
//!   with « re: » in any case; an empty body); a reply to her own message to its recipients;
//!   `In-Reply-To` and `References` as received; 101 ids cut to 100, the oldest first; more than the
//!   bound; a message with no id.
//! - `sn8_kept`: stored at once, sealed, hers, in its conversation, counted; a reply in the
//!   conversation it answers; the provider's copy taking the kept one's place under its own identity,
//!   with her filing, the same identity on another device; a provider keeping no copy; a stranger's
//!   message with her id kept apart; the ledger, one confirmed entry per item and per recipient.
//! - `sn9_failures`: a login refused, a recipient refused (named, the message reaching no one), a
//!   message refused, a connection cut before the last answer: four outcomes, nothing stored as sent;
//!   no ledger entry and nothing given to the ingest on the three known failures, entries marked not
//!   confirmed on the unknown one.
//! - `sn11_persona`: a send writes in its persona's area only, writes no consent, and the other
//!   persona's stores show nothing of it.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! these files. A test that looks wrong is reported, not worked around. As committed this binary
//! does not compile: the seams below do not exist yet. That is the only reason it is red.
//!
//! # The seams: the smallest API the tests need
//!
//! **In `sovereign_comms` (crate root, not behind the mail feature):**
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `SENDING_ENABLED` | `pub const SENDING_ENABLED: bool`, written as a literal (`= false;` or `= true;`) on one line, so that the release check reads it in the source | SN1: the release's sending switch, apart from reading's (`EMAIL_ENABLED`, the shell's) |
//!
//! **In `sovereign_comms::gate`** (none of LG's seams change; `GateConfig` gains fields, which the
//! tests fill and take the rest from `builtin()`):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `GateConfig::sending` | `pub sending: bool`: a sending purpose is let through only while it is on; `builtin()` sets it to `SENDING_ENABLED` | SN1, SN2 |
//! | `GateConfig::sending_port` | `pub sending_port: u16`: the one port a sending purpose may name; 465 in `builtin()`. The tests set it to their server's ephemeral port; ports 25 and 587 stay refused whatever it is | SN2 |
//! | `GateConfig::submission_servers` | `pub submission_servers: Vec<SubmissionServer>`: the submission server each known provider's reading server derives; `builtin()` holds `imap.gmail.com` → `smtp.gmail.com` and `imap.fastmail.com` → `smtp.fastmail.com`, and each submission server is also in `pinned` with its provider's roots | SN2, SN3 |
//! | `SubmissionServer` | `#[derive(Clone, Debug)] pub struct SubmissionServer { pub reading: String, pub submission: String }`, these fields exactly (the tests build it) | SN2, SN3 |
//! | `Gate::submission_server` | `pub fn submission_server(&self, reading_host: &str) -> Option<Server>`: the submission server (its name, and `sending_port`) derived from an account's reading server, the name read in LG4's one form; `None` for a provider it does not know | SN3 |
//! | `Gate::open` with `Purpose::SendMail` | as it is: let through only while `sending` is on, to `sending_port`, to a submission server of the list that `pinned` pins (never pinned at a first connection), with a consent of this persona given for an account on the reading server that derives it, and every check of LG4 and LG5; written in the persona's log as any request (LG7) | SN1, SN2, SN3 |
//!
//! **In `sovereign_comms::mail`** (the mail feature; none of the engine's seams change):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `OutgoingMail` | `#[derive(Clone, Debug)] pub struct OutgoingMail { pub to: String, pub cc: String, pub subject: String, pub body: String, pub replying_to: Option<MessageIdentity> }`, these fields exactly (the tests build it): « To » and « Cc » as she wrote them (a list of addresses, read by CM14's parser), the subject and the body as plain text, and the stored message a reply answers | SN5, SN7 |
//! | `EmailChannel::send` | `pub async fn send(&self, mail: &OutgoingMail) -> Result<Sent, SendFailure>`: the account's message, built and sent through the gate (purpose `SendMail`, the account's persona and consent, the submission server `Gate::submission_server` derives from the account's IMAP server, never its `smtp_host` or `smtp_port`), logged in with the account's login and password. A personal-data token in the body is sent as its record's kind's label, the record read in the account's graph store (`EmailChannel::new`'s `db`). Once the server accepts it, the message is stored in the account's mail store, with the persona's ingest (`with_mail_ingest`), and its ledger entries are written to the account's graph store; when the server's last answer does not come, the entries are written, marked not confirmed, and nothing is stored as sent; on a send known to have failed, neither the ingest is given the message nor an entry written | SN2, SN3, SN5, SN7, SN8, SN9, SN11 |
//! | `Sent` | `#[derive(Clone, Debug)] pub struct Sent { pub identity: MessageIdentity }` (more `pub` fields allowed): the identity of the message stored | SN8 |
//! | `SendFailure` | `#[derive(Clone, Debug)]` (may be `#[non_exhaustive]`), with these variants: `Gate(Refusal)` the gate refused; `CannotSendFromThisAccount` its provider derives no submission server; `Address(String)` an address of « To » or « Cc » the parser does not read whole, as she wrote it; `TooManyRecipients` more than 100 in all; `LoginRefused`; `RecipientRefused(String)` the address the server refused; `NotSent` any other refusal; `MayNotHaveBeenSent` the server's last answer did not come. Its words are the shell's | SN3, SN5, SN9 |
//! | `MailStore::reply` | `pub fn reply(&self, identity: &MessageIdentity) -> Option<OutgoingMail>`: what « Reply » fills for a message the store holds: « To » the address it is shown from (for her own message, its `To`, her own address left out whatever its case), « Cc » empty (also for her own message that had a `Cc`), the subject with « Re: » in front unless it starts with « re: » in any case, the body empty, `replying_to` that message; `None` for a message it does not hold | SN7 |
//!
//! **In `sovereign_db::schema`:**
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `ShareRecord::to_address` | `#[serde(default)] pub to_address: Option<String>`: the recipient's address, normalised as CM14 does, for an entry whose recipient no contact holds (`to_entity_id` then says nothing the tests read). Still fits SN8 at v2.0.278 | SN8 |
//! | `ShareRecord::not_confirmed` | `#[serde(default)] pub not_confirmed: bool`: the entry's send was not confirmed (its outcome unknown, SN9); false for a send the server accepted, and for every entry written before this field | SN8 |
//!
//! and, as they are: `EmailChannel::{new, with_gate, with_mail_store, with_provider_identifier,
//! with_mail_ingest}`, `CommunicationChannel::sync`, `MailStore::{open, messages, original, body,
//! conversations, contacts, inbox}`, `MailAdditions`, `StoredMessage`, `Sender`, `StoredBody`,
//! `pii_hook::MailIngestHook`, the gate's `Gate`, `GateConfig`, `ConsentStore`, `Request`, `Refusal`,
//! `Server`, `GateLog`, and the graph store's `create_contact` and `list_all_share_records` (on the
//! in-memory store, `MockGraphDB`).
//!
//! **What the tests guessed** (to be confirmed by the contract's author, or reported):
//! - the account's address is its login (`EmailAccountConfig::username`): the `From` and the domain
//!   of the greeting and the `Message-ID`;
//! - the original kept of a message sent is the message as the server received it;
//! - « a contact » the ledger ties a recipient to is a contact of the graph store found by its
//!   address, recorded under its entity; and one personal item written twice is one entry per
//!   recipient;
//! - the personal items are those the persona's ingest finds in the subject or the body when the
//!   send has left; « no record » is held as the ingest, which records what it finds, never given the
//!   message of a send known to have failed;
//! - « with what she added to it » is held through her filing of the message (CM17's, one of CM15's
//!   additions);
//! - each test's readings, in its file's head.
//!
//! **Settled by v2.0.278** (the first round's readings): the three MIME fields are among the headers;
//! the greeting is the account's domain and the `Message-ID` is made on it; a recipient refused stops
//! the send before the message's text, reaching no one; the provider's copy takes the kept one's
//! place under its own identity; the ledger on a failed and an unknown send; sending writes no
//! consent.

#![cfg(feature = "email")]

#[path = "../mail_gate/support.rs"]
mod gate_support;
#[path = "../mail_engine/imap_server.rs"]
mod imap_server;
#[path = "../mail_engine/support.rs"]
mod support;

mod send_support;
mod smtp_server;

mod sn11_persona;
mod sn1_switch;
mod sn2_gate;
mod sn3_provider;
mod sn5_what_leaves;
mod sn7_reply;
mod sn8_kept;
mod sn9_failures;
