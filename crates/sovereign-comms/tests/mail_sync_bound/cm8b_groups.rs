//! CM8b: « One fetch holds a bounded share of a folder at once: the messages' bytes are asked and
//! kept in groups of at most 64 MiB, each group kept before the next is asked, so what is held in
//! memory does not follow the folder's size. Nothing is lost between two groups: a fetch that ends
//! after a group has kept it, and the folder's cursor (CM6) stands after the last message kept. »
//!
//! Its tests: « three messages of 30 MiB, kept in groups of at most 64 MiB; a fetch that fails after
//! its first group keeps that group, and its cursor stands after it ».
//!
//! **Readings** (observed from the server's side, no seam):
//! - **a group** is what one command asks of the messages' bytes: the bytes a body-asking `FETCH`
//!   names (a whole section its message's size, a partial `<o.n>` its part) are at most 64 MiB;
//! - **« each group kept before the next is asked »**: when a body-asking command arrives, the store
//!   already holds every message whose whole body an earlier body-asking command of the fetch was
//!   served (a message asked in parts is not counted until a whole section of it is served: the
//!   contract does not say when a message asked in parts is kept);
//! - **« a fetch that fails after its first group »**: the server closes the connection at the
//!   second body-asking command, unanswered; « that group » is the messages the first one asked.
//!
//! v2.0.271: « A group is counted by the bytes as they arrive, whatever size the server announced for
//! them: a message whose bytes would take its group past 64 MiB is not kept by this fetch, nor any
//! after it in the folder; the cursor stands before it, and the next fetch asks for it again. » Its
//! test: « five messages announced at 1 KiB and sent at 30 MiB each, of which no group keeps more than
//! 64 MiB, the cursor standing before the first not kept, and the next fetches bringing the rest, none
//! skipped and none twice ». **Readings:** what a group keeps is what the store gained between the
//! arrival of one body-asking command and the next (or the fetch's end), « each group kept before the
//! next is asked »; with every message 30 MiB, no group keeps more than two. How the engine splits its
//! commands is not read: one message a command is as good as five, so how many each fetch keeps is not
//! fixed, only that it keeps the lowest UIDs not yet kept, at least one, and stops at the first it does
//! not keep. « None twice » is none stored twice; a message not kept is asked again by the next fetch,
//! as the contract says, so its bytes may be served twice.

use std::sync::{Arc, Mutex};

use crate::bound_support::*;
use crate::imap_server::Interfere;
use crate::support::*;

const SIZE: u64 = 30 * MIB;
const MARKERS: [&str; 3] = ["cm8b thirty one", "cm8b thirty two", "cm8b thirty three"];

/// One body-asking command, as it arrived.
#[derive(Clone, Debug)]
struct Asked {
    uids: Vec<u32>,
    bytes: u64,
    /// The server's served sections when it arrived.
    served: usize,
    /// How many messages the store held when it arrived.
    stored: usize,
    shown: String,
}

/// The three messages of 30 MiB delivered into INBOX; their UIDs and sizes, and their bytes.
fn three_of_30_mib(servers: &Servers) -> (Vec<(u32, u64)>, Vec<Vec<u8>>) {
    let mut sizes = Vec::new();
    let mut raws = Vec::new();
    for m in MARKERS {
        let date = ago(1);
        let raw = mail_of_size(m, SIZE, date);
        let uid = servers.one.deliver(USER_ONE, "INBOX", &raw, date);
        sizes.push((uid, raw.len() as u64));
        raws.push(raw);
    }
    (sizes, raws)
}

