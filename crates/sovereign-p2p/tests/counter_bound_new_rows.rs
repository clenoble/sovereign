//! **The counter's bound for a row new on this device** (spec ch. 05, *Rows: signed Lamport
//! last-writer-wins*, v2.0.217):
//!
//! « A row is rejected when unsigned or badly signed, when its author is not the verified sender,
//! when its counter advances implausibly far beyond what this device has seen, or when its timestamp
//! exceeds the future-skew bound. […]
//! - The counter's bound holds for a row new on this device as for a row it already holds, in every
//!   table, threads included: no remote row, created or overwritten, moves this device's clock past
//!   the bound, and the clock never wraps.
//! - Its tests: a new row, in each table, whose counter is past the bound is rejected and leaves the
//!   clock unchanged; after it, her next edit still wins; a clock at its maximum does not wrap. »
//!
//! What is said to her of a change refused for its counter: `counter_bound_refused_said.rs`.
//!
//! **How it is read here** (the implementer may report a reading as wrong, not edit it):
//! - Her devices are each an encrypted in-memory store with its document service (threads are written
//!   only through it) and a row sync service, paired by a shared pair key; rows move as `node.rs`
//!   moves them, `get_rows` on the sender, `apply_rows` on the receiver, the real sealed and signed
//!   envelopes. No network.
//! - « A paired device » that sends a counter past the bound is one whose own clock is already far
//!   ahead: its version store starts there (the store's file, as it persists today, written before
//!   the device opens it), so its own `get_rows` stamps and signs the row with that counter. Nothing
//!   is forged after signing, so a refusal cannot come from a bad signature.
//! - « Implausibly far beyond what this device has seen »: `u64::MAX` and `u64::MAX / 2`, on a device
//!   whose clock is small. The bound's value is the implementer's; a plausible counter (a fresh
//!   device's first stamps) is still accepted, in every table (a control in each test, so that a
//!   refusal of every new row, or a row of a table that cannot be created here, cannot pass).
//! - « Rejected »: not written (`RowApplyReport::written` does not count it) and absent from the
//!   receiver's store afterwards.
//! - « Leaves the clock unchanged »: the receiver's clock as it persists (its version store's file,
//!   read back) is what it was before, and the receiver's next local stamp is the one right after it.
//! - « Every table »: every `SyncTable` (an exhaustive match below fails to compile when a table is
//!   added, so it cannot be left out). The append-only tables (share records, milestones,
//!   relationships) are held too: the contract says each table.
//! - « Her next edit still wins »: a row both devices hold; after a refused row, she edits it on her
//!   device; her row then wins on the other device, and a replay of the version that device held
//!   before does not undo her edit on hers.
//! - « A clock at its maximum does not wrap »: a device whose clock is `u64::MAX` (its file) stamps a
//!   local edit; a stamp it gives is never below its clock (so never 0), and its clock as it persists
//!   stays `u64::MAX`. Refusing to stamp (an error, or the row left out) is not a wrap and is allowed.
//!   In a debug build an overflow panics: a panic here is a failure, and in a test of its own, a
//!   panic must not leave the sync layer unusable for the calls after it (a poisoned lock).
//!
//! **The seams:**
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | the version store's file | `{"own_counter": N, "rows": {}}`, read by `VersionStore::load_or_default`, as it persists today | a device opened on it starts with its clock at N |
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

mod counter_bound_common;
mod doc_harness;

use chrono::Utc;
use sovereign_db::schema::MailAddition;
use sovereign_db::GraphDB;
use sovereign_p2p::protocol::sync::SyncTable;
use sovereign_p2p::sync_service::RowApplyReport;

use counter_bound_common::*;

// ---------------------------------------------------- a new row, each table --

/// A new row of `table` past the bound is rejected and leaves her clock unchanged; a plausible new
/// row of the same table is accepted.
async fn a_new_row_past_the_bound_is_rejected(table: SyncTable) {
    let name = format!("{table:?}").to_lowercase();
    let her = device(&format!("her-{name}"), 0xB2, HER_CLOCK).await;
    let honest = device(&format!("honest-{name}"), 0xA1, 0).await;
    pair(&her, &honest);

    // The control: a fresh device's row, its counter plausible, is created here.
    let id = make_row(&honest, table, &format!("honest-{name}")).await;
    let sent = rows(&honest, &her, table, &[id.clone()]).await;
    assert_eq!(sent.len(), 1, "setup: the honest device sends its {table:?} row");
    let RowApplyReport { written, .. } = apply(&her, &honest, table, sent).await;
    assert_eq!(written, 1, "control: a new {table:?} row with a plausible counter is created here");
    assert!(holds(&her, table, &id).await, "control: the new {table:?} row is in her store");

    let before = clock_on_disk(&her.versions);
    for (i, counter) in FAR.into_iter().enumerate() {
        let (far, id, sent) = far_row(&her, table, counter, &format!("{name}{i}")).await;
        let RowApplyReport { written, .. } = apply(&her, &far, table, sent).await;
        assert_eq!(written, 0, "a new {table:?} row whose counter ({counter}) is past the bound is rejected (ch. 05)");
        assert!(!holds(&her, table, &id).await, "the rejected {table:?} row (counter {counter}) is not in her store");
        assert_eq!(clock_on_disk(&her.versions), before, "a rejected {table:?} row (counter {counter}) leaves her clock unchanged");
    }
    let next = next_stamp(&her, &honest, &name).await;
    assert_eq!(next, before + 1, "her next stamp follows her clock as it was, unmoved by the rejected {table:?} rows");
}

