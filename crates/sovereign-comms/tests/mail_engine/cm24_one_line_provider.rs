//! **CM24 at v2.0.243 — how a known provider writes its results decides which lines are read** (spec
//! ch. 13, *Email, read-only — contract (C-COMMS)*, CM24, with CM8's two steps).
//!
//! « **How a known provider writes its results is part of what Sovereign knows of it, beside its
//! identifier,** and which lines are read follows from it:
//! - **A provider that writes one line** (Gmail): the topmost `Authentication-Results` line that bears
//!   the provider's identifier, alone. No line under it is read, whatever it says and whatever
//!   identifier it bears.
//! - **A provider that writes several lines one after the other** (Fastmail): **the topmost such line,
//!   and the lines that follow it at once,** read as one […].
//! - **A provider not known:** nobody is verified (below). »
//!
//! « A sender can write a line with the provider's identifier only in its own message, below every line
//! the provider added. A provider that writes one line may put it right above what the sender wrote, so
//! a line under it is never read. […] Decision made by Claude Fable 5.2 (2026-12-01), based on
//! principles set by the project owner (2026-11-14). » « Known in v0.0.14: `imap.gmail.com` by the name
//! `mx.google.com`, one line; `imap.fastmail.com` by the domain `messagingengine.com` […], several
//! lines. »
//!
//! « **Verified,** in v0.0.14, means the provider's DMARC pass for the visible `From` address's domain,
//! and nothing else: **exactly one** DMARC result among the provider's lines read above, and a pass
//! […]. A DMARC result is counted in every spelling the standard allows (RFC 8601: white space or a
//! comment before or after its equals sign), so a second result is never missed for its spelling. The
//! two domains are compared with the case of ASCII letters ignored, and only theirs: no other character
//! is turned into a letter (the Kelvin sign is not a `k`). Decision made by Claude Fable 5.2
//! (2026-12-01), based on principles set by the project owner (2026-11-14). »
//!
//! **What this file holds** (CM24's « Its tests » at v2.0.243, the bullets new at that version):
//! - for a provider that writes one line, in its order (its reception lines, then its line last, then
//!   the sender's first field): its one line with a pass verifies (and with a fail does not);
//! - a sender's line right under it is not read, whatever it says: a pass under the provider's fail
//!   does not verify; a fail, a second pass, a line with no DMARC or a line past its bound under the
//!   provider's pass does not stop it verifying;
//! - its line with no DMARC result and a sender's pass under it leave the sender not verified (the
//!   audit's case);
//! - four (and eight) consecutive lines under its name, the pass in the last, do not verify; the pass in
//!   the first does; the same four lines under Fastmail's domain, in Fastmail's order, verify;
//! - a provider not known (an account whose configuration names no provider's identifier): nobody is
//!   verified, a pass line of either shape notwithstanding;
//! - a DMARC result spelled with white space or a comment around its equals sign is counted, as the
//!   pass (both providers) and as a second result (not verified);
//! - a `From` domain whose letters differ from the pass's only by the case of ASCII letters verifies;
//!   one with the Kelvin sign (U+212A) or the long s (U+017F) where the pass names `k` or `s` does not,
//!   either way round;
//! - through the fetch, for the cases above: a verified sender is a contact's and makes its stub; a
//!   sender not verified makes none, the audit's spoofed domain included.
//!
//! **Readings of these tests', not the contract's words** (the implementer may report one as wrong, not
//! edit it):
//! - **Which provider writes one line is reached through its identifier,** as every existing seam gives
//!   it: Gmail's is `ProviderIdentifier::Name("mx.google.com")`, which `known_provider("imap.gmail.com")`
//!   returns and `verdict(raw, Some("mx.google.com"))` builds; Fastmail's is
//!   `ProviderIdentifier::Domain("messagingengine.com")`. The three paths to Gmail's identifier give the
//!   one-line reading. How the knowledge is kept (a field beside the identifier, a table) is the
//!   implementer's.
//! - **Every identifier but Fastmail's reads one line** (the decision owner, 2026-12-01: the run is read
//!   only for a provider Sovereign knows to write several lines, Fastmail today, by its built-in entry;
//!   every other identifier a configuration names, invented exact names included, is read as one line;
//!   « several lines » is known where the provider is named, never inferred from the identifier being a
//!   domain or a name). Held here by an invented exact name with four contiguous lines.
//! - **« A provider not known »** is an account whose configuration names no identifier: `verdict_by`
//!   and `verdict` given `None`, and an `EmailChannel` built without `with_provider`. That is what the
//!   gate's configuration gives an account whose server `known_provider` does not know.
//! - **Gmail's order** is the shape of one real received Gmail message, read by the decision owner's
//!   delegate (2026-12-01; shape only, every name, address, key and value here is made up): 1
//!   `Delivered-To`, 2 `Received` (by an address), 3 `X-Received`, 4 `ARC-Seal`, 5
//!   `ARC-Message-Signature`, 6 `ARC-Authentication-Results` (one line: dkim, dkim, spf, dmarc), 7
//!   `Return-Path`, 8 `Received` (by `mx.google.com`: the reception), 9 `Received-SPF`, 10
//!   `Authentication-Results: mx.google.com; …`, one line (dkim, dkim, spf, dmarc), then 11 the
//!   sender's first field, a `DKIM-Signature`, then its other fields (a second `DKIM-Signature`, then
//!   what `support::received` writes: `From`, `To`, `Subject`, …).
//! - **The case that matters** is a sender's `Authentication-Results: mx.google.com; …` as field 11,
//!   right under Gmail's line, above the sender's `DKIM-Signature`.
//! - **The spellings** are the equals sign of the DMARC result's `method=result` with white space (a
//!   space, a tab, a folded line) or a comment `( … )` before it, after it, or both. White space or a
//!   comment around the equals sign of `header.from` is not tested: the contract names the result's.
//! - **« Some rules would turn into a letter »**: Unicode's lower-casing turns the Kelvin sign into `k`,
//!   Unicode's case folding turns the long s into `s`; both are tested in the `From`'s domain and in the
//!   pass's. Whether such a `From` has an address at all is not asserted: only that it is not verified
//!   and makes no contact.
//!
//! **The seams** (module `sovereign_comms::mail`, mail feature; none new): `verdict_by`, `verdict`,
//! `known_provider`, `sender_address`, `ProviderIdentifier`, `Sender`, `MailStore::contacts`,
//! `EmailChannel::with_provider`.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this
//! file. A test that looks wrong is reported, not worked around.

