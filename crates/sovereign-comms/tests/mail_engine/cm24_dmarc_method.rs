//! **CM24 at v2.0.252 — a DMARC result is a result of the method `dmarc`.**
//!
//! « A DMARC result is a result of the method `dmarc` (with its optional version); a result of
//! another method, such as an earlier hop's verdict a provider relays (`x-arc-dmarc`), is not one: it
//! verifies nobody and is not counted. Decision made by Claude Fable 5.2 (2026-12-03), based on
//! principles set by the project owner (2026-11-14). »
//!
//! Its tests, as the contract lists them: « a relayed `x-arc-dmarc=pass` among the provider's
//! lines, beside its own `dmarc=none` or with no `dmarc` result, leaves the sender not verified;
//! beside its own `dmarc=pass`, the sender is verified, one result and not two; for a provider read
//! as a run and for one read as one line. »
//!
//! Every case runs for an identifier a configuration names and Gmail (one line) and for Fastmail (a
//! run of four lines, the relayed verdict in its third line and its own result in the fourth, the
//! shape read in a real Fastmail message, 2026-12-03). All values are invented.

use sovereign_comms::mail::{verdict_by, ProviderIdentifier, Verdict};

use crate::support::*;

const DOMAIN: &str = "example.test";

const GMAIL_NAME: &str = "mx.google.com";
const FASTMAIL_DOMAIN: &str = "messagingengine.com";
/// The Fastmail server that adds the provider's lines in these mails.
const FASTMAIL_SERVER: &str = "ams-mx-02.messagingengine.com";

/// An earlier hop's verdict, as Fastmail relays it.
fn relayed(result: &str) -> String {
    format!("x-arc-dmarc={result} action=none header.from={DOMAIN} (Trusted from aar.1.google.com)")
}

/// The provider's own DMARC result.
fn own(result: &str) -> String {
    format!("dmarc={result} (p=REJECT sp=REJECT dis=NONE) header.from={DOMAIN}")
}

#[derive(Clone, Copy, Debug)]
enum Provider {
    /// An identifier a configuration names: one line.
    Named,
    /// Gmail: one line.
    Gmail,
    /// Fastmail: four lines read as one.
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

    /// The provider's lines: `relayed_results` where the provider relays an earlier hop's verdicts
    /// (Fastmail's third line; in the one line otherwise), then `own_results`.
    fn lines(self, relayed_results: &[String], own_results: &[String]) -> Vec<String> {
        let join = |rs: &[String]| -> String { rs.iter().map(|r| format!(";\r\n       {r}")).collect() };
        match self {
            Provider::Named => vec![format!(
                "Authentication-Results: {PROVIDER_ONE};\r\n       dkim=pass header.d={DOMAIN} header.s=s1{}{}",
                join(relayed_results),
                join(own_results)
            )],
            Provider::Gmail => vec![format!(
                "Authentication-Results: {GMAIL_NAME};\r\n       dkim=pass header.i=@{DOMAIN} header.s=s1 header.b=AbCdEfGh;\r\n       \
                 spf=pass (google.com: domain of bounce@{DOMAIN} designates 192.0.2.10 as permitted sender) smtp.mailfrom=bounce@{DOMAIN}{}{}",
                join(relayed_results),
                join(own_results)
            )],
            Provider::Fastmail => {
                let f_line = |body: &str| format!("Authentication-Results: {FASTMAIL_SERVER};\r\n    {body}");
                vec![
                    f_line("x-csa=none;\r\n    x-me-sender=none;\r\n    x-ptr=pass smtp.helo=out.sender.example policy.ptr=out.sender.example"),
                    f_line("bimi=none (no BIMI records found)"),
                    f_line(&format!("arc=pass (as.1.google.com=pass, ams.1.google.com=pass){}", join(relayed_results))),
                    f_line(&format!(
                        "dkim=pass (2048-bit rsa key sha256) header.d={DOMAIN} header.i=@{DOMAIN} header.b=AbCdEfGh header.s=s1{};\r\n    \
                         spf=pass smtp.mailfrom=bounce@{DOMAIN} smtp.helo=out.sender.example",
                        join(own_results)
                    )),
                ]
            }
        }
    }

