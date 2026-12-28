//! CM8b: « The folders: at most 200 per account are fetched: the inbox always, wherever the server
//! lists it, then the others in the order the server lists them; a folder whose name is longer than
//! 1,024 bytes is not fetched. When either leaves a folder out, the account's line in the form says
//! it [...]. A bound never takes away the one folder every account has. »
//!
//! Its tests: « 300 folders with the inbox listed last, of which the inbox and 199 others are
//! fetched and the form says the rest; a folder named with 1,025 bytes not fetched ». What the form
//! says is held through the engine's report (`../mail_sync_bound_reports/`) and in the shell.
//!
//! v2.0.270: « spam and trash, which are not fetched (CM5), do not count among them », and « a
//! listing is read no further than its 10,000th name »; its test: « a listing of 10,001 names read
//! to its 10,000th, the form saying the rest ».
//!
//! v2.0.271: « the inbox always, asked for by its name whether the listing names it or not »; its
//! test: « the inbox fetched when it is the 10,001st or not listed at all ».
//!
//! **Readings:** « fetched » is a message of the folder served and stored with the folder among its
//! folders; « not fetched » is no message of it served. The 300 are folders the engine would fetch,
//! with her spam and trash listed among the first, uncounted. Leaving folders out is not a fetch that
//! fails: the fetch succeeds. A name of exactly 1,024 bytes is not « longer than 1,024 bytes », so it
//! is fetched (CM5). « Read no further than its 10,000th name » is held by the one place where it
//! shows: a folder listed 10,000th is fetched, one listed 10,001st is not, the names before them
//! being trash the engine does not fetch (CM5) and so not among the 200.

use std::collections::BTreeSet;

use crate::bound_support::*;
use crate::support::*;

