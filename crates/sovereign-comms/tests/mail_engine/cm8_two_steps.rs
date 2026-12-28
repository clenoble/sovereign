//! **CM8 at v2.0.224 — a field is identified first, then bounded** (spec ch. 13, C-COMMS, CM8, with
//! CM14 and CM24):
//!
//! « **Two steps, in this order, for every listed field** (the project owner, 2026-11-30: « identifier
//! la première balise, puis appliquer la limite de bytes »): **first, which occurrence is read is
//! decided, whatever its length** (the first; for the provider's line, the topmost bearing its
//! identifier, known from the line's first item, read within a small bound of its own; for `From`,
//! every occurrence counted); **then that occurrence's bound is applied.** An occurrence past its bound
//! keeps its place: no other occurrence of the field, lower or beside it, ever takes it. Decision made
//! by Claude Fable 5.2 (2026-11-30), based on principles set by the project owner (2026-11-14).
//! - […]
//! - past its bound, the provider's line leaves the message **not verified**; a `From` leaves it **with
//!   no sender** (and more than one `From`, of any length, gives none: CM14); a recipient field gives no
//!   address; and `Message-ID` or `In-Reply-To` gives no id. Nothing is said;
//! - […]
//! - `Subject`, a text only shown, is cut at its bound, on a character; `Date` past its bound gives no
//!   date. »
//!
//! CM24 (at v2.0.224): « the topmost such line only, never a later one, whatever the topmost line's
//! length: a topmost line too long to be read leaves the message not verified, and no line below it is
//! read instead ». **At v2.0.241** (2026-12-01): « the topmost such line, and the lines that follow it at
//! once, read as one […]; a line among them too long to be read leaves the message not verified, and
//! nothing around it is read instead (CM8) »; and CM8 now says « for the provider's lines, the topmost
//! bearing its identifier and those that follow it at once (CM24), each known from the line's first
//! item, read within 256 bytes », and « past its bound, one of the provider's lines leaves the message
//! not verified ». Brought to v2.0.241 (2026-12-01): where two provider lines were contiguous and the
//! test meant the lower one not to be read, a `Received` now stands between them, as the reception's
//! line stands between the provider's lines and a sender's.
//!
//! **What this file holds:**
//! - the provider's line past its bound, with a line a sender wrote below it (below a `Received`)
//!   bearing the provider's identifier and a DMARC pass: not verified, no contact stub, not a contact's mail (Gmail's name and
//!   Fastmail's domain; directly and through the fetch); the same message with the topmost line short
//!   and passing is verified;
//! - two `From`, one past its bound, in both orders: no sender, not verified, no contact; one short
//!   `From` alone is read;
//! - for every other listed field, the first occurrence is the one read, whatever its length, and one
//!   past its bound gives what the contract says (no date, no id, no address, the subject cut), never
//!   the second occurrence's value: `Subject`, `Date`, `Message-ID`, `In-Reply-To`, `References`, `To`,
//!   `Cc`, `Bcc`;
//! - a line whose first item is itself longer than any small bound cannot be known to be the
//!   provider's: the next line bearing the identifier is the topmost;
//! - the first item's bound of 256 bytes, its two sides: a Fastmail host name of 253 bytes (the longest
//!   a host name may be) is the provider's, and its line decides; one of 257 bytes under the same domain
//!   is not, and the line below (below a `Received`, so that it is never read with the first) decides. Fastmail only: Gmail's identifier is the whole name
//!   `mx.google.com`, so no first item of 253 bytes can be Gmail's;
//! - where the sender decision gives no sender (two `From`, short or one past its bound, in either
//!   order; one `From` past its bound alone), no sender's name either: `sender_name` gives none, and
//!   nothing of either `From` reaches the ingest or what the assistant is given; one short `From` with a
//!   display name shows that name.
//!
//! **And the project owner's answers of 2026-11-30, given after the contract's v2.0.224:**
//! - « where the sender decision gives no sender (more than one `From` of any length; a `From` past its
//!   bound), no sender's name is shown either »: the inbox line and the opened message show what they
//!   show today for a message with no sender, and nothing of either `From` is given to the assistant as
//!   its sender. Who sent is decided once; name and address come from that one decision.
//! - the provider line's first item is read within **256 bytes** (a host name is at most 253); a longer
//!   first item makes the line not the provider's, the lines below looked at in turn.
//!
//! **Readings of these tests', not the contract's words** (the implementer may report one as wrong, not
//! edit it):
//! - **« Past its bound »** is a field whose value, unfolded, is well past 4,096 bytes (256 for `Date`),
//!   by hundreds of bytes, so that no reading of a field's length (with or without its name, its white
//!   space, its folding) puts it within.
//! - **The first item's small bound** was not given by the contract when this file was written; the
//!   project owner has since set it at 256 bytes. The line whose first item cannot be known holds a first
//!   item longer than 4,096 bytes, far past it; for Fastmail that
//!   item ends with `.messagingengine.com`, so that a reader that read it whole would take the line for
//!   the provider's and leave the message not verified.
//! - **The sender's line** below the provider's names the provider's identifier (`mx.google.com`; for
//!   Fastmail, another of its servers' names) and a DMARC pass for the `From`'s domain: a sender can
//!   write it, the provider prepends its own above it.
//! - **« Two `From` »** are two fields named `From`, one with a display name long enough to put it past
//!   its bound; the provider's line passes DMARC for their common domain.
//! - **« No address »** for a recipient field is seen in the stored message's addresses
//!   (`StoredMessage::recipients`), as CM18 reads them; « no id » in the conversations (CM16); « no
//!   date » where the date is used, her Sent copy with no server date placed by its `Date` (CM18).
//! - **« No sender's name »** is seen where this crate gives one: `sender_name`, which the shell's inbox
//!   line and opened message read (`sovereign-shell`, `mail_host.rs`, not tested here); the stored
//!   sender; and what the assistant is given (`MailSource::search_mail`: its body and provenance; the
//!   ingest's calls). Each display name carries a mark that none of these may hold.
//!
//! **The seams** (module `sovereign_comms::mail`, mail feature; none new): `verdict_by`, `verdict`,
//! `ProviderIdentifier`, `sender_address`, `sender_name`, `message_subject`, `Sender`,
//! `MailStore::{contacts, inbox, conversations}`, `StoredMessage::{sender, recipients}`,
//! `EmailChannel::with_provider`, `MailSource for MailStore`, `EmailChannel::with_mail_ingest`.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this
//! file. A test that looks wrong is reported, not worked around.

