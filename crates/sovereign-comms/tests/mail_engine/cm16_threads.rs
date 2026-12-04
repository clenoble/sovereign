//! **CM16 — Conversations are threaded by `In-Reply-To` and `References`, never by subject.**
//!
//! « Conversations are threaded by `In-Reply-To` and `References`, never by subject. They are a
//! sender's claims, so the threading is for display: nothing (a filing, a promotion, a favourite) is
//! inherited through it. The Sent folder is fetched (CM5), so that a reply the person sent elsewhere
//! is in its conversation. » (spec ch. 13, C-COMMS)
//!
//! **How the tests read it:**
//! - a message joins a conversation only through a reply's claim: its `In-Reply-To`, or any entry of
//!   its `References`, naming the `Message-ID` of a message the store holds. Either header alone is
//!   enough, and an entry of `References` names an ancestor even when the parent between them was
//!   never fetched. Joining is transitive: a reply to a reply is in the root's conversation;
//! - nothing else joins: not a subject, however alike, and not two messages that carry the same
//!   `Message-ID` while neither answers anything (a sender chooses its `Message-ID`; neither message
//!   is a reply, so no `In-Reply-To` or `References` joins them);
//! - a single message is a conversation of one (CM15: « two devices fetch the same new mail and end
//!   with one contact and one conversation each »), so every stored message is in exactly one
//!   conversation;
//! - the conversations are what the store holds after the messages are fetched, whatever the order
//!   they arrived in: a reply fetched before the message it answers is joined when that arrives;
//! - her own reply, held in the folder the server marks `\Sent` (CM24), sits in its conversation, and
//!   so does a received reply to her mail;
//! - a conversation is a row the store keeps (CM9 names the keys a fetch mints for conversations):
//!   opened again, the store holds the same conversations, with the same identities and members;
//! - a loop of references (two messages naming each other, a message naming itself) ends, and makes
//!   one conversation.
//!
//! **Since spec v2.0.195 and v2.0.196** (« A message whose sender was not verified (CM24) is threaded
//! only with others in « Not recognized », never into a contact's conversation. A conversation is one
//! within a persona, whatever accounts its messages were fetched from; each message is shown with its
//! account (CM7), and both copies of a message received on two accounts are in it. Two personas share
//! no conversation. » Decision made by Claude Fable 5.2 (2026-11-27), based on principles set by the
//! project owner (2026-11-14)):
//! - a message from a sender not verified is in no conversation with a contact's message, whichever
//!   of the two names the other; two such messages that answer each other are one conversation;
//! - a reply she sent from her second account to mail received on her first is in its conversation;
//!   one message received on both accounts is two messages, each under its account, both in it;
//! - the same mail in two personas' stores makes two conversations and two contacts, with no identity
//!   in common.
//!
//! The other tests use senders the provider verified (CM24), or her own mail.
//!
//! **Not here:** « nothing is inherited through it » (a filing, a promotion, a favourite) waits for the
//! lots that build filing (CM17), favourites (CM18) and promotions (CM12); what is drawn (the
//! conversation tabs) is the inbox lot's.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use sovereign_comms::mail::{Conversation, ConversationIdentity, MailStore, MessageIdentity, Sender};

use crate::support::*;

/// A mail from a sender the person's first provider verified (`from` at `domain`), with the given
/// `Message-ID`, `In-Reply-To` and `References` (each id without its angle brackets), and subject.
/// `marker` is written in its body, so that a test finds it again in the store.
pub(crate) fn threaded(
    marker: &str,
    from: &str,
    domain: &str,
    message_id: &str,
    in_reply_to: Option<&str>,
    references: &[&str],
    subject: &str,
    date: DateTime<Utc>,
) -> Vec<u8> {
    let mut out = String::new();
    out.push_str(&dmarc_pass(domain));
    out.push_str("\r\n");
    out.push_str(&format!("From: {from}\r\nTo: person@one.test\r\nSubject: {subject}\r\nDate: {}\r\n", date.to_rfc2822()));
    out.push_str(&format!("Message-ID: <{message_id}>\r\n"));
    if let Some(p) = in_reply_to {
        out.push_str(&format!("In-Reply-To: <{p}>\r\n"));
    }
    if !references.is_empty() {
        let refs: Vec<String> = references.iter().map(|r| format!("<{r}>")).collect();
        out.push_str(&format!("References: {}\r\n", refs.join("\r\n ")));
    }
    out.push_str(&format!(
        "MIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nThe body of {marker}.\r\n"
    ));
    out.into_bytes()
}

