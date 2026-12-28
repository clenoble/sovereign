//! **CM24 at v2.0.208 — a provider whose receiving servers each sign their own name is known by its
//! domain** (spec ch. 13, *Email, read-only — contract (C-COMMS)*, CM24; a mend placed with step
//! L4d).
//!
//! « The identifier is matched whole, never as a part of a longer name. **For a provider whose
//! receiving servers each sign their own name, the identifier is the provider's domain:** a line's
//! identifier is the provider's when it is that domain, or ends with a dot and that domain, so
//! `ams-mx-02.messagingengine.com` is Fastmail's and `messagingengine.com.example` or
//! `xmessagingengine.com` is not. Known in v0.0.14: `imap.gmail.com` by the name `mx.google.com`,
//! `imap.fastmail.com` by the domain `messagingengine.com` (read in the headers of received Fastmail
//! messages, 2026-11-28; the structure survey counts it). Decision made by Claude Fable 5.2
//! (2026-11-28), based on principles set by the project owner (2026-11-14). Any such header bearing
//! another identifier is a sender's claim and is ignored. »
//! And, at v2.0.241: « the topmost such line, and the lines that follow it at once, read as one »,
//! the first other field or a line with another identifier ending them; « Verified, in v0.0.14,
//! means the provider's DMARC pass for the visible `From` address's domain, and nothing else: exactly
//! one DMARC result among the provider's lines above, and a pass ». (Until v2.0.241: « the topmost
//! such line only, never a later one ».)
//!
//! **Held here:**
//! - a Fastmail account: lines signed `phl-mx-05.messagingengine.com`, `phl-mx-01…`,
//!   `ams-mx-02…`, `ams-mx-01…`, and `messagingengine.com` itself, with a DMARC pass for the
//!   `From`'s domain, verify; `messagingengine.com.example`, `xmessagingengine.com` and other names
//!   that only contain the domain do not;
//! - Gmail is still known by the whole name `mx.google.com` only: `foo.mx.google.com` and
//!   `google.com` are not Gmail's;
//! - by domain too, two contiguous provider lines read as one (two DMARC results: not verified), a
//!   line of another identifier ignored, and a
//!   DMARC pass for another domain than the `From`'s not a pass;
//! - the table of known providers (`imap.gmail.com`, `imap.fastmail.com`; any other server not
//!   known), the server read in the one form the gate reads it (LG4: case and a final dot folded);
//! - through the engine, a Fastmail account's senders verified by the per-server lines.
//!
//! **The seams** (module `sovereign_comms::mail`, mail feature; none of the earlier seams changes:
//! `verdict(raw, Some(name))` and `EmailChannel::with_provider_identifier(name)` keep their meaning,
//! a name matched whole, as `cm24_verified` holds):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `ProviderIdentifier` | `#[derive(Clone, Debug, PartialEq, Eq)] pub enum ProviderIdentifier { Name(String), Domain(String) }` | a provider's identifier as an account's configuration names it: a name, matched whole, or a domain, matched whole or as the last labels after a dot |
//! | `verdict_by` | `pub fn verdict_by(raw: &[u8], provider: Option<&ProviderIdentifier>) -> Verdict` | CM24's verdict for that identifier; `verdict(raw, Some(n))` is `verdict_by(raw, Some(&ProviderIdentifier::Name(n.into())))`, `None` verifies no sender |
//! | `known_provider` | `pub fn known_provider(imap_server: &str) -> Option<ProviderIdentifier>` | the providers known in v0.0.14, by their IMAP server: `imap.gmail.com` → `Name("mx.google.com")`, `imap.fastmail.com` → `Domain("messagingengine.com")`, any other → `None`; the server read as the gate reads it (case and a final dot folded) |
//! | `EmailChannel::with_provider` | `pub fn with_provider(self, provider: ProviderIdentifier) -> Self` | the account's identifier, a name or a domain; `with_provider_identifier(n)` is `with_provider(ProviderIdentifier::Name(n.into()))` |
//!
//! **Readings chosen** (the implementer may report one as wrong, not edit it): an identifier's case
//! is not tested (the contract says nothing of it); the shell's use of `known_provider` (the
//! account form's sentence) is held in `sovereign-shell`, `src/l4d_mends_shell_tests.rs`.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use sovereign_comms::mail::{known_provider, verdict, verdict_by, ProviderIdentifier, Sender, Verdict};