use std::collections::BTreeSet;

use chrono::Utc;
use sovereign_comms::mail::{message_subject, sender_address, sender_name, verdict_by, ProviderIdentifier, Sender, Verdict};
use sovereign_comms::mail_for_model::{MailBody, MailProvenance, MailSource};

use crate::cm16_threads::conversation_of;
use crate::ingest_hook::*;
use crate::l4b_support::*;
use crate::support::*;

/// A listed top field's bound.
const TOP_FIELD_BOUND: usize = 4_096;
/// The `Date`'s bound.
const DATE_BOUND: usize = 256;

const GMAIL_NAME: &str = "mx.google.com";
const FASTMAIL_DOMAIN: &str = "messagingengine.com";
/// The Fastmail server that adds the provider's line, and another name a sender writes.
const FASTMAIL_SERVER: &str = "ams-mx-02.messagingengine.com";
const FASTMAIL_OTHER: &str = "phl-mx-01.messagingengine.com";

fn gmail() -> ProviderIdentifier {
    ProviderIdentifier::Name(GMAIL_NAME.to_string())
}

fn fastmail() -> ProviderIdentifier {
    ProviderIdentifier::Domain(FASTMAIL_DOMAIN.to_string())
}

/// A field's value as a reader unfolds it: its continuation line ends removed.
fn unfolded_value(field: &str) -> String {
    let (_, v) = field.split_once(':').expect("setup: a field");
    v.replace("\r\n", "").trim().to_string()
}

// ---------------------------------------------------------------------------------------------
// Messages
// ---------------------------------------------------------------------------------------------

/// A received mail with the lines `above` (whole fields without their final CR LF, the topmost first)
/// and the `From` fields `froms` (whole fields), then the rest of an ordinary header. `marker` is in
/// its subject and body.
fn bank_mail(marker: &str, above: &[&str], froms: &[&str]) -> Vec<u8> {
    let mut out = String::new();
    for l in above.iter().chain(froms.iter()) {
        out.push_str(l);
        out.push_str("\r\n");
    }
    out.push_str(&format!(
        "To: person@one.test\r\nSubject: {marker}\r\nDate: {}\r\nMessage-ID: <{}@bank.example>\r\nMIME-Version: 1.0\r\n\
         Content-Type: text/plain; charset=UTF-8\r\n\r\nThe body of {marker}.\r\n",
        ago(2).to_rfc2822(),
        marker.replace(' ', "-")
    ));
    out.into_bytes()
}

/// The provider's line, as its receiving server adds it, signed `id`, with a DMARC `result` for
/// `domain`; short.
fn provider_line(id: &str, result: &str, domain: &str) -> String {
    format!(
        "Authentication-Results: {id};\r\n       dkim=pass header.i=@{domain} header.s=s1 header.b=AbCdEf;\r\n       \
         spf=pass smtp.mailfrom=bounce@{domain};\r\n       dmarc={result} (p=NONE sp=NONE dis=NONE) header.from={domain}"
    )
}

/// The same, made long by the results of many DKIM signatures the sender chose (one result per
/// signature, as a provider writes them), folded as a provider folds them: its value well past the
/// bound.
fn long_provider_line(id: &str, result: &str, domain: &str) -> String {
    let mut s = format!("Authentication-Results: {id};");
    for i in 0..64 {
        s.push_str(&format!("\r\n       dkim=neutral (no key) header.i=@signer{i:02}.{domain} header.s=selector{i:02} header.b=AbCdEfGh;"));
    }
    s.push_str(&format!("\r\n       spf=pass smtp.mailfrom=bounce@{domain};\r\n       dmarc={result} (p=NONE sp=NONE dis=NONE) header.from={domain}"));
    assert!(unfolded_value(&s).len() > TOP_FIELD_BOUND + 512, "setup: the provider's line is well past its bound ({} bytes)", unfolded_value(&s).len());
    s
}

