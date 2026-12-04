//! **LG7 — The gate keeps an account of what left.** « Each request it lets through, and each it
//! refuses, is written to the session log (ch. 08, *Session log*) with its persona, purpose, server
//! and outcome, and never its content or a credential. A request is written in its own persona's
//! log, never in another's. A request with no persona is refused (LG2) and belongs to no persona's
//! log: it is written to no session log, and counted by the gate where a test can read it […]. A
//! refusal is also said in the inbox where it stops a fetch: which account, and why. »
//!
//! The gate writes to the log it is given with the session (`Gate::open_session`); the host wires
//! that to the persona's session log. The tests read what the gate gives, and the text it would
//! write (`Display` of each line).
//!
//! **Not held here:** the inbox. It is the shell's, in the lot with the inbox (C-COMMS); what it
//! can say is held here: each refusal says why, in words.
//!
//! Seams used: `GateLog`, `GateLogLine { persona, purpose, server, outcome }` and its `Display`,
//! `Outcome::{LetThrough, Refused}`, `Refusal` and its `Display`, `Gate::{open_session,
//! close_session, open}`, `Gate::refused_without_persona` (the gate's count of the requests
//! with no persona it refused), and `Gate::refused_with_session_closed` (its count of the requests
//! refused because their persona's session was not open; decided 2026-11-26).

use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use sovereign_comms::gate::{ConsentStore, GateLogLine, Outcome, Purpose, Refusal};

use crate::support::*;

