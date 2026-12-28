//! **SN1, the engine's half** — « Sending is switched on by a release's decision, apart from reading.
//! A second switch turns sending on; reading's switch (CM23) does not. » And SN12: « the switch off,
//! nothing sends and the gate refuses ».
//!
//! - The shipped gate lets a sending purpose through only as the sending switch says
//!   (`GateConfig::builtin().sending` is `SENDING_ENABLED`), whatever reading's switch is.
//! - With sending switched off: the engine's send leaves nothing (the submission server sees no
//!   connection), the gate refuses the sending purpose (`Refusal::Sending`, written in the
//!   persona's log), and nothing is stored; reading still works on the same gate, so the two
//!   switches are apart. The control: the same send with sending on reaches the server.
//!
//! The release check (the switch against the release's record, and the library's features) is in
//! `mail_send_release_check.rs`, which reads the source and compiles today.

use sovereign_comms::gate::{GateConfig, Outcome, Purpose, Refusal};
use sovereign_comms::mail::SendFailure;

use crate::gate_support::settle;
use crate::send_support::*;
use crate::support::*;

/// SN1: the shipped configuration's sending is the release's sending switch, and nothing else.
#[test]
fn sn1_the_shipped_gate_lets_sending_through_only_as_the_sending_switch_says() {
    assert_eq!(
        GateConfig::builtin().sending,
        sovereign_comms::SENDING_ENABLED,
        "SN1: the shipped gate's sending is not the release's sending switch (`SENDING_ENABLED`)"
    );
}

/// SN1 and SN12: « the switch off, nothing sends and the gate refuses ». Reading, on the same gate,
/// still works: the sending switch is not reading's.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn1_with_sending_switched_off_nothing_sends_and_the_gate_refuses_a_sending_purpose() {
    let scene = Scene::with("sn1-off", false).await.with_correspondents().await;
    let before = scene.persona.store.messages().len();
    let lines_before = scene.persona.log.lines().len();

    let r = scene.send(&outgoing(CAROL, "", "sn1 switched off", "The body of sn1 switched off.")).await;
    match r {
        Err(SendFailure::Gate(Refusal::Sending)) => {}
        other => panic!("SN1: with sending switched off, the send was not refused by the gate as sending: {other:?}"),
    }
    settle().await;
    assert_eq!(scene.world.smtp.connections(), 0, "SN1: with sending switched off, the submission server saw a connection");
    assert_eq!(scene.world.decoy.seen.conns.load(std::sync::atomic::Ordering::SeqCst), 0, "SN1: something reached the account's own SMTP fields");
    assert_eq!(scene.persona.store.messages().len(), before, "SN1: a message refused by the switch was stored");
    assert!(shown_with(&scene.persona.store, "sn1 switched off").is_empty(), "SN1: a message refused by the switch is shown as sent");

    let refused: Vec<_> = scene.persona.log.lines()[lines_before..]
        .iter()
        .filter(|l| l.purpose == Some(Purpose::SendMail))
        .filter(|l| matches!(l.outcome, Outcome::Refused(Refusal::Sending)))
        .cloned()
        .collect();
    assert!(!refused.is_empty(), "SN1 and LG7: the gate's refusal of the sending purpose is not in the persona's log");

    // Reading's switch is not sending's: the same account still fetches through the same gate.
    let mut scene = scene;
    scene.world.servers.one.deliver(USER_ONE, "INBOX", &from_verified("Carol <carol@carol.test>", "carol.test", "sn1 read while sending is off", "Hello", &[]), ago(1));
    scene.account.sync().await;
    assert_eq!(shown_with(&scene.persona.store, "sn1 read while sending is off").len(), 1, "SN1: with sending off, reading stopped too");

    // The control: the same send with sending on reaches the submission server.
    let control = Scene::new("sn1-on").await.with_correspondents().await;
    control.sent(&outgoing(CAROL, "", "sn1 switched on", "The body of sn1 switched on.")).await;
    assert_eq!(control.world.smtp.accepted().len(), 1, "the control: with sending on, the message reaches the submission server");
}
