//! **CM24's mends in v0.0.15, first step: a line's items are read as the standard writes them** (spec
//! ch. 13, *Email, read-only — contract (C-COMMS)*, CM24, « Its mends in v0.0.15, first step », spec
//! v2.0.264).
//!
//! « **A line's items are read as the standard writes them** (RFC 8601 and the grammar it builds on): a
//! quoted string is one item, whatever it holds, a semicolon, a space or a parenthesis included; a
//! comment ends at its own closing parenthesis, comments within it counted. A quoted string or a comment
//! that is never closed leaves the line unread, and the message not verified, as a line past its bound
//! does; nothing after it is read instead. »
//!
//! « The identifier is matched whole, never as a part of a longer name. »
//!
//! **What this file holds** (CM24's « Its tests », the lines « an identifier that only contains the
//! provider's (`mx.provider.com.example`) is not the provider's » and « the first step's mends »):
//! - a quoted string holding a semicolon, a space or a parenthesis is one item: what is written inside
//!   it is neither a result nor a property, and the items after it are still read;
//! - a comment holding a quote, and comments within a comment, end where the standard ends them;
//! - a quoted string or a comment never closed leaves the sender not verified, a pass before it or
//!   after it notwithstanding;
//! - each case for an identifier a configuration names and for Gmail (read as one line), and for
//!   Fastmail (read as a run of lines): the case in one line, and in a line within the run, the DMARC
//!   result in another line of the run;
//! - an identifier that only contains the provider's is not the provider's, for a name a configuration
//!   gives (`mx.provider.com.example` for `mx.provider.com`), for Gmail's name and for Fastmail's domain.
//!
//! **Readings of these tests', not the contract's words** (the implementer may report one as wrong, not
//! edit it):
//! - **Where a quoted string stands** in these lines is where RFC 8601 lets a value be one: the value of
//!   a `reason=` after a method's result, and the value of a property. A quoted string holding an escaped
//!   quote (`\"`) is one item too (RFC 5322's `quoted-pair`).
//! - **« Nothing after it is read instead »** is read for a run of lines too: an unclosed quote or comment
//!   in one line of a run leaves the message not verified, whatever the run's other lines say, as a line
//!   past its bound does (CM24, « The bounds »).
//! - **A comment never closed in the identifier's own item** leaves the sender not verified, whatever
//!   follows.
//! - Every name, address and value here is made up.
//!
//! **The seams** (module `sovereign_comms::mail`, mail feature; none new): `verdict_by`,
//! `ProviderIdentifier`, `Verdict`.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this
//! file. A test that looks wrong is reported, not worked around.

use sovereign_comms::mail::{verdict_by, ProviderIdentifier, Verdict};

use crate::support::*;

/// The visible `From`'s domain in every mail here.
const GOOD: &str = "good.example";
/// Another domain, whose pass is no pass for `GOOD`.
const OTHER: &str = "other.example";

const GMAIL_NAME: &str = "mx.google.com";
const FASTMAIL_DOMAIN: &str = "messagingengine.com";
/// The Fastmail server that adds the provider's lines in these mails.
const FASTMAIL_SERVER: &str = "ams-mx-02.messagingengine.com";

#[derive(Clone, Copy, Debug)]
enum Provider {
    /// An identifier a configuration names: read as one line.
    Named,
    /// Gmail: read as one line.
    Gmail,
    /// Fastmail: read as a run of lines.
    Fastmail,
}

const PROVIDERS: [Provider; 3] = [Provider::Named, Provider::Gmail, Provider::Fastmail];

impl Provider {
    fn identifier(self) -> ProviderIdentifier {
        match self {
            Provider::Named => ProviderIdentifier::Name(PROVIDER_ONE.to_string()),
            Provider::Gmail => ProviderIdentifier::Name(GMAIL_NAME.to_string()),
            Provider::Fastmail => ProviderIdentifier::Domain(FASTMAIL_DOMAIN.to_string()),
        }
    }

