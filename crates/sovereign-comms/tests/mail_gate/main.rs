//! **The gate's first part, for mail — contract LG** (spec ch. 02, *Network egress*, specified
//! 2026-11-26): LG1 to LG7, held at the gate's own API, against a local TLS server with test roots
//! and listeners the tests own. Nothing leaves loopback.
//!
//! The mail engine's own path through the gate is held in `mail_gate_lg1_engine.rs`, and the source
//! scan of LG1 in `mail_gate_lg1_source.rs`. Run with the mail feature:
//! `cargo test -p sovereign-comms --features email --test mail_gate`.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! these files. A test that looks wrong is reported, not worked around. As committed, this binary
//! does not compile: the gate does not exist yet. That is the only reason it is red.
//!
//! **Three mends decided 2026-11-26**, tested before their code: a server's name read in one form,
//! lowercase and without a final dot, also as the name given to TLS (`lg4_tls_and_pins`); a request
//! refused while its persona's session is not open, whatever its reason, written to no session log
//! and counted by the gate (`lg7_log`); an account's deletion keeping the authorities another
//! account of that persona still uses on that server, a server being its name in the one form
//! whatever its port (`lg6_consents`). Until `Gate::refused_with_session_closed` exists, this binary
//! does not compile. The test server reads the server name each client hello carries (SNI) from the
//! raw record, as sent: the TLS library's own server side gives it only lowercased.
//!
//! # The seams: the smallest API the gate offers (module `sovereign_comms::gate`)
//!
//! The persona is the one the app already knows: `sovereign_core::auth::PersonaKind`.
//!
//! | Seam | Signature | Needed by |
//! |---|---|---|
//! | `Server` | `#[derive(Clone, Debug, PartialEq, Eq)] pub struct Server { pub host: String, pub port: u16 }` | all |
//! | `Purpose` | `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Purpose { FetchMail, SendMail }` | LG2, LG3 |
//! | `Purpose::ALLOWED` | `pub const ALLOWED: &'static [Purpose]` (the closed list) | LG2 |
//! | `ConsentId` | `#[derive(Clone, Debug, PartialEq, Eq)]`, opaque | LG2, LG6 |
//! | `Request` | `pub struct Request { pub persona: Option<PersonaKind>, pub purpose: Option<Purpose>, pub consent: Option<ConsentId>, pub server: Server }` | LG2 |
//! | `Refusal` | `#[derive(Clone, Debug)]` + `Display` (the reason, in words); variants `MissingPersona`, `MissingPurpose`, `MissingConsent`, `ConsentNotGiven` (not this persona's, or not for this server), `PersonaNotOpen`, `Sending`, `SubmissionPort(u16)`, `PlainPort(u16)`, `NotPublic`, `TimedOut`, `Tls(String)` (normal validation failed, or no TLS), `NewAuthority(AuthorityQuestion)`; it may be `#[non_exhaustive]` and hold more (a name that does not resolve, say) | LG2-LG5, LG7 |
//! | `AuthorityQuestion` | `#[derive(Clone, Debug)] pub struct AuthorityQuestion { pub server: String, pub presented: String, pub expected: Vec<String>, .. }` (private fields allowed: what accepting needs) | LG4 |
//! | `Roots` | `pub enum Roots { System, Only(Vec<Vec<u8>>) }` (DER): the anchors of normal validation; `Only` is how a test stands its roots for the system's | LG4 |
//! | `PinnedProvider` | `pub struct PinnedProvider { pub hosts: Vec<String>, pub roots: Vec<Vec<u8>> }` (DER) | LG4 |
//! | `Timeouts` | `pub struct Timeouts { pub resolve: Duration, pub connect: Duration, pub read: Duration }` | LG5 |
//! | `Resolver` | `#[async_trait] pub trait Resolver: Send + Sync { async fn resolve(&self, host: &str) -> std::io::Result<Vec<IpAddr>>; }` | LG4, LG5 |
//! | `GateConfig` | `pub struct GateConfig { pub normal_roots: Roots, pub pinned: Vec<PinnedProvider>, pub resolver: Arc<dyn Resolver>, pub timeouts: Timeouts, pub allow_loopback_for_tests: bool }` (more `pub` fields allowed: the tests fill the rest from `builtin()`) | all |
//! | `GateConfig::builtin` | `pub fn builtin() -> GateConfig`: the shipped configuration (system roots, the providers' pinned sets, the system's resolver, the loopback allowance off) | LG4, LG5 |
//! | `Gate::new` | `pub fn new(config: GateConfig) -> Gate` | all |
//! | `Gate::open_session` | `pub fn open_session(&self, consents: ConsentStore, log: Arc<dyn GateLog>)`: the persona is the store's | LG2, LG7 |
//! | `Gate::close_session` | `pub fn close_session(&self, persona: PersonaKind)`: ends that persona's connections | LG2 |
//! | `Gate::open` | `pub async fn open(&self, request: Request) -> Result<GateStream, Refusal>`: a stream only after both validations | LG1-LG5 |
//! | `Gate::refused_without_persona` | `pub fn refused_without_persona(&self) -> u64`: how many requests with no persona the gate has refused (they are written to no session log) | LG7 |
//! | `Gate::refused_with_session_closed` | `pub fn refused_with_session_closed(&self) -> u64`: how many requests naming a persona whose session was not open the gate has refused, whatever the reason (written to no session log); a count of its own, apart from `refused_without_persona` (decided 2026-11-26) | LG7 |
//! | `GateStream` | `tokio::io::AsyncRead + AsyncWrite + Unpin + Send`; each read bounded by `Timeouts::read` | LG4, LG5 |
//! | `GateLog` | `pub trait GateLog: Send + Sync { fn record(&self, line: GateLogLine); }` (the host writes it to the session log) | LG7 |
//! | `GateLogLine` | `#[derive(Clone, Debug)]` + `Display` (the text written to the log): `pub struct GateLogLine { pub persona: Option<PersonaKind>, pub purpose: Option<Purpose>, pub server: Server, pub outcome: Outcome }` | LG7 |
//! | `Outcome` | `#[derive(Clone, Debug)] pub enum Outcome { LetThrough, Refused(Refusal) }` | LG7 |
//! | `ConsentStore` | `Clone` (a shared handle; the gate and the host hold the same store) | LG2, LG4, LG6 |
//! | `ConsentStore::open` | `pub fn open(base: &Path, persona: PersonaKind, key: [u8; 32]) -> Result<ConsentStore, E>`, `E: Debug` | LG6 |
//! | `ConsentStore::add_account` | `pub fn add_account(&self, server: Server) -> Result<ConsentId, E>`: the account form's consent | LG2, LG6 |
//! | `ConsentStore::accept_authority` | `pub fn accept_authority(&self, question: &AuthorityQuestion) -> Result<(), E>` | LG4, LG6 |
//! | `ConsentStore::records` | `pub fn records(&self) -> Vec<ConsentRecord>` | LG4, LG6 |
//! | `ConsentStore::delete_account` | `pub fn delete_account(&self, id: &ConsentId) -> Result<(), E>`: the account's consent and the authorities kept for its server | LG6 |
//! | `ConsentStore::delete_persona` | `pub fn delete_persona(base: &Path, persona: PersonaKind) -> Result<(), E>` | LG6 |
//! | `ConsentRecord` | `#[derive(Clone, Debug)] pub struct ConsentRecord { pub persona: PersonaKind, pub given_at: chrono::DateTime<chrono::Utc>, pub kind: ConsentKind }` | LG4, LG6 |
//! | `ConsentKind` | `#[derive(Clone, Debug, PartialEq)] pub enum ConsentKind { Account { server: Server }, Authority { host: String, name: String } }` | LG4, LG6 |
//!
//! **The test allowance (LG5 against LG4).** LG4's tests stand a TLS server on loopback, which LG5
//! refuses. The narrowest way: `GateConfig::allow_loopback_for_tests`, a field of the configuration
//! the gate is built with, never a global flag. It lets loopback addresses through and nothing
//! else: private and link-local addresses stay refused with it on, and loopback is refused with it
//! off (both held in `lg5_addresses_and_waits`). `builtin()` has it off (held in
//! `lg4_tls_and_pins`). The tests' servers listen on ephemeral ports, so the gate must not refuse a
//! port only for not being 993 when the allowance is on.
//!
//! **What the tests guessed** (to be confirmed by the contract's author, or reported):
//! - the credential is written by the engine into the stream the gate returns; « the credential
//!   leaves last » is held as: no stream, so nothing written, until both validations pass, and the
//!   server receives nothing before that;
//! - the « connection » bound covers the TLS handshake (a server that accepts and never answers);
//! - the authority named in the question is the presented chain's root, by its name or its
//!   organisation; the tests' authorities carry both;
//! - a request whose persona has no open session is written in no open session's log.
//!
//! The binary is compiled with the mail feature only (as the workspace's run has it, through the
//! shell): without it, mail has no egress to hold.

#![cfg(feature = "email")]

mod support;

mod lg1_lg2_lg3_requests;
mod lg4_tls_and_pins;
mod lg5_addresses_and_waits;
mod lg6_consents;
mod lg7_log;
