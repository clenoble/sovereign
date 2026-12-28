//! **CM24's mends in v0.0.15, first step: the structure survey measures each provider's order** (spec
//! ch. 13, *Email, read-only — contract (C-COMMS)*, CM24, « Its mends in v0.0.15, first step », spec
//! v2.0.264).
//!
//! « **The structure survey measures each provider's order,** still printing names and counts, never a
//! value nor an address: for each provider identifier it meets, how its lines stand among the message's
//! fields. The project owner runs it on her own mailboxes. Through v0.0.14 it read the topmost line of
//! any identifier only. »
//!
//! CM24's « Its tests »: « the survey, on synthetic headers, prints counts and field names only, never a
//! value nor an address ».
//!
//! **What this file holds**, through `survey::run` against the recording server, on synthetic headers:
//! - with the provider's lines in every shape below at once, the output holds no value of a message and
//!   no address: no sender's domain or address, no result's value, no signature, no subject, no
//!   message id, no IP address, no name of a field off the survey's fixed list; it names the provider's
//!   identifier;
//! - for the provider's identifier, how its lines stand among the message's fields, each measured: the
//!   survey's output changes, by a line holding the number of messages that changed or of those that did
//!   not, when, in 4 messages of 11 and in nothing else:
//!   - its line is not the topmost `Authentication-Results` line (another identifier's line above it);
//!   - the message has no line of its (another identifier's line in its place);
//!   - its run is three lines long instead of one;
//!   - the field standing right above its topmost line and the one right under its last change places;
//!   - its line continues on folded lines;
//!   - a line bearing its identifier stands lower in the header, after another field.
//!
//! **Readings of these tests', not the contract's words** (the implementer may report one as wrong, not
//! edit it):
//! - **The counts are read without their words,** which the contract leaves to the survey: two mailboxes
//!   alike but for one shape in 4 of their 11 messages are surveyed, and among the output's lines that
//!   differ one must hold the number 4 or the number 7 as a whole number (for the run's length, the
//!   number 3 is accepted too). A count printed only as a share in another form (a percentage) would not
//!   be read as one here.
//! - **The counts the private plans name** for the survey are these six: its line topmost or absent, its
//!   run's length, the names above and under, its folded lines, a line with its identifier lower in the
//!   header. « Topmost » is read as topmost among the `Authentication-Results` fields.
//! - **Which identifiers are a provider's** is not settled here beyond the one most messages carry
//!   (`mx.one.test`): another identifier's line stands in some messages, and whether the survey names
//!   it is not asserted (the survey's earlier rule prints none but the provider's; « for each provider
//!   identifier it meets » may read otherwise).
//! - Every name, address and value here is made up.
//!
//! **The seams** (none new): `survey::run`, its output file.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this
//! file. A test that looks wrong is reported, not worked around.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use sovereign_comms::gate::{GateConfig, PinnedProvider, Roots, Timeouts};
use sovereign_comms::survey;

use crate::gate_support::{Ca, MapResolver, TestDir, LOOPBACK};
use crate::support::*;

/// How many messages each surveyed mailbox holds, and in how many of them a shape changes.
const N: usize = 11;
const K: usize = 4;

/// The gate a test gives the tool: it trusts the test authority, resolves the tests' names to loopback,
/// and allows loopback, for tests.
fn gate_trusting(ca: &Ca) -> GateConfig {
    let mut names = HashMap::new();
    names.insert(HOST_ONE.to_string(), vec![LOOPBACK]);
    names.insert(HOST_TWO.to_string(), vec![LOOPBACK]);
    GateConfig {
        normal_roots: Roots::Only(vec![ca.der()]),
        pinned: vec![PinnedProvider { hosts: vec![HOST_ONE.to_string(), HOST_TWO.to_string()], roots: vec![ca.der()] }],
        resolver: Arc::new(MapResolver(names)),
        timeouts: Timeouts { resolve: Duration::from_secs(5), connect: Duration::from_secs(10), read: Duration::from_secs(20) },
        allow_loopback_for_tests: true,
        ..GateConfig::builtin()
    }
}

