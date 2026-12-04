//! What the mail engine's tests stand on: a test authority, two recording IMAP servers behind the
//! gate (loopback allowed for tests), devices, personas and accounts, mails made in the test, and
//! readers of the persona's mail store.
//!
//! Nothing leaves loopback: every name ends in `.test` and is answered by the test's own resolver.

#![allow(dead_code)]

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Once};
use std::time::Duration;

use chrono::{DateTime, NaiveDate, Utc};
use sovereign_comms::channels::email::EmailChannel;
use sovereign_comms::gate::{ConsentStore, Gate, GateConfig, PinnedProvider, Roots, Server, Timeouts};
use sovereign_comms::mail::{AccountId, MailStore, StoredMessage};
use sovereign_comms::{CommunicationChannel, EmailAccountConfig};
use sovereign_core::auth::PersonaKind;
use sovereign_db::mock::MockGraphDB;

use crate::gate_support::{within, Ca, MapResolver, RecordingLog, TestDir, LOOPBACK};
use crate::imap_server::{imap_date, Command, ImapServer, Served, Tok};

// ---------------------------------------------------------------------------------------------
// Names and values
// ---------------------------------------------------------------------------------------------

/// The person's main persona, and the other one.
pub const A: PersonaKind = PersonaKind::Primary;
pub const B: PersonaKind = PersonaKind::Duress;

/// Each persona's key for its mail store, the one her devices share (in the app, derived at her
/// login). `OTHER_KEY` is a key no persona of hers holds: anyone else who holds the same mail.
pub const MAIL_KEY_A: [u8; 32] = [0xA7; 32];
pub const MAIL_KEY_B: [u8; 32] = [0xB7; 32];
pub const OTHER_KEY: [u8; 32] = [0xC7; 32];

/// Each persona's key for the gate's consents (LG6).
pub const CONSENT_KEY_A: [u8; 32] = [0xA1; 32];
pub const CONSENT_KEY_B: [u8; 32] = [0xB2; 32];

/// Two providers, each with one account of the person's.
pub const HOST_ONE: &str = "imap.one.test";
pub const HOST_TWO: &str = "imap.two.test";
pub const USER_ONE: &str = "person@one.test";
pub const USER_TWO: &str = "person@two.test";
pub const PASSWORD: &str = "app-password-for-the-engine-tests";

/// Every engine call is bounded: an engine that hangs fails a test, it does not stall the run.
pub const SYNC_BOUND_SECS: u64 = 60;

/// Sets `SOVEREIGN_DATA_DIR` to a fresh temporary directory when the run did not set one, so that
/// nothing the engine might write by default reaches the person's own directory.
pub fn guard_data_dir() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        if std::env::var_os("SOVEREIGN_DATA_DIR").is_none() {
            let p = std::env::temp_dir().join(format!("sov-mail-engine-tests-{}", std::process::id()));
            std::fs::create_dir_all(&p).expect("a temporary data directory");
            std::env::set_var("SOVEREIGN_DATA_DIR", &p);
        }
    });
}

// ---------------------------------------------------------------------------------------------
// Mails made in the test
// ---------------------------------------------------------------------------------------------

/// `days` days before now.
pub fn ago(days: i64) -> DateTime<Utc> {
    Utc::now() - chrono::Duration::days(days)
}

/// A plain mail. `marker` is written in its subject and body, so that a test finds it again in
/// what the server served and in what the engine stored; `message_id` is its `Message-ID`, which
/// its sender chose.
pub fn mail(marker: &str, message_id: &str, date: DateTime<Utc>) -> Vec<u8> {
    format!(
        "From: A Sender <sender@example.test>\r\n\
         To: person@one.test\r\n\
         Subject: {marker}\r\n\
         Date: {}\r\n\
         Message-ID: <{message_id}>\r\n\
         MIME-Version: 1.0\r\n\
         Content-Type: text/plain; charset=UTF-8\r\n\
         \r\n\
         The body of {marker}.\r\n",
        date.to_rfc2822()
    )
    .into_bytes()
}