fn rendered(lines: &[GateLogLine]) -> Vec<String> {
    lines.iter().map(|l| l.to_string()).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg7_each_request_let_through_and_refused_is_written_with_persona_purpose_server_and_outcome() {
    let s = Setup::new("lg7-lines");
    let tls = TlsServer::start(s.pki.pinned_int.leaf_chain(PINNED_HOST), Mode::Answer).await;
    let srv = server(PINNED_HOST, tls.addr.port());
    let c = s.account_a(&srv);

    let stream = within(10, "let through", s.gate.open(fetch(A, &c, &srv))).await.expect("let through");
    drop(stream);
    let mut sending = fetch(A, &c, &srv);
    sending.purpose = Some(Purpose::SendMail);
    assert!(within(10, "sending", s.gate.open(sending)).await.is_err());
    let mut no_consent = fetch(A, &c, &srv);
    no_consent.consent = None;
    assert!(within(10, "no consent", s.gate.open(no_consent)).await.is_err());

    let lines = s.log_a.lines();
    let through = lines
        .iter()
        .find(|l| matches!(l.outcome, Outcome::LetThrough))
        .unwrap_or_else(|| panic!("the request let through is written: {lines:?}"));
    assert_eq!(through.persona, Some(A));
    assert_eq!(through.purpose, Some(Purpose::FetchMail));
    assert_eq!(through.server, srv);

    let refused_sending = lines
        .iter()
        .find(|l| matches!(l.outcome, Outcome::Refused(Refusal::Sending)))
        .unwrap_or_else(|| panic!("the sending request refused is written: {lines:?}"));
    assert_eq!(refused_sending.persona, Some(A));
    assert_eq!(refused_sending.purpose, Some(Purpose::SendMail));
    assert_eq!(refused_sending.server, srv);

    assert!(
        lines.iter().any(|l| matches!(l.outcome, Outcome::Refused(Refusal::MissingConsent)) && l.persona == Some(A)),
        "the request without a consent refused is written: {lines:?}"
    );

    for text in rendered(&lines) {
        assert!(text.contains(PINNED_HOST), "a written line names its server: {text}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg7_the_log_holds_neither_content_nor_credential() {
    let s = Setup::new("lg7-no-content");
    let tls = TlsServer::start(s.pki.pinned_int.leaf_chain(PINNED_HOST), Mode::Answer).await;
    let srv = server(PINNED_HOST, tls.addr.port());
    let c = s.account_a(&srv);

    let mut stream = within(10, "let through", s.gate.open(fetch(A, &c, &srv))).await.expect("let through");
    let mut buf = vec![0u8; GREETING.len()];
    within(5, "the greeting", stream.read_exact(&mut buf)).await.expect("greeting");
    stream
        .write_all(format!("a1 LOGIN person@example.test {CREDENTIAL}\r\n").as_bytes())
        .await
        .expect("written");
    stream.flush().await.expect("flushed");
    // Read the server's answer, which carries a mail's content.
    let mut got = Vec::new();
    within(5, "the content", async {
        let mut chunk = [0u8; 1024];
        while !contains(&got, CONTENT.as_bytes()) {
            let n = stream.read(&mut chunk).await.expect("read");
            assert!(n > 0, "the server closed before sending the content");
            got.extend_from_slice(&chunk[..n]);
        }
    })
    .await;
    drop(stream);
    tokio::time::sleep(Duration::from_millis(200)).await;

    let lines = s.log_a.lines();
    assert!(!lines.is_empty(), "the control: the request was written");
    for l in &lines {
        for text in [l.to_string(), format!("{l:?}")] {
            assert!(!text.contains(CREDENTIAL), "a log line holds the credential: {text}");
            assert!(!text.contains("CONTENT-MARKER"), "a log line holds a mail's content: {text}");
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg7_a_request_is_written_in_its_own_personas_log_never_in_anothers() {
    let s = Setup::new("lg7-own-log");
    let tls = TlsServer::start(s.pki.pinned_int.leaf_chain(PINNED_HOST), Mode::Answer).await;
    let srv = server(PINNED_HOST, tls.addr.port());
    let store_b = ConsentStore::open(s.dir.path(), B, KEY_B).expect("B's store");
    let cb = store_b.add_account(srv.clone()).expect("B's account");

    // A's session is open; B's request is refused, and not written in A's log.
    assert!(within(10, "B while A is open", s.gate.open(fetch(B, &cb, &srv))).await.is_err());
    assert!(
        s.log_a.lines().iter().all(|l| l.persona != Some(B)),
        "persona B's request is written in persona A's log: {:?}",
        s.log_a.lines()
    );

    // The switch: B's request, let through, goes to B's log only.
    s.gate.close_session(A);
    let a_before = s.log_a.lines().len();
    let log_b = Arc::new(RecordingLog::default());
    s.gate.open_session(store_b.clone(), log_b.clone());
    let st = within(10, "B's request", s.gate.open(fetch(B, &cb, &srv))).await.expect("B's request passes");
    drop(st);

    assert!(
        log_b.lines().iter().any(|l| l.persona == Some(B) && matches!(l.outcome, Outcome::LetThrough)),
        "B's request is written in B's log: {:?}",
        log_b.lines()
    );
    assert!(log_b.lines().iter().all(|l| l.persona != Some(A)), "A's lines in B's log: {:?}", log_b.lines());
    assert_eq!(s.log_a.lines().len(), a_before, "B's request written in A's log");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg7_a_request_with_no_persona_is_written_to_no_session_log_and_counted_by_the_gate() {
    let s = Setup::new("lg7-no-persona");
    let listener = RawListener::start(false).await;
    let srv = server(PINNED_HOST, listener.addr.port());
    let c = s.account_a(&srv);
    assert_eq!(s.gate.refused_without_persona(), 0, "nothing counted before any request");

    // With A's session open: refused, in no log, counted.
    let mut req = fetch(A, &c, &srv);
    req.persona = None;
    let r = within(10, "a request with no persona", s.gate.open(req)).await;
    assert!(matches!(r, Err(Refusal::MissingPersona)), "expected refused for its missing persona, got {:?}", r.err());
    assert!(s.log_a.lines().is_empty(), "a request with no persona is written in A's log: {:?}", s.log_a.lines());
    assert_eq!(s.gate.refused_without_persona(), 1, "the gate counts the request with no persona it refused");

    // After a switch to B: the same, in neither log, counted again.
    s.gate.close_session(A);
    let store_b = ConsentStore::open(s.dir.path(), B, KEY_B).expect("B's store");
    let log_b = Arc::new(RecordingLog::default());
    s.gate.open_session(store_b.clone(), log_b.clone());
    let mut req = fetch(A, &c, &srv);
    req.persona = None;
    req.purpose = Some(Purpose::SendMail);
    assert!(within(10, "another request with no persona", s.gate.open(req)).await.is_err());
    assert!(log_b.lines().is_empty(), "a request with no persona is written in B's log: {:?}", log_b.lines());
    assert!(s.log_a.lines().is_empty(), "a request with no persona is written in A's log: {:?}", s.log_a.lines());
    assert_eq!(s.gate.refused_without_persona(), 2, "each refused request with no persona is counted");

    // Control: a request with its persona is written, and not counted there.
    let cb = store_b.add_account(srv.clone()).expect("B's account");
    let _ = within(10, "the control", s.gate.open(fetch(B, &cb, &srv))).await;
    assert!(!log_b.lines().is_empty(), "the control: a request with its persona is written in its log");
    assert_eq!(s.gate.refused_without_persona(), 2, "a request with its persona is not counted as one without");
}

/// Decided 2026-11-26: « a request refused for a persona whose session is not open » is « written to
/// no session log, since the gate holds none for that persona and another's must not hold it, and
/// it is counted by the gate where a test can read it, as a request with no persona is. » Its count
/// is its own: a request with no persona does not move it, and it does not move theirs.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg7_a_request_refused_because_its_personas_session_is_not_open_is_written_to_no_session_log_and_counted_by_the_gate() {
    let s = Setup::new("lg7-session-closed");
    let listener = RawListener::start(false).await;
    let srv = server(PINNED_HOST, listener.addr.port());
    let c = s.account_a(&srv);
    let store_b = ConsentStore::open(s.dir.path(), B, KEY_B).expect("B's store");
    let cb = store_b.add_account(srv.clone()).expect("B's account");
    assert_eq!(s.gate.refused_with_session_closed(), 0, "nothing counted before any request");

    // A's session is open, B's is not: B's request is refused, in A's log not at all, counted.
    let r = within(10, "B while only A is open", s.gate.open(fetch(B, &cb, &srv))).await;
    assert!(matches!(r, Err(Refusal::PersonaNotOpen)), "expected refused for B's session not open, got {:?}", r.err());
    assert!(s.log_a.lines().is_empty(), "B's refused request is written in A's log: {:?}", s.log_a.lines());
    assert_eq!(s.gate.refused_with_session_closed(), 1, "the gate counts the request refused for its persona's closed session");

    // A's session ends: A's own request is refused, and the log of her ended session is not written.
    s.gate.close_session(A);
    let r = within(10, "A after her session ended", s.gate.open(fetch(A, &c, &srv))).await;
    assert!(matches!(r, Err(Refusal::PersonaNotOpen)), "expected refused for A's session not open, got {:?}", r.err());
    assert!(s.log_a.lines().is_empty(), "a request refused after A's session ended is written in its log: {:?}", s.log_a.lines());
    assert_eq!(s.gate.refused_with_session_closed(), 2, "each request refused for its persona's closed session is counted");

    // B's session opens: A's request, still refused, is not written in B's log.
    let log_b = Arc::new(RecordingLog::default());
    s.gate.open_session(store_b.clone(), log_b.clone());
    let r = within(10, "A while only B is open", s.gate.open(fetch(A, &c, &srv))).await;
    assert!(matches!(r, Err(Refusal::PersonaNotOpen)), "expected refused for A's session not open, got {:?}", r.err());
    assert!(log_b.lines().is_empty(), "A's refused request is written in B's log: {:?}", log_b.lines());
    assert!(s.log_a.lines().is_empty(), "A's refused request is written in her ended session's log: {:?}", s.log_a.lines());
    assert_eq!(s.gate.refused_with_session_closed(), 3, "counted again");

    // Each count is its own: these were not requests with no persona.
    assert_eq!(s.gate.refused_without_persona(), 0, "a request with its persona was counted as one without");

    // And a request with no persona moves its own count, not this one.
    let mut req = fetch(B, &cb, &srv);
    req.persona = None;
    let r = within(10, "a request with no persona", s.gate.open(req)).await;
    assert!(matches!(r, Err(Refusal::MissingPersona)), "the control: refused for its missing persona, got {:?}", r.err());
    assert_eq!(s.gate.refused_without_persona(), 1, "the control: the request with no persona is counted there");
    assert_eq!(s.gate.refused_with_session_closed(), 3, "a request with no persona was counted as one whose session is closed");

    // A refusal for another reason, in an open session, is written in its log and not counted here.
    let mut sending = fetch(B, &cb, &srv);
    sending.purpose = Some(Purpose::SendMail);
    assert!(within(10, "B sending", s.gate.open(sending)).await.is_err());
    assert!(
        log_b.lines().iter().any(|l| l.persona == Some(B) && matches!(l.outcome, Outcome::Refused(Refusal::Sending))),
        "the control: B's refusal in her open session is written in her log: {:?}",
        log_b.lines()
    );
    assert_eq!(s.gate.refused_with_session_closed(), 3, "a refusal in an open session was counted as one whose session is closed");
    assert_eq!(listener.conns(), 0, "a refused request reached the server");
}

/// LG7 (decided 2026-11-26): « A request refused while its persona's session is not open, whatever
/// the reason it is refused for, is held the same way […]: written to no session log, and counted
/// by the gate, apart from the requests with no persona. » The reasons the gate checks before the
/// session (a sending purpose, a submission port, the plain port, a missing purpose or consent) are
/// held here, for persona B while only A's session is open.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg7_a_request_refused_for_another_reason_while_its_personas_session_is_not_open_is_written_to_no_session_log_and_counted() {
    let s = Setup::new("lg7-session-closed-any-reason");
    let listener = RawListener::start(false).await;
    let srv = server(PINNED_HOST, listener.addr.port());
    let store_b = ConsentStore::open(s.dir.path(), B, KEY_B).expect("B's store");
    let cb = store_b.add_account(srv.clone()).expect("B's account");

    let mut sending = fetch(B, &cb, &srv);
    sending.purpose = Some(Purpose::SendMail);
    let submission = fetch(B, &cb, &server(PINNED_HOST, 587));
    let plain = fetch(B, &cb, &server(PINNED_HOST, 143));
    let mut no_purpose = fetch(B, &cb, &srv);
    no_purpose.purpose = None;
    let mut no_consent = fetch(B, &cb, &srv);
    no_consent.consent = None;
    let requests = [
        ("a sending purpose", sending),
        ("a submission port", submission),
        ("the plain IMAP port", plain),
        ("no purpose", no_purpose),
        ("no consent", no_consent),
    ];

    for (n, (what, req)) in requests.into_iter().enumerate() {
        let r = within(10, what, s.gate.open(req)).await;
        assert!(r.is_err(), "B's request with {what} was let through while her session is not open");
        assert!(
            s.log_a.lines().is_empty(),
            "B's request with {what}, refused while her session is not open, is written in A's log: {:?}",
            s.log_a.lines()
        );
        assert_eq!(
            s.gate.refused_with_session_closed(),
            n as u64 + 1,
            "B's request with {what}, refused while her session is not open ({:?}), is not counted",
            r.err()
        );
        assert_eq!(
            s.gate.refused_without_persona(),
            0,
            "B's request with {what} was counted as a request with no persona"
        );
    }
    assert_eq!(listener.conns(), 0, "a refused request reached the server");

    // The control: the same sending request, once B's session is open, is written in her log and not
    // counted here.
    s.gate.close_session(A);
    let log_b = Arc::new(RecordingLog::default());
    s.gate.open_session(store_b.clone(), log_b.clone());
    let mut sending = fetch(B, &cb, &srv);
    sending.purpose = Some(Purpose::SendMail);
    assert!(within(10, "B sending, her session open", s.gate.open(sending)).await.is_err());
    assert!(
        log_b.lines().iter().any(|l| l.persona == Some(B) && matches!(l.outcome, Outcome::Refused(Refusal::Sending))),
        "the control: B's refusal in her open session is written in her log: {:?}",
        log_b.lines()
    );
    assert_eq!(s.gate.refused_with_session_closed(), 5, "a refusal in an open session was counted as one whose session is closed");
}

#[test]
fn lg7_a_refusal_says_why_in_words() {
    let refusals = [
        Refusal::MissingPersona,
        Refusal::MissingPurpose,
        Refusal::MissingConsent,
        Refusal::ConsentNotGiven,
        Refusal::PersonaNotOpen,
        Refusal::Sending,
        Refusal::SubmissionPort(587),
        Refusal::PlainPort(143),
        Refusal::NotPublic,
        Refusal::TimedOut,
    ];
    let texts: Vec<String> = refusals.iter().map(|r| r.to_string()).collect();
    for (r, t) in refusals.iter().zip(&texts) {
        assert!(t.split_whitespace().count() >= 2, "{r:?} says why in words: « {t} »");
    }
    let mut unique = texts.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), texts.len(), "two reasons read the same: {texts:?}");
    assert!(texts[6].contains("587"), "a submission port's refusal names the port: {}", texts[6]);
}