use crate::support::*;

const FASTMAIL_DOMAIN: &str = "messagingengine.com";
const GMAIL_NAME: &str = "mx.google.com";

/// Fastmail's receiving servers, as they sign the lines they add (read in received Fastmail
/// messages, 2026-11-28).
const FASTMAIL_SERVERS: [&str; 4] = [
    "phl-mx-05.messagingengine.com",
    "phl-mx-01.messagingengine.com",
    "ams-mx-02.messagingengine.com",
    "ams-mx-01.messagingengine.com",
];

/// Names that hold Fastmail's domain without being it, or a name under it.
const NOT_FASTMAIL: [&str; 5] = [
    "messagingengine.com.example",
    "xmessagingengine.com",
    "ams-mx-02.xmessagingengine.com",
    "messagingengine.community",
    "mx.messagingengine.com.evil.test",
];

const FROM: &str = "News <news@example.test>";

fn fastmail() -> ProviderIdentifier {
    ProviderIdentifier::Domain(FASTMAIL_DOMAIN.to_string())
}

fn gmail() -> ProviderIdentifier {
    ProviderIdentifier::Name(GMAIL_NAME.to_string())
}

/// A provider's line signed `id`, with a DMARC `result` for `domain`.
fn line(id: &str, result: &str, domain: &str) -> String {
    format!(
        "Authentication-Results: {id};\r\n    dkim=pass header.d={domain} header.s=fm1;\r\n    dmarc={result} policy.published-domain-policy=reject header.from={domain};\r\n    spf=pass smtp.mailfrom=bounce@{domain}"
    )
}

fn mail_with(lines: &[&str]) -> Vec<u8> {
    received("cm24 by domain", FROM, lines, ago(1))
}

fn v(provider: &ProviderIdentifier, lines: &[&str]) -> Verdict {
    verdict_by(&mail_with(lines), Some(provider))
}

// ---------------------------------------------------------------------------------------------
// The verdict, by domain
// ---------------------------------------------------------------------------------------------

#[test]
fn cm24_each_fastmail_server_and_the_domain_itself_verify_with_a_dmarc_pass() {
    for id in FASTMAIL_SERVERS.iter().chain([FASTMAIL_DOMAIN].iter()) {
        let l = line(id, "pass", "example.test");
        assert_eq!(
            v(&fastmail(), &[&l]),
            Verdict::Verified,
            "a line signed {id:?} is Fastmail's, by its domain {FASTMAIL_DOMAIN:?}, and carries a DMARC pass for the From's domain"
        );
    }
}

#[test]
fn cm24_a_name_that_only_contains_the_domain_is_not_the_providers() {
    for id in NOT_FASTMAIL {
        let l = line(id, "pass", "example.test");
        assert_eq!(v(&fastmail(), &[&l]), Verdict::NotVerified, "{id:?} was taken for Fastmail's domain {FASTMAIL_DOMAIN:?}");
    }
}

#[test]
fn cm24_by_domain_only_a_dmarc_pass_for_the_froms_domain_verifies() {
    let server = FASTMAIL_SERVERS[2];
    for (what, l) in [
        ("a DMARC fail", line(server, "fail", "example.test")),
        ("DMARC none", line(server, "none", "example.test")),
        ("a DMARC pass for another domain than the From's", line(server, "pass", "other.test")),
    ] {
        assert_eq!(v(&fastmail(), &[&l]), Verdict::NotVerified, "{what} on a line signed {server:?} was taken for verified");
    }
    let spf_only = format!("Authentication-Results: {server}; spf=pass smtp.mailfrom=example.test");
    assert_eq!(v(&fastmail(), &[&spf_only]), Verdict::NotVerified, "SPF alone verified a sender on a Fastmail line");
    assert_eq!(v(&fastmail(), &[]), Verdict::NotVerified, "a mail with no provider line was verified");
}

