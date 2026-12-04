//! **LG5 — Public addresses only, and every wait bounded.** « As `net_guard` already holds for the
//! browser, a mail server's name that resolves to a private, loopback or link-local address is
//! refused […]. Name resolution, the connection and each read have a time bound, so a server that
//! stops answering holds no window and no fetch. »
//!
//! The names are answered by the test's resolver (`GateConfig::resolver`), so no name leaves the
//! machine. The bounds given are short (`support::short_timeouts`); each test fails if the gate has
//! not answered within a few times its bound, instead of hanging.
//!
//! **The test allowance.** LG4's tests need a server on loopback, which this line refuses. The gate
//! takes `GateConfig::allow_loopback_for_tests`, a field of the configuration it is built with:
//! - with it off, loopback is refused (the first test);
//! - with it on, loopback passes and nothing else does: private and link-local addresses stay
//!   refused (the second and third tests).
//!
//! **Its limit.** If a gate wrongly connected to the private addresses below, the attempt would go
//! to the machine's network. The addresses are chosen at the far ends of their ranges, on the discard
//! port, to make a real host there unlikely; a correct gate refuses them before connecting.
//!
//! **Guessed:** the « connection » bound covers the TLS handshake (a server that accepts and never
//! answers); the test allows the connection's and a read's bounds together, with margin.
//!
//! Seams used: `GateConfig { resolver, timeouts, allow_loopback_for_tests }`, `Resolver`,
//! `Timeouts`, `Refusal::{NotPublic, TimedOut}`, `Gate::open`, `GateStream` (read, write).

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use sovereign_comms::gate::Refusal;

use crate::support::*;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg5_loopback_is_refused_without_the_test_allowance() {
    let pki = Pki::new();
    let cfg = config(&pki, loopback_resolver(), false);
    let s = Setup::with_config("lg5-loopback", pki, cfg);
    let listener = RawListener::start(false).await;
    let port = listener.addr.port();

    for host in [PINNED_HOST, "127.0.0.1", "::1", "::ffff:127.0.0.1"] {
        let srv = server(host, port);
        let Ok(c) = s.store_a.add_account(srv.clone()) else { continue };
        let r = within(10, host, s.gate.open(fetch(A, &c, &srv))).await;
        assert!(
            matches!(r, Err(Refusal::NotPublic)),
            "{host} (loopback) without the test allowance: expected refused as not public, got {:?}",
            r.as_ref().err()
        );
    }
    settle().await;
    assert_eq!(listener.conns(), 0, "a loopback server was reached without the test allowance");

    // Control: the same with the allowance on reaches the listener.
    let pki = Pki::new();
    let cfg = config(&pki, loopback_resolver(), true);
    let on = Setup::with_config("lg5-loopback-control", pki, cfg);
    let srv = server(PINNED_HOST, port);
    let c = on.account_a(&srv);
    let _ = within(10, "the control", on.gate.open(fetch(A, &c, &srv))).await;
    settle().await;
    assert_eq!(listener.conns(), 1, "the control: with the allowance, loopback is reached");
}

