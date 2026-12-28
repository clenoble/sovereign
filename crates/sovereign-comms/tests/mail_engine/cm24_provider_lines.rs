//! **CM24 at v2.0.241 — the provider's lines at the top are read as one** (spec ch. 13, *Email,
//! read-only — contract (C-COMMS)*, CM24, with CM8's two steps).
//!
//! « Sovereign reads the `Authentication-Results` header that the person's own provider added on
//! receiving the message, recognised by the provider's identifier, which each account's configuration
//! names: **the topmost such line, and the lines that follow it at once,** read as one: the topmost
//! `Authentication-Results` line that bears the provider's identifier, then each line of the same field
//! and the same identifier that follows it **with no other field between them**. The first field that
//! is anything else, or an `Authentication-Results` line with another identifier, ends them; no line
//! below is read, whatever it says and whatever identifier it bears. […] **The bounds:** a line among
//! them too long to be read leaves the message not verified, and nothing around it is read instead
//! (CM8); more than eight such lines leave it not verified. `ARC-Authentication-Results` and a
//! provider's other fields of its own are not read: judging them is another contract. **Why it opens
//! nothing a sender can use:** a sender can write a line with the provider's identifier, but only in
//! its own message, under the line by which the provider records the message's reception; so a sender's
//! line never follows the provider's with no other field between them. Decision made by Claude Fable
//! 5.2 (2026-12-01), based on principles set by the project owner (2026-11-14). »
//!
//! « **Verified,** in v0.0.14, means the provider's DMARC pass for the visible `From` address's
//! domain, and nothing else: **exactly one** DMARC result among the provider's lines above, and a
//! pass; none, or more than one, is not verified. »
//!
//! CM8: « for the provider's lines, the topmost bearing its identifier and those that follow it at
//! once (CM24), each known from the line's first item, read within 256 bytes […]; past its bound, one
//! of the provider's lines leaves the message **not verified** ».
//!
//! **What this file holds** (CM24's « Its tests » at v2.0.241), for a provider known by its domain
//! (Fastmail's configuration, `messagingengine.com`, its lines signed by one receiving server) and for
//! one known by its exact name (Gmail's, `mx.google.com`):
//! - four consecutive lines, the DMARC pass in the last, between the provider's `ARC-` fields and its
//!   other fields of its own above, and its other fields, `Received-SPF` and the reception's `Received`
//!   below, verify; one line holding everything still does;
//! - a provider's line after any other field is not read: the group is the first run only;
//! - an `Authentication-Results` line with another identifier among them ends them;
//! - two DMARC results among them (in two lines, or in one), whatever they say, leave the sender not
//!   verified;
//! - a line among them past its bound leaves the sender not verified, even when another line holds the
//!   pass;
//! - eight lines verify, nine do not, the pass in the first or the last;
//! - `ARC-Authentication-Results` and a provider's other field holding the only DMARC pass do not
//!   verify;
//! - a DMARC pass for another domain than the visible `From`'s does not verify;
//! - a sender's line bearing the provider's identifier, below the reception's `Received`, is never
//!   read, whatever it says;
//! - through the fetch, for both providers, every case above: a verified sender is a contact's and
//!   makes its stub; a sender not verified makes none and is stored « not verified » with its address.
//!
//! **Readings of these tests', not the contract's words** (the implementer may report one as wrong, not
//! edit it):
//! - **The lines' shape** is invented after the structure of a received Fastmail message as the
//!   contract describes it (« the DMARC result in none but the last »); every name, address and value
//!   here is made up. The provider's lines of one message are mostly signed by the same receiving
//!   server's name. « The same identifier », as the decision owner read it (2026-12-01): a line is the
//!   provider's when its first item matches the provider's identifier as the account's configuration
//!   names it (for a provider known by its domain, any host under that domain; for one known by an
//!   exact name, that name), and the lines of one run need not bear the same host: two contiguous
//!   lines from two hosts under Fastmail's domain are one run.
//! - **« A DMARC result »** is a result whose method is `dmarc`, whatever it says (`pass`, `fail`,
//!   `none`); two in one line count as two.
//! - **« Another identifier »** includes a line whose first item cannot be known within 256 bytes:
//!   CM8 says such a first item makes « the line not the provider's ».
//! - **« Past its bound »** is a line whose value, unfolded, is well past 4,096 bytes, its first item
//!   short, so that the line is known to be the provider's before its bound is applied.
//! - **« Any other field »** that interrupts the run is tested with fields the reader skips (`Received`,
//!   a provider's `X-ME-` field, `ARC-Authentication-Results`) and with one it reads (`Cc`).
//!
//! **The seams** (module `sovereign_comms::mail`, mail feature; none new): `verdict_by`,
//! `ProviderIdentifier`, `Sender`, `MailStore::contacts`, `EmailChannel::with_provider`.
//!
//! **Brought to CM24 at v2.0.243 (2026-12-01): a provider that writes one line is read alone.** « How
//! a known provider writes its results is part of what Sovereign knows of it, beside its identifier »:
//! Gmail (`mx.google.com`) writes one line, and « the topmost `Authentication-Results` line that bears
//! the provider's identifier, alone » is read, « no line under it […], whatever it says »; Fastmail
//! writes several, read as the run above. The Gmail cases here keep Fastmail's top (this file's
//! shape); where the run and the one line give different verdicts, the Gmail case now expects the
//! one line's: four consecutive lines with the pass in the last, eight with the pass in the last, the
//! pass above another field or under another identifier's line, and the provider's four passing lines
//! under which a sender's fail stands do not verify; nine lines with the pass in the first verify. The
//! Fastmail cases are unchanged. Gmail's own order, and the sender's line right under it, are in
//! `cm24_one_line_provider`.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this
//! file. A test that looks wrong is reported, not worked around.

