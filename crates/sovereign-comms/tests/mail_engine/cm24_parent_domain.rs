//! **CM24 at v2.0.251 — « verified » also accepts the provider's pass for a parent domain of the
//! visible `From`'s.**
//!
//! « Verified, in v0.0.14, means the provider's DMARC pass for the visible `From` address's domain
//! or for a parent domain of it, and nothing else: exactly one DMARC result among the provider's
//! lines read above, and a pass […]. Decided by the project owner (2026-12-03).
//! - A parent is matched at a label's boundary: the `From`'s domain is the domain the result
//!   declares, or ends with a dot and that domain. `example.com` is a parent of `mail.example.com`;
//!   `ample.com` is not a parent of `example.com`; neither a sibling (`other.example.com` for
//!   `mail.example.com`) nor a child (`a.mail.example.com` for `mail.example.com`) is.
//! - A declared domain of one label is never accepted (`com`, `fr`): it holds at least one dot, once
//!   a dot at its end is dropped.
//! - The same rule for every provider, those Sovereign knows and an identifier a configuration
//!   names. […]
//!
//! A dot at the end of the declared domain is ignored. The two domains are compared with the case of
//! ASCII letters ignored, and only theirs: no other character is turned into a letter (the Kelvin
//! sign is not a `k`). »
//!
//! Its tests, as the contract lists them: « a pass declared for a parent of the `From`'s domain
//! verifies, and a pass for the equal domain still does; a pass for a sibling, for a child, for a
//! name that ends the `From`'s domain within a label (`ample.com` for `example.com`), or for a domain
//! of one label does not; two DMARC results, one of them for a parent, leave the sender not
//! verified; the case of ASCII letters and a dot at the declared domain's end do not change a
//! parent's verdict; the same for a provider read as one line and for one read as a run. »
//!
//! Every case runs for three providers: an identifier a configuration names (read as one line),
//! Gmail (one line) and Fastmail (a run of lines, the DMARC result in the last). All values are
//! invented.

use sovereign_comms::mail::{sender_address, verdict_by, ProviderIdentifier, Verdict};

use crate::support::*;

/// The `From`'s domain in most cases below: a subdomain of `example.test`.
const SUB: &str = "mail.example.test";

const GMAIL_NAME: &str = "mx.google.com";
const FASTMAIL_DOMAIN: &str = "messagingengine.com";
/// The Fastmail server that adds the provider's lines in these mails.
const FASTMAIL_SERVER: &str = "ams-mx-02.messagingengine.com";

/// How a provider writes its results.
#[derive(Clone, Copy, Debug)]
enum Provider {
    /// An identifier a configuration names: one line.
    Named,
    /// Gmail: one line, its DKIM and SPF results before the DMARC result.
    Gmail,
    /// Fastmail: four lines read as one, the DMARC results in the last.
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

    /// The provider's lines, carrying the DMARC results `results` (each already written, such as
    /// `dmarc=pass header.from=example.test`), for a mail whose envelope is on `envelope`.
    fn lines(self, results: &[String], envelope: &str) -> Vec<String> {
        let dmarc: String = results.iter().map(|r| format!(";\r\n       {r}")).collect();
        match self {
            Provider::Named => vec![format!(
                "Authentication-Results: {PROVIDER_ONE};\r\n       dkim=pass header.d={envelope} header.s=s1{dmarc}"
            )],
            Provider::Gmail => vec![format!(
                "Authentication-Results: {GMAIL_NAME};\r\n       dkim=pass header.i=@{envelope} header.s=s1 header.b=AbCdEfGh;\r\n       \
                 spf=pass (google.com: domain of bounce@{envelope} designates 192.0.2.10 as permitted sender) smtp.mailfrom=bounce@{envelope}{dmarc}"
            )],
            Provider::Fastmail => {
                let f_line = |body: &str| format!("Authentication-Results: {FASTMAIL_SERVER};\r\n    {body}");
                vec![
                    f_line("x-csa=none;\r\n    x-me-sender=none;\r\n    x-ptr=pass smtp.helo=out.sender.example policy.ptr=out.sender.example"),
                    f_line("bimi=none (no BIMI records found)"),
                    f_line("arc=none (no signatures found)"),
                    f_line(&format!(
                        "dkim=pass (2048-bit rsa key sha256) header.d={envelope} header.i=@{envelope} header.b=AbCdEfGh header.s=s1{dmarc};\r\n    \
                         spf=pass smtp.mailfrom=bounce@{envelope} smtp.helo=out.sender.example"
                    )),
                ]
            }
        }
    }