    /// The name its receiving server signs its lines with.
    fn signs(self) -> &'static str {
        match self {
            Provider::Named => PROVIDER_ONE,
            Provider::Gmail => GMAIL_NAME,
            Provider::Fastmail => FASTMAIL_SERVER,
        }
    }

    fn runs(self) -> bool {
        matches!(self, Provider::Fastmail)
    }
}

/// One provider line: `Authentication-Results: {id};{tail}`.
fn line(id: &str, tail: &str) -> String {
    format!("Authentication-Results: {id};{tail}")
}

/// A received mail from `GOOD` with `lines` at the top, then the provider's reception and the sender's
/// own fields.
fn mail_with(lines: &[String], id: &str) -> Vec<u8> {
    let mut above: Vec<String> = lines.to_vec();
    above.push(format!(
        "Received: from out.good.example (out.good.example [192.0.2.10])\r\n\tby {id} with ESMTPS; Tue, 8 Dec 2026 10:00:00 +0000"
    ));
    above.push(format!("DKIM-Signature: v=1; a=rsa-sha256; d={GOOD}; s=s1; h=from:to:subject; bh=Ym9keQ; b=c2ln"));
    let above: Vec<&str> = above.iter().map(String::as_str).collect();
    received("cm24 mends items", &format!("News <news@{GOOD}>"), &above, ago(2))
}

fn want(verified: bool) -> Verdict {
    if verified {
        Verdict::Verified
    } else {
        Verdict::NotVerified
    }
}

/// The shapes a case is read in, for `p`: its tail in the provider's one line; and for a provider read
/// as a run, the same line within the run, between two lines of the provider's own that hold no DMARC
/// result.
fn shapes(p: Provider, tail: &str) -> Vec<(&'static str, Vec<String>)> {
    let id = p.signs();
    let mut out = vec![("in the provider's one line", vec![line(id, tail)])];
    if p.runs() {
        out.push((
            "in a line within the provider's run",
            vec![line(id, " x-csa=none; x-me-sender=none"), line(id, tail), line(id, " bimi=none (no BIMI records found)")],
        ));
    }
    out
}