use std::collections::BTreeSet;

use sovereign_comms::mail::{known_provider, sender_address, verdict, verdict_by, ProviderIdentifier, Sender, Verdict};

use crate::support::*;

const GMAIL_NAME: &str = "mx.google.com";
const FASTMAIL_DOMAIN: &str = "messagingengine.com";
/// The Fastmail server that adds the provider's lines in these mails.
const FASTMAIL_SERVER: &str = "ams-mx-02.messagingengine.com";
/// A line's bound at the top (CM8).
const TOP_FIELD_BOUND: usize = 4_096;

fn gmail() -> ProviderIdentifier {
    ProviderIdentifier::Name(GMAIL_NAME.to_string())
}

fn fastmail() -> ProviderIdentifier {
    ProviderIdentifier::Domain(FASTMAIL_DOMAIN.to_string())
}

/// A field's value as a reader unfolds it.
fn unfolded_value(field: &str) -> String {
    let (_, v) = field.split_once(':').expect("setup: a field");
    v.replace("\r\n", "").trim().to_string()
}

// ---------------------------------------------------------------------------------------------
// DMARC results, in the spellings RFC 8601 allows
// ---------------------------------------------------------------------------------------------

/// The DMARC result `result` for `domain`, its equals sign spelled `eq` (`=` plain, or with white
/// space or a comment around it).
fn dmarc(eq: &str, result: &str, domain: &str) -> String {
    format!("dmarc{eq}{result} (p=REJECT sp=REJECT dis=NONE) header.from={domain}")
}

/// The plain spelling.
const EQ: &str = "=";

/// The spellings of the equals sign the standard allows, beside the plain one: white space or a
/// comment before it, after it, or both, a folded line among them.
const SPELLINGS: [&str; 8] = [
    " = ",
    "=(x)",
    " (x) = ",
    " =",
    "= ",
    "(x)=",
    "\t=\t(a comment)",
    "\r\n       =\r\n       ",
];

// ---------------------------------------------------------------------------------------------
// Gmail: one line, last of its own, right above the sender's first field (invented values)
// ---------------------------------------------------------------------------------------------

/// Gmail's line: its two DKIM results and its SPF result, then the DMARC result `dmarc` when there
/// is one.
fn g_line(dmarc: Option<String>, domain: &str) -> String {
    let mut s = format!(
        "Authentication-Results: {GMAIL_NAME};\r\n       dkim=pass header.i=@{domain} header.s=s1 header.b=AbCdEfGh;\r\n       \
         dkim=pass header.i=@esp.invented.example header.s=esp1 header.b=IjKlMnOp;\r\n       \
         spf=pass (google.com: domain of bounce@{domain} designates 192.0.2.10 as permitted sender) smtp.mailfrom=bounce@{domain}"
    );
    if let Some(d) = dmarc {
        s.push_str(";\r\n       ");
        s.push_str(&d);
    }
    s
}

/// A line a sender wrote, bearing Gmail's name.
fn senders_g_line(body: &str) -> String {
    format!("Authentication-Results: {GMAIL_NAME};\r\n       {body}")
}

