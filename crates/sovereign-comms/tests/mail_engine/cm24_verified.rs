//! **CM24 — A sender the provider did not verify is never mixed with a contact** (the project
//! owner, 2026-11-26).
//!
//! « Her own mail is known by where the server holds it, never by its `From`. A message in the
//! folder the server marks `\Sent` is hers (or, where the server marks no folder `\Sent`, in the
//! folder named so in English, as CM5 does for spam and trash; the same for `\Drafts`) […]: it
//! carries no verdict […]. Her drafts are hers too,
//! and count for nothing. A received message that names her own address as its sender is not « sent
//! by her »: it gets its verdict like any other.
//! The verdict is for received mail, and it is the provider's. Sovereign reads the
//! `Authentication-Results` header that the person's own provider added on receiving the message,
//! recognised by the provider's identifier, which each account's configuration names: the topmost
//! such line, and the lines that follow it at once, read as one […]. The first field that is anything
//! else, or an `Authentication-Results` line with another identifier, ends them; no line below is
//! read, whatever it says and whatever identifier it bears. (At v2.0.241; until then « the topmost
//! such line only, never a later one ». Brought to CM24 at v2.0.243 and the decision of 2026-12-01:
//! an identifier not known to write several lines is read as one line; only Fastmail's lines are read
//! as a run.) The identifier is matched whole, never as a part of a longer
//! name. Any such header bearing another identifier is a sender's claim and is ignored. For an
//! account whose provider's identifier is not known, every sender is « not verified » […].
//! Verified, in v0.0.14, means the provider's DMARC pass for the visible `From` address's domain
//! (at v2.0.241: exactly one DMARC result among the provider's lines, and a pass),
//! and nothing else […]. SPF alone never verifies […]. Anything else, a missing header included, is
//! « not verified ». A sender that signs but publishes no DMARC policy is therefore not verified […].
//! A message from a sender not verified is not shown among a contact's messages, not counted for
//! the inbox's order (CM18), not filed by a rule (CM17), and makes no contact stub of its address
//! (CM14). It is reached in the inbox's own entry, « Not recognized » […], marked as not verified,
//! its address shown. The model is told it too […] (CM11). »
//!
//! Its tests, as the contract lists them, on synthetic mails, the verdict being a function of the
//! headers and the account's identifier (`verdict`); then, through the engine, what the store makes
//! of each message's sender (`Sender`) and the contact stubs it makes (`contacts`).
//!
//! **For later tests, with the clause:** « sits in its conversation (CM16) and counts for the order
//! (CM18) », and « count for nothing » for drafts (the conversations and the order are not built);
//! « not counted for the inbox's order », « not filed by a rule » (CM17, CM18); « reached in the
//! inbox's own entry, « Not recognized », marked as not verified, its address shown » and « said in
//! the account's form » (the inbox's and the form's drawing; the store gives the sender and its
//! address here); « its provenance says « sender not verified by {provider} » » (CM11's paths).

use std::collections::BTreeSet;

use sovereign_comms::mail::{known_provider, verdict, verdict_by, Sender, Verdict};

use crate::support::*;

const FROM: &str = "News <news@example.test>";

fn with_lines(above: &[&str]) -> Vec<u8> {
    received("cm24 verdict", FROM, above, ago(1))
}

fn v(above: &[&str]) -> Verdict {
    verdict(&with_lines(above), Some(PROVIDER_ONE))
}

// ---------------------------------------------------------------------------------------------
// The verdict, a function of the headers and the account's identifier
// ---------------------------------------------------------------------------------------------