// Brought to CM24 at v2.0.241 (2026-12-01): contiguous provider lines are read as one.
#[test]
fn cm24_by_domain_contiguous_provider_lines_read_as_one_and_a_line_below_another_field_is_not_read() {
    // Contiguous, signed by the same server: one group with two DMARC results, not verified in
    // either order. (Two different servers' names under the domain, contiguous, are left untested:
    // whether they are « the same identifier » is not settled here.)
    let server = FASTMAIL_SERVERS[0];
    let fail = line(server, "fail", "example.test");
    let pass = line(server, "pass", "example.test");
    assert_eq!(v(&fastmail(), &[&fail, &pass]), Verdict::NotVerified, "two contiguous Fastmail lines, a fail then a pass: two DMARC results were taken for one");
    assert_eq!(v(&fastmail(), &[&pass, &fail]), Verdict::NotVerified, "two contiguous Fastmail lines, a pass then a fail: two DMARC results were taken for one");
    // Another field between them: the lower line is not read, and the topmost decides.
    let between = "Received: from relay.example.test (relay.example.test [192.0.2.7])\r\n\tby ams-mx-02.messagingengine.com with ESMTPS id abc; Mon, 23 Nov 2026 10:00:00 +0000";
    let fail_top = line(FASTMAIL_SERVERS[0], "fail", "example.test");
    let pass_below = line(FASTMAIL_SERVERS[1], "pass", "example.test");
    assert_eq!(
        v(&fastmail(), &[&fail_top, between, &pass_below]),
        Verdict::NotVerified,
        "a line of Fastmail's domain below another field was read"
    );
    let pass_top = line(FASTMAIL_SERVERS[3], "pass", "example.test");
    let fail_below = line(FASTMAIL_DOMAIN, "fail", "example.test");
    assert_eq!(
        v(&fastmail(), &[&pass_top, between, &fail_below]),
        Verdict::Verified,
        "the topmost Fastmail line passes and the line below another field is not read: it decides"
    );
}

#[test]
fn cm24_by_domain_a_line_of_another_identifier_is_ignored() {
    // A sender's claim above the provider's line: ignored, whatever it says.
    let claim = line("xmessagingengine.com", "pass", "example.test");
    let provider_fail = line(FASTMAIL_SERVERS[2], "fail", "example.test");
    assert_eq!(v(&fastmail(), &[&claim, &provider_fail]), Verdict::NotVerified, "a line of another identifier was read");
    let provider_pass = line(FASTMAIL_SERVERS[2], "pass", "example.test");
    let claim_fail = line("messagingengine.com.example", "fail", "example.test");
    // Since CM24's second step (spec v2.0.296, decided by the project owner, 2026-12-11), the topmost
    // `Authentication-Results` field decides: a provider's line under another identifier's is never read.
    // Through v2.0.295 this pair verified.
    assert_eq!(
        v(&fastmail(), &[&claim_fail, &provider_pass]),
        Verdict::NotVerified,
        "a provider's line under a topmost line of another identifier was read (CM24's second step)"
    );
    assert_eq!(v(&fastmail(), &[&claim]), Verdict::NotVerified, "a line of another identifier, alone, verified a sender");
}

#[test]
fn cm24_gmail_is_still_known_by_the_whole_name_only() {
    let whole = line(GMAIL_NAME, "pass", "example.test");
    assert_eq!(v(&gmail(), &[&whole]), Verdict::Verified, "Gmail's own line, signed by its whole name, verifies");
    assert_eq!(verdict(&mail_with(&[&whole]), Some(GMAIL_NAME)), Verdict::Verified, "`verdict` with a name is the name matched whole, as before");
    for id in ["foo.mx.google.com", "google.com", "mx.google.com.example"] {
        let l = line(id, "pass", "example.test");
        assert_eq!(v(&gmail(), &[&l]), Verdict::NotVerified, "{id:?} was taken for Gmail's name {GMAIL_NAME:?}, which is matched whole");
        assert_eq!(verdict(&mail_with(&[&l]), Some(GMAIL_NAME)), Verdict::NotVerified, "`verdict` took {id:?} for {GMAIL_NAME:?}");
    }
}

