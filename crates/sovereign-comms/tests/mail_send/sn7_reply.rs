//! **SN7 — A reply joins its conversation, and goes where it is shown to go** (read at v2.0.278).
//! « « Reply » fills « To » with the address the message is shown from (CM14); a `Reply-To` header is
//! not read (CM8 reads it nowhere), so a sender cannot send her reply elsewhere than where she sees it
//! go; the field is shown and hers to change before « Send ». […] Replying to a message she sent fills
//! « To » with that message's recipients. The subject is the message's, with « Re: » in front unless
//! it already starts with « re: » in any case; other prefixes are left as they are. `In-Reply-To` is
//! the message's own id when it has one (CM8's bounds), and `References` its references and its id,
//! at most 100 ids, the oldest dropped first. The body starts empty: nothing of the message is quoted
//! unless she copies it. »
//!
//! What « Reply » fills is the engine's (`MailStore::reply`); the threading ids are taken from the
//! message replied to when the reply is sent (`OutgoingMail::replying_to`), not from anything she
//! edits. Each held as the submission server receives the reply.
//!
//! **How the tests read it:**
//! - « the address the message is shown from »: for a sender her provider verified, the contact's
//!   address; for one not verified, the address its `From` claims (CM24's « Not recognized »), each
//!   normalised as CM14 does;
//! - « that message's recipients » (decision made by Claude Fable 5.2, 2026-12-10, based on principles
//!   set by the project owner, 2026-11-14): its `To`, her own address left out whatever its case
//!   (local part and domain compared without case, unlike CM14's normal form, which keeps the local
//!   part's case), and « Cc » empty even when her message
//!   had a `Cc`: no reply to all in v0.0.15;
//! - « re: » in any case: « RE: » and « re: » are kept as they are, nothing added; « Fwd: » gets
//!   « Re: » in front;
//! - « at most 100 ids, the oldest dropped first »: a message whose `References` names 100 ids (all
//!   within CM8's bound) and that has its own id gives 101; the reply's `References` is the last 99 of
//!   them and its id, in order. A message naming more than CM8 reads gives at most 100, its id last,
//!   in their order: which ones CM8 reads past its bound is CM8's.

use sovereign_comms::mail::{MessageIdentity, OutgoingMail};

use crate::send_support::*;
use crate::support::*;

/// A message from Carol, verified, with the given fields; `marker` in its body. `message_id` and
/// each reference are written without angle brackets; references are folded one a line.
fn carols(marker: &str, subject: &str, message_id: Option<&str>, references: &[String], reply_to: Option<&str>) -> Vec<u8> {
    let mut out = format!("{}\r\nFrom: Carol <carol@carol.test>\r\nTo: person@one.test\r\n", dmarc_pass("carol.test"));
    if let Some(r) = reply_to {
        out.push_str(&format!("Reply-To: {r}\r\n"));
    }
    out.push_str(&format!("Subject: {subject}\r\nDate: {}\r\n", ago(2).to_rfc2822()));
    if let Some(id) = message_id {
        out.push_str(&format!("Message-ID: <{id}>\r\n"));
    }
    if !references.is_empty() {
        let refs: Vec<String> = references.iter().map(|r| format!("<{r}>")).collect();
        out.push_str(&format!("References: {}\r\n", refs.join("\r\n ")));
    }
    out.push_str(&format!("MIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nThe body of {marker}.\r\n"));
    out.into_bytes()
}

/// Delivers `raw` to her inbox, fetches it, and returns its identity.
async fn fetched(scene: &mut Scene, raw: &[u8], marker: &str) -> MessageIdentity {
    scene.world.servers.one.deliver(USER_ONE, "INBOX", raw, ago(1));
    scene.account.sync().await;
    the_stored(&scene.persona.store, marker).identity
}

/// What « Reply » fills for the message; the test fails if the store gives nothing.
fn reply(scene: &Scene, id: &MessageIdentity) -> OutgoingMail {
    scene.persona.store.reply(id).unwrap_or_else(|| panic!("SN7: « Reply » fills nothing for a message the store holds"))
}

fn refs(n: usize) -> Vec<String> {
    (1..=n).map(|i| format!("r{i:03}@carol.test")).collect()
}

