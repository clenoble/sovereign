//! **CM6 — A cursor per account and per folder, on UIDs.**
//!
//! « Each folder's `UIDVALIDITY` and last UID fetched are kept, per account and persona. A later sync
//! asks for UIDs above the cursor only. The first sync of a folder goes back one month (`SINCE`),
//! never the whole mailbox. A changed `UIDVALIDITY` discards that folder's cursor and fetches its
//! month again, without duplicating what is stored (CM7). »
//!
//! And, since v2.0.186: « After it, the folder's cursor is the highest UID the folder held then
//! (`UIDNEXT` less one, as the server announces it on opening the folder; where it announces none,
//! the last UID fetched), so a later sync fetches only what arrived after it, never a message older
//! than the month. »
//!
//! What « fetched » means here: the server served a section of that message's body. A sync that
//! reads again the flags of the messages it knows (CM2: `UID SEARCH` and `UID FETCH FLAGS`) fetches
//! nothing in this sense, and these tests allow it.

use sovereign_comms::mail::MailStore;

use crate::support::*;

/// One account with an `INBOX` of four messages, one older than a month, with UIDs 10, 20, 30, 40
/// (gaps, as expunged messages leave).
fn inbox_with_gaps(servers: &Servers) {
    let one = &servers.one;
    one.set_uid_next(USER_ONE, "INBOX", 10);
    one.deliver(USER_ONE, "INBOX", &mail("cm6 older than a month", "cm6-old@example.test", ago(45)), ago(45));
    one.set_uid_next(USER_ONE, "INBOX", 20);
    one.deliver(USER_ONE, "INBOX", &mail("cm6 three weeks", "cm6-a@example.test", ago(21)), ago(21));
    one.set_uid_next(USER_ONE, "INBOX", 30);
    one.deliver(USER_ONE, "INBOX", &mail("cm6 ten days", "cm6-b@example.test", ago(10)), ago(10));
    one.set_uid_next(USER_ONE, "INBOX", 40);
    one.deliver(USER_ONE, "INBOX", &mail("cm6 two days", "cm6-c@example.test", ago(2)), ago(2));
}

const RECENT: [&str; 3] = ["cm6 three weeks", "cm6 ten days", "cm6 two days"];
const OLD: &str = "cm6 older than a month";

