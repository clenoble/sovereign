//! **SN5 — What a message carries is decided by Sovereign, not by what she pasted** (read at
//! v2.0.278). « Every address in « To » and « Cc » is read by the address parser of CM14 before
//! anything is built: an address it does not read whole is refused, named in the window, and never
//! rewritten. Only the address is sent: a name she writes with it is not. An address given twice is
//! sent once and counted once. At most 100 recipients in all. The subject is one line: a line end in
//! it becomes a space. The body's line ends are written as the standard's, every lone CR or LF made
//! CRLF. The headers are Sovereign's and only these: `From` (the account's address), `To`, `Cc`,
//! `Subject`, `Date`, `Message-ID`, for a reply `In-Reply-To` and `References` (SN7), and the three
//! that say the body is plain text in UTF-8: `MIME-Version`, `Content-Type` (`text/plain;
//! charset=utf-8`) and `Content-Transfer-Encoding`. Nothing names her device: the greeting to the
//! server is the domain of the account's address, and the `Message-ID` is made on that domain, never
//! on the machine's name; no header says which program sent it. A personal-data token she copied
//! into the body from a document of hers (ch. 09) does not resolve there […]: it is shown, and sent,
//! as its kind's label, and its value does not leave. »
//!
//! Each held as the submission server receives the message (its bytes once the dot-stuffing is
//! undone), against what she wrote.
//!
//! **How the tests read it** (reported with them):
//! - « named »: the refusal names the address she wrote that the parser does not read whole; the
//!   tests hold that the name holds it as she wrote it (it may say more, as the field around it);
//! - « the greeting […] is the domain »: the greeting's argument is that domain, and the right side of
//!   the `Message-ID` is it (compared without case);
//! - « given twice »: the same address in « To » and in « Cc », or twice in one, its domain's case
//!   aside (CM14's normal form); « sent once »: one envelope recipient and one address across `To`
//!   and `Cc`; « counted once »: 100 addresses and one of them again are not refused as 101;
//! - the token: a token of a record of her persona's graph store whose sources are a document; « its
//!   kind's label » is the label ch. 09 shows for its kind (`PiiKind::label`, `[Phone]` for a phone
//!   number); neither the token nor the record's id nor its sealed value reaches the server;
//! - `Content-Transfer-Encoding`'s value is the implementer's (7bit, 8bit, quoted-printable or base64);
//!   the body as the server receives it is read with that encoding undone, and its raw lines as well.

use std::collections::BTreeSet;

use sovereign_comms::mail::SendFailure;

use crate::gate_support::settle;
use crate::send_support::*;
use crate::support::*;

/// SN5: an address the parser does not read whole, in « To » or in « Cc », is refused and named,
/// and nothing leaves: no connection, nothing stored.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn5_an_address_the_parser_refuses_is_named_and_nothing_is_sent() {
    let scene = Scene::new("sn5-address").await;
    let before = scene.persona.store.messages().len();
    for (to, cc, bad) in [
        ("carol@carol.test, carol@@carol.test", "", "carol@@carol.test"),
        (CAROL, "dave at dave.test", "dave at dave.test"),
        ("Carol <carol@carol.test", "", "Carol <carol@carol.test"),
    ] {
        let r = scene.send(&outgoing(to, cc, "sn5 refused address", "The body of sn5 refused address.")).await;
        match r {
            Err(SendFailure::Address(named)) => {
                assert!(named.contains(bad), "SN5: the refusal names {named:?}, not the address she wrote ({bad:?})")
            }
            other => panic!("SN5: an address the parser does not read whole ({bad:?}) was not refused as such: {other:?}"),
        }
    }
    settle().await;
    assert_eq!(scene.world.smtp.connections(), 0, "SN5: a message with an address refused reached the submission server");
    assert_eq!(scene.persona.store.messages().len(), before, "SN5: a message with an address refused was stored");
}

fn many(n: usize, tag: &str) -> Vec<String> {
    (0..n).map(|i| format!("r{i:03}-{tag}@many.test")).collect()
}