    fn verdict_on(self, relayed_results: &[String], own_results: &[String]) -> Verdict {
        let lines = self.lines(relayed_results, own_results);
        let above: Vec<&str> = lines.iter().map(String::as_str).collect();
        let raw = received("cm24 dmarc method", &format!("News <news@{DOMAIN}>"), &above, ago(1));
        verdict_by(&raw, Some(&self.identifier()))
    }
}

#[test]
fn cm24_the_setup_verifies_with_the_providers_own_pass_and_nothing_relayed() {
    for p in PROVIDERS {
        assert_eq!(p.verdict_on(&[], &[own("pass")]), Verdict::Verified, "{p:?}: setup: the provider's own pass verifies");
        assert_eq!(p.verdict_on(&[], &[own("none")]), Verdict::NotVerified, "{p:?}: setup: the provider's own none does not");
    }
}

#[test]
fn cm24_a_relayed_pass_beside_the_providers_own_none_leaves_the_sender_not_verified() {
    for p in PROVIDERS {
        assert_eq!(
            p.verdict_on(&[relayed("pass")], &[own("none")]),
            Verdict::NotVerified,
            "{p:?}: an earlier hop's relayed pass verified a sender the provider found none for"
        );
        for result in ["fail", "temperror", "permerror"] {
            assert_eq!(
                p.verdict_on(&[relayed("pass")], &[own(result)]),
                Verdict::NotVerified,
                "{p:?}: an earlier hop's relayed pass verified a sender beside the provider's own {result}"
            );
        }
    }
}

#[test]
fn cm24_a_relayed_pass_with_no_dmarc_result_of_the_providers_own_leaves_the_sender_not_verified() {
    for p in PROVIDERS {
        assert_eq!(
            p.verdict_on(&[relayed("pass")], &[]),
            Verdict::NotVerified,
            "{p:?}: an earlier hop's relayed pass, the provider giving no DMARC result, verified the sender"
        );
    }
}

#[test]
fn cm24_a_relayed_verdict_beside_the_providers_own_pass_is_not_a_second_result() {
    for p in PROVIDERS {
        for r in ["pass", "fail", "none"] {
            assert_eq!(
                p.verdict_on(&[relayed(r)], &[own("pass")]),
                Verdict::Verified,
                "{p:?}: a relayed x-arc-dmarc={r} was counted as a second DMARC result beside the provider's own pass"
            );
        }
    }
}

#[test]
fn cm24_the_method_dmarc_with_its_optional_version_is_a_dmarc_result() {
    for p in PROVIDERS {
        let versioned = format!("dmarc/1=pass header.from={DOMAIN}");
        assert_eq!(p.verdict_on(&[], &[versioned.clone()]), Verdict::Verified, "{p:?}: dmarc/1=pass is not read as a DMARC result");
        assert_eq!(
            p.verdict_on(&[relayed("pass")], &[versioned]),
            Verdict::Verified,
            "{p:?}: dmarc/1=pass beside a relayed verdict is not one result"
        );
        // Two results of the method itself, one with its version, are still two.
        assert_eq!(
            p.verdict_on(&[], &[own("pass"), format!("dmarc/1=pass header.from={DOMAIN}")]),
            Verdict::NotVerified,
            "{p:?}: dmarc and dmarc/1 were not counted as two DMARC results"
        );
    }
}

#[test]
fn cm24_no_other_method_whose_name_holds_dmarc_is_a_dmarc_result() {
    let others = ["x-arc-dmarc", "X-ARC-DMARC", "arc-dmarc", "dmarc-arc", "xdmarc", "x-dmarc", "dmarcx", "x-dmarc/1"];
    for p in PROVIDERS {
        for m in others {
            let line = format!("{m}=pass header.from={DOMAIN}");
            assert_eq!(p.verdict_on(&[line.clone()], &[]), Verdict::NotVerified, "{p:?}: a {m}=pass verified the sender");
            assert_eq!(
                p.verdict_on(&[line], &[own("pass")]),
                Verdict::Verified,
                "{p:?}: a {m}=pass was counted as a second DMARC result"
            );
        }
    }
}