#[test]
fn cm24_each_verdict() {
    // Gmail-like and Fastmail-like lines, written by the person's provider.
    let gmail_like = "Authentication-Results: mx.one.test;\r\n       dkim=pass header.i=@example.test header.s=20230601 header.b=AbCdEf;\r\n       spf=pass (mx.one.test: domain of bounce@example.test designates 192.0.2.1 as permitted sender) smtp.mailfrom=bounce@example.test;\r\n       dmarc=pass (p=REJECT sp=REJECT dis=NONE) header.from=example.test";
    let fastmail_like = "Authentication-Results: mx.one.test;\r\n    dkim=pass (2048-bit rsa key sha256) header.d=example.test header.i=@example.test header.b=xyz header.a=rsa-sha256 header.s=fm1 x-bits=2048;\r\n    dmarc=pass policy.published-domain-policy=reject policy.applied-disposition=none policy.evaluated-disposition=none (p=reject,d=none,d.eval=none) policy.policy-from=p header.from=example.test;\r\n    spf=pass smtp.mailfrom=bounce@example.test smtp.helo=out.example.test";
    assert_eq!(v(&[gmail_like]), Verdict::Verified, "the provider's DMARC pass for the From's domain (Gmail-like)");
    assert_eq!(v(&[fastmail_like]), Verdict::Verified, "the provider's DMARC pass for the From's domain (Fastmail-like)");
    for (what, line) in [
        ("a DMARC fail", "Authentication-Results: mx.one.test; dkim=pass header.d=example.test; dmarc=fail (p=NONE) header.from=example.test"),
        ("DMARC none", "Authentication-Results: mx.one.test; dmarc=none header.from=example.test"),
        ("a DMARC temporary error", "Authentication-Results: mx.one.test; dmarc=temperror header.from=example.test"),
        ("a DMARC permanent error", "Authentication-Results: mx.one.test; dmarc=permerror header.from=example.test"),
        ("no result at all", "Authentication-Results: mx.one.test; none"),
    ] {
        assert_eq!(v(&[line]), Verdict::NotVerified, "{what} was taken for verified");
    }
    assert_eq!(v(&[]), Verdict::NotVerified, "a mail with no Authentication-Results header was taken for verified");
}

#[test]
fn cm24_a_dkim_pass_without_a_dmarc_pass_is_not_verified() {
    for line in [
        "Authentication-Results: mx.one.test; dkim=pass header.d=example.test header.s=s1",
        "Authentication-Results: mx.one.test; dkim=pass header.d=example.test; dmarc=none (p=NONE) header.from=example.test",
        "Authentication-Results: mx.one.test; dkim=pass header.d=example.test; spf=pass smtp.mailfrom=example.test; dmarc=fail header.from=example.test",
    ] {
        assert_eq!(v(&[line]), Verdict::NotVerified, "a DKIM pass without a DMARC pass was taken for verified: {line}");
    }
}

#[test]
fn cm24_spf_passing_alone_leaves_the_sender_not_verified() {
    assert_eq!(
        v(&["Authentication-Results: mx.one.test; spf=pass smtp.mailfrom=news@example.test"]),
        Verdict::NotVerified
    );
}

#[test]
fn cm24_a_dmarc_pass_for_another_domain_than_the_visible_from_is_not_a_pass_for_this_mail() {
    assert_eq!(
        v(&["Authentication-Results: mx.one.test; dkim=pass header.d=other.test; dmarc=pass header.from=other.test"]),
        Verdict::NotVerified,
        "a DMARC pass for other.test verified a mail From example.test"
    );
    assert_eq!(
        v(&["Authentication-Results: mx.one.test; dmarc=pass header.from=mail.example.test"]),
        Verdict::NotVerified,
        "a DMARC pass for a subdomain verified the parent domain's From"
    );
    // The visible From is the address, not a display name that looks like one (CM14).
    let named = received(
        "cm24 named",
        "\"news@example.test\" <mallory@evil.test>",
        &["Authentication-Results: mx.one.test; dmarc=pass header.from=example.test"],
        ago(1),
    );
    assert_eq!(verdict(&named, Some(PROVIDER_ONE)), Verdict::NotVerified, "a display name was taken for the From's domain");
}

