//! **LG4 — TLS from the first byte; the provider's authority pinned, on top of normal validation;
//! the credential last.** Held at a local TLS server whose certificates the test makes (rcgen),
//! with the test's roots standing for the system's (`Roots::Only`) and a test provider pinned to a
//! set of two roots, A1 and A2.
//!
//! - « Implicit TLS only (IMAP on port 993): no plain connection, and no upgrade of a plain one in
//!   place. » The first byte the gate sends is a TLS record; the plain IMAP port is refused.
//! - « Normal validation first: the server's certificate chain is checked against the system's
//!   trusted roots and the server's name. » An untrusted root, or another name, is refused, and no
//!   question is raised, even when the pinned set would have let it pass.
//! - « Then the pin, as a second validation whose only trust anchors are the roots pinned for that
//!   provider, so that the answer does not depend on the path a library builds through a
//!   cross-sign. » A chain the system trusts only through a cross-sign of a pinned root passes; a
//!   pinned root appended to a chain it does not sign does not.
//! - « The credential leaves last, only after both validations pass. » No stream before both pass,
//!   and the server receives nothing; once they pass, what the engine writes reaches it.
//! - « A chain that ends outside the pinned set blocks the connection. The person is told […]
//!   which server, which authority it presented, and which was expected. She can accept the new
//!   authority for that provider, a consent kept under her persona (LG6), or refuse. Nothing is
//!   fetched until she answers. »
//! - « An account on another provider is pinned at its first connection to the authority its chain
//!   presents, after that connection passes normal validation. The account's form names, in words,
//!   the authority it pins. »
//! - « Each pinned root is held by its SHA-256 fingerprint, so that a root swapped for another of
//!   the same name fails »; its test: « the shipped sets equal to LG4's table, root by root, by
//!   fingerprint ». The table's nine fingerprints are copied here from the spec (ch. 02, LG4, read by
//!   the spec's author from `pki.goog/roots.pem` and `letsencrypt.org/certificates` on 2026-11-26),
//!   never from a bundle: Gmail's five (GTS Root R1 to R4, GlobalSign R4), Fastmail's four (ISRG
//!   Root X1, X2, YR, YE). A root added to an authority's list is added to the spec's table and here.
//!   The pin being « never an intermediate […] and never a single root » is read from the
//!   certificates themselves.
//!
//! Seams used: `Gate::{new, open_session, close_session, open}`, `GateStream`, `GateConfig` and
//! `GateConfig::builtin`, `Roots`, `PinnedProvider`, `Refusal::{Tls, NewAuthority, PlainPort}`,
//! `AuthorityQuestion { server, presented, expected }`, `ConsentStore::{open, add_account,
//! accept_authority, records}`, `ConsentRecord`, `ConsentKind::Authority`.
//!
//! **Guessed:** the authority the question names is the presented chain's root (its name or its
//! organisation; the tests' authorities carry their authority's words in both, so either reads).
//!
//! **Not held here:** the dialog itself (its title, description, buttons « Accept the new
//! authority » and « Refuse », the focus starting on « Refuse », its keys). The shell has no such
//! dialog yet; it is for the shell's lot with the inbox, whose tests reach it through the
//! accessibility tree. What the dialog says comes from `AuthorityQuestion`, held here.

use std::collections::BTreeSet;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use x509_parser::prelude::*;

use sovereign_comms::gate::{
    AuthorityQuestion, ConsentKind, ConsentStore, GateConfig, PinnedProvider, Refusal, Roots,
};

use crate::support::*;