/// A sender's line bearing Gmail's name, well past its bound, its first item short.
fn senders_long_g_line(domain: &str) -> String {
    let mut s = format!("Authentication-Results: {GMAIL_NAME};");
    for i in 0..64 {
        s.push_str(&format!("\r\n       dkim=neutral (no key) header.i=@signer{i:02}.sender.example header.s=sel{i:02} header.b=AbCdEfGh;"));
    }
    s.push_str(&format!("\r\n       x-done=none (nothing about {domain})"));
    assert!(unfolded_value(&s).len() > TOP_FIELD_BOUND + 512, "setup: the line is well past its bound");
    s
}

/// The sender's first field, its `DKIM-Signature`, then its second one (an invented sending
/// service's).
fn senders_signatures(domain: &str) -> [String; 2] {
    [
        format!(
            "DKIM-Signature: v=1; a=rsa-sha256; c=relaxed/relaxed; d={domain}; s=s1;\r\n        h=from:to:subject:date:message-id;\r\n        \
             bh=Ym9keWhhc2g=; b=c2lnbmF0dXJl"
        ),
        "DKIM-Signature: v=1; a=rsa-sha256; c=relaxed/relaxed; d=esp.invented.example; s=esp1;\r\n        \
         h=from:to:subject:date:message-id;\r\n        bh=Ym9keWhhc2g=; b=ZXNwc2ln"
            .to_string(),
    ]
}

/// Gmail's whole top, in its order (fields 1 to 10 of this file's header): its delivery and internal
/// lines, its `ARC-` fields (their DMARC result `arc_dmarc`, as Gmail mirrors its own), `Return-Path`,
/// its reception's `Received`, `Received-SPF`, then `gmail_lines` (Gmail's own line, last of its own);
/// then `under`, which the sender wrote right under it (field 11 when there is one), then the sender's
/// two `DKIM-Signature` fields.
fn gmail_top(domain: &str, arc_dmarc: Option<&str>, gmail_lines: Vec<String>, under: Vec<String>) -> Vec<String> {
    let arc = match arc_dmarc {
        Some(r) => format!(";\r\n       {}", dmarc(EQ, r, domain)),
        None => String::new(),
    };
    let mut out = vec![
        "Delivered-To: person@one.test".to_string(),
        "Received: by 2002:a05:6000:1a2b:b0:3a1:2b3c:4d5e with SMTP id x1csp123456wrb;\r\n        Tue, 1 Dec 2026 02:00:01 -0800 (PST)".to_string(),
        "X-Received: by 2002:a17:906:abcd:b0:a1b:2c3d:4e5f with SMTP id ab12-20020a17abcd.1.1764590000000;\r\n        Tue, 1 Dec 2026 02:00:01 -0800 (PST)".to_string(),
        "ARC-Seal: i=1; a=rsa-sha256; t=1764590000; cv=none;\r\n        d=google.com; s=arc-20240605;\r\n        b=QWxhZGRpbjpvcGVuIHNlc2FtZQ==".to_string(),
        "ARC-Message-Signature: i=1; a=rsa-sha256; c=relaxed/relaxed; d=google.com; s=arc-20240605;\r\n        \
         h=to:subject:message-id:date:from:mime-version:dkim-signature;\r\n        bh=Ym9keWhhc2g=; b=c2lnbmF0dXJl"
            .to_string(),
        format!(
            "ARC-Authentication-Results: i=1; {GMAIL_NAME};\r\n       dkim=pass header.i=@{domain} header.s=s1 header.b=AbCdEfGh;\r\n       \
             dkim=pass header.i=@esp.invented.example header.s=esp1 header.b=IjKlMnOp;\r\n       \
             spf=pass (google.com: domain of bounce@{domain} designates 192.0.2.10 as permitted sender) smtp.mailfrom=bounce@{domain}{arc}"
        ),
        format!("Return-Path: <bounce@{domain}>"),
        format!(
            "Received: from out.sender.example (out.sender.example. [192.0.2.10])\r\n        by {GMAIL_NAME} with ESMTPS id ab12-20020a17abcd.1.2026.12.01.02.00.00\r\n        \
             for <person@one.test>\r\n        (version=TLS1_3 cipher=TLS_AES_256_GCM_SHA384 bits=256/256);\r\n        Tue, 1 Dec 2026 02:00:00 -0800 (PST)"
        ),
        format!(
            "Received-SPF: pass (google.com: domain of bounce@{domain} designates 192.0.2.10 as permitted sender) client-ip=192.0.2.10;"
        ),
    ];
    out.extend(gmail_lines);
    out.extend(under);
    out.extend(senders_signatures(domain));
    out
}

// ---------------------------------------------------------------------------------------------
// Fastmail: several lines, then its other fields and its reception (invented values)
// ---------------------------------------------------------------------------------------------

fn f_line(body: &str) -> String {
    format!("Authentication-Results: {FASTMAIL_SERVER};\r\n    {body}")
}