macro_rules! each_table {
    ($($test:ident => $table:ident),* $(,)?) => {
        $(
            #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
            async fn $test() {
                a_new_row_past_the_bound_is_rejected(SyncTable::$table).await;
            }
        )*
    };
}

each_table!(
    a_new_thread_row_past_the_bound_is_rejected => Thread,
    a_new_entity_row_past_the_bound_is_rejected => Entity,
    a_new_pii_record_row_past_the_bound_is_rejected => PiiRecord,
    a_new_share_record_row_past_the_bound_is_rejected => ShareRecord,
    a_new_contact_row_past_the_bound_is_rejected => Contact,
    a_new_message_row_past_the_bound_is_rejected => Message,
    a_new_conversation_row_past_the_bound_is_rejected => Conversation,
    a_new_milestone_row_past_the_bound_is_rejected => Milestone,
    a_new_relationship_row_past_the_bound_is_rejected => Relationship,
    a_new_suggested_link_row_past_the_bound_is_rejected => SuggestedLink,
    a_new_mail_addition_row_past_the_bound_is_rejected => MailAddition,
);

#[test]
fn every_table_has_its_test() {
    // The list above names eleven tables; `every_table` is exhaustive over `SyncTable`.
    assert_eq!(every_table().len(), 11, "a table was added to the row sync: give it its test above");
}

// ------------------------------------------------------ a held thread row --

/// Threads included, a row she already holds: a thread row whose counter is past the bound is
/// rejected even when its thread stamp would win, and her clock stays.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_held_thread_row_past_the_bound_is_rejected_even_with_a_winning_stamp() {
    let her = device("held-thread-her", 0xB2, HER_CLOCK).await;
    let honest = device("held-thread-honest", 0xA1, 0).await;
    let far = device("held-thread-far", 0xC3, u64::MAX - 1).await;
    pair(&her, &honest);
    pair(&far, &honest);
    pair(&her, &far);

    let tid = honest.docs.thread_create("Her thread", "").await.unwrap();
    let r = rows(&honest, &her, SyncTable::Thread, &[tid.clone()]).await;
    assert_eq!(apply(&her, &honest, SyncTable::Thread, r).await.written, 1, "setup: she holds the thread");
    let r = rows(&honest, &far, SyncTable::Thread, &[tid.clone()]).await;
    assert_eq!(apply(&far, &honest, SyncTable::Thread, r).await.written, 1, "setup: the far device holds it too");

    // The far device renames it later (a stamp that wins), and stamps the row with its own counter.
    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    far.docs.thread_update(&tid, Some("Renamed far ahead"), None).await.unwrap();
    let sent = rows(&far, &her, SyncTable::Thread, &[tid.clone()]).await;
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].version_counter, u64::MAX, "setup: the far device's counter");

    let before = clock_on_disk(&her.versions);
    let RowApplyReport { written, .. } = apply(&her, &far, SyncTable::Thread, sent).await;
    assert_eq!(written, 0, "a held thread's row whose counter is past the bound is rejected, threads included (ch. 05)");
    assert_eq!(her.db.get_thread(&tid).await.unwrap().name, "Her thread", "the thread she holds is unchanged");
    assert_eq!(clock_on_disk(&her.versions), before, "the rejected thread row leaves her clock unchanged");
    assert_eq!(next_stamp(&her, &honest, "held-thread").await, before + 1, "her next stamp follows her clock as it was");
}

// ----------------------------------------------- her next edit still wins --