fn assert_since_one_month(dates: &[chrono::NaiveDate], folder: &str, when: &str) {
    let (lo, hi) = one_month_back_bounds();
    assert!(
        !dates.is_empty(),
        "{when}: no UID SEARCH with SINCE was sent while {folder} was open: its first sync does not go back by date"
    );
    assert!(
        dates.iter().any(|d| *d >= lo && *d <= hi),
        "{when}: the SINCE dates sent for {folder} ({dates:?}) are not one month back (between {lo} and {hi})"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm6_the_first_sync_of_a_folder_searches_since_one_month_back() {
    let servers = Servers::start().await;
    inbox_with_gaps(&servers);
    let device = Device::new("cm6-since", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    let mark = servers.one.mark();
    account.sync().await;
    assert_since_one_month(&since_dates(&servers.one.commands_since(mark), "INBOX"), "INBOX", "the first sync");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm6_the_first_sync_fetches_the_month_and_not_a_message_older_than_a_month() {
    let servers = Servers::start().await;
    inbox_with_gaps(&servers);
    let device = Device::new("cm6-month", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;
    let served = servers.one.served();
    assert!(!served_marker(&served, OLD), "the first sync fetched a message older than a month: the whole mailbox, not its month");
    assert!(stored_with(&persona.store, OLD).is_empty(), "a message older than a month was stored by the first sync");
    for m in RECENT {
        assert_eq!(stored_with(&persona.store, m).len(), 1, "the message {m:?}, within the month, is not stored once");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm6_the_cursor_holds_the_folders_uidvalidity_and_highest_uid() {
    let servers = Servers::start().await;
    inbox_with_gaps(&servers);
    let device = Device::new("cm6-cursor", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    assert_eq!(persona.store.cursor(&account.id, "INBOX"), None, "a cursor before any sync");
    account.sync().await;
    let c = persona.store.cursor(&account.id, "INBOX").expect("INBOX has a cursor after its first sync");
    assert_eq!(c.uid_validity, servers.one.uid_validity(USER_ONE, "INBOX"), "the cursor's UIDVALIDITY is not the folder's");
    assert_eq!(c.last_uid, 40, "the cursor is not the highest UID the folder held");
    servers.one.deliver(USER_ONE, "INBOX", &mail("cm6 today", "cm6-d@example.test", ago(0)), ago(0));
    account.sync().await;
    let c = persona.store.cursor(&account.id, "INBOX").expect("INBOX's cursor");
    assert_eq!(c.last_uid, 41, "the cursor did not move to the UID that arrived");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm6_a_later_sync_fetches_only_the_uids_above_the_cursor() {
    let servers = Servers::start().await;
    inbox_with_gaps(&servers);
    let device = Device::new("cm6-later", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;
    let before: std::collections::BTreeSet<_> =
        servers.one.served().iter().map(|s| (s.mailbox.clone(), s.uid_validity, s.uid)).collect();
    assert!(!before.is_empty(), "the first sync fetched nothing");

    // Nothing new: nothing fetched again.
    let mark = servers.one.mark();
    account.sync().await;
    let again = servers.one.served_since(mark);
    assert!(
        again.is_empty(),
        "a later sync with nothing new fetched messages again: {:?}",
        again.iter().map(|s| (&s.mailbox, s.uid, &s.section)).collect::<Vec<_>>()
    );

    // One new message: it alone is fetched.
    servers.one.deliver(USER_ONE, "INBOX", &mail("cm6 new today", "cm6-new@example.test", ago(0)), ago(0));
    let mark = servers.one.mark();
    account.sync().await;
    let served = servers.one.served_since(mark);
    let refetched: Vec<_> = served
        .iter()
        .filter(|s| before.contains(&(s.mailbox.clone(), s.uid_validity, s.uid)))
        .map(|s| (&s.mailbox, s.uid, &s.section))
        .collect();
    assert!(refetched.is_empty(), "a later sync fetched UIDs at or below the cursor: {refetched:?}");
    assert!(served_marker(&served, "cm6 new today"), "the later sync did not fetch the new message above the cursor");
    assert_eq!(stored_with(&persona.store, "cm6 new today").len(), 1, "the new message is not stored once");
    for m in RECENT {
        assert_eq!(stored_with(&persona.store, m).len(), 1, "{m:?} is not stored once after the later syncs");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm6_a_later_sync_fetches_a_message_above_the_cursor_whatever_its_date() {
    // A message moved or copied into a folder gets a new UID and keeps its internal date. Above the
    // cursor, it is asked for, however old it is: the month bounds the first sync only.
    let servers = Servers::start().await;
    inbox_with_gaps(&servers);
    let device = Device::new("cm6-old-date", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;
    servers.one.deliver(USER_ONE, "INBOX", &mail("cm6 moved in, two months old", "cm6-moved@example.test", ago(60)), ago(60));
    let mark = servers.one.mark();
    account.sync().await;
    assert!(
        served_marker(&servers.one.served_since(mark), "cm6 moved in, two months old"),
        "a message above the cursor was not fetched because of its date"
    );
    assert_eq!(stored_with(&persona.store, "cm6 moved in, two months old").len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm6_the_cursor_is_kept_when_the_store_is_opened_again() {
    // The app builds a new engine for a later sync, or starts again: the cursor is kept, not lost.
    let servers = Servers::start().await;
    inbox_with_gaps(&servers);
    let device = Device::new("cm6-kept", &servers);
    let first_served = {
        let persona = device.persona(A, MAIL_KEY_A);
        let mut account = persona.account(&servers.one, USER_ONE);
        account.sync().await;
        servers.one.served().len()
    };
    assert!(first_served > 0, "the first sync fetched nothing");

    // The same persona on the same device: her store opened again, a new engine.
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    let id = account.id.clone();
    let c = persona.store.cursor(&id, "INBOX").expect("INBOX's cursor, kept across the store's reopening");
    assert_eq!(c.last_uid, 40);
    servers.one.deliver(USER_ONE, "INBOX", &mail("cm6 after reopening", "cm6-reopen@example.test", ago(0)), ago(0));
    let mark = servers.one.mark();
    account.sync().await;
    let served = servers.one.served_since(mark);
    let others: Vec<_> = served
        .iter()
        .filter(|s| s.mailbox == "INBOX" && !contains(&s.raw, "cm6 after reopening"))
        .map(|s| (s.uid, &s.section))
        .collect();
    assert!(others.is_empty(), "after the store was opened again, the sync started over: it fetched {others:?}");
    assert!(served_marker(&served, "cm6 after reopening"));
    for m in RECENT {
        assert_eq!(stored_with(&persona.store, m).len(), 1, "{m:?} is not kept once across the reopening");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm6_a_new_folder_is_synced_from_one_month_back() {
    let servers = Servers::start().await;
    inbox_with_gaps(&servers);
    let device = Device::new("cm6-new-folder", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;

    servers.one.add_mailbox(USER_ONE, "Projects", None, 7000);
    servers.one.deliver(USER_ONE, "Projects", &mail("cm6 projects old", "cm6-p-old@example.test", ago(50)), ago(50));
    servers.one.deliver(USER_ONE, "Projects", &mail("cm6 projects recent", "cm6-p-new@example.test", ago(6)), ago(6));
    let mark = servers.one.mark();
    account.sync().await;
    let cmds = servers.one.commands_since(mark);
    assert_since_one_month(&since_dates(&cmds, "Projects"), "Projects", "the sync where the folder appeared");
    let served = servers.one.served_since(mark);
    assert!(!served_marker(&served, "cm6 projects old"), "the new folder's message older than a month was fetched");
    assert!(served_marker(&served, "cm6 projects recent"), "the new folder's recent message was not fetched");
    let c = persona.store.cursor(&account.id, "Projects").expect("the new folder has a cursor");
    assert_eq!((c.uid_validity, c.last_uid), (7000, 2));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm6_a_changed_uidvalidity_fetches_the_month_again_without_duplicating() {
    let servers = Servers::start().await;
    inbox_with_gaps(&servers);
    let device = Device::new("cm6-uidvalidity", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;
    let identities_before = identities_by_original(&persona.store);
    assert_eq!(identities_before.len(), 3);

    // The server rebuilds INBOX: new UIDVALIDITY, UIDs 1 to 4. A message then arrives as UID 5,
    // below the old cursor (40): only a discarded cursor finds it.
    servers.one.renumber(USER_ONE, "INBOX", 5000);
    servers.one.deliver(USER_ONE, "INBOX", &mail("cm6 after the rebuild", "cm6-rebuilt@example.test", ago(0)), ago(0));
    let mark = servers.one.mark();
    account.sync().await;

    let served = servers.one.served_since(mark);
    for m in RECENT {
        assert!(served_marker(&served, m), "after UIDVALIDITY changed, the month was not fetched again: {m:?} was not");
    }
    assert!(!served_marker(&served, OLD), "after UIDVALIDITY changed, the whole mailbox was fetched, not its month");
    assert_since_one_month(&since_dates(&servers.one.commands_since(mark), "INBOX"), "INBOX", "the sync after the change");
    assert_eq!(stored_with(&persona.store, "cm6 after the rebuild").len(), 1, "the message under the new UIDVALIDITY is not stored once");

    let after = identities_by_original(&persona.store);
    assert_eq!(after.len(), 4, "what is stored was duplicated, or lost, by the month fetched again");
    for (orig, id) in &identities_before {
        assert_eq!(after.get(orig), Some(id), "a message fetched again has another identity");
    }
    let c = persona.store.cursor(&account.id, "INBOX").expect("INBOX's cursor");
    assert_eq!((c.uid_validity, c.last_uid), (5000, 5), "the cursor was not replaced by the new UIDVALIDITY's");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm6_cursors_are_kept_per_account() {
    // Two accounts of one persona, whose INBOXes have the same name and the same UIDVALIDITY: the
    // second's month is fetched although the first's cursor is above all its UIDs.
    let servers = Servers::start().await;
    inbox_with_gaps(&servers);
    for (i, m) in ["cm6 two: a", "cm6 two: b", "cm6 two: c"].iter().enumerate() {
        servers.two.deliver(USER_TWO, "INBOX", &mail(m, &format!("cm6-two-{i}@example.test"), ago(5)), ago(5));
    }
    assert_eq!(servers.one.uid_validity(USER_ONE, "INBOX"), servers.two.uid_validity(USER_TWO, "INBOX"));
    let device = Device::new("cm6-accounts", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut one = persona.account(&servers.one, USER_ONE);
    let mut two = persona.account(&servers.two, USER_TWO);
    assert_ne!(one.id, two.id, "two accounts have one identity");

    one.sync().await;
    assert_eq!(persona.store.cursor(&two.id, "INBOX"), None, "the second account has a cursor it never made");
    let c_one = persona.store.cursor(&one.id, "INBOX").expect("the first account's cursor");

    let mark = servers.two.mark();
    two.sync().await;
    assert_since_one_month(&since_dates(&servers.two.commands_since(mark), "INBOX"), "INBOX", "the second account's first sync");
    for m in ["cm6 two: a", "cm6 two: b", "cm6 two: c"] {
        assert_eq!(stored_with(&persona.store, m).len(), 1, "the second account's {m:?} is not stored once");
    }
    let c_two = persona.store.cursor(&two.id, "INBOX").expect("the second account's cursor");
    assert_eq!(c_two.last_uid, 3);
    assert_eq!(persona.store.cursor(&one.id, "INBOX"), Some(c_one), "the second account's sync moved the first's cursor");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm6_cursors_are_kept_per_persona() {
    // The same account in two personas on one device: the second persona's first sync is a first
    // sync, whatever the first persona fetched.
    let servers = Servers::start().await;
    inbox_with_gaps(&servers);
    let device = Device::new("cm6-personas", &servers);
    let pa = device.persona(A, MAIL_KEY_A);
    let pb = device.persona(B, MAIL_KEY_B);
    let mut in_a = pa.account(&servers.one, USER_ONE);
    let mut in_b = pb.account(&servers.one, USER_ONE);

    in_a.sync().await;
    let c_a = pa.store.cursor(&in_a.id, "INBOX").expect("A's cursor");
    assert_eq!(pb.store.cursor(&in_b.id, "INBOX"), None, "persona B has a cursor persona A made");
    assert!(pb.store.messages().is_empty(), "persona B's store holds what persona A fetched");

    let mark = servers.one.mark();
    in_b.sync().await;
    let served = servers.one.served_since(mark);
    for m in RECENT {
        assert!(served_marker(&served, m), "persona B's first sync did not fetch {m:?}: it used persona A's cursor");
    }
    assert_since_one_month(&since_dates(&servers.one.commands_since(mark), "INBOX"), "INBOX", "persona B's first sync");
    assert_eq!(pb.store.messages().len(), 3, "persona B's store does not hold the month");
    assert_eq!(pa.store.cursor(&in_a.id, "INBOX"), Some(c_a), "persona B's sync moved persona A's cursor");
    assert_eq!(pa.store.messages().len(), 3, "persona B's sync changed persona A's store");

    // And as kept: persona A's store, opened again on the device, is hers alone.
    let a_ids: std::collections::BTreeSet<_> = pa.store.messages().into_iter().map(|m| m.identity).collect();
    drop((in_a, pa));
    let reopened = MailStore::open(&device.base(), A, MAIL_KEY_A).expect("persona A's store opens again");
    assert_eq!(reopened.cursor(&in_b.id, "INBOX"), Some(c_a), "persona A's kept cursor is not hers");
    let kept: std::collections::BTreeSet<_> = reopened.messages().into_iter().map(|m| m.identity).collect();
    assert_eq!(kept, a_ids, "persona A's kept messages are not hers alone");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm6_an_old_message_holding_the_highest_uid_is_never_fetched() {
    // On Gmail, a label added to an old mail gives it a new UID in that folder: before the first
    // sync, the folder's highest UID belongs to a message older than the month.
    let servers = Servers::start().await;
    let one = &servers.one;
    one.deliver(USER_ONE, "INBOX", &mail("cm6 recent, low UID", "cm6-low@example.test", ago(5)), ago(5));
    let old_uid = one.deliver(USER_ONE, "INBOX", &mail("cm6 old, highest UID", "cm6-high@example.test", ago(60)), ago(60));
    let device = Device::new("cm6-old-highest", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);

    account.sync().await;
    let c = persona.store.cursor(&account.id, "INBOX").expect("INBOX's cursor");
    assert_eq!(c.last_uid, old_uid, "after the first sync, the cursor is not the highest UID the folder held");
    account.sync().await;
    assert!(
        !served_marker(&one.served(), "cm6 old, highest UID"),
        "the old message holding the folder's highest UID was fetched"
    );

    // What arrives after the first sync is fetched, whatever its date.
    one.deliver(USER_ONE, "INBOX", &mail("cm6 arrived later, older still", "cm6-later@example.test", ago(90)), ago(90));
    let mark = one.mark();
    account.sync().await;
    let served = one.served_since(mark);
    assert!(served_marker(&served, "cm6 arrived later, older still"), "a message that arrived after the first sync was not fetched");
    assert!(!served_marker(&one.served(), "cm6 old, highest UID"), "the old message was fetched by a later sync");
    assert_eq!(stored_with(&persona.store, "cm6 old, highest UID").len(), 0);
    assert_eq!(stored_with(&persona.store, "cm6 recent, low UID").len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm6_a_folder_with_nothing_in_the_month_gets_its_cursor_at_its_highest_uid() {
    let servers = Servers::start().await;
    let one = &servers.one;
    for (i, days) in [60, 50, 40].iter().enumerate() {
        one.deliver(USER_ONE, "Archive", &mail(&format!("cm6 archived {i}"), &format!("cm6-arch-{i}@example.test"), ago(*days)), ago(*days));
    }
    let device = Device::new("cm6-archive", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);

    account.sync().await;
    assert!(one.served().iter().all(|s| s.mailbox != "Archive"), "the first sync fetched an archived message older than the month");
    let c = persona.store.cursor(&account.id, "Archive").expect("Archive has a cursor after its first sync");
    assert_eq!((c.uid_validity, c.last_uid), (1002, 3), "Archive's cursor is not its highest UID");

    // A later sync searches above the cursor, not one month back again, and fetches what arrived.
    one.deliver(USER_ONE, "Archive", &mail("cm6 archived since", "cm6-arch-new@example.test", ago(45)), ago(45));
    let mark = one.mark();
    account.sync().await;
    let since = since_dates(&one.commands_since(mark), "Archive");
    assert!(since.is_empty(), "a later sync searched Archive one month back again: {since:?}");
    let served: Vec<_> = one.served_since(mark).into_iter().filter(|s| s.mailbox == "Archive").collect();
    assert!(served_marker(&served, "cm6 archived since"), "the message that arrived in Archive was not fetched");
    assert!(
        served.iter().all(|s| contains(&s.raw, "cm6 archived since")),
        "a later sync fetched Archive's older messages"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm6_without_uidnext_the_cursor_is_the_last_uid_fetched() {
    // `UIDNEXT` is optional (RFC 3501): where the server announces none, the cursor is the last UID
    // fetched. (A folder with nothing fetched and no `UIDNEXT`: the contract says nothing; not held.)
    let servers = Servers::start().await;
    let one = &servers.one;
    one.announce_uidnext(false);
    one.deliver(USER_ONE, "INBOX", &mail("cm6 no uidnext a", "cm6-nu-a@example.test", ago(9)), ago(9));
    let last_fetched = one.deliver(USER_ONE, "INBOX", &mail("cm6 no uidnext b", "cm6-nu-b@example.test", ago(4)), ago(4));
    one.deliver(USER_ONE, "INBOX", &mail("cm6 no uidnext, old", "cm6-nu-old@example.test", ago(60)), ago(60));
    let device = Device::new("cm6-no-uidnext", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);
    account.sync().await;
    assert!(!served_marker(&one.served(), "cm6 no uidnext, old"));
    let c = persona.store.cursor(&account.id, "INBOX").expect("INBOX's cursor");
    assert_eq!(c.last_uid, last_fetched, "without UIDNEXT, the cursor is not the last UID fetched");
}