/// SN5: « At most 100 recipients in all »: 101 across « To » and « Cc » are refused before anything
/// leaves; 100 are sent, each one an envelope's recipient.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn5_101_recipients_are_refused_before_anything_leaves_and_100_are_sent() {
    let scene = Scene::new("sn5-recipients").await;
    let (to, cc) = (many(60, "to"), many(41, "cc"));
    let r = scene.send(&outgoing(&to.join(", "), &cc.join(", "), "sn5 101 recipients", "The body.")).await;
    match r {
        Err(SendFailure::TooManyRecipients) => {}
        other => panic!("SN5: 101 recipients were not refused as too many: {other:?}"),
    }
    settle().await;
    assert_eq!(scene.world.smtp.connections(), 0, "SN5: a message to 101 recipients reached the submission server");

    let cc = many(40, "cc");
    scene.sent(&outgoing(&to.join(", "), &cc.join(", "), "sn5 100 recipients", "The body.")).await;
    let got = scene.world.smtp.the_accepted();
    let envelope: BTreeSet<String> = got.rcpt_to.iter().map(|a| a.to_ascii_lowercase()).collect();
    let want: BTreeSet<String> = to.iter().chain(cc.iter()).cloned().collect();
    assert_eq!(envelope, want, "SN5: the 100 recipients are not the envelope's recipients");
}

/// SN5: « The subject is one line: a line end in it becomes a space. » A CR LF, a lone CR and a lone
/// LF pasted into the subject: the subject received is one line, each line end a space, and no
/// header was smuggled in by them.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn5_a_subjects_line_ends_become_spaces_as_the_server_receives_it() {
    let scene = Scene::new("sn5-subject").await;
    let subject = "sn5 subject one\r\nBcc: mallory@evil.test\rtwo\nthree";
    scene.sent(&outgoing(CAROL, "", subject, "The body of sn5 subject.")).await;
    let got = scene.world.smtp.the_accepted();
    assert_eq!(
        header(&got.data, "Subject").as_deref(),
        Some("sn5 subject one Bcc: mallory@evil.test two three"),
        "SN5: the subject received is not one line with each line end a space"
    );
    assert_eq!(header_count(&got.data, "Bcc"), 0, "SN5: a header was smuggled through the subject");
    assert_eq!(got.rcpt_to.iter().map(|a| a.to_ascii_lowercase()).collect::<Vec<_>>(), vec![CAROL.to_string()], "SN5: the subject added a recipient");
}

/// SN5: « The body's line ends are written as the standard's, every lone CR or LF made CRLF. »
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn5_a_bodys_lone_cr_and_lone_lf_reach_the_server_as_crlf() {
    let scene = Scene::new("sn5-body").await;
    scene.sent(&outgoing(CAROL, "", "sn5 body", "first\rsecond\nthird\r\nfourth")).await;
    let got = scene.world.smtp.the_accepted();
    assert!(only_crlf(&raw_body(&got.data)), "SN5: the body as received holds a lone CR or LF: {:?}", String::from_utf8_lossy(&raw_body(&got.data)));
    let body = decoded_body(&got.data);
    assert!(only_crlf(&body), "SN5: the body, its transfer encoding undone, holds a lone CR or LF: {:?}", String::from_utf8_lossy(&body));
    let text = String::from_utf8_lossy(&body);
    assert_eq!(
        text.trim_end_matches("\r\n"),
        "first\r\nsecond\r\nthird\r\nfourth",
        "SN5: the body received is not her text with each line end CRLF"
    );
}

/// The fields the contract lets a new message carry (a reply's two more are SN7's).
pub const NEW_MESSAGE: [&str; 9] =
    ["from", "to", "cc", "subject", "date", "message-id", "mime-version", "content-type", "content-transfer-encoding"];

/// SN5: the three MIME fields say plain text in UTF-8.
pub fn says_plain_text_in_utf8(data: &[u8]) {
    let version = header(data, "MIME-Version").expect("SN5: no `MIME-Version`");
    assert_eq!(version.trim(), "1.0", "SN5: `MIME-Version` is not 1.0");
    let ct = mailparse::parse_content_type(&header(data, "Content-Type").expect("SN5: no `Content-Type`"));
    assert_eq!(ct.mimetype.to_ascii_lowercase(), "text/plain", "SN5: the body is not said to be plain text");
    assert_eq!(ct.charset.to_ascii_lowercase(), "utf-8", "SN5: the body is not said to be UTF-8");
    let cte = header(data, "Content-Transfer-Encoding").expect("SN5: no `Content-Transfer-Encoding`");
    assert!(
        ["7bit", "8bit", "quoted-printable", "base64"].contains(&cte.trim().to_ascii_lowercase().as_str()),
        "SN5: `Content-Transfer-Encoding` is {cte:?}"
    );
}

