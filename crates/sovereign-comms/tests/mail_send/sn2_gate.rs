//! **SN2 — A message leaves only through the gate, by implicit TLS on port 465** (ch. 13, C-SEND;
//! ch. 02, LG3 from v0.0.15): « The gate lets a sending purpose through only while sending is
//! switched on, only to port 465, and with the same checks as reading (LG4, LG5): both validations,
//! the persona's session open, her consent for the server. Ports 25 and 587 stay refused for every
//! purpose. The submission servers are pinned as the reading servers are: `smtp.gmail.com` and
//! `smtp.fastmail.com` […]. The library is given the gate's stream; it opens no connection of its
//! own. » SN3: « the account's consent covers it ».
//!
//! Held at the gate's own API, against listeners the tests own; every refusal ends with a control:
//! the same gate lets a complete request reach the same kind of listener, so « nothing came » is not
//! a listener that could not have seen anything.
//!
//! **Port 465 in a test.** The tests' servers listen on ephemeral loopback ports, so the port a
//! sending purpose must name is a field of the gate's configuration (`sending_port`), 465 in the
//! shipped one (held below); « only to port 465 » is held as « only to `sending_port` », and ports
//! 25 and 587 stay refused whatever it is.
//!
//! The engine's half (the library given the gate's stream) is held through the engine in
//! `sn3_provider` and `sn5_what_leaves` (the submission server's name resolves only through the
//! gate's resolver, and its one connection is the one the gate let through); the source scan of
//! the library's own connections is in `mail_send_release_check.rs`.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use tokio::io::AsyncReadExt;

use sovereign_comms::gate::{
    ConsentId, ConsentKind, ConsentStore, Gate, GateConfig, Outcome, PinnedProvider, Purpose, Refusal, Request, Roots, Server,
    SubmissionServer,
};
use sovereign_core::auth::PersonaKind;

use crate::gate_support::{
    settle, short_timeouts, within, Ca, MapResolver, Mode, RawListener, RecordingLog, TestDir, TlsServer, GREETING, KEY_A, KEY_B,
    LOOPBACK,
};
use crate::send_support::SMTP_ONE;
use crate::support::{A, B, HOST_ONE, HOST_TWO};

/// A name no provider's list holds: neither pinned nor a submission server.
const NOT_PINNED: &str = "smtp.other.test";

/// The gate of these tests: `pinned` trusted and pinned for the first provider's reading and
/// submission servers, `other` trusted by normal validation only; every name on loopback; sending
/// on, to `sending_port`; the first provider's reading server deriving its submission server.
fn config(pinned: &Ca, other: &Ca, sending_port: u16, allow_loopback: bool) -> GateConfig {
    let mut names = HashMap::new();
    for h in [HOST_ONE, HOST_TWO, SMTP_ONE, NOT_PINNED] {
        names.insert(h.to_string(), vec![LOOPBACK]);
    }
    GateConfig {
        normal_roots: Roots::Only(vec![pinned.der(), other.der()]),
        pinned: vec![PinnedProvider { hosts: vec![HOST_ONE.to_string(), SMTP_ONE.to_string()], roots: vec![pinned.der()] }],
        resolver: Arc::new(MapResolver(names)),
        timeouts: short_timeouts(),
        allow_loopback_for_tests: allow_loopback,
        sending: true,
        sending_port,
        submission_servers: vec![SubmissionServer { reading: HOST_ONE.to_string(), submission: SMTP_ONE.to_string() }],
        ..GateConfig::builtin()
    }
}

/// A gate with persona A's session open and her account on the first provider (her consent for
/// its reading server, as the form gives it).
#[allow(dead_code)]
struct G {
    pinned: Ca,
    other: Ca,
    dir: TestDir,
    gate: Arc<Gate>,
    consents: ConsentStore,
    log: Arc<RecordingLog>,
    account: ConsentId,
}

impl G {
    fn new(tag: &str, sending_port: u16, allow_loopback: bool) -> G {
        let pinned = Ca::root("C-SEND Pinned Root", "C-SEND Pinned Authority");
        let other = Ca::root("C-SEND Other Root", "C-SEND Other Authority");
        G::with(tag, pinned, other, sending_port, allow_loopback)
    }

