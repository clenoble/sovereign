//! CM8b: « One fetch brings at most 1,000 new messages per folder, the oldest first by their UIDs;
//! the cursor stands after the last one, and the next fetch goes on from there, so none is skipped
//! and none is fetched twice. »
//!
//! Its test: « 1,500 new messages in a folder, of which a fetch keeps 1,000 [...], the next keeps the
//! 500 left, none twice and none skipped ». What the inbox says of it (« says more is waiting ») is
//! held through the engine's report in `../mail_sync_bound_reports/`, and in the shell.
//!
//! Held twice: in a folder with a cursor already (a later fetch), and at a folder's first fetch,
//! where CM6 put the cursor at `UIDNEXT` less one and CM8b puts it after the 1,000th.
//!
//! v2.0.270: « messages too large count among them, since each is met », and « A first sync that
//! stops at its 1,000th is not over: the next fetch goes on with the same month (counted from the day
//! that first sync began), above the cursor, and only when nothing of that month is left does the
//! cursor move to the highest UID the folder holds, as CM6 says of a first sync's end. So CM6's rule
//! holds: where the server announces `UIDNEXT`, no message older than the month is fetched. » Its
//! test: « a first sync stopped at its 1,000th whose next fetch brings the month's rest and no older
//! message above the cursor ». « Counted from the day that first sync began » is not held apart: the
//! test cannot move the clock, and its fetches run the same day.
//!
//! **Readings:** « fetched » is a message's bytes served (a body section, as CM6's tests read it);
//! « the oldest first by their UIDs » is held with dates running the other way (the lowest UID the
//! most recent), so that an engine choosing by date fails; « the cursor stands after the last one »
//! is the cursor's `last_uid` equal to the UID of the 1,000th.

use std::collections::{BTreeMap, BTreeSet};

use crate::bound_support::*;
use crate::support::*;

const COUNT: usize = 1_500;

fn marker(i: usize) -> String {
    format!("cm8b fifteen hundred #{i:05}#")
}

/// The indices of the 1,500 the store holds, each read from its original's subject.
fn stored_indices(persona: &Persona) -> BTreeSet<usize> {
    stored_indices_of(persona, "cm8b fifteen hundred #")
}

/// The indices of the messages whose subject is `prefix` and five digits, the store holds.
fn stored_indices_of(persona: &Persona, prefix: &str) -> BTreeSet<usize> {
    let tag = format!("Subject: {prefix}").into_bytes();
    let tag = tag.as_slice();
    let mut out = BTreeSet::new();
    for m in persona.store.messages() {
        let raw = original(&persona.store, &m);
        if let Some(p) = raw.windows(tag.len()).position(|w| w == tag) {
            let digits = &raw[p + tag.len()..p + tag.len() + 5];
            out.insert(std::str::from_utf8(digits).unwrap().parse::<usize>().unwrap());
        }
    }
    out
}

/// Delivers the 1,500 into INBOX, the first the most recent; returns each one's UID by its index.
fn deliver_1500(servers: &Servers) -> Vec<u32> {
    let mails = (0..COUNT)
        .map(|i| {
            // Within the month, the lowest UID the most recent: « oldest » is by UID, not by date.
            let date = ago(1) - chrono::Duration::minutes(i as i64);
            (small(&marker(i), date), date, None)
        })
        .collect();
    servers.one.deliver_many(USER_ONE, "INBOX", mails)
}

/// Each UID's whole bodies served since `from`, counted.
fn bodies_by_uid(servers: &Servers, from: usize) -> BTreeMap<u32, usize> {
    let mut out = BTreeMap::new();
    for s in servers.one.served_light_since(from) {
        if s.mailbox == "INBOX" && !s.section.contains('<') {
            *out.entry(s.uid).or_insert(0) += 1;
        }
    }
    out
}

