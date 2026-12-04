//! **CM21 — The password, as the person chooses.**
//!
//! « (the project owner, 2026-11-13: « Au choix de l'utilisateur », P17b's pattern): an app password
//! per device, which stays on it and can be revoked at the provider, or one password kept
//! account-wide, encrypted, which travels by device sync. The account-wide password is a record of the
//! personal-data vault (ch. 09), which travels; the per-device one is kept in the device's own
//! encrypted store, under its persona, and never synced. Neither is ever in a configuration file or in
//! a log. » (spec ch. 13, C-COMMS, as of v2.0.195)
//!
//! **The two choices, and nothing else:** `PerDevice` (an app password for this device, which stays
//! on it) and `AccountWide` (one password, encrypted, that travels by device sync). The contract
//! names no third choice.
//!
//! **How device sync is stood for:** the personal-data vault's records live in the persona's graph
//! store, which device sync carries (ch. 09: « PII records and share records are among the synced
//! tables »). Two devices given one graph store share what travels; each keeps its own data
//! directory (where the device's own encrypted store is), which does not travel. So:
//! - a password kept for this device is found on it, also after its stores are opened again, and is
//!   not found by the other device; and keeping it writes nothing to the store that travels, not even
//!   a record marked deleted (a record written there has travelled);
//! - kept under its persona: the other persona on the same device does not find it, with its own
//!   graph store or given hers; in the device's encrypted store: never in clear on disk (below);
//! - each device's own app password is its own: the second does not replace the first;
//! - a password kept account-wide is found by the other device, through the store that travels, in a
//!   vault record (`PiiRecord` of kind `Password`, a stored secret, ch. 09), and no field of any
//!   record there holds it in clear;
//! - changing the choice moves the password: from account-wide to this device, the other device no
//!   longer finds it; back to account-wide, it finds the new one;
//! - « never in a configuration file, and never in a log »: the accounts' configuration (CM20) has no
//!   field for it; no file under either device's data directory holds it in clear (as written, in
//!   UTF-16, in hexadecimal or in base64), nor the store that travels, nor anything the engine
//!   traces while the password is kept, read and used to log in.
//!
//! **Not held:** « can be revoked at the provider », which is the provider's; the account form where
//! she chooses (the UI lot); what becomes of the account-wide password when the account is deleted on
//! one device (a question to the project owner, 2026-11-27).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use sovereign_comms::channels::email::EmailChannel;
use sovereign_comms::gate::Server;
use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailCredentials, PasswordChoice};
use sovereign_db::mock::MockGraphDB;
use sovereign_db::schema::PiiKind;
use sovereign_db::GraphDB;

use crate::gate_support::{all_files, TestDir};
use crate::support::*;

// ---------------------------------------------------------------------------------------------
// A secret in clear, in the forms a careless store would write it
// ---------------------------------------------------------------------------------------------

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The forms `secret` takes in clear: as written, in UTF-16 (little and big endian), in hexadecimal
/// (lower and upper case), and in base64 at each of the three alignments it can fall on (the middle
/// of the encoding, which does not depend on the bytes around it).
pub(crate) fn clear_forms(secret: &str) -> Vec<Vec<u8>> {
    let raw = secret.as_bytes();
    let mut forms = vec![raw.to_vec()];
    forms.push(secret.encode_utf16().flat_map(|u| u.to_le_bytes()).collect());
    forms.push(secret.encode_utf16().flat_map(|u| u.to_be_bytes()).collect());
    let hex: String = raw.iter().map(|b| format!("{b:02x}")).collect();
    forms.push(hex.clone().into_bytes());
    forms.push(hex.to_uppercase().into_bytes());
    for k in 0..3usize {
        let mut padded = vec![0x55u8; k];
        padded.extend_from_slice(raw);
        let enc = base64(&padded);
        let skip = if k == 0 { 0 } else { 4 };
        let mid = &enc[skip..enc.len() - 4];
        forms.push(mid.as_bytes().to_vec());
    }
    forms
}

