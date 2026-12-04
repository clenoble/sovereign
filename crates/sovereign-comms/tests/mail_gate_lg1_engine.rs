//! **LG1 by behaviour, through the mail engine** (spec ch. 02, *Network egress*, specified
//! 2026-11-26): « The mail engine opens no socket of its own: it asks the gate for a connection,
//! and the gate opens it. » Its test: « with the gate refusing everything, a local listener standing
//! in for the server sees no connection from a full sync ».
//!
//! Driven through the path that asks for mail today, `EmailChannel` (`connect`, then `sync`), given
//! a gate that refuses everything: a gate with no session open. Listeners the test owns stand for
//! the account's IMAP and SMTP servers on loopback; neither may see a connection.
//!
//! # The seam
//!
//! | Seam | Signature | Needed by |
//! |---|---|---|
//! | `EmailChannel::with_gate` | `pub fn with_gate(self, gate: Arc<sovereign_comms::gate::Gate>, persona: PersonaKind, consent: sovereign_comms::gate::ConsentId) -> Self` | LG1 |
//!
//! and, from the gate (`mail_gate/main.rs` lists them): `Gate::new`, `GateConfig::builtin`,
//! `GateConfig { allow_loopback_for_tests }`, `ConsentStore::{open, add_account}`, `Server`.
//!
//! **Guessed:** that the engine of v0.0.14 is still reached as `EmailChannel` and is given its gate,
//! persona and consent this way. The engine (C-COMMS) is written by its own lot; if its entry point
//! differs, this seam is the one to settle with that lot's author, and this file is reported, not
//! edited. The gate is built with the loopback allowance on, so that a refusal here is the gate's
//! refusing everything and not LG5's.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around. As committed it does not
//! compile (`with_gate` and the gate do not exist yet); that is the only reason it is red.

#![cfg(feature = "email")]

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use sovereign_comms::channels::email::EmailChannel;
use sovereign_comms::gate::{ConsentStore, Gate, GateConfig, Server};
use sovereign_comms::{CommunicationChannel, EmailAccountConfig};
use sovereign_core::auth::PersonaKind;
use sovereign_db::mock::MockGraphDB;
use tokio::net::TcpListener;

async fn counting_listener() -> (u16, Arc<AtomicUsize>) {
    let l = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let port = l.local_addr().unwrap().port();
    let n = Arc::new(AtomicUsize::new(0));
    let n2 = n.clone();
    tokio::spawn(async move {
        while let Ok((sock, _)) = l.accept().await {
            n2.fetch_add(1, Ordering::SeqCst);
            drop(sock);
        }
    });
    (port, n)
}

fn test_dir() -> PathBuf {
    let root = std::env::var_os("SOVEREIGN_DATA_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let p = root.join(format!("mail-gate-lg1-engine-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("test dir");
    p
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg1_a_full_sync_through_a_gate_refusing_everything_reaches_no_server() {
    let (imap_port, imap_conns) = counting_listener().await;
    let (smtp_port, smtp_conns) = counting_listener().await;
    let dir = test_dir();

    let gate = Arc::new(Gate::new(GateConfig { allow_loopback_for_tests: true, ..GateConfig::builtin() }));
    // The person's account and her consent exist; no session is open, so the gate refuses everything.
    let store = ConsentStore::open(&dir, PersonaKind::Primary, [0x5a; 32]).expect("the consents' store");
    let consent = store
        .add_account(Server { host: "127.0.0.1".into(), port: imap_port })
        .expect("the account's consent");

    let config = EmailAccountConfig {
        imap_host: "127.0.0.1".into(),
        imap_port,
        smtp_host: "127.0.0.1".into(),
        smtp_port,
        username: "person@example.test".into(),
        display_name: None,
    };
    let mut channel = EmailChannel::new(config, Arc::new(MockGraphDB::new()), "S3cret-app-password".into())
        .with_gate(gate, PersonaKind::Primary, consent);

    let connected = tokio::time::timeout(Duration::from_secs(20), channel.connect()).await;
    assert!(
        matches!(connected, Ok(Err(_))),
        "connect through a gate refusing everything did not fail: {connected:?}"
    );
    let synced = tokio::time::timeout(Duration::from_secs(20), channel.sync()).await;
    assert!(matches!(synced, Ok(Err(_))), "a full sync through a gate refusing everything did not fail");

    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(imap_conns.load(Ordering::SeqCst), 0, "the IMAP listener saw a connection the gate did not open");
    assert_eq!(smtp_conns.load(Ordering::SeqCst), 0, "the SMTP listener saw a connection");
    let _ = std::fs::remove_dir_all(&dir);
}