/// Her own mail, as her mail client files it in the folder the server marks `\Sent`: no provider's
/// verdict, her address as its sender.
pub(crate) fn hers(marker: &str, message_id: &str, in_reply_to: Option<&str>, references: &[&str], date: DateTime<Utc>) -> Vec<u8> {
    let mut out = format!(
        "From: The Person <person@one.test>\r\nTo: carol@carol.test\r\nSubject: Re: {marker}\r\nDate: {}\r\nMessage-ID: <{message_id}>\r\n",
        date.to_rfc2822()
    );
    if let Some(p) = in_reply_to {
        out.push_str(&format!("In-Reply-To: <{p}>\r\n"));
    }
    if !references.is_empty() {
        let refs: Vec<String> = references.iter().map(|r| format!("<{r}>")).collect();
        out.push_str(&format!("References: {}\r\n", refs.join(" ")));
    }
    out.push_str(&format!("MIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nThe body of {marker}.\r\n"));
    out.into_bytes()
}

/// Carol, a sender the provider verified.
pub(crate) const CAROL: &str = "Carol <carol@carol.test>";
pub(crate) const CAROL_DOMAIN: &str = "carol.test";
const DAN: &str = "Dan <dan@dan.test>";
const DAN_DOMAIN: &str = "dan.test";

/// The conversations the store holds, each as the set of its members, checking on the way that no
/// message is a member of two conversations and that no two conversations share an identity.
pub(crate) fn partition(store: &MailStore) -> Vec<(ConversationIdentity, HashSet<MessageIdentity>)> {
    let conversations: Vec<Conversation> = store.conversations();
    let mut seen: HashMap<MessageIdentity, usize> = HashMap::new();
    let mut ids: HashSet<ConversationIdentity> = HashSet::new();
    let mut out = Vec::new();
    for (i, c) in conversations.into_iter().enumerate() {
        assert!(ids.insert(c.identity.clone()), "two conversations share one identity: {:?}", c.identity);
        let members: HashSet<MessageIdentity> = c.members.iter().cloned().collect();
        assert_eq!(members.len(), c.members.len(), "a conversation names one message twice");
        assert!(!members.is_empty(), "a conversation with no message");
        for m in &members {
            if let Some(j) = seen.insert(m.clone(), i) {
                panic!("a message is a member of two conversations ({j} and {i})");
            }
        }
        out.push((c.identity, members));
    }
    out
}

/// The one conversation the message holding `marker` is in.
pub(crate) fn conversation_of(store: &MailStore, marker: &str) -> (ConversationIdentity, HashSet<MessageIdentity>) {
    let m = the_stored(store, marker);
    let found: Vec<_> = partition(store).into_iter().filter(|(_, members)| members.contains(&m.identity)).collect();
    assert_eq!(found.len(), 1, "the message {marker:?} is in {} conversations, not one", found.len());
    found.into_iter().next().unwrap()
}

/// The identities of the messages holding each marker.
pub(crate) fn members_of(store: &MailStore, markers: &[&str]) -> HashSet<MessageIdentity> {
    markers.iter().map(|m| the_stored(store, m).identity).collect()
}

/// Every stored message is in exactly one conversation.
pub(crate) fn assert_every_message_in_one_conversation(store: &MailStore) {
    let all: HashSet<MessageIdentity> = store.messages().into_iter().map(|m| m.identity).collect();
    let in_some: HashSet<MessageIdentity> = partition(store).into_iter().flat_map(|(_, m)| m).collect();
    assert_eq!(in_some, all, "the conversations' members are not the stored messages, each in one conversation");
}

