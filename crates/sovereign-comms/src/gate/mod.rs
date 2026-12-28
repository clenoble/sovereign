//! The network egress gate's first part, for mail (spec ch. 02, *The gate's first part, for mail*,
//! contract LG).
//!
//! The mail engine opens no socket of its own: it asks [`Gate::open`] for a connection, naming a
//! persona, a purpose and a consent, and the gate decides, connects, and validates the server's
//! certificate twice (normal validation, then the provider's pinned roots) before it hands back a
//! stream. Nothing of the engine's reaches the server before both validations pass.

mod consents;
mod stream;
mod tls;

use std::collections::HashMap;
use std::fmt;
use std::net::IpAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sovereign_core::auth::PersonaKind;
use tokio::net::TcpStream;
use tokio::task::AbortHandle;

pub use consents::{ConsentError, ConsentKind, ConsentRecord, ConsentStore};
/// The persona's consents' file, for mail's files that are set aside (CM29).
pub(crate) use consents::file_of as consents_file;
pub use stream::GateStream;

use tls::{Anchors, Verdict};

/// A mail server: its name as the account names it, and its port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Server {
    pub host: String,
    pub port: u16,
}

/// A server's name in the one form the gate reads it: lower case, without a final dot (LG4,
/// decided 2026-11-26). Used for the consent's match, the list of providers, the authorities kept
/// and the name given to TLS.
pub(crate) fn one_form(host: &str) -> String {
    host.strip_suffix('.').unwrap_or(host).to_ascii_lowercase()
}

impl fmt::Display for Server {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.host, self.port)
    }
}

/// What a request is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Listing folders, examining them, fetching headers, bodies and an attachment the person
    /// promotes.
    FetchMail,
    /// Sending mail (ch. 13, C-SEND): let through only while the gate's `sending` is on, to its
    /// sending port, to a pinned submission server her account's reading server derives (SN2).
    SendMail,
}

impl Purpose {
    /// The closed list of purposes the gate lets through (LG2).
    pub const ALLOWED: &'static [Purpose] = &[Purpose::FetchMail];
}

impl fmt::Display for Purpose {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Purpose::FetchMail => "fetch mail",
            Purpose::SendMail => "send mail",
        })
    }
}

/// A consent the person gave: adding an account in the form. Opaque.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsentId(pub(crate) String);

/// A request for a connection.
#[derive(Clone, Debug)]
pub struct Request {
    pub persona: Option<PersonaKind>,
    pub purpose: Option<Purpose>,
    pub consent: Option<ConsentId>,
    pub server: Server,
}

/// What the person is asked when a server presents an authority outside its pinned set (LG4).
#[derive(Clone, Debug)]
pub struct AuthorityQuestion {
    /// The server, by its name.
    pub server: String,
    /// The authority the server's chain presented (its root, by name and organisation).
    pub presented: String,
    /// The authorities expected (the pinned set, or the one pinned at the first connection).
    pub expected: Vec<String>,
    /// What accepting keeps: the presented root itself.
    pub(crate) root_der: Vec<u8>,
}

impl AuthorityQuestion {
    /// LG4's question, as the gate puts it; a host may put it to the person without a TLS server.
    pub fn new(server: String, presented: String, expected: Vec<String>, root_der: Vec<u8>) -> AuthorityQuestion {
        AuthorityQuestion { server, presented, expected, root_der }
    }
}

