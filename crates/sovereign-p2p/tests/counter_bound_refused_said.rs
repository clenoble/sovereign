//! **A change refused for its counter is said to her** (decided since spec v2.0.217: Decision made
//! by Claude Fable 5.2 (2026-11-29), based on principles set by the project owner (2026-11-14)):
//! a change refused for its counter is said to her, once per device and per session, where changes
//! from her devices are said (ch. 05's alerts), with nothing applied, and in the accessibility tree
//! as on screen. This file holds the sync layer's part only: that the refusal reaches the host once
//! per device and per session, naming the device, nothing applied. How the host shows it, in the
//! words of spec v2.0.218 and in the tree: `sovereign-shell`, `src/refused_change_said_tests.rs`.
//!
//! The refusal itself, and the readings of « past the bound », « rejected », the devices and the
//! rows: `counter_bound_new_rows.rs`.
//!
//! **Readings** (the implementer may report one as wrong, not edit it):
//! - « Once per device and per session »: a session is one life of the row sync service (the hosts
//!   build it at each unlock); within it, the host is told once per sending device, at the first of
//!   its rows refused for its counter, whatever the number of rows, rounds or tables after it.
//! - « Nothing applied »: every refused row is absent from her store.
//! - Nothing is said for a row applied, nor for a row refused for another reason (a replay).
//!
//! **The seams:**
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `sovereign_p2p::sync_service::RowsRefused` | `pub trait RowsRefused: Send + Sync { fn rows_refused(&self, device: &str); }` | what the host does to say it; `device` is the sending device's peer id as `apply_rows` receives it (the host names it as her paired list does) |
//! | `SyncService::on_rows_refused` | `pub fn on_rows_refused(&self, hook: Arc<dyn RowsRefused>)` | the hook is called once per sending device in this service's life, the first time a row from that device is refused for its counter; never for a row applied, nor for a row refused for another reason |
//! | the version store's file, the devices | as `counter_bound_new_rows.rs` names them | |
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

mod counter_bound_common;
mod doc_harness;

use std::sync::{Arc, Mutex};

use sovereign_p2p::protocol::sync::SyncTable;
use sovereign_p2p::sync_service::{RowApplyReport, RowsRefused};

use counter_bound_common::*;

// ----------------------------------------------------- said once, nothing applied --

#[derive(Default)]
struct Said(Mutex<Vec<String>>);

impl RowsRefused for Said {
    fn rows_refused(&self, device: &str) {
        self.0.lock().unwrap().push(device.to_string());
    }
}

/// A change refused for its counter is said once per device and per session, with nothing applied;
/// a row applied, or refused for another reason, says nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_change_is_said_once_per_device_and_per_session_and_nothing_applied() {
    let her = device("said-her", 0xB2, HER_CLOCK).await;
    let honest = device("said-honest", 0xA1, 0).await;
    pair(&her, &honest);
    let said = Arc::new(Said::default());
    her.sync.on_rows_refused(said.clone());

    // A row applied says nothing.
    let id = make_row(&honest, SyncTable::Entity, "said-honest").await;
    let r = rows(&honest, &her, SyncTable::Entity, &[id]).await;
    assert_eq!(apply(&her, &honest, SyncTable::Entity, r).await.written, 1, "setup: an honest row applies");
    // A row refused for another reason (a replay of it: it loses the comparison) says nothing.
    let id2 = make_row(&honest, SyncTable::Contact, "said-replay").await;
    let r = rows(&honest, &her, SyncTable::Contact, &[id2]).await;
    assert_eq!(apply(&her, &honest, SyncTable::Contact, r.clone()).await.written, 1);
    assert_eq!(apply(&her, &honest, SyncTable::Contact, r).await.written, 0, "setup: a replay is skipped");
    assert!(said.0.lock().unwrap().is_empty(), "nothing is said for a row applied, nor for one refused for another reason");

    // One far device: three rows over two rounds and two tables.
    let far = device("said-far", 0xC3, u64::MAX / 2).await;
    pair(&her, &far);
    let mut far_ids = Vec::new();
    for (i, table) in [SyncTable::Entity, SyncTable::Entity, SyncTable::Contact].into_iter().enumerate() {
        let fid = make_row(&far, table, &format!("said-far-{i}")).await;
        let sent = rows(&far, &her, table, &[fid.clone()]).await;
        assert_eq!(apply(&her, &far, table, sent).await.written, 0, "the far device's row {i} is refused, nothing applied");
        assert!(!holds(&her, table, &fid).await, "the far device's row {i} is not in her store");
        far_ids.push((table, fid));
    }
    assert_eq!(
        *said.0.lock().unwrap(),
        vec![far.peer.to_string()],
        "a change refused for its counter is said once for the device, whatever the number of its rows refused this session"
    );

    // A second far device is said once too, naming it.
    let other_far = device("said-far-two", 0xD4, u64::MAX / 2).await;
    pair(&her, &other_far);
    for i in 0..2 {
        let fid = make_row(&other_far, SyncTable::Entity, &format!("said-other-{i}")).await;
        let sent = rows(&other_far, &her, SyncTable::Entity, &[fid]).await;
        assert_eq!(apply(&her, &other_far, SyncTable::Entity, sent).await.written, 0);
    }
    assert_eq!(
        *said.0.lock().unwrap(),
        vec![far.peer.to_string(), other_far.peer.to_string()],
        "each device whose change is refused is said once, by its own name"
    );

    // The next session (a new unlock builds the service again): said again, once.
    let next = service(&her.db, &her.docs, her.seed, &her.versions);
    next.add_pair_key(far.peer.to_string(), PAIR_KEY);
    let said_next = Arc::new(Said::default());
    next.on_rows_refused(said_next.clone());
    for i in 0..2 {
        let fid = make_row(&far, SyncTable::Entity, &format!("said-next-{i}")).await;
        let sent = rows(&far, &her, SyncTable::Entity, &[fid.clone()]).await;
        let RowApplyReport { written, .. } = next.apply_rows(SyncTable::Entity, sent, &far.peer).await.unwrap();
        assert_eq!(written, 0, "refused in the next session too");
        assert!(!holds(&her, SyncTable::Entity, &fid).await);
    }
    assert_eq!(*said_next.0.lock().unwrap(), vec![far.peer.to_string()], "in the next session, said once again for the device");
    for (table, fid) in far_ids {
        assert!(!holds(&her, table, &fid).await, "nothing of the refused changes was applied");
    }
}