/// SN7: « Reply » fills « To » with the address the message is shown from, never its `Reply-To`,
/// and the reply goes there; the body starts empty and « Cc » too.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn7_reply_goes_to_the_address_the_message_is_shown_from_and_reply_to_is_not_read() {
    let mut scene = Scene::new("sn7-to").await;
    let raw = carols("sn7 to", "Lunch", Some("m1@carol.test"), &[], Some("Mallory <mallory@evil.test>"));
    let id = fetched(&mut scene, &raw, "sn7 to").await;

    let draft = reply(&scene, &id);
    assert_eq!(addresses_of_text(&draft.to), vec![CAROL.to_string()], "SN7: « To » is not the address the message is shown from: {:?}", draft.to);
    assert!(!draft.to.to_lowercase().contains("mallory"), "SN7: the `Reply-To` was read: {:?}", draft.to);
    assert!(draft.cc.trim().is_empty(), "SN7: « Reply » filled « Cc »: {:?}", draft.cc);
    assert_eq!(draft.body, "", "SN7: the body does not start empty");
    assert_eq!(draft.replying_to.as_ref(), Some(&id), "SN7: the reply does not name the message it answers");

    scene.sent(&draft).await;
    let got = scene.world.smtp.the_accepted();
    assert_eq!(got.rcpt_to.iter().map(|a| a.to_ascii_lowercase()).collect::<Vec<_>>(), vec![CAROL.to_string()], "SN7: the reply went elsewhere");
    assert_eq!(addresses(&got.data, "To"), vec![CAROL.to_string()], "SN7: the reply's `To` is not the address shown");
    assert!(!holds_without_case(&scene.world.smtp.clear_bytes(), "mallory"), "SN7: something of the `Reply-To` reached the server");
    assert!(!contains(&got.data, "The body of sn7 to"), "SN7: the message replied to was quoted");
}

/// SN7: a message whose sender nobody verified is shown from the address its `From` claims (CM24);
/// « Reply » fills that address.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn7_a_reply_to_a_sender_not_verified_goes_to_the_address_it_is_shown_from() {
    let mut scene = Scene::new("sn7-not-verified").await;
    let raw = received("sn7 not verified", "A Stranger <stranger@strange.test>", &["Reply-To: other@elsewhere.test"], ago(2));
    let id = fetched(&mut scene, &raw, "sn7 not verified").await;
    let draft = reply(&scene, &id);
    assert_eq!(addresses_of_text(&draft.to), vec!["stranger@strange.test".to_string()], "SN7: « To » is not the address shown: {:?}", draft.to);
}

/// SN7: « with « Re: » in front unless it already starts with « re: » in any case; other prefixes
/// are left as they are. »
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn7_a_replys_subject_has_re_in_front_unless_it_starts_with_re_in_any_case() {
    let mut scene = Scene::new("sn7-subject").await;
    let mut cases = Vec::new();
    for (i, (theirs, want)) in [
        ("Lunch on Friday", "Re: Lunch on Friday"),
        ("Re: Lunch on Friday", "Re: Lunch on Friday"),
        ("RE: Lunch on Friday", "RE: Lunch on Friday"),
        ("re: lunch on friday", "re: lunch on friday"),
        ("Fwd: Lunch on Friday", "Re: Fwd: Lunch on Friday"),
    ]
    .into_iter()
    .enumerate()
    {
        let marker = format!("sn7 subject {i}");
        let id = fetched(&mut scene, &carols(&marker, theirs, Some(&format!("s{i}@carol.test")), &[], None), &marker).await;
        cases.push((id, theirs, want));
    }
    for (id, theirs, want) in &cases {
        assert_eq!(reply(&scene, id).subject, *want, "SN7: the reply's subject to {theirs:?}");
    }

    let (id, _, want) = &cases[2];
    scene.sent(&reply(&scene, id)).await;
    let got = scene.world.smtp.the_accepted();
    assert_eq!(header(&got.data, "Subject").as_deref(), Some(*want), "SN7: the subject received");
}

/// Her own message as her client files it in `Sent`: `from` its `From`, `to` and `cc` its fields as
/// written (`cc` left out when empty), `marker` its subject and in its body.
fn hers(from: &str, to: &str, cc: &str, marker: &str) -> Vec<u8> {
    let mut out = format!("From: {from}\r\nTo: {to}\r\n");
    if !cc.is_empty() {
        out.push_str(&format!("Cc: {cc}\r\n"));
    }
    out.push_str(&format!(
        "Subject: {marker}\r\nDate: {}\r\nMessage-ID: <{}@one.test>\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nThe body of {marker}.\r\n",
        ago(2).to_rfc2822(),
        marker.replace(' ', "-")
    ));
    out.into_bytes()
}

