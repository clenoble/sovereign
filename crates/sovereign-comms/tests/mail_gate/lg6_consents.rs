//! **LG6 — What the gate keeps names its persona.** « The consents (an account's, an accepted
//! authority's) are kept under the persona that gave them, encrypted, with their date, and deleted
//! with the persona or the account. » Its test: « the consents' store read by another persona:
//! nothing ».
//!
//! Each persona opens the store with its own key, as its login gives it. « Encrypted » is held as:
//! no file the store writes holds, in clear, the server's name or the authority's name. The walk of
//! the stores by persona at the release gate (C-COMMS CM22, ch. 07) is not this test's.
//!
//! Seams used: `ConsentStore::{open, add_account, accept_authority, records, delete_account,
//! delete_persona}`, `ConsentRecord { persona, given_at, kind }`, `ConsentKind::{Account,
//! Authority}`, and the gate's question (`Gate::open`, `Refusal::NewAuthority`) to obtain an
//! accepted authority as the person would.

use sovereign_comms::gate::{ConsentKind, ConsentStore, Refusal};

use crate::support::*;

/// Persona A with an account on PINNED_HOST and, after the gate's question, an accepted
/// authority (Other) for it. Returns the setup, the account's consent and the server.
async fn a_with_account_and_accepted_authority(
    tag: &str,
) -> (Setup, sovereign_comms::gate::ConsentId, TlsServer) {
    let s = Setup::new(tag);
    let tls = TlsServer::start(s.pki.other_int.leaf_chain(PINNED_HOST), Mode::Answer).await;
    let srv = server(PINNED_HOST, tls.addr.port());
    let c = s.account_a(&srv);
    match within(10, "the question", s.gate.open(fetch(A, &c, &srv))).await {
        Err(Refusal::NewAuthority(q)) => s.store_a.accept_authority(&q).expect("accepted"),
        other => panic!("expected the new authority's question, got {:?}", other.err()),
    }
    (s, c, tls)
}