fn folder_name(i: usize) -> String {
    format!("Folder {i:03}")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_300_folders_with_the_inbox_listed_last_fetch_the_inbox_and_the_first_199_others() {
    let servers = Servers::start().await;
    // Her spam and trash stay, listed among the first; they are not fetched and do not count (v2.0.270).
    for f in ["Sent", "Archive"] {
        servers.one.remove_mailbox(USER_ONE, f);
    }
    for i in 1..300 {
        servers.one.add_mailbox(USER_ONE, &folder_name(i), None, 3_000 + i as u32);
    }
    servers.one.list_last(USER_ONE, "INBOX");
    let names = servers.one.mailbox_names(USER_ONE);
    assert_eq!(names.len(), 302, "setup: 300 folders, and her spam and trash");
    assert_eq!(&names[..2], ["Junk", "Trash"], "setup: spam and trash listed first");
    assert_eq!(names.last().map(String::as_str), Some("INBOX"), "setup: the inbox listed last");
    for f in &names {
        servers.one.deliver(USER_ONE, f, &small(&format!("cm8b in {f}"), ago(1)), ago(1));
    }
    let device = Device::new("cm8b-300", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;

    let expected: BTreeSet<String> = std::iter::once("INBOX".to_string()).chain((1..FOLDERS_PER_ACCOUNT).map(folder_name)).collect();
    let stored: BTreeSet<String> = persona.store.messages().into_iter().flat_map(|m| m.folders.into_iter()).collect();
    let served: BTreeSet<String> = servers.one.served_light_since(0).into_iter().map(|s| s.mailbox).collect();
    assert!(!served.contains("Junk") && !served.contains("Trash"), "CM5: spam and trash are not fetched");
    assert!(stored.contains("INBOX"), "CM8b: the inbox is always fetched, wherever the server lists it; listed last, it was not");
    assert_eq!(stored.len(), FOLDERS_PER_ACCOUNT, "CM8b: at most 200 folders per account are fetched; {} were", stored.len());
    let missing: Vec<&String> = expected.difference(&stored).collect();
    let extra: Vec<&String> = stored.difference(&expected).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "CM8b: the inbox, then the others in the order the server lists them; not fetched: {missing:?}; fetched past the 200: {extra:?}"
    );
    let served_past: Vec<&String> = served.difference(&expected).collect();
    assert!(served_past.is_empty(), "CM8b: a folder left out is not fetched; messages were served from {served_past:?}");
    for f in &expected {
        assert_eq!(stored_with(&persona.store, &format!("cm8b in {f}")).len(), 1, "the message of {f:?}, a folder fetched, is stored once");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_a_folder_named_with_1025_bytes_is_not_fetched_and_one_of_1024_is() {
    let servers = Servers::start().await;
    let long = "L".repeat(NAME_BOUND + 1);
    let at_bound = "M".repeat(NAME_BOUND);
    servers.one.add_mailbox(USER_ONE, &long, None, 4_001);
    servers.one.add_mailbox(USER_ONE, &at_bound, None, 4_002);
    servers.one.deliver(USER_ONE, &long, &small("cm8b in the long name", ago(1)), ago(1));
    servers.one.deliver(USER_ONE, &at_bound, &small("cm8b in the name at the bound", ago(1)), ago(1));
    servers.one.deliver(USER_ONE, "INBOX", &small("cm8b in the inbox", ago(1)), ago(1));
    let device = Device::new("cm8b-1025", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;

    let served_long: Vec<u32> = servers.one.served_light_since(0).into_iter().filter(|s| s.mailbox == long).map(|s| s.uid).collect();
    assert!(served_long.is_empty(), "CM8b: a folder whose name is longer than 1,024 bytes is not fetched; its messages {served_long:?} were served");
    assert!(stored_with(&persona.store, "cm8b in the long name").is_empty(), "CM8b: a folder named with 1,025 bytes is not fetched; its message is stored");
    let s = the_stored(&persona.store, "cm8b in the name at the bound");
    assert!(s.folders.contains(&at_bound), "a folder named with 1,024 bytes is fetched, its message listed in it: {:?}", s.folders.iter().map(|f| f.len()).collect::<Vec<_>>());
    the_stored(&persona.store, "cm8b in the inbox");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_a_listing_of_10001_names_is_read_to_its_10000th() {
    let servers = Servers::start().await;
    ten_thousand_and_one(&servers.one, USER_ONE);
    let device = Device::new("cm8b-10001", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;
    the_stored(&persona.store, "cm8b listed in INBOX");
    the_stored(&persona.store, "cm8b listed in Within");
    let beyond: Vec<u32> = servers.one.served_light_since(0).into_iter().filter(|s| s.mailbox == "Beyond").map(|s| s.uid).collect();
    assert!(beyond.is_empty(), "CM8b: a listing is read no further than its 10,000th name; the 10,001st was fetched: {beyond:?}");
    assert!(stored_with(&persona.store, "cm8b listed in Beyond").is_empty(), "CM8b: the folder listed 10,001st is not fetched");
}

/// Her inbox listed 10,001st: 9,999 folders marked as trash, then « Within » 10,000th, then INBOX.
fn inbox_listed_10001st(server: &crate::imap_server::ImapServer, user: &str) {
    for f in ["Sent", "Archive", "Junk", "Trash"] {
        server.remove_mailbox(user, f);
    }
    for i in 0..9_999 {
        server.add_mailbox(user, &format!("Bin {i:05}"), Some("\\Trash"), 6_000 + i as u32);
    }
    server.add_mailbox(user, "Within", None, 20_000);
    server.list_last(user, "INBOX");
    let names = server.mailbox_names(user);
    assert_eq!(names.len(), 10_001, "setup: a listing of 10,001 names");
    assert_eq!((names[9_999].as_str(), names[10_000].as_str()), ("Within", "INBOX"), "setup: « Within » 10,000th, the inbox 10,001st");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_the_inbox_listed_10001st_is_fetched() {
    let servers = Servers::start().await;
    inbox_listed_10001st(&servers.one, USER_ONE);
    servers.one.deliver(USER_ONE, "INBOX", &small("cm8b inbox listed last of 10,001", ago(1)), ago(1));
    servers.one.deliver(USER_ONE, "Within", &small("cm8b within the 10,000", ago(1)), ago(1));
    let device = Device::new("cm8b-inbox-10001st", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;
    let s = the_stored(&persona.store, "cm8b inbox listed last of 10,001");
    assert!(s.folders.contains("INBOX"), "CM8b: the inbox is asked for by its name; listed 10,001st, past the listing's bound, it is still fetched");
    the_stored(&persona.store, "cm8b within the 10,000");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_the_inbox_not_listed_at_all_is_fetched() {
    let servers = Servers::start().await;
    servers.one.unlist(USER_ONE, "INBOX");
    servers.one.deliver(USER_ONE, "INBOX", &small("cm8b inbox not listed", ago(1)), ago(1));
    servers.one.deliver(USER_ONE, "Archive", &small("cm8b in the archive, listed", ago(1)), ago(1));
    let device = Device::new("cm8b-inbox-unlisted", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;
    let s = stored_with(&persona.store, "cm8b inbox not listed");
    assert_eq!(s.len(), 1, "CM8b: the inbox is asked for by its name whether the listing names it or not; not listed, it was not fetched");
    assert!(s[0].folders.contains("INBOX"), "the inbox's message is listed in the inbox: {:?}", s[0].folders);
    the_stored(&persona.store, "cm8b in the archive, listed");
}