/// SN7: « Replying to a message she sent fills « To » with that message's recipients », and (decision
/// made by Claude Fable 5.2, 2026-12-10, based on principles set by the project owner, 2026-11-14)
/// those are its `To`, her own address left out, and « Cc » starts empty, even when her message had a
/// `Cc`: no reply to all in v0.0.15.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn7_a_reply_to_her_own_sent_message_goes_to_its_to_and_cc_starts_empty() {
    let mut scene = Scene::new("sn7-hers").await;
    let raw = hers("The Person <person@one.test>", "Carol <carol@carol.test>, dave@dave.test", "erin@erin.test", "sn7 her own");
    scene.world.servers.one.deliver_with_flags(USER_ONE, "Sent", &raw, ago(2), &["\\Seen"]);
    scene.account.sync().await;
    let id = the_stored(&scene.persona.store, "sn7 her own").identity;
    let draft = reply(&scene, &id);
    let mut to = addresses_of_text(&draft.to);
    to.sort();
    assert_eq!(to, vec![CAROL.to_string(), DAVE.to_string()], "SN7: a reply to her own message is not to its `To`: {:?}", draft.to);
    assert!(draft.cc.trim().is_empty(), "SN7: a reply to her own message filled « Cc » (her message had one): {:?}", draft.cc);
    assert!(!draft.to.to_lowercase().contains("erin"), "SN7: her message's `Cc` went into « To »: {:?}", draft.to);

    scene.sent(&draft).await;
    let mut envelope: Vec<String> = scene.world.smtp.the_accepted().rcpt_to.iter().map(|a| a.to_ascii_lowercase()).collect();
    envelope.sort();
    assert_eq!(envelope, vec![CAROL.to_string(), DAVE.to_string()], "SN7: the reply to her own message went elsewhere");
}

/// SN7, the same decision: her own address is left out of « To » whatever its case. Her login holds
/// capitals; her message's `To` names her in another case among its recipients: « To » holds the
/// others only.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn7_a_reply_to_her_own_message_leaves_her_own_address_out_whatever_its_case() {
    const LOGIN: &str = "Her.Name@One.Test";
    let scene = Scene::new("sn7-hers-case").await;
    scene.world.servers.one.add_user(LOGIN, PASSWORD);
    scene.world.smtp.add_user(LOGIN, PASSWORD);
    let config = scene.world.account_config(&scene.world.servers.one, LOGIN);
    let mut account = sending_account(&scene.persona, config, None);
    let raw = hers(
        "Her Name <Her.Name@One.Test>",
        "carol@carol.test, her.name@one.test, HER.NAME@ONE.TEST, Dave <dave@dave.test>",
        "",
        "sn7 her own in another case",
    );
    scene.world.servers.one.deliver_with_flags(LOGIN, "Sent", &raw, ago(2), &["\\Seen"]);
    account.sync().await;
    let id = the_stored(&scene.persona.store, "sn7 her own in another case").identity;
    let draft = reply(&scene, &id);
    let mut to: Vec<String> = addresses_of_text(&draft.to).into_iter().map(|a| a.to_ascii_lowercase()).collect();
    to.sort();
    assert_eq!(to, vec![CAROL.to_string(), DAVE.to_string()], "SN7: her own address, in another case, is in « To »: {:?}", draft.to);
    assert!(draft.cc.trim().is_empty(), "SN7: « Cc » does not start empty: {:?}", draft.cc);
}

