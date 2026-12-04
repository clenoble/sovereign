//! **CM14 — A contact is found by its address, handled as an address.**
//!
//! « A contact stub's identity is derived from its normalised address (`addr-spec`), never from a
//! display name. Normalised means the domain in lower case and the local part exactly as written:
//! nothing a provider may fold (dots, a `+` suffix, case) is folded, since a rule too wide would
//! merge two correspondents into one contact. An address field is parsed by the mail address rules
//! (display names, encoded words, groups, quoted local parts), so that a header cannot smuggle a
//! second address or pass a display name for an address. A contact is who the mail claims to be
//! from, and its address is always shown beside its name. A contact has a nature, chosen by the
//! person: a person, an organisation, or automatic (P3). »
//!
//! The engine's part: the visible `From`'s address as parsed and normalised (`sender_address`), and
//! the contact stubs the store makes of it. Contact stubs are made only for senders the provider
//! verified (CM24), so these mails carry the provider's DMARC pass and the account names the
//! provider's identifier.
//!
//! **For the inbox's tests:** « its address is always shown beside its name » (what is drawn), and
//! the nature the person chooses (her gesture, and CM15's travel).
//!
//! **A field with two addresses** (two mailboxes, a group, two `From` lines) gives no address:
//! neither is the sender, so the message is « not verified » (CM24) and makes no contact stub. It
//! follows from CM24: its verdict is for « the visible `From` address's domain », and with two
//! addresses there is no single one (DMARC itself does not apply to such a message, RFC 7489 §6.6.1).
//! A domain compared for a verdict is compared in its normalised form (lower case).

use std::collections::BTreeSet;

use sovereign_comms::mail::{sender_address, ContactIdentity, MailStore, Sender};

use crate::support::*;

fn from_field(from: &str) -> Vec<u8> {
    received("cm14 field", from, &[], ago(1))
}

#[test]
fn cm14_an_address_is_read_by_the_mail_address_rules_and_normalised() {
    let cases: &[(&str, &str)] = &[
        ("alice@example.test", "alice@example.test"),
        ("Alice Smith <alice@Example.TEST>", "alice@example.test"),
        ("\"Smith, Alice\" <alice@example.test>", "alice@example.test"),
        ("=?UTF-8?B?QWxpY2UgU21pdGg=?= <alice@example.test>", "alice@example.test"),
        ("=?ISO-8859-1?Q?Am=E9lie?= <amelie@example.test>", "amelie@example.test"),
        ("alice@example.test (Alice Smith)", "alice@example.test"),
        ("  Alice\r\n <alice@example.test>", "alice@example.test"),
        // The local part exactly as written: dots, a `+` suffix and case are not folded.
        ("Alice <Al.Ice+News@EXAMPLE.Test>", "Al.Ice+News@example.test"),
        ("<ALICE@example.test>", "ALICE@example.test"),
    ];
    for (field, want) in cases {
        assert_eq!(
            sender_address(&from_field(field)).as_deref(),
            Some(*want),
            "the From field {field:?} is not read as the address {want:?}"
        );
    }
}

#[test]
fn cm14_a_display_name_is_never_taken_for_the_address() {
    let cases: &[(&str, &str)] = &[
        ("\"alice@good.test\" <mallory@evil.test>", "mallory@evil.test"),
        ("\"Alice <alice@good.test>\" <mallory@evil.test>", "mallory@evil.test"),
        // An encoded word is a name, never an address, whatever it decodes to.
        ("=?UTF-8?Q?Alice_=3Calice=40good.test=3E?= <mallory@evil.test>", "mallory@evil.test"),
        ("=?UTF-8?B?YWxpY2VAZ29vZC50ZXN0?= <mallory@evil.test>", "mallory@evil.test"),
        ("=?UTF-8?Q?mallory=40evil.test?= <alice@good.test>", "alice@good.test"),
        // A comment is not an address either.
        ("mallory@evil.test (alice@good.test)", "mallory@evil.test"),
        ("(alice@good.test) <mallory@evil.test>", "mallory@evil.test"),
    ];
    for (field, want) in cases {
        assert_eq!(
            sender_address(&from_field(field)).as_deref(),
            Some(*want),
            "in the From field {field:?}, a display name or a comment was taken for the address"
        );
    }
}