#[test]
fn cm24_no_identifier_verifies_no_sender() {
    let l = line(FASTMAIL_SERVERS[0], "pass", "example.test");
    assert_eq!(verdict_by(&mail_with(&[&l]), None), Verdict::NotVerified, "a sender was verified for an account whose provider is not known");
}

// ---------------------------------------------------------------------------------------------
// The providers known in v0.0.14
// ---------------------------------------------------------------------------------------------

#[test]
fn cm24_the_providers_known_in_v0014() {
    for server in ["imap.gmail.com", "IMAP.Gmail.com", "imap.gmail.com."] {
        assert_eq!(known_provider(server), Some(gmail()), "{server:?} is Gmail's server, known by the name {GMAIL_NAME:?}");
    }
    for server in ["imap.fastmail.com", "Imap.FastMail.com", "imap.fastmail.com."] {
        assert_eq!(known_provider(server), Some(fastmail()), "{server:?} is Fastmail's server, known by the domain {FASTMAIL_DOMAIN:?}");
    }
    for server in ["imap.example.org", "imap.fastmail.com.example", "ximap.gmail.com", "mail.fastmail.com", "messagingengine.com", ""] {
        assert_eq!(known_provider(server), None, "{server:?}'s provider is not known in v0.0.14");
    }
}

// ---------------------------------------------------------------------------------------------
// Through the engine: a Fastmail account, its senders verified by the per-server lines
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_a_fastmail_account_verifies_its_senders_by_the_domain() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let mut delivered = Vec::new();
    for (i, id) in FASTMAIL_SERVERS.iter().enumerate() {
        let marker = format!("cm24 domain verified {i}");
        let from = format!("Sender {i} <s{i}@good{i}.test>");
        let l = line(id, "pass", &format!("good{i}.test"));
        one.deliver(USER_ONE, "INBOX", &received(&marker, &from, &[&l], ago(5 - i as i64)), ago(5 - i as i64));
        delivered.push((marker, format!("s{i}@good{i}.test")));
    }
    for (i, id) in NOT_FASTMAIL.iter().enumerate() {
        let marker = format!("cm24 domain claimed {i}");
        let from = format!("Claimer {i} <c{i}@claim{i}.test>");
        let l = line(id, "pass", &format!("claim{i}.test"));
        one.deliver(USER_ONE, "INBOX", &received(&marker, &from, &[&l], ago(2)), ago(2));
    }
    let device = Device::new("cm24-domain", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let Account { id, channel } = persona.account(one, USER_ONE);
    let mut account = Account { id, channel: channel.with_provider(fastmail()) };
    account.sync().await;

    for (marker, address) in &delivered {
        match the_stored(&persona.store, marker).sender {
            Sender::Contact(_) => {}
            other => panic!("{marker:?}, verified by a Fastmail server's line, is not a contact's: {other:?}"),
        }
        assert!(
            persona.store.contacts().iter().any(|c| &c.address == address),
            "{marker:?}: a verified sender makes its contact stub ({address})"
        );
    }
    for (i, _) in NOT_FASTMAIL.iter().enumerate() {
        let marker = format!("cm24 domain claimed {i}");
        assert!(
            matches!(the_stored(&persona.store, &marker).sender, Sender::NotVerified { .. }),
            "{marker:?}, signed by a name that only contains Fastmail's domain, was verified"
        );
        let address = format!("c{i}@claim{i}.test");
        assert!(!persona.store.contacts().iter().any(|c| c.address == address), "a sender not verified made a stub ({address})");
    }
}
