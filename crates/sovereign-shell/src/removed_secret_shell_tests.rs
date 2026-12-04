//! **A secret she removes: Previous values offers no « Restore » for it**, in the native shell (spec
//! ch. 05, *Previous values*, v2.0.214; decided by the project owner, 2026-11-28: « Un seul geste pour
//! tous les appareils »): « When the copy that arrives is a PII record removed on another device,
//! Previous values keeps the line, which device and when, without the value it replaced, and offers
//! no « Restore » for it ».
//!
//! **How it is read here** (the implementer may report a reading as wrong, not edit it):
//! - The shell's list of previous values is `panels::load_previous_values`, which the window shows;
//!   a line offers « Restore » when its row's `can_restore` holds (`previous_value_buttons`).
//! - A line of a PII record marked deleted is listed, and does not offer « Restore »; the line of a
//!   live PII record and a thread's line still do, as today.
//! - The previous value itself is stashed here as the sync stashes one
//!   (`GraphDB::stash_row_recovery`); what it holds is `sovereign-p2p`'s
//!   (`tests/removed_secret_previous_values.rs`).
//!
//! **The seam:** `sovereign_p2p::sync_service::previous_value_offers_restore` (signature and guarantee
//! in `sovereign-p2p`'s `tests/removed_secret_previous_values.rs`), from which the shell takes its
//! `can_restore`. The app's list of previous values takes it from the same seam (not held here).
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::collections::HashMap;
use std::sync::Arc;

use sovereign_ai::docs_host::testing;
use sovereign_db::schema::{PiiKind, PiiRecord, ReviewState, Thread};
use sovereign_db::GraphDB;

/// A personal-data record with `label`, and a previous value of it as the sync stashes one, from
/// another device. Returns the record's id.
async fn record_with_a_previous_value(db: &Arc<dyn GraphDB>, label: &str) -> String {
    let rec = db
        .create_pii_record(PiiRecord {
            id: None,
            kind: PiiKind::Password,
            value_encrypted: "c2VhbGVk".into(),
            value_nonce: "bm9uY2U=".into(),
            label: Some(label.into()),
            entity_id: None,
            stored_secret: true,
            confidence: 1.0,
            sources: vec![],
            discovered_at: chrono::Utc::now(),
            last_revealed_at: None,
            use_count: 0,
            review_state: ReviewState::Confirmed,
            review_stamp: None,
            deleted_at: None,
        })
        .await
        .unwrap();
    let id = rec.id_string().unwrap();
    db.stash_row_recovery(&id, "pii_record", "c2VhbGVkLXByaW9y", "bm9uY2UtcHJpb3I=", "12D3KooWAnotherDevice").await.unwrap();
    id
}

#[test]
fn a_removed_secrets_line_is_listed_and_offers_no_restore() {
    std::env::set_var("SOVEREIGN_DATA_DIR", std::env::temp_dir().join(format!("sov-removed-secret-shell-{}", std::process::id())));
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let db: Arc<dyn GraphDB> = testing::encrypted_memory_store("removed-secret-shell").await;
        let removed = record_with_a_previous_value(&db, "removed login").await;
        db.soft_delete_pii_record(&removed).await.unwrap();
        record_with_a_previous_value(&db, "live login").await;
        let t = db.create_thread(Thread::new("Work".into(), String::new())).await.unwrap();
        db.stash_row_recovery(&t.id_string().unwrap(), "thread", "c2VhbGVkLXRocmVhZA==", "bm9uY2UtdGhyZWFk", "12D3KooWAnotherDevice")
            .await
            .unwrap();

        let panel = crate::panels::load_previous_values(&db, &HashMap::new()).await;
        assert_eq!(panel.rows.len(), 3, "every line is listed, the removed secret's too");
        for r in db.list_pending_row_recoveries().await.unwrap() {
            let row = panel.rows.iter().find(|x| Some(&x.id) == r.id_string().as_ref()).expect("each line is in the window");
            if r.row_id == removed {
                assert!(!row.can_restore, "the line of a secret she removed offers « Restore »");
            } else {
                assert!(row.can_restore, "the line of {} ({}) no longer offers « Restore »", r.row_id, r.table);
            }
        }
    });
    rt.shutdown_background();
}
