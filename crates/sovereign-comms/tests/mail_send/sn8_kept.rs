//! **SN8 — A message sent is kept at once, in its conversation** (read at v2.0.278). « When the server
//! has accepted it, it is stored, sealed in the persona's store as a received message is (CM10), in
//! its conversation (CM16), shown at once as hers and counted for the inbox's order from the send
//! (CM18). When the provider's own copy comes back by a fetch of its Sent folder, it is known by its
//! `Message-ID` and shown once, not twice: the provider's copy then takes the place of the one kept at
//! the send, with what she added to it (CM15), so that every device holds the same message under the
//! same identity (CM7), the one each fetches from the server. A provider that keeps no copy leaves the
//! one kept at the send, on this device only. Another device sees it by its own fetch. […] The sharing
//! ledger records, with the send, one entry per personal item and per recipient (ch. 09): a recipient
//! the ledger ties to a contact under that contact, and one it cannot tie to anyone by its address,
//! never skipped […]. A send known to have failed writes no entry; a send whose outcome is unknown
//! (SN9) writes its entries, each saying that the send was not confirmed […]. »
//!
//! **How the tests read it:**
//! - « stored […] as a received message is »: listed by the store, its original the message as the
//!   server received it (read back in clear through the store, in clear in no file), its body the
//!   tokenised form its persona's ingest gives (CM10);
//! - « shown at once as hers »: her own mail (`Sender::Hers`, `sent_by_her`), not hidden, before any
//!   fetch; « counted »: the act counts for the contact it addresses as soon as it is stored (CM18);
//! - the provider's copy is the message as sent with a line its server adds on top (the bytes differ,
//!   so the identity of CM7 does too). « Takes the place »: once it is fetched, the one message shown
//!   is the provider's copy, under the identity of its bytes, the same identity another device of hers
//!   computes for it; « with what she added »: her filing of the kept message (CM17, one of CM15's
//!   additions) is the provider's copy's after the fetch;
//! - « known by its `Message-ID` »: only her Sent copy is: a stranger's message that carries her
//!   message's id is still its own message (CM7);
//! - the ledger: « a contact » is a contact of the persona's graph store found by the recipient's
//!   address, and « under that contact » its entity (`ShareRecord::to_entity_id`); a recipient no
//!   contact holds is recorded by its address (`ShareRecord::to_address`, normalised as CM14 does). A
//!   personal item is a record the persona's ingest gives a token for, in the subject or the body;
//!   one value written twice is one item. An entry of a send the server accepted is confirmed
//!   (`ShareRecord::not_confirmed` false); the failed and unknown sends are `sn9_failures`.

use sovereign_comms::mail::{MailAdditions, Sender};
use sovereign_db::schema::ShareChannel;
use sovereign_db::GraphDB;

use crate::send_support::*;
use crate::support::*;

/// SN8: stored at once, sealed, hers, in a conversation of its own, and counted for Carol.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn8_a_message_sent_is_stored_at_once_sealed_as_hers_in_its_conversation_and_counted() {
    let scene = Scene::new("sn8-stored").await.with_correspondents().await;
    let carol = contact_of(&scene.persona.store, CAROL);
    assert_eq!(acts_for(&scene.persona, &carol).await, 0, "precondition: no act for Carol before the send");

    let marker = "sn8 stored at once";
    let sent = scene.sent(&outgoing(CAROL, "", marker, &format!("The body of {marker}."))).await;
    let got = scene.world.smtp.the_accepted();

    let m = scene
        .persona
        .store
        .messages()
        .into_iter()
        .find(|m| m.identity == sent.identity)
        .unwrap_or_else(|| panic!("SN8: the message sent is not stored at once"));
    assert_eq!(m.sender, Sender::Hers, "SN8: the message sent is not shown as hers");
    assert!(m.sent_by_her, "SN8: the message sent is not known as sent by her");
    assert!(!m.hidden, "SN8: the message sent is hidden");
    assert!(m.recipients.iter().any(|r| r == CAROL), "SN8: the message sent does not name its recipient: {:?}", m.recipients);
    assert_eq!(
        scene.persona.store.original(&sent.identity).expect("SN8: the original of the message sent cannot be read"),
        got.data,
        "SN8: the original kept is not the message the server accepted"
    );
    assert!(files_holding(scene.dir.path(), marker).is_empty(), "SN8 and CM10: the message sent is in clear in a file: {:?}", files_holding(scene.dir.path(), marker));
    let holding: Vec<_> = scene.persona.store.conversations().into_iter().filter(|c| c.members.contains(&sent.identity)).collect();
    assert_eq!(holding.len(), 1, "SN8 and CM16: the message sent is not in exactly one conversation");
    assert_eq!(acts_for(&scene.persona, &carol).await, 1, "SN8 and CM18: the message sent does not count for Carol at once");
}