/// Fastmail's four lines, the DMARC result `last_dmarc` in the last (none when `None`).
fn f_four(last_dmarc: Option<String>, domain: &str) -> Vec<String> {
    let mut last = format!("dkim=pass (2048-bit rsa key sha256) header.d={domain} header.i=@{domain} header.b=AbCdEfGh header.s=s1");
    if let Some(d) = last_dmarc {
        last.push_str(";\r\n    ");
        last.push_str(&d);
    }
    last.push_str(&format!(";\r\n    spf=pass smtp.mailfrom=bounce@{domain} smtp.helo=out.sender.example"));
    vec![
        f_line("x-csa=none;\r\n    x-me-sender=none;\r\n    x-ptr=pass smtp.helo=out.sender.example policy.ptr=out.sender.example"),
        f_line("bimi=none (no BIMI records found)"),
        f_line("arc=none (no signatures found)"),
        f_line(&last),
    ]
}

/// Fastmail's whole top, in its order: its `ARC-` fields and a field of its own above its `lines`; its
/// other fields, `Received-SPF` and its reception's `Received` below; then the sender's signature.
fn fastmail_top(domain: &str, lines: Vec<String>) -> Vec<String> {
    let mut out = vec![
        "ARC-Seal: i=1; a=rsa-sha256; cv=none; d=messagingengine.com; s=fm1; t=1764590000;\r\n    b=QWxhZGRpbjpvcGVuIHNlc2FtZQ".to_string(),
        "ARC-Message-Signature: i=1; a=rsa-sha256; c=relaxed/relaxed; d=messagingengine.com; h=from:to:subject:date;\r\n    \
         s=fm1; t=1764590000; bh=Ym9keWhhc2g; b=c2lnbmF0dXJl"
            .to_string(),
        format!("ARC-Authentication-Results: i=1; {FASTMAIL_SERVER};\r\n    arc=none;\r\n    {}", dmarc(EQ, "pass", domain)),
        "X-ME-Proxy-Cause: invented-cause-value-0123456789".to_string(),
    ];
    out.extend(lines);
    out.push("X-ME-Proxy: <xmx:invented-proxy-value>".to_string());
    out.push("X-ME-Sender: <xms:invented-sender-value>".to_string());
    out.push(format!(
        "Received-SPF: pass (sender.example: 192.0.2.10 is authorized to use 'bounce@{domain}') receiver={FASTMAIL_SERVER};\r\n    \
         identity=mailfrom; envelope-from=\"bounce@{domain}\"; helo=out.sender.example; client-ip=192.0.2.10"
    ));
    out.push(format!(
        "Received: from out.sender.example (out.sender.example [192.0.2.10])\r\n\tby {FASTMAIL_SERVER} (Postfix) with ESMTPS\r\n\t\
         for <person@two.test>; Tue, 1 Dec 2026 10:00:00 +0000"
    ));
    out.push(senders_signatures(domain)[0].clone());
    out
}

// ---------------------------------------------------------------------------------------------
// The cases, each a received mail and the verdict the contract gives it
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Gmail,
    Fastmail,
}

impl Kind {
    fn id(self) -> ProviderIdentifier {
        match self {
            Kind::Gmail => gmail(),
            Kind::Fastmail => fastmail(),
        }
    }

    fn tag(self) -> &'static str {
        match self {
            Kind::Gmail => "g1",
            Kind::Fastmail => "f1",
        }
    }
}

struct Case {
    what: String,
    kind: Kind,
    /// The visible `From`, its domain its own for each case, so that a contact stub tells which mail
    /// made it.
    from: String,
    lines: Vec<String>,
    verified: bool,
}

fn domain(kind: Kind, slug: &str) -> String {
    format!("{slug}.{}.example", kind.tag())
}

fn case(kind: Kind, what: &str, d: &str, lines: Vec<String>, verified: bool) -> Case {
    Case { what: what.to_string(), kind, from: format!("Sender <news@{d}>"), lines, verified }
}

fn mail_of(marker: &str, c: &Case) -> Vec<u8> {
    let lines: Vec<&str> = c.lines.iter().map(String::as_str).collect();
    received(marker, &c.from, &lines, ago(2))
}

fn check(cases: &[Case]) {
    assert!(!cases.is_empty(), "setup: cases to check");
    for c in cases {
        let raw = mail_of("cm24 one line provider", c);
        let want = if c.verified { Verdict::Verified } else { Verdict::NotVerified };
        assert_eq!(verdict_by(&raw, Some(&c.kind.id())), want, "{:?}: {}", c.kind, c.what);
        if c.kind == Kind::Gmail {
            // Every path to Gmail's identifier reads it as Gmail's (this file's reading).
            assert_eq!(verdict(&raw, Some(GMAIL_NAME)), want, "{:?}, through `verdict` with Gmail's name: {}", c.kind, c.what);
            assert_eq!(
                verdict_by(&raw, known_provider("imap.gmail.com").as_ref()),
                want,
                "{:?}, through `known_provider(\"imap.gmail.com\")`: {}",
                c.kind,
                c.what
            );
        } else {
            assert_eq!(
                verdict_by(&raw, known_provider("imap.fastmail.com").as_ref()),
                want,
                "{:?}, through `known_provider(\"imap.fastmail.com\")`: {}",
                c.kind,
                c.what
            );
        }
    }
}

