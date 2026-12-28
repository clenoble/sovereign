//! **Showing a stored body follows the number of its tokens — contract C-COMMS, CM10** (spec ch. 13, v2.0.298):
//! « each token is found by its record once, whatever the number of records, so a body of many tokens is shown in
//! the time its length takes ». The inbox shows a stored body's tokens by their labels (CM10), on the window's
//! thread; the mask toward the assistant resolves them the same way.
//!
//! Written for v0.0.15's targeted audit (2026-12-19): each token was looked for by walking every record of the
//! persona, so a received body of many tokens froze the window when the message was opened. These tests hold the
//! guarantee, not the audit's scenario.
//!
//! **Readings of this file's, not the contract's words** (the implementer may report one as wrong, not edit it):
//! - « The time its length takes » is read against a body of the same length with no token, given the same records:
//!   the body of tokens must be shown within twenty times that time, plus five seconds, on a thread of its own, so a
//!   cost that grows with tokens times records fails instead of hanging.
//! - The records are real ones, made by the public mail ingest from 3,000 distinct invented addresses. The body is
//!   2,000,000 characters of `[pii:x]`, a token whose record is not there (a sender may write one: the ingest does
//!   not escape a literal token), so each look-up finds nothing, as the audit's scenario has it.
//! - The two places read: `pii::mail::body_for_display` (what the inbox shows) and `pii::resolve::resolve_to_preview`
//!   (the mask toward the assistant).
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A test
//! that looks wrong is reported, not worked around.

use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use sovereign_ai::docs_host::testing;
use sovereign_ai::pii::mail::{body_for_display, RegexMailIngest};
use sovereign_ai::pii::resolve::resolve_to_preview;
use sovereign_comms::pii_hook::MailIngestHook;
use sovereign_db::schema::PiiRecord;
use sovereign_db::traits::GraphDB;

const LENGTH: usize = 2_000_000;
const DISTINCT: usize = 3_000;

/// Real records, made by the ingest from `DISTINCT` invented addresses.
fn records() -> Vec<PiiRecord> {
    let rt = tokio::runtime::Runtime::new().expect("a runtime");
    rt.block_on(async {
        let store = testing::encrypted_memory_store("tokens-cost").await;
        let ingest = RegexMailIngest::new(store.clone() as Arc<dyn GraphDB>, testing::account_key());
        let mut text = String::new();
        for i in 0..DISTINCT {
            text.push_str(&format!("p{i}@m{i}.test "));
        }
        ingest.tokenise(&[0x6Bu8; 32], &text).await.expect("setup: the ingest runs");
        let r = store.list_pii_records(None, None, None).await.expect("setup: the records are listed");
        assert!(r.len() >= DISTINCT, "setup: the ingest made a record per address ({} for {DISTINCT})", r.len());
        r
    })
}

fn tokens() -> String {
    "[pii:x]".repeat(LENGTH / 7)
}

fn letters() -> String {
    "x".repeat(LENGTH / 7 * 7)
}

fn time_of(f: fn(&str, &[PiiRecord]) -> String, text: &str, recs: &[PiiRecord]) -> Duration {
    let t = Instant::now();
    let _ = f(text, recs);
    t.elapsed()
}

fn within_the_letters_cost(what: &str, f: fn(&str, &[PiiRecord]) -> String) {
    let recs = Arc::new(records());
    let baseline = time_of(f, &letters(), &recs).max(time_of(f, &letters(), &recs));
    let bound = baseline * 20 + Duration::from_secs(5);
    let (tx, rx) = mpsc::channel();
    let r2 = recs.clone();
    std::thread::spawn(move || {
        let took = time_of(f, &tokens(), &r2);
        let _ = tx.send(took);
    });
    match rx.recv_timeout(bound) {
        Ok(took) => eprintln!("CM10: {what}: {took:?}; the same length with no token: {baseline:?}; {} records", recs.len()),
        Err(_) => panic!(
            "CM10: showing a stored body follows the number of its tokens: {what}, {} tokens and {} records, did not end \
             within {bound:?}, where the same length with no token takes {baseline:?}",
            LENGTH / 7,
            recs.len()
        ),
    }
}

#[test]
fn cm10_a_body_of_many_tokens_is_shown_in_the_time_its_length_takes() {
    within_the_letters_cost("the body the inbox shows", body_for_display);
}

#[test]
fn cm10_a_body_of_many_tokens_is_masked_for_the_assistant_in_the_time_its_length_takes() {
    within_the_letters_cost("the mask toward the assistant", resolve_to_preview);
}