async fn synced(servers: &Servers, tag: &str) -> (Device, Persona) {
    let device = Device::new(tag, servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(&servers.one, USER_ONE, PROVIDER_ONE).sync().await;
    (device, persona)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm16_a_reply_and_a_reply_to_it_join_the_conversation_of_the_message_they_answer() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let r = "cm16-1-root@carol.test";
    let a = "cm16-1-a@carol.test";
    let b = "cm16-1-b@carol.test";
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 1 root", CAROL, CAROL_DOMAIN, r, None, &[], "Plans", ago(5)), ago(5));
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 1 a", CAROL, CAROL_DOMAIN, a, Some(r), &[r], "Re: Plans", ago(4)), ago(4));
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 1 b", CAROL, CAROL_DOMAIN, b, Some(a), &[r, a], "Re: Plans", ago(3)), ago(3));
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 1 single", DAN, DAN_DOMAIN, "cm16-1-alone@dan.test", None, &[], "Other", ago(3)), ago(3));
    let (_device, persona) = synced(&servers, "cm16-chain").await;
    let store = &persona.store;

    assert_eq!(store.messages().len(), 4, "precondition: the four messages are stored");
    assert_every_message_in_one_conversation(store);
    let (_, thread) = conversation_of(store, "cm16 1 root");
    assert_eq!(thread, members_of(store, &["cm16 1 root", "cm16 1 a", "cm16 1 b"]), "a reply, or a reply to it, is not in the conversation it answers");
    let (_, alone) = conversation_of(store, "cm16 1 single");
    assert_eq!(alone, members_of(store, &["cm16 1 single"]), "a message that answers nothing is not a conversation of its own");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm16_references_alone_join_a_reply() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let r = "cm16-2-root@carol.test";
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 2 root", CAROL, CAROL_DOMAIN, r, None, &[], "Report", ago(5)), ago(5));
    // No In-Reply-To: only References names the message it answers.
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 2 reply", CAROL, CAROL_DOMAIN, "cm16-2-reply@carol.test", None, &[r], "Re: Report", ago(4)), ago(4));
    let (_device, persona) = synced(&servers, "cm16-references").await;
    let store = &persona.store;
    let (_, thread) = conversation_of(store, "cm16 2 root");
    assert_eq!(thread, members_of(store, &["cm16 2 root", "cm16 2 reply"]), "a reply naming its parent in References only was not joined");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm16_in_reply_to_alone_joins_a_reply() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let r = "cm16-3-root@carol.test";
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 3 root", CAROL, CAROL_DOMAIN, r, None, &[], "Invoice", ago(5)), ago(5));
    // No References: only In-Reply-To names the message it answers.
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 3 reply", CAROL, CAROL_DOMAIN, "cm16-3-reply@carol.test", Some(r), &[], "Re: Invoice", ago(4)), ago(4));
    let (_device, persona) = synced(&servers, "cm16-in-reply-to").await;
    let store = &persona.store;
    let (_, thread) = conversation_of(store, "cm16 3 root");
    assert_eq!(thread, members_of(store, &["cm16 3 root", "cm16 3 reply"]), "a reply naming its parent in In-Reply-To only was not joined");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm16_a_reply_whose_parent_was_never_fetched_joins_by_an_earlier_reference() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let r = "cm16-4-root@carol.test";
    let missing = "cm16-4-missing@carol.test";
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 4 root", CAROL, CAROL_DOMAIN, r, None, &[], "Trip", ago(6)), ago(6));
    // Its parent was never delivered here: In-Reply-To names a message the store does not hold, and
    // References names the root before it.
    one.deliver(
        USER_ONE,
        "INBOX",
        &threaded("cm16 4 grandchild", CAROL, CAROL_DOMAIN, "cm16-4-grandchild@carol.test", Some(missing), &[r, missing], "Re: Trip", ago(4)),
        ago(4),
    );
    let (_device, persona) = synced(&servers, "cm16-missing-parent").await;
    let store = &persona.store;
    let (_, thread) = conversation_of(store, "cm16 4 root");
    assert_eq!(
        thread,
        members_of(store, &["cm16 4 root", "cm16 4 grandchild"]),
        "a reply whose parent was never fetched was not joined by the earlier entry of its References"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm16_conversations_are_never_threaded_by_subject() {
    let servers = Servers::start().await;
    let one = &servers.one;
    // Two strangers' messages with one subject, answering nothing.
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 5 carol", CAROL, CAROL_DOMAIN, "cm16-5-carol@carol.test", None, &[], "Re: Lunch", ago(5)), ago(5));
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 5 dan", DAN, DAN_DOMAIN, "cm16-5-dan@dan.test", None, &[], "Re: Lunch", ago(4)), ago(4));
    // One sender's two messages with one subject, the second not answering the first.
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 5 second from carol", CAROL, CAROL_DOMAIN, "cm16-5-again@carol.test", None, &[], "Re: Lunch", ago(3)), ago(3));
    // A reply under another subject altogether, answering Dan's.
    one.deliver(
        USER_ONE,
        "INBOX",
        &threaded("cm16 5 reply to dan", DAN, DAN_DOMAIN, "cm16-5-dan-reply@dan.test", Some("cm16-5-dan@dan.test"), &["cm16-5-dan@dan.test"], "Something else entirely", ago(2)),
        ago(2),
    );
    let (_device, persona) = synced(&servers, "cm16-subject").await;
    let store = &persona.store;

    assert_every_message_in_one_conversation(store);
    assert_eq!(conversation_of(store, "cm16 5 carol").1, members_of(store, &["cm16 5 carol"]), "messages were joined by their subject");
    assert_eq!(conversation_of(store, "cm16 5 second from carol").1, members_of(store, &["cm16 5 second from carol"]), "one sender's messages were joined by their subject");
    assert_eq!(
        conversation_of(store, "cm16 5 dan").1,
        members_of(store, &["cm16 5 dan", "cm16 5 reply to dan"]),
        "a reply under another subject was not joined by its references, or a message of the same subject was"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm16_two_messages_carrying_one_message_id_are_not_joined_by_it() {
    // A sender chooses its Message-ID: a stranger's message may carry the one another message
    // carries. Neither answers anything, so no In-Reply-To or References joins them.
    let servers = Servers::start().await;
    let one = &servers.one;
    let shared = "cm16-6-shared@carol.test";
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 6 carol", CAROL, CAROL_DOMAIN, shared, None, &[], "Contract", ago(5)), ago(5));
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 6 dan", DAN, DAN_DOMAIN, shared, None, &[], "Offer", ago(4)), ago(4));
    let (_device, persona) = synced(&servers, "cm16-message-id").await;
    let store = &persona.store;

    assert_eq!(store.messages().len(), 2, "precondition: two messages sharing a Message-ID are two messages (CM7)");
    assert_every_message_in_one_conversation(store);
    let (c_carol, carol) = conversation_of(store, "cm16 6 carol");
    let (c_dan, dan) = conversation_of(store, "cm16 6 dan");
    assert_eq!(carol, members_of(store, &["cm16 6 carol"]), "two messages were joined by the Message-ID their senders chose");
    assert_eq!(dan, members_of(store, &["cm16 6 dan"]), "two messages were joined by the Message-ID their senders chose");
    assert_ne!(c_carol, c_dan, "two conversations got one identity from the Message-ID their senders chose");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm16_her_sent_reply_and_a_reply_to_her_mail_sit_in_the_conversation() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let r = "cm16-7-root@carol.test";
    let mine = "cm16-7-mine@one.test";
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 7 root", CAROL, CAROL_DOMAIN, r, None, &[], "Visit", ago(6)), ago(6));
    // Her reply, sent from another mail client, held in the folder the server marks \Sent.
    one.deliver(USER_ONE, "Sent", &hers("cm16 7 mine", mine, Some(r), &[r], ago(5)), ago(5));
    // Carol answers her reply, filed by her elsewhere.
    one.deliver(
        USER_ONE,
        "Archive",
        &threaded("cm16 7 answer", CAROL, CAROL_DOMAIN, "cm16-7-answer@carol.test", Some(mine), &[r, mine], "Re: Visit", ago(4)),
        ago(4),
    );
    let (_device, persona) = synced(&servers, "cm16-sent").await;
    let store = &persona.store;

    assert_eq!(the_stored(store, "cm16 7 mine").sender, Sender::Hers, "precondition: her mail is known by the \\Sent folder (CM24)");
    assert_every_message_in_one_conversation(store);
    assert_eq!(
        conversation_of(store, "cm16 7 root").1,
        members_of(store, &["cm16 7 root", "cm16 7 mine", "cm16 7 answer"]),
        "her reply from the Sent folder, or a reply to it, is not in its conversation"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm16_a_reply_fetched_before_the_message_it_answers_is_joined_when_that_arrives() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let r = "cm16-8-root@carol.test";
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 8 reply", CAROL, CAROL_DOMAIN, "cm16-8-reply@carol.test", Some(r), &[r], "Re: Garden", ago(3)), ago(3));
    let device = Device::new("cm16-order", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account_verified_by(one, USER_ONE, PROVIDER_ONE);
    account.sync().await;
    assert_eq!(conversation_of(&persona.store, "cm16 8 reply").1.len(), 1, "precondition: the reply alone is a conversation of one");

    // The message it answers arrives after it (another client of hers filed it back).
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 8 root", CAROL, CAROL_DOMAIN, r, None, &[], "Garden", ago(5)), ago(1));
    account.sync().await;
    let store = &persona.store;
    assert_every_message_in_one_conversation(store);
    assert_eq!(
        conversation_of(store, "cm16 8 root").1,
        members_of(store, &["cm16 8 root", "cm16 8 reply"]),
        "a reply fetched before the message it answers was not joined when that arrived"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm16_conversations_are_kept_across_a_reopening() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let r = "cm16-9-root@carol.test";
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 9 root", CAROL, CAROL_DOMAIN, r, None, &[], "Books", ago(5)), ago(5));
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 9 reply", CAROL, CAROL_DOMAIN, "cm16-9-reply@carol.test", Some(r), &[r], "Re: Books", ago(4)), ago(4));
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 9 other", DAN, DAN_DOMAIN, "cm16-9-other@dan.test", None, &[], "Films", ago(4)), ago(4));
    let device = Device::new("cm16-reopen", &servers);
    let before = {
        let persona = device.persona(A, MAIL_KEY_A);
        persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
        let mut p = partition(&persona.store);
        p.sort_by_key(|(_, m)| m.len());
        assert_eq!(p.len(), 2, "precondition: two conversations");
        p
    };
    let store = MailStore::open(&device.base(), A, MAIL_KEY_A).expect("the store opens again");
    let mut after = partition(&store);
    after.sort_by_key(|(_, m)| m.len());
    assert_eq!(after.len(), before.len(), "the store opened again does not hold the conversations it held");
    for ((id_b, m_b), (id_a, m_a)) in before.iter().zip(after.iter()) {
        assert_eq!(m_a, m_b, "a conversation's members changed when the store was opened again");
        assert_eq!(id_a, id_b, "a conversation's identity changed when the store was opened again");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm16_a_loop_of_references_ends_and_makes_one_conversation() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let x = "cm16-10-x@carol.test";
    let y = "cm16-10-y@carol.test";
    let z = "cm16-10-z@carol.test";
    // Two messages naming each other, and a message naming itself.
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 10 x", CAROL, CAROL_DOMAIN, x, Some(y), &[y], "Loop", ago(4)), ago(4));
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 10 y", CAROL, CAROL_DOMAIN, y, Some(x), &[x, y], "Loop", ago(3)), ago(3));
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 10 z", DAN, DAN_DOMAIN, z, Some(z), &[z], "Self", ago(3)), ago(3));
    // `synced` bounds the sync: a loop that does not end fails here.
    let (_device, persona) = synced(&servers, "cm16-loop").await;
    let store = &persona.store;
    assert_every_message_in_one_conversation(store);
    assert_eq!(conversation_of(store, "cm16 10 x").1, members_of(store, &["cm16 10 x", "cm16 10 y"]), "two messages naming each other are not one conversation");
    assert_eq!(conversation_of(store, "cm16 10 z").1, members_of(store, &["cm16 10 z"]), "a message naming itself is not a conversation of its own");
}

/// The same mail as [`threaded`], but carrying no verdict of the provider: its sender is « not
/// verified » (CM24).
pub(crate) fn unverified(marker: &str, from: &str, message_id: &str, in_reply_to: Option<&str>, references: &[&str], date: DateTime<Utc>) -> Vec<u8> {
    let full = threaded(marker, from, "unused.test", message_id, in_reply_to, references, "Not recognized", date);
    let text = String::from_utf8(full).unwrap();
    // Drop the provider's header field (its first line and its folded continuation lines).
    let mut lines = text.split("\r\n").peekable();
    lines.next();
    while lines.peek().is_some_and(|l| l.starts_with('\t') || l.starts_with(' ')) {
        lines.next();
    }
    lines.collect::<Vec<_>>().join("\r\n").into_bytes()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm16_a_sender_not_verified_is_threaded_only_with_others_not_verified() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let r = "cm16-11-root@carol.test";
    let x = "cm16-11-claim@mallory.test";
    one.deliver(USER_ONE, "INBOX", &threaded("cm16 11 root", CAROL, CAROL_DOMAIN, r, None, &[], "Bank details", ago(6)), ago(6));
    // Not verified, naming Carol's message as the one it answers.
    one.deliver(USER_ONE, "INBOX", &unverified("cm16 11 claim", "Carol <carol@carol.test>", x, Some(r), &[r], ago(5)), ago(5));
    // Another not verified, answering the first.
    one.deliver(USER_ONE, "INBOX", &unverified("cm16 11 follow", "Mallory <m@mallory.test>", "cm16-11-follow@mallory.test", Some(x), &[r, x], ago(4)), ago(4));
    // Carol's own reply, naming the message not verified among its references.
    one.deliver(
        USER_ONE,
        "INBOX",
        &threaded("cm16 11 carol reply", CAROL, CAROL_DOMAIN, "cm16-11-carol-reply@carol.test", Some(x), &[r, x], "Re: Bank details", ago(3)),
        ago(3),
    );
    let (_device, persona) = synced(&servers, "cm16-not-verified").await;
    let store = &persona.store;

    assert!(matches!(the_stored(store, "cm16 11 claim").sender, Sender::NotVerified { .. }), "precondition: the claim is not verified");
    assert!(matches!(the_stored(store, "cm16 11 root").sender, Sender::Contact(_)), "precondition: Carol is verified");
    assert_every_message_in_one_conversation(store);
    assert_eq!(
        conversation_of(store, "cm16 11 root").1,
        members_of(store, &["cm16 11 root", "cm16 11 carol reply"]),
        "a message whose sender was not verified was threaded into a contact's conversation"
    );
    assert_eq!(
        conversation_of(store, "cm16 11 claim").1,
        members_of(store, &["cm16 11 claim", "cm16 11 follow"]),
        "two messages not verified that answer each other are not one conversation"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm16_a_conversation_is_one_within_a_persona_whatever_account_its_messages_came_from() {
    let servers = Servers::start().await;
    let r = "cm16-12-root@carol.test";
    let root = threaded("cm16 12 root", CAROL, CAROL_DOMAIN, r, None, &[], "Concert", ago(6));
    // The same message received on both accounts.
    servers.one.deliver(USER_ONE, "INBOX", &root, ago(6));
    servers.two.deliver(USER_TWO, "INBOX", &root, ago(6));
    // Her reply, sent from her second account, held in its \Sent folder.
    servers.two.deliver(USER_TWO, "Sent", &hers("cm16 12 from two", "cm16-12-mine@two.test", Some(r), &[r], ago(5)), ago(5));
    let device = Device::new("cm16-accounts", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut one = persona.account_verified_by(&servers.one, USER_ONE, PROVIDER_ONE);
    let mut two = persona.account_verified_by(&servers.two, USER_TWO, PROVIDER_ONE);
    one.sync().await;
    two.sync().await;
    let store = &persona.store;

    let copies = stored_with(store, "cm16 12 root");
    assert_eq!(copies.len(), 2, "precondition: one message received on both accounts is two messages (CM7)");
    let accounts: HashSet<String> = copies.iter().map(|m| format!("{:?}", m.account)).collect();
    assert_eq!(accounts, HashSet::from([format!("{:?}", one.id), format!("{:?}", two.id)]), "the two copies are not each under its account");
    assert_every_message_in_one_conversation(store);
    let (_, thread) = conversation_of(store, "cm16 12 from two");
    let mut want: HashSet<_> = copies.iter().map(|m| m.identity.clone()).collect();
    want.insert(the_stored(store, "cm16 12 from two").identity);
    assert_eq!(thread, want, "the conversation is not one across her accounts, holding both copies and her reply from the second");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm16_two_personas_share_no_conversation_nor_contact() {
    let servers = Servers::start().await;
    let r = "cm16-13-root@carol.test";
    servers.one.deliver(USER_ONE, "INBOX", &threaded("cm16 13 root", CAROL, CAROL_DOMAIN, r, None, &[], "Party", ago(5)), ago(5));
    servers.one.deliver(USER_ONE, "INBOX", &threaded("cm16 13 reply", CAROL, CAROL_DOMAIN, "cm16-13-reply@carol.test", Some(r), &[r], "Re: Party", ago(4)), ago(4));
    let device = Device::new("cm16-personas", &servers);
    let a = device.persona(A, MAIL_KEY_A);
    let b = device.persona(B, MAIL_KEY_B);
    a.account_verified_by(&servers.one, USER_ONE, PROVIDER_ONE).sync().await;
    b.account_verified_by(&servers.one, USER_ONE, PROVIDER_ONE).sync().await;

    let (c_a, m_a) = conversation_of(&a.store, "cm16 13 root");
    let (c_b, m_b) = conversation_of(&b.store, "cm16 13 root");
    assert_eq!((m_a.len(), m_b.len()), (2, 2), "precondition: each persona threads the exchange");
    assert_ne!(c_a, c_b, "two personas share a conversation's identity");
    assert!(m_a.is_disjoint(&m_b), "two personas' conversations name the same messages");
    assert_eq!(partition(&a.store).len(), 1, "her persona holds the other persona's conversation");
    let ca: HashSet<_> = a.store.contacts().into_iter().map(|c| c.identity).collect();
    let cb: HashSet<_> = b.store.contacts().into_iter().map(|c| c.identity).collect();
    assert!(ca.is_disjoint(&cb), "two personas share a contact");
}