async fn a_folder_with_1500_new(tag: &str, earlier: bool) {
    let servers = Servers::start().await;
    let device = Device::new(tag, &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    let mut known = 0;
    if earlier {
        servers.one.deliver(USER_ONE, "INBOX", &small("cm8b earlier one", ago(2)), ago(2));
        account.sync().await;
        known = 1;
    }
    let uids = deliver_1500(&servers);
    let from = servers.one.served_count();

    // The first fetch: the 1,000 oldest by UID.
    account.sync().await;
    let kept = stored_indices(&persona);
    let expected: BTreeSet<usize> = (0..NEW_PER_FETCH).collect();
    assert_eq!(
        kept.len(),
        NEW_PER_FETCH,
        "CM8b: one fetch brings at most 1,000 new messages per folder; it kept {} of 1,500",
        kept.len()
    );
    assert_eq!(kept, expected, "CM8b: the 1,000 kept are the oldest first by their UIDs");
    assert_eq!(persona.store.messages().len(), known + NEW_PER_FETCH, "CM8b: the store holds the 1,000 and what it held before, nothing more");
    let c = persona.store.cursor(&account.id, "INBOX").expect("INBOX's cursor");
    assert_eq!(c.uid_validity, servers.one.uid_validity(USER_ONE, "INBOX"), "the cursor's UIDVALIDITY is the folder's");
    assert_eq!(
        c.last_uid,
        uids[NEW_PER_FETCH - 1],
        "CM8b: the cursor stands after the last one kept (the 1,000th, UID {}), so the next fetch goes on from there",
        uids[NEW_PER_FETCH - 1]
    );
    let served = bodies_by_uid(&servers, from);
    let beyond: Vec<u32> = served.keys().copied().filter(|u| !uids[..NEW_PER_FETCH].contains(u)).collect();
    assert!(beyond.is_empty(), "CM8b: one fetch brings at most 1,000; it also fetched UIDs {:?}…", &beyond[..beyond.len().min(10)]);

    // The next fetch: the 500 left.
    account.sync().await;
    let kept = stored_indices(&persona);
    assert_eq!(kept.len(), COUNT, "CM8b: the next fetch goes on from the cursor, none skipped; {} of 1,500 are stored", kept.len());
    assert_eq!(persona.store.messages().len(), known + COUNT, "CM8b: none stored twice");
    let c = persona.store.cursor(&account.id, "INBOX").expect("INBOX's cursor");
    assert_eq!(c.last_uid, uids[COUNT - 1], "the cursor stands after the last one");
    let served = bodies_by_uid(&servers, from);
    let twice: Vec<(u32, usize)> = served.iter().filter(|(_, n)| **n > 1).map(|(u, n)| (*u, *n)).collect();
    assert!(twice.is_empty(), "CM8b: none is fetched twice; served more than once: {:?}", &twice[..twice.len().min(10)]);
    let never: Vec<u32> = uids.iter().copied().filter(|u| !served.contains_key(u)).collect();
    assert!(never.is_empty(), "CM8b: none is skipped; never fetched: {:?}", &never[..never.len().min(10)]);

    // A third fetch: nothing left, nothing fetched.
    let from3 = servers.one.served_count();
    account.sync().await;
    assert!(bodies_by_uid(&servers, from3).is_empty(), "CM8b: with nothing left, nothing is fetched again");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_a_folder_with_1500_new_keeps_1000_then_500_none_twice_none_skipped() {
    a_folder_with_1500_new("cm8b-1500-later", true).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_a_folder_s_first_fetch_with_1500_waiting_keeps_the_oldest_1000_and_its_cursor_stands_after_the_1000th() {
    a_folder_with_1500_new("cm8b-1500-first", false).await;
}

/// A first sync stopped at its 1,000th goes on with the same month and fetches no older message,
/// though older messages stand above its cursor; its cursor reaches the folder's highest UID only
/// when nothing of the month is left.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_a_first_sync_stopped_at_its_1000th_goes_on_with_the_same_month_and_no_older_message() {
    const MONTH: usize = 2_200;
    let servers = Servers::start().await;
    let device = Device::new("cm8b-month-goes-on", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    let month = |i: usize| format!("cm8b month #{i:05}#");
    let old_date = ago(45);
    let mut month_uids = Vec::new();
    let mut old_uids = Vec::new();
    // In UID order: 1,000 of the month, an old one, 1,000 of the month, an old one, 200 of the month,
    // an old one (the folder's highest UID).
    for (from, to) in [(0, 1_000), (1_000, 2_000), (2_000, MONTH)] {
        let mails = (from..to).map(|i| (small(&month(i), ago(1)), ago(1), None)).collect();
        month_uids.extend(servers.one.deliver_many(USER_ONE, "INBOX", mails));
        old_uids.push(servers.one.deliver(USER_ONE, "INBOX", &small(&format!("cm8b older than the month {to}"), old_date), old_date));
    }
    let highest = *old_uids.last().unwrap();
    let old_served = |servers: &Servers| -> Vec<u32> {
        servers.one.served_light_since(0).into_iter().filter(|s| s.mailbox == "INBOX" && old_uids.contains(&s.uid)).map(|s| s.uid).collect()
    };
    let cursor = |persona: &Persona, account: &Account| persona.store.cursor(&account.id, "INBOX").expect("INBOX's cursor").last_uid;

    account.sync().await;
    assert_eq!(stored_indices_of(&persona, "cm8b month #"), (0..1_000).collect::<BTreeSet<_>>(), "CM8b: the first sync keeps the month's 1,000 oldest by UID");
    assert_eq!(cursor(&persona, &account), month_uids[999], "CM8b: a first sync stopped at its 1,000th: the cursor stands after the 1,000th");

    account.sync().await;
    assert_eq!(
        stored_indices_of(&persona, "cm8b month #"),
        (0..2_000).collect::<BTreeSet<_>>(),
        "CM8b: the next fetch goes on with the same month, above the cursor, 1,000 more"
    );
    assert_eq!(
        cursor(&persona, &account),
        month_uids[1_999],
        "CM8b: while the month has more left, the cursor stands after the last kept, not at the folder's highest UID"
    );
    assert!(old_served(&servers).is_empty(), "CM8b: no message older than the month is fetched, though above the cursor: {:?}", old_served(&servers));

    account.sync().await;
    assert_eq!(stored_indices_of(&persona, "cm8b month #").len(), MONTH, "CM8b: the month's rest is brought, none skipped");
    assert_eq!(
        cursor(&persona, &account),
        highest,
        "CM8b: when nothing of the month is left, the cursor moves to the highest UID the folder holds (CM6)"
    );
    assert!(old_served(&servers).is_empty(), "CM8b, CM6: no message older than the month is ever fetched: {:?}", old_served(&servers));
    assert!(stored_with(&persona.store, "cm8b older than the month").is_empty(), "CM6: no message older than the month is stored");

    let from = servers.one.served_count();
    account.sync().await;
    assert!(bodies_by_uid(&servers, from).is_empty(), "with nothing left, nothing is fetched");
    assert_eq!(persona.store.messages().len(), MONTH, "none stored twice");
}

/// Messages too large count among the 1,000 a fetch brings, since each is met.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_messages_too_large_count_among_the_1000_a_fetch_brings() {
    let servers = Servers::start().await;
    let device = Device::new("cm8b-large-count", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    let large = (0..900).map(|i| (small(&format!("cm8b counted large {i}"), ago(1)), ago(1), Some(too_large_size(i)))).collect();
    servers.one.deliver_many(USER_ONE, "INBOX", large);
    let after = |i: usize| format!("cm8b after large #{i:05}#");
    let uids = servers.one.deliver_many(USER_ONE, "INBOX", (0..200).map(|i| (small(&after(i), ago(1)), ago(1), None)).collect());

    account.sync().await;
    assert_eq!(
        stored_indices_of(&persona, "cm8b after large #"),
        (0..100).collect::<BTreeSet<_>>(),
        "CM8b: messages too large count among the 1,000: after 900 of them, the fetch brings 100 more"
    );
    assert_eq!(persona.store.cursor(&account.id, "INBOX").expect("INBOX's cursor").last_uid, uids[99], "CM8b: the cursor stands after the 1,000th met");
    account.sync().await;
    assert_eq!(stored_indices_of(&persona, "cm8b after large #").len(), 200, "CM8b: the next fetch brings the rest, none skipped");
}