/// SN7: `In-Reply-To` is the message's id, `References` its references and its id, in order, as
/// the server receives them; the fields of a reply are these and the new message's.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn7_a_reply_threads_by_in_reply_to_and_references_as_the_server_receives_them() {
    let mut scene = Scene::new("sn7-ids").await;
    let id = fetched(&mut scene, &carols("sn7 ids", "Plans", Some("m1@carol.test"), &["r1@carol.test".into(), "r2@carol.test".into()], None), "sn7 ids").await;
    scene.sent(&reply(&scene, &id)).await;
    let got = scene.world.smtp.the_accepted();

    assert_eq!(header_count(&got.data, "In-Reply-To"), 1, "SN7: `In-Reply-To` is not sent once");
    assert_eq!(header_count(&got.data, "References"), 1, "SN7: `References` is not sent once");
    assert_eq!(ids(&header(&got.data, "In-Reply-To").unwrap()), vec!["m1@carol.test".to_string()], "SN7: `In-Reply-To` is not the message's id");
    assert_eq!(
        ids(&header(&got.data, "References").unwrap()),
        vec!["r1@carol.test".to_string(), "r2@carol.test".to_string(), "m1@carol.test".to_string()],
        "SN7: `References` is not the message's references and its id, in order"
    );
    // SN5's list for a reply: the new message's fields (no `Cc` here), and these two; each once.
    let allowed: Vec<&str> = crate::sn5_what_leaves::NEW_MESSAGE.iter().copied().filter(|n| *n != "cc").chain(["in-reply-to", "references"]).collect();
    let names = header_names(&got.data);
    let other: Vec<&String> = names.iter().filter(|n| !allowed.contains(&n.as_str())).collect();
    assert!(other.is_empty(), "SN5 and SN7: a reply carries headers outside the contract's list: {other:?}");
    for n in &allowed {
        assert_eq!(header_count(&got.data, n), 1, "SN5 and SN7: the reply's field {n} is not sent exactly once (all: {names:?})");
    }
}

/// SN7: « at most 100 ids, the oldest dropped first »: 100 references and the message's id give the
/// last 99 references and the id.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn7_a_replys_references_keep_100_ids_the_oldest_dropped_first() {
    let mut scene = Scene::new("sn7-100").await;
    let theirs = refs(100);
    let id = fetched(&mut scene, &carols("sn7 hundred", "Long thread", Some("m100@carol.test"), &theirs, None), "sn7 hundred").await;
    scene.sent(&reply(&scene, &id)).await;
    let got = scene.world.smtp.the_accepted();
    let mut want: Vec<String> = theirs[1..].to_vec();
    want.push("m100@carol.test".to_string());
    assert_eq!(ids(&header(&got.data, "References").unwrap()), want, "SN7: the 101 ids are not cut to 100, the oldest dropped first");
}

/// SN7: a message naming more references than CM8 reads still gives a reply whose `References`
/// holds at most 100 ids, the message's id last, the others among its references in their order.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn7_more_references_than_the_bound_give_at_most_100_ids_ending_with_the_messages_id() {
    let mut scene = Scene::new("sn7-150").await;
    let theirs = refs(150);
    let id = fetched(&mut scene, &carols("sn7 one fifty", "Longer thread", Some("m150@carol.test"), &theirs, None), "sn7 one fifty").await;
    scene.sent(&reply(&scene, &id)).await;
    let got = scene.world.smtp.the_accepted();
    let sent = ids(&header(&got.data, "References").unwrap());
    assert!(sent.len() <= 100, "SN7: the reply's `References` holds {} ids", sent.len());
    assert_eq!(sent.last().map(String::as_str), Some("m150@carol.test"), "SN7: the message's id is not last");
    let positions: Vec<usize> = sent[..sent.len() - 1]
        .iter()
        .map(|r| theirs.iter().position(|t| t == r).unwrap_or_else(|| panic!("SN7: {r} is not one of the message's references")))
        .collect();
    assert!(positions.windows(2).all(|w| w[0] < w[1]), "SN7: the references are not in their order");
}

/// SN7: « `In-Reply-To` is the message's own id when it has one »: a message with none gives a
/// reply with no `In-Reply-To`, and `References` its references only.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn7_a_message_with_no_id_gives_a_reply_with_no_in_reply_to() {
    let mut scene = Scene::new("sn7-no-id").await;
    let id = fetched(&mut scene, &carols("sn7 no id", "No id", None, &["r1@carol.test".into()], None), "sn7 no id").await;
    scene.sent(&reply(&scene, &id)).await;
    let got = scene.world.smtp.the_accepted();
    assert_eq!(header_count(&got.data, "In-Reply-To"), 0, "SN7: an `In-Reply-To` was made up for a message with no id");
    assert_eq!(ids(&header(&got.data, "References").unwrap_or_default()), vec!["r1@carol.test".to_string()], "SN7: `References` is not its references only");
}