pub(crate) fn holds_in_clear(hay: &[u8], secret: &str) -> bool {
    clear_forms(secret).iter().any(|f| !f.is_empty() && hay.windows(f.len()).any(|w| w == f.as_slice()))
}

/// The files under `base` that hold `secret` in clear.
pub(crate) fn files_holding(base: &Path, secret: &str) -> Vec<PathBuf> {
    all_files(base).into_iter().filter(|(_, b)| holds_in_clear(b, secret)).map(|(p, _)| p).collect()
}

/// Every record of the vault's store, deleted or not, as written (serialised whole).
async fn vault_records_text(vault: &Arc<MockGraphDB>) -> Vec<String> {
    vault
        .list_pii_records_including_deleted()
        .await
        .expect("the store lists its records")
        .iter()
        .map(|r| serde_json::to_string(r).expect("a record serialises"))
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Devices and their credentials
// ---------------------------------------------------------------------------------------------

const APP_PASSWORD_LAPTOP: &str = "laptop-app-password-0b7f3e91c2";
const APP_PASSWORD_DESKTOP: &str = "desktop-app-password-5d18a4e07f";
const ACCOUNT_PASSWORD: &str = "account-wide-password-9c2e61b4d8";
const ACCOUNT_PASSWORD_NEW: &str = "account-wide-password-new-3fa7c0";

fn the_account() -> AccountId {
    AccountId::of(&sovereign_comms::EmailAccountConfig {
        imap_host: HOST_ONE.to_string(),
        imap_port: 993,
        smtp_host: HOST_ONE.to_string(),
        smtp_port: 587,
        username: USER_ONE.to_string(),
        display_name: None,
    })
}

fn credentials(dir: &TestDir, persona: sovereign_core::auth::PersonaKind, key: [u8; 32], vault: &Arc<MockGraphDB>) -> MailCredentials {
    MailCredentials::open(dir.path(), persona, key, vault.clone()).expect("the persona's mail credentials open")
}

async fn found(c: &MailCredentials, account: &AccountId) -> Option<String> {
    c.password(account).await.map(|p| p.as_str().to_string())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm21_a_password_kept_for_this_device_stays_on_it() {
    let vault = Arc::new(MockGraphDB::new());
    let laptop = TestDir::new("cm21-device-laptop");
    let desktop = TestDir::new("cm21-device-desktop");
    let id = the_account();
    {
        let on_laptop = credentials(&laptop, A, MAIL_KEY_A, &vault);
        on_laptop.keep(&id, APP_PASSWORD_LAPTOP, PasswordChoice::PerDevice).await.expect("the password is kept");
        assert_eq!(found(&on_laptop, &id).await.as_deref(), Some(APP_PASSWORD_LAPTOP), "the device does not find the password kept for it");
    }
    let on_laptop = credentials(&laptop, A, MAIL_KEY_A, &vault);
    assert_eq!(
        found(&on_laptop, &id).await.as_deref(),
        Some(APP_PASSWORD_LAPTOP),
        "the password kept for this device was lost when its stores were opened again"
    );
    let on_desktop = credentials(&desktop, A, MAIL_KEY_A, &vault);
    assert_eq!(found(&on_desktop, &id).await, None, "a password kept for one device was found on another");
    let travelled = vault.list_pii_records_including_deleted().await.unwrap();
    assert!(
        travelled.is_empty(),
        "keeping a password for this device wrote {} record(s) to the store device sync carries",
        travelled.len()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm21_each_device_keeps_its_own_app_password() {
    let vault = Arc::new(MockGraphDB::new());
    let laptop = TestDir::new("cm21-own-laptop");
    let desktop = TestDir::new("cm21-own-desktop");
    let id = the_account();
    let on_laptop = credentials(&laptop, A, MAIL_KEY_A, &vault);
    let on_desktop = credentials(&desktop, A, MAIL_KEY_A, &vault);
    on_laptop.keep(&id, APP_PASSWORD_LAPTOP, PasswordChoice::PerDevice).await.expect("the laptop's password is kept");
    on_desktop.keep(&id, APP_PASSWORD_DESKTOP, PasswordChoice::PerDevice).await.expect("the desktop's password is kept");
    assert_eq!(found(&on_laptop, &id).await.as_deref(), Some(APP_PASSWORD_LAPTOP), "the desktop's app password replaced the laptop's");
    assert_eq!(found(&on_desktop, &id).await.as_deref(), Some(APP_PASSWORD_DESKTOP), "the desktop does not find its own app password");
    let reopened = credentials(&laptop, A, MAIL_KEY_A, &vault);
    assert_eq!(found(&reopened, &id).await.as_deref(), Some(APP_PASSWORD_LAPTOP), "the desktop's app password replaced the laptop's");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm21_a_password_kept_account_wide_travels_encrypted_in_the_vault() {
    let vault = Arc::new(MockGraphDB::new());
    let laptop = TestDir::new("cm21-wide-laptop");
    let desktop = TestDir::new("cm21-wide-desktop");
    let id = the_account();
    credentials(&laptop, A, MAIL_KEY_A, &vault)
        .keep(&id, ACCOUNT_PASSWORD, PasswordChoice::AccountWide)
        .await
        .expect("the password is kept");
    let on_desktop = credentials(&desktop, A, MAIL_KEY_A, &vault);
    assert_eq!(
        found(&on_desktop, &id).await.as_deref(),
        Some(ACCOUNT_PASSWORD),
        "a password kept account-wide did not reach another device through the store device sync carries"
    );
    let records = vault.list_pii_records(None, None, Some(true)).await.unwrap();
    assert!(
        records.iter().any(|r| r.kind == PiiKind::Password && r.deleted_at.is_none()),
        "the password kept account-wide is not a vault record of kind Password (a stored secret)"
    );
    for text in vault_records_text(&vault).await {
        assert!(!holds_in_clear(text.as_bytes(), ACCOUNT_PASSWORD), "a record of the store device sync carries holds the password in clear: {text}");
    }
    assert!(files_holding(laptop.path(), ACCOUNT_PASSWORD).is_empty(), "a file on the device holds the password in clear");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm21_changing_the_choice_moves_the_password() {
    let vault = Arc::new(MockGraphDB::new());
    let laptop = TestDir::new("cm21-change-laptop");
    let desktop = TestDir::new("cm21-change-desktop");
    let id = the_account();
    let on_laptop = credentials(&laptop, A, MAIL_KEY_A, &vault);
    let on_desktop = credentials(&desktop, A, MAIL_KEY_A, &vault);

    on_laptop.keep(&id, ACCOUNT_PASSWORD, PasswordChoice::AccountWide).await.unwrap();
    assert_eq!(found(&on_desktop, &id).await.as_deref(), Some(ACCOUNT_PASSWORD), "precondition: the password travelled");

    // She chooses an app password for this device instead: it stays on the laptop.
    on_laptop.keep(&id, APP_PASSWORD_LAPTOP, PasswordChoice::PerDevice).await.unwrap();
    assert_eq!(found(&on_laptop, &id).await.as_deref(), Some(APP_PASSWORD_LAPTOP), "the laptop does not find the password she chose for it");
    assert_eq!(
        found(&on_desktop, &id).await,
        None,
        "after she chose a password for this device, another device still finds the one that travelled"
    );
    let fresh = TestDir::new("cm21-change-third");
    assert_eq!(found(&credentials(&fresh, A, MAIL_KEY_A, &vault), &id).await, None, "a device that never held it finds a password she took back");

    // Account-wide again, with a new password: it travels.
    on_laptop.keep(&id, ACCOUNT_PASSWORD_NEW, PasswordChoice::AccountWide).await.unwrap();
    assert_eq!(found(&on_desktop, &id).await.as_deref(), Some(ACCOUNT_PASSWORD_NEW), "the new account-wide password did not travel");
    assert_eq!(found(&on_laptop, &id).await.as_deref(), Some(ACCOUNT_PASSWORD_NEW), "the laptop kept the app password she replaced");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm21_another_persona_does_not_find_her_password() {
    let vault_a = Arc::new(MockGraphDB::new());
    let vault_b = Arc::new(MockGraphDB::new());
    let device = TestDir::new("cm21-persona");
    let id = the_account();
    let a = credentials(&device, A, MAIL_KEY_A, &vault_a);
    a.keep(&id, APP_PASSWORD_LAPTOP, PasswordChoice::PerDevice).await.unwrap();
    let other = AccountId::of(&account_config_for(HOST_TWO, USER_TWO));
    a.keep(&other, ACCOUNT_PASSWORD, PasswordChoice::AccountWide).await.unwrap();

    let b = credentials(&device, B, MAIL_KEY_B, &vault_b);
    assert_eq!(found(&b, &id).await, None, "the other persona on the device found her password kept for this device");
    assert_eq!(found(&b, &other).await, None, "the other persona found her account-wide password");
    // Even given her persona's store, the other persona's key does not open her password.
    let b_over_a = credentials(&device, B, MAIL_KEY_B, &vault_a);
    assert_eq!(found(&b_over_a, &other).await, None, "another persona's key opened her account-wide password");
    assert_eq!(found(&b_over_a, &id).await, None, "the other persona on the device found her password kept for this device");
    assert_eq!(found(&a, &id).await.as_deref(), Some(APP_PASSWORD_LAPTOP), "the other persona's opening changed her password");
}

fn account_config_for(host: &str, user: &str) -> sovereign_comms::EmailAccountConfig {
    sovereign_comms::EmailAccountConfig {
        imap_host: host.to_string(),
        imap_port: 993,
        smtp_host: host.to_string(),
        smtp_port: 587,
        username: user.to_string(),
        display_name: None,
    }
}

// ---------------------------------------------------------------------------------------------
// Never in a configuration file, and never in a log
// ---------------------------------------------------------------------------------------------

/// Everything traced while it is the thread's subscriber: each event's and span's fields, written
/// out with their names, and each callsite's name.
#[derive(Clone, Default)]
struct Capture(Arc<Mutex<String>>);

struct Fields<'a>(&'a mut String);

impl tracing::field::Visit for Fields<'_> {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        let _ = write!(self.0, "{}={:?} ", field.name(), value);
    }
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        let _ = write!(self.0, "{}={} ", field.name(), value);
    }
}

impl tracing::Subscriber for Capture {
    fn register_callsite(&self, _: &'static tracing::Metadata<'static>) -> tracing::subscriber::Interest {
        tracing::subscriber::Interest::always()
    }
    fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
        true
    }
    fn max_level_hint(&self) -> Option<tracing::level_filters::LevelFilter> {
        Some(tracing::level_filters::LevelFilter::TRACE)
    }
    fn new_span(&self, span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        let mut out = self.0.lock().unwrap();
        let _ = write!(out, "\nspan {} ", span.metadata().name());
        span.record(&mut Fields(&mut out));
        tracing::span::Id::from_u64(1)
    }
    fn record(&self, _: &tracing::span::Id, values: &tracing::span::Record<'_>) {
        values.record(&mut Fields(&mut self.0.lock().unwrap()));
    }
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn event(&self, event: &tracing::Event<'_>) {
        let mut out = self.0.lock().unwrap();
        let _ = write!(out, "\nevent {} ", event.metadata().target());
        event.record(&mut Fields(&mut out));
    }
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
}

/// The whole path runs on this test's one thread, so that everything the engine traces reaches the
/// thread's subscriber.
#[tokio::test(flavor = "current_thread")]
async fn cm21_the_password_is_never_in_a_configuration_file_nor_in_a_log() {
    let capture = Capture::default();
    let _traced = tracing::dispatcher::set_default(&tracing::Dispatch::new(capture.clone()));
    tracing::info!(control = "cm21 the capture is live", "a control event");

    let servers = Servers::start().await;
    servers.one.add_user(USER_ONE, APP_PASSWORD_LAPTOP);
    servers.two.add_user(USER_TWO, ACCOUNT_PASSWORD);
    servers.one.deliver(USER_ONE, "INBOX", &mail("cm21 on one", "cm21-one@example.test", ago(2)), ago(2));
    servers.two.deliver(USER_TWO, "INBOX", &mail("cm21 on two", "cm21-two@example.test", ago(2)), ago(2));
    let vault = Arc::new(MockGraphDB::new());
    let device = Device::new("cm21-never", &servers);
    let other_device = TestDir::new("cm21-never-other");
    let persona = device.persona(A, MAIL_KEY_A);

    // She adds both accounts in the form, one with an app password for this device, the other with
    // one password account-wide.
    let accounts = MailAccounts::open(&device.base(), A, MAIL_KEY_A).expect("the accounts' configuration opens");
    let creds = MailCredentials::open(&device.base(), A, MAIL_KEY_A, vault.clone()).expect("the credentials open");
    for (server, user, password, choice) in [
        (&servers.one, USER_ONE, APP_PASSWORD_LAPTOP, PasswordChoice::PerDevice),
        (&servers.two, USER_TWO, ACCOUNT_PASSWORD, PasswordChoice::AccountWide),
    ] {
        let config = account_config(server, user);
        creds.keep(&AccountId::of(&config), password, choice).await.expect("the password is kept");
        accounts
            .add(MailAccount { config, provider_identifier: None, password: choice })
            .expect("the account is added to the configuration");
    }
    // Each account syncs with the password found for it.
    for account in accounts.accounts() {
        let id = AccountId::of(&account.config);
        let password = creds.password(&id).await.expect("the device finds the account's password");
        let consent = persona
            .consents
            .add_account(Server { host: account.config.imap_host.clone(), port: account.config.imap_port })
            .unwrap();
        let mut a = Account {
            id,
            channel: EmailChannel::new(account.config.clone(), persona.db.clone(), password.as_str().to_string())
                .with_gate(persona.gate.clone(), A, consent)
                .with_mail_store(persona.store.clone()),
        };
        a.sync().await;
    }
    // The other device finds the account-wide one through the store that travels.
    let other = MailCredentials::open(other_device.path(), A, MAIL_KEY_A, vault.clone()).unwrap();
    let wide = AccountId::of(&account_config(&servers.two, USER_TWO));
    assert_eq!(found(&other, &wide).await.as_deref(), Some(ACCOUNT_PASSWORD), "precondition: the account-wide password travelled");
    assert_eq!(stored_with(&persona.store, "cm21 on one").len(), 1, "precondition: the first account synced");
    assert_eq!(stored_with(&persona.store, "cm21 on two").len(), 1, "precondition: the second account synced");

    let traced = capture.0.lock().unwrap().clone();
    assert!(traced.contains("cm21 the capture is live"), "the control: the capture does not see what is traced");
    for secret in [APP_PASSWORD_LAPTOP, ACCOUNT_PASSWORD] {
        assert!(!holds_in_clear(traced.as_bytes(), secret), "a password was traced:\n{traced}");
        let mut files: BTreeSet<PathBuf> = files_holding(&device.base(), secret).into_iter().collect();
        files.extend(files_holding(other_device.path(), secret));
        assert!(files.is_empty(), "files hold a password in clear: {files:?}");
        for text in vault_records_text(&vault).await {
            assert!(!holds_in_clear(text.as_bytes(), secret), "a record of the store device sync carries holds a password in clear: {text}");
        }
        for account in accounts.accounts() {
            let shown = format!("{account:?}");
            assert!(!holds_in_clear(shown.as_bytes(), secret), "the accounts' configuration holds a password: {shown}");
        }
    }
    if let Some(data_dir) = std::env::var_os("SOVEREIGN_DATA_DIR") {
        if let Ok(toml) = std::fs::read(Path::new(&data_dir).join("comms.toml")) {
            for secret in [APP_PASSWORD_LAPTOP, ACCOUNT_PASSWORD] {
                assert!(!holds_in_clear(&toml, secret), "comms.toml holds a password in clear");
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// A password taken back is gone from the store that travels, not only hidden
// ---------------------------------------------------------------------------------------------
//
// « Its account-wide password (CM21) is removed on every device of the persona: a secret she
// removes is removed. » (spec ch. 13, CM22, as of v2.0.199.) And CM21: from account-wide to this
// device, the password no longer travels.
//
// A record marked deleted still travels, as it was written, to every device of the persona. If it
// keeps its sealed value, the password can be brought back on any of them by clearing the mark.
// So these tests bring back every record of the store, deleted ones included, into a new store, and
// ask a device with her key whether it finds the password there. Before the removal it does (the
// method can find it); after, it must not. A record removed outright, or one whose value is gone,
// passes; a record only marked deleted does not.

/// The password a device with her key finds once every record of `vault`, deleted ones included,
/// is brought back unmarked into a store of its own.
async fn brought_back(vault: &Arc<MockGraphDB>, account: &AccountId, name: &str) -> Option<String> {
    let restored = Arc::new(MockGraphDB::new());
    for mut r in vault.list_pii_records_including_deleted().await.expect("the store lists its records") {
        r.id = None;
        r.deleted_at = None;
        restored.create_pii_record(r).await.expect("a record is brought back");
    }
    let dir = TestDir::new(name);
    found(&credentials(&dir, A, MAIL_KEY_A, &restored), account).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm22_a_password_removed_everywhere_cannot_be_brought_back_from_the_store_that_travels() {
    let vault = Arc::new(MockGraphDB::new());
    let laptop = TestDir::new("cm22-gone-laptop");
    let id = the_account();
    let on_laptop = credentials(&laptop, A, MAIL_KEY_A, &vault);
    on_laptop.keep(&id, ACCOUNT_PASSWORD, PasswordChoice::AccountWide).await.unwrap();
    assert_eq!(
        brought_back(&vault, &id, "cm22-gone-before").await.as_deref(),
        Some(ACCOUNT_PASSWORD),
        "precondition: the store that travels holds the account-wide password"
    );

    on_laptop.forget_everywhere(&id).await.expect("its account-wide password is removed");
    assert_eq!(
        brought_back(&vault, &id, "cm22-gone-after").await,
        None,
        "the account-wide password she removed can be brought back from a record of the store that travels"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm21_a_password_taken_back_to_this_device_cannot_be_brought_back_from_the_store_that_travels() {
    let vault = Arc::new(MockGraphDB::new());
    let laptop = TestDir::new("cm21-taken-laptop");
    let id = the_account();
    let on_laptop = credentials(&laptop, A, MAIL_KEY_A, &vault);
    on_laptop.keep(&id, ACCOUNT_PASSWORD, PasswordChoice::AccountWide).await.unwrap();
    assert_eq!(
        brought_back(&vault, &id, "cm21-taken-before").await.as_deref(),
        Some(ACCOUNT_PASSWORD),
        "precondition: the store that travels holds the account-wide password"
    );

    on_laptop.keep(&id, APP_PASSWORD_LAPTOP, PasswordChoice::PerDevice).await.unwrap();
    assert_eq!(
        brought_back(&vault, &id, "cm21-taken-after").await,
        None,
        "the account-wide password she took back to this device can be brought back from a record of the store that travels"
    );
    assert_eq!(found(&on_laptop, &id).await.as_deref(), Some(APP_PASSWORD_LAPTOP), "the laptop lost the password she chose for it");
}