/// 1. Gmail's real order: its line, last of its own, right above the sender's first field.
fn real_order() -> Vec<Case> {
    let k = Kind::Gmail;
    let pass = domain(k, "real-order-pass");
    let fail = domain(k, "real-order-fail");
    vec![
        case(
            k,
            "Gmail's order: its reception lines, its one line with a DMARC pass last, then the sender's DKIM-Signature: verified",
            &pass,
            gmail_top(&pass, Some("pass"), vec![g_line(Some(dmarc(EQ, "pass", &pass)), &pass)], vec![]),
            true,
        ),
        case(
            k,
            "Gmail's order: its one line with a DMARC fail: not verified",
            &fail,
            gmail_top(&fail, Some("fail"), vec![g_line(Some(dmarc(EQ, "fail", &fail)), &fail)], vec![]),
            false,
        ),
    ]
}

/// 2. A sender's line bearing Gmail's name right under Gmail's line is not read, whatever it says.
fn senders_line_under() -> Vec<Case> {
    let k = Kind::Gmail;
    let mut out = Vec::new();
    let d = domain(k, "under-pass-gmail-fail");
    out.push(case(
        k,
        "Gmail's line fails DMARC; a sender's line with Gmail's name and a DMARC pass right under it is not read: not verified",
        &d,
        gmail_top(&d, Some("fail"), vec![g_line(Some(dmarc(EQ, "fail", &d)), &d)], vec![senders_g_line(&dmarc(EQ, "pass", &d))]),
        false,
    ));
    let d = domain(k, "under-pass-gmail-none-result");
    out.push(case(
        k,
        "Gmail's line has a DMARC result `none`; a sender's pass right under it is not read: not verified",
        &d,
        gmail_top(&d, Some("none"), vec![g_line(Some(dmarc(EQ, "none", &d)), &d)], vec![senders_g_line(&dmarc(EQ, "pass", &d))]),
        false,
    ));
    let unders: [(&str, Box<dyn Fn(&str) -> String>); 4] = [
        ("a DMARC fail", Box::new(|d: &str| senders_g_line(&dmarc(EQ, "fail", d)))),
        ("a second DMARC pass", Box::new(|d: &str| senders_g_line(&dmarc(EQ, "pass", d)))),
        ("no DMARC result", Box::new(|_: &str| senders_g_line("x-sender=none (nothing to say)"))),
        ("a line past its bound", Box::new(|d: &str| senders_long_g_line(d))),
    ];
    for (i, (what, under)) in unders.iter().enumerate() {
        let d = domain(k, &format!("under-{i}-gmail-pass"));
        out.push(case(
            k,
            &format!("Gmail's line passes DMARC; a sender's line with Gmail's name and {what} right under it is not read: verified"),
            &d,
            gmail_top(&d, Some("pass"), vec![g_line(Some(dmarc(EQ, "pass", &d)), &d)], vec![under(&d)]),
            true,
        ));
    }
    out
}

/// 3. The audit's case: Gmail's line holds no DMARC result, a sender's pass right under it.
fn audit_case() -> Vec<Case> {
    let k = Kind::Gmail;
    let mut out = Vec::new();
    let d = domain(k, "audit-one");
    out.push(case(
        k,
        "Gmail's line holds no DMARC result; a sender's line with Gmail's name and a DMARC pass right under it: not verified",
        &d,
        gmail_top(&d, None, vec![g_line(None, &d)], vec![senders_g_line(&dmarc(EQ, "pass", &d))]),
        false,
    ));
    let d = domain(k, "audit-two");
    out.push(case(
        k,
        "Gmail's line holds no DMARC result; a sender's two lines with Gmail's name, the DMARC pass in the second: not verified",
        &d,
        gmail_top(
            &d,
            None,
            vec![g_line(None, &d)],
            vec![senders_g_line("x-sender=none (nothing to say)"), senders_g_line(&dmarc(EQ, "pass", &d))],
        ),
        false,
    ));
    out
}

/// 4. Several consecutive lines under Gmail's name, in Gmail's place: only the first is read.
fn several_lines_under_gmail() -> Vec<Case> {
    let k = Kind::Gmail;
    let mut out = Vec::new();
    let plain = |n: usize| senders_g_line(&format!("x-check{n}=none (nothing to check)"));
    for n in [4usize, 8] {
        let d = domain(k, &format!("lines-{n}-pass-last"));
        let mut lines: Vec<String> = (0..n - 1).map(plain).collect();
        lines.push(senders_g_line(&dmarc(EQ, "pass", &d)));
        out.push(case(
            k,
            &format!("{n} consecutive lines under Gmail's name, the DMARC pass in the last: not verified"),
            &d,
            gmail_top(&d, Some("pass"), lines, vec![]),
            false,
        ));
    }
    let d = domain(k, "lines-4-pass-first");
    let mut lines = vec![g_line(Some(dmarc(EQ, "pass", &d)), &d)];
    lines.extend((0..3).map(plain));
    out.push(case(
        k,
        "4 consecutive lines under Gmail's name, the DMARC pass in the first: the first alone is read, verified",
        &d,
        gmail_top(&d, Some("pass"), lines, vec![]),
        true,
    ));
    let d = domain(k, "lines-2-two-results");
    out.push(case(
        k,
        "2 consecutive lines under Gmail's name, a pass in the first and a fail in the second: the first alone is read, verified",
        &d,
        gmail_top(&d, Some("pass"), vec![g_line(Some(dmarc(EQ, "pass", &d)), &d), senders_g_line(&dmarc(EQ, "fail", &d))], vec![]),
        true,
    ));
    out
}

