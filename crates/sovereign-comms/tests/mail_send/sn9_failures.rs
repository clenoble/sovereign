//! **SN9, the engine's half — A send that fails is said, and the message stays** (read at v2.0.278).
//! « The window keeps what she wrote and says why, in Sovereign's words, as CM26 says a fetch's
//! failure: the gate's refusals, the server's refusal of the login or of a recipient (the recipient
//! named; a recipient refused stops the send before the message's text is given, so it reaches no
//! one), « The message was not sent. » for any other. When the server's last answer did not come, it
//! says « The message may not have been sent. […] »; the message is not stored as sent […]. Nothing
//! of a library's own notation reaches her. » And SN8's ledger: « A send known to have failed writes
//! no entry; a send whose outcome is unknown (SN9) writes its entries, each saying that the send was
//! not confirmed, so that a disclosure that may have happened stays visible »; SN6: « Nothing is
//! recorded before a send that left ».
//!
//! The window's sentences are the shell's round. Here, each outcome the engine reports, distinctly,
//! against a submission server scripted to fail that way: a login refused, a recipient refused
//! (named), a message refused once its data is read (« any other »), and the connection cut before the
//! server's last answer. In every case nothing is stored as sent. Each send carries two personal items
//! to two recipients (Carol a contact, Dave none), so that the ledger is read each time. The gate's
//! refusals are `sn1_switch` (sending off) and `sn3_provider`.
//!
//! **How the tests read it:** « no record »: the persona's ingest, which records each value it finds
//! (CM10, ch. 09), is not given the message (the tests' ingest counts the texts it is given); on an
//! unknown outcome the entries are written, so the ingest may be given it. « Reaches no one »: no
//! `DATA` is sent and the server reads no message. The named recipient is the address as it was given
//! to the server; nothing else of the server's answer is in the outcome.

use sovereign_comms::mail::SendFailure;

use crate::gate_support::settle;
use crate::send_support::*;
use crate::support::*;

async fn nothing_stored_as_sent(scene: &Scene, before: usize, marker: &str, what: &str) {
    settle().await;
    assert_eq!(scene.persona.store.messages().len(), before, "SN9: {what}: something was stored");
    assert!(shown_with(&scene.persona.store, marker).is_empty(), "SN9: {what}: the message is stored as sent");
}

/// SN8 and SN6: a send known to have failed writes no ledger entry and no record.
async fn nothing_recorded(scene: &Scene, what: &str) {
    let entries = ledger(&scene.persona).await;
    assert!(entries.is_empty(), "SN8: {what}: the ledger holds entries of a send known to have failed: {entries:#?}");
    assert_eq!(scene.ingest.calls(), 0, "SN6 and SN8: {what}: the message was given to the ingest, which records what it finds");
}

async fn scene_with_items(tag: &str) -> Scene {
    let scene = Scene::new(tag).await;
    carol_is_a_contact(&scene.persona).await;
    scene
}

/// SN9: the server refuses the login.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn9_a_login_refused_is_reported_as_such_and_nothing_is_stored_or_recorded() {
    let scene = scene_with_items("sn9-login").await;
    scene.world.smtp.refuse_login();
    let before = scene.persona.store.messages().len();
    let marker = "sn9 login refused";
    match scene.send(&with_personal_items(marker)).await {
        Err(SendFailure::LoginRefused) => {}
        other => panic!("SN9: a login the server refused is not reported as such: {other:?}"),
    }
    assert!(!scene.world.smtp.logins().is_empty(), "precondition: a login was tried");
    assert!(scene.world.smtp.received().is_empty(), "SN9: the message reached the server after its login was refused");
    nothing_stored_as_sent(&scene, before, marker, "a login refused").await;
    nothing_recorded(&scene, "a login refused").await;
}

/// SN9: the server refuses one recipient; the outcome names it, the message's text is never given,
/// so it reaches no one, and nothing is stored or recorded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn9_a_recipient_refused_is_named_and_the_message_reaches_no_one() {
    let scene = scene_with_items("sn9-recipient").await;
    scene.world.smtp.refuse_recipient("nobody@carol.test");
    let before = scene.persona.store.messages().len();
    let marker = "sn9 recipient refused";
    // Carol comes first: the server accepts her before it refuses the other.
    let mut mail = with_personal_items(marker);
    mail.to = format!("{CAROL}, nobody@carol.test");
    match scene.send(&mail).await {
        Err(SendFailure::RecipientRefused(named)) => {
            assert_eq!(named.to_ascii_lowercase(), "nobody@carol.test", "SN9: the recipient named is not the one refused")
        }
        other => panic!("SN9: a recipient the server refused is not reported, named: {other:?}"),
    }
    assert!(scene.world.smtp.received().is_empty(), "SN9: the message was handed to the server though a recipient was refused");
    let data: Vec<String> = scene.world.smtp.commands().into_iter().filter(|c| c.eq_ignore_ascii_case("DATA")).collect();
    assert!(data.is_empty(), "SN9: the message's text was begun though a recipient was refused");
    assert!(!contains(&scene.world.smtp.clear_bytes(), marker), "SN9: the message's text reached the server");
    nothing_stored_as_sent(&scene, before, marker, "a recipient refused").await;
    nothing_recorded(&scene, "a recipient refused").await;
}

/// SN9: the server refuses the message once its data is read: « The message was not sent. »
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn9_a_message_the_server_refuses_is_reported_not_sent_and_nothing_is_stored_or_recorded() {
    let scene = scene_with_items("sn9-refused").await;
    scene.world.smtp.refuse_message();
    let before = scene.persona.store.messages().len();
    let marker = "sn9 message refused";
    match scene.send(&with_personal_items(marker)).await {
        Err(SendFailure::NotSent) => {}
        other => panic!("SN9: a message the server refused is not reported as not sent: {other:?}"),
    }
    assert_eq!(scene.world.smtp.received().len(), 1, "precondition: the server read the message's data");
    nothing_stored_as_sent(&scene, before, marker, "a message refused").await;
    nothing_recorded(&scene, "a message refused").await;
}

/// SN9: the connection ends before the server's last answer: « may not have been sent », nothing is
/// stored as sent, and the ledger holds its entries, each saying the send was not confirmed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn9_a_connection_cut_before_the_last_answer_may_not_have_sent_and_its_entries_are_not_confirmed() {
    let scene = scene_with_items("sn9-cut").await;
    scene.world.smtp.cut_before_last_answer();
    let before = scene.persona.store.messages().len();
    let marker = "sn9 cut before the last answer";
    match scene.send(&with_personal_items(marker)).await {
        Err(SendFailure::MayNotHaveBeenSent) => {}
        other => panic!("SN9: a send whose last answer did not come is not reported as « may not have been sent »: {other:?}"),
    }
    assert_eq!(scene.world.smtp.received().len(), 1, "precondition: the server read the message's data before the cut");
    nothing_stored_as_sent(&scene, before, marker, "the connection cut before the last answer").await;

    let entries = ledger(&scene.persona).await;
    assert_eq!(entries.len(), 4, "SN8: a send whose outcome is unknown does not write one entry per item and per recipient: {entries:#?}");
    assert_eq!(each_item_to_each_recipient(&entries), four_entries(), "SN8: the entries of an unknown send are not each item to each recipient");
    for e in &entries {
        assert!(e.not_confirmed, "SN8: an entry of a send whose outcome is unknown does not say it was not confirmed: {e:?}");
    }
}