/// SN8: a reply sent is in the conversation of the message it answers.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn8_a_reply_sent_is_in_the_conversation_of_the_message_it_answers() {
    let mut scene = Scene::new("sn8-reply").await;
    scene.world.servers.one.deliver(USER_ONE, "INBOX", &from_verified("Carol <carol@carol.test>", "carol.test", "sn8 carol asks", "A question", &[]), ago(1));
    scene.account.sync().await;
    let asked = the_stored(&scene.persona.store, "sn8 carol asks").identity;
    let draft = scene.persona.store.reply(&asked).expect("« Reply » fills the reply");
    let sent = scene.sent(&draft).await;
    let theirs: Vec<_> = scene.persona.store.conversations().into_iter().filter(|c| c.members.contains(&asked)).collect();
    assert_eq!(theirs.len(), 1, "precondition: the message answered is in one conversation");
    assert!(theirs[0].members.contains(&sent.identity), "SN8 and CM16: the reply sent is not in the conversation of the message it answers");
}

/// She files `id` into a thread of hers (CM17): one of CM15's additions; the thread's id.
async fn file_it(p: &Persona, id: &sovereign_comms::mail::MessageIdentity) -> String {
    let thread = p
        .db
        .create_thread(sovereign_db::schema::Thread::new("sn8 filed here".to_string(), String::new()))
        .await
        .expect("a thread of hers")
        .id_string()
        .expect("its id");
    MailAdditions::new(p.db.clone()).file_message(id, &thread).await.expect("the filing is kept");
    thread
}

/// SN8: « When the provider's own copy comes back by a fetch of its Sent folder, it is known by its
/// `Message-ID` and shown once, not twice: the provider's copy then takes the place of the one kept at
/// the send, with what she added to it (CM15), so that every device holds the same message under the
/// same identity (CM7) »; it still counts once. Another device sees it once by its own fetch, under
/// the same identity.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn8_the_providers_copy_takes_the_kept_ones_place_under_its_own_identity_with_her_additions() {
    let mut scene = Scene::new("sn8-copy").await.with_correspondents().await;
    let carol = contact_of(&scene.persona.store, CAROL);
    let marker = "sn8 the providers copy";
    let sent = scene.sent(&outgoing(CAROL, "", marker, &format!("The body of {marker}."))).await;
    let got = scene.world.smtp.the_accepted();
    let thread = file_it(&scene.persona, &sent.identity).await;

    // The provider files its own copy in the Sent folder, a line of its server's on top.
    let line = "(the provider's submission server)";
    let mut copy = format!("Received: by {SMTP_ONE} {line}; {}\r\n", chrono::Utc::now().to_rfc2822()).into_bytes();
    copy.extend_from_slice(&got.data);
    scene.world.servers.one.deliver_with_flags(USER_ONE, "Sent", &copy, chrono::Utc::now(), &["\\Seen"]);
    scene.account.sync().await;
    assert!(served_marker(&scene.world.servers.one.served(), line), "precondition: the fetch brought the provider's copy");

    let shown = shown_with(&scene.persona.store, marker);
    assert_eq!(shown.len(), 1, "SN8: the message sent and the provider's copy are not shown once");
    let here = shown[0].identity.clone();
    assert_ne!(here, sent.identity, "SN8: the one kept at the send is still the one shown, not the provider's copy");
    assert!(contains(&original(&scene.persona.store, &shown[0]), line), "SN8: the message shown is not the provider's copy");
    assert_eq!(shown[0].sender, Sender::Hers, "SN8: the provider's copy is not shown as hers");
    assert_eq!(acts_for(&scene.persona, &carol).await, 1, "SN8 and CM18: the provider's copy counts a second time");
    let additions = MailAdditions::new(scene.persona.db.clone()).read().await.expect("her additions");
    assert_eq!(additions.message_filing(&here), Some(thread.clone()), "SN8 and CM15: her filing of the kept message is not the provider's copy's");
    assert_eq!(scene.persona.store.filed(&additions, &here), Some(thread), "SN8 and CM17: the provider's copy is not filed where she filed the kept one");

    // Another device of hers, which did not send it, sees it once by its own fetch, under the same
    // identity.
    let other = crate::gate_support::TestDir::new("send-sn8-copy-other-device");
    let gate = std::sync::Arc::new(sovereign_comms::gate::Gate::new(scene.world.gate_config(true)));
    let persona = persona_in(&gate, other.path(), A, MAIL_KEY_A);
    let config = scene.world.account_config(&scene.world.servers.one, USER_ONE);
    let mut account = sending_account(&persona, config, None);
    assert!(shown_with(&persona.store, marker).is_empty(), "SN8: another device holds the message before its own fetch");
    account.sync().await;
    let there = shown_with(&persona.store, marker);
    assert_eq!(there.len(), 1, "SN8: another device does not see the message once by its own fetch");
    assert_eq!(there[0].identity, here, "SN8 and CM7: the two devices hold the message under two identities");
}