/// 4'. The contrast: Fastmail's four lines, in its order, the pass in the last, are read as one.
fn fastmail_run() -> Vec<Case> {
    let k = Kind::Fastmail;
    let d = domain(k, "run-pass-last");
    let d2 = domain(k, "run-two-results");
    let mut two = f_four(Some(dmarc(EQ, "pass", &d2)), &d2);
    two[1] = f_line(&dmarc(EQ, "fail", &d2));
    vec![
        case(
            k,
            "Fastmail's four lines in its order, the DMARC pass in the last: read as one, verified",
            &d,
            fastmail_top(&d, f_four(Some(dmarc(EQ, "pass", &d)), &d)),
            true,
        ),
        case(
            k,
            "Fastmail's four lines, a DMARC fail in the second and a pass in the last: two results, not verified",
            &d2,
            fastmail_top(&d2, two),
            false,
        ),
    ]
}

/// 6. The spellings, as the pass and as a second result.
fn spellings() -> Vec<Case> {
    let mut out = Vec::new();
    for (i, eq) in SPELLINGS.iter().enumerate() {
        let shown = eq.replace("\r\n", "⏎").replace('\t', "⇥");
        // As the pass.
        let k = Kind::Gmail;
        let d = domain(k, &format!("spelling-{i}-pass"));
        out.push(case(
            k,
            &format!("Gmail's one line, its DMARC pass spelled `dmarc{shown}pass`: verified"),
            &d,
            gmail_top(&d, Some("pass"), vec![g_line(Some(dmarc(eq, "pass", &d)), &d)], vec![]),
            true,
        ));
        let k = Kind::Fastmail;
        let d = domain(k, &format!("spelling-{i}-pass"));
        out.push(case(
            k,
            &format!("Fastmail's four lines, the DMARC pass in the last spelled `dmarc{shown}pass`: verified"),
            &d,
            fastmail_top(&d, f_four(Some(dmarc(eq, "pass", &d)), &d)),
            true,
        ));
        // As a second result: the odd spelling a fail beside a plain pass, and a pass beside a plain fail.
        for (odd, plain) in [("fail", "pass"), ("pass", "fail")] {
            let k = Kind::Gmail;
            let d = domain(k, &format!("spelling-{i}-second-{odd}"));
            let both = format!("{};\r\n       {}", dmarc(EQ, plain, &d), dmarc(eq, odd, &d));
            out.push(case(
                k,
                &format!("Gmail's one line, `dmarc={plain}` and a second result `dmarc{shown}{odd}`: two results, not verified"),
                &d,
                gmail_top(&d, Some(plain), vec![g_line(Some(both), &d)], vec![]),
                false,
            ));
            let k = Kind::Fastmail;
            let d = domain(k, &format!("spelling-{i}-second-{odd}"));
            let mut lines = f_four(Some(dmarc(EQ, plain, &d)), &d);
            lines[1] = f_line(&dmarc(eq, odd, &d));
            out.push(case(
                k,
                &format!("Fastmail's four lines, `dmarc{shown}{odd}` in the second and `dmarc={plain}` in the last: two results, not verified"),
                &d,
                fastmail_top(&d, lines),
                false,
            ));
        }
    }
    out
}