    fn with(tag: &str, pinned: Ca, other: Ca, sending_port: u16, allow_loopback: bool) -> G {
        let dir = TestDir::new(&format!("send-gate-{tag}"));
        let gate = Arc::new(Gate::new(config(&pinned, &other, sending_port, allow_loopback)));
        let consents = ConsentStore::open(dir.path(), A, KEY_A).expect("A's consents' store opens");
        let log = Arc::new(RecordingLog::default());
        gate.open_session(consents.clone(), log.clone());
        let account = consents.add_account(Server { host: HOST_ONE.to_string(), port: 993 }).expect("A's account is added");
        G { pinned, other, dir, gate, consents, log, account }
    }
}

fn sending(persona: PersonaKind, consent: Option<&ConsentId>, host: &str, port: u16) -> Request {
    Request {
        persona: Some(persona),
        purpose: Some(Purpose::SendMail),
        consent: consent.cloned(),
        server: Server { host: host.to_string(), port },
    }
}

fn conns(l: &RawListener) -> usize {
    l.seen.conns.load(std::sync::atomic::Ordering::SeqCst)
}

/// Opens `req`, expects a refusal, and checks that `listener` saw nothing.
async fn refused_before_any_connection(gate: &Gate, listener: &RawListener, req: Request, what: &str) -> Refusal {
    let r = within(10, what, gate.open(req)).await;
    let refusal = match r {
        Ok(_) => panic!("{what}: the gate let it through"),
        Err(refusal) => refusal,
    };
    settle().await;
    assert_eq!(conns(listener), 0, "{what}: the listener saw a connection ({refusal:?})");
    refusal
}

/// The control: a complete sending request on the same gate reaches the listener (a raw listener
/// speaks no TLS, so the handshake fails after connecting; the connection is what counts).
async fn control_reaches(gate: &Gate, listener: &RawListener, consent: &ConsentId) {
    let _ = within(10, "the control request", gate.open(sending(A, Some(consent), SMTP_ONE, listener.addr.port()))).await;
    settle().await;
    assert_eq!(conns(listener), 1, "the control: a complete sending request reaches the listener");
}

// ---------------------------------------------------------------------------------------------
// The shipped configuration
// ---------------------------------------------------------------------------------------------

/// SN2: the shipped gate's submission servers are `smtp.gmail.com` and `smtp.fastmail.com`, each
/// pinned to a set of roots, and a sending purpose goes to port 465 only. The roots' values are
/// left to the provider's documentation and chain (SN2): only that a set is pinned is held.
#[test]
fn sn2_the_shipped_gate_pins_gmails_and_fastmails_submission_servers_and_sends_to_port_465() {
    let cfg = GateConfig::builtin();
    assert_eq!(cfg.sending_port, 465, "SN2: the shipped gate sends to another port than 465");
    let names: BTreeSet<String> = cfg.submission_servers.iter().map(|s| s.submission.to_ascii_lowercase()).collect();
    let want: BTreeSet<String> = ["smtp.gmail.com", "smtp.fastmail.com"].iter().map(|s| s.to_string()).collect();
    assert_eq!(names, want, "SN2: the shipped submission servers are not exactly Gmail's and Fastmail's");
    for name in &want {
        let pinned = cfg
            .pinned
            .iter()
            .any(|p| !p.roots.is_empty() && p.hosts.iter().any(|h| h.eq_ignore_ascii_case(name)));
        assert!(pinned, "SN2: {name} is not pinned to a set of roots, as the reading servers are");
    }
}

// ---------------------------------------------------------------------------------------------
// Through, and only through
// ---------------------------------------------------------------------------------------------

