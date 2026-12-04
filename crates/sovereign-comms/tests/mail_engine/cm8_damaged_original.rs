//! **CM8 — One damaged original does not close the store** (spec v2.0.187).
//!
//! « A message whose kept original is missing or cannot be read stays in the list, said unreadable;
//! every other message opens as before, and nothing is deleted for it. Decision made by Claude
//! Fable 5.2 (2026-11-26), based on principles set by the project owner (2026-11-14). »
//!
//! The test knows no file name of the store's. It finds each original's file as the one new file
//! that appears under the device's directory when one more message is fetched (« the base holds one
//! file per original »), and the message by the one new identity the store then lists.

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use sovereign_comms::mail::{MailStore, MessageIdentity};

use crate::gate_support::all_files;
use crate::support::*;

fn files_under(base: &Path) -> BTreeSet<PathBuf> {
    all_files(base).into_iter().map(|(p, _)| p).collect()
}

fn identities(store: &MailStore) -> HashSet<MessageIdentity> {
    store.messages().into_iter().map(|m| m.identity).collect()
}

fn the_one_new<T: Clone + std::fmt::Debug>(before: &[T], after: &[T], what: &str, same: impl Fn(&T, &T) -> bool) -> T {
    let new: Vec<T> = after.iter().filter(|a| !before.iter().any(|b| same(a, b))).cloned().collect();
    assert_eq!(new.len(), 1, "fetching one more message made {} new {what}: {new:?}", new.len());
    new[0].clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8_one_damaged_original_does_not_close_the_store() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let device = Device::new("cm8-damaged", &servers);
    let base = device.base();
    let bytes: Vec<Vec<u8>> =
        (0..4).map(|i| mail(&format!("cm8 message {i}"), &format!("cm8-{i}@example.test"), ago(6 - i))).collect();

    // Fetched one at a time, so that each message's identity and file are told apart.
    let mut ids: Vec<MessageIdentity> = Vec::new();
    let mut files: Vec<Option<PathBuf>> = Vec::new();
    {
        let persona = device.persona(A, MAIL_KEY_A);
        let mut account = persona.account(one, USER_ONE);
        let mut known_ids = HashSet::new();
        let mut known_files = files_under(&base);
        for (i, b) in bytes.iter().enumerate() {
            one.deliver(USER_ONE, "INBOX", b, ago(6 - i as i64));
            account.sync().await;
            let now_ids = identities(&persona.store);
            let (k, n): (Vec<_>, Vec<_>) = (known_ids.iter().cloned().collect(), now_ids.iter().cloned().collect());
            ids.push(the_one_new(&k, &n, "identities", |a: &MessageIdentity, b| a == b));
            let now_files = files_under(&base);
            // The first fetch may make the store's own files too; from the second on, one file.
            let (k, n): (Vec<_>, Vec<_>) = (known_files.iter().cloned().collect(), now_files.iter().cloned().collect());
            files.push(if i == 0 { None } else { Some(the_one_new(&k, &n, "files", |a: &PathBuf, b| a == b)) });
            assert_eq!(persona.store.original(&ids[i]).expect("an intact original"), *b);
            known_ids = now_ids;
            known_files = now_files;
        }
    }

    // One original altered, another removed, while the store is closed.
    let altered = files[1].clone().unwrap();
    let removed = files[2].clone().unwrap();
    let mut b = std::fs::read(&altered).expect("the altered message's file");
    for x in b.iter_mut() {
        *x ^= 0x5A;
    }
    std::fs::write(&altered, b).expect("alter the file");
    std::fs::remove_file(&removed).expect("remove the file");
    let damaged = files_under(&base);

    let store = MailStore::open(&base, A, MAIL_KEY_A).expect("the store does not open with one original damaged");
    let all: HashSet<_> = ids.iter().cloned().collect();
    assert_eq!(identities(&store), all, "a message with a damaged original left the list");
    assert!(store.original(&ids[1]).is_err(), "an altered original was read as if intact");
    assert!(store.original(&ids[2]).is_err(), "a removed original was read");
    assert_eq!(store.original(&ids[0]).expect("an intact original"), bytes[0], "another message's original changed");
    assert_eq!(store.original(&ids[3]).expect("an intact original"), bytes[3], "another message's original changed");
    assert_eq!(files_under(&base), damaged, "opening the store, or reading it, deleted or made files");

    // Nothing is deleted for it: opened again, the store still lists it.
    drop(store);
    let again = MailStore::open(&base, A, MAIL_KEY_A).expect("the store opens again");
    assert_eq!(identities(&again), all, "a message with a damaged original was deleted");
    assert!(again.original(&ids[1]).is_err());
    assert_eq!(files_under(&base), damaged, "a second opening deleted or made files");
}