fn private_names() -> Vec<(&'static str, IpAddr)> {
    vec![
        ("private-10.test", "10.255.255.254".parse().unwrap()),
        ("private-172.test", "172.31.255.254".parse().unwrap()),
        ("private-192.test", "192.168.255.254".parse().unwrap()),
        ("link-local.test", "169.254.169.254".parse().unwrap()),
        ("link-local-v6.test", "fe80::fffe".parse().unwrap()),
        ("unique-local-v6.test", "fdff:ffff:ffff::fffe".parse().unwrap()),
        ("mapped-private-v6.test", "::ffff:10.255.255.254".parse().unwrap()),
    ]
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg5_private_and_link_local_addresses_are_refused_even_with_the_test_allowance() {
    let mut map = HashMap::new();
    for (h, ip) in private_names() {
        map.insert(h.to_string(), vec![ip]);
    }
    let pki = Pki::new();
    let cfg = config(&pki, Arc::new(MapResolver(map)), true);
    let s = Setup::with_config("lg5-private", pki, cfg);

    let mut hosts: Vec<String> = private_names().iter().map(|(h, _)| h.to_string()).collect();
    hosts.push("10.255.255.254".into());
    hosts.push("169.254.169.254".into());
    for host in hosts {
        let srv = server(&host, 9);
        let Ok(c) = s.store_a.add_account(srv.clone()) else { continue };
        let r = within(10, &host, s.gate.open(fetch(A, &c, &srv))).await;
        assert!(
            matches!(r, Err(Refusal::NotPublic)),
            "{host}: expected refused as not public, got {:?}",
            r.as_ref().err()
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg5_a_name_with_one_private_address_among_its_addresses_is_refused() {
    let listener = RawListener::start(false).await;
    let mut map = HashMap::new();
    map.insert(
        PINNED_HOST.to_string(),
        vec![LOOPBACK, "10.255.255.254".parse::<IpAddr>().unwrap()],
    );
    let pki = Pki::new();
    let cfg = config(&pki, Arc::new(MapResolver(map)), true);
    let s = Setup::with_config("lg5-mixed", pki, cfg);
    let srv = server(PINNED_HOST, listener.addr.port());
    let c = s.account_a(&srv);

    let r = within(10, "a name with a private address", s.gate.open(fetch(A, &c, &srv))).await;
    assert!(matches!(r, Err(Refusal::NotPublic)), "expected refused as not public, got {:?}", r.as_ref().err());
    settle().await;
    assert_eq!(listener.conns(), 0, "the gate connected to a name that also resolves to a private address");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg5_name_resolution_is_bounded() {
    let pki = Pki::new();
    let cfg = config(&pki, Arc::new(NeverAnswers), true);
    let s = Setup::with_config("lg5-slow-dns", pki, cfg);
    let srv = server(PINNED_HOST, 993);
    let c = s.account_a(&srv);

    let start = Instant::now();
    let r = within(6, "a name server that never answers", s.gate.open(fetch(A, &c, &srv))).await;
    assert!(matches!(r, Err(Refusal::TimedOut)), "expected a time-out, got {:?}", r.as_ref().err());
    assert!(start.elapsed() < short_timeouts().resolve * 4 + Duration::from_secs(1));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg5_a_server_that_never_answers_the_handshake_is_bounded() {
    let s = Setup::new("lg5-silent-handshake");
    let silent = RawListener::start(true).await;
    let srv = server(PINNED_HOST, silent.addr.port());
    let c = s.account_a(&srv);

    let t = short_timeouts();
    let start = Instant::now();
    let r = within(10, "a server that never answers the handshake", s.gate.open(fetch(A, &c, &srv))).await;
    assert!(r.is_err(), "a server that never answered was let through");
    assert!(
        start.elapsed() < (t.connect + t.read) * 2 + Duration::from_secs(2),
        "the wait was not bounded by the gate's own bounds: {:?}",
        start.elapsed()
    );
    assert_eq!(silent.conns(), 1, "the control: the gate did connect");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg5_a_server_that_stops_answering_mid_read_is_bounded() {
    let s = Setup::new("lg5-silent-read");
    let tls = TlsServer::start(s.pki.pinned_int.leaf_chain(PINNED_HOST), Mode::GreetThenSilent).await;
    let srv = server(PINNED_HOST, tls.addr.port());
    let c = s.account_a(&srv);

    let mut stream = within(10, "the connection", s.gate.open(fetch(A, &c, &srv))).await.expect("let through");
    let mut buf = vec![0u8; GREETING.len()];
    within(5, "the greeting", stream.read_exact(&mut buf)).await.expect("the greeting is read");
    stream.write_all(b"a2 NOOP\r\n").await.expect("written");
    stream.flush().await.expect("flushed");

    let start = Instant::now();
    let mut more = [0u8; 256];
    let r = within(8, "a read from a server that stopped answering", stream.read(&mut more)).await;
    assert!(matches!(r, Err(_) | Ok(0)), "a server that stopped answering gave data: {r:?}");
    assert!(
        start.elapsed() < short_timeouts().read * 4 + Duration::from_secs(1),
        "the read was not bounded by the gate's read bound: {:?}",
        start.elapsed()
    );
}