/// 7. The two domains compared with the case of ASCII letters ignored, and only theirs.
fn domain_case() -> Vec<Case> {
    let mut out = Vec::new();
    for k in [Kind::Gmail, Kind::Fastmail] {
        let lines = |pass_domain: &str, top_domain: &str| match k {
            Kind::Gmail => gmail_top(top_domain, Some("pass"), vec![g_line(Some(dmarc(EQ, "pass", pass_domain)), top_domain)], vec![]),
            Kind::Fastmail => fastmail_top(top_domain, f_four(Some(dmarc(EQ, "pass", pass_domain)), top_domain)),
        };
        let tag = k.tag();
        // ASCII case only: verified, either way round.
        let lower = format!("ascii-case-up.{tag}.example");
        let upper = format!("ASCII-Case-Up.{}.EXAMPLE", tag.to_ascii_uppercase());
        let mut c = case(k, "the From's domain in upper case, the pass's in lower case: verified", &lower, lines(&lower, &lower), true);
        c.from = format!("Sender <News@{upper}>");
        out.push(c);
        let lower = format!("ascii-case-down.{tag}.example");
        let upper = format!("ASCII-Case-Down.{}.Example", tag.to_ascii_uppercase());
        out.push(case(k, "the From's domain in lower case, the pass's in mixed case: verified", &lower, lines(&upper, &lower), true));
        // A character some rules turn into an ASCII letter: not verified, either way round.
        for (name, odd, ascii, letters) in [("the Kelvin sign", '\u{212A}', 'k', "kiln"), ("the long s", '\u{17F}', 's', "silt")] {
            let plain = format!("{letters}.{tag}.example");
            let with_odd = plain.replacen(ascii, &odd.to_string(), 1);
            assert_ne!(plain, with_odd, "setup: the domain holds {name}");
            let mut c = case(k, &format!("the From's domain with {name} where the pass names `{ascii}`: not verified"), &plain, lines(&plain, &plain), false);
            c.from = format!("Sender <news@{with_odd}>");
            out.push(c);
            let plain2 = format!("{letters}-pass.{tag}.example");
            let with_odd2 = plain2.replacen(ascii, &odd.to_string(), 1);
            out.push(case(
                k,
                &format!("the pass names {name} where the From's domain has `{ascii}`: not verified"),
                &plain2,
                lines(&with_odd2, &plain2),
                false,
            ));
        }
    }
    out
}

fn all_cases() -> Vec<Case> {
    [real_order(), senders_line_under(), audit_case(), several_lines_under_gmail(), fastmail_run(), spellings(), domain_case()]
        .into_iter()
        .flatten()
        .collect()
}

// ---------------------------------------------------------------------------------------------
// The verdict, a function of the headers and the account's provider
// ---------------------------------------------------------------------------------------------

#[test]
fn cm24_gmail_s_one_line_in_its_real_order_decides_the_verdict() {
    check(&real_order());
}

#[test]
fn cm24_a_sender_s_line_right_under_gmail_s_is_not_read_whatever_it_says() {
    check(&senders_line_under());
}

#[test]
fn cm24_gmail_s_line_with_no_dmarc_result_and_a_sender_s_pass_under_it_is_not_verified() {
    check(&audit_case());
}

#[test]
fn cm24_several_lines_under_gmail_s_name_are_not_read_as_one() {
    check(&several_lines_under_gmail());
}

#[test]
fn cm24_fastmail_s_lines_are_still_read_as_one() {
    check(&fastmail_run());
}

/// The decision owner (2026-12-01): every identifier but Fastmail's, invented exact names included, is
/// read as one line, the topmost alone.
#[test]
fn cm24_an_invented_exact_name_reads_one_line() {
    let invented = "mx.invented-provider.example";
    let line = |body: &str| format!("Authentication-Results: {invented};\r\n       {body}");
    let four = |pass_first: bool, d: &str| -> Vec<String> {
        let mut lines: Vec<String> = (0..3).map(|n| line(&format!("x-check{n}=none (nothing to check)"))).collect();
        let pass = line(&dmarc(EQ, "pass", d));
        if pass_first {
            lines.insert(0, pass);
        } else {
            lines.push(pass);
        }
        lines
    };
    let reception = format!(
        "Received: from out.sender.example (out.sender.example [192.0.2.10])\r\n\tby {invented} with ESMTPS; Tue, 1 Dec 2026 10:00:00 +0000"
    );
    for (pass_first, want, what) in [
        (false, Verdict::NotVerified, "four contiguous lines under an invented exact name, the DMARC pass in the last: the topmost alone is read, not verified"),
        (true, Verdict::Verified, "four contiguous lines under an invented exact name, the DMARC pass in the first: the topmost alone is read, verified"),
    ] {
        let d = "invented-name.i1.example";
        let mut above = four(pass_first, d);
        above.push(reception.clone());
        let above: Vec<&str> = above.iter().map(String::as_str).collect();
        let raw = received("cm24 invented name", &format!("Sender <news@{d}>"), &above, ago(2));
        assert_eq!(verdict_by(&raw, Some(&ProviderIdentifier::Name(invented.to_string()))), want, "{what}");
        assert_eq!(verdict(&raw, Some(invented)), want, "through `verdict` with the name: {what}");
    }
}

#[test]
fn cm24_a_provider_not_known_verifies_nobody() {
    // Every case this file verifies, for either provider, verifies nobody when the account's
    // configuration names no provider.
    let verified: Vec<Case> = all_cases().into_iter().filter(|c| c.verified).collect();
    assert!(verified.iter().any(|c| c.kind == Kind::Gmail) && verified.iter().any(|c| c.kind == Kind::Fastmail), "setup: verified cases of both providers");
    for c in &verified {
        let raw = mail_of("cm24 one line provider unknown", c);
        assert_eq!(verdict_by(&raw, Some(&c.kind.id())), Verdict::Verified, "setup: {:?}: {}", c.kind, c.what);
        assert_eq!(verdict_by(&raw, None), Verdict::NotVerified, "no provider known, yet verified: {:?}: {}", c.kind, c.what);
        assert_eq!(verdict(&raw, None), Verdict::NotVerified, "no provider known (`verdict`), yet verified: {:?}: {}", c.kind, c.what);
    }
    // A server no table knows gives no provider.
    assert_eq!(known_provider("imap.invented-provider.example"), None, "setup: a server no table knows");
}

