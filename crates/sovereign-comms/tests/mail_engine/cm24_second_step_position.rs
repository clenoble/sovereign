//! **CM24's second step in v0.0.15: the provider's line is the topmost `Authentication-Results` field of
//! the whole header** (spec ch. 13, *Email, read-only — contract (C-COMMS)*, CM24, spec v2.0.296; decided by
//! the project owner, 2026-12-11).
//!
//! « **The provider's line is the topmost `Authentication-Results` field of the whole header, whatever its
//! identifier.** If it bears the provider's identifier, it is read, as below. If it bears another
//! identifier, the message is not verified, even when a line lower in the header bears the provider's: a
//! line bearing the provider's identifier anywhere lower is a sender's claim, and it is never read. »
//!
//! Its tests (CM24's « Its tests », « the second step's position »): « a line bearing the provider's
//! identifier under a topmost `Authentication-Results` field of another identifier, with a DMARC pass, leaves
//! the sender not verified, for a provider read as one line, for one read as a run, and for an identifier a
//! configuration names; the same line topmost verifies; a message judged under the first step's rule is
//! judged again ». The last is held in `cm24_mends_judged_again.rs`, beside the first step's judging again.
//!
//! **What this file holds**, each for Gmail (a provider read as one line, known by its exact name
//! `mx.google.com`), Fastmail (a provider read as a run, known by its domain `messagingengine.com`) and an
//! identifier a configuration names (`mx.one.test`, the engine tests' provider, known by that exact name):
//! - the provider's line or run, with a DMARC pass, under a topmost `Authentication-Results` line of another
//!   identifier: not verified;
//! - the same, with fields between the foreign line and the provider's (a `Received`, the provider's own
//!   `Received-SPF`): not verified;
//! - the control: the same provider's line or run, the foreign line taken away, the fields the provider
//!   writes above its line kept (as her survey of 2026-12-11 shows them: `Received-SPF` above Gmail's line,
//!   `ARC-Authentication-Results` above Fastmail's): verified;
//! - a foreign line under the provider's topmost line is not what decides: the provider's line, topmost,
//!   still verifies (the first step's run ends at it, as before).
//!
//! **Readings of these tests', not the contract's words** (the implementer may report one as wrong, not edit
//! it):
//! - **« Another identifier »** is a name that is not the provider's as its configuration names it: for
//!   Gmail, `mx.example.test`; for Fastmail, a name outside its domain; for the configured provider, another
//!   name. A topmost line whose identifier is the provider's in another spelling (case, a final dot) is not
//!   tested here: the first step's tests hold how an identifier is matched.
//! - **The lines' shape** follows the engine tests' other CM24 files; every name, address and value is
//!   invented.
//!
//! **The seams** (module `sovereign_comms::mail`, mail feature; none new): `verdict_by`,
//! `ProviderIdentifier`, `Verdict`.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this
//! file. A test that looks wrong is reported, not worked around.

use sovereign_comms::mail::{verdict_by, ProviderIdentifier, Verdict};

use crate::support::*;

const GMAIL_NAME: &str = "mx.google.com";
const FASTMAIL_DOMAIN: &str = "messagingengine.com";
/// A Fastmail receiving server, as it signs its lines.
const FASTMAIL_SERVER: &str = "ams-mx-02.messagingengine.com";

const FROM: &str = "News <news@example.test>";
const DOMAIN: &str = "example.test";

/// A provider, the identifier its configuration names, and how its line is written.
#[derive(Clone, Copy, Debug)]
enum Provider {
    /// Gmail: one line, its identifier `mx.google.com`.
    Gmail,
    /// Fastmail: a run of lines, signed by a receiving server under its domain.
    Fastmail,
    /// The engine tests' configured provider: one line, its identifier `mx.one.test`.
    Configured,
}

const PROVIDERS: [Provider; 3] = [Provider::Gmail, Provider::Fastmail, Provider::Configured];

impl Provider {
    fn identifier(self) -> ProviderIdentifier {
        match self {
            Provider::Gmail => ProviderIdentifier::Name(GMAIL_NAME.to_string()),
            Provider::Fastmail => ProviderIdentifier::Domain(FASTMAIL_DOMAIN.to_string()),
            Provider::Configured => ProviderIdentifier::Name(PROVIDER_ONE.to_string()),
        }
    }

    /// The provider's own line(s), the DMARC pass for `DOMAIN` in the last.
    fn lines(self) -> Vec<String> {
        match self {
            Provider::Gmail => vec![one_line(GMAIL_NAME)],
            Provider::Configured => vec![one_line(PROVIDER_ONE)],
            Provider::Fastmail => vec![
                format!("Authentication-Results: {FASTMAIL_SERVER};\r\n    dkim=pass header.d={DOMAIN} header.s=fm1"),
                format!("Authentication-Results: {FASTMAIL_SERVER};\r\n    spf=pass smtp.mailfrom=bounce@{DOMAIN}"),
                format!("Authentication-Results: {FASTMAIL_SERVER};\r\n    dmarc=pass policy.published-domain-policy=reject header.from={DOMAIN}"),
            ],
        }
    }