/// A row both devices hold; a far row refused; she edits the row on her device: her edit wins on
/// the other device, and a replay of what that device held before does not undo it on hers.
async fn her_next_edit_still_wins(table: SyncTable) {
    let name = format!("{table:?}").to_lowercase();
    let her = device(&format!("edit-her-{name}"), 0xB2, 0).await;
    let honest = device(&format!("edit-honest-{name}"), 0xA1, 0).await;
    pair(&her, &honest);

    let id = make_row(&honest, table, &format!("shared-{name}")).await;
    let held_before = rows(&honest, &her, table, &[id.clone()]).await;
    assert_eq!(apply(&her, &honest, table, held_before.clone()).await.written, 1, "setup: she holds the row");

    let (far, far_id, sent) = far_row(&her, table, u64::MAX, &format!("edit{name}")).await;
    assert_eq!(apply(&her, &far, table, sent).await.written, 0, "the far row is rejected");
    assert!(!holds(&her, table, &far_id).await);

    // Her edit, on her device.
    let edited = "Her own edit";
    match table {
        SyncTable::Entity => {
            her.db.update_entity(&id, Some(edited), None, None, None, None, None, None).await.unwrap();
        }
        SyncTable::Contact => {
            her.db.update_contact(&id, Some(edited), None, None).await.unwrap();
        }
        SyncTable::MailAddition => {
            her.db
                .put_mail_addition(&id, MailAddition { id: None, value: edited.into(), value_nonce: None, modified_at: Utc::now(), deleted_at: None })
                .await
                .unwrap();
        }
        other => unreachable!("no edit written for {other:?}"),
    }
    let read = |d: &Dev| {
        let (db, id) = (d.db.clone(), id.clone());
        async move {
            match table {
                SyncTable::Entity => db.get_entity(&id).await.unwrap().name,
                SyncTable::Contact => db.get_contact(&id).await.unwrap().name,
                SyncTable::MailAddition => db.get_mail_addition(&id).await.unwrap().value,
                _ => unreachable!(),
            }
        }
    };

    let hers = rows(&her, &honest, table, &[id.clone()]).await;
    assert_eq!(hers.len(), 1, "her edited row is sent");
    let RowApplyReport { written, .. } = apply(&honest, &her, table, hers).await;
    assert_eq!(written, 1, "her next edit after a refused row still wins on her other device ({table:?})");
    assert_eq!(read(&honest).await, edited, "her other device holds her edit ({table:?})");

    let _ = apply(&her, &honest, table, held_before).await;
    assert_eq!(read(&her).await, edited, "a replay of the version held before does not undo her edit ({table:?})");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn her_next_edit_of_an_entity_still_wins_after_a_refused_row() {
    her_next_edit_still_wins(SyncTable::Entity).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn her_next_edit_of_a_contact_still_wins_after_a_refused_row() {
    her_next_edit_still_wins(SyncTable::Contact).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn her_next_edit_of_a_mail_addition_still_wins_after_a_refused_row() {
    her_next_edit_still_wins(SyncTable::MailAddition).await;
}

// ------------------------------------------------- a clock at its maximum --

/// Her device's clock at `u64::MAX`: a local edit is stamped without wrapping.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_clock_at_its_maximum_does_not_wrap() {
    let her = device("max-her", 0xB2, u64::MAX).await;
    let other = device("max-other", 0xA1, 0).await;
    pair(&her, &other);
    let id = make_row(&her, SyncTable::Entity, "at-max").await;

    let (sync, peer, ids) = (her.sync.clone(), other.peer, vec![id]);
    let task = tokio::spawn(async move { sync.get_rows(SyncTable::Entity, &ids, &peer).await });
    match task.await {
        Err(e) => panic!("a clock at its maximum: stamping a local edit panicked ({e}); the clock must never wrap (ch. 05)"),
        Ok(Ok(sent)) => {
            for r in &sent {
                assert!(r.version_counter >= u64::MAX, "a clock at its maximum wrapped: the edit was stamped {}", r.version_counter);
            }
        }
        // Refusing to stamp is not a wrap.
        Ok(Err(_)) => {}
    }
    assert_eq!(clock_on_disk(&her.versions), u64::MAX, "a clock at its maximum stays there as it persists (never wraps to 0)");
}

/// A panic while stamping must not leave the sync layer unusable: every call after it still answers.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_clock_at_its_maximum_does_not_leave_later_sync_calls_failing() {
    let her = device("poison-her", 0xB2, u64::MAX).await;
    let other = device("poison-other", 0xA1, 0).await;
    pair(&her, &other);
    let e1 = make_row(&her, SyncTable::Entity, "poison-one").await;
    let e2 = make_row(&her, SyncTable::Entity, "poison-two").await;
    let incoming_id = make_row(&other, SyncTable::Entity, "poison-incoming").await;
    let incoming = rows(&other, &her, SyncTable::Entity, &[incoming_id]).await;

    let mut panicked: Vec<&str> = Vec::new();
    let (s, p) = (her.sync.clone(), other.peer);
    if tokio::spawn(async move { s.get_rows(SyncTable::Entity, &[e1], &p).await.map(|_| ()) }).await.is_err() {
        panicked.push("stamping a first local edit");
    }
    let (s, p) = (her.sync.clone(), other.peer);
    if tokio::spawn(async move { s.apply_rows(SyncTable::Entity, incoming, &p).await.map(|_| ()) }).await.is_err() {
        panicked.push("applying a row from her other device, after it");
    }
    let (s, p) = (her.sync.clone(), other.peer);
    if tokio::spawn(async move { s.get_rows(SyncTable::Entity, &[e2], &p).await.map(|_| ()) }).await.is_err() {
        panicked.push("stamping a second local edit, after it");
    }
    let s = her.sync.clone();
    if tokio::spawn(async move { s.build_manifest().await.map(|_| ()) }).await.is_err() {
        panicked.push("building the manifest, after it");
    }
    assert!(panicked.is_empty(), "a clock at its maximum: these sync calls panicked (no overflow, no poisoned lock): {panicked:?}");
}