#[test]
fn cm24_a_dmarc_result_is_counted_in_every_spelling_around_its_equals_sign() {
    check(&spellings());
}

#[test]
fn cm24_the_domains_are_compared_with_the_case_of_ascii_letters_only_ignored() {
    check(&domain_case());
}

// ---------------------------------------------------------------------------------------------
// Through the fetch: a verified sender is a contact's; one not verified makes no stub
// ---------------------------------------------------------------------------------------------

fn ours(address: &str) -> bool {
    let a = address.to_ascii_lowercase();
    a.ends_with(".g1.example") || a.ends_with(".f1.example")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_through_the_fetch_only_the_verified_cases_make_a_contact() {
    let servers = Servers::start().await;
    // (marker, what, the From's address as the engine reads it, verified)
    let mut expected: Vec<(String, String, Option<String>, bool)> = Vec::new();
    for c in all_cases() {
        let (server, user) = match c.kind {
            Kind::Gmail => (&servers.one, USER_ONE),
            Kind::Fastmail => (&servers.two, USER_TWO),
        };
        // A marker no other marker contains.
        let marker = format!("cm24 one line n{:03}z", expected.len());
        let raw = mail_of(&marker, &c);
        server.deliver(user, "INBOX", &raw, ago(2));
        expected.push((marker, format!("{:?} — {}", c.kind, c.what), sender_address(&raw), c.verified));
    }
    let device = Device::new("cm24-one-line-provider", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    for (server, user, id) in [(&servers.one, USER_ONE, gmail()), (&servers.two, USER_TWO, fastmail())] {
        let Account { id: account, channel } = persona.account(server, user);
        Account { id: account, channel: channel.with_provider(id) }.sync().await;
    }

    let mut want_contacts = BTreeSet::new();
    for (marker, what, address, verified) in &expected {
        let stored = the_stored(&persona.store, marker).sender;
        if *verified {
            assert!(matches!(stored, Sender::Contact(_)), "{what}: a verified sender is not a contact's: {stored:?}");
            want_contacts.insert(address.clone().expect("setup: a verified sender has an address"));
        } else {
            assert_eq!(stored, Sender::NotVerified { address: address.clone() }, "{what}: the stored sender");
        }
    }
    let contacts: BTreeSet<String> = persona.store.contacts().into_iter().map(|c| c.address).filter(|a| ours(a)).collect();
    // The audit's spoofed domains first, by name.
    let spoofed: Vec<&String> = contacts.iter().filter(|a| a.to_ascii_lowercase().contains("audit-")).collect();
    assert!(spoofed.is_empty(), "the audit's case: a sender's pass under Gmail's line made a contact stub: {spoofed:?}");
    let extra: Vec<&String> = contacts.difference(&want_contacts).collect();
    let missing: Vec<&String> = want_contacts.difference(&contacts).collect();
    assert!(extra.is_empty(), "a sender not verified made a contact stub: {extra:?}");
    assert!(missing.is_empty(), "a verified sender made no contact stub: {missing:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm24_through_the_fetch_an_account_naming_no_provider_makes_no_contact() {
    let servers = Servers::start().await;
    let mut expected: Vec<(String, String, Option<String>)> = Vec::new();
    for c in all_cases().into_iter().filter(|c| c.verified) {
        let (server, user) = match c.kind {
            Kind::Gmail => (&servers.one, USER_ONE),
            Kind::Fastmail => (&servers.two, USER_TWO),
        };
        let marker = format!("cm24 one line unknown n{:03}z", expected.len());
        let raw = mail_of(&marker, &c);
        server.deliver(user, "INBOX", &raw, ago(2));
        expected.push((marker, format!("{:?} — {}", c.kind, c.what), sender_address(&raw)));
    }
    let device = Device::new("cm24-one-line-unknown", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    // Both accounts' configurations name no provider.
    persona.account(&servers.one, USER_ONE).sync().await;
    persona.account(&servers.two, USER_TWO).sync().await;
    for (marker, what, address) in &expected {
        assert_eq!(
            the_stored(&persona.store, marker).sender,
            Sender::NotVerified { address: address.clone() },
            "{what}: an account naming no provider verified its sender"
        );
    }
    let contacts: Vec<String> = persona.store.contacts().into_iter().map(|c| c.address).filter(|a| ours(a)).collect();
    assert!(contacts.is_empty(), "an account naming no provider made contact stubs: {contacts:?}");
}
