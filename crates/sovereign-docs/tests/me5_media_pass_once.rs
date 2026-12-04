//! ME5 (spec ch. 03, *One pass, one report, whichever path runs it*, v2.0.161):
//! "Whichever runs first, the pass at unlock or the one a received state waits
//! for, its report is the one the notice says and the record keeps. [...] The
//! pass runs to completion once per store. The other path finds it done, and
//! does not run it again."
//!
//! The spec's tests: a received state arrives before the pass at unlock starts,
//! on a store with media to copy: the notice says the number copied and the
//! number not copied; the record holds the same numbers; the pass ran once. The
//! same with the pass at unlock first.
//!
//! The pass at unlock is what a host spawns (`media_pass_task`, its notice given
//! to `notify`); a received state enters by `apply_wire`. The format conversion
//! has completed first, so the completion record can be written (its condition,
//! unchanged by ME5). "Ran once" is read on the fake media files: each outside
//! path's first bytes are read once, and a file is read in full once at most.
//!
//! Written before the code by the test author of lot F; whoever implements does
//! not edit this file. A test that looks wrong is reported.

mod common;

use std::sync::{Arc, Mutex};

use common::wire::*;
use common::*;
use serde_json::Value;
use sovereign_docs::{
    media_pass_task, run_media_pass_at_unlock, run_unlock_migration, unlock_migration_complete, MediaMigrationReport,
    MediaPassRun, MEDIA_PASS_RECORD_KEY,
};
use sovereign_db::GraphDB as _;

const H1: &str = "1111111111111111111111111111111111111111111111111111111111111111";
const H2: &str = "2222222222222222222222222222222222222222222222222222222222222222";
const H3: &str = "3333333333333333333333333333333333333333333333333333333333333333";
const H4: &str = "4444444444444444444444444444444444444444444444444444444444444444";
const H5: &str = "5555555555555555555555555555555555555555555555555555555555555555";

const A: &str = "C:/Users/someone/Pictures/a.png";
const B: &str = "C:/Users/someone/Pictures/b.png";
const GONE1: &str = "C:/Users/someone/Pictures/gone-one.png";
const GONE2: &str = "C:/Users/someone/Pictures/gone-two.png";
const OTHER: &str = "C:/Users/someone/Pictures/other.png";
const PATHS: [&str; 5] = [A, B, GONE1, GONE2, OTHER];

/// A store whose one document from before the update names five outside
/// paths: two files match their recorded hash (copied), two are gone and one
/// changed since (not copied). The format conversion has completed.
async fn store_with_media(tag: &str) -> Stack {
    let s = Stack::new(tag).await;
    s.media.put(A, H1);
    s.media.put(B, H2);
    s.media.put(OTHER, H3); // the block recorded H4
    s.legacy(
        "Holiday",
        &v2(vec![
            text_block(1, "x"),
            image_block(2, A, Some(H1)),
            image_block(3, B, Some(H2)),
            image_block(4, GONE1, Some(H4)),
            image_block(5, GONE2, Some(H5)),
            image_block(6, OTHER, Some(H4)),
        ]),
    )
    .await;
    run_unlock_migration(&s.svc).await.unwrap();
    assert!(unlock_migration_complete(&s.svc).await.unwrap(), "test setup: the format conversion has completed");
    s
}

/// What the notice says after a pass that copied 2 and could not copy 3.
fn expected_notice() -> String {
    MediaPassRun::Ran { report: MediaMigrationReport { copied: 2, neutralised: 3 }, recorded: true }
        .notice()
        .expect("test setup: a pass that copied and neutralised has a notice")
}

/// The pass at unlock as a host spawns it; returns every notice it gave.
async fn pass_at_unlock(s: &Stack) -> Vec<String> {
    let said = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = said.clone();
    media_pass_task(s.svc.clone(), move |text| sink.lock().unwrap().push(text)).await;
    let out = said.lock().unwrap().clone();
    out
}

/// A received state: a new document from the phone.
async fn receive(s: &Stack) {
    s.svc
        .apply_wire(remote_text("document:me5-received", "From the phone", "x", "phone"), meta(Some(stamp(s, 0, 0, "phone")), None))
        .await
        .unwrap();
}

/// The completion record holds the report's numbers.
async fn record_holds(s: &Stack, copied: u64, neutralised: u64) {
    let raw = s.edb.get_store_record(MEDIA_PASS_RECORD_KEY).await.unwrap().expect("the completion record is written");
    let v: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(v["copied"], Value::from(copied), "the record keeps the number copied: {raw}");
    assert_eq!(v["neutralised"], Value::from(neutralised), "the record keeps the number not copied: {raw}");
}

/// The pass ran once: every outside path's first bytes read once, and no file
/// read in full more than once.
fn ran_once(s: &Stack) {
    for p in PATHS {
        let sniffs = s.media.sniffed().iter().filter(|(q, _)| q == p).count();
        assert!(sniffs <= 1, "{p}: its first bytes read {sniffs} times");
        let full = s.media.verified().iter().filter(|q| *q == p).count();
        assert!(full <= 1, "{p}: read in full {full} times");
    }
    for p in [A, B, OTHER] {
        assert!(s.media.sniffed().iter().any(|(q, _)| q == p), "test setup: the pass read {p}'s first bytes");
    }
    assert_eq!(s.media.in_store().len(), 2, "the two matching files copied into the store, once");
}

// ME5: a received state arrives before the pass at unlock starts. The pass it waits for is the one whose report the notice says and the record keeps; the pass at unlock finds it done.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn me5_received_state_first_its_pass_is_the_one_reported() {
    let s = store_with_media("me5-received-first").await;
    receive(&s).await;
    let said = pass_at_unlock(&s).await;
    assert_eq!(said, vec![expected_notice()], "the notice says 2 copied and 3 not copied, once");
    record_holds(&s, 2, 3).await;
    ran_once(&s);
    assert_eq!(
        run_media_pass_at_unlock(&s.svc).await.unwrap(),
        MediaPassRun::AlreadyComplete,
        "a later unlock finds the pass done"
    );
}

// ME5: the pass at unlock first, then a received state. The same report, the same record; the received state finds the pass done.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn me5_pass_at_unlock_first_its_pass_is_the_one_reported() {
    let s = store_with_media("me5-unlock-first").await;
    let said = pass_at_unlock(&s).await;
    receive(&s).await;
    assert_eq!(said, vec![expected_notice()], "the notice says 2 copied and 3 not copied, once");
    record_holds(&s, 2, 3).await;
    ran_once(&s);
    assert_eq!(
        run_media_pass_at_unlock(&s.svc).await.unwrap(),
        MediaPassRun::AlreadyComplete,
        "a later unlock finds the pass done"
    );
}
