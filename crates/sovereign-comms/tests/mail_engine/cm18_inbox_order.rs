//! **CM18 — The inbox is ordered by how often the person acts, with favourites** (D3, P2).
//!
//! « The count is of deliberate acts only: messages sent (from the Sent folder) and documents linked
//! to the contact. It runs over a sliding 30-day window whose start is shown. Opening a message
//! counts for nothing. **Favourites come first,** ordered among themselves by their acts, then every
//! other contact by its acts; being a favourite is a place, not an act counted, so a favourite stays
//! in view however rare. Decided by the project owner (2026-11-28). **The order, the count and the
//! filing are computed in the crate the shell links,** tested without a window (D16), and the inbox
//! only draws them. » « Every contact stub is an entry, those with neither an act in the window nor
//! a favourite after the others, so a correspondent never disappears from the inbox. » (spec ch. 13,
//! C-COMMS, at v2.0.213) P2 (ch. 01): « favourites come first, as a place rather than an act counted
//! (the project owner, 2026-11-28) […] Opening a message does not count, since that would be an
//! engagement loop. » CM24: a message from a sender not verified « is not shown among a contact's
//! messages, not counted for the inbox's order (CM18) […] and makes no contact stub of its address »;
//! « Her drafts are hers too, and count for nothing. »
//!
//! **What changed on 2026-11-28** (the project owner's decision, spec v2.0.213): until then a
//! favourite stood among the contacts with acts, by its count, and only before those with none; it
//! now stands first, whatever its count. This file held the earlier rule's one reading (a favourite
//! before every entry with no favourite and no act); it now holds the new one, below.
//!
//! **How the tests read it:**
//! - the inbox is `MailStore::inbox(additions, now)`: its entries in order, each with its contact,
//!   its address, its count and whether it is a favourite, and the window's start. `now` is given, so
//!   that the window can be slid without waiting;
//! - « messages sent » to a contact: her mail held in the folder the server marks `\Sent` whose `To`
//!   names the contact's address, compared as CM14 normalises an address (the domain in lower case).
//!   A message counts in the window by the date her server received it (CM25's date); the tests give
//!   it the same `Date` header, so they do not read which of the two the code takes;
//! - « documents linked to the contact »: her gesture, `MailAdditions::link_document`, dated by the
//!   time she made it; one document linked once counts once;
//! - « a sliding 30-day window whose start is shown »: the inbox says its start, 30 days before `now`
//!   (a day's grain allowed: after `now` less 31 days, not after `now` less 30 days). An act before
//!   the start counts for nothing; the same acts, `now` moved on, count less;
//! - « opening a message counts for nothing »: mail the server marks `\Seen` (read elsewhere, or by
//!   her) and mail received from a contact add nothing to its count;
//! - « favourites come first »: every entry that is a favourite comes before every entry that is
//!   not, whatever their counts: a favourite with no act in the window comes before a contact with
//!   many; still so when the window has slid past every act;
//! - « ordered among themselves by their acts », « then every other contact by its acts »: among the
//!   favourites, and among the others, an entry with more acts comes before one with fewer. The order
//!   of two entries of the same kind with the same count is not read;
//! - « being a favourite is a place, not an act counted »: a favourite's count is its messages sent
//!   and documents linked in the window, nothing more, and is the same before and after she makes it
//!   a favourite or takes it out; taken out, it goes back among the others by that count;
//! - « every contact stub is an entry »: a contact with no act and no favourite is listed, after
//!   every entry that is a favourite or has an act;
//! - every entry is a contact stub of the store (a verified sender's, CM14, CM24): an address only a
//!   sender not verified claims is never an entry.

use std::sync::Arc;

use chrono::{Duration, Utc};
use sovereign_comms::mail::{Inbox, MailStore};
use sovereign_db::GraphDB;

use crate::l4b_support::*;
use crate::support::*;

fn window_is_thirty_days_before(inbox: &Inbox, now: chrono::DateTime<Utc>) {
    assert!(
        inbox.window_start > now - Duration::days(31) && inbox.window_start <= now - Duration::days(30),
        "the window's start is not 30 days before now: start {}, now {now}",
        inbox.window_start
    );
}