    /// The verdict on a mail `From` `news@{from_domain}` whose provider's lines carry `results`.
    fn verdict_on(self, from_domain: &str, results: &[String]) -> Verdict {
        let lines = self.lines(results, from_domain);
        let above: Vec<&str> = lines.iter().map(String::as_str).collect();
        let raw = received("cm24 parent", &format!("News <news@{from_domain}>"), &above, ago(1));
        verdict_by(&raw, Some(&self.identifier()))
    }
}

/// A DMARC pass, as providers write it, for `domain`.
fn pass_for(domain: &str) -> String {
    format!("dmarc=pass (p=REJECT sp=REJECT dis=NONE) header.from={domain}")
}

// ---------------------------------------------------------------------------------------------
// A parent verifies; the equal domain still does
// ---------------------------------------------------------------------------------------------

#[test]
fn cm24_a_pass_declared_for_a_parent_of_the_from_domain_verifies() {
    for p in PROVIDERS {
        assert_eq!(
            p.verdict_on(SUB, &[pass_for("example.test")]),
            Verdict::Verified,
            "{p:?}: a pass for example.test did not verify a From on {SUB}"
        );
        assert_eq!(
            p.verdict_on("a.b.mail.example.test", &[pass_for("example.test")]),
            Verdict::Verified,
            "{p:?}: a pass for example.test did not verify a From several labels below it"
        );
        assert_eq!(
            p.verdict_on("a.b.mail.example.test", &[pass_for(SUB)]),
            Verdict::Verified,
            "{p:?}: a pass for {SUB} did not verify a From on a subdomain of it"
        );
    }
}

#[test]
fn cm24_a_pass_for_the_equal_domain_still_verifies() {
    for p in PROVIDERS {
        assert_eq!(p.verdict_on(SUB, &[pass_for(SUB)]), Verdict::Verified, "{p:?}: a pass for the From's own domain no longer verifies");
        assert_eq!(
            p.verdict_on("example.test", &[pass_for("example.test")]),
            Verdict::Verified,
            "{p:?}: a pass for the From's own domain (two labels) no longer verifies"
        );
    }
}