#[test]
fn cm14_a_quoted_local_part_does_not_move_the_domain() {
    let got = sender_address(&from_field("\"alice@good.test\"@evil.test"));
    let got = got.expect("a quoted local part is an address");
    assert!(got.ends_with("@evil.test"), "a quoted local part holding an @ moved the domain: {got:?}");
    assert!(got.contains("alice@good.test"), "the quoted local part was not kept as written: {got:?}");
    let spaced = sender_address(&from_field("Alice <\"alice smith\"@Example.TEST>")).expect("a quoted local part with a space");
    assert!(spaced.ends_with("@example.test"), "{spaced:?}");
    assert!(spaced.contains("alice smith"), "{spaced:?}");
}

#[test]
fn cm14_a_field_with_two_addresses_gives_none() {
    for field in [
        "alice@good.test, mallory@evil.test",
        "Alice <alice@good.test>, Mallory <mallory@evil.test>",
        "Friends: alice@good.test, mallory@evil.test;",
        "alice@good.test,\r\n mallory@evil.test",
    ] {
        let got = sender_address(&from_field(field));
        assert_eq!(got, None, "the From field {field:?}, with two addresses, gave one of them as the sender");
    }
    // A second `From` line below the first.
    let raw = received("cm14 two from lines", "alice@good.test", &[], ago(1));
    let text = String::from_utf8(raw).unwrap().replacen("To: ", "From: mallory@evil.test\r\nTo: ", 1);
    assert_eq!(sender_address(text.as_bytes()), None, "two From lines gave one of them as the sender");
}

// ---------------------------------------------------------------------------------------------
// Contact stubs, through the engine
// ---------------------------------------------------------------------------------------------

fn verified(marker: &str, from: &str, domain: &str) -> Vec<u8> {
    received(marker, from, &[&dmarc_pass(domain)], ago(2))
}

fn contact_of(store: &MailStore, marker: &str) -> ContactIdentity {
    match the_stored(store, marker).sender {
        Sender::Contact(c) => c,
        other => panic!("{marker:?}, from a verified sender, is not a contact's: {other:?}"),
    }
}