/// Every entry is one of the store's contact stubs, under its own address.
fn entries_are_stubs(store: &MailStore, inbox: &Inbox) {
    let stubs = store.contacts();
    for e in &inbox.entries {
        assert!(
            stubs.iter().any(|s| s.identity == e.contact && s.address == e.address),
            "an inbox entry is not a contact stub of the store: {}",
            e.address
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm18_the_count_is_of_messages_she_sent_and_documents_she_linked_within_the_window() {
    let servers = Servers::start().await;
    let one = &servers.one;
    one.add_mailbox(USER_ONE, "Drafts", Some("\\Drafts"), 1805);
    let device = Device::new("cm18-count", &servers);

    // Each correspondent wrote to her, which makes its stub.
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm18 count carol wrote", "Hello", ago(10)), ago(10));
    one.deliver(USER_ONE, "INBOX", &from(ERIN, "cm18 count erin wrote", "Hello", ago(8)), ago(8));
    for i in 1..=5 {
        one.deliver_with_flags(USER_ONE, "INBOX", &from(DAVE, &format!("cm18 count dave wrote {i}"), "News", ago(i)), ago(i), &["\\Seen"]);
    }
    // She wrote to Carol twice in the window, once with the domain in capitals; a draft to her
    // counts for nothing.
    one.deliver_with_flags(USER_ONE, "Sent", &sent_to("cm18 count to carol one", "Carol <carol@carol.test>", None, ago(3)), ago(3), &["\\Seen"]);
    one.deliver_with_flags(USER_ONE, "Sent", &sent_to("cm18 count to carol two", "carol@CAROL.test", None, ago(12)), ago(12), &["\\Seen"]);
    one.deliver_with_flags(USER_ONE, "Drafts", &sent_to("cm18 count draft to carol", "carol@carol.test", None, ago(2)), ago(2), &["\\Draft"]);

    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account_verified_by(one, USER_ONE, PROVIDER_ONE);
    account.sync().await;
    // A message she sent before the window, fetched by a later sync (above the cursor, whatever its
    // date, CM6), counts for nothing.
    one.deliver_with_flags(USER_ONE, "Sent", &sent_to("cm18 count to carol long ago", "carol@carol.test", None, ago(45)), ago(45), &["\\Seen"]);
    account.sync().await;
    assert_eq!(the_stored(&persona.store, "cm18 count to carol long ago").folders.len(), 1, "precondition: the old message is fetched");

    let additions = additions_over(persona.db.clone());
    let (carol, dave, erin) = (contact(&persona.store, CAROL.2), contact(&persona.store, DAVE.2), contact(&persona.store, ERIN.2));
    let now = Utc::now();
    additions.link_document(&erin, "document-linked-in-the-window", now - Duration::days(2)).await.expect("she links a document");
    additions.link_document(&erin, "document-linked-before-the-window", now - Duration::days(40)).await.expect("she links a document");

    let inbox = persona.store.inbox(&read(&additions).await, now);
    window_is_thirty_days_before(&inbox, now);
    entries_are_stubs(&persona.store, &inbox);
    let acts = |c, who: &str| entry(&inbox, c).unwrap_or_else(|| panic!("{who} is not among the inbox's entries: {:?}", addresses(&inbox))).acts;
    assert_eq!(acts(&carol, "Carol"), 2, "Carol's count is the two messages she sent her in the window: {:?}", addresses(&inbox));
    assert_eq!(acts(&erin, "Erin"), 1, "Erin's count is the one document linked in the window: {:?}", addresses(&inbox));
    if let Some(e) = entry(&inbox, &dave) {
        assert_eq!(e.acts, 0, "mail received and opened counts for nothing: {:?}", addresses(&inbox));
        assert!(place(&inbox, &erin, "Erin") < place(&inbox, &dave, "Dave"), "more acts come first: {:?}", addresses(&inbox));
    }
    assert!(place(&inbox, &carol, "Carol") < place(&inbox, &erin, "Erin"), "more acts come first: {:?}", addresses(&inbox));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm18_the_window_slides_and_says_where_it_starts() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm18-slides", &servers);
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm18 slides carol wrote", "Hello", ago(26)), ago(26));
    one.deliver(USER_ONE, "INBOX", &from(ERIN, "cm18 slides erin wrote", "Hello", ago(26)), ago(26));
    one.deliver_with_flags(USER_ONE, "Sent", &sent_to("cm18 slides to carol early", "carol@carol.test", None, ago(25)), ago(25), &["\\Seen"]);
    one.deliver_with_flags(USER_ONE, "Sent", &sent_to("cm18 slides to carol late", "carol@carol.test", None, ago(2)), ago(2), &["\\Seen"]);

    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    let additions = additions_over(persona.db.clone());
    let (carol, erin) = (contact(&persona.store, CAROL.2), contact(&persona.store, ERIN.2));
    let now = Utc::now();
    additions.link_document(&erin, "document-early", now - Duration::days(25)).await.expect("she links a document");
    additions.link_document(&erin, "document-late", now - Duration::days(1)).await.expect("she links a document");
    let mine = read(&additions).await;

    let today = persona.store.inbox(&mine, now);
    window_is_thirty_days_before(&today, now);
    assert_eq!(entry(&today, &carol).map(|e| e.acts), Some(2), "today, both messages to Carol are in the window: {:?}", addresses(&today));
    assert_eq!(entry(&today, &erin).map(|e| e.acts), Some(2), "today, both documents linked to Erin are in the window: {:?}", addresses(&today));

    let later = now + Duration::days(10);
    let in_ten_days = persona.store.inbox(&mine, later);
    window_is_thirty_days_before(&in_ten_days, later);
    assert_eq!(entry(&in_ten_days, &carol).map(|e| e.acts), Some(1), "ten days later, the early message to Carol left the window: {:?}", addresses(&in_ten_days));
    assert_eq!(entry(&in_ten_days, &erin).map(|e| e.acts), Some(1), "ten days later, the early document left the window: {:?}", addresses(&in_ten_days));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm18_opening_a_message_counts_for_nothing() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm18-opening", &servers);
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm18 opening carol wrote", "Hello", ago(9)), ago(9));
    one.deliver_with_flags(USER_ONE, "Sent", &sent_to("cm18 opening to carol", "carol@carol.test", None, ago(4)), ago(4), &["\\Seen"]);
    let mut uids = Vec::new();
    for i in 1..=6 {
        uids.push(one.deliver(USER_ONE, "INBOX", &from(DAVE, &format!("cm18 opening dave wrote {i}"), "News", ago(i)), ago(i)));
    }

    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account_verified_by(one, USER_ONE, PROVIDER_ONE);
    account.sync().await;
    let additions = additions_over(persona.db.clone());
    let (carol, dave) = (contact(&persona.store, CAROL.2), contact(&persona.store, DAVE.2));
    let before = persona.store.inbox(&read(&additions).await, Utc::now());

    // She opens every one of Dave's messages (here in another client of hers: the server marks them
    // read, and the next sync reads the mark).
    for uid in uids {
        one.set_flags_elsewhere(USER_ONE, "INBOX", uid, &["\\Seen"]);
    }
    account.sync().await;
    assert!(the_stored(&persona.store, "cm18 opening dave wrote 1").read_on_server, "precondition: the opening is read at the sync");
    let after = persona.store.inbox(&read(&additions).await, Utc::now());

    for (inbox, when) in [(&before, "before she opened them"), (&after, "after she opened them")] {
        if let Some(e) = entry(inbox, &dave) {
            assert_eq!(e.acts, 0, "{when}: Dave's six messages received count for nothing: {:?}", addresses(inbox));
            assert!(place(inbox, &carol, "Carol") < place(inbox, &dave, "Dave"), "{when}: one message sent outranks any number received or opened: {:?}", addresses(inbox));
        }
        assert_eq!(entry(inbox, &carol).map(|e| e.acts), Some(1), "{when}: Carol's count is the one message she sent: {:?}", addresses(inbox));
    }
}

/// Two more correspondents her first provider verified, for the favourites' order.
const FRANK: (&str, &str, &str) = ("Frank <frank@frank.test>", "frank.test", "frank@frank.test");
const GRACE: (&str, &str, &str) = ("Grace <grace@grace.test>", "grace.test", "grace@grace.test");

/// Every favourite before every entry that is not one.
fn favourites_first(inbox: &Inbox, when: &str) {
    let last_favourite = inbox.entries.iter().rposition(|e| e.favourite);
    let first_other = inbox.entries.iter().position(|e| !e.favourite);
    if let (Some(f), Some(o)) = (last_favourite, first_other) {
        assert!(f < o, "{when}: a favourite comes after an entry that is no favourite: {:?}", addresses(inbox));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm18_favourites_come_first_however_rare_ordered_among_themselves_by_their_acts() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm18-favourites-first", &servers);
    // Each correspondent wrote to her, which makes its stub.
    for (who, tag) in [(CAROL, "carol"), (DAVE, "dave"), (ERIN, "erin"), (FRANK, "frank"), (GRACE, "grace")] {
        one.deliver(USER_ONE, "INBOX", &from(who, &format!("cm18 first {tag} wrote"), "Hello", ago(20)), ago(20));
    }
    // She wrote to Carol three times, to Frank twice, to Dave once; to Erin and Grace never.
    for i in 1..=3 {
        one.deliver_with_flags(USER_ONE, "Sent", &sent_to(&format!("cm18 first to carol {i}"), CAROL.0, None, ago(i)), ago(i), &["\\Seen"]);
    }
    for i in 1..=2 {
        one.deliver_with_flags(USER_ONE, "Sent", &sent_to(&format!("cm18 first to frank {i}"), FRANK.0, None, ago(i + 3)), ago(i + 3), &["\\Seen"]);
    }
    one.deliver_with_flags(USER_ONE, "Sent", &sent_to("cm18 first to dave", DAVE.0, None, ago(6)), ago(6), &["\\Seen"]);

    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    let additions = additions_over(persona.db.clone());
    let (carol, dave, erin, frank, grace) = (
        contact(&persona.store, CAROL.2),
        contact(&persona.store, DAVE.2),
        contact(&persona.store, ERIN.2),
        contact(&persona.store, FRANK.2),
        contact(&persona.store, GRACE.2),
    );
    let now = Utc::now();
    let counts_before = persona.store.inbox(&read(&additions).await, now);
    let count = |inbox: &Inbox, c, who: &str| entry(inbox, c).unwrap_or_else(|| panic!("{who} is not among the inbox's entries: {:?}", addresses(inbox))).acts;
    assert_eq!(
        (count(&counts_before, &carol, "Carol"), count(&counts_before, &frank, "Frank"), count(&counts_before, &dave, "Dave"), count(&counts_before, &erin, "Erin")),
        (3, 2, 1, 0),
        "precondition: the counts of the messages she sent: {:?}",
        addresses(&counts_before)
    );

    // She makes Erin (no act) and Frank (two) her favourites.
    additions.set_favourite(&erin, true).await.expect("she makes Erin a favourite");
    additions.set_favourite(&frank, true).await.expect("she makes Frank a favourite");
    let inbox = persona.store.inbox(&read(&additions).await, now);
    entries_are_stubs(&persona.store, &inbox);
    for (c, who, fav) in [(&carol, "Carol", false), (&dave, "Dave", false), (&erin, "Erin", true), (&frank, "Frank", true), (&grace, "Grace", false)] {
        let e = entry(&inbox, c).unwrap_or_else(|| panic!("every contact stub is an entry, {who} is not: {:?}", addresses(&inbox)));
        assert_eq!(e.favourite, fav, "the inbox says {who} {} a favourite: {:?}", if fav { "is not" } else { "is" }, addresses(&inbox));
    }
    // Being a favourite is a place, not an act counted.
    assert_eq!(count(&inbox, &erin, "Erin"), 0, "being a favourite adds nothing to Erin's count: {:?}", addresses(&inbox));
    assert_eq!(count(&inbox, &frank, "Frank"), 2, "being a favourite adds nothing to Frank's count: {:?}", addresses(&inbox));
    assert_eq!(count(&inbox, &carol, "Carol"), 3, "Carol's count is unchanged by the others' favourites: {:?}", addresses(&inbox));
    // Favourites first, whatever the counts; among themselves by their acts.
    favourites_first(&inbox, "today");
    assert!(
        place(&inbox, &erin, "Erin") < place(&inbox, &carol, "Carol"),
        "a favourite with no act comes before a contact with three: {:?}",
        addresses(&inbox)
    );
    assert!(place(&inbox, &frank, "Frank") < place(&inbox, &erin, "Erin"), "among the favourites, more acts come first: {:?}", addresses(&inbox));
    // Then every other contact by its acts; a contact with neither after the others.
    assert!(place(&inbox, &carol, "Carol") < place(&inbox, &dave, "Dave"), "among the others, more acts come first: {:?}", addresses(&inbox));
    assert!(place(&inbox, &dave, "Dave") < place(&inbox, &grace, "Grace"), "a contact with no act and no favourite comes after the others: {:?}", addresses(&inbox));

    // Two months later, nothing of anyone's is in the window: the favourites still come first.
    let later = now + Duration::days(60);
    let inbox = persona.store.inbox(&read(&additions).await, later);
    for e in &inbox.entries {
        assert_eq!(e.acts, 0, "two months later, no act is in the window: {:?}", addresses(&inbox));
    }
    favourites_first(&inbox, "two months later");
    for (c, who) in [(&erin, "Erin"), (&frank, "Frank")] {
        assert!(entry(&inbox, c).is_some_and(|e| e.favourite), "two months later, {who} is in view as a favourite: {:?}", addresses(&inbox));
    }

    // She takes Frank out of her favourites: he goes back among the others, by his count.
    additions.set_favourite(&frank, false).await.expect("she takes Frank out of her favourites");
    let inbox = persona.store.inbox(&read(&additions).await, now);
    let f = entry(&inbox, &frank).unwrap_or_else(|| panic!("Frank is still an entry: {:?}", addresses(&inbox)));
    assert!(!f.favourite, "Frank is still said a favourite after she took him out: {:?}", addresses(&inbox));
    assert_eq!(f.acts, 2, "Frank's count is the same out of her favourites: {:?}", addresses(&inbox));
    favourites_first(&inbox, "after she took Frank out");
    assert!(place(&inbox, &erin, "Erin") < place(&inbox, &carol, "Carol"), "Erin, still a favourite, still comes first: {:?}", addresses(&inbox));
    assert!(
        place(&inbox, &carol, "Carol") < place(&inbox, &frank, "Frank") && place(&inbox, &frank, "Frank") < place(&inbox, &dave, "Dave"),
        "out of her favourites, Frank stands among the others by his count, between three and one: {:?}",
        addresses(&inbox)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_a_sender_not_verified_is_never_an_inbox_entry_nor_counted_for_a_contact() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm18-not-verified", &servers);
    one.deliver(USER_ONE, "INBOX", &from(CAROL, "cm18 nv carol wrote", "Hello", ago(9)), ago(9));
    for i in 1..=3 {
        one.deliver(USER_ONE, "INBOX", &received(&format!("cm18 nv mallory {i}"), "Mallory <mallory@mallory.test>", &[], ago(i)), ago(i));
    }
    // A sender nobody verified, claiming Carol's address.
    one.deliver(USER_ONE, "INBOX", &received("cm18 nv claims carol", "Carol <carol@carol.test>", &[], ago(1)), ago(1));
    one.deliver_with_flags(USER_ONE, "Sent", &sent_to("cm18 nv to carol", "carol@carol.test", None, ago(3)), ago(3), &["\\Seen"]);

    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    let additions = additions_over(persona.db.clone() as Arc<dyn GraphDB>);
    let carol = contact(&persona.store, CAROL.2);
    let inbox = persona.store.inbox(&read(&additions).await, Utc::now());
    entries_are_stubs(&persona.store, &inbox);
    assert!(
        !inbox.entries.iter().any(|e| e.address.contains("mallory")),
        "a sender not verified is an inbox entry: {:?}",
        addresses(&inbox)
    );
    assert_eq!(
        inbox.entries.iter().filter(|e| e.address == CAROL.2).count(),
        1,
        "Carol's address is not one entry, her contact's: {:?}",
        addresses(&inbox)
    );
    assert_eq!(entry(&inbox, &carol).map(|e| e.acts), Some(1), "Carol's count is the one message she sent her: {:?}", addresses(&inbox));
}