/// SN8: « A provider that keeps no copy leaves the one kept at the send, on this device only. »
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn8_a_provider_that_keeps_no_copy_leaves_the_one_kept_at_the_send_on_this_device_only() {
    let mut scene = Scene::new("sn8-no-copy").await.with_correspondents().await;
    let carol = contact_of(&scene.persona.store, CAROL);
    let marker = "sn8 no copy kept";
    let sent = scene.sent(&outgoing(CAROL, "", marker, &format!("The body of {marker}."))).await;
    scene.account.sync().await;
    let shown = shown_with(&scene.persona.store, marker);
    assert_eq!(shown.len(), 1, "SN8: with no copy at the provider, the message sent is not shown once after a fetch");
    assert_eq!(shown[0].identity, sent.identity, "SN8: with no copy at the provider, the one kept at the send is not the one left");
    assert_eq!(acts_for(&scene.persona, &carol).await, 1, "SN8 and CM18: it no longer counts after a fetch");

    let other = crate::gate_support::TestDir::new("send-sn8-no-copy-other-device");
    let gate = std::sync::Arc::new(sovereign_comms::gate::Gate::new(scene.world.gate_config(true)));
    let persona = persona_in(&gate, other.path(), A, MAIL_KEY_A);
    let config = scene.world.account_config(&scene.world.servers.one, USER_ONE);
    let mut account = sending_account(&persona, config, None);
    account.sync().await;
    assert!(shown_with(&persona.store, marker).is_empty(), "SN8: a message the provider kept no copy of reached another device");
}

/// SN8 against CM7: only her Sent copy is known by her message's id; a stranger's message that
/// carries it is its own message, shown, and hers is still shown.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn8_a_strangers_message_carrying_her_message_id_is_not_taken_for_her_copy() {
    let mut scene = Scene::new("sn8-stranger").await;
    let marker = "sn8 hers with an id";
    scene.sent(&outgoing(CAROL, "", marker, &format!("The body of {marker}."))).await;
    let got = scene.world.smtp.the_accepted();
    let id = header(&got.data, "Message-ID").expect("a Message-ID");

    let theirs = format!(
        "From: A Stranger <stranger@strange.test>\r\nTo: person@one.test\r\nSubject: sn8 a stranger's\r\nDate: {}\r\nMessage-ID: {id}\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nThe body of sn8 a stranger's.\r\n",
        chrono::Utc::now().to_rfc2822()
    );
    scene.world.servers.one.deliver(USER_ONE, "INBOX", theirs.as_bytes(), chrono::Utc::now());
    scene.account.sync().await;
    assert_eq!(shown_with(&scene.persona.store, "sn8 a stranger's").len(), 1, "SN8 and CM7: a stranger's message carrying her id is not shown");
    assert_eq!(shown_with(&scene.persona.store, marker).len(), 1, "SN8 and CM7: her message is no longer shown once");
}

/// SN8: « one entry per personal item and per recipient »: two items (one written twice, one in
/// the subject) to Carol, whom a contact holds, and to Dave, whom none does: four entries, Carol's
/// under her contact's entity, Dave's by his address; written with the send, by email, confirmed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn8_the_ledger_records_one_entry_per_personal_item_and_per_recipient() {
    let scene = Scene::new("sn8-ledger").await;
    carol_is_a_contact(&scene.persona).await;
    assert!(ledger(&scene.persona).await.is_empty(), "precondition: the ledger is empty");

    let t0 = chrono::Utc::now();
    let sent = scene.sent(&with_personal_items("sn8 ledger")).await;
    let t1 = chrono::Utc::now();

    let records = ledger(&scene.persona).await;
    assert_eq!(records.len(), 4, "SN8: the ledger does not hold one entry per personal item and per recipient: {records:#?}");
    for r in &records {
        assert!(matches!(r.channel, ShareChannel::Email), "SN8: an entry's channel is not email: {r:?}");
        assert!(r.shared_at >= t0 - chrono::Duration::seconds(1) && r.shared_at <= t1 + chrono::Duration::seconds(1), "SN8: an entry is not dated with the send: {r:?}");
        assert!(!r.not_confirmed, "SN8: an entry of a send the server accepted says it was not confirmed: {r:?}");
    }
    assert_eq!(each_item_to_each_recipient(&records), four_entries(), "SN8: the entries are not each item to each recipient");

    // Stored as a received message is (CM10): its body in its tokenised form.
    match scene.persona.store.body(&sent.identity) {
        Some(sovereign_comms::mail::StoredBody::Tokenised(b)) => {
            assert!(b.contains(&format!("[pii:{IBAN_RECORD}]")) && !b.contains(IBAN), "SN8 and CM10: the body stored is not its tokenised form: {b:?}")
        }
        other => panic!("SN8 and CM10: the body of the message sent is not stored tokenised: {other:?}"),
    }
}