/// Why the gate refused a request. Each says why in words (`Display`).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Refusal {
    MissingPersona,
    MissingPurpose,
    MissingConsent,
    /// The consent named is not this persona's, or not for this server.
    ConsentNotGiven,
    PersonaNotOpen,
    Sending,
    SubmissionPort(u16),
    PlainPort(u16),
    NotPublic,
    TimedOut,
    /// Normal validation failed, or the server spoke no TLS.
    Tls(String),
    NewAuthority(AuthorityQuestion),
    /// The server's name has no address.
    NameNotFound,
    /// No address of the server accepted a connection.
    Unreachable,
    /// The consent pinning a provider's authority at its first connection could not be kept.
    ConsentNotKept,
    /// A sending purpose named a server that is no known provider's pinned submission server (SN2).
    NotASubmissionServer,
    /// A sending purpose named another port than the sending port (SN2).
    SendingPort(u16),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::MissingPersona => f.write_str("refused: the request names no persona"),
            Refusal::MissingPurpose => f.write_str("refused: the request names no purpose"),
            Refusal::MissingConsent => f.write_str("refused: the request carries no consent"),
            Refusal::ConsentNotGiven => {
                f.write_str("refused: no consent of this persona allows this server")
            }
            Refusal::PersonaNotOpen => f.write_str("refused: this persona's session is not open"),
            Refusal::Sending => f.write_str("refused: sending mail is not allowed, mail is read-only"),
            Refusal::SubmissionPort(p) => write!(f, "refused: port {p} is a mail submission port"),
            Refusal::PlainPort(p) => {
                write!(f, "refused: port {p} is plain IMAP; mail is read over TLS only (port 993)")
            }
            Refusal::NotPublic => f.write_str("refused: the server's address is not a public address"),
            Refusal::TimedOut => f.write_str("refused: the server did not answer in time"),
            Refusal::Tls(why) => write!(f, "refused: the server's certificate did not pass validation ({why})"),
            Refusal::NewAuthority(q) => write!(
                f,
                "blocked: {} presented the authority {}, expected {}; nothing is fetched until you answer",
                q.server,
                q.presented,
                q.expected.join(", ")
            ),
            Refusal::NameNotFound => f.write_str("refused: the server's name has no address"),
            Refusal::Unreachable => f.write_str("refused: the server could not be reached"),
            Refusal::ConsentNotKept => {
                f.write_str("refused: the authority to pin for this server could not be kept")
            }
            Refusal::NotASubmissionServer => {
                f.write_str("refused: mail is sent only to a known provider's submission server")
            }
            Refusal::SendingPort(p) => write!(f, "refused: mail is sent over TLS on port 465 only, not port {p}"),
        }
    }
}

/// Where normal validation finds its trust anchors.
pub enum Roots {
    /// The system's trusted roots.
    System,
    /// These roots only (DER).
    Only(Vec<Vec<u8>>),
}

/// A provider whose authority is pinned: its servers' names, and the set of its roots (DER).
pub struct PinnedProvider {
    pub hosts: Vec<String>,
    pub roots: Vec<Vec<u8>>,
}

/// The gate's time bounds (LG5).
#[derive(Clone, Copy, Debug)]
pub struct Timeouts {
    pub resolve: Duration,
    /// The connection and its TLS handshake.
    pub connect: Duration,
    /// Each read on a stream the gate handed out.
    pub read: Duration,
}

/// Resolves a server's name to its addresses.
#[async_trait::async_trait]
pub trait Resolver: Send + Sync {
    async fn resolve(&self, host: &str) -> std::io::Result<Vec<IpAddr>>;
}

/// The system's resolver.
pub struct SystemResolver;

#[async_trait::async_trait]
impl Resolver for SystemResolver {
    async fn resolve(&self, host: &str) -> std::io::Result<Vec<IpAddr>> {
        Ok(tokio::net::lookup_host((host, 0)).await?.map(|sa| sa.ip()).collect())
    }
}

/// A known provider's submission server, derived from its reading server (C-SEND SN3).
#[derive(Clone, Debug)]
pub struct SubmissionServer {
    /// The provider's reading server, as an account names it.
    pub reading: String,
    /// The server that takes its mail to send.
    pub submission: String,
}

/// How the gate is built.
pub struct GateConfig {
    pub normal_roots: Roots,
    pub pinned: Vec<PinnedProvider>,
    pub resolver: Arc<dyn Resolver>,
    pub timeouts: Timeouts,
    /// Lets loopback addresses through, and nothing else, for tests that stand a server on
    /// loopback. Off in [`GateConfig::builtin`].
    pub allow_loopback_for_tests: bool,
    /// Sending is switched on: a sending purpose may go through (C-SEND SN1). `builtin()` sets it
    /// to the release's switch, [`crate::SENDING_ENABLED`].
    pub sending: bool,
    /// The one port a sending purpose may name: 465, implicit TLS (SN2). Ports 25 and 587 stay
    /// refused whatever it is.
    pub sending_port: u16,
    /// The submission server each known provider's reading server derives (SN3); each is also
    /// pinned, in `pinned`, with its provider's roots (SN2).
    pub submission_servers: Vec<SubmissionServer>,
}

const GOOGLE_TRUST_SERVICES: &str = include_str!("roots/google-trust-services.pem");
const ISRG: &str = include_str!("roots/isrg.pem");

fn pem_roots(pem: &str) -> Vec<Vec<u8>> {
    use rustls::pki_types::pem::PemObject;
    use rustls::pki_types::CertificateDer;
    CertificateDer::pem_slice_iter(pem.as_bytes())
        .map(|c| c.expect("a pinned root built into Sovereign parses").to_vec())
        .collect()
}