/// SN5: « The headers are Sovereign's and only these », each once: `From` the account's address,
/// `To` and `Cc` her recipients, `Subject`, `Date`, `Message-ID`, and the three that say plain text
/// in UTF-8; no header that names the program (`X-Mailer`, `User-Agent` and their like are no field
/// of the list).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn5_the_headers_received_are_sovereigns_and_no_other() {
    let scene = Scene::new("sn5-headers").await;
    scene.sent(&outgoing(CAROL, DAVE, "sn5 headers", "The body of sn5 headers, in UTF-8: déjà vu.")).await;
    let got = scene.world.smtp.the_accepted();
    let names = header_names(&got.data);
    let other: Vec<&String> = names.iter().filter(|n| !NEW_MESSAGE.contains(&n.as_str())).collect();
    assert!(other.is_empty(), "SN5: headers outside the contract's list were sent: {other:?} (all: {names:?})");
    for n in NEW_MESSAGE {
        assert_eq!(header_count(&got.data, n), 1, "SN5: the field {n} is not sent exactly once (all: {names:?})");
    }
    says_plain_text_in_utf8(&got.data);
    assert_eq!(addresses(&got.data, "From"), vec![USER_ONE.to_string()], "SN5: `From` is not the account's address");
    assert_eq!(addresses(&got.data, "To"), vec![CAROL.to_string()], "SN5: `To` is not her « To »");
    assert_eq!(addresses(&got.data, "Cc"), vec![DAVE.to_string()], "SN5: `Cc` is not her « Cc »");
    let date = header(&got.data, "Date").expect("a Date");
    assert!(mailparse::dateparse(&date).is_ok(), "SN5: the `Date` sent is no date: {date:?}");
    assert_eq!(
        String::from_utf8_lossy(&decoded_body(&got.data)).trim_end_matches("\r\n"),
        "The body of sn5 headers, in UTF-8: déjà vu.",
        "SN5: the body, read as the fields say, is not her text"
    );

    // Without « Cc », no `Cc` field.
    let scene = Scene::new("sn5-headers-no-cc").await;
    scene.sent(&outgoing(CAROL, "", "sn5 headers without cc", "The body.")).await;
    let got = scene.world.smtp.the_accepted();
    assert_eq!(header_count(&got.data, "Cc"), 0, "SN5: a `Cc` field was sent without « Cc »");
}

/// SN5: « Only the address is sent: a name she writes with it is not. »
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn5_a_name_written_with_an_address_is_not_sent() {
    let scene = Scene::new("sn5-name").await;
    scene.sent(&outgoing("Annabel Quux <ann@ann.test>", "\"Dorian Zed\" <dorian@dorian.test>", "sn5 name", "The body.")).await;
    let got = scene.world.smtp.the_accepted();
    assert_eq!(addresses(&got.data, "To"), vec!["ann@ann.test".to_string()], "SN5: `To` is not the address alone");
    assert_eq!(addresses(&got.data, "Cc"), vec!["dorian@dorian.test".to_string()], "SN5: `Cc` is not the address alone");
    let clear = scene.world.smtp.clear_bytes();
    for name in ["Annabel", "Quux", "Dorian", "Zed"] {
        assert!(!contains(&clear, name), "SN5: the name she wrote ({name}) reached the server");
    }
}

/// SN5: « An address given twice is sent once and counted once. »
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn5_an_address_given_twice_is_sent_once_and_counted_once() {
    let scene = Scene::new("sn5-twice").await;
    scene.sent(&outgoing("carol@carol.test, Carol <carol@CAROL.test>", "carol@carol.test, dave@dave.test", "sn5 twice", "The body.")).await;
    let got = scene.world.smtp.the_accepted();
    let mut envelope: Vec<String> = got.rcpt_to.iter().map(|a| a.to_ascii_lowercase()).collect();
    envelope.sort();
    assert_eq!(envelope, vec![CAROL.to_string(), DAVE.to_string()], "SN5: an address given twice is not one envelope recipient");
    let mut headed: Vec<String> = addresses(&got.data, "To").into_iter().chain(addresses(&got.data, "Cc")).map(|a| a.to_ascii_lowercase()).collect();
    headed.sort();
    assert_eq!(headed, vec![CAROL.to_string(), DAVE.to_string()], "SN5: an address given twice is named twice in `To` and `Cc`");

    // Counted once: 100 addresses and one of them again are 100.
    let scene = Scene::new("sn5-twice-counted").await;
    let mut to = many(100, "to");
    to.push(to[0].clone());
    scene.sent(&outgoing(&to.join(", "), "", "sn5 counted once", "The body.")).await;
    assert_eq!(scene.world.smtp.the_accepted().rcpt_to.len(), 100, "SN5: 100 addresses and one again are not 100 recipients");
}