fn address_of(store: &MailStore, c: &ContactIdentity) -> String {
    let stubs: Vec<_> = store.contacts().into_iter().filter(|s| &s.identity == c).collect();
    assert_eq!(stubs.len(), 1, "a contact identity names {} stubs", stubs.len());
    stubs[0].address.clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm14_a_contact_stub_is_derived_from_its_normalised_address_never_its_display_name() {
    let servers = Servers::start().await;
    let one = &servers.one;
    for (marker, from) in [
        ("cm14 first alice", "Alice <alice@Example.TEST>"),
        ("cm14 alice by another name", "Someone Else <alice@example.test>"),
        ("cm14 alice bare", "alice@example.test"),
        ("cm14 capital alice", "Alice <Alice@example.test>"),
        ("cm14 dotted alice", "Alice <a.lice@example.test>"),
        ("cm14 plus alice", "Alice <alice+news@example.test>"),
        ("cm14 bob named alice", "\"alice@example.test\" <bob@example.test>"),
    ] {
        one.deliver(USER_ONE, "INBOX", &verified(marker, from, "example.test"), ago(2));
    }
    let device = Device::new("cm14-stubs", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    let store = &persona.store;

    let alice = contact_of(store, "cm14 first alice");
    assert_eq!(contact_of(store, "cm14 alice by another name"), alice, "another display name made another contact");
    assert_eq!(contact_of(store, "cm14 alice bare"), alice, "no display name made another contact");
    assert_eq!(address_of(store, &alice), "alice@example.test", "the stub's address is not the normalised address");
    for (marker, address) in [
        ("cm14 capital alice", "Alice@example.test"),
        ("cm14 dotted alice", "a.lice@example.test"),
        ("cm14 plus alice", "alice+news@example.test"),
        ("cm14 bob named alice", "bob@example.test"),
    ] {
        let c = contact_of(store, marker);
        assert_ne!(c, alice, "{marker:?} ({address}) was merged into alice@example.test's contact");
        assert_eq!(address_of(store, &c), address);
    }
    let all: BTreeSet<String> = store.contacts().into_iter().map(|s| s.address).collect();
    let want: BTreeSet<String> =
        ["alice@example.test", "Alice@example.test", "a.lice@example.test", "alice+news@example.test", "bob@example.test"]
            .iter()
            .map(|s| s.to_string())
            .collect();
    assert_eq!(all, want, "the contact stubs are not one per normalised address");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm14_two_devices_derive_the_same_contact_identity() {
    let servers = Servers::start().await;
    let one = &servers.one;
    one.deliver(USER_ONE, "INBOX", &verified("cm14 on both", "Carol <carol@example.test>", "example.test"), ago(2));
    let laptop = Device::new("cm14-laptop", &servers);
    let desktop = Device::new("cm14-desktop", &servers);
    let on_laptop = laptop.persona(A, MAIL_KEY_A);
    let on_desktop = desktop.persona(A, MAIL_KEY_A);
    on_laptop.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    on_desktop.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    assert_eq!(
        contact_of(&on_laptop.store, "cm14 on both"),
        contact_of(&on_desktop.store, "cm14 on both"),
        "two devices of one persona derived two identities for one address"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm14_a_header_cannot_pass_a_display_name_or_a_second_address_for_a_contact() {
    let servers = Servers::start().await;
    let one = &servers.one;
    // The provider verified evil.test: the contact is mallory's, whatever the name claims.
    one.deliver(USER_ONE, "INBOX", &verified("cm14 named as alice", "\"alice@good.test\" <mallory@evil.test>", "evil.test"), ago(2));
    one.deliver(
        USER_ONE,
        "INBOX",
        &verified("cm14 encoded as alice", "=?UTF-8?Q?Alice_=3Calice=40good.test=3E?= <mallory@evil.test>", "evil.test"),
        ago(2),
    );
    // A second address in the field, the provider having verified the first one's domain.
    one.deliver(USER_ONE, "INBOX", &verified("cm14 two addresses", "alice@good.test, mallory@other.test", "good.test"), ago(2));
    let device = Device::new("cm14-smuggle", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    persona.account_verified_by(one, USER_ONE, PROVIDER_ONE).sync().await;
    let store = &persona.store;

    let m = contact_of(store, "cm14 named as alice");
    assert_eq!(address_of(store, &m), "mallory@evil.test", "a display name was passed for the contact's address");
    assert_eq!(contact_of(store, "cm14 encoded as alice"), m, "an encoded word was passed for the contact's address");
    // Two addresses: no sender, so not verified, though the provider passed DMARC for the first's
    // domain; and no contact stub of either.
    assert_eq!(
        the_stored(store, "cm14 two addresses").sender,
        Sender::NotVerified { address: None },
        "a From field with two addresses was given a sender"
    );
    let addresses: BTreeSet<String> = store.contacts().into_iter().map(|s| s.address).collect();
    assert_eq!(
        addresses,
        BTreeSet::from(["mallory@evil.test".to_string()]),
        "a From field with two addresses made a contact stub"
    );
}

#[test]
fn cm14_a_field_with_two_addresses_is_not_verified() {
    let raw = received(
        "cm14 two verdict",
        "alice@good.test, mallory@other.test",
        &["Authentication-Results: mx.one.test; dkim=pass header.d=good.test; dmarc=pass header.from=good.test"],
        ago(1),
    );
    assert_eq!(
        sovereign_comms::mail::verdict(&raw, Some(PROVIDER_ONE)),
        sovereign_comms::mail::Verdict::NotVerified,
        "a From field with two addresses was verified"
    );
}
