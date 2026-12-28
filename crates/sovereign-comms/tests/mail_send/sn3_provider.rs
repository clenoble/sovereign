//! **SN3, the engine's half** — « Sending is offered for the providers the gate knows. An account on
//! Gmail or Fastmail sends through its provider's submission server, derived from its reading
//! server: the form asks for nothing more, and the account's consent covers it. An account on
//! another provider reads as before and does not send. » (The compose window's sentence and its
//! missing « Send » are the shell's round.)
//!
//! - The shipped gate derives `smtp.gmail.com:465` from `imap.gmail.com` and `smtp.fastmail.com:465`
//!   from `imap.fastmail.com`, the reading server's name read in LG4's one form; no other provider
//!   derives one.
//! - Through the engine: an account whose own SMTP fields (`EmailAccountConfig::smtp_host`,
//!   `smtp_port`, kept from before v0.0.14) point elsewhere sends through its provider's submission
//!   server all the same, and nothing reaches where its fields point: no field decides it; the
//!   account's consent covers it, so sending writes no consent of its own (v2.0.278).
//! - An account on a provider the gate derives no submission server for is refused by the engine,
//!   nothing reaches any server, and it still reads.

use std::sync::atomic::Ordering;

use sovereign_comms::gate::{Gate, GateConfig, Server};
use sovereign_comms::mail::SendFailure;

use crate::gate_support::settle;
use crate::send_support::*;
use crate::support::*;

/// SN3: the shipped gate derives each known provider's submission server from its reading server.
#[test]
fn sn3_the_shipped_gate_derives_gmails_and_fastmails_submission_servers_from_their_reading_servers() {
    let gate = Gate::new(GateConfig::builtin());
    let gmail = Some(Server { host: "smtp.gmail.com".to_string(), port: 465 });
    let fastmail = Some(Server { host: "smtp.fastmail.com".to_string(), port: 465 });
    assert_eq!(gate.submission_server("imap.gmail.com"), gmail, "SN3: Gmail's reading server");
    assert_eq!(gate.submission_server("IMAP.Gmail.com."), gmail, "SN3 and LG4: Gmail's reading server, written in another form");
    assert_eq!(gate.submission_server("imap.fastmail.com"), fastmail, "SN3: Fastmail's reading server");
    assert_eq!(gate.submission_server("imap.example.org"), None, "SN3: a provider the gate does not know derives a submission server");
}

/// SN3: the account's own SMTP fields decide nothing; its provider's submission server, derived from
/// its reading server, takes the message.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn3_an_account_on_a_known_provider_sends_through_the_server_derived_from_its_reading_server() {
    let scene = Scene::new("sn3-derived").await;
    let consents_before = format!("{:?}", scene.persona.consents.records());
    scene.sent(&outgoing(CAROL, "", "sn3 derived", "The body of sn3 derived.")).await;
    settle().await;
    let got = scene.world.smtp.the_accepted();
    assert!(contains(&got.data, "sn3 derived"), "SN3: the submission server did not receive the message written");
    assert_eq!(scene.world.smtp.connections(), 1, "SN2: one send made more than one connection to the submission server");
    assert_eq!(scene.world.decoy.seen.conns.load(Ordering::SeqCst), 0, "SN3: the account's own SMTP fields were used");
    assert_eq!(got.login.as_deref(), Some(USER_ONE), "SN3: the submission server was logged in to with another login than the account's");
    assert_eq!(format!("{:?}", scene.persona.consents.records()), consents_before, "SN3: sending wrote a consent of its own");
}

/// SN3: an account on a provider whose submission server the gate does not know does not send;
/// nothing reaches any server, nothing is stored, and the account reads as before.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn3_an_account_on_another_provider_does_not_send_and_reads_as_before() {
    let scene = Scene::new("sn3-other").await;
    let config = scene.world.account_config(&scene.world.servers.two, USER_TWO);
    let mut two = sending_account(&scene.persona, config, None);
    let before = scene.persona.store.messages().len();

    let r = send(&two, &outgoing(CAROL, "", "sn3 other provider", "The body of sn3 other provider.")).await;
    match r {
        Err(SendFailure::CannotSendFromThisAccount) => {}
        other => panic!("SN3: an account on another provider was not refused as one that cannot send: {other:?}"),
    }
    settle().await;
    assert_eq!(scene.world.smtp.connections(), 0, "SN3: something reached a submission server");
    assert_eq!(scene.world.decoy.seen.conns.load(Ordering::SeqCst), 0, "SN3: something reached the account's own SMTP fields");
    assert_eq!(scene.persona.store.messages().len(), before, "SN3: a message that could not be sent was stored");

    scene.world.servers.two.deliver(USER_TWO, "INBOX", &mail("sn3 still reads", "sn3-still-reads@example.test", ago(1)), ago(1));
    two.sync().await;
    assert_eq!(shown_with(&scene.persona.store, "sn3 still reads").len(), 1, "SN3: an account on another provider no longer reads");
}