/// SN2: a sending purpose to the pinned submission server, at its port, with the account's consent,
/// passes both validations and is handed the gate's stream; the gate writes it in the persona's log.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn2_a_sending_purpose_to_a_pinned_submission_server_goes_through_the_gates_stream() {
    let pinned = Ca::root("C-SEND Pinned Root", "C-SEND Pinned Authority");
    let tls = TlsServer::start(pinned.leaf_chain(SMTP_ONE), Mode::Answer).await;
    let port = tls.addr.port();
    let g = G::with("through", pinned, Ca::root("C-SEND Other Root", "C-SEND Other Authority"), port, true);

    let mut stream = within(10, "a sending request", g.gate.open(sending(A, Some(&g.account), SMTP_ONE, port)))
        .await
        .unwrap_or_else(|r| panic!("SN2: a sending purpose to the pinned submission server was refused: {r:?}"));
    let mut buf = vec![0u8; GREETING.len()];
    within(5, "the server's first bytes", stream.read_exact(&mut buf)).await.expect("the server's first bytes are read through the gate's stream");
    assert_eq!(buf, GREETING, "SN2: what the gate's stream gives is not what the submission server sent");
    assert_eq!(tls.tcp(), 1, "SN2: one request made more than one connection");

    let through: Vec<_> = g
        .log
        .lines()
        .into_iter()
        .filter(|l| l.purpose == Some(Purpose::SendMail) && matches!(l.outcome, Outcome::LetThrough))
        .collect();
    assert_eq!(through.len(), 1, "SN2 and LG7: the sending request let through is not written once in the persona's log");
    assert_eq!(through[0].server, Server { host: SMTP_ONE.to_string(), port });
}

/// SN2: « Ports 25 and 587 stay refused for every purpose », a sending one included, with the
/// account's consent; refused before any connection.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn2_ports_25_and_587_are_refused_for_a_sending_purpose_before_any_connection() {
    let submission = RawListener::start(false).await;
    let g = G::new("25-587", submission.addr.port(), true);
    for port in [25u16, 587] {
        // Where the machine lets the test bind the port on loopback, a listener there checks that
        // nothing reaches it; where it does not (a low port on Linux), the refusal's reason is held.
        let listener = RawListener::try_on_port(port).await;
        let r = within(10, "a sending request to a submission port", g.gate.open(sending(A, Some(&g.account), SMTP_ONE, port))).await;
        match r {
            Ok(_) => panic!("SN2: port {port} let a sending purpose through"),
            Err(Refusal::SubmissionPort(p)) => assert_eq!(p, port),
            Err(other) => panic!("SN2: port {port} refused for another reason than its being a submission port: {other:?}"),
        }
        if let Some(l) = listener {
            settle().await;
            assert_eq!(conns(&l), 0, "SN2: port {port}: the listener saw a connection");
        }
    }
    control_reaches(&g.gate, &submission, &g.account).await;
}

/// SN2: « only to port 465 »: a sending purpose to the submission server at any other port is
/// refused before any connection.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn2_a_sending_purpose_to_another_port_than_the_submission_port_is_refused_before_any_connection() {
    let submission = RawListener::start(false).await;
    let elsewhere = RawListener::start(false).await;
    let g = G::new("other-port", submission.addr.port(), true);
    refused_before_any_connection(
        &g.gate,
        &elsewhere,
        sending(A, Some(&g.account), SMTP_ONE, elsewhere.addr.port()),
        "a sending purpose to another port",
    )
    .await;
    control_reaches(&g.gate, &submission, &g.account).await;
}

/// SN2: « to a pinned submission server »: a sending purpose to a server no list names is refused
/// before any connection, even with a consent given for that very server (as the account form would
/// give for a reading server it does not know, pinned at its first connection: never for sending);
/// and so is a sending purpose to the provider's reading server.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn2_a_sending_purpose_to_a_server_not_pinned_for_submission_is_refused_before_any_connection() {
    let listener = RawListener::start(false).await;
    let port = listener.addr.port();
    let g = G::new("not-pinned", port, true);
    let its_own = g.consents.add_account(Server { host: NOT_PINNED.to_string(), port }).expect("a consent for that server");
    let authorities_before = authorities(&g.consents);

    refused_before_any_connection(&g.gate, &listener, sending(A, Some(&g.account), NOT_PINNED, port), "a server not pinned, the account's consent").await;
    refused_before_any_connection(&g.gate, &listener, sending(A, Some(&its_own), NOT_PINNED, port), "a server not pinned, a consent for it").await;
    refused_before_any_connection(&g.gate, &listener, sending(A, Some(&g.account), HOST_ONE, port), "the provider's reading server").await;
    assert_eq!(authorities(&g.consents), authorities_before, "SN2: a sending request pinned an authority at a first connection");
    control_reaches(&g.gate, &listener, &g.account).await;
}