/// The person's first provider's identifier, as its receiving servers write it at the head of the
/// `Authentication-Results` header they add (RFC 8601, the « authserv-id »), and as her account's
/// configuration names it (C-COMMS CM24).
pub const PROVIDER_ONE: &str = "mx.one.test";

/// A received mail whose `From` field is `from`, written as given (a sender writes it), with the
/// header lines `above` written above every other line, the topmost first, as receiving servers
/// prepend theirs. Each line of `above` is a whole header field, its folding included, without the
/// final CRLF. `marker` is in its subject and body.
pub fn received(marker: &str, from: &str, above: &[&str], date: DateTime<Utc>) -> Vec<u8> {
    let mut out = String::new();
    for line in above {
        out.push_str(line);
        out.push_str("\r\n");
    }
    out.push_str(&format!(
        "From: {from}\r\n\
         To: person@one.test\r\n\
         Subject: {marker}\r\n\
         Date: {}\r\n\
         Message-ID: <{}@example.test>\r\n\
         MIME-Version: 1.0\r\n\
         Content-Type: text/plain; charset=UTF-8\r\n\
         \r\n\
         The body of {marker}.\r\n",
        date.to_rfc2822(),
        marker.replace(' ', "-")
    ));
    out.into_bytes()
}

/// The line the person's first provider adds when the mail passed DMARC for `domain` (what a
/// receiving server writes when the visible `From`'s domain is `domain` and it aligned).
pub fn dmarc_pass(domain: &str) -> String {
    format!(
        "Authentication-Results: {PROVIDER_ONE};\r\n\tdkim=pass header.d={domain} header.s=s1;\r\n\tspf=pass smtp.mailfrom=bounces@{domain};\r\n\tdmarc=pass (p=REJECT) header.from={domain}"
    )
}

pub fn contains(hay: &[u8], needle: &str) -> bool {
    let n = needle.as_bytes();
    !n.is_empty() && hay.windows(n.len()).any(|w| w == n)
}

// ---------------------------------------------------------------------------------------------
// The servers
// ---------------------------------------------------------------------------------------------

/// The test authority, and a recording server for each provider, each with the person's account.
pub struct Servers {
    pub ca: Ca,
    pub one: ImapServer,
    pub two: ImapServer,
}

impl Servers {
    pub async fn start() -> Servers {
        guard_data_dir();
        let ca = Ca::root("C-COMMS Test Root", "C-COMMS Test Authority");
        let one = ImapServer::start(HOST_ONE, ca.leaf_chain(HOST_ONE)).await;
        let two = ImapServer::start(HOST_TWO, ca.leaf_chain(HOST_TWO)).await;
        one.add_user(USER_ONE, PASSWORD);
        two.add_user(USER_TWO, PASSWORD);
        Servers { ca, one, two }
    }
}

// ---------------------------------------------------------------------------------------------
// Devices, personas, accounts
// ---------------------------------------------------------------------------------------------

/// A device: its own data directory and its own gate, which trusts the test authority (normal
/// validation and the pin) and allows loopback, for tests.
pub struct Device {
    pub dir: TestDir,
    pub gate: Arc<Gate>,
}

impl Device {
    pub fn new(tag: &str, servers: &Servers) -> Device {
        guard_data_dir();
        let mut names = HashMap::new();
        names.insert(HOST_ONE.to_string(), vec![LOOPBACK]);
        names.insert(HOST_TWO.to_string(), vec![LOOPBACK]);
        let cfg = GateConfig {
            normal_roots: Roots::Only(vec![servers.ca.der()]),
            pinned: vec![PinnedProvider {
                hosts: vec![HOST_ONE.to_string(), HOST_TWO.to_string()],
                roots: vec![servers.ca.der()],
            }],
            resolver: Arc::new(MapResolver(names)),
            timeouts: Timeouts {
                resolve: Duration::from_secs(5),
                connect: Duration::from_secs(10),
                read: Duration::from_secs(20),
            },
            allow_loopback_for_tests: true,
            ..GateConfig::builtin()
        };
        Device { dir: TestDir::new(&format!("engine-{tag}")), gate: Arc::new(Gate::new(cfg)) }
    }