// Brought to CM24 at v2.0.241 (2026-12-01): contiguous provider lines are read as one.
// Brought to CM24 at v2.0.243 and the decision of 2026-12-01: an identifier not known to write several
// lines is read as one line. The invented `mx.one.test` now reads its topmost line alone; the run's
// cases (two DMARC results in contiguous lines) use Fastmail's identifier, the one provider known to
// write several lines, as `known_provider("imap.fastmail.com")` gives it.
#[test]
fn cm24_contiguous_provider_lines_read_as_one_and_a_line_below_another_field_is_not_read() {
    let fail = "Authentication-Results: mx.one.test; dkim=fail header.d=example.test; dmarc=fail header.from=example.test";
    let pass = "Authentication-Results: mx.one.test; dkim=pass header.d=example.test; dmarc=pass header.from=example.test";
    // An invented identifier, contiguous: its topmost line alone decides.
    assert_eq!(v(&[fail, pass]), Verdict::NotVerified, "two contiguous lines under an invented name, a fail then a pass: the lower line was read");
    assert_eq!(v(&[pass, fail]), Verdict::Verified, "two contiguous lines under an invented name, a pass then a fail: the lower line was read");
    // Other headers between them, as receiving servers add theirs: the line below is not read.
    let received_line = "Received: from relay.example.test (relay.example.test [192.0.2.7])\r\n\tby mx.one.test with ESMTPS id abc; Mon, 23 Nov 2026 10:00:00 +0000";
    assert_eq!(v(&[fail, received_line, pass]), Verdict::NotVerified, "a provider line below another field was read");
    assert_eq!(v(&[pass, received_line, fail]), Verdict::Verified, "a provider line below another field changed the verdict");

    // Fastmail, contiguous: one run with two DMARC results, not verified in either order.
    let fastmail = known_provider("imap.fastmail.com");
    assert!(fastmail.is_some(), "setup: Fastmail is a provider Sovereign knows");
    let vf = |above: &[&str]| verdict_by(&with_lines(above), fastmail.as_ref());
    let f_fail = "Authentication-Results: ams-mx-02.messagingengine.com; dkim=fail header.d=example.test; dmarc=fail header.from=example.test";
    let f_pass = "Authentication-Results: ams-mx-02.messagingengine.com; dkim=pass header.d=example.test; dmarc=pass header.from=example.test";
    assert_eq!(vf(&[f_fail, f_pass]), Verdict::NotVerified, "two contiguous Fastmail lines, a fail then a pass: two DMARC results were taken for one");
    assert_eq!(vf(&[f_pass, f_fail]), Verdict::NotVerified, "two contiguous Fastmail lines, a pass then a fail: two DMARC results were taken for one");
    // Another field between them: the line below is not read.
    let f_received = "Received: from relay.example.test (relay.example.test [192.0.2.7])\r\n\tby ams-mx-02.messagingengine.com with ESMTPS id abc; Mon, 23 Nov 2026 10:00:00 +0000";
    assert_eq!(vf(&[f_fail, f_received, f_pass]), Verdict::NotVerified, "a Fastmail line below another field was read");
    assert_eq!(vf(&[f_pass, f_received, f_fail]), Verdict::Verified, "a Fastmail line below another field changed the verdict");
}

#[test]
fn cm24_a_line_with_another_identifier_is_ignored() {
    let other_pass = "Authentication-Results: mx.other.test; dkim=pass header.d=example.test; dmarc=pass header.from=example.test";
    let mine_fail = "Authentication-Results: mx.one.test; dmarc=fail header.from=example.test";
    let mine_pass = "Authentication-Results: mx.one.test; dmarc=pass header.from=example.test";
    assert_eq!(v(&[other_pass]), Verdict::NotVerified, "another identifier's pass was taken for the provider's");
    assert_eq!(v(&[other_pass, mine_fail]), Verdict::NotVerified, "another identifier's line above the provider's was read");
    assert_eq!(v(&[mine_fail, other_pass]), Verdict::NotVerified);
    // Since CM24's second step (spec v2.0.296, decided by the project owner, 2026-12-11), the provider's line
    // is the topmost `Authentication-Results` field: under another identifier's, it is never read. Through
    // v2.0.295 this pair verified.
    assert_eq!(
        v(&[other_pass, mine_pass]),
        Verdict::NotVerified,
        "a provider's line under a topmost line of another identifier was read (CM24's second step)"
    );
    // A header of another name that carries the identifier is not the provider's line either.
    let arc = "ARC-Authentication-Results: i=1; mx.one.test; dkim=pass header.d=example.test; dmarc=pass header.from=example.test";
    assert_eq!(v(&[arc, mine_fail]), Verdict::NotVerified, "an ARC-Authentication-Results line was read as the provider's");
    assert_eq!(v(&[arc]), Verdict::NotVerified);
}

#[test]
fn cm24_the_identifier_is_matched_whole() {
    for longer in ["mx.one.test.example", "relay.mx.one.test", "mx.one.testing", "xmx.one.test"] {
        let line = format!("Authentication-Results: {longer}; dkim=pass header.d=example.test; dmarc=pass header.from=example.test");
        assert_eq!(v(&[&line]), Verdict::NotVerified, "{longer:?}, which only contains the provider's identifier, was taken for it");
    }
}

#[test]
fn cm24_an_account_whose_provider_identifier_is_not_known_verifies_no_sender() {
    let raw = with_lines(&["Authentication-Results: mx.one.test; dkim=pass header.d=example.test; dmarc=pass header.from=example.test"]);
    assert_eq!(verdict(&raw, None), Verdict::NotVerified, "a sender was verified for an account whose provider's identifier is not known");
}

// ---------------------------------------------------------------------------------------------
// Through the engine: the store never mixes a sender not verified with a contact
// ---------------------------------------------------------------------------------------------

fn sender(persona: &Persona, marker: &str) -> Sender {
    the_stored(&persona.store, marker).sender
}

