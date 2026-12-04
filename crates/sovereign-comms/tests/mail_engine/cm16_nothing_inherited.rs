//! **CM16 — Nothing is inherited through threading.**
//!
//! « Conversations are threaded by `In-Reply-To` and `References`, never by subject. They are a
//! sender's claims, so the threading is for display: nothing (a filing, a promotion, a favourite) is
//! inherited through it. » (spec ch. 13, C-COMMS)
//!
//! **How the tests read it:** a message in a conversation takes nothing from the others in it. A
//! rule for Carol does not file Dave's reply in Carol's conversation; a message filed alone does not
//! file the replies to it; Carol a favourite does not make Dave, who wrote in her conversation, a
//! favourite; what counts for Carol's order (a message she sent Carol, a document she linked to
//! Carol) counts nothing for Dave, though it is in the same conversation as his mail. Each test first
//! checks that the messages are in one conversation, so that what is held is about threading.
//!
//! **Not here:** promotions (CM12) are built in a later step, with her gestures; « nothing is
//! inherited » holds for them then.

use chrono::Utc;

use crate::cm16_threads::{conversation_of, threaded};
use crate::l4b_support::*;
use crate::support::*;

/// Carol's mail, Dave's reply to it, Carol's reply to Dave, and her own reply to Carol, all in one
/// conversation. Returns the persona after one sync.
async fn one_conversation(servers: &Servers, device: &Device, tag: &str) -> Persona {
    let one = &servers.one;
    let root = format!("{tag}-root@carol.test");
    let dave = format!("{tag}-dave@dave.test");
    let carol_again = format!("{tag}-carol-again@carol.test");
    one.deliver(USER_ONE, "INBOX", &threaded(&format!("{tag} root"), CAROL.0, CAROL.1, &root, None, &[], "Plans", ago(6)), ago(6));
    one.deliver(USER_ONE, "INBOX", &threaded(&format!("{tag} dave replies"), DAVE.0, DAVE.1, &dave, Some(&root), &[&root], "Re: Plans", ago(5)), ago(5));
    one.deliver(
        USER_ONE,
        "INBOX",
        &threaded(&format!("{tag} carol again"), CAROL.0, CAROL.1, &carol_again, Some(&dave), &[&root, &dave], "Re: Plans", ago(4)),
        ago(4),
    );
    one.deliver_with_flags(USER_ONE, "Sent", &sent_to(&format!("{tag} she replies"), "carol@carol.test", Some(&root), ago(3)), ago(3), &["\\Seen"]);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    let (_, members) = conversation_of(&persona.store, &format!("{tag} root"));
    for m in ["dave replies", "carol again", "she replies"] {
        assert!(members.contains(&message(&persona.store, &format!("{tag} {m}"))), "precondition: {m} is in Carol's conversation");
    }
    persona
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm16_a_rule_for_a_contact_is_not_inherited_by_another_contacts_reply_in_its_conversation() {
    let servers = Servers::start().await;
    let device = Device::new("cm16-rule", &servers);
    let persona = one_conversation(&servers, &device, "cm16 rule").await;
    let letters = thread(persona.db.as_ref(), "Letters").await;
    let additions = additions_over(persona.db.clone());
    additions.file_contact(&contact(&persona.store, CAROL.2), &letters).await.expect("she files Carol's mail");

    let mine = read(&additions).await;
    let store = &persona.store;
    assert_eq!(store.filed(&mine, &message(store, "cm16 rule root")), Some(letters), "precondition: the rule files Carol's mail");
    assert_eq!(store.filed(&mine, &message(store, "cm16 rule dave replies")), None, "Dave's reply is filed by Carol's rule, through the conversation");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm16_a_message_filed_alone_does_not_file_the_replies_in_its_conversation() {
    let servers = Servers::start().await;
    let device = Device::new("cm16-one", &servers);
    let persona = one_conversation(&servers, &device, "cm16 one").await;
    let plans = thread(persona.db.as_ref(), "Plans").await;
    let additions = additions_over(persona.db.clone());
    additions.file_message(&message(&persona.store, "cm16 one root"), &plans).await.expect("she files the first message");

    let mine = read(&additions).await;
    let store = &persona.store;
    assert_eq!(store.filed(&mine, &message(store, "cm16 one root")), Some(plans), "precondition: the message she filed is filed");
    for m in ["dave replies", "carol again", "she replies"] {
        assert_eq!(store.filed(&mine, &message(store, &format!("cm16 one {m}"))), None, "{m} is filed through the conversation of a message she filed alone");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm16_a_favourite_and_what_counts_for_a_contact_are_not_inherited_through_its_conversation() {
    let servers = Servers::start().await;
    let device = Device::new("cm16-favourite", &servers);
    let persona = one_conversation(&servers, &device, "cm16 fav").await;
    let additions = additions_over(persona.db.clone());
    let (carol, dave) = (contact(&persona.store, CAROL.2), contact(&persona.store, DAVE.2));
    additions.set_favourite(&carol, true).await.expect("she makes Carol a favourite");
    additions.link_document(&carol, "document-about-the-plans", Utc::now()).await.expect("she links a document to Carol");

    let mine = read(&additions).await;
    assert!(!mine.is_favourite(&dave), "Dave is a favourite through Carol's conversation");
    let inbox = persona.store.inbox(&mine, Utc::now());
    assert!(entry(&inbox, &carol).is_some_and(|e| e.favourite), "precondition: Carol is a favourite: {:?}", addresses(&inbox));
    if let Some(d) = entry(&inbox, &dave) {
        assert!(!d.favourite, "Dave is said a favourite through Carol's conversation: {:?}", addresses(&inbox));
        assert_eq!(d.acts, 0, "what she did for Carol counts for Dave through the conversation: {:?}", addresses(&inbox));
    }
}