impl GateConfig {
    /// The shipped configuration: the system's roots, the providers' pinned sets, the system's
    /// resolver, the loopback allowance off.
    pub fn builtin() -> GateConfig {
        GateConfig {
            normal_roots: Roots::System,
            pinned: vec![
                // Each provider's submission server is pinned to the same roots as its reading
                // server: their chains, read on 2026-12-10, end in the same authorities (Google
                // Trust Services for both of Gmail's, ISRG for both of Fastmail's).
                PinnedProvider {
                    hosts: vec!["imap.gmail.com".into(), "smtp.gmail.com".into()],
                    roots: pem_roots(GOOGLE_TRUST_SERVICES),
                },
                PinnedProvider {
                    hosts: vec!["imap.fastmail.com".into(), "smtp.fastmail.com".into()],
                    roots: pem_roots(ISRG),
                },
            ],
            resolver: Arc::new(SystemResolver),
            timeouts: Timeouts {
                resolve: Duration::from_secs(10),
                connect: Duration::from_secs(20),
                read: Duration::from_secs(60),
            },
            allow_loopback_for_tests: false,
            sending: crate::SENDING_ENABLED,
            sending_port: SENDING_PORT,
            submission_servers: vec![
                SubmissionServer { reading: "imap.gmail.com".into(), submission: "smtp.gmail.com".into() },
                SubmissionServer { reading: "imap.fastmail.com".into(), submission: "smtp.fastmail.com".into() },
            ],
        }
    }
}

/// The port mail is sent to: implicit TLS (C-SEND SN2).
const SENDING_PORT: u16 = 465;

/// Where the gate writes what it let through and what it refused (LG7). The host writes it to
/// the persona's session log.
pub trait GateLog: Send + Sync {
    fn record(&self, line: GateLogLine);
}

/// What happened to a request.
#[derive(Clone, Debug)]
pub enum Outcome {
    LetThrough,
    Refused(Refusal),
}

/// One line of the gate's account: never a request's content or a credential, which the gate is
/// never given.
#[derive(Clone, Debug)]
pub struct GateLogLine {
    pub persona: Option<PersonaKind>,
    pub purpose: Option<Purpose>,
    pub server: Server,
    pub outcome: Outcome,
}

impl fmt::Display for GateLogLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The persona is not named in words: a line is written in its own persona's log only,
        // and a duress session's log must not say what it is.
        let persona = if self.persona.is_some() { "this persona" } else { "no persona" };
        let purpose = self.purpose.map(|p| p.to_string()).unwrap_or_else(|| "no purpose".into());
        write!(f, "mail gate: {persona}, {purpose}, {}: ", self.server)?;
        match &self.outcome {
            Outcome::LetThrough => f.write_str("let through"),
            Outcome::Refused(r) => write!(f, "{r}"),
        }
    }
}

struct Session {
    consents: ConsentStore,
    log: Arc<dyn GateLog>,
    /// Distinguishes this session from an earlier one of the same persona.
    generation: u64,
    connections: Vec<AbortHandle>,
}

/// The gate.
pub struct Gate {
    sending: bool,
    sending_port: u16,
    /// (reading server, submission server), each in the one form.
    submission: Vec<(String, String)>,
    timeouts: Timeouts,
    resolver: Arc<dyn Resolver>,
    allow_loopback: bool,
    normal: Arc<Anchors>,
    pinned: Vec<(Vec<String>, Arc<Anchors>)>,
    sessions: Mutex<HashMap<SessionKey, Session>>,
    generations: Mutex<u64>,
    /// Requests that named no persona: written to no session log, counted here (LG7).
    unattributed_refusals: AtomicU64,
    /// Refused requests whose persona's session was not open, whatever the reason: written to
    /// no session log, counted here (LG7).
    closed_session_refusals: AtomicU64,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct SessionKey(bool);

fn key(p: PersonaKind) -> SessionKey {
    SessionKey(matches!(p, PersonaKind::Duress))
}

const SUBMISSION_PORTS: [u16; 3] = [25, 465, 587];
/// The submission ports no sending purpose may name, whatever the sending port is (C-SEND SN2).
const REFUSED_FOR_SENDING: [u16; 2] = [25, 587];
const PLAIN_IMAP_PORT: u16 = 143;

impl Gate {
    pub fn new(config: GateConfig) -> Gate {
        let normal = match config.normal_roots {
            Roots::System => {
                let found = rustls_native_certs::load_native_certs();
                Anchors::from_der(found.certs.iter().map(|c| c.to_vec()))
            }
            Roots::Only(ders) => Anchors::from_der(ders),
        };
        let pinned = config
            .pinned
            .into_iter()
            .map(|p| (p.hosts, Arc::new(Anchors::from_der(p.roots))))
            .collect();
        let submission = config
            .submission_servers
            .iter()
            .map(|s| (one_form(&s.reading), one_form(&s.submission)))
            .collect();
        Gate {
            sending: config.sending,
            sending_port: config.sending_port,
            submission,
            timeouts: config.timeouts,
            resolver: config.resolver,
            allow_loopback: config.allow_loopback_for_tests,
            normal: Arc::new(normal),
            pinned,
            sessions: Mutex::new(HashMap::new()),
            generations: Mutex::new(0),
            unattributed_refusals: AtomicU64::new(0),
            closed_session_refusals: AtomicU64::new(0),
        }
    }