    /// The field the provider writes right above its line, as her survey shows it.
    fn above(self) -> String {
        match self {
            Provider::Gmail | Provider::Configured => {
                format!("Received-SPF: pass (google.com: domain of bounce@{DOMAIN} designates 192.0.2.1 as permitted sender) client-ip=192.0.2.1;")
            }
            Provider::Fastmail => format!("ARC-Authentication-Results: i=1; {FASTMAIL_SERVER};\r\n    dmarc=pass header.from={DOMAIN}"),
        }
    }

    /// An identifier that is not this provider's.
    fn foreign(self) -> &'static str {
        match self {
            Provider::Gmail | Provider::Configured => "mx.example.test",
            Provider::Fastmail => "mx.fastmail-lookalike.test",
        }
    }
}

/// One line, all the results in it, the DMARC pass for `DOMAIN`.
fn one_line(id: &str) -> String {
    format!(
        "Authentication-Results: {id};\r\n    dkim=pass header.d={DOMAIN} header.s=s1;\r\n    spf=pass smtp.mailfrom=bounce@{DOMAIN};\r\n    dmarc=pass (p=REJECT) header.from={DOMAIN}"
    )
}

/// A foreign line, with a DMARC result that is no pass, so that it verifies nothing by itself.
fn foreign_line(id: &str) -> String {
    format!("Authentication-Results: {id};\r\n    dmarc=none header.from={DOMAIN}")
}

fn received_field() -> String {
    "Received: from relay.example.test (relay.example.test [192.0.2.7]) by mx.example.test; Thu, 10 Dec 2026 09:00:00 +0000".to_string()
}

fn verdict_of(p: Provider, fields: &[String]) -> Verdict {
    let refs: Vec<&str> = fields.iter().map(String::as_str).collect();
    verdict_by(&received("cm24 second step", FROM, &refs, ago(1)), Some(&p.identifier()))
}

fn show(fields: &[String]) -> String {
    fields.join("\n")
}

// ---------------------------------------------------------------------------------------------
// The control: the provider's line topmost verifies
// ---------------------------------------------------------------------------------------------

#[test]
fn cm24_second_step_the_providers_line_topmost_under_its_own_fields_verifies() {
    for p in PROVIDERS {
        let mut fields = vec![p.above()];
        fields.extend(p.lines());
        assert_eq!(
            verdict_of(p, &fields),
            Verdict::Verified,
            "CM24 (second step), {p:?}: the provider's line is the topmost `Authentication-Results`, under the field it writes \
             above it, with a DMARC pass, and the sender is not verified:\n{}",
            show(&fields)
        );
    }
}

#[test]
fn cm24_second_step_a_foreign_line_under_the_providers_topmost_line_does_not_decide() {
    for p in PROVIDERS {
        let mut fields = vec![p.above()];
        fields.extend(p.lines());
        fields.push(foreign_line(p.foreign()));
        assert_eq!(
            verdict_of(p, &fields),
            Verdict::Verified,
            "CM24 (second step), {p:?}: the provider's line is topmost, a foreign line lower down; the sender is not verified:\n{}",
            show(&fields)
        );
    }
}

// ---------------------------------------------------------------------------------------------
// A provider's line under a foreign topmost line is never read
// ---------------------------------------------------------------------------------------------

#[test]
fn cm24_second_step_a_providers_line_under_a_foreign_topmost_line_does_not_verify() {
    for p in PROVIDERS {
        let mut fields = vec![foreign_line(p.foreign()), p.above()];
        fields.extend(p.lines());
        assert_eq!(
            verdict_of(p, &fields),
            Verdict::NotVerified,
            "CM24 (second step), {p:?}: « If it bears another identifier, the message is not verified, even when a line lower \
             in the header bears the provider's »; the provider's line, with a DMARC pass, under a topmost line of another \
             identifier, verified the sender:\n{}",
            show(&fields)
        );
    }
}

#[test]
fn cm24_second_step_a_providers_line_directly_under_a_foreign_topmost_line_does_not_verify() {
    for p in PROVIDERS {
        let mut fields = vec![foreign_line(p.foreign())];
        fields.extend(p.lines());
        assert_eq!(
            verdict_of(p, &fields),
            Verdict::NotVerified,
            "CM24 (second step), {p:?}: the provider's line, with a DMARC pass, right under a topmost line of another \
             identifier, verified the sender:\n{}",
            show(&fields)
        );
    }
}

#[test]
fn cm24_second_step_a_providers_line_far_under_a_foreign_topmost_line_does_not_verify() {
    for p in PROVIDERS {
        let mut fields = vec![foreign_line(p.foreign()), received_field(), received_field(), p.above()];
        fields.extend(p.lines());
        assert_eq!(
            verdict_of(p, &fields),
            Verdict::NotVerified,
            "CM24 (second step), {p:?}: the provider's line, with a DMARC pass, under a topmost line of another identifier \
             and two `Received` fields, verified the sender:\n{}",
            show(&fields)
        );
    }
}