/// Each case's verdict, for every provider and every shape.
fn check(cases: &[(&str, String, bool)]) {
    for p in PROVIDERS {
        for (what, tail, verified) in cases {
            for (shape, lines) in shapes(p, tail) {
                let got = verdict_by(&mail_with(&lines, p.signs()), Some(&p.identifier()));
                assert_eq!(got, want(*verified), "{p:?}, {shape}: {what}\n  the line's tail: {tail}");
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// A quoted string is one item (CM24, the first step's mends)
// ---------------------------------------------------------------------------------------------

#[test]
fn cm24_mends_a_quoted_string_holding_a_semicolon_is_one_item() {
    check(&[
        (
            "a DMARC pass written inside a quoted string, after a semicolon there, is not a result",
            format!(" spf=pass reason=\"relayed; dmarc=pass header.from={GOOD}\" smtp.mailfrom=bounce@{GOOD}"),
            false,
        ),
        (
            "a quoted string holding a semicolon does not stop the reading: the DMARC pass after it verifies",
            format!(" spf=pass reason=\"relayed; checked\" smtp.mailfrom=bounce@{GOOD}; dmarc=pass header.from={GOOD}"),
            true,
        ),
        (
            "a fail after a quoted string that holds a semicolon and a pass is the one result",
            format!(" dkim=pass reason=\"ok; dmarc=pass header.from={GOOD}\" header.d={GOOD}; dmarc=fail header.from={GOOD}"),
            false,
        ),
    ]);
}

#[test]
fn cm24_mends_a_quoted_string_holding_a_space_is_one_item() {
    check(&[
        (
            "a property written inside a quoted string, after a space there, is not the result's property: the pass is for the other domain",
            format!(" dmarc=pass reason=\"seen header.from={GOOD}\" header.from={OTHER}"),
            false,
        ),
        (
            "a quoted string holding spaces, the pass's own property after it, verifies",
            format!(" dmarc=pass reason=\"policy applied as published\" header.from={GOOD}"),
            true,
        ),
        (
            "a quoted string holding an escaped quote and a space is one item: white space around the next result's equals sign is still read",
            format!(" x-note=none reason=\"a \\\"b\"; dmarc = pass header.from={GOOD}"),
            true,
        ),
    ]);
}

#[test]
fn cm24_mends_a_quoted_string_holding_a_parenthesis_is_one_item() {
    check(&[
        (
            "an opening parenthesis inside a quoted string opens no comment: the property after it is read",
            format!(" dmarc=pass reason=\"(see the policy\" header.from={GOOD}"),
            true,
        ),
        (
            "an opening parenthesis inside a quoted string opens no comment: the other domain's property after it is read",
            format!(" dmarc=pass reason=\"(see the policy\" header.from={OTHER}"),
            false,
        ),
        (
            "a closing parenthesis inside a quoted string closes nothing",
            format!(" dmarc=pass reason=\"policy)\" header.from={GOOD}"),
            true,
        ),
        (
            "a quoted string holding a parenthesis and a semicolon hides the pass written inside it",
            format!(" spf=pass reason=\"(relayed; dmarc=pass header.from={GOOD})\" smtp.mailfrom=bounce@{GOOD}"),
            false,
        ),
    ]);
}

// ---------------------------------------------------------------------------------------------
// A comment ends at its own closing parenthesis, comments within it counted
// ---------------------------------------------------------------------------------------------

#[test]
fn cm24_mends_a_comment_holding_a_quote_ends_at_its_closing_parenthesis() {
    check(&[
        (
            "a quote inside a comment opens no quoted string: the property after the comment is read",
            format!(" dmarc=pass (policy \"strict) header.from={GOOD}"),
            true,
        ),
        (
            "a quote inside a comment opens no quoted string: the other domain's property after the comment is read",
            format!(" dmarc=pass (policy \"strict) header.from={OTHER}"),
            false,
        ),
        (
            "a comment holding a quote and a semicolon hides the pass written inside it; the fail after it is the one result",
            format!(" x-a=none (a \"quoted; dmarc=pass header.from={GOOD}); dmarc=fail header.from={GOOD}"),
            false,
        ),
    ]);
}

#[test]
fn cm24_mends_comments_within_a_comment_end_where_the_outer_one_ends() {
    check(&[
        (
            "a property inside a comment that holds a comment is still inside the comment: the pass is for the domain after it",
            format!(" dmarc=pass (outer (inner) header.from={GOOD}) header.from={OTHER}"),
            false,
        ),
        (
            "a property inside a comment that holds a comment is still inside the comment: the pass for the From's domain after it verifies",
            format!(" dmarc=pass (outer (inner) header.from={OTHER}) header.from={GOOD}"),
            true,
        ),
        (
            "a pass inside a comment that holds a comment is no result; the fail after the outer comment is the one result",
            format!(" x-a=none (outer (inner; dmarc=pass header.from={GOOD}) still a comment); dmarc=fail header.from={GOOD}"),
            false,
        ),
        (
            "an escaped closing parenthesis inside a comment does not end it",
            format!(" dmarc=pass (outer \\) header.from={OTHER}) header.from={GOOD}"),
            true,
        ),
    ]);
}

// ---------------------------------------------------------------------------------------------
// A quoted string or a comment never closed: not verified, nothing after it read instead
// ---------------------------------------------------------------------------------------------

#[test]
fn cm24_mends_a_quoted_string_never_closed_leaves_the_sender_not_verified() {
    check(&[
        (
            "a quoted string never closed after the pass",
            format!(" dmarc=pass header.from={GOOD}; x-a=none reason=\"never closed"),
            false,
        ),
        (
            "a quoted string never closed before the pass: nothing after it is read instead",
            format!(" x-a=none reason=\"never closed; dmarc=pass header.from={GOOD}"),
            false,
        ),
        (
            "a quoted string never closed in the pass's own property",
            format!(" dmarc=pass header.from=\"{GOOD}"),
            false,
        ),
    ]);
}

#[test]
fn cm24_mends_a_comment_never_closed_leaves_the_sender_not_verified() {
    check(&[
        ("a comment never closed after the pass", format!(" dmarc=pass header.from={GOOD}; x-a=none (never closed"), false),
        (
            "a comment never closed before the pass: nothing after it is read instead",
            format!(" x-a=none (never closed; dmarc=pass header.from={GOOD}"),
            false,
        ),
        (
            "a comment whose inner comment closes but the outer never does",
            format!(" dmarc=pass header.from={GOOD} (outer (inner) never closed"),
            false,
        ),
    ]);
}

#[test]
fn cm24_mends_an_item_never_closed_in_one_line_of_a_run_leaves_the_sender_not_verified() {
    // For a provider read as a run, the unclosed item stands in the run's first line and the pass in a
    // later line of the same run: nothing is read instead (CM24, the first step's mends).
    let p = Provider::Fastmail;
    let id = p.signs();
    let pass = line(id, &format!(" dkim=pass header.d={GOOD}; dmarc=pass header.from={GOOD}; spf=pass smtp.mailfrom=bounce@{GOOD}"));
    let control = verdict_by(&mail_with(&[line(id, " x-csa=none"), pass.clone()], id), Some(&p.identifier()));
    assert_eq!(control, Verdict::Verified, "setup: the run with its pass in its last line verifies");
    for (what, first) in [
        ("a quoted string never closed in the run's first line", " x-csa=none reason=\"never closed"),
        ("a comment never closed in the run's first line", " x-csa=none (never closed"),
        ("a comment never closed in the identifier's own item, in the run's first line", " (relay; x-csa=none"),
    ] {
        let first = if what.contains("identifier's own item") { format!("Authentication-Results: {id}{first}") } else { line(id, first) };
        let got = verdict_by(&mail_with(&[first, pass.clone()], id), Some(&p.identifier()));
        assert_eq!(got, Verdict::NotVerified, "Fastmail: {what}, the pass in the run's last line, verified the sender");
    }
    // And for every provider, a comment never closed in the identifier's own item of its one line.
    for p in PROVIDERS {
        let id = p.signs();
        let one = format!("Authentication-Results: {id} (relay; dmarc=pass header.from={GOOD}");
        let got = verdict_by(&mail_with(&[one], id), Some(&p.identifier()));
        assert_eq!(got, Verdict::NotVerified, "{p:?}: a comment never closed in the identifier's own item verified the sender");
    }
}

// ---------------------------------------------------------------------------------------------
// An identifier that only contains the provider's is not the provider's
// ---------------------------------------------------------------------------------------------

#[test]
fn cm24_mends_an_identifier_that_only_contains_the_providers_is_not_the_providers() {
    let pass = format!(" dkim=pass header.d={GOOD}; dmarc=pass header.from={GOOD}");
    let configured = ProviderIdentifier::Name("mx.provider.com".to_string());
    let cases: Vec<(&str, ProviderIdentifier, &str, Vec<&str>)> = vec![
        (
            "a name a configuration gives",
            configured,
            "mx.provider.com",
            vec!["mx.provider.com.example", "mx.provider.com.example.", "xmx.provider.com", "a.mx.provider.com", "mx.provider.comx"],
        ),
        (
            "Gmail's name",
            ProviderIdentifier::Name(GMAIL_NAME.to_string()),
            GMAIL_NAME,
            vec!["mx.google.com.example", "xmx.google.com", "relay.mx.google.com", "mx.google.community"],
        ),
        (
            "Fastmail's domain",
            ProviderIdentifier::Domain(FASTMAIL_DOMAIN.to_string()),
            FASTMAIL_SERVER,
            vec![
                "messagingengine.com.example",
                "ams-mx-02.messagingengine.com.example",
                "xmessagingengine.com",
                "ams-mx-02.xmessagingengine.com",
                "messagingengine.community",
            ],
        ),
    ];
    for (who, provider, own, others) in cases {
        let got = verdict_by(&mail_with(&[line(own, &pass)], own), Some(&provider));
        assert_eq!(got, Verdict::Verified, "setup, {who}: the provider's own line with a pass verifies");
        for other in others {
            let got = verdict_by(&mail_with(&[line(other, &pass)], other), Some(&provider));
            assert_eq!(got, Verdict::NotVerified, "{who}: a line signed {other:?}, which only contains the provider's identifier, was taken for the provider's");
        }
    }
}