    /// Opens the session of the persona whose consents' store this is. A session already open for
    /// that persona is ended first.
    pub fn open_session(&self, consents: ConsentStore, log: Arc<dyn GateLog>) {
        let persona = consents.persona();
        self.close_session(persona);
        let generation = {
            let mut g = self.generations.lock().unwrap();
            *g += 1;
            *g
        };
        self.sessions
            .lock()
            .unwrap()
            .insert(key(persona), Session { consents, log, generation, connections: Vec::new() });
    }

    /// Ends a persona's session and every connection it holds (LG2).
    pub fn close_session(&self, persona: PersonaKind) {
        if let Some(s) = self.sessions.lock().unwrap().remove(&key(persona)) {
            for c in s.connections {
                c.abort();
            }
        }
    }

    /// How many refused requests named no persona, and so were written to no session log (LG7).
    pub fn refused_without_persona(&self) -> u64 {
        self.unattributed_refusals.load(Ordering::SeqCst)
    }

    /// How many refused requests named a persona whose session was not open, whatever the first
    /// reason, and so were written to no session log (LG7).
    pub fn refused_with_session_closed(&self) -> u64 {
        self.closed_session_refusals.load(Ordering::SeqCst)
    }

    /// The submission server an account's reading server derives (C-SEND SN3): its name and the
    /// sending port. `None` for a provider the gate does not know.
    pub fn submission_server(&self, reading_host: &str) -> Option<Server> {
        let reading = one_form(reading_host);
        self.submission
            .iter()
            .find(|(r, _)| *r == reading)
            .map(|(_, s)| Server { host: s.clone(), port: self.sending_port })
    }

    /// Asks for a connection. A stream is handed back only after both validations pass.
    pub async fn open(&self, request: Request) -> Result<GateStream, Refusal> {
        let line = |outcome: Outcome| GateLogLine {
            persona: request.persona,
            purpose: request.purpose,
            server: request.server.clone(),
            outcome,
        };
        let result = self.decide_and_connect(&request).await;
        let outcome = match &result {
            Ok(_) => Outcome::LetThrough,
            Err(r) => Outcome::Refused(r.clone()),
        };
        // Written in the request's own persona's log, never in another's.
        let log = request
            .persona
            .and_then(|p| self.sessions.lock().unwrap().get(&key(p)).map(|s| s.log.clone()));
        match log {
            Some(log) => log.record(line(outcome)),
            // No log holds it: counted, by whether a persona was named.
            None if result.is_err() => {
                let count = if request.persona.is_none() {
                    &self.unattributed_refusals
                } else {
                    &self.closed_session_refusals
                };
                count.fetch_add(1, Ordering::SeqCst);
            }
            None => {}
        }
        result
    }