#[test]
fn lg6_an_accounts_consent_is_kept_under_its_persona_with_its_date() {
    let dir = TestDir::new("lg6-kept");
    let before = chrono::Utc::now();
    let srv = server(PINNED_HOST, 993);
    {
        let store = ConsentStore::open(dir.path(), A, KEY_A).expect("A's store");
        store.add_account(srv.clone()).expect("A's account");
    }
    // Read again from disk, by the same persona.
    let store = ConsentStore::open(dir.path(), A, KEY_A).expect("A's store again");
    let recs = store.records();
    assert_eq!(recs.len(), 1, "one consent: {recs:?}");
    let r = &recs[0];
    assert_eq!(r.persona, A);
    assert_eq!(r.kind, ConsentKind::Account { server: srv });
    let now = chrono::Utc::now();
    assert!(
        r.given_at >= before - chrono::Duration::seconds(60) && r.given_at <= now + chrono::Duration::seconds(60),
        "its date is when it was given: {:?}",
        r.given_at
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg6_another_persona_reads_nothing_of_them() {
    let (s, _c, _tls) = a_with_account_and_accepted_authority("lg6-other-persona").await;
    let kinds: Vec<_> = s.store_a.records().into_iter().map(|r| r.kind).collect();
    assert!(kinds.iter().any(|k| matches!(k, ConsentKind::Account { .. })), "the control: A has her account");
    assert!(kinds.iter().any(|k| matches!(k, ConsentKind::Authority { .. })), "the control: A has her authority");

    let b = ConsentStore::open(s.dir.path(), B, KEY_B).expect("B's store");
    assert!(b.records().is_empty(), "persona B reads persona A's consents: {:?}", b.records());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg6_they_are_kept_encrypted() {
    let (s, _c, _tls) = a_with_account_and_accepted_authority("lg6-encrypted").await;
    let files = all_files(s.dir.path());
    assert!(!files.is_empty(), "the control: the store wrote something under its directory");
    for (path, bytes) in &files {
        for clear in [PINNED_HOST, "LG Test Other"] {
            assert!(
                !contains(bytes, clear.as_bytes()),
                "{} holds « {clear} » in clear",
                path.display()
            );
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg6_they_are_deleted_with_the_account() {
    let (s, c, _tls) = a_with_account_and_accepted_authority("lg6-delete-account").await;
    // B has her own account; deleting A's touches nothing of B's.
    let b = ConsentStore::open(s.dir.path(), B, KEY_B).expect("B's store");
    b.add_account(server(PINNED_HOST, 993)).expect("B's account");

    s.store_a.delete_account(&c).expect("A deletes her account");
    assert!(s.store_a.records().is_empty(), "consents left after the account's deletion: {:?}", s.store_a.records());
    let again = ConsentStore::open(s.dir.path(), A, KEY_A).expect("A's store again");
    assert!(again.records().is_empty(), "consents read back after the account's deletion: {:?}", again.records());

    let b = ConsentStore::open(s.dir.path(), B, KEY_B).expect("B's store again");
    assert_eq!(b.records().len(), 1, "B's consent is untouched");
}

// ---------------------------------------------------------------------------------------------
// Two accounts of one persona on one server (decided 2026-11-26)
// ---------------------------------------------------------------------------------------------
//
// « The authorities kept for a server are removed with the last account of that persona on that
// server. » Deleting one of two accounts leaves the other's authority in place: its next connection
// still meets it. That the last account takes them with it, for a single account, is held above
// (`lg6_they_are_deleted_with_the_account`).

fn authorities(store: &ConsentStore) -> Vec<(String, String)> {
    store
        .records()
        .into_iter()
        .filter_map(|r| match r.kind {
            ConsentKind::Authority { host, name } => Some((host, name)),
            _ => None,
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg6_deleting_one_of_two_accounts_on_a_server_keeps_the_authority_pinned_at_its_first_connection() {
    let s = Setup::new("lg6-two-accounts-first-pin");
    let tls = TlsServer::start(s.pki.other_int.leaf_chain(OTHER_HOST), Mode::Answer).await;
    let srv = server(OTHER_HOST, tls.addr.port());
    let first = s.account_a(&srv);
    let second = s.account_a(&srv);

    // The first account's first connection pins Other for the server.
    let st = within(10, "the first connection", s.gate.open(fetch(A, &first, &srv)))
        .await
        .expect("the first connection that passes normal validation is let through");
    drop(st);
    assert_eq!(authorities(&s.store_a).len(), 1, "the control: Other pinned: {:?}", authorities(&s.store_a));

    // The account that pinned it is deleted; the other account is still on the server.
    s.store_a.delete_account(&first).expect("the first account is deleted");
    let kept = authorities(&s.store_a);
    assert!(
        kept.iter().any(|(h, n)| h == OTHER_HOST && n.contains("LG Test Other")),
        "the authority the other account still uses was deleted with the first account: {kept:?}"
    );

    // The other account's next connection meets it: a chain under another authority the system
    // trusts is asked about, not pinned as at a first connection.
    tls.set_chain(s.pki.pinned_int.leaf_chain(OTHER_HOST));
    let r = within(10, "the other account, another authority", s.gate.open(fetch(A, &second, &srv))).await;
    match r {
        Err(Refusal::NewAuthority(q)) => {
            assert!(q.expected.iter().any(|e| e.contains("LG Test Other")), "it names the authority kept: {q:?}")
        }
        Err(other) => panic!("expected the question against the authority kept, got {other:?}"),
        Ok(_) => panic!(
            "the other account's connection was taken for a first connection and pinned what it was shown: {:?}",
            authorities(&s.store_a)
        ),
    }
    settle().await;
    assert!(tls.app_data().is_empty(), "something reached the server under an authority not kept");
    assert_eq!(authorities(&s.store_a).len(), 1, "an authority was pinned again: {:?}", authorities(&s.store_a));

    // The control: the chain under the authority kept still passes for the other account.
    tls.set_chain(s.pki.other_int.leaf_chain(OTHER_HOST));
    let st = within(10, "the other account, the authority kept", s.gate.open(fetch(A, &second, &srv)))
        .await
        .unwrap_or_else(|e| panic!("the other account was refused under the authority kept: {e:?}"));
    drop(st);

    // The last account on the server takes the authority with it.
    s.store_a.delete_account(&second).expect("the last account is deleted");
    assert!(
        authorities(&s.store_a).is_empty(),
        "an authority outlived the last account on its server: {:?}",
        authorities(&s.store_a)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg6_deleting_one_of_two_accounts_on_a_listed_providers_server_keeps_the_authority_she_accepted() {
    let (s, first, tls) = a_with_account_and_accepted_authority("lg6-two-accounts-accepted").await;
    let srv = server(PINNED_HOST, tls.addr.port());
    let second = s.account_a(&srv);

    s.store_a.delete_account(&first).expect("the first account is deleted");
    assert!(
        authorities(&s.store_a).iter().any(|(h, _)| h == PINNED_HOST),
        "the authority she accepted was deleted while another account still uses the server: {:?}",
        authorities(&s.store_a)
    );

    // The server still presents the chain under Other: she is not asked again.
    let r = within(10, "the other account", s.gate.open(fetch(A, &second, &srv))).await;
    match r {
        Ok(st) => drop(st),
        Err(Refusal::NewAuthority(q)) => {
            panic!("the authority she accepted is asked about again after another account's deletion: {q:?}")
        }
        Err(other) => panic!("the other account was refused: {other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg6_two_accounts_naming_one_server_in_two_spellings_are_on_the_same_server() {
    // Where the two decisions of 2026-11-26 meet: one form of a server's name, and its authorities
    // kept until its last account goes.
    let pki = Pki::new();
    let cfg = config(&pki, any_spelling_resolver(), true);
    let s = Setup::with_config("lg6-two-spellings", pki, cfg);
    let tls = TlsServer::start(s.pki.other_int.leaf_chain(OTHER_HOST), Mode::Answer).await;
    let port = tls.addr.port();
    let plain_srv = server(OTHER_HOST, port);
    let spelled_srv = server("IMAP.Other.Test.", port);
    let plain = s.account_a(&plain_srv);
    let spelled = s.account_a(&spelled_srv);

    let st = within(10, "the first connection", s.gate.open(fetch(A, &plain, &plain_srv)))
        .await
        .expect("the first connection that passes normal validation is let through");
    drop(st);
    s.store_a.delete_account(&plain).expect("the plain-named account is deleted");
    assert!(
        authorities(&s.store_a).iter().any(|(_, n)| n.contains("LG Test Other")),
        "the authority was deleted while an account naming the same server otherwise remains: {:?}",
        authorities(&s.store_a)
    );

    tls.set_chain(s.pki.pinned_int.leaf_chain(OTHER_HOST));
    let r = within(10, "the other spelling, another authority", s.gate.open(fetch(A, &spelled, &spelled_srv))).await;
    match r {
        Err(Refusal::NewAuthority(_)) => {}
        Err(other) => panic!("expected the question against the authority kept, got {other:?}"),
        Ok(_) => panic!(
            "the remaining account's connection was taken for a first connection: {:?}",
            authorities(&s.store_a)
        ),
    }

    s.store_a.delete_account(&spelled).expect("the last account is deleted");
    assert!(authorities(&s.store_a).is_empty(), "an authority outlived the last account: {:?}", authorities(&s.store_a));
}

/// LG6 (decided 2026-11-26): « a server being its name in LG4's one form, whatever its port ».
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg6_two_accounts_on_one_servers_name_at_two_ports_are_on_the_same_server() {
    let s = Setup::new("lg6-two-ports");
    let first_tls = TlsServer::start(s.pki.other_int.leaf_chain(OTHER_HOST), Mode::Answer).await;
    let second_tls = TlsServer::start(s.pki.other_int.leaf_chain(OTHER_HOST), Mode::Answer).await;
    let first_srv = server(OTHER_HOST, first_tls.addr.port());
    let second_srv = server(OTHER_HOST, second_tls.addr.port());
    assert_ne!(first_srv.port, second_srv.port, "the control: two ports");
    let first = s.account_a(&first_srv);
    let second = s.account_a(&second_srv);

    let st = within(10, "the first connection", s.gate.open(fetch(A, &first, &first_srv)))
        .await
        .expect("the first connection that passes normal validation is let through");
    drop(st);
    s.store_a.delete_account(&first).expect("the account at the first port is deleted");
    assert!(
        authorities(&s.store_a).iter().any(|(h, n)| h == OTHER_HOST && n.contains("LG Test Other")),
        "the authority was deleted while an account on the same name at another port remains: {:?}",
        authorities(&s.store_a)
    );

    second_tls.set_chain(s.pki.pinned_int.leaf_chain(OTHER_HOST));
    let r = within(10, "the other port, another authority", s.gate.open(fetch(A, &second, &second_srv))).await;
    match r {
        Err(Refusal::NewAuthority(q)) => {
            assert!(q.expected.iter().any(|e| e.contains("LG Test Other")), "it names the authority kept: {q:?}")
        }
        Err(other) => panic!("expected the question against the authority kept, got {other:?}"),
        Ok(_) => panic!(
            "the account at the other port was taken for a first connection: {:?}",
            authorities(&s.store_a)
        ),
    }

    s.store_a.delete_account(&second).expect("the last account is deleted");
    assert!(authorities(&s.store_a).is_empty(), "an authority outlived the last account: {:?}", authorities(&s.store_a));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lg6_they_are_deleted_with_the_persona() {
    let (s, _c, _tls) = a_with_account_and_accepted_authority("lg6-delete-persona").await;
    let b = ConsentStore::open(s.dir.path(), B, KEY_B).expect("B's store");
    b.add_account(server(PINNED_HOST, 993)).expect("B's account");
    s.gate.close_session(A);
    drop(s.store_a);

    ConsentStore::delete_persona(s.dir.path(), A).expect("A's persona deleted");
    let again = ConsentStore::open(s.dir.path(), A, KEY_A).expect("A's store after her deletion");
    assert!(again.records().is_empty(), "consents read back after the persona's deletion: {:?}", again.records());

    let b = ConsentStore::open(s.dir.path(), B, KEY_B).expect("B's store again");
    assert_eq!(b.records().len(), 1, "B's consent is untouched");
}