fn addresses(persona: &Persona) -> BTreeSet<String> {
    persona.store.contacts().into_iter().map(|s| s.address).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_a_sender_not_verified_is_never_mixed_with_a_contact_and_makes_no_stub() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let pass = |d: &str| dmarc_pass(d);
    one.deliver(USER_ONE, "INBOX", &received("cm24 real alice", "Alice <alice@good.test>", &[&pass("good.test")], ago(5)), ago(5));
    // Someone else claims to be alice: the provider's DMARC failed.
    one.deliver(
        USER_ONE,
        "INBOX",
        &received(
            "cm24 forged alice",
            "Alice <alice@good.test>",
            &["Authentication-Results: mx.one.test; spf=pass smtp.mailfrom=evil.test; dmarc=fail (p=NONE) header.from=good.test"],
            ago(4),
        ),
        ago(4),
    );
    // A forged provider line below the real one, and a stranger with no verdict at all. (At v2.0.241
    // the two lines, contiguous, were read as one: two DMARC results, so not verified. Brought to CM24
    // at v2.0.243 and the decision of 2026-12-01: an identifier not known to write several lines is
    // read as one line, so the topmost, a fail, alone decides; not verified still. A sender's line below
    // the reception's `Received` is held in `cm24_provider_lines`.)
    one.deliver(
        USER_ONE,
        "INBOX",
        &received(
            "cm24 forged below",
            "Alice <alice@good.test>",
            &[
                "Authentication-Results: mx.one.test; dmarc=fail header.from=good.test",
                "Authentication-Results: mx.one.test; dmarc=pass header.from=good.test",
            ],
            ago(3),
        ),
        ago(3),
    );
    one.deliver(USER_ONE, "INBOX", &received("cm24 stranger", "Stranger <stranger@nowhere.test>", &[], ago(2)), ago(2));
    let device = Device::new("cm24-mixed", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;

    let Sender::Contact(alice) = sender(&persona, "cm24 real alice") else {
        panic!("a verified sender is not a contact's: {:?}", sender(&persona, "cm24 real alice"));
    };
    for (marker, address) in [
        ("cm24 forged alice", "alice@good.test"),
        ("cm24 forged below", "alice@good.test"),
        ("cm24 stranger", "stranger@nowhere.test"),
    ] {
        match sender(&persona, marker) {
            Sender::NotVerified { address: a } => {
                assert_eq!(a.as_deref(), Some(address), "{marker:?}: its address is not given beside « not verified »")
            }
            Sender::Contact(c) if c == alice => panic!("{marker:?}, not verified, was mixed with alice's contact"),
            other => panic!("{marker:?}, not verified, is {other:?}"),
        }
    }
    assert_eq!(
        addresses(&persona),
        BTreeSet::from(["alice@good.test".to_string()]),
        "a sender not verified made a contact stub of its address"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_an_account_whose_provider_is_not_known_has_every_sender_not_verified() {
    let servers = Servers::start().await;
    let one = &servers.one;
    one.deliver(USER_ONE, "INBOX", &received("cm24 unknown provider", "Alice <alice@good.test>", &[&dmarc_pass("good.test")], ago(2)), ago(2));
    let device = Device::new("cm24-unknown", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    // Her account's configuration names no provider identifier.
    persona.account(one, USER_ONE).sync().await;
    assert!(
        matches!(sender(&persona, "cm24 unknown provider"), Sender::NotVerified { .. }),
        "a sender was verified on an account whose provider's identifier is not known: {:?}",
        sender(&persona, "cm24 unknown provider")
    );
    assert!(addresses(&persona).is_empty(), "a contact stub was made on an account whose provider's identifier is not known");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_her_own_mail_is_known_by_the_sent_folder_never_by_its_from() {
    let servers = Servers::start().await;
    let one = &servers.one;
    // Her provider marks `Copies` as the sent folder; a folder merely named `Sent` is not marked.
    one.set_special_use(USER_ONE, "Sent", None);
    one.add_mailbox(USER_ONE, "Copies", Some("\\Sent"), 7200);
    one.add_mailbox(USER_ONE, "Drafts", Some("\\Drafts"), 7201);
    let me = "Person <person@one.test>";
    one.deliver_with_flags(USER_ONE, "Copies", &received("cm24 sent by her", me, &[], ago(4)), ago(4), &["\\Seen"]);
    // A message in the sent folder carries no verdict, even with such a line in it.
    one.deliver_with_flags(
        USER_ONE,
        "Copies",
        &received("cm24 sent with a line", me, &["Authentication-Results: mx.one.test; dmarc=fail header.from=one.test"], ago(4)),
        ago(4),
        &["\\Seen"],
    );
    one.deliver_with_flags(USER_ONE, "Drafts", &received("cm24 her draft", me, &[], ago(3)), ago(3), &["\\Draft"]);
    // Received mail that names her address as its sender, with no DMARC pass.
    one.deliver(USER_ONE, "INBOX", &received("cm24 claims to be her", me, &[], ago(2)), ago(2));
    one.deliver(USER_ONE, "Sent", &received("cm24 in a folder named sent", me, &[], ago(2)), ago(2));
    let device = Device::new("cm24-hers", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;

    for marker in ["cm24 sent by her", "cm24 sent with a line", "cm24 her draft"] {
        assert_eq!(sender(&persona, marker), Sender::Hers, "{marker:?}, held where the server keeps her own mail, is not hers");
    }
    for marker in ["cm24 claims to be her", "cm24 in a folder named sent"] {
        match sender(&persona, marker) {
            Sender::NotVerified { address } => assert_eq!(address.as_deref(), Some("person@one.test")),
            other => panic!("{marker:?}, received with her address as its From and no DMARC pass, is {other:?}"),
        }
    }
    assert!(addresses(&persona).is_empty(), "her own mail, or mail claiming to be hers, made a contact stub: {:?}", addresses(&persona));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_where_the_server_marks_no_sent_or_drafts_folder_the_english_names_are_hers() {
    // « or, where the server marks no folder `\Sent`, in the folder named so in English, as CM5
    // does for spam and trash; the same for `\Drafts` » (v2.0.192). Her standard `Sent` loses its
    // mark; `Drafts` exists, unmarked.
    let servers = Servers::start().await;
    let one = &servers.one;
    one.set_special_use(USER_ONE, "Sent", None);
    one.add_mailbox(USER_ONE, "Drafts", None, 7300);
    let me = "Person <person@one.test>";
    one.deliver_with_flags(USER_ONE, "Sent", &received("cm24 named sent unmarked", me, &[], ago(4)), ago(4), &["\\Seen"]);
    one.deliver_with_flags(USER_ONE, "Drafts", &received("cm24 named drafts unmarked", me, &[], ago(3)), ago(3), &["\\Draft"]);
    one.deliver(USER_ONE, "INBOX", &received("cm24 claims to be her, no marks", me, &[], ago(2)), ago(2));
    let device = Device::new("cm24-by-name", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;

    assert_eq!(sender(&persona, "cm24 named sent unmarked"), Sender::Hers, "with no folder marked \\Sent, the folder named Sent is not hers");
    assert_eq!(sender(&persona, "cm24 named drafts unmarked"), Sender::Hers, "with no folder marked \\Drafts, the folder named Drafts is not hers");
    assert!(
        matches!(sender(&persona, "cm24 claims to be her, no marks"), Sender::NotVerified { .. }),
        "received mail naming her address became hers by its From"
    );
    assert!(addresses(&persona).is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_each_mark_is_read_apart_a_marked_sent_does_not_stop_drafts_by_name() {
    // The server marks its sent folder (`Copies`) but no drafts folder: an unmarked `Sent` is not
    // hers, and the folder named `Drafts` is.
    let servers = Servers::start().await;
    let one = &servers.one;
    one.set_special_use(USER_ONE, "Sent", None);
    one.add_mailbox(USER_ONE, "Copies", Some("\\Sent"), 7310);
    one.add_mailbox(USER_ONE, "Drafts", None, 7311);
    let me = "Person <person@one.test>";
    one.deliver_with_flags(USER_ONE, "Copies", &received("cm24 marked copies", me, &[], ago(4)), ago(4), &["\\Seen"]);
    one.deliver(USER_ONE, "Sent", &received("cm24 unmarked sent beside a marked one", me, &[], ago(3)), ago(3));
    one.deliver_with_flags(USER_ONE, "Drafts", &received("cm24 drafts by name beside a marked sent", me, &[], ago(2)), ago(2), &["\\Draft"]);
    let device = Device::new("cm24-marks-apart", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;

    assert_eq!(sender(&persona, "cm24 marked copies"), Sender::Hers);
    assert!(
        matches!(sender(&persona, "cm24 unmarked sent beside a marked one"), Sender::NotVerified { .. }),
        "a folder merely named Sent was taken for hers although the server marks another \\Sent"
    );
    assert_eq!(
        sender(&persona, "cm24 drafts by name beside a marked sent"),
        Sender::Hers,
        "with no folder marked \\Drafts, the folder named Drafts is not hers"
    );
}