    async fn decide_and_connect(&self, req: &Request) -> Result<GateStream, Refusal> {
        let persona = req.persona.ok_or(Refusal::MissingPersona)?;
        let purpose = req.purpose.ok_or(Refusal::MissingPurpose)?;
        let consent = req.consent.as_ref().ok_or(Refusal::MissingConsent)?;
        let port = req.server.port;
        let host = one_form(&req.server.host);
        let sending = purpose == Purpose::SendMail;
        if sending {
            // Sending (C-SEND SN1, SN2): only while switched on, never to 25 or 587, only to the
            // sending port, only to a submission server some known provider derives and pins.
            if !self.sending {
                return Err(Refusal::Sending);
            }
            if REFUSED_FOR_SENDING.contains(&port) {
                return Err(Refusal::SubmissionPort(port));
            }
            if port != self.sending_port {
                return Err(Refusal::SendingPort(port));
            }
            let derived = self.submission.iter().any(|(_, s)| *s == host);
            let pinned = self.pinned.iter().any(|(hosts, _)| hosts.iter().any(|h| one_form(h) == host));
            if !derived || !pinned {
                return Err(Refusal::NotASubmissionServer);
            }
        } else {
            if !Purpose::ALLOWED.contains(&purpose) {
                return Err(Refusal::Sending);
            }
            if SUBMISSION_PORTS.contains(&port) {
                return Err(Refusal::SubmissionPort(port));
            }
            if port == PLAIN_IMAP_PORT {
                return Err(Refusal::PlainPort(port));
            }
        }
        let (store, generation) = {
            let sessions = self.sessions.lock().unwrap();
            let s = sessions.get(&key(persona)).ok_or(Refusal::PersonaNotOpen)?;
            (s.consents.clone(), s.generation)
        };
        let consented = if sending {
            // The account's consent covers its provider's submission server (SN3): a consent of
            // this persona for an account whose reading server derives this one.
            store
                .account_server(consent)
                .and_then(|reading| self.submission_server(&reading.host))
                .is_some_and(|s| one_form(&s.host) == host)
        } else {
            store.allows(consent, &req.server)
        };
        if !consented {
            return Err(Refusal::ConsentNotGiven);
        }

        let addrs = self.public_addresses(&host).await?;
        let tcp = self.connect(&addrs, port).await?;

        // The second validation's anchors: the provider's pinned set, or what this persona
        // pinned at the account's first connection; and what she accepted since.
        let accepted = store.authority_roots(&host);
        let listed = self.pinned.iter().find(|(hosts, _)| hosts.iter().any(|h| one_form(h) == host));
        let pin = match listed {
            Some((_, anchors)) => Some(anchors.with(accepted)),
            None if accepted.is_empty() => None,
            None => Some(Anchors::from_der(accepted)),
        };
        let first_connection = pin.is_none();

        let (tls, verdict) =
            tls::handshake(tcp, &host, self.normal.clone(), pin, self.timeouts.connect).await;
        let tls = match tls {
            Ok(t) => t,
            Err(e) => {
                return Err(match verdict {
                    Some(Verdict::Normal(why)) => Refusal::Tls(why),
                    Some(Verdict::Pin { presented, expected }) => Refusal::NewAuthority(AuthorityQuestion {
                        server: host.clone(),
                        presented: presented.name,
                        expected,
                        root_der: presented.der,
                    }),
                    _ if e.kind() == std::io::ErrorKind::TimedOut => Refusal::TimedOut,
                    _ => Refusal::Tls(e.to_string()),
                })
            }
        };
        if first_connection {
            if let Some(Verdict::Passed { presented }) = verdict {
                // Pinned at the first connection that passed normal validation, before anything
                // of the engine's is written.
                store
                    .pin_first(&host, &presented.name, presented.der)
                    .map_err(|_| Refusal::ConsentNotKept)?;
            }
        }

        let (stream, relay) = stream::relay(tls, self.timeouts.read);
        let mut sessions = self.sessions.lock().unwrap();
        match sessions.get_mut(&key(persona)) {
            Some(s) if s.generation == generation => {
                s.connections.retain(|c| !c.is_finished());
                s.connections.push(relay);
                Ok(stream)
            }
            _ => {
                relay.abort();
                Err(Refusal::PersonaNotOpen)
            }
        }
    }

    /// The server's addresses, every one of them public (LG5).
    async fn public_addresses(&self, host: &str) -> Result<Vec<IpAddr>, Refusal> {
        let addrs = match host.trim_start_matches('[').trim_end_matches(']').parse::<IpAddr>() {
            Ok(ip) => vec![ip],
            Err(_) => match tokio::time::timeout(self.timeouts.resolve, self.resolver.resolve(host)).await {
                Err(_) => return Err(Refusal::TimedOut),
                Ok(Err(_)) => return Err(Refusal::NameNotFound),
                Ok(Ok(a)) => a,
            },
        };
        if addrs.is_empty() {
            return Err(Refusal::NameNotFound);
        }
        let allowed = |ip: &IpAddr| {
            !sovereign_core::net_guard::is_blocked_ip(ip)
                || (self.allow_loopback && ip.to_canonical().is_loopback())
        };
        if addrs.iter().all(allowed) {
            Ok(addrs)
        } else {
            Err(Refusal::NotPublic)
        }
    }

    async fn connect(&self, addrs: &[IpAddr], port: u16) -> Result<TcpStream, Refusal> {
        let mut timed_out = false;
        for ip in addrs {
            match tokio::time::timeout(self.timeouts.connect, TcpStream::connect((*ip, port))).await {
                Ok(Ok(s)) => return Ok(s),
                Ok(Err(_)) => {}
                Err(_) => timed_out = true,
            }
        }
        Err(if timed_out { Refusal::TimedOut } else { Refusal::Unreachable })
    }
}