/// SN5: « A personal-data token she copied into the body from a document of hers […] is shown, and
/// sent, as its kind's label, and its value does not leave. »
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn5_a_personal_data_token_copied_from_a_document_is_sent_as_its_label_and_its_value_does_not_leave() {
    use sovereign_db::schema::{PiiKind, PiiRecord, ReviewState, SourceKind, SourceRef};
    use sovereign_db::GraphDB;
    let scene = Scene::new("sn5-token").await;
    let record = scene
        .persona
        .db
        .create_pii_record(PiiRecord {
            id: None,
            kind: PiiKind::Phone,
            value_encrypted: "c2VhbGVkLXBob25lLXZhbHVlLW9mLXRoZS10ZXN0".to_string(),
            value_nonce: "bm9uY2Utb2YtdGhlLXRlc3QtMDEyMzQ1".to_string(),
            label: Some("Annex phone".to_string()),
            entity_id: None,
            stored_secret: false,
            confidence: 1.0,
            sources: vec![SourceRef { source_kind: SourceKind::Document, source_id: "document:notes".to_string(), span_start: 10, span_end: 40 }],
            discovered_at: chrono::Utc::now(),
            last_revealed_at: None,
            use_count: 0,
            review_state: ReviewState::Confirmed,
            review_stamp: None,
            deleted_at: None,
        })
        .await
        .expect("a record of hers");
    let id = record.id_string().expect("its id");
    let token = format!("[pii:{id}]");
    scene.sent(&outgoing(CAROL, "", "sn5 token", &format!("Call the annex at {token} tonight."))).await;
    let got = scene.world.smtp.the_accepted();
    let body = String::from_utf8_lossy(&decoded_body(&got.data)).into_owned();
    assert!(body.contains(&format!("Call the annex at {} tonight.", PiiKind::Phone.label())), "SN5: the token is not sent as its kind's label: {body:?}");
    let clear = scene.world.smtp.clear_bytes();
    for leak in [token.as_str(), id.as_str(), record.value_encrypted.as_str(), "Annex phone"] {
        assert!(!contains(&clear, leak), "SN5: {leak:?} reached the server");
    }
}

/// SN5: « Nothing names her device: the greeting to the server and the `Message-ID` carry the
/// account's domain, never the machine's name. » The machine's name, compared without case, is in
/// nothing the server received.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sn5_the_greeting_and_the_message_id_carry_the_accounts_domain_and_no_machine_name() {
    let scene = Scene::new("sn5-device").await;
    scene.sent(&outgoing(CAROL, "", "sn5 device", "The body of sn5 device.")).await;
    let got = scene.world.smtp.the_accepted();

    let greeting = got.greeting.clone().expect("the client greeted the server");
    assert!(greeting.eq_ignore_ascii_case(DOMAIN_ONE), "SN5: the greeting carries {greeting:?}, not the account's domain {DOMAIN_ONE}");
    for g in scene.world.smtp.greetings() {
        assert!(g.eq_ignore_ascii_case(DOMAIN_ONE), "SN5: a greeting carries {g:?}, not the account's domain");
    }

    let id = header(&got.data, "Message-ID").expect("a Message-ID");
    let ids = ids(&id);
    assert_eq!(ids.len(), 1, "SN5: the `Message-ID` is not one id: {id:?}");
    let right = ids[0].rsplit_once('@').map(|(_, d)| d.to_string()).unwrap_or_default();
    assert!(right.eq_ignore_ascii_case(DOMAIN_ONE), "SN5: the `Message-ID` carries {right:?}, not the account's domain {DOMAIN_ONE}");

    match machine_name() {
        Some(name) if name.len() < 4 => {
            eprintln!("SN5: the machine's name ({name}) is too short to be looked for without false finds; only the domain is held")
        }
        Some(name) => {
            let clear = scene.world.smtp.clear_bytes();
            assert!(!holds_without_case(&clear, &name), "SN5: the machine's name ({name}) reached the submission server");
        }
        None => eprintln!("SN5: the machine's name could not be read here; only the domain is held"),
    }
}