/// SN2: « her consent for the server »; SN3: « the account's consent covers it ». No consent, a
/// consent for another provider's account, another persona's consent, and a persona whose session
/// is not open: each refused before any connection.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn2_a_sending_purpose_without_her_consent_for_the_server_is_refused_before_any_connection() {
    let listener = RawListener::start(false).await;
    let port = listener.addr.port();
    let g = G::new("consent", port, true);

    let r = refused_before_any_connection(&g.gate, &listener, sending(A, None, SMTP_ONE, port), "no consent").await;
    assert!(matches!(r, Refusal::MissingConsent), "no consent, refused for another reason: {r:?}");

    let other_account = g.consents.add_account(Server { host: HOST_TWO.to_string(), port: 993 }).expect("her account on the second provider");
    refused_before_any_connection(&g.gate, &listener, sending(A, Some(&other_account), SMTP_ONE, port), "the consent of an account on another provider").await;

    // Persona B, her session open, names A's consent.
    let store_b = ConsentStore::open(g.dir.path(), B, KEY_B).expect("B's consents' store opens");
    g.gate.open_session(store_b.clone(), Arc::new(RecordingLog::default()));
    refused_before_any_connection(&g.gate, &listener, sending(B, Some(&g.account), SMTP_ONE, port), "another persona's consent").await;

    // A's session closed: her own complete request is refused.
    g.gate.close_session(A);
    let r = refused_before_any_connection(&g.gate, &listener, sending(A, Some(&g.account), SMTP_ONE, port), "A's session closed").await;
    assert!(matches!(r, Refusal::PersonaNotOpen), "A's session closed, refused for another reason: {r:?}");

    g.gate.open_session(g.consents.clone(), g.log.clone());
    control_reaches(&g.gate, &listener, &g.account).await;
}

/// SN2 and LG4: a submission server presenting a chain outside its pinned set is refused, though
/// normal validation passes, and nothing is pinned at that connection.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn2_a_submission_server_outside_its_pinned_roots_is_refused_and_nothing_is_pinned() {
    let pinned = Ca::root("C-SEND Pinned Root", "C-SEND Pinned Authority");
    let other = Ca::root("C-SEND Other Root", "C-SEND Other Authority");
    let tls = TlsServer::start(other.leaf_chain(SMTP_ONE), Mode::Answer).await;
    let port = tls.addr.port();
    let g = G::with("pin", pinned, other, port, true);
    let before = authorities(&g.consents);

    let r = within(10, "a sending request to a wrongly issued server", g.gate.open(sending(A, Some(&g.account), SMTP_ONE, port))).await;
    match r {
        Ok(_) => panic!("SN2: a submission server outside its pinned roots was let through"),
        Err(Refusal::NewAuthority(_)) | Err(Refusal::Tls(_)) => {}
        Err(other) => panic!("SN2: refused for a reason that is not the pin: {other:?}"),
    }
    settle().await;
    assert!(tls.app_data().is_empty(), "SN2: something of the engine's reached a server that failed the pin");
    assert_eq!(authorities(&g.consents), before, "SN2: an authority was kept for the submission server at its first connection");
}

/// SN2 and LG5: with the loopback allowance off, a submission server whose name resolves to a
/// loopback address is refused before any connection.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn2_a_submission_server_at_an_address_that_is_not_public_is_refused_before_any_connection() {
    let listener = RawListener::start(false).await;
    let port = listener.addr.port();
    let g = G::new("lg5", port, false);
    let r = refused_before_any_connection(&g.gate, &listener, sending(A, Some(&g.account), SMTP_ONE, port), "loopback with the allowance off").await;
    assert!(matches!(r, Refusal::NotPublic), "LG5: refused for another reason: {r:?}");
    // The control: the same request with the allowance on reaches the listener.
    let on = G::new("lg5-control", port, true);
    control_reaches(&on.gate, &listener, &on.account).await;
}

fn authorities(consents: &ConsentStore) -> Vec<String> {
    consents
        .records()
        .into_iter()
        .filter_map(|r| match r.kind {
            ConsentKind::Authority { host, name } => Some(format!("{host} {name}")),
            _ => None,
        })
        .collect()
}
