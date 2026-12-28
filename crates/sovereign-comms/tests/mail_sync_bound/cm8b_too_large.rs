//! CM8b: « Messages too large (CM8, CM27): at most 100 lines are kept per account, the first met;
//! each folder's name is kept once, not once per line. Past 100, the entry says « Messages too
//! large, more than 100 », and the lines shown are the 100 kept. »
//!
//! Its test: « 150 messages too large, of which 100 are listed and the entry says « more than
//! 100 » ». The entry's words are the shell's; that the engine knows there were more than 100 is held
//! through its report (`../mail_sync_bound_reports/`).
//!
//! **Readings:** a line kept is one the store gives (`MailStore::too_large`, `all_too_large`, both
//! exist); a message too large is one the server announces past the size bound (`RFC822.SIZE`), its
//! bytes never asked, so the test does not hold their megabytes; « the first met » is held across
//! two fetches (a fetch's 100, then 50 more: the 100 kept are the first fetch's), which needs no
//! reading of the order within one fetch; « kept once » is read on the device: the store's files
//! grow by far less with 100 lines in a folder whose name is 1,000 bytes long than 100 copies of
//! that name would take.

use std::collections::BTreeSet;

use sovereign_comms::mail::MailStore;

use crate::bound_support::*;
use crate::gate_support::all_files;
use crate::support::*;

/// Delivers `n` messages the server says are too large into `folder`, their sizes from `first` on.
fn deliver_too_large(server: &crate::imap_server::ImapServer, user: &str, folder: &str, first: usize, n: usize) -> BTreeSet<u64> {
    let mails = (first..first + n)
        .map(|i| (small(&format!("cm8b too large {i}"), ago(1)), ago(1), Some(too_large_size(i))))
        .collect();
    server.deliver_many(user, folder, mails);
    (first..first + n).map(too_large_size).collect()
}

fn lines_of(store: &MailStore, account: &sovereign_comms::mail::AccountId) -> Vec<(String, u64)> {
    store.all_too_large().into_iter().filter(|(a, _, _)| a == account).map(|(_, f, l)| (f, l.size)).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_150_messages_too_large_keep_100_lines() {
    let servers = Servers::start().await;
    let sizes = deliver_too_large(&servers.one, USER_ONE, "INBOX", 0, 150);
    let device = Device::new("cm8b-150-large", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;
    let lines = lines_of(&persona.store, &account.id);
    assert_eq!(lines.len(), TOO_LARGE_LINES, "CM8b: at most 100 lines are kept per account; {} were", lines.len());
    let kept: BTreeSet<u64> = lines.iter().map(|(_, s)| *s).collect();
    assert_eq!(kept.len(), TOO_LARGE_LINES, "each line kept is one message's");
    assert!(kept.is_subset(&sizes), "each line kept is one of the 150 messages too large");
    assert_eq!(persona.store.too_large(&account.id, "INBOX").len(), TOO_LARGE_LINES, "the lines are INBOX's");
    let served: Vec<u32> = servers.one.served_light_since(0).into_iter().map(|s| s.uid).collect();
    assert!(served.is_empty(), "CM8: a message past the size bound is not fetched; served: {served:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_the_100_lines_kept_are_the_first_met() {
    let servers = Servers::start().await;
    let first = deliver_too_large(&servers.one, USER_ONE, "INBOX", 0, 100);
    let device = Device::new("cm8b-first-met", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;
    assert_eq!(lines_of(&persona.store, &account.id).len(), TOO_LARGE_LINES, "setup: the first fetch keeps its 100 lines");
    deliver_too_large(&servers.one, USER_ONE, "INBOX", 100, 50);
    account.sync().await;
    let kept: BTreeSet<u64> = lines_of(&persona.store, &account.id).into_iter().map(|(_, s)| s).collect();
    assert_eq!(kept, first, "CM8b: the lines kept are the first met, those of the first fetch; the later 50 are not kept");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_at_most_100_lines_are_kept_per_account_across_its_folders() {
    let servers = Servers::start().await;
    let inbox = deliver_too_large(&servers.one, USER_ONE, "INBOX", 0, 60);
    let archive = deliver_too_large(&servers.one, USER_ONE, "Archive", 60, 60);
    let other = deliver_too_large(&servers.two, USER_TWO, "INBOX", 200, 30);
    let device = Device::new("cm8b-per-account", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut one = persona.account(&servers.one, USER_ONE);
    let mut two = persona.account(&servers.two, USER_TWO);
    one.sync().await;
    two.sync().await;
    let lines = lines_of(&persona.store, &one.id);
    assert_eq!(lines.len(), TOO_LARGE_LINES, "CM8b: at most 100 lines are kept per account, its folders together; {} were", lines.len());
    let all: BTreeSet<u64> = inbox.union(&archive).copied().collect();
    assert!(lines.iter().all(|(_, s)| all.contains(s)), "each line is one of the account's messages too large");
    for (f, s) in &lines {
        let from = if inbox.contains(s) { "INBOX" } else { "Archive" };
        assert_eq!(f, from, "a line is kept with its own folder's name");
    }
    let lines_two: BTreeSet<u64> = lines_of(&persona.store, &two.id).into_iter().map(|(_, s)| s).collect();
    assert_eq!(lines_two, other, "the bound is per account: the other account keeps its own 30 lines");
}

/// The bytes of the files under the device's data directory.
fn bytes_on_device(device: &Device) -> u64 {
    all_files(&device.base()).iter().map(|(_, b)| b.len() as u64).sum()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_a_folder_s_name_is_kept_once_not_once_per_line() {
    const NAME_LEN: usize = 1_000;
    let long = "N".repeat(NAME_LEN);
    let short = "n".to_string();
    let mut sizes = Vec::new();
    for (tag, name) in [("cm8b-name-long", &long), ("cm8b-name-short", &short)] {
        let servers = Servers::start().await;
        servers.one.add_mailbox(USER_ONE, name, None, 5_000);
        deliver_too_large(&servers.one, USER_ONE, name, 0, TOO_LARGE_LINES);
        let device = Device::new(tag, &servers);
        let persona = device.persona(A, MAIL_KEY_A);
        let mut account = persona.account(&servers.one, USER_ONE);
        account.sync().await;
        assert_eq!(persona.store.too_large(&account.id, name).len(), TOO_LARGE_LINES, "setup: the folder keeps its 100 lines");
        drop(account);
        drop(persona);
        sizes.push(bytes_on_device(&device));
    }
    let grown = sizes[0].saturating_sub(sizes[1]);
    let per_line = (TOO_LARGE_LINES * (NAME_LEN - 1)) as u64;
    assert!(
        grown < per_line / 4,
        "CM8b: each folder's name is kept once, not once per line; with a name 999 bytes longer, the device holds {grown} bytes more \
         (100 copies of the name would be {per_line})"
    );
}
