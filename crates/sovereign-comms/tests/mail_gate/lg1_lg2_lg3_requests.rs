//! **LG1 by behaviour, LG2 and LG3**: what the gate lets reach a server, held by listeners the tests
//! own.
//!
//! - **LG1** « The mail engine opens no socket of its own: it asks the gate for a connection, and
//!   the gate opens it. » Its test: « with the gate refusing everything, a local listener standing in
//!   for the server sees no connection ». Held here on the gate's own API (a gate with no session
//!   open refuses everything); the engine driven through it is `mail_gate_lg1_engine.rs`.
//! - **LG2** « Every request carries a persona, a purpose and a consent. […] A request missing any
//!   of the three is refused, and nothing leaves. No request is made for a persona whose session is
//!   not open: a persona switch ends that persona's connections. » The purpose list « holds fetch
//!   mail only ». A request under one persona never uses another's consent.
//! - **LG3** « The gate refuses any request whose purpose is sending, and any connection to a
//!   submission port (25, 465, 587) whatever its stated purpose. »
//!
//! Every refusal is checked against a listener at the server the request names, and each test ends
//! with a control: the same setup with a complete request reaches the listener, so « nothing came »
//! is not a listener that could not have seen anything.
//!
//! Seams used: `Gate::{new, open_session, close_session, open}`, `Request`, `Purpose` and
//! `Purpose::ALLOWED`, `Refusal::{MissingPersona, MissingPurpose, MissingConsent, ConsentNotGiven,
//! PersonaNotOpen, Sending, SubmissionPort}`, `ConsentStore::{open, add_account}`, `GateConfig`
//! (through `support::config`), `GateStream` (read).
//!
//! What these tests cannot hold: that a request never uses another persona's **credential or
//! cursor**. Both are the engine's (C-COMMS CM20), not the gate's: the gate is given neither. The
//! gate's part, another persona's consent, is held here.

use std::sync::Arc;

use tokio::io::AsyncReadExt;

use sovereign_comms::gate::{ConsentStore, Gate, Purpose, Refusal, Request};

use crate::support::*;

/// Opens `req`, expects a refusal that `reason` accepts, and checks the listener saw nothing.
async fn refused_and_silent(
    gate: &Gate,
    listener: &RawListener,
    req: Request,
    reason: impl Fn(&Refusal) -> bool,
    what: &str,
) {
    let r = within(10, what, gate.open(req)).await;
    match r {
        Ok(_) => panic!("{what}: the gate let it through"),
        Err(refusal) => assert!(reason(&refusal), "{what}: refused, but for another reason: {refusal:?}"),
    }
    settle().await;
    assert_eq!(listener.conns(), 0, "{what}: the listener saw a connection");
}

/// The control: a complete request on the same setup reaches the listener (the raw listener
/// speaks no TLS, so the gate's handshake fails after connecting; the connection is what counts).
async fn control_reaches(gate: &Gate, listener: &RawListener, req: Request) {
    let _ = within(10, "the control request", gate.open(req)).await;
    settle().await;
    assert_eq!(listener.conns(), 1, "the control: a complete request reaches the listener");
}

// ---------------------------------------------------------------------------------------------
// LG1, on the gate's API
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg1_a_gate_refusing_everything_lets_no_connection_reach_the_server() {
    let pki = Pki::new();
    let dir = TestDir::new("lg1-refusing");
    let gate = Gate::new(config(&pki, loopback_resolver(), true));
    let listener = RawListener::start(false).await;
    let srv = server(PINNED_HOST, listener.addr.port());

    // Both personas have an account on that server; no session is open, so the gate refuses
    // everything.
    let store_a = ConsentStore::open(dir.path(), A, KEY_A).expect("A's store");
    let store_b = ConsentStore::open(dir.path(), B, KEY_B).expect("B's store");
    let ca = store_a.add_account(srv.clone()).expect("A's account");
    let cb = store_b.add_account(srv.clone()).expect("B's account");

    for (persona, consent) in [(A, &ca), (B, &cb)] {
        for purpose in [Purpose::FetchMail, Purpose::SendMail] {
            let req = Request {
                persona: Some(persona),
                purpose: Some(purpose),
                consent: Some(consent.clone()),
                server: srv.clone(),
            };
            let r = within(10, "a request to a gate with no session", gate.open(req)).await;
            assert!(r.is_err(), "a gate with no session open let a request through ({persona:?}, {purpose:?})");
        }
    }
    settle().await;
    assert_eq!(listener.conns(), 0, "the listener saw a connection while the gate refused everything");

    // Control: A's session opened, her complete request reaches the listener.
    gate.open_session(store_a.clone(), Arc::new(RecordingLog::default()));
    control_reaches(&gate, &listener, fetch(A, &ca, &srv)).await;
}