/// The survey's output, for a mailbox holding `mails` in its INBOX.
async fn survey_output(tag: &str, mails: &[Vec<u8>]) -> String {
    let servers = Servers::start().await;
    for m in mails {
        servers.one.deliver(USER_ONE, "INBOX", m, ago(3));
    }
    guard_data_dir();
    let dir = TestDir::new(&format!("survey-mends-{tag}"));
    let scratch: PathBuf = dir.path().join("scratch");
    let out: PathBuf = dir.path().join("out");
    std::fs::create_dir_all(&scratch).unwrap();
    std::fs::create_dir_all(&out).unwrap();
    let output = out.join("survey.txt");
    let account = account_config(&servers.one, USER_ONE);
    let run = tokio::time::timeout(
        Duration::from_secs(SYNC_BOUND_SECS),
        survey::run(&account, PASSWORD, gate_trusting(&servers.ca), &scratch, &output),
    )
    .await;
    match run {
        Ok(Ok(_)) => {}
        Ok(Err(e)) => panic!("the survey failed: {e:?}"),
        Err(_) => panic!("the survey did not end within {SYNC_BOUND_SECS} s"),
    }
    std::fs::read_to_string(&output).expect("the survey wrote its output")
}

// ---------------------------------------------------------------------------------------------
// The mails: the provider's lines in each shape
// ---------------------------------------------------------------------------------------------

/// How the provider's lines stand in one message.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Shape {
    /// Its one line, topmost among the `Authentication-Results` fields, a `Received` above it and a
    /// `Received-SPF` under it, then the reception and the sender's fields.
    Usual,
    /// Another identifier's line right above its own.
    NotTopmost,
    /// No line of its own: another identifier's line in its place.
    Absent,
    /// Its run three lines long.
    RunOfThree,
    /// The field above its line and the one under it change places.
    NamesSwapped,
    /// Its line continues on folded lines.
    Folded,
    /// A line bearing its identifier lower in the header, after the sender's signature.
    LowerLine,
    /// A field off the survey's fixed list right above its line.
    OddNameAbove,
}

/// The provider's identifier, the one most messages carry.
const PROVIDER: &str = "mx.one.test";
/// Another identifier.
const ANOTHER: &str = "relay.another-provider.test";

fn sender_domain(i: usize) -> String {
    format!("sender{i}-quillwort.example")
}

fn provider_line(i: usize, folded: bool) -> String {
    let d = sender_domain(i);
    if folded {
        format!("Authentication-Results: {PROVIDER};\r\n\tdkim=pass header.d={d} header.b=QuartzSig{i:02};\r\n\tdmarc=pass header.from={d}")
    } else {
        format!("Authentication-Results: {PROVIDER}; dkim=pass header.d={d} header.b=QuartzSig{i:02}; dmarc=pass header.from={d}")
    }
}

fn mail(i: usize, shape: Shape) -> Vec<u8> {
    let d = sender_domain(i);
    let hop = format!("Received: from relay-hop{i}.one.test by inner{i}.one.test; Tue, 8 Dec 2026 10:00:{i:02} +0000");
    let spf = format!(
        "Received-SPF: pass ({PROVIDER}: domain of bounce@{d} designates 198.51.100.{i} as permitted sender) client-ip=198.51.100.{i}"
    );
    let reception = format!("Received: from out.{d} (out.{d} [198.51.100.{i}])\r\n\tby {PROVIDER} with ESMTPS; Tue, 8 Dec 2026 10:00:{i:02} +0000");
    let signature = format!("DKIM-Signature: v=1; a=rsa-sha256; d={d}; s=sel{i:02}; h=from:to; bh=Ym9keVZhbHVl{i:02}; b=U2lnVmFsdWU{i:02}");
    let another = format!("Authentication-Results: {ANOTHER}; dmarc=none header.from={d}");
    let own = provider_line(i, shape == Shape::Folded);
    // Every shape keeps the same field names in every message (an odd name above apart), so that a count
    // of names by message does not move with it.
    let top: Vec<String> = match shape {
        Shape::Usual | Shape::Folded => vec![hop, own, spf, reception, signature],
        Shape::NotTopmost => vec![hop, another, own, spf, reception, signature],
        Shape::Absent => vec![hop, another, spf, reception, signature],
        Shape::RunOfThree => vec![
            hop,
            own,
            format!("Authentication-Results: {PROVIDER}; x-csa=none"),
            format!("Authentication-Results: {PROVIDER}; bimi=none"),
            spf,
            reception,
            signature,
        ],
        Shape::NamesSwapped => vec![spf, own, hop, reception, signature],
        Shape::LowerLine => vec![hop, own, spf, reception, signature, format!("Authentication-Results: {PROVIDER}; dmarc=pass header.from={d}")],
        Shape::OddNameAbove => vec![hop, format!("X-Hop-Quillwort-Trace: hop-trace-value-{i:02}"), own, spf, reception, signature],
    };
    let above: Vec<&str> = top.iter().map(String::as_str).collect();
    received(&format!("cm24 survey quillwort subject {i:02}"), &format!("Sender Quillwort {i:02} <news{i:02}@{d}>"), &above, ago(3))
}