    /// The device's data directory: every store of every persona on it is opened under it.
    pub fn base(&self) -> PathBuf {
        self.dir.path().to_path_buf()
    }

    /// A persona logs in on this device: her session opens at the gate, and her mail store opens
    /// under her key.
    pub fn persona(&self, persona: PersonaKind, mail_key: [u8; 32]) -> Persona {
        let consent_key = match persona {
            PersonaKind::Primary => CONSENT_KEY_A,
            PersonaKind::Duress => CONSENT_KEY_B,
        };
        let consents = ConsentStore::open(&self.base(), persona, consent_key).expect("the consents' store opens");
        let log = Arc::new(RecordingLog::default());
        self.gate.open_session(consents.clone(), log.clone());
        let store = MailStore::open(&self.base(), persona, mail_key).expect("the persona's mail store opens");
        Persona { persona, store, consents, gate: self.gate.clone(), db: Arc::new(MockGraphDB::new()), log }
    }
}

pub struct Persona {
    pub persona: PersonaKind,
    pub store: MailStore,
    pub consents: ConsentStore,
    pub gate: Arc<Gate>,
    pub db: Arc<MockGraphDB>,
    pub log: Arc<RecordingLog>,
}

pub fn account_config(server: &ImapServer, user: &str) -> EmailAccountConfig {
    EmailAccountConfig {
        imap_host: server.host.clone(),
        imap_port: server.port(),
        smtp_host: server.host.clone(),
        smtp_port: 465,
        username: user.to_string(),
        display_name: None,
    }
}

impl Persona {
    /// She adds her account on `server` in the form (her consent), and the engine is built for it.
    pub fn account(&self, server: &ImapServer, user: &str) -> Account {
        self.account_from(account_config(server, user))
    }

    /// She adds an account written as `config`: its IMAP host and port are where the engine
    /// connects, and what her consent names.
    pub fn account_from(&self, config: EmailAccountConfig) -> Account {
        let consent = self
            .consents
            .add_account(Server { host: config.imap_host.clone(), port: config.imap_port })
            .expect("the account's consent is kept");
        let id = AccountId::of(&config);
        let channel = EmailChannel::new(config, self.db.clone(), PASSWORD.to_string())
            .with_gate(self.gate.clone(), self.persona, consent)
            .with_mail_store(self.store.clone());
        Account { id, channel }
    }

    /// Her account on `server`, whose configuration names its provider's identifier (CM24).
    pub fn account_verified_by(&self, server: &ImapServer, user: &str, provider_identifier: &str) -> Account {
        let Account { id, channel } = self.account(server, user);
        Account { id, channel: channel.with_provider_identifier(provider_identifier) }
    }
}

pub struct Account {
    pub id: AccountId,
    pub channel: EmailChannel,
}

impl Account {
    /// One sync of the account, bounded; it must succeed.
    pub async fn sync(&mut self) {
        let r = within(SYNC_BOUND_SECS, "a sync", self.channel.sync()).await;
        if let Err(e) = r {
            panic!("the sync failed: {e}");
        }
    }

    /// One sync of the account, bounded; its failure is returned, not raised, so that a test can
    /// read the server's record first.
    pub async fn try_sync(&mut self) -> Result<(), String> {
        match tokio::time::timeout(Duration::from_secs(SYNC_BOUND_SECS), self.channel.sync()).await {
            Ok(Ok(_)) => Ok(()),
            Ok(Err(e)) => Err(format!("the sync failed: {e}")),
            Err(_) => Err(format!("the sync did not end within {SYNC_BOUND_SECS} s")),
        }
    }