/// Records every body-asking command of INBOX, with the store's count when it arrived; at the
/// `close_at`-th (from 1), the connection is closed unanswered.
fn record_groups(servers: &Servers, store: &sovereign_comms::mail::MailStore, sizes: Vec<(u32, u64)>, close_at: Option<usize>) -> Arc<Mutex<Vec<Asked>>> {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let a = asked.clone();
    let store = store.clone();
    servers.one.interfere(move |c, served| {
        if !asks_bodies(c) || !c.open.as_ref().is_some_and(|(m, _)| m.eq_ignore_ascii_case("INBOX")) {
            return None;
        }
        let (uids, bytes) = bytes_asked(c, &sizes);
        let mut a = a.lock().unwrap();
        a.push(Asked { uids, bytes, served, stored: store.messages().len(), shown: c.shown() });
        if close_at == Some(a.len()) {
            return Some(Interfere::Close);
        }
        None
    });
    asked
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_three_messages_of_30_mib_are_asked_and_kept_in_groups_of_at_most_64_mib() {
    let servers = Servers::start().await;
    let device = Device::new("cm8b-groups", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    let (sizes, raws) = three_of_30_mib(&servers);
    let asked = record_groups(&servers, &persona.store, sizes.clone(), None);
    account.sync().await;
    servers.one.stop_interfering();
    let asked = asked.lock().unwrap().clone();
    assert!(!asked.is_empty(), "setup: the engine asked the messages' bytes");
    for a in &asked {
        assert!(
            a.bytes <= GROUP_BOUND,
            "CM8b: the messages' bytes are asked in groups of at most 64 MiB; one command asked {} bytes ({} MiB): {}",
            a.bytes,
            a.bytes / MIB,
            a.shown
        );
    }
    let served = servers.one.served_light_since(0);
    for (k, a) in asked.iter().enumerate().skip(1) {
        let mut whole = served_whole(&served[..a.served.min(served.len())], "INBOX");
        whole.sort_unstable();
        whole.dedup();
        assert!(
            a.stored >= whole.len(),
            "CM8b: each group is kept before the next is asked; when group {} was asked, the store held {} message(s), \
             while the whole bytes of {} had been served",
            k + 1,
            a.stored,
            whole.len()
        );
    }
    for (m, raw) in MARKERS.iter().zip(&raws) {
        let s = the_stored(&persona.store, m);
        assert!(original(&persona.store, &s) == *raw, "the message {m:?} is kept whole, its original as served");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_a_fetch_that_fails_after_its_first_group_keeps_that_group_and_its_cursor_stands_after_it() {
    let servers = Servers::start().await;
    let device = Device::new("cm8b-first-group", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    let (sizes, _raws) = three_of_30_mib(&servers);
    let asked = record_groups(&servers, &persona.store, sizes.clone(), Some(2));
    let r = account.try_sync().await;
    servers.one.stop_interfering();
    let asked = asked.lock().unwrap().clone();
    assert!(
        asked.len() >= 2,
        "CM8b: 90 MiB in groups of at most 64 MiB is asked in two commands at least; it was asked in {}: {:?}",
        asked.len(),
        asked.iter().map(|a| &a.shown).collect::<Vec<_>>()
    );
    assert!(r.is_err(), "setup: the connection closed at the second group, the fetch fails");
    let first: Vec<u32> = asked[0].uids.clone();
    assert!(!first.is_empty(), "setup: the first group names messages");
    let by_uid = |uid: u32| MARKERS[sizes.iter().position(|(u, _)| *u == uid).unwrap()];
    for uid in &first {
        assert_eq!(
            stored_with(&persona.store, by_uid(*uid)).len(),
            1,
            "CM8b: a fetch that fails after a group has kept it; {:?} (UID {uid}) of the first group is not stored",
            by_uid(*uid)
        );
    }
    for (uid, _) in sizes.iter().filter(|(u, _)| !first.contains(u)) {
        assert!(stored_with(&persona.store, by_uid(*uid)).is_empty(), "setup: {:?}, not in the first group, was not fetched", by_uid(*uid));
    }
    let c = persona.store.cursor(&account.id, "INBOX").expect("CM8b: the folder's cursor stands after the last message kept; INBOX has no cursor");
    assert_eq!(c.uid_validity, servers.one.uid_validity(USER_ONE, "INBOX"), "the cursor's UIDVALIDITY is the folder's");
    assert_eq!(
        c.last_uid,
        *first.iter().max().unwrap(),
        "CM8b: the folder's cursor stands after the last message kept, the first group's last"
    );

    // Nothing is lost between two groups: the next fetch brings the rest, none twice.
    let from = servers.one.served_count();
    account.sync().await;
    for m in MARKERS {
        the_stored(&persona.store, m);
    }
    let again: Vec<u32> = servers.one.served_light_since(from).iter().filter(|s| first.contains(&s.uid)).map(|s| s.uid).collect();
    assert!(again.is_empty(), "CM8b: none is fetched twice; the first group's UIDs {again:?} were fetched again");
}

/// The UIDs (by `MARKERS_FIVE`' places) of the messages the store holds, each original read once.
fn stored_five(store: &sovereign_comms::mail::MailStore, uids: &[u32]) -> Vec<u32> {
    let mut out = Vec::new();
    for m in store.messages() {
        let raw = original(store, &m);
        let head = &raw[..raw.len().min(600)];
        for (i, marker) in MARKERS_FIVE.iter().enumerate() {
            if contains(head, marker) {
                out.push(uids[i]);
            }
        }
    }
    out.sort_unstable();
    out
}

const MARKERS_FIVE: [&str; 5] = ["cm8b announced one#", "cm8b announced two#", "cm8b announced three#", "cm8b announced four#", "cm8b announced five#"];

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_five_messages_announced_at_1_kib_and_sent_at_30_mib_are_kept_by_the_bytes_that_arrive() {
    let servers = Servers::start().await;
    let device = Device::new("cm8b-announced-small", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    let mut uids = Vec::new();
    for m in MARKERS_FIVE {
        let date = ago(1);
        let raw = mail_of_size(m, SIZE, date);
        uids.push(servers.one.deliver_announcing_size(USER_ONE, "INBOX", &raw, date, 1_024));
    }
    let per_group = (GROUP_BOUND / SIZE) as usize;

    let mut kept: Vec<u32> = Vec::new();
    for round in 1..=MARKERS_FIVE.len() {
        if kept.len() == uids.len() {
            break;
        }
        let counts = Arc::new(Mutex::new(Vec::new()));
        let (c, store) = (counts.clone(), persona.store.clone());
        servers.one.interfere(move |cmd, _| {
            if asks_bodies(cmd) && cmd.open.as_ref().is_some_and(|(m, _)| m.eq_ignore_ascii_case("INBOX")) {
                c.lock().unwrap().push(store.messages().len());
            }
            None
        });
        account.sync().await;
        servers.one.stop_interfering();
        let mut counts = counts.lock().unwrap().clone();
        counts.push(persona.store.messages().len());
        for w in counts.windows(2) {
            let group = w[1].saturating_sub(w[0]);
            assert!(
                group <= per_group,
                "CM8b: no group keeps more than 64 MiB, counted by the bytes that arrive (each message 30 MiB, announced 1 KiB); fetch {round} kept {group} messages in one group (store counts at each body-asking command, then the end: {counts:?})"
            );
        }
        let now = stored_five(&persona.store, &uids);
        let new: Vec<u32> = now.iter().copied().filter(|u| !kept.contains(u)).collect();
        let waiting: Vec<u32> = uids.iter().copied().filter(|u| !kept.contains(u)).collect();
        assert!(!new.is_empty(), "CM8b: the next fetches bring the rest; fetch {round} kept none of {waiting:?}");
        assert_eq!(
            new,
            waiting[..new.len()].to_vec(),
            "CM8b: a message not kept by this fetch is followed by none kept after it in the folder; fetch {round} kept {new:?} of {waiting:?}"
        );
        kept = now;
        let c = persona.store.cursor(&account.id, "INBOX").expect("INBOX's cursor");
        assert_eq!(
            c.last_uid,
            *kept.last().unwrap(),
            "CM8b: the cursor stands before the first not kept, after the last kept (fetch {round})"
        );
    }
    assert_eq!(kept, uids, "CM8b: the next fetches bring the rest, none skipped");
    assert_eq!(persona.store.messages().len(), uids.len(), "CM8b: none stored twice");
}