use std::collections::BTreeSet;

use sovereign_comms::mail::{verdict_by, ProviderIdentifier, Sender, Verdict};

use crate::support::*;

/// A line's bound at the top (CM8).
const TOP_FIELD_BOUND: usize = 4_096;
/// More than this many provider lines leave the sender not verified (CM24).
const MAX_LINES: usize = 8;

/// A provider as the tests use it: its account's identifier, the name its receiving server signs its
/// lines with, and identifiers that are not its own.
struct Provider {
    who: &'static str,
    /// A short tag, in markers and domains.
    tag: &'static str,
    id: ProviderIdentifier,
    signs: &'static str,
    others: [&'static str; 2],
    /// Brought to CM24 at v2.0.243 (2026-12-01): a provider that writes one line is read alone.
    /// Whether this provider writes one line (Gmail) or several (Fastmail).
    one_line: bool,
}

/// Brought to CM24 at v2.0.243 (2026-12-01): a provider that writes one line is read alone. Whether
/// a case whose verdict depends on the lines under the topmost being read as one verifies: for a
/// provider that writes several lines, as the run gives it; for one that writes one line, not.
fn run_verifies(p: &Provider) -> bool {
    !p.one_line
}

fn fastmail() -> Provider {
    Provider {
        who: "Fastmail (by domain)",
        tag: "fm",
        id: ProviderIdentifier::Domain("messagingengine.com".into()),
        signs: "ams-mx-02.messagingengine.com",
        others: ["mx.other.test", "messagingengine.com.example"],
        one_line: false,
    }
}

fn gmail() -> Provider {
    Provider {
        who: "Gmail (exact name)",
        tag: "gm",
        id: ProviderIdentifier::Name("mx.google.com".into()),
        signs: "mx.google.com",
        others: ["mx.other.test", "relay.mx.google.com"],
        one_line: true,
    }
}

fn providers() -> [Provider; 2] {
    [fastmail(), gmail()]
}

/// A field's value as a reader unfolds it.
fn unfolded_value(field: &str) -> String {
    let (_, v) = field.split_once(':').expect("setup: a field");
    v.replace("\r\n", "").trim().to_string()
}

// ---------------------------------------------------------------------------------------------
// The provider's lines, as a receiving server writes them (invented values)
// ---------------------------------------------------------------------------------------------

/// The first of the four: the provider's own checks, no DMARC.
fn l_checks(id: &str) -> String {
    format!(
        "Authentication-Results: {id};\r\n    x-csa=none;\r\n    x-me-sender=none;\r\n    \
         x-ptr=pass smtp.helo=out.sender.example policy.ptr=out.sender.example"
    )
}

fn l_bimi(id: &str) -> String {
    format!("Authentication-Results: {id};\r\n    bimi=none (no BIMI records found)")
}

fn l_arc(id: &str) -> String {
    format!("Authentication-Results: {id};\r\n    arc=none (no signatures found)")
}

/// The last of the four: DKIM, the DMARC `result` for `domain`, SPF.
fn l_dmarc(id: &str, result: &str, domain: &str) -> String {
    format!(
        "Authentication-Results: {id};\r\n    dkim=pass (2048-bit rsa key sha256) header.d={domain} header.i=@{domain} \
         header.b=AbCdEfGh header.a=rsa-sha256 header.s=s1 x-bits=2048;\r\n    dmarc={result} \
         policy.published-domain-policy=reject policy.applied-disposition=none policy.evaluated-disposition=none \
         (p=reject,d=none,d.eval=none) policy.policy-from=p header.from={domain};\r\n    \
         spf=pass smtp.mailfrom=bounce@{domain} smtp.helo=out.sender.example"
    )
}

/// One line holding everything.
fn l_all(id: &str, result: &str, domain: &str) -> String {
    format!(
        "Authentication-Results: {id};\r\n    x-csa=none;\r\n    x-me-sender=none;\r\n    bimi=none;\r\n    arc=none;\r\n    \
         dkim=pass header.d={domain} header.s=s1;\r\n    dmarc={result} header.from={domain};\r\n    \
         spf=pass smtp.mailfrom=bounce@{domain}"
    )
}

/// A line with no DMARC result, numbered so each is its own.
fn l_plain(id: &str, n: usize) -> String {
    format!("Authentication-Results: {id};\r\n    x-check{n}=none (nothing to check)")
}

/// A line holding two DMARC results.
fn l_two_dmarc(id: &str, first: &str, second: &str, domain: &str) -> String {
    format!(
        "Authentication-Results: {id};\r\n    dmarc={first} header.from={domain};\r\n    dkim=pass header.d={domain};\r\n    \
         dmarc={second} header.from={domain}"
    )
}

/// A line well past its bound (the results of many signatures a sender chose), its first item short;
/// a DMARC `pass` for `domain` in it when `with_pass`.
fn l_long(id: &str, with_pass: Option<&str>) -> String {
    let mut s = format!("Authentication-Results: {id};");
    for i in 0..64 {
        s.push_str(&format!("\r\n    dkim=neutral (no key) header.i=@signer{i:02}.sender.example header.s=sel{i:02} header.b=AbCdEfGh;"));
    }
    match with_pass {
        Some(domain) => s.push_str(&format!("\r\n    dmarc=pass header.from={domain}")),
        None => s.push_str("\r\n    x-done=none"),
    }
    assert!(unfolded_value(&s).len() > TOP_FIELD_BOUND + 512, "setup: the line is well past its bound");
    s
}

// The provider's other fields, above and below its lines.

fn arc_seal() -> String {
    "ARC-Seal: i=1; a=rsa-sha256; cv=none; d=provider.example; s=arc-1; t=1764590000;\r\n    b=QWxhZGRpbjpvcGVuIHNlc2FtZQ".into()
}

fn arc_signature() -> String {
    "ARC-Message-Signature: i=1; a=rsa-sha256; c=relaxed/relaxed; d=provider.example; h=from:to:subject:date;\r\n    \
     s=arc-1; t=1764590000; bh=Ym9keWhhc2g; b=c2lnbmF0dXJl"
        .into()
}

/// The provider's ARC results, which hold a DMARC result too.
fn arc_results(id: &str, result: &str, domain: &str) -> String {
    format!(
        "ARC-Authentication-Results: i=1; {id};\r\n    x-csa=none;\r\n    bimi=none;\r\n    arc=none;\r\n    \
         dkim=pass header.d={domain};\r\n    dmarc={result} header.from={domain};\r\n    spf=pass smtp.mailfrom=bounce@{domain}"
    )
}

fn x_me_above() -> String {
    "X-ME-Proxy-Cause: invented-cause-value-0123456789".into()
}

fn x_me_below() -> [String; 2] {
    ["X-ME-Proxy: <xmx:invented-proxy-value>".into(), "X-ME-Sender: <xms:invented-sender-value>".into()]
}

/// A provider's other field holding a DMARC pass.
fn x_me_results(id: &str, domain: &str) -> String {
    format!("X-ME-Authentication-Results: {id}; dmarc=pass header.from={domain}")
}

fn received_spf(id: &str, domain: &str) -> String {
    format!(
        "Received-SPF: pass (sender.example: 192.0.2.10 is authorized to use 'bounce@{domain}') receiver={id};\r\n    \
         identity=mailfrom; envelope-from=\"bounce@{domain}\"; helo=out.sender.example; client-ip=192.0.2.10"
    )
}

/// The line by which the provider records the message's reception.
fn reception(id: &str) -> String {
    format!(
        "Received: from out.sender.example (out.sender.example [192.0.2.10])\r\n\tby {id} (Postfix) with ESMTPS\r\n\t\
         for <person@one.test>; Tue, 1 Dec 2026 10:00:00 +0000"
    )
}

/// The sender's own signature, its first field.
fn dkim_signature(domain: &str) -> String {
    format!("DKIM-Signature: v=1; a=rsa-sha256; c=relaxed/relaxed; d={domain}; s=s1; h=from:to:subject;\r\n    bh=Ym9keQ; b=c2ln")
}

/// The whole top as the provider writes it, around its `group` of lines: its `ARC-` fields (their DMARC
/// result a pass for `domain`) and a field of its own above; its other fields, `Received-SPF` and the
/// reception's `Received` below; then the sender's own signature, and `sender_lines`, which a sender
/// wrote in its own header.
fn top(p: &Provider, domain: &str, group: Vec<String>, sender_lines: Vec<String>) -> Vec<String> {
    let mut out = vec![arc_seal(), arc_signature(), arc_results(p.signs, "pass", domain), x_me_above()];
    out.extend(group);
    out.extend(x_me_below());
    out.push(received_spf(p.signs, domain));
    out.push(reception(p.signs));
    out.push(dkim_signature(domain));
    out.extend(sender_lines);
    out
}

/// The four lines, the DMARC `result` for `domain` in the last.
fn four(id: &str, result: &str, domain: &str) -> Vec<String> {
    vec![l_checks(id), l_bimi(id), l_arc(id), l_dmarc(id, result, domain)]
}

// ---------------------------------------------------------------------------------------------
// The cases, each a received mail and the verdict the contract gives it
// ---------------------------------------------------------------------------------------------

struct Case {
    what: String,
    /// The `From`'s domain, its own for each case, so that a contact stub tells which mail made it.
    domain: String,
    lines: Vec<String>,
    verified: bool,
}

fn domain(p: &Provider, slug: &str) -> String {
    format!("{slug}.{}.example", p.tag)
}

fn case(what: &str, domain: String, lines: Vec<String>, verified: bool) -> Case {
    Case { what: what.to_string(), domain, lines, verified }
}

fn mail_of(marker: &str, c: &Case) -> Vec<u8> {
    let lines: Vec<&str> = c.lines.iter().map(String::as_str).collect();
    received(marker, &format!("Sender <news@{}>", c.domain), &lines, ago(2))
}

fn check(p: &Provider, cases: &[Case]) {
    for c in cases {
        let got = verdict_by(&mail_of("cm24 provider lines", c), Some(&p.id));
        let want = if c.verified { Verdict::Verified } else { Verdict::NotVerified };
        assert_eq!(got, want, "{}: {}", p.who, c.what);
    }
}

/// 1. The four-line shape, the DMARC pass in the last.
fn four_line_shape(p: &Provider) -> Vec<Case> {
    let d = domain(p, "four-lines");
    // Brought to CM24 at v2.0.243 (2026-12-01): a provider that writes one line is read alone.
    let what = if p.one_line {
        "four consecutive lines under a one-line provider's name, the DMARC pass in the last: the topmost alone is read, not verified"
    } else {
        "four consecutive provider lines, the DMARC pass for the From's domain in the last, verify"
    };
    vec![case(what, d.clone(), top(p, &d, four(p.signs, "pass", &d), vec![]), run_verifies(p))]
}

/// 2. One line holding everything.
fn one_line(p: &Provider) -> Vec<Case> {
    let d = domain(p, "one-line");
    let d2 = domain(p, "one-line-bare");
    vec![
        case("one provider line holding every result verifies", d.clone(), top(p, &d, vec![l_all(p.signs, "pass", &d)], vec![]), true),
        case("one provider line alone, nothing around it, verifies", d2.clone(), vec![l_all(p.signs, "pass", &d2)], true),
    ]
}

/// 3. A provider's line after any other field is not read; and a group that holds the pass is not
/// changed by lines below another field.
fn interrupted(p: &Provider) -> Vec<Case> {
    let id = p.signs;
    let mut out = Vec::new();
    let between: [(&str, String); 4] = [
        ("its reception's Received", reception(id)),
        ("a field of its own (X-ME-)", x_me_below()[1].clone()),
        ("an ARC-Authentication-Results field", arc_results(id, "fail", "elsewhere.example")),
        ("a Cc field", "Cc: someone@elsewhere.example".to_string()),
    ];
    for (i, (name, field)) in between.into_iter().enumerate() {
        let d = domain(p, &format!("interrupted-{i}"));
        out.push(case(
            &format!("{name} between the first provider line and the line holding DMARC: only the first line is read, and it holds no DMARC"),
            d.clone(),
            top(p, &d, vec![l_checks(id), field.clone(), l_bimi(id), l_arc(id), l_dmarc(id, "pass", &d)], vec![]),
            false,
        ));
        let d = domain(p, &format!("below-field-{i}"));
        // Brought to CM24 at v2.0.243 (2026-12-01): a provider that writes one line is read alone; its
        // topmost line here holds no DMARC result.
        out.push(case(
            &format!("{name} after the line holding the pass, then a provider line with a DMARC fail: the line below is not read (one-line provider: the topmost alone, no DMARC)"),
            d.clone(),
            top(p, &d, vec![l_checks(id), l_dmarc(id, "pass", &d), field, l_dmarc(id, "fail", &d)], vec![]),
            run_verifies(p),
        ));
    }
    out
}

/// 4. A line with another identifier among them ends them.
fn another_identifier(p: &Provider) -> Vec<Case> {
    let id = p.signs;
    let mut out = Vec::new();
    let unknown_first_item = format!("{}.{}", "a".repeat(300), p.id.as_str());
    for (i, other) in p.others.iter().map(|s| s.to_string()).chain([unknown_first_item]).enumerate() {
        let shown = if other.len() > 64 { "a first item past 256 bytes".to_string() } else { other.clone() };
        let d = domain(p, &format!("other-id-{i}"));
        out.push(case(
            &format!("a line signed {shown:?} between the first provider line and the line holding DMARC ends them"),
            d.clone(),
            top(p, &d, vec![l_checks(id), l_bimi(&other), l_arc(id), l_dmarc(id, "pass", &d)], vec![]),
            false,
        ));
        let d = domain(p, &format!("other-id-above-{i}"));
        // Brought to CM24's second step (spec v2.0.296, decided by the project owner, 2026-12-11): the
        // topmost `Authentication-Results` field decides, so a line of another identifier there leaves the
        // sender not verified, and the provider's lines under it are never read. Through v2.0.295 they verified
        // (a run), or the one-line provider's topmost line, here with no DMARC result, was read alone.
        out.push(case(
            &format!("a line signed {shown:?} above the provider's lines is the topmost: the provider's lines under it are never read, not verified"),
            d.clone(),
            top(p, &d, [vec![l_dmarc(&other, "fail", &d)], four(id, "pass", &d)].concat(), vec![]),
            false,
        ));
    }
    out
}

/// 5. Two DMARC results among them.
fn two_dmarc_results(p: &Provider) -> Vec<Case> {
    let id = p.signs;
    let mut out = Vec::new();
    for (i, (first, second)) in [("pass", "fail"), ("fail", "pass"), ("pass", "pass"), ("pass", "none")].into_iter().enumerate() {
        let d = domain(p, &format!("two-dmarc-lines-{i}"));
        out.push(case(
            &format!("two provider lines with a DMARC result each (dmarc={first}, then dmarc={second})"),
            d.clone(),
            top(p, &d, vec![l_checks(id), l_dmarc(id, first, &d), l_bimi(id), l_dmarc(id, second, &d)], vec![]),
            false,
        ));
        let d = domain(p, &format!("two-dmarc-one-line-{i}"));
        out.push(case(
            &format!("one provider line with two DMARC results (dmarc={first}, then dmarc={second})"),
            d.clone(),
            top(p, &d, vec![l_checks(id), l_bimi(id), l_two_dmarc(id, first, second, &d)], vec![]),
            false,
        ));
    }
    out
}

/// 6. A line among them past its bound.
fn past_its_bound(p: &Provider) -> Vec<Case> {
    let id = p.signs;
    let d0 = domain(p, "long-middle");
    let d1 = domain(p, "long-first");
    let d2 = domain(p, "long-holding-the-pass");
    vec![
        case(
            "a line past its bound between the first line and the line holding the pass",
            d0.clone(),
            top(p, &d0, vec![l_checks(id), l_long(id, None), l_arc(id), l_dmarc(id, "pass", &d0)], vec![]),
            false,
        ),
        case(
            "the topmost provider line past its bound, the pass in a line after it",
            d1.clone(),
            top(p, &d1, vec![l_long(id, None), l_bimi(id), l_arc(id), l_dmarc(id, "pass", &d1)], vec![]),
            false,
        ),
        case(
            "the line holding the only pass past its bound",
            d2.clone(),
            top(p, &d2, vec![l_checks(id), l_bimi(id), l_arc(id), l_long(id, Some(&d2))], vec![]),
            false,
        ),
    ]
}

/// `n` provider lines, the DMARC pass for `domain` in the first or in the last.
fn n_lines(id: &str, n: usize, pass_first: bool, domain: &str) -> Vec<String> {
    let mut lines: Vec<String> = (0..n - 1).map(|i| l_plain(id, i)).collect();
    if pass_first {
        lines.insert(0, l_dmarc(id, "pass", domain));
    } else {
        lines.push(l_dmarc(id, "pass", domain));
    }
    lines
}

/// 7. Eight lines verify; nine do not.
fn line_count(p: &Provider) -> Vec<Case> {
    let mut out = Vec::new();
    for (n, run_verified) in [(MAX_LINES, true), (MAX_LINES + 1, false)] {
        for pass_first in [false, true] {
            let where_ = if pass_first { "first" } else { "last" };
            // Brought to CM24 at v2.0.243 (2026-12-01): a provider that writes one line is read alone:
            // its topmost line decides, whatever the count.
            let verified = if p.one_line { pass_first } else { run_verified };
            let d = domain(p, &format!("lines-{n}-{where_}"));
            out.push(case(
                &format!("{n} consecutive provider lines, the pass in the {where_}"),
                d.clone(),
                top(p, &d, n_lines(p.signs, n, pass_first, &d), vec![]),
                verified,
            ));
        }
    }
    out
}

/// 8. The provider's `ARC-` and other fields are not read.
fn arc_and_other_fields(p: &Provider) -> Vec<Case> {
    let id = p.signs;
    let d0 = domain(p, "arc-only-pass");
    let d1 = domain(p, "x-me-only-pass");
    let d2 = domain(p, "arc-only-pass-no-lines");
    let no_dmarc = vec![l_checks(id), l_bimi(id), l_arc(id)];
    vec![
        case(
            "the ARC-Authentication-Results field holds the only DMARC pass, the provider's lines none",
            d0.clone(),
            top(p, &d0, no_dmarc.clone(), vec![]),
            false,
        ),
        case(
            "an X-ME- results field of the provider holds the only DMARC pass, the provider's lines none",
            d1.clone(),
            [vec![x_me_results(id, &d1)], top(p, &d1, no_dmarc, vec![])].concat(),
            false,
        ),
        case(
            "the ARC-Authentication-Results field holds the only DMARC pass, and there is no provider line",
            d2.clone(),
            vec![arc_seal(), arc_signature(), arc_results(id, "pass", &d2), x_me_results(id, &d2), reception(id)],
            false,
        ),
    ]
}

/// 9. A DMARC pass for another domain than the visible `From`'s.
fn another_domain(p: &Provider) -> Vec<Case> {
    let d = domain(p, "pass-elsewhere");
    vec![case(
        "four provider lines, the DMARC pass for another domain than the From's",
        d.clone(),
        top(p, &d, four(p.signs, "pass", "elsewhere.example"), vec![]),
        false,
    )]
}

/// 10. A sender's line bearing the provider's identifier, below the reception's `Received`.
fn senders_lines(p: &Provider) -> Vec<Case> {
    let id = p.signs;
    let mut out = Vec::new();
    for (i, (group_dmarc, what)) in [(None, "holding no DMARC"), (Some("fail"), "holding a DMARC fail")].into_iter().enumerate() {
        let d = domain(p, &format!("spoof-{i}"));
        let group = match group_dmarc {
            None => vec![l_checks(id), l_bimi(id), l_arc(id)],
            Some(r) => four(id, r, &d),
        };
        let spoof = vec![l_checks(id), l_bimi(id), l_arc(id), l_dmarc(id, "pass", &d)];
        out.push(case(
            &format!("the provider's lines {what}, and a sender's four lines with its identifier and a DMARC pass below the reception's Received"),
            d.clone(),
            top(p, &d, group.clone(), spoof),
            false,
        ));
        let d = domain(p, &format!("spoof-one-{i}"));
        let group = match group_dmarc {
            None => vec![l_checks(id), l_bimi(id), l_arc(id)],
            Some(r) => four(id, r, &d),
        };
        out.push(case(
            &format!("the provider's lines {what}, and a sender's one line with its identifier and a DMARC pass below the reception's Received"),
            d.clone(),
            top(p, &d, group, vec![l_all(id, "pass", &d)]),
            false,
        ));
    }
    // The control: the provider's own pass, a sender's fail below it, verifies.
    let d = domain(p, "spoof-control");
    // Brought to CM24 at v2.0.243 (2026-12-01): a provider that writes one line is read alone; its
    // topmost line here holds no DMARC result, so the control is the run's only. Gmail's control in its
    // own order is in `cm24_one_line_provider`.
    out.push(case(
        "the provider's four lines pass, and a sender's line with its identifier and a DMARC fail below the reception's Received is not read (one-line provider: its topmost line alone, no DMARC)",
        d.clone(),
        top(p, &d, four(id, "pass", &d), vec![l_all(id, "fail", &d)]),
        run_verifies(p),
    ));
    out
}

/// 11. For a provider known by its domain, the lines of one run need not bear the same host
/// (the decision owner, 2026-12-01); a host not under the domain ends the run. None for a provider
/// known by an exact name, whose lines all bear that name.
fn hosts_under_the_domain(p: &Provider) -> Vec<Case> {
    if !matches!(p.id, ProviderIdentifier::Domain(_)) {
        return Vec::new();
    }
    let first = "ams-mx-01.messagingengine.com";
    let mut out = Vec::new();
    let d = domain(p, "two-hosts");
    out.push(case(
        "two contiguous lines from two hosts under the provider's domain, the DMARC pass in the second, are one run and verify",
        d.clone(),
        top(p, &d, vec![l_checks(first), l_dmarc("phl-mx-05.messagingengine.com", "pass", &d)], vec![]),
        true,
    ));
    for (i, second) in ["phl-mx-05.messagingengine.com.example", "mx.other.test"].into_iter().enumerate() {
        let d = domain(p, &format!("host-not-under-{i}"));
        out.push(case(
            &format!("a second line signed {second:?}, not under the provider's domain, ends the run at the first line, which holds no DMARC"),
            d.clone(),
            top(p, &d, vec![l_checks(first), l_dmarc(second, "pass", &d)], vec![]),
            false,
        ));
    }
    out
}

fn all_cases(p: &Provider) -> Vec<Case> {
    [
        hosts_under_the_domain(p),
        four_line_shape(p),
        one_line(p),
        interrupted(p),
        another_identifier(p),
        two_dmarc_results(p),
        past_its_bound(p),
        line_count(p),
        arc_and_other_fields(p),
        another_domain(p),
        senders_lines(p),
    ]
    .into_iter()
    .flatten()
    .collect()
}

// ---------------------------------------------------------------------------------------------
// The verdict, a function of the headers and the account's identifier
// ---------------------------------------------------------------------------------------------

#[test]
fn four_consecutive_provider_lines_the_dmarc_pass_in_the_last_verify() {
    for p in providers() {
        check(&p, &four_line_shape(&p));
    }
}

#[test]
fn one_provider_line_holding_everything_still_verifies() {
    for p in providers() {
        check(&p, &one_line(&p));
    }
}

#[test]
fn a_provider_line_after_any_other_field_is_not_read() {
    for p in providers() {
        check(&p, &interrupted(&p));
    }
}

#[test]
fn a_line_with_another_identifier_among_the_provider_lines_ends_them() {
    for p in providers() {
        check(&p, &another_identifier(&p));
    }
}

#[test]
fn two_dmarc_results_among_the_provider_lines_leave_the_sender_not_verified() {
    for p in providers() {
        check(&p, &two_dmarc_results(&p));
    }
}

#[test]
fn a_provider_line_past_its_bound_leaves_the_sender_not_verified_whatever_another_line_holds() {
    for p in providers() {
        check(&p, &past_its_bound(&p));
    }
}

#[test]
fn eight_provider_lines_verify_and_nine_do_not() {
    for p in providers() {
        check(&p, &line_count(&p));
    }
}

#[test]
fn the_arc_results_and_the_provider_s_other_fields_are_not_read() {
    for p in providers() {
        check(&p, &arc_and_other_fields(&p));
    }
}

#[test]
fn a_dmarc_pass_for_another_domain_than_the_from_s_does_not_verify() {
    for p in providers() {
        check(&p, &another_domain(&p));
    }
}

#[test]
fn a_sender_s_line_below_the_reception_is_never_read() {
    for p in providers() {
        check(&p, &senders_lines(&p));
    }
}

#[test]
fn by_domain_one_run_may_bear_two_hosts_under_the_domain_and_a_host_not_under_it_ends_the_run() {
    let p = fastmail();
    let cases = hosts_under_the_domain(&p);
    assert_eq!(cases.len(), 3, "setup: the by-domain cases");
    check(&p, &cases);
}

// ---------------------------------------------------------------------------------------------
// Through the fetch: a verified sender is a contact's; one not verified makes no stub
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn through_the_fetch_only_the_verified_cases_make_a_contact() {
    let servers = Servers::start().await;
    // Fastmail's configuration on the second server, Gmail's on the first.
    let accounts = [(fastmail(), &servers.two, USER_TWO), (gmail(), &servers.one, USER_ONE)];
    // (marker, what, the From's address, verified)
    let mut expected: Vec<(String, String, String, bool)> = Vec::new();
    for (p, server, user) in &accounts {
        for c in all_cases(p) {
            // A marker no other marker contains.
            let marker = format!("cm24 provider lines n{:03}z", expected.len());
            server.deliver(user, "INBOX", &mail_of(&marker, &c), ago(2));
            expected.push((marker, format!("{} — {}", p.who, c.what), format!("news@{}", c.domain), c.verified));
        }
    }
    let device = Device::new("cm24-provider-lines", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    for (p, server, user) in accounts {
        let Account { id, channel } = persona.account(server, user);
        Account { id, channel: channel.with_provider(p.id.clone()) }.sync().await;
    }

    let mut want_contacts = BTreeSet::new();
    for (marker, what, address, verified) in &expected {
        let stored = the_stored(&persona.store, marker).sender;
        if *verified {
            assert!(matches!(stored, Sender::Contact(_)), "{what}: a verified sender is not a contact's: {stored:?}");
            want_contacts.insert(address.clone());
        } else {
            assert_eq!(stored, Sender::NotVerified { address: Some(address.clone()) }, "{what}: the stored sender");
        }
    }
    // The stubs of the cases' senders only (each case's From has a domain of its own).
    let contacts: BTreeSet<String> = persona
        .store
        .contacts()
        .into_iter()
        .map(|c| c.address)
        .filter(|a| a.ends_with(".fm.example") || a.ends_with(".gm.example"))
        .collect();
    let extra: Vec<&String> = contacts.difference(&want_contacts).collect();
    let missing: Vec<&String> = want_contacts.difference(&contacts).collect();
    assert!(extra.is_empty(), "a sender not verified made a contact stub: {extra:?}");
    assert!(missing.is_empty(), "a verified sender made no contact stub: {missing:?}");
}
