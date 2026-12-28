//! **SN11, the engine's half — The second persona** (read at v2.0.278). « Every store sending
//! creates or writes (a message sent, the ledger's entries, a draft saved as a document) is the
//! persona's own, as mail's and documents are (CM22). […] none of it reaches the other persona's area
//! or what that persona is shown. » (The draft saved as a document and the walk of the personas, AR5,
//! are the shell's round; sending writes no consent, SN3.)
//!
//! Each persona has her own area, as the shell gives her (`comms::mail_area`), and her own graph
//! store; both sessions are open on one gate. Persona A sends a message with two personal items to
//! two recipients. Held: every file the send writes or changes is under A's area; nothing under
//! B's area changes; B's mail store, ledger, consents and gate log show nothing of it; and A's consents are what they
//! were. The control: A's own stores hold what the send wrote.

use std::sync::Arc;

use sovereign_comms::gate::{Gate, Purpose};
use sovereign_db::GraphDB;

use crate::gate_support::TestDir;
use crate::send_support::*;
use crate::support::*;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn11_what_a_send_writes_is_the_personas_own_and_nothing_reaches_the_other_personas_area() {
    let world = World::start().await;
    let device = TestDir::new("send-sn11");
    let (area_a, area_b) = (device.path().join("area-a"), device.path().join("area-b"));
    std::fs::create_dir_all(&area_a).unwrap();
    std::fs::create_dir_all(&area_b).unwrap();
    let gate = Arc::new(Gate::new(world.gate_config(true)));

    let a = persona_in(&gate, &area_a, A, MAIL_KEY_A);
    let config = world.account_config(&world.servers.one, USER_ONE);
    let mut account = sending_account(&a, config, Some(Arc::new(TestIngest::default())));
    world.servers.one.deliver(USER_ONE, "INBOX", &from_verified("Carol <carol@carol.test>", "carol.test", "sn11 carol wrote", "Hello", &[]), ago(2));
    account.sync().await;

    let b = persona_in(&gate, &area_b, B, MAIL_KEY_B);
    let b_consents = format!("{:?}", b.consents.records());
    let b_lines = b.log.lines().len();

    let a_consents = format!("{:?}", a.consents.records());
    let before = snapshot(device.path());
    let marker = "sn11 sent by the first persona";
    send(&account, &outgoing(CAROL, DAVE, &format!("{marker} {PHONE}"), &format!("Pay to {IBAN}.")))
        .await
        .unwrap_or_else(|e| panic!("the send failed: {e:?}"));
    let after = snapshot(device.path());

    // The control: A's stores hold what the send wrote.
    assert_eq!(shown_with(&a.store, marker).len(), 1, "the control: the message sent is in A's store");
    assert!(!a.db.list_all_share_records().await.expect("A's ledger").is_empty(), "the control: A's ledger holds the send's entries");

    let outside: Vec<_> = changed(&before, &after).into_iter().filter(|p| !p.starts_with(&area_a)).collect();
    assert!(outside.is_empty(), "SN11: the send wrote outside the sending persona's area: {outside:?}");
    let b_before: Vec<_> = before.keys().filter(|p| p.starts_with(&area_b)).collect();
    let b_after: Vec<_> = after.keys().filter(|p| p.starts_with(&area_b)).collect();
    assert_eq!(b_before, b_after, "SN11: files appeared or went in the other persona's area");

    assert!(b.store.messages().is_empty(), "SN11: the other persona's mail store shows a message");
    let b_reopened = sovereign_comms::mail::MailStore::open(&area_b, B, MAIL_KEY_B).expect("B's store opens again");
    assert!(b_reopened.messages().is_empty(), "SN11: the other persona's mail store, opened again, shows a message");
    assert!(b.db.list_all_share_records().await.expect("B's ledger").is_empty(), "SN11: the other persona's ledger holds an entry");
    assert_eq!(format!("{:?}", b.consents.records()), b_consents, "SN11: the other persona's consents changed");
    assert_eq!(format!("{:?}", a.consents.records()), a_consents, "SN3: sending wrote a consent of its own");
    let b_sending: Vec<_> = b.log.lines()[b_lines..].iter().filter(|l| l.purpose == Some(Purpose::SendMail)).cloned().collect();
    assert!(b_sending.is_empty(), "SN11 and LG7: the send is written in the other persona's log: {b_sending:?}");
}