/// A mailbox of `N` messages, the first `K` in `shape` and the rest usual.
fn mailbox(shape: Shape) -> Vec<Vec<u8>> {
    (0..N).map(|i| mail(i, if i < K { shape } else { Shape::Usual })).collect()
}

/// Whether `line` holds `n` as a whole number.
fn holds_number(line: &str, n: usize) -> bool {
    line.split(|c: char| !c.is_ascii_digit()).any(|w| w == n.to_string())
}

/// The output's lines of `changed` that are not in `usual`.
fn new_lines<'a>(usual: &str, changed: &'a str) -> Vec<&'a str> {
    let before: Vec<&str> = usual.lines().collect();
    changed.lines().filter(|l| !before.contains(l)).collect()
}

/// The survey measures `shape`: among the lines that differ from the usual mailbox's output, one holds
/// the number of messages in that shape or of those not in it (or one of `also`).
async fn assert_measured(usual: &str, shape: Shape, what: &str, also: &[usize]) {
    let changed = survey_output(&format!("{shape:?}").to_lowercase(), &mailbox(shape)).await;
    let lines = new_lines(usual, &changed);
    let counted = lines.iter().any(|l| [K, N - K].iter().chain(also).any(|n| holds_number(l, *n)));
    assert!(
        counted,
        "the survey does not measure {what}: with it in {K} messages of {N}, no line of its output that changed holds {K} or {}\n\
         the lines that changed: {lines:#?}\n--- the usual mailbox's output:\n{usual}\n--- this mailbox's output:\n{changed}",
        N - K
    );
}

// ---------------------------------------------------------------------------------------------
// The tests
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_mends_the_survey_prints_counts_and_field_names_only_never_a_value_nor_an_address() {
    let shapes = [
        Shape::Usual,
        Shape::NotTopmost,
        Shape::Absent,
        Shape::RunOfThree,
        Shape::NamesSwapped,
        Shape::Folded,
        Shape::LowerLine,
        Shape::OddNameAbove,
    ];
    let mails: Vec<Vec<u8>> = (0..N).map(|i| mail(i, shapes[i % shapes.len()])).collect();
    let out = survey_output("no-value", &mails).await;
    let mut values: Vec<String> = vec![
        "quillwort".into(),
        "Quillwort".into(),
        "news0".into(),
        "news1".into(),
        "bounce@".into(),
        "QuartzSig".into(),
        "Ym9keVZhbHVl".into(),
        "U2lnVmFsdWU".into(),
        "198.51.100".into(),
        "relay-hop".into(),
        "inner0".into(),
        "hop-trace-value".into(),
        "X-Hop".into(),
        "Dec 2026".into(),
        "person@one.test".into(),
        "@example.test".into(),
        "header.from=".into(),
        "header.d=".into(),
        "client-ip".into(),
        PASSWORD.into(),
    ];
    for i in 0..N {
        values.push(sender_domain(i));
    }
    for value in &values {
        assert!(!out.contains(value.as_str()), "the survey's output holds a value or an address, {value:?}:\n{out}");
    }
    assert!(!out.to_ascii_lowercase().contains("quillwort-trace"), "a field name off the survey's list is printed:\n{out}");
    assert!(out.contains(PROVIDER), "the survey's output does not name the provider's identifier it met:\n{out}");
}

/// The usual mailbox's output, checked to be the same at each run: what differs in a test is then the
/// shape, nothing else.
async fn usual() -> String {
    let usual = survey_output("usual", &mailbox(Shape::Usual)).await;
    let usual_again = survey_output("usual-again", &mailbox(Shape::Usual)).await;
    assert_eq!(usual, usual_again, "setup: the survey's output of one mailbox is not the same at each run");
    usual
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_mends_the_survey_measures_its_line_topmost_or_not() {
    assert_measured(&usual().await, Shape::NotTopmost, "its line topmost among the Authentication-Results fields or not", &[]).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_mends_the_survey_measures_the_messages_with_no_line_of_the_providers() {
    assert_measured(&usual().await, Shape::Absent, "the messages with no line of the provider's", &[]).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_mends_the_survey_measures_the_length_of_the_providers_run() {
    assert_measured(&usual().await, Shape::RunOfThree, "the length of the provider's run of lines", &[3]).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_mends_the_survey_measures_the_names_above_and_under_its_lines() {
    assert_measured(&usual().await, Shape::NamesSwapped, "the field names right above its topmost line and right under its last", &[]).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_mends_the_survey_measures_its_folded_lines() {
    assert_measured(&usual().await, Shape::Folded, "its lines that continue on folded lines", &[]).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_mends_the_survey_measures_a_line_with_its_identifier_lower_in_the_header() {
    assert_measured(&usual().await, Shape::LowerLine, "a line bearing its identifier lower in the header, after another field", &[]).await;
}
