//! **A fetched message's scan follows what it finds — contract C-PHONE, PH5, and ch. 09's mail ingest** (spec
//! ch. 09): « A long text's detection follows the number of its candidates. » The mail ingest is one of the places
//! detection runs (PH6): every fetched message passes through it, in the fetch.
//!
//! Written for v0.0.15's targeted audit (2026-12-19): the ingest matched each distinct value it found against every
//! place a value stands in the message, so a message of many distinct values, each written several times, cost the
//! product of the two. These tests hold the guarantee, not the audit's scenario: multiply the distinct values by four,
//! the places with them, and the scan costs about four times as much, not sixteen.
//!
//! **Readings of this file's, not the contract's words** (the implementer may report one as wrong, not edit it):
//! - « Follows the number of its candidates » is read on two messages of the same shape: `U` distinct addresses, each
//!   written 40 times, and `4U` of them, each written 40 times. A scan that follows what it finds, its records written
//!   included, takes about four times as long for the second; the test allows six times, plus ten seconds, and
//!   waits that long on a thread of its own, so a cost that grows with the square fails instead of hanging.
//! - **Measured on `ae65f767`, before any mend** (2026-12-19, debug build): 2,000 distinct addresses took 12.0 s,
//!   8,000 took 114.2 s (9.5 times). Read as `a + q` and `4a + 16q`: about 6.5 s that grows with the length and
//!   5.5 s that grows with the square. A scan that follows what it finds takes about 26 s for the second.
//! - The scan is the public mail ingest (`pii::mail::RegexMailIngest`, through `MailIngestHook::tokenise`, as the
//!   engine calls it on each fetched message), over an encrypted store in memory, each message on a fresh store.
//! - The addresses are invented (`p{i}@m{i}.test`), the only values in the message.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A test
//! that looks wrong is reported, not worked around.

use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use sovereign_ai::docs_host::testing;
use sovereign_ai::pii::mail::RegexMailIngest;
use sovereign_comms::pii_hook::MailIngestHook;
use sovereign_db::traits::GraphDB;

const REPEATS: usize = 40;
const SMALL: usize = 2_000;

/// `distinct` invented addresses, each written `REPEATS` times, interleaved.
fn body(distinct: usize) -> String {
    let mut s = String::with_capacity(distinct * REPEATS * 16);
    for _ in 0..REPEATS {
        for i in 0..distinct {
            s.push_str(&format!("p{i}@m{i}.test "));
        }
    }
    s
}

/// How long the ingest takes on `body(distinct)`, on a thread of its own, if it ends within `bound`.
fn ingest_time(distinct: usize, bound: Duration) -> Option<Duration> {
    let text = body(distinct);
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().expect("a runtime");
        let took = rt.block_on(async move {
            let store = testing::encrypted_memory_store(&format!("ingest-cost-{distinct}")).await;
            let ingest = RegexMailIngest::new(store.clone() as Arc<dyn GraphDB>, testing::account_key());
            let identity = [0x5Au8; 32];
            let t = Instant::now();
            let r = ingest.tokenise(&identity, &text).await;
            (t.elapsed(), r.is_ok())
        });
        let _ = tx.send(took);
    });
    match rx.recv_timeout(bound) {
        Ok((took, ok)) => {
            assert!(ok, "setup: the ingest of {distinct} distinct addresses runs");
            Some(took)
        }
        Err(_) => None,
    }
}

#[test]
fn ph5_four_times_the_distinct_values_and_their_places_cost_about_four_times_the_scan() {
    let small = ingest_time(SMALL, Duration::from_secs(600)).expect("setup: the smaller message's scan ends within ten minutes");
    let bound = small * 6 + Duration::from_secs(10);
    let big = ingest_time(SMALL * 4, bound);
    match big {
        Some(t) => eprintln!("PH5: the ingest: {SMALL} distinct addresses × {REPEATS}: {small:?}; {} × {REPEATS}: {t:?}", SMALL * 4),
        None => panic!(
            "PH5: a fetched message's scan follows what it finds: {} distinct addresses, each written {REPEATS} times, \
             did not end within {bound:?}, where {SMALL} of them took {small:?} (four times the values and their places, \
             more than six times the time)",
            SMALL * 4
        ),
    }
}