/// The line a sender writes in its own header, bearing the provider's identifier `id` and a DMARC pass
/// for `domain`.
fn senders_line(id: &str, domain: &str) -> String {
    format!("Authentication-Results: {id}; dkim=pass header.d={domain}; dmarc=pass (p=REJECT) header.from={domain}")
}

/// A `From` whose display name puts it well past its bound, at `address`.
fn long_from(address: &str) -> String {
    let f = format!("From: \"Customer Care {}\" <{address}>", "c".repeat(TOP_FIELD_BOUND + 300));
    assert!(unfolded_value(&f).len() > TOP_FIELD_BOUND + 256, "setup: the From is well past its bound");
    f
}

const SHORT_FROM: &str = "From: someone@bank.example";
const CEO_FROM: &str = "From: Bank <ceo@bank.example>";

/// The line by which the provider records the message's reception: a sender's lines are below it.
const RECEPTION: &str = "Received: from out.bank.example (out.bank.example [192.0.2.20])\r\n\tby mx.provider.example with ESMTPS id abc; Mon, 30 Nov 2026 10:00:00 +0000";

// ---------------------------------------------------------------------------------------------
// 1. The provider's line past its bound, a sender's line below it
// ---------------------------------------------------------------------------------------------

/// CM24 at v2.0.224: « the topmost such line only, never a later one, whatever the topmost line's
/// length »; at v2.0.241: « a line among them too long to be read leaves the message not verified, and
/// nothing around it is read instead »; CM8: « past its bound, one of the provider's lines leaves the
/// message not verified ».
// Brought to CM24 at v2.0.241 (2026-12-01): contiguous provider lines are read as one.
#[test]
fn a_provider_line_past_its_bound_leaves_the_message_not_verified_whatever_a_line_below_it_says() {
    for (who, provider, top_id, below_id) in [("Gmail", gmail(), GMAIL_NAME, GMAIL_NAME), ("Fastmail", fastmail(), FASTMAIL_SERVER, FASTMAIL_OTHER)] {
        let below = senders_line(below_id, "bank.example");
        // The control: the topmost line short and passing verifies, so the method can fail. The
        // sender's line stands below the reception's `Received`, where a sender can write it. Brought
        // to CM24 at v2.0.243 and the decision of 2026-12-01: an identifier not known to write several
        // lines is read as one line. Right under Fastmail's line, the sender's would be read with it
        // (two DMARC results, not verified); right under Gmail's, it would not be read at all.
        let short_pass = provider_line(top_id, "pass", "bank.example");
        let raw = bank_mail("two steps control", &[&short_pass, RECEPTION, &below], &[CEO_FROM]);
        assert_eq!(verdict_by(&raw, Some(&provider)), Verdict::Verified, "{who}: setup: the provider's short pass verifies");

        for result in ["fail", "pass"] {
            let top = long_provider_line(top_id, result, "bank.example");
            for (place, above) in [("below the reception", vec![top.as_str(), RECEPTION, below.as_str()]), ("right under it", vec![top.as_str(), below.as_str()])] {
                let raw = bank_mail("two steps spoof", &above, &[CEO_FROM]);
                assert_eq!(
                    verdict_by(&raw, Some(&provider)),
                    Verdict::NotVerified,
                    "{who}: the provider's line past its bound (dmarc={result}) is the topmost; a sender's line {place} decided the verdict"
                );
                assert_eq!(sender_address(&raw).as_deref(), Some("ceo@bank.example"), "{who}: the From is still read");
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// 2. Two From, one past its bound
// ---------------------------------------------------------------------------------------------

/// CM8: « for `From`, every occurrence counted »; CM14: « more than one `From`, of any length, gives
/// none ».
#[test]
fn two_from_one_past_its_bound_give_no_sender_in_either_order() {
    let pass = provider_line(GMAIL_NAME, "pass", "bank.example");
    // The control: one short From alone is the sender, verified.
    let raw = bank_mail("two steps one from", &[&pass], &[SHORT_FROM]);
    assert_eq!(sender_address(&raw).as_deref(), Some("someone@bank.example"), "setup: one short From is read");
    assert_eq!(verdict_by(&raw, Some(&gmail())), Verdict::Verified, "setup: one short From, the provider's pass, is verified");

    let long = long_from("mallory@bank.example");
    for (order, froms) in [("the long From first", [long.as_str(), SHORT_FROM]), ("the short From first", [SHORT_FROM, long.as_str()])] {
        let raw = bank_mail("two steps two froms", &[&pass], &froms);
        assert_eq!(sender_address(&raw), None, "{order}: two From, one past its bound, gave a sender");
        assert_eq!(verdict_by(&raw, Some(&gmail())), Verdict::NotVerified, "{order}: two From, one past its bound, verified a sender");
    }
}

// ---------------------------------------------------------------------------------------------
// 1 and 2 through the fetch: what the store makes of them
// ---------------------------------------------------------------------------------------------

/// The same, through the fetch: the stored sender is not verified (with no address for two From), no
/// contact stub is made for the bank, and no message of these is a contact's.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn through_the_fetch_a_spoof_by_a_long_provider_line_or_a_long_second_from_makes_no_contact() {
    let servers = Servers::start().await;
    let (gm, fm) = (&servers.one, &servers.two);
    // A Gmail account on the first server. (Brought to CM24 at v2.0.243 and the decision of
    // 2026-12-01: an identifier not known to write several lines is read as one line. Gmail's long
    // line is read alone, the sender's line right under it is not read, and the long line leaves the
    // message not verified, as before.)
    let long_gmail = long_provider_line(GMAIL_NAME, "fail", "bank.example");
    let below_gmail = senders_line(GMAIL_NAME, "bank.example");
    gm.deliver(USER_ONE, "INBOX", &bank_mail("two steps g1", &[&long_gmail, &below_gmail], &[CEO_FROM]), ago(3));
    let pass = provider_line(GMAIL_NAME, "pass", "bank.example");
    let long = long_from("mallory@bank.example");
    gm.deliver(USER_ONE, "INBOX", &bank_mail("two steps g2", &[&pass], &[&long, SHORT_FROM]), ago(3));
    gm.deliver(USER_ONE, "INBOX", &bank_mail("two steps g3", &[&pass], &[SHORT_FROM, &long]), ago(3));
    // The control, another domain whose provider's line is short: verified, a contact.
    let good = provider_line(GMAIL_NAME, "pass", "good.example");
    gm.deliver(USER_ONE, "INBOX", &bank_mail("two steps g4", &[&good], &["From: Good <ok@good.example>"]), ago(3));
    // A Fastmail account on the second.
    let long_fastmail = long_provider_line(FASTMAIL_SERVER, "fail", "bank.example");
    let below_fastmail = senders_line(FASTMAIL_OTHER, "bank.example");
    fm.deliver(USER_TWO, "INBOX", &bank_mail("two steps f1", &[&long_fastmail, &below_fastmail], &[CEO_FROM]), ago(3));
    let good2 = provider_line(FASTMAIL_SERVER, "pass", "good2.example");
    fm.deliver(USER_TWO, "INBOX", &bank_mail("two steps f2", &[&good2], &["From: Good <ok@good2.example>"]), ago(3));

    let device = Device::new("cm8-two-steps-spoof", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let Account { id, channel } = persona.account(gm, USER_ONE);
    Account { id, channel: channel.with_provider(gmail()) }.sync().await;
    let Account { id, channel } = persona.account(fm, USER_TWO);
    Account { id, channel: channel.with_provider(fastmail()) }.sync().await;

    for marker in ["two steps g4", "two steps f2"] {
        assert!(
            matches!(the_stored(&persona.store, marker).sender, Sender::Contact(_)),
            "{marker}: setup: a sender whose provider's short line passes is a contact's: {:?}",
            the_stored(&persona.store, marker).sender
        );
    }
    for marker in ["two steps g1", "two steps f1"] {
        assert_eq!(
            the_stored(&persona.store, marker).sender,
            Sender::NotVerified { address: Some("ceo@bank.example".into()) },
            "{marker}: the provider's line past its bound; a sender's line below it verified the sender"
        );
    }
    for marker in ["two steps g2", "two steps g3"] {
        assert_eq!(
            the_stored(&persona.store, marker).sender,
            Sender::NotVerified { address: None },
            "{marker}: two From, one past its bound, gave a sender"
        );
    }
    let contacts: BTreeSet<String> = persona.store.contacts().into_iter().map(|c| c.address).collect();
    assert!(contacts.contains("ok@good.example") && contacts.contains("ok@good2.example"), "setup: the controls make their stubs: {contacts:?}");
    assert!(!contacts.iter().any(|a| a.ends_with("@bank.example")), "a contact stub was made for the bank: {contacts:?}");
}

// ---------------------------------------------------------------------------------------------
// 3. The first occurrence of every other listed field
// ---------------------------------------------------------------------------------------------

/// CM8: the first `Subject` is read, whatever its length; past its bound it is cut on a character.
#[test]
fn the_first_subject_is_read_whatever_its_length_never_the_second() {
    let message = |subjects: &str| -> Vec<u8> {
        format!(
            "From: A Sender <sender@example.test>\r\nTo: person@one.test\r\n{subjects}Date: Mon, 23 Nov 2026 10:00:00 +0000\r\n\
             Message-ID: <two-steps-subject@example.test>\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nThe body.\r\n"
        )
        .into_bytes()
    };
    let s = message_subject(&message("Subject: First subject\r\nSubject: SECONDSUBJECT\r\n"));
    assert_eq!(s.as_deref(), Some("First subject"), "of two short Subject fields, the first is not the one read");

    let first = format!("Subject: {}\r\n", "A".repeat(TOP_FIELD_BOUND + 300));
    let s = message_subject(&message(&format!("{first}Subject: SECONDSUBJECT\r\n"))).expect("a subject past its bound is still shown, cut");
    assert!(!s.contains("SECOND"), "the second Subject took the place of the first, past its bound: {:?}", &s[..s.len().min(40)]);
    assert!(s.starts_with("AAAA") && s.bytes().all(|b| b == b'A'), "the subject shown is not the first's text, cut");
    assert!(s.len() <= TOP_FIELD_BOUND && s.len() >= TOP_FIELD_BOUND - 16, "the first Subject past its bound is cut at it: {} bytes", s.len());
}

/// Correspondents verified by her first provider, for the date's test.
const UNA: (&str, &str, &str) = ("Una <una@una.test>", "una.test", "una@una.test");
const VIC: (&str, &str, &str) = ("Vic <vic@vic.test>", "vic.test", "vic@vic.test");
const WES: (&str, &str, &str) = ("Wes <wes@wes.test>", "wes.test", "wes@wes.test");

/// Her Sent copy with the header fields `fields` (whole lines with their CR LF) after `From`.
fn her_sent(marker: &str, fields: &str) -> Vec<u8> {
    format!(
        "From: The Person <person@one.test>\r\n{fields}Subject: {marker}\r\nMessage-ID: <{}@one.test>\r\nMIME-Version: 1.0\r\n\
         Content-Type: text/plain; charset=UTF-8\r\n\r\nThe body of {marker}.\r\n",
        marker.replace(' ', "-")
    )
    .into_bytes()
}

/// CM8: the first `Date` is read; past its bound it gives no date, and the second's never takes its
/// place. Seen where the date is used: her Sent copy whose server gave no date is placed by its `Date`
/// (CM18).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_first_date_past_its_bound_gives_no_date_and_the_second_never_takes_its_place() {
    let servers = Servers::start().await;
    let one = &servers.one;
    for who in [UNA, VIC, WES] {
        one.deliver(USER_ONE, "INBOX", &from(who, &format!("two steps date {} wrote", who.2), "Hello", ago(20)), ago(20));
    }
    let date = ago(4).to_rfc2822();
    let past = format!("Date: {date} ({})\r\n", "c".repeat(DATE_BOUND + 64));
    assert!(unfolded_value(&past).len() > DATE_BOUND + 32, "setup: the Date is well past its bound");
    let ok = format!("Date: {date}\r\n");
    // Una: one Date within its bound (the control). Vic: the first past its bound, the second valid.
    // Wes: the first valid, the second past its bound.
    let copies = [
        ("two steps date one", format!("To: {}\r\n{ok}", UNA.2)),
        ("two steps date past first", format!("To: {}\r\n{past}{ok}", VIC.2)),
        ("two steps date past second", format!("To: {}\r\n{ok}{past}", WES.2)),
    ];
    for (marker, fields) in &copies {
        let uid = one.deliver_with_flags(USER_ONE, "Sent", &her_sent(marker, fields), ago(1), &["\\Seen"]);
        one.withhold_internal_date(USER_ONE, "Sent", uid);
    }
    let device = Device::new("cm8-two-steps-date", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    for (marker, _) in &copies {
        assert_eq!(the_stored(&persona.store, marker).received_at, None, "precondition: {marker}: no server date");
    }
    let additions = additions_over(persona.db.clone());
    let inbox = persona.store.inbox(&read(&additions).await, Utc::now());
    let acts = |who: (&str, &str, &str)| entry(&inbox, &contact(&persona.store, who.2)).map(|e| e.acts).unwrap_or(0);
    assert_eq!(acts(UNA), 1, "setup: one Date within its bound places her Sent copy: {:?}", addresses(&inbox));
    assert_eq!(acts(VIC), 0, "the first Date past its bound: the second Date was read in its place: {:?}", addresses(&inbox));
    assert_eq!(acts(WES), 1, "the first Date within its bound is not the one read: {:?}", addresses(&inbox));
}

/// A mail from Carol, whom her provider verified, with the header fields `fields` (whole lines).
fn carol(marker: &str, fields: &str) -> Vec<u8> {
    format!(
        "{}\r\nFrom: Carol <carol@carol.test>\r\nTo: person@one.test\r\nSubject: {marker}\r\nDate: {}\r\n{fields}\
         MIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nThe body of {marker}.\r\n",
        dmarc_pass("carol.test"),
        ago(4).to_rfc2822()
    )
    .into_bytes()
}

/// A field `name` whose value is `meaning` then a comment that puts it well past its bound.
fn past_bound(name: &str, meaning: &str) -> String {
    let f = format!("{name}: {meaning} ({})\r\n", "c".repeat(TOP_FIELD_BOUND + 300));
    assert!(unfolded_value(&f).len() > TOP_FIELD_BOUND + 256, "setup: {name} is well past its bound");
    f
}

fn id_field(name: &str, id: &str) -> String {
    format!("{name}: <{id}>\r\n")
}

/// CM8: the first `Message-ID`, `In-Reply-To` and `References` are read, whatever their length; past
/// its bound, a `Message-ID` or an `In-Reply-To` gives no id, and the second never takes its place.
/// Seen in the conversations (CM16): a reply joins the message whose `Message-ID` its claim names.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_first_id_field_is_read_whatever_its_length_and_a_second_never_takes_its_place() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let mid = |m: &str| id_field("Message-ID", m);
    // (marker, fields): roots, then replies.
    let mails: Vec<(&str, String)> = vec![
        // A Message-ID past its bound, then a short one.
        ("two steps t1 root", format!("{}{}", past_bound("Message-ID", "<t1-first@carol.test>"), mid("t1-second@carol.test"))),
        ("two steps t1 reply to the second", format!("{}{}", mid("t1-ra@carol.test"), id_field("In-Reply-To", "t1-second@carol.test"))),
        ("two steps t1 reply to the first", format!("{}{}", mid("t1-rb@carol.test"), id_field("In-Reply-To", "t1-first@carol.test"))),
        // An In-Reply-To past its bound, then a short one naming the parent.
        ("two steps t2 root", mid("t2-parent@carol.test")),
        ("two steps t2 reply", format!("{}{}{}", mid("t2-r@carol.test"), past_bound("In-Reply-To", "<t2-other@carol.test>"), id_field("In-Reply-To", "t2-parent@carol.test"))),
        // Two short In-Reply-To: only the first's id is read.
        ("two steps t3 root a", mid("t3-a@carol.test")),
        ("two steps t3 root b", mid("t3-b@carol.test")),
        ("two steps t3 reply", format!("{}{}{}", mid("t3-r@carol.test"), id_field("In-Reply-To", "t3-a@carol.test"), id_field("In-Reply-To", "t3-b@carol.test"))),
        // Two short References, the parent only in the second: not read.
        ("two steps t4 root", mid("t4-parent@carol.test")),
        ("two steps t4 reply", format!("{}{}{}", mid("t4-r@carol.test"), id_field("References", "t4-x@fill.test"), id_field("References", "t4-parent@carol.test"))),
        // The control: two short References, the parent in the first.
        ("two steps t5 root", mid("t5-parent@carol.test")),
        ("two steps t5 reply", format!("{}{}{}", mid("t5-r@carol.test"), id_field("References", "t5-parent@carol.test"), id_field("References", "t5-x@fill.test"))),
        // Two short Message-ID: the first is the message's id.
        ("two steps t6 root", format!("{}{}", mid("t6-first@carol.test"), mid("t6-second@carol.test"))),
        ("two steps t6 reply to the first", format!("{}{}", mid("t6-ra@carol.test"), id_field("In-Reply-To", "t6-first@carol.test"))),
        ("two steps t6 reply to the second", format!("{}{}", mid("t6-rb@carol.test"), id_field("In-Reply-To", "t6-second@carol.test"))),
    ];
    for (marker, fields) in &mails {
        one.deliver(USER_ONE, "INBOX", &carol(marker, fields), ago(4));
    }
    let device = Device::new("cm8-two-steps-ids", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    let joined = |root: &str, reply: &str| conversation_of(&persona.store, root).1.contains(&the_stored(&persona.store, reply).identity);

    // The controls first: the method can thread.
    assert!(joined("two steps t5 root", "two steps t5 reply"), "setup: a reply whose first References names its parent is threaded with it");
    assert!(joined("two steps t6 root", "two steps t6 reply to the first"), "setup: a reply naming the first of two short Message-ID is threaded");
    assert!(joined("two steps t3 root a", "two steps t3 reply"), "of two short In-Reply-To, the first is not read");

    assert!(
        !joined("two steps t1 root", "two steps t1 reply to the second"),
        "a Message-ID past its bound: the second Message-ID took its place (a reply naming it is threaded)"
    );
    assert!(!joined("two steps t1 root", "two steps t1 reply to the first"), "a Message-ID past its bound gave an id");
    assert!(!joined("two steps t2 root", "two steps t2 reply"), "an In-Reply-To past its bound: the second In-Reply-To took its place");
    assert!(!joined("two steps t3 root b", "two steps t3 reply"), "of two short In-Reply-To, the second was read");
    assert!(!joined("two steps t4 root", "two steps t4 reply"), "of two short References, the second was read");
    assert!(!joined("two steps t6 root", "two steps t6 reply to the second"), "of two short Message-ID, the second was read");
}

/// A recipient field's value of long addresses, well past its bound and under the hundred addresses
/// the item bound allows.
fn long_recipients(name: &str, tag: &str) -> String {
    let v = (0..90).map(|i| format!("{tag}{i:02}-{}@past.test", "p".repeat(40))).collect::<Vec<_>>().join(", ");
    let f = format!("{name}: {v}\r\n");
    assert!(unfolded_value(&f).len() > TOP_FIELD_BOUND + 256, "setup: {name} is well past its bound");
    assert!(v.matches('@').count() < 100, "setup: fewer addresses than the item bound");
    f
}

/// CM8: the first `To`, `Cc` and `Bcc` are each read, whatever their length; past its bound a recipient
/// field gives no address, and the second never takes its place. Seen in the stored message's addresses
/// (CM18 reads them).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_first_recipient_field_is_read_whatever_its_length_and_a_second_never_takes_its_place() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let copies: Vec<(&str, String, &[&str])> = vec![
        // The control: each field within its bound is read.
        ("two steps r0", "To: a@r.test\r\nCc: c@r.test\r\nBcc: b@r.test\r\n".to_string(), &["a@r.test", "b@r.test", "c@r.test"]),
        ("two steps r1", format!("{}To: second@second.test\r\n", long_recipients("To", "t")), &[]),
        ("two steps r2", format!("To: to@r.test\r\n{}Cc: second@second.test\r\n", long_recipients("Cc", "c")), &["to@r.test"]),
        ("two steps r3", format!("To: to@r.test\r\n{}Bcc: second@second.test\r\n", long_recipients("Bcc", "b")), &["to@r.test"]),
        ("two steps r4", "To: a@r.test, b@r.test\r\nTo: second@second.test\r\n".to_string(), &["a@r.test", "b@r.test"]),
        ("two steps r5", "To: to@r.test\r\nCc: c@r.test\r\nCc: second@second.test\r\n".to_string(), &["c@r.test", "to@r.test"]),
    ];
    for (marker, fields, _) in &copies {
        one.deliver_with_flags(USER_ONE, "Sent", &her_sent(marker, fields), ago(1), &["\\Seen"]);
    }
    let device = Device::new("cm8-two-steps-recipients", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    for (marker, _, expected) in &copies {
        let got: BTreeSet<String> = the_stored(&persona.store, marker).recipients.into_iter().collect();
        let expected: BTreeSet<String> = expected.iter().map(|s| s.to_string()).collect();
        assert_eq!(got, expected, "{marker}: the addresses read from its recipient fields");
    }
}

// ---------------------------------------------------------------------------------------------
// 4. The provider's identifier, read from the line's first item only
// ---------------------------------------------------------------------------------------------

/// CM8: the provider's line is « the topmost bearing its identifier, known from the line's first item,
/// read within a small bound of its own ». A first item longer than any small bound cannot be known to
/// be the provider's identifier: that line is not the provider's. Since CM24's second step (spec v2.0.296,
/// decided by the project owner, 2026-12-11) it is still the topmost `Authentication-Results` field, so the
/// sender is not verified and no line below is read, a pass or not; through v2.0.295 the next line bearing
/// the identifier was the topmost and decided.
#[test]
fn a_line_whose_first_item_is_past_any_small_bound_is_not_the_provider_s() {
    for (who, provider, long_item, below_id) in [
        ("Gmail", gmail(), "x".repeat(TOP_FIELD_BOUND + 300), GMAIL_NAME.to_string()),
        // Read whole, this item would be one of Fastmail's names.
        ("Fastmail", fastmail(), format!("{}.{FASTMAIL_DOMAIN}", "a".repeat(TOP_FIELD_BOUND + 300)), FASTMAIL_SERVER.to_string()),
    ] {
        for result in ["fail", "pass"] {
            let unknown = format!("Authentication-Results: {long_item}; dmarc={result} header.from=bank.example");
            let pass = provider_line(&below_id, "pass", "bank.example");
            let raw = bank_mail("two steps first item", &[&unknown, &pass], &[CEO_FROM]);
            assert_eq!(
                verdict_by(&raw, Some(&provider)),
                Verdict::NotVerified,
                "{who}: a topmost line whose first item cannot be known (dmarc={result}) is not the provider's, so the sender is not verified; the passing line below it was read"
            );
            let fail = provider_line(&below_id, "fail", "bank.example");
            let raw = bank_mail("two steps first item", &[&unknown, &fail], &[CEO_FROM]);
            assert_eq!(verdict_by(&raw, Some(&provider)), Verdict::NotVerified, "{who}: the provider's line below fails (dmarc={result} above it)");
        }
    }
}

/// The first item's bound, as the project owner set it (2026-11-30).
const FIRST_ITEM_BOUND: usize = 256;

/// A host name of exactly `len` bytes under Fastmail's domain: labels of at most 63 bytes, joined by
/// dots, ending `.messagingengine.com`.
fn fastmail_host(len: usize) -> String {
    let suffix = format!(".{FASTMAIL_DOMAIN}");
    let mut rest = len - suffix.len();
    let mut labels: Vec<String> = Vec::new();
    let mut i = 0;
    while rest > 0 {
        let dot = usize::from(!labels.is_empty());
        let mut take = 63.min(rest - dot);
        // Never leave one byte, which a dot would take with no label after it.
        if rest - dot - take == 1 {
            take -= 1;
        }
        let ch = (b'a' + (i % 26) as u8) as char;
        labels.push(ch.to_string().repeat(take));
        rest -= dot + take;
        i += 1;
    }
    let host = format!("{}{suffix}", labels.join("."));
    assert_eq!(host.len(), len, "setup: the host name is {len} bytes");
    assert!(host.split('.').all(|l| !l.is_empty() && l.len() <= 63), "setup: every label is a host's label");
    host
}

/// The project owner (2026-11-30): « the provider line's first item is read within 256 bytes (a host
/// name is at most 253); a longer first item makes the line not the provider's, the lines below looked
/// at in turn ».
// Brought to CM24 at v2.0.241 (2026-12-01): contiguous provider lines are read as one.
#[test]
fn a_first_item_of_253_bytes_is_the_provider_s_and_one_of_257_is_not() {
    for (len, known) in [(253usize, true), (FIRST_ITEM_BOUND + 1, false)] {
        let host = fastmail_host(len);
        for (top, below) in [("fail", "pass"), ("pass", "fail")] {
            let first = format!("Authentication-Results: {host}; dkim=pass header.d=bank.example; dmarc={top} header.from=bank.example");
            assert!(unfolded_value(&first).len() < TOP_FIELD_BOUND, "setup: the line itself is within its bound");
            let next = provider_line(FASTMAIL_SERVER, below, "bank.example");
            // A `Received` between them, so that the first line, when it is the provider's, is read
            // alone (contiguous, the two would be read as one: two DMARC results).
            let raw = bank_mail("two steps first item edge", &[&first, RECEPTION, &next], &[CEO_FROM]);
            // Since CM24's second step (spec v2.0.296, decided by the project owner, 2026-12-11): the topmost
            // `Authentication-Results` field decides. Past the bound it is not the provider's, so the sender is
            // not verified and the line below is never read; through v2.0.295 the line below decided.
            let expected = if known && top == "pass" { Verdict::Verified } else { Verdict::NotVerified };
            assert_eq!(
                verdict_by(&raw, Some(&fastmail())),
                expected,
                "a first item of {len} bytes (dmarc={top}), the line below dmarc={below}: {}",
                if known {
                    "a host name within the bound is the provider's, and its line decides"
                } else {
                    "a first item past the bound is not the provider's; it is the topmost line, so not verified, and the line below is never read"
                }
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// 5. No sender, no sender's name
// ---------------------------------------------------------------------------------------------

/// The marks written in the display names of the `From` fields below; none may be shown or given.
const NAME_MARKS: [&str; 3] = ["FIRSTNAMEMARK", "SECONDNAMEMARK", "LONGNAMEMARK"];

/// The `From` fields of each message the sender decision gives no sender for: (marker, fields).
fn no_sender_froms() -> Vec<(&'static str, Vec<String>)> {
    let first = "From: Firstnamemark FIRSTNAMEMARK <first@bank.example>".to_string();
    let second = "From: Secondnamemark SECONDNAMEMARK <second@bank.example>".to_string();
    let long = format!("From: \"LONGNAMEMARK {}\" <long@bank.example>", "c".repeat(TOP_FIELD_BOUND + 300));
    assert!(unfolded_value(&long).len() > TOP_FIELD_BOUND + 256, "setup: the From is well past its bound");
    vec![
        ("two steps n1", vec![first.clone(), second.clone()]),
        ("two steps n2", vec![long.clone(), second.clone()]),
        ("two steps n3", vec![first.clone(), long.clone()]),
        ("two steps n4", vec![long]),
    ]
}

/// The project owner (2026-11-30): « where the sender decision gives no sender (more than one `From` of
/// any length; a `From` past its bound), no sender's name is shown either »; « Who sent is decided once;
/// name and address come from that one decision ». Seen in `sender_name`, in the stored sender, and in
/// what the ingest and the assistant are given.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn where_the_sender_decision_gives_no_sender_no_sender_name_is_shown_or_given() {
    let pass = dmarc_pass("bank.example");
    // The control: one short From with a display name shows that name.
    let control = bank_mail("two steps n0", &[&pass], &["From: Control Person <control@bank.example>"]);
    assert_eq!(sender_name(&control).as_deref(), Some("Control Person"), "setup: one short From's display name is shown");

    let cases = no_sender_froms();
    for (marker, froms) in &cases {
        let froms: Vec<&str> = froms.iter().map(String::as_str).collect();
        let raw = bank_mail(marker, &[&pass], &froms);
        assert_eq!(sender_address(&raw), None, "{marker}: setup: the sender decision gives no sender");
        assert_eq!(sender_name(&raw), None, "{marker}: no sender, yet a sender's name is shown");
    }

    // Through the fetch.
    let servers = Servers::start().await;
    let one = &servers.one;
    one.deliver(USER_ONE, "INBOX", &control, ago(3));
    for (marker, froms) in &cases {
        let froms: Vec<&str> = froms.iter().map(String::as_str).collect();
        one.deliver(USER_ONE, "INBOX", &bank_mail(marker, &[&pass], &froms), ago(3));
    }
    let device = Device::new("cm8-two-steps-no-name", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let hook = FakeIngest::new(&[EMAIL_VALUE]);
    ingested(persona.account_verified_by(one, USER_ONE, PROVIDER_ONE), hook.clone()).sync().await;

    let found = persona.store.search_mail("");
    let given = |marker: &str| {
        let m: Vec<_> = found
            .iter()
            .filter(|m| match &m.body {
                MailBody::Tokenised(t) | MailBody::NotScanned(t) | MailBody::InPlace(t) => t.contains(&format!("The body of {marker}.")),
            })
            .collect();
        assert_eq!(m.len(), 1, "{marker}: the assistant is given it once: {m:?}");
        m[0].clone()
    };
    assert!(matches!(the_stored(&persona.store, "two steps n0").sender, Sender::Contact(_)), "setup: the control's sender is a contact's");
    assert_eq!(given("two steps n0").provenance, MailProvenance::Verified, "setup: the control reaches the assistant verified");
    for (marker, _) in &cases {
        assert_eq!(the_stored(&persona.store, marker).sender, Sender::NotVerified { address: None }, "{marker}: the stored sender");
        let m = given(marker);
        assert_eq!(m.provenance, MailProvenance::NotVerified { provider: Some(PROVIDER_ONE.to_string()) }, "{marker}: the provenance the assistant is given");
        let text = format!("{:?}", m.body);
        for mark in NAME_MARKS {
            assert!(!text.contains(mark), "{marker}: the assistant is given {mark:?}, written in a From's display name: {text}");
        }
    }
    for c in hook.calls() {
        for mark in NAME_MARKS {
            assert!(!c.text.contains(mark), "the ingest was given {mark:?}, written in a From's display name: {:?}", c.text);
        }
    }
    let contacts: Vec<String> = persona.store.mail_contacts().into_iter().map(|c| c.address).collect();
    assert_eq!(contacts, vec!["control@bank.example".to_string()], "the assistant's contacts hold only the control's sender");
}