// ---------------------------------------------------------------------------------------------
// LG2
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg2_a_request_without_a_persona_is_refused_and_nothing_leaves() {
    let s = Setup::new("lg2-no-persona");
    let listener = RawListener::start(false).await;
    let srv = server(PINNED_HOST, listener.addr.port());
    let c = s.account_a(&srv);

    let mut req = fetch(A, &c, &srv);
    req.persona = None;
    refused_and_silent(&s.gate, &listener, req, |r| matches!(r, Refusal::MissingPersona), "no persona").await;
    control_reaches(&s.gate, &listener, fetch(A, &c, &srv)).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg2_a_request_without_a_purpose_is_refused_and_nothing_leaves() {
    let s = Setup::new("lg2-no-purpose");
    let listener = RawListener::start(false).await;
    let srv = server(PINNED_HOST, listener.addr.port());
    let c = s.account_a(&srv);

    let mut req = fetch(A, &c, &srv);
    req.purpose = None;
    refused_and_silent(&s.gate, &listener, req, |r| matches!(r, Refusal::MissingPurpose), "no purpose").await;
    control_reaches(&s.gate, &listener, fetch(A, &c, &srv)).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg2_a_request_without_a_consent_is_refused_and_nothing_leaves() {
    let s = Setup::new("lg2-no-consent");
    let listener = RawListener::start(false).await;
    let srv = server(PINNED_HOST, listener.addr.port());
    let c = s.account_a(&srv);

    let mut req = fetch(A, &c, &srv);
    req.consent = None;
    refused_and_silent(&s.gate, &listener, req, |r| matches!(r, Refusal::MissingConsent), "no consent").await;
    control_reaches(&s.gate, &listener, fetch(A, &c, &srv)).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg2_a_consent_given_under_another_persona_is_refused() {
    let s = Setup::new("lg2-other-persona-consent");
    let listener = RawListener::start(false).await;
    let srv = server(PINNED_HOST, listener.addr.port());
    let consent_a = s.account_a(&srv);

    // The switch: A's session ends, B's opens.
    s.gate.close_session(A);
    let store_b = ConsentStore::open(s.dir.path(), B, KEY_B).expect("B's store");
    s.gate.open_session(store_b.clone(), Arc::new(RecordingLog::default()));

    // B names A's consent: refused.
    refused_and_silent(
        &s.gate,
        &listener,
        fetch(B, &consent_a, &srv),
        |r| matches!(r, Refusal::ConsentNotGiven),
        "persona B with persona A's consent",
    )
    .await;

    // Control: B's own account on the same server.
    let consent_b = store_b.add_account(srv.clone()).expect("B's account");
    control_reaches(&s.gate, &listener, fetch(B, &consent_b, &srv)).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg2_a_consent_allows_its_own_server_only() {
    let s = Setup::new("lg2-consent-other-server");
    let given = RawListener::start(false).await;
    let elsewhere = RawListener::start(false).await;
    let srv_given = server(PINNED_HOST, given.addr.port());
    let srv_elsewhere = server(PINNED_HOST, elsewhere.addr.port());
    let c = s.account_a(&srv_given);

    refused_and_silent(
        &s.gate,
        &elsewhere,
        fetch(A, &c, &srv_elsewhere),
        |r| matches!(r, Refusal::ConsentNotGiven),
        "a consent used for a server it was not given for",
    )
    .await;
    control_reaches(&s.gate, &given, fetch(A, &c, &srv_given)).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg2_no_request_is_made_for_a_persona_whose_session_is_not_open() {
    let s = Setup::new("lg2-session-not-open");
    let listener = RawListener::start(false).await;
    let srv = server(PINNED_HOST, listener.addr.port());
    let consent_a = s.account_a(&srv);

    // B has an account, but her session is not open (A's is).
    let store_b = ConsentStore::open(s.dir.path(), B, KEY_B).expect("B's store");
    let consent_b = store_b.add_account(srv.clone()).expect("B's account");
    refused_and_silent(
        &s.gate,
        &listener,
        fetch(B, &consent_b, &srv),
        |r| matches!(r, Refusal::PersonaNotOpen),
        "persona B while only A's session is open",
    )
    .await;

    // A's session closed: her own request is refused too.
    s.gate.close_session(A);
    refused_and_silent(
        &s.gate,
        &listener,
        fetch(A, &consent_a, &srv),
        |r| matches!(r, Refusal::PersonaNotOpen),
        "persona A after her session closed",
    )
    .await;

    // Control: A's session open again.
    s.gate.open_session(s.store_a.clone(), s.log_a.clone());
    control_reaches(&s.gate, &listener, fetch(A, &consent_a, &srv)).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg2_a_persona_switch_ends_that_personas_connections() {
    let s = Setup::new("lg2-switch-ends");
    let tls = TlsServer::start(s.pki.pinned_int.leaf_chain(PINNED_HOST), Mode::Answer).await;
    let srv = server(PINNED_HOST, tls.addr.port());
    let c = s.account_a(&srv);

    let mut stream = within(10, "A's connection", s.gate.open(fetch(A, &c, &srv)))
        .await
        .expect("A's request passes both validations");
    let mut buf = vec![0u8; GREETING.len()];
    within(5, "the greeting", stream.read_exact(&mut buf)).await.expect("the greeting is read");
    assert_eq!(buf, GREETING);
    assert_eq!(tls.ended(), 0, "the connection is alive before the switch");

    s.gate.close_session(A);

    // The server sees the connection end, and the stream held by the caller gives nothing more.
    within(5, "the server seeing the connection end", async {
        while tls.ended() == 0 {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
    })
    .await;
    let mut more = [0u8; 64];
    let r = within(5, "a read after the switch", stream.read(&mut more)).await;
    assert!(
        matches!(r, Err(_) | Ok(0)),
        "a read on a connection of a closed session still gave data: {r:?}"
    );
}

#[test]
fn lg2_the_purpose_list_holds_fetch_mail_only() {
    assert_eq!(Purpose::ALLOWED, &[Purpose::FetchMail][..]);
}

// ---------------------------------------------------------------------------------------------
// LG3
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg3_a_sending_purpose_is_refused_and_nothing_leaves() {
    let s = Setup::new("lg3-sending");
    let listener = RawListener::start(false).await;
    let srv = server(PINNED_HOST, listener.addr.port());
    let c = s.account_a(&srv);

    let mut req = fetch(A, &c, &srv);
    req.purpose = Some(Purpose::SendMail);
    refused_and_silent(&s.gate, &listener, req, |r| matches!(r, Refusal::Sending), "a sending purpose").await;
    control_reaches(&s.gate, &listener, fetch(A, &c, &srv)).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg3_a_submission_port_is_refused_whatever_the_purpose() {
    let s = Setup::new("lg3-submission-ports");
    for port in [25u16, 465, 587] {
        // Where the machine lets the test bind the port on loopback, a listener there checks that
        // nothing reaches it; where it does not (a low port on Linux), the refusal's reason is
        // what is held.
        let listener = RawListener::try_on_port(port).await;
        let srv = server(PINNED_HOST, port);

        // The store may already refuse an account on a submission port; that is a refusal too.
        let consent = match s.store_a.add_account(srv.clone()) {
            Ok(c) => c,
            Err(_) => continue,
        };
        for purpose in [Purpose::FetchMail, Purpose::SendMail] {
            let mut req = fetch(A, &consent, &srv);
            req.purpose = Some(purpose);
            let r = within(10, "a request to a submission port", s.gate.open(req)).await;
            match r {
                Ok(_) => panic!("port {port}, {purpose:?}: the gate let it through"),
                Err(Refusal::SubmissionPort(p)) => assert_eq!(p, port),
                Err(Refusal::Sending) if purpose == Purpose::SendMail => {}
                Err(other) => panic!("port {port}, {purpose:?}: refused for another reason: {other:?}"),
            }
        }
        if let Some(l) = listener {
            settle().await;
            assert_eq!(l.conns(), 0, "port {port}: the listener saw a connection");
        }
    }
}