#[test]
fn cm24_only_a_pass_for_a_parent_verifies_never_another_result() {
    for p in PROVIDERS {
        for result in ["fail", "none", "temperror", "permerror"] {
            let line = format!("dmarc={result} (p=REJECT sp=REJECT dis=NONE) header.from=example.test");
            assert_eq!(p.verdict_on(SUB, &[line]), Verdict::NotVerified, "{p:?}: DMARC {result} for the parent was taken for verified");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// What is not a parent
// ---------------------------------------------------------------------------------------------

#[test]
fn cm24_a_pass_for_a_sibling_does_not_verify() {
    for p in PROVIDERS {
        for sibling in ["other.example.test", "a.other.example.test"] {
            assert_eq!(
                p.verdict_on(SUB, &[pass_for(sibling)]),
                Verdict::NotVerified,
                "{p:?}: a pass for {sibling} verified a From on {SUB}"
            );
        }
    }
}

#[test]
fn cm24_a_pass_for_a_child_does_not_verify() {
    for p in PROVIDERS {
        assert_eq!(
            p.verdict_on(SUB, &[pass_for("a.mail.example.test")]),
            Verdict::NotVerified,
            "{p:?}: a pass for a child of the From's domain verified it"
        );
        assert_eq!(
            p.verdict_on("example.test", &[pass_for(SUB)]),
            Verdict::NotVerified,
            "{p:?}: a pass for a subdomain verified a From on its parent"
        );
    }
}

#[test]
fn cm24_a_name_that_ends_the_from_domain_within_a_label_does_not_verify() {
    for p in PROVIDERS {
        for (from, declared) in [
            ("example.test", "ample.test"),
            (SUB, "ample.test"),
            (SUB, "l.example.test"),
            (SUB, "ail.example.test"),
            ("myexample.test", "example.test"),
            ("mail.myexample.test", "example.test"),
        ] {
            assert_eq!(
                p.verdict_on(from, &[pass_for(declared)]),
                Verdict::NotVerified,
                "{p:?}: a pass for {declared} verified a From on {from}, matched within a label"
            );
        }
    }
}

#[test]
fn cm24_a_declared_domain_of_one_label_never_verifies() {
    for p in PROVIDERS {
        for (from, declared) in [
            (SUB, "test"),
            (SUB, "test."),
            ("example.test", "test"),
            ("example.test", "TEST."),
            (SUB, "."),
        ] {
            assert_eq!(
                p.verdict_on(from, &[pass_for(declared)]),
                Verdict::NotVerified,
                "{p:?}: a pass for « {declared} », a domain of one label, verified a From on {from}"
            );
        }
    }
}

#[test]
fn cm24_a_pass_for_another_organisation_does_not_verify_a_subdomain() {
    for p in PROVIDERS {
        for declared in ["example.other", "test.example", "mail.example", "other.test"] {
            assert_eq!(
                p.verdict_on(SUB, &[pass_for(declared)]),
                Verdict::NotVerified,
                "{p:?}: a pass for {declared} verified a From on {SUB}"
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Exactly one DMARC result, a parent among them or not
// ---------------------------------------------------------------------------------------------

#[test]
fn cm24_two_dmarc_results_one_for_a_parent_leave_the_sender_not_verified() {
    for p in PROVIDERS {
        for pair in [
            [pass_for("example.test"), pass_for(SUB)],
            [pass_for(SUB), pass_for("example.test")],
            [pass_for("example.test"), pass_for("example.test")],
            [pass_for("example.test"), "dmarc=fail header.from=example.test".to_string()],
        ] {
            assert_eq!(
                p.verdict_on(SUB, &pair),
                Verdict::NotVerified,
                "{p:?}: two DMARC results, one for a parent, were taken for verified: {pair:?}"
            );
        }
    }
}

#[test]
fn cm24_two_dmarc_results_across_fastmails_lines_one_for_a_parent_leave_the_sender_not_verified() {
    // Fastmail's lines are read as one: a DMARC result in its second line and one in its last are two.
    let p = Provider::Fastmail;
    let mut lines = p.lines(&[pass_for("example.test")], SUB);
    lines[1] = format!("Authentication-Results: {FASTMAIL_SERVER};\r\n    bimi=none;\r\n    {}", pass_for(SUB));
    let above: Vec<&str> = lines.iter().map(String::as_str).collect();
    let raw = received("cm24 parent", &format!("News <news@{SUB}>"), &above, ago(1));
    assert_eq!(verdict_by(&raw, Some(&p.identifier())), Verdict::NotVerified, "two DMARC results across Fastmail's lines were taken for verified");
    // The same lines with only the last result verify (the setup is sound).
    let lines = p.lines(&[pass_for("example.test")], SUB);
    let above: Vec<&str> = lines.iter().map(String::as_str).collect();
    let raw = received("cm24 parent", &format!("News <news@{SUB}>"), &above, ago(1));
    assert_eq!(verdict_by(&raw, Some(&p.identifier())), Verdict::Verified, "setup: Fastmail's four lines with one pass for the parent");
}

// ---------------------------------------------------------------------------------------------
// The case of ASCII letters and a final dot do not change a parent's verdict; nothing else does
// ---------------------------------------------------------------------------------------------

#[test]
fn cm24_the_case_of_ascii_letters_does_not_change_a_parents_verdict() {
    for p in PROVIDERS {
        for (from, declared) in [
            (SUB, "EXAMPLE.TEST"),
            (SUB, "Example.Test"),
            ("MAIL.Example.TEST", "example.test"),
            ("Mail.EXAMPLE.test", "eXaMpLe.TeSt"),
        ] {
            assert_eq!(
                p.verdict_on(from, &[pass_for(declared)]),
                Verdict::Verified,
                "{p:?}: the case of ASCII letters changed the verdict ({declared} for a From on {from})"
            );
        }
        for (from, declared) in [("MAIL.Example.TEST", "ample.test"), (SUB, "OTHER.EXAMPLE.TEST"), (SUB, "A.MAIL.EXAMPLE.TEST")] {
            assert_eq!(
                p.verdict_on(from, &[pass_for(declared)]),
                Verdict::NotVerified,
                "{p:?}: the case of ASCII letters made {declared} a parent of {from}"
            );
        }
    }
}

#[test]
fn cm24_a_dot_at_the_declared_domains_end_does_not_change_a_parents_verdict() {
    for p in PROVIDERS {
        assert_eq!(
            p.verdict_on(SUB, &[pass_for("example.test.")]),
            Verdict::Verified,
            "{p:?}: a dot at the declared parent's end changed the verdict"
        );
        assert_eq!(
            p.verdict_on(SUB, &[pass_for("Example.TEST.")]),
            Verdict::Verified,
            "{p:?}: a dot at the declared parent's end, with its case, changed the verdict"
        );
        for declared in ["ample.test.", "other.example.test.", "a.mail.example.test."] {
            assert_eq!(
                p.verdict_on(SUB, &[pass_for(declared)]),
                Verdict::NotVerified,
                "{p:?}: a dot at its end made {declared} a parent of {SUB}"
            );
        }
    }
}

#[test]
fn cm24_no_character_but_an_ascii_letters_case_is_folded_for_a_parent() {
    // The Kelvin sign (U+212A) folds to `k` in Unicode's case rules; the contract folds ASCII letters only.
    for p in PROVIDERS {
        assert_eq!(
            p.verdict_on("mail.kiosk.test", &[pass_for("kiosk.test")]),
            Verdict::Verified,
            "{p:?}: setup: a pass for kiosk.test verifies a From on mail.kiosk.test"
        );
        assert_eq!(
            p.verdict_on("mail.kiosk.test", &[pass_for("\u{212A}iosk.test")]),
            Verdict::NotVerified,
            "{p:?}: a declared parent with the Kelvin sign was matched as a k"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// A domain with an empty label is no address
// ---------------------------------------------------------------------------------------------

/// The cases the contract names for a domain that is no address: two dots in a row, and (as before)
/// a dot at its start or its end.
const NO_ADDRESS_DOMAINS: [&str; 5] = ["mail..example.test", "a.mail..example.test", "mail.example..test", ".mail.example.test", "mail.example.test."];

#[test]
fn cm24_a_from_whose_domain_holds_an_empty_label_gives_no_sender() {
    // « A domain with an empty label (two dots in a row) is no address, as one that begins or ends with
    // a dot: a `From` that holds one gives no sender. » (Decision made by Claude Fable 5.2, 2026-12-03,
    // based on principles set by the project owner, 2026-11-14.)
    for domain in NO_ADDRESS_DOMAINS {
        let raw = received("cm24 parent", &format!("News <news@{domain}>"), &[], ago(1));
        assert_eq!(sender_address(&raw), None, "a From on « {domain} » gave a sender");
        let bare = received("cm24 parent", &format!("news@{domain}"), &[], ago(1));
        assert_eq!(sender_address(&bare), None, "a bare From on « {domain} » gave a sender");
    }
    // The setup is sound: the same From on a well-formed domain gives its sender.
    let raw = received("cm24 parent", &format!("News <news@{SUB}>"), &[], ago(1));
    assert!(sender_address(&raw).is_some(), "setup: a From on {SUB} gives a sender");
}

#[test]
fn cm24_a_from_whose_domain_holds_an_empty_label_is_not_verified_by_a_pass_for_the_parent() {
    for p in PROVIDERS {
        for domain in NO_ADDRESS_DOMAINS {
            for declared in ["example.test", "mail.example.test", domain] {
                assert_eq!(
                    p.verdict_on(domain, &[pass_for(declared)]),
                    Verdict::NotVerified,
                    "{p:?}: a pass for {declared} verified a From on « {domain} », which is no address"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The parent comes from the provider's line only
// ---------------------------------------------------------------------------------------------

#[test]
fn cm24_a_parent_pass_in_a_line_bearing_another_identifier_does_not_verify() {
    // A sender's line bearing another identifier is a claim, ignored (CM24), whatever parent it names.
    for p in PROVIDERS {
        let claim = format!("Authentication-Results: mx.sender.test;\r\n       {}", pass_for("example.test"));
        let lines = p.lines(&["dmarc=none header.from=example.test".to_string()], SUB);
        let mut above: Vec<&str> = lines.iter().map(String::as_str).collect();
        above.push(&claim);
        let raw = received("cm24 parent", &format!("News <news@{SUB}>"), &above, ago(1));
        assert_eq!(
            verdict_by(&raw, Some(&p.identifier())),
            Verdict::NotVerified,
            "{p:?}: a sender's claim of a pass for the parent was taken for the provider's"
        );
    }
}