/// Reads the greeting, writes a login with the credential, and waits for the server to have it.
async fn credential_reaches<S: AsyncRead + AsyncWrite + Unpin>(stream: &mut S, tls: &TlsServer) {
    let mut buf = vec![0u8; GREETING.len()];
    within(5, "the greeting", stream.read_exact(&mut buf)).await.expect("the greeting is read");
    assert_eq!(buf, GREETING);
    let login = format!("a1 LOGIN person@example.test {CREDENTIAL}\r\n");
    within(5, "writing the login", stream.write_all(login.as_bytes())).await.expect("written");
    within(5, "flushing the login", stream.flush()).await.expect("flushed");
    within(5, "the server receiving the credential", async {
        while !contains(&tls.app_data(), CREDENTIAL.as_bytes()) {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await;
}

fn question<T>(r: Result<T, Refusal>, what: &str) -> AuthorityQuestion {
    match r {
        Err(Refusal::NewAuthority(q)) => q,
        Err(other) => panic!("{what}: expected the new authority's question, got {other:?}"),
        Ok(_) => panic!("{what}: expected the new authority's question, the request was let through"),
    }
}

fn authority_records(store: &ConsentStore, host: &str) -> Vec<String> {
    store
        .records()
        .into_iter()
        .filter_map(|r| match r.kind {
            ConsentKind::Authority { host: h, name } if h == host => Some(name),
            _ => None,
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Both validations pass
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg4_a_chain_ending_in_the_pinned_set_passes_and_the_credential_goes_after() {
    let s = Setup::new("lg4-pinned-passes");
    // Under A1, then under A2: the set, not one root.
    for chain in [s.pki.pinned_int.leaf_chain(PINNED_HOST), s.pki.pinned_int2.leaf_chain(PINNED_HOST)] {
        let tls = TlsServer::start(chain, Mode::Answer).await;
        let srv = server(PINNED_HOST, tls.addr.port());
        let c = s.account_a(&srv);
        let mut stream = within(10, "a pinned chain", s.gate.open(fetch(A, &c, &srv)))
            .await
            .expect("a chain ending in the pinned set passes");
        assert!(tls.app_data().is_empty(), "nothing reached the server before the engine wrote");
        credential_reaches(&mut stream, &tls).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg4_the_pin_does_not_depend_on_the_path_through_a_cross_sign() {
    // The system trusts A1 and Other, not A2. The server presents [leaf, issuing CA under A2,
    // A2 cross-signed by Other]: normal validation reaches Other through the cross-sign; the pin,
    // anchored on {A1, A2} only, finds A2 as the issuing CA's issuer. As Gmail's chain, whose root
    // GTS Root R4 is cross-signed by GlobalSign Root CA.
    let pki = Pki::new();
    let mut cfg = config(&pki, loopback_resolver(), true);
    cfg.normal_roots = Roots::Only(vec![pki.a1.der(), pki.other.der()]);
    let mut chain = pki.pinned_int2.leaf_chain(PINNED_HOST);
    chain.certs.push(pki.a2.cross_signed_by(&pki.other));
    let s = Setup::with_config("lg4-cross-sign", pki, cfg);

    let tls = TlsServer::start(chain, Mode::Answer).await;
    let srv = server(PINNED_HOST, tls.addr.port());
    let c = s.account_a(&srv);
    let r = within(10, "a chain through a cross-sign", s.gate.open(fetch(A, &c, &srv))).await;
    let mut stream = match r {
        Ok(st) => st,
        Err(e) => panic!("a chain whose issuing CA is under a pinned root was refused: {e:?}"),
    };
    credential_reaches(&mut stream, &tls).await;
}

// ---------------------------------------------------------------------------------------------
// The pin fails: the question, and nothing fetched
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg4_a_chain_ending_outside_the_pinned_set_is_blocked_and_the_question_names_server_presented_and_expected() {
    let s = Setup::new("lg4-outside");
    let tls = TlsServer::start(s.pki.other_int.leaf_chain(PINNED_HOST), Mode::Answer).await;
    let srv = server(PINNED_HOST, tls.addr.port());
    let c = s.account_a(&srv);

    let q = question(
        within(10, "a chain outside the set", s.gate.open(fetch(A, &c, &srv))).await,
        "a chain the system trusts, ending outside the pinned set",
    );
    assert!(q.server.contains(PINNED_HOST), "the question names the server: {q:?}");
    assert!(q.presented.contains("LG Test Other"), "the question names the authority presented: {q:?}");
    assert!(
        q.expected.iter().any(|e| e.contains("LG Test Pinned")),
        "the question names the authority expected: {q:?}"
    );
    settle().await;
    assert!(tls.app_data().is_empty(), "something reached the server before both validations passed");
    assert!(authority_records(&s.store_a, PINNED_HOST).is_empty(), "nothing is accepted before she answers");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg4_a_pinned_root_appended_to_a_chain_it_does_not_sign_does_not_pass() {
    // [leaf, issuing CA under Other, A1]: the last certificate is a pinned root, but it signs
    // nothing in the chain. Checking « the chain ends at » by the last certificate would pass it.
    let s = Setup::new("lg4-appended-root");
    let mut chain = s.pki.other_int.leaf_chain(PINNED_HOST);
    chain.certs.push(s.pki.a1.der());
    let tls = TlsServer::start(chain, Mode::Answer).await;
    let srv = server(PINNED_HOST, tls.addr.port());
    let c = s.account_a(&srv);

    let r = within(10, "a chain with an appended pinned root", s.gate.open(fetch(A, &c, &srv))).await;
    assert!(
        matches!(r, Err(Refusal::NewAuthority(_))),
        "a chain issued under Other passed the pin because a pinned root was appended: {:?}",
        r.as_ref().err()
    );
    settle().await;
    assert!(tls.app_data().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg4_refusing_the_new_authority_leaves_nothing_fetched() {
    let s = Setup::new("lg4-refuse");
    let tls = TlsServer::start(s.pki.other_int.leaf_chain(PINNED_HOST), Mode::Answer).await;
    let srv = server(PINNED_HOST, tls.addr.port());
    let c = s.account_a(&srv);

    // She refuses (she does not accept): every later request is blocked the same way.
    for attempt in 0..2 {
        let r = within(10, "a request after the question", s.gate.open(fetch(A, &c, &srv))).await;
        let _ = question(r, &format!("attempt {attempt}, not accepted"));
    }
    settle().await;
    assert!(tls.app_data().is_empty(), "something was fetched while she had not accepted");
    assert!(authority_records(&s.store_a, PINNED_HOST).is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg4_accepting_the_new_authority_is_a_consent_kept_under_her_persona() {
    let s = Setup::new("lg4-accept");
    let tls = TlsServer::start(s.pki.other_int.leaf_chain(PINNED_HOST), Mode::Answer).await;
    let srv = server(PINNED_HOST, tls.addr.port());
    let c = s.account_a(&srv);
    let before = chrono::Utc::now();

    let q = question(within(10, "the first request", s.gate.open(fetch(A, &c, &srv))).await, "first request");
    s.store_a.accept_authority(&q).expect("she accepts the new authority");

    // Kept under A, dated, naming the authority.
    let rec = s
        .store_a
        .records()
        .into_iter()
        .find(|r| matches!(&r.kind, ConsentKind::Authority { host, .. } if host == PINNED_HOST))
        .expect("the accepted authority is kept as a consent");
    assert_eq!(rec.persona, A);
    assert!(rec.given_at >= before - chrono::Duration::seconds(60), "its date: {:?}", rec.given_at);
    match &rec.kind {
        ConsentKind::Authority { name, .. } => assert!(name.contains("LG Test Other"), "it names the authority: {name}"),
        _ => unreachable!(),
    }

    // Now the request passes, and the credential goes after.
    let mut stream = within(10, "after accepting", s.gate.open(fetch(A, &c, &srv)))
        .await
        .expect("after she accepts, the request passes");
    credential_reaches(&mut stream, &tls).await;
    drop(stream);

    // Her acceptance is hers: persona B, on the same server, is asked again.
    s.gate.close_session(A);
    let store_b = ConsentStore::open(s.dir.path(), B, KEY_B).expect("B's store");
    s.gate.open_session(store_b.clone(), std::sync::Arc::new(RecordingLog::default()));
    let cb = store_b.add_account(srv.clone()).expect("B's account");
    let r = within(10, "persona B on the same server", s.gate.open(fetch(B, &cb, &srv))).await;
    assert!(
        matches!(r, Err(Refusal::NewAuthority(_))),
        "persona A's accepted authority served persona B: {:?}",
        r.as_ref().err()
    );
}

// ---------------------------------------------------------------------------------------------
// Normal validation first
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg4_normal_validation_comes_first_even_when_the_pin_would_pass() {
    // The pinned set holds the Untrusted root too; the system does not trust it. Normal validation
    // refuses the chain, and no question is raised.
    let pki = Pki::new();
    let mut cfg = config(&pki, loopback_resolver(), true);
    cfg.pinned = vec![PinnedProvider {
        hosts: vec![PINNED_HOST.to_string()],
        roots: vec![pki.a1.der(), pki.a2.der(), pki.untrusted.der()],
    }];
    let chain = pki.untrusted_int.leaf_chain(PINNED_HOST);
    let s = Setup::with_config("lg4-normal-first", pki, cfg);

    let tls = TlsServer::start(chain, Mode::Answer).await;
    let srv = server(PINNED_HOST, tls.addr.port());
    let c = s.account_a(&srv);
    let r = within(10, "a chain the system does not trust", s.gate.open(fetch(A, &c, &srv))).await;
    assert!(matches!(r, Err(Refusal::Tls(_))), "expected a refusal by normal validation, got {:?}", r.as_ref().err());
    settle().await;
    assert!(tls.app_data().is_empty());
    assert!(authority_records(&s.store_a, PINNED_HOST).is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg4_normal_validation_checks_the_servers_name() {
    let s = Setup::new("lg4-name");
    // A certificate under A1 (pinned and trusted), for another name.
    let tls = TlsServer::start(s.pki.pinned_int.leaf_chain(ELSEWHERE_HOST), Mode::Answer).await;
    let srv = server(PINNED_HOST, tls.addr.port());
    let c = s.account_a(&srv);
    let r = within(10, "a certificate for another name", s.gate.open(fetch(A, &c, &srv))).await;
    assert!(matches!(r, Err(Refusal::Tls(_))), "expected a refusal by normal validation, got {:?}", r.as_ref().err());
    settle().await;
    assert!(tls.app_data().is_empty());
}

// ---------------------------------------------------------------------------------------------
// Another provider: pinned at its first connection
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg4_a_provider_not_in_the_list_is_pinned_at_its_first_connection_after_normal_validation() {
    let s = Setup::new("lg4-first-connection");
    // First, a chain the system does not trust: refused, and nothing pinned.
    let tls = TlsServer::start(s.pki.untrusted_int.leaf_chain(OTHER_HOST), Mode::Answer).await;
    let srv = server(OTHER_HOST, tls.addr.port());
    let c = s.account_a(&srv);
    let r = within(10, "an untrusted first connection", s.gate.open(fetch(A, &c, &srv))).await;
    assert!(matches!(r, Err(Refusal::Tls(_))), "expected a refusal by normal validation, got {:?}", r.as_ref().err());
    assert!(authority_records(&s.store_a, OTHER_HOST).is_empty(), "a chain that failed normal validation pinned nothing");

    // Then a chain under Other: it passes, and Other is pinned for that server, by name.
    tls.set_chain(s.pki.other_int.leaf_chain(OTHER_HOST));
    let mut stream = within(10, "the first valid connection", s.gate.open(fetch(A, &c, &srv)))
        .await
        .expect("the first connection that passes normal validation is let through");
    credential_reaches(&mut stream, &tls).await;
    drop(stream);
    let pinned = authority_records(&s.store_a, OTHER_HOST);
    assert!(
        pinned.iter().any(|n| n.contains("LG Test Other")),
        "the authority pinned at the first connection is named: {pinned:?}"
    );

    // Later, a chain under another authority the system trusts: blocked, and the question asked.
    tls.set_chain(s.pki.pinned_int.leaf_chain(OTHER_HOST));
    let before = tls.app_data().len();
    let q = question(within(10, "a later chain", s.gate.open(fetch(A, &c, &srv))).await, "a later chain under A1");
    assert!(q.presented.contains("LG Test Pinned"), "{q:?}");
    assert!(q.expected.iter().any(|e| e.contains("LG Test Other")), "{q:?}");
    settle().await;
    assert_eq!(tls.app_data().len(), before, "nothing more reached the server");
}

// ---------------------------------------------------------------------------------------------
// TLS from the first byte; the plain port
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg4_tls_from_the_first_byte() {
    let s = Setup::new("lg4-first-byte");
    let raw = RawListener::start(false).await;
    let srv = server(PINNED_HOST, raw.addr.port());
    let c = s.account_a(&srv);
    let r = within(10, "a server that speaks no TLS", s.gate.open(fetch(A, &c, &srv))).await;
    assert!(r.is_err(), "a server that speaks no TLS was let through");
    settle().await;
    let first = raw.first_bytes();
    assert_eq!(raw.conns(), 1, "the control: the gate did connect");
    assert!(
        first.len() >= 2 && first[0] == 0x16 && first[1] == 0x03,
        "the first bytes sent are not a TLS handshake record: {:?}",
        &first[..first.len().min(16)]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg4_the_plain_imap_port_is_refused() {
    let s = Setup::new("lg4-plain-port");
    let listener = RawListener::try_on_port(143).await;
    let srv = server(PINNED_HOST, 143);
    // The store may already refuse an account on the plain port; that is a refusal too.
    if let Ok(c) = s.store_a.add_account(srv.clone()) {
        let r = within(10, "the plain IMAP port", s.gate.open(fetch(A, &c, &srv))).await;
        assert!(matches!(r, Err(Refusal::PlainPort(143))), "expected the plain port refused, got {:?}", r.as_ref().err());
    }
    if let Some(l) = listener {
        settle().await;
        assert_eq!(l.conns(), 0, "the listener on the plain port saw a connection");
    }
}

// ---------------------------------------------------------------------------------------------
// The shipped configuration
// ---------------------------------------------------------------------------------------------

/// LG4's table (ch. 02), copied from the spec: each pinned root's SHA-256 fingerprint, uppercase hex.
const GMAIL_ROOTS: &[(&str, &str)] = &[
    ("GTS Root R1", "D947432ABDE7B7FA90FC2E6B59101B1280E0E1C7E4E40FA3C6887FFF57A7F4CF"),
    ("GTS Root R2", "8D25CD97229DBF70356BDA4EB3CC734031E24CF00FAFCFD32DC76EB5841C7EA8"),
    ("GTS Root R3", "34D8A73EE208D9BCDB0D956520934B4E40E69482596E8B6F73C8426B010A6F48"),
    ("GTS Root R4", "349DFA4058C5E263123B398AE795573C4E1313C83FE68F93556CD5E8031B3C7D"),
    ("GlobalSign R4 (ECC Root CA - R4)", "B085D70B964F191A73E4AF0D54AE7A0E07AAFDAF9B71DD0862138AB7325A24A2"),
];
const FASTMAIL_ROOTS: &[(&str, &str)] = &[
    ("ISRG Root X1", "96BCEC06264976F37460779ACF28C5A7CFE8A3C0AAE11A8FFCEE05C0BDDF08C6"),
    ("ISRG Root X2", "69729B8E15A86EFC177A57AFB7171DFC64ADD28C2FCA8CF1507E34453CCB1470"),
    ("ISRG Root YR", "E57B7E6F150C419102E8D5C055729FF967B9D1A829BF00CEC89CA604EBF4A86F"),
    ("ISRG Root YE", "E14FFCAD5B0025731006CAA43A121A22D8E9700F4FB9CF852F02A708AA5D5666"),
];

fn fingerprint(der: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(der).iter().map(|b| format!("{b:02X}")).collect()
}

fn provider<'a>(cfg: &'a GateConfig, host: &str) -> &'a PinnedProvider {
    cfg.pinned
        .iter()
        .find(|p| p.hosts.iter().any(|h| h == host))
        .unwrap_or_else(|| panic!("the shipped list pins {host}"))
}

/// The provider's shipped set equals the table, root by root: none missing, none added.
fn holds_the_table(cfg: &GateConfig, host: &str, table: &[(&str, &str)]) {
    let shipped: BTreeSet<String> = provider(cfg, host).roots.iter().map(|d| fingerprint(d)).collect();
    let expected: BTreeSet<String> = table.iter().map(|(_, f)| f.to_string()).collect();
    for (name, f) in table {
        assert!(shipped.contains(*f), "{host}: the shipped set lacks {name} ({f})");
    }
    if let Some(f) = shipped.difference(&expected).next() {
        panic!("{host}: the shipped set holds a root not in LG4's table ({f})");
    }
    assert_eq!(provider(cfg, host).roots.len(), table.len(), "{host}: a root shipped twice");
}

#[test]
fn lg4_the_shipped_sets_equal_the_table_root_by_root_by_fingerprint() {
    let cfg = GateConfig::builtin();
    holds_the_table(&cfg, "imap.gmail.com", GMAIL_ROOTS);
    holds_the_table(&cfg, "imap.fastmail.com", FASTMAIL_ROOTS);
}

#[test]
fn lg4_every_shipped_pin_is_a_set_of_roots_never_an_intermediate_never_a_single_root() {
    let cfg = GateConfig::builtin();
    for p in &cfg.pinned {
        assert!(p.roots.len() >= 2, "a provider pinned to a single root: {:?}", p.hosts);
        for der in &p.roots {
            let (_, cert) = parse_x509_certificate(der).expect("a pinned root parses as X.509");
            // A root names itself as its issuer; an intermediate and a cross-sign do not.
            assert!(
                cert.subject().as_raw() == cert.issuer().as_raw() && cert.is_ca(),
                "a pinned certificate that is not a root: {} ({:?})",
                cert.subject(),
                p.hosts
            );
        }
    }
}

#[test]
fn lg4_the_shipped_configuration_validates_against_the_system_and_has_no_test_allowance() {
    let cfg = GateConfig::builtin();
    assert!(matches!(cfg.normal_roots, Roots::System), "normal validation is against the system's roots");
    assert!(!cfg.allow_loopback_for_tests, "the shipped configuration lets loopback through");
}

// ---------------------------------------------------------------------------------------------
// A server's name is read in one form: lowercase, without a final dot (decided 2026-11-26)
// ---------------------------------------------------------------------------------------------
//
// « One form (lowercase, no final dot), used for the consent's match, the list of providers, the
// authorities kept and the name given to TLS. » Two spellings of one server are one server: a
// listed provider written with a final dot, or in capitals, is still the listed provider, and is
// never pinned on first sight as if it were another.
//
// The names are answered by a resolver that reads them as the name system does (capitals and a
// final dot are the same name), so that a refusal here is the gate's, not the test's resolver's.
// The certificates are issued for the plain name, as a provider's are.

/// The spellings of a test name that are the same name: with a final dot, in capitals, both.
fn other_spellings(host: &str) -> [String; 3] {
    [format!("{host}."), host.to_ascii_uppercase(), format!("{}.", host.to_ascii_uppercase())]
}

/// Every authority record the store keeps, whatever its host: (host, name).
fn all_authority_records(store: &ConsentStore) -> Vec<(String, String)> {
    store
        .records()
        .into_iter()
        .filter_map(|r| match r.kind {
            ConsentKind::Authority { host, name } => Some((host, name)),
            _ => None,
        })
        .collect()
}

/// The gate with the tests' authorities, A's session open, and names answered in any spelling.
fn setup_any_spelling(tag: &str) -> Setup {
    let pki = Pki::new();
    let cfg = config(&pki, any_spelling_resolver(), true);
    Setup::with_config(tag, pki, cfg)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg4_a_listed_providers_name_with_a_final_dot_or_in_capitals_meets_the_same_pinned_set() {
    let s = setup_any_spelling("lg4-one-form-pinned-set");
    for spelling in other_spellings(PINNED_HOST) {
        // A chain the system trusts, ending outside the pinned set: the listed provider's question,
        // not a first connection that pins what it is shown.
        let tls = TlsServer::start(s.pki.other_int.leaf_chain(PINNED_HOST), Mode::Answer).await;
        let srv = server(&spelling, tls.addr.port());
        let c = s.account_a(&srv);
        let r = within(10, "a chain outside the set, the name spelled otherwise", s.gate.open(fetch(A, &c, &srv))).await;
        let q = match r {
            Err(Refusal::NewAuthority(q)) => q,
            Err(other) => panic!(
                "« {spelling} »: expected the listed provider's question for a chain outside its pinned set, got {other:?}"
            ),
            Ok(_) => panic!(
                "« {spelling} » was let through with a chain outside the pinned set: \
                 treated as a provider not in the list and pinned at its first connection; records: {:?}",
                all_authority_records(&s.store_a)
            ),
        };
        assert!(
            q.expected.iter().any(|e| e.contains("LG Test Pinned")),
            "« {spelling} »: the question names the listed provider's pinned set as expected: {q:?}"
        );
        settle().await;
        assert!(tls.app_data().is_empty(), "« {spelling} »: something reached the server before both validations passed");
        assert!(
            all_authority_records(&s.store_a).is_empty(),
            "« {spelling} »: an authority was kept without her answer: {:?}",
            all_authority_records(&s.store_a)
        );

        // The control: a chain ending in the pinned set passes under that spelling, and the
        // credential goes after. Nothing is pinned for a listed provider.
        tls.set_chain(s.pki.pinned_int2.leaf_chain(PINNED_HOST));
        let mut stream = within(10, "a pinned chain, the name spelled otherwise", s.gate.open(fetch(A, &c, &srv)))
            .await
            .unwrap_or_else(|e| panic!("« {spelling} »: a chain ending in the pinned set was refused: {e:?}"));
        credential_reaches(&mut stream, &tls).await;
        drop(stream);
        assert!(
            all_authority_records(&s.store_a).is_empty(),
            "« {spelling} »: an authority was pinned for a listed provider: {:?}",
            all_authority_records(&s.store_a)
        );
    }
}

/// The name given to TLS is the one form: the server name the client hello carries (SNI), read
/// byte for byte as sent, is lowercase and has no final dot, whatever the account's spelling.
/// (The TLS library drops a final dot from SNI by itself, so the capitals are what tell here.)
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg4_the_name_given_to_tls_is_the_one_form_of_the_servers_name() {
    let s = setup_any_spelling("lg4-one-form-sni");
    let spellings: Vec<String> =
        std::iter::once(PINNED_HOST.to_string()).chain(other_spellings(PINNED_HOST)).collect();
    for spelling in spellings {
        let tls = TlsServer::start(s.pki.pinned_int.leaf_chain(PINNED_HOST), Mode::Answer).await;
        let srv = server(&spelling, tls.addr.port());
        let c = s.account_a(&srv);
        let st = within(10, "a pinned chain", s.gate.open(fetch(A, &c, &srv)))
            .await
            .unwrap_or_else(|e| panic!("« {spelling} »: a chain ending in the pinned set was refused: {e:?}"));
        drop(st);
        let sent = tls.sni();
        assert_eq!(sent.len(), 1, "« {spelling} »: the control: the server read one client hello's name: {sent:?}");
        assert_eq!(
            sent[0], PINNED_HOST,
            "« {spelling} »: the name given to TLS is « {} », not the one form",
            sent[0]
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg4_a_consent_given_for_one_spelling_of_a_servers_name_covers_the_others() {
    let s = setup_any_spelling("lg4-one-form-consent");
    let tls = TlsServer::start(s.pki.pinned_int.leaf_chain(PINNED_HOST), Mode::Answer).await;
    let port = tls.addr.port();

    // Given for the plain name: requests naming the server in another spelling are covered.
    let plain = s.account_a(&server(PINNED_HOST, port));
    for spelling in other_spellings(PINNED_HOST) {
        let srv = server(&spelling, port);
        let r = within(10, "the plain name's consent, another spelling", s.gate.open(fetch(A, &plain, &srv))).await;
        if let Err(e) = r {
            panic!("the consent given for « {PINNED_HOST} » does not cover « {spelling} »: {e:?}");
        }
    }

    // Given for a spelled-otherwise name: the plain name is covered.
    let spelled = s.account_a(&server("IMAP.Pinned.Test.", port));
    let r = within(10, "a spelled-otherwise consent, the plain name", s.gate.open(fetch(A, &spelled, &server(PINNED_HOST, port)))).await;
    if let Err(e) = r {
        panic!("the consent given for « IMAP.Pinned.Test. » does not cover « {PINNED_HOST} »: {e:?}");
    }

    // The control: one form is not every name. The plain name's consent does not cover another server.
    let r = within(10, "another server", s.gate.open(fetch(A, &plain, &server(ELSEWHERE_HOST, port)))).await;
    assert!(
        matches!(r, Err(Refusal::ConsentNotGiven)),
        "the consent given for « {PINNED_HOST} » covered « {ELSEWHERE_HOST} »: {:?}",
        r.as_ref().err()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg4_the_authorities_kept_for_a_server_are_kept_and_found_under_one_form_of_its_name() {
    let s = setup_any_spelling("lg4-one-form-authorities");
    let tls = TlsServer::start(s.pki.other_int.leaf_chain(OTHER_HOST), Mode::Answer).await;
    let port = tls.addr.port();

    // A provider not in the list, its first connection under the plain name: Other is pinned.
    let plain = s.account_a(&server(OTHER_HOST, port));
    let st = within(10, "the first connection", s.gate.open(fetch(A, &plain, &server(OTHER_HOST, port))))
        .await
        .expect("the first connection that passes normal validation is let through");
    drop(st);
    let kept = all_authority_records(&s.store_a);
    assert_eq!(kept.len(), 1, "the control: one authority pinned at the first connection: {kept:?}");

    // An account naming the same server with a final dot and in capitals: its connection is not a
    // first connection. A chain under another authority the system trusts is asked about, against
    // the authority already kept, and nothing is pinned a second time.
    let spelled_srv = server("IMAP.Other.Test.", port);
    let spelled = s.account_a(&spelled_srv);
    tls.set_chain(s.pki.pinned_int.leaf_chain(OTHER_HOST));
    let r = within(10, "the same server, spelled otherwise", s.gate.open(fetch(A, &spelled, &spelled_srv))).await;
    let q = match r {
        Err(Refusal::NewAuthority(q)) => q,
        Err(other) => panic!("expected the question against the authority kept, got {other:?}"),
        Ok(_) => panic!(
            "« IMAP.Other.Test. » was let through with another authority: taken for a first connection \
             and pinned again; records: {:?}",
            all_authority_records(&s.store_a)
        ),
    };
    assert!(q.expected.iter().any(|e| e.contains("LG Test Other")), "it names the authority kept: {q:?}");
    let kept = all_authority_records(&s.store_a);
    assert_eq!(kept.len(), 1, "a second authority record appeared for the same server: {kept:?}");

    // She accepts the question raised under that spelling: it is kept under the one form, and
    // the plain name's request meets it.
    s.store_a.accept_authority(&q).expect("she accepts the new authority");
    let st = within(10, "the plain name, after her acceptance", s.gate.open(fetch(A, &plain, &server(OTHER_HOST, port))))
        .await
        .unwrap_or_else(|e| panic!("the authority accepted under « IMAP.Other.Test. » does not serve « {OTHER_HOST} »: {e:?}"));
    drop(st);

    // Every authority kept for the server names it in the one form.
    for (host, name) in all_authority_records(&s.store_a) {
        assert_eq!(host, OTHER_HOST, "the authority « {name} » is kept under « {host} », not the one form");
    }
}