    /// The same for the account's connection test.
    pub async fn try_connect(&mut self) -> Result<(), String> {
        match tokio::time::timeout(Duration::from_secs(SYNC_BOUND_SECS), self.channel.connect()).await {
            Ok(Ok(_)) => Ok(()),
            Ok(Err(e)) => Err(format!("connect failed: {e}")),
            Err(_) => Err(format!("connect did not end within {SYNC_BOUND_SECS} s")),
        }
    }

    /// The account's connection is tested, as the account form does.
    pub async fn connect(&mut self) {
        let r = within(SYNC_BOUND_SECS, "a connect", self.channel.connect()).await;
        if let Err(e) = r {
            panic!("connect failed: {e}");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Reading what the engine stored
// ---------------------------------------------------------------------------------------------

/// A stored message's original, read from the store; the test fails if it cannot be read.
pub fn original(store: &MailStore, m: &StoredMessage) -> Vec<u8> {
    store.original(&m.identity).unwrap_or_else(|e| panic!("a stored message's original is unreadable: {e:?}"))
}

/// The stored messages whose original holds `marker`.
pub fn stored_with(store: &MailStore, marker: &str) -> Vec<StoredMessage> {
    store.messages().into_iter().filter(|m| contains(&original(store, m), marker)).collect()
}

/// The one stored message whose original holds `marker`; the test fails if there is not exactly one.
pub fn the_stored(store: &MailStore, marker: &str) -> StoredMessage {
    let found = stored_with(store, marker);
    assert_eq!(found.len(), 1, "expected exactly one stored message holding {marker:?}, found {}", found.len());
    found.into_iter().next().unwrap()
}

/// Each stored original (its bytes) with its identity's bytes. The test fails if two stored
/// messages of one account hold the same bytes.
pub fn identities_by_original(store: &MailStore) -> BTreeMap<Vec<u8>, Vec<u8>> {
    let mut out = BTreeMap::new();
    for m in store.messages() {
        let prev = out.insert(original(store, &m), m.identity.as_bytes().to_vec());
        assert!(prev.is_none(), "two stored messages hold the same bytes in one account");
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Reading what the server recorded
// ---------------------------------------------------------------------------------------------

/// Whether any section of the message holding `marker` was served.
pub fn served_marker(served: &[Served], marker: &str) -> bool {
    served.iter().any(|s| contains(&s.raw, marker))
}

/// The dates of the `SINCE` keys of the `UID SEARCH` commands sent while `folder` was open.
pub fn since_dates(cmds: &[Command], folder: &str) -> Vec<NaiveDate> {
    fn walk(toks: &[Tok], out: &mut Vec<NaiveDate>) {
        let mut i = 0;
        while i < toks.len() {
            match &toks[i] {
                Tok::List(l) => walk(l, out),
                Tok::Atom(a) if a.eq_ignore_ascii_case("SINCE") => {
                    if let Some(d) = toks.get(i + 1).and_then(|t| t.text()).and_then(imap_date) {
                        out.push(d);
                    }
                    i += 1;
                }
                _ => {}
            }
            i += 1;
        }
    }
    let mut out = Vec::new();
    for c in cmds {
        if c.name == "UID SEARCH" && c.open.as_ref().is_some_and(|(m, _)| m == folder) {
            walk(&c.args, &mut out);
        }
    }
    out
}

/// One month back from today, as « one month » may be counted (28 to 31 days), with a day either
/// side for the time zone the engine counts in.
pub fn one_month_back_bounds() -> (NaiveDate, NaiveDate) {
    let today = Utc::now().date_naive();
    (today - chrono::Duration::days(32), today - chrono::Duration::days(27))
}

pub fn show(cmds: &[Command]) -> String {
    cmds.iter().map(|c| format!("  {}", c.shown())).collect::<Vec<_>>().join("\n")
}
