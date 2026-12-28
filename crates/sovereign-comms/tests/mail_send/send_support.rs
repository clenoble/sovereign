//! What the tests of sending stand on: the mail engine's world (a test authority, two recording IMAP
//! servers, `support.rs`) with a scripted submission server for the first provider, a decoy
//! listener where an account's own SMTP fields point, a gate that knows the first provider's
//! submission server, personas in areas of their own, an ingest that finds two personal values,
//! and readers of what the submission server received.
//!
//! Nothing leaves loopback: every name ends in `.test` and is answered by the test's own resolver.

#![allow(dead_code)]

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use sovereign_comms::channels::email::EmailChannel;
use sovereign_comms::gate::{ConsentStore, Gate, GateConfig, PinnedProvider, Roots, Server, SubmissionServer, Timeouts};
use sovereign_comms::mail::{AccountId, ContactIdentity, MailStore, OutgoingMail, SendFailure, Sent, StoredMessage};
use sovereign_comms::pii_hook::{MailField, MailIngestHook};
use sovereign_comms::EmailAccountConfig;
use sovereign_core::auth::PersonaKind;
use sovereign_db::mock::MockGraphDB;

use crate::gate_support::{all_files, within, MapResolver, RawListener, RecordingLog, TestDir, LOOPBACK};
use crate::imap_server::ImapServer;
use crate::smtp_server::SmtpServer;
use crate::support::*;

// ---------------------------------------------------------------------------------------------
// Names and values
// ---------------------------------------------------------------------------------------------

/// The first provider's submission server, which its reading server `imap.one.test` derives.
pub const SMTP_ONE: &str = "smtp.one.test";
/// Where an account's own SMTP fields point: nothing of sending may reach it (SN3).
pub const DECOY: &str = "smtp.decoy.test";

/// The domain of her first account's address (`person@one.test`).
pub const DOMAIN_ONE: &str = "one.test";

/// Correspondents: Carol and Dave write to her, verified by her provider (CM24).
pub const CAROL: &str = "carol@carol.test";
pub const DAVE: &str = "dave@dave.test";

/// Every send is bounded: an engine that hangs fails a test, it does not stall the run.
pub const SEND_BOUND_SECS: u64 = 60;

/// Two personal values the tests' ingest finds, and the record each is kept as: an IBAN and a
/// phone number, written as she would type them.
pub const IBAN: &str = "CH93 0076 2011 6238 5295 7";
pub const IBAN_RECORD: &str = "pii_record:iban1";
pub const PHONE: &str = "+41 79 555 01 23";
pub const PHONE_RECORD: &str = "pii_record:phone1";

// ---------------------------------------------------------------------------------------------
// The world
// ---------------------------------------------------------------------------------------------

/// The engine's servers, the submission server of the first provider, and the decoy.
pub struct World {
    pub servers: Servers,
    pub smtp: SmtpServer,
    pub decoy: RawListener,
}

impl World {
    pub async fn start() -> World {
        let servers = Servers::start().await;
        let smtp = SmtpServer::start(SMTP_ONE, servers.ca.leaf_chain(SMTP_ONE)).await;
        smtp.add_user(USER_ONE, PASSWORD);
        smtp.add_user(USER_TWO, PASSWORD);
        let decoy = RawListener::start(false).await;
        World { servers, smtp, decoy }
    }

    /// The gate of a device: the test authority trusted and pinned for both providers' reading
    /// servers and the first one's submission server, every name on loopback (the allowance for
    /// tests), sending switched as `sending` says, a sending purpose let through to the submission
    /// server's port, and the first provider's reading server deriving its submission server.
    pub fn gate_config(&self, sending: bool) -> GateConfig {
        let mut names = HashMap::new();
        for h in [HOST_ONE, HOST_TWO, SMTP_ONE, DECOY] {
            names.insert(h.to_string(), vec![LOOPBACK]);
        }
        GateConfig {
            normal_roots: Roots::Only(vec![self.servers.ca.der()]),
            pinned: vec![PinnedProvider {
                hosts: vec![HOST_ONE.to_string(), HOST_TWO.to_string(), SMTP_ONE.to_string()],
                roots: vec![self.servers.ca.der()],
            }],
            resolver: Arc::new(MapResolver(names)),
            timeouts: Timeouts {
                resolve: Duration::from_secs(5),
                connect: Duration::from_secs(10),
                read: Duration::from_secs(20),
            },
            allow_loopback_for_tests: true,
            sending,
            sending_port: self.smtp.port(),
            submission_servers: vec![SubmissionServer { reading: HOST_ONE.to_string(), submission: SMTP_ONE.to_string() }],
            ..GateConfig::builtin()
        }
    }

    /// An account on `server` as her form keeps it, its own SMTP fields pointing at the decoy (a
    /// field the form no longer asks for, SN3).
    pub fn account_config(&self, server: &ImapServer, user: &str) -> EmailAccountConfig {
        EmailAccountConfig {
            imap_host: server.host.clone(),
            imap_port: server.port(),
            smtp_host: DECOY.to_string(),
            smtp_port: self.decoy.addr.port(),
            username: user.to_string(),
            display_name: None,
        }
    }
}

/// A persona logs in on a device whose gate is `gate`, her stores in `area`: her session opens at
/// the gate, her consents and her mail store open under her keys, and her graph store is her own.
pub fn persona_in(gate: &Arc<Gate>, area: &Path, persona: PersonaKind, mail_key: [u8; 32]) -> Persona {
    let consent_key = match persona {
        PersonaKind::Primary => CONSENT_KEY_A,
        PersonaKind::Duress => CONSENT_KEY_B,
    };
    let consents = ConsentStore::open(area, persona, consent_key).expect("the consents' store opens");
    let log = Arc::new(RecordingLog::default());
    gate.open_session(consents.clone(), log.clone());
    let store = MailStore::open(area, persona, mail_key).expect("the persona's mail store opens");
    Persona { persona, store, consents, gate: gate.clone(), db: Arc::new(MockGraphDB::new()), log }
}

/// She adds the account `config` in the form (her consent for its reading server), and the engine
/// is built for it: her gate, her mail store, her provider's identifier (CM24), her ingest.
pub fn sending_account(p: &Persona, config: EmailAccountConfig, ingest: Option<Arc<dyn MailIngestHook>>) -> Account {
    let consent = p
        .consents
        .add_account(Server { host: config.imap_host.clone(), port: config.imap_port })
        .expect("the account's consent is kept");
    let id = AccountId::of(&config);
    let mut channel = EmailChannel::new(config, p.db.clone(), PASSWORD.to_string())
        .with_gate(p.gate.clone(), p.persona, consent)
        .with_mail_store(p.store.clone())
        .with_provider_identifier(PROVIDER_ONE);
    if let Some(hook) = ingest {
        channel = channel.with_mail_ingest(hook);
    }
    Account { id, channel }
}

/// A send, bounded.
pub async fn send(account: &Account, mail: &OutgoingMail) -> Result<Sent, SendFailure> {
    within(SEND_BOUND_SECS, "a send", account.channel.send(mail)).await
}

/// A message she writes: « To », « Cc », the subject and the body, as she wrote them.
pub fn outgoing(to: &str, cc: &str, subject: &str, body: &str) -> OutgoingMail {
    OutgoingMail { to: to.to_string(), cc: cc.to_string(), subject: subject.to_string(), body: body.to_string(), replying_to: None }
}

/// One device, one persona, her first account, its gate switched as asked.
pub struct Scene {
    pub world: World,
    pub dir: TestDir,
    pub gate: Arc<Gate>,
    pub persona: Persona,
    pub account: Account,
    /// The persona's ingest the account was given.
    pub ingest: Arc<TestIngest>,
}

impl Scene {
    /// Sending switched on.
    pub async fn new(tag: &str) -> Scene {
        Scene::with(tag, true).await
    }

    pub async fn with(tag: &str, sending: bool) -> Scene {
        let world = World::start().await;
        let dir = TestDir::new(&format!("send-{tag}"));
        let gate = Arc::new(Gate::new(world.gate_config(sending)));
        let persona = persona_in(&gate, dir.path(), A, MAIL_KEY_A);
        let config = world.account_config(&world.servers.one, USER_ONE);
        let ingest = Arc::new(TestIngest::default());
        let account = sending_account(&persona, config, Some(ingest.clone() as Arc<dyn MailIngestHook>));
        Scene { world, dir, gate, persona, account, ingest }
    }

    /// Carol and Dave wrote to her two days ago, verified by her provider, and her account fetched
    /// it: their contact stubs exist.
    pub async fn with_correspondents(mut self) -> Scene {
        let one = &self.world.servers.one;
        one.deliver(USER_ONE, "INBOX", &from_verified("Carol <carol@carol.test>", "carol.test", "carol wrote", "Hello", &[]), ago(2));
        one.deliver(USER_ONE, "INBOX", &from_verified("Dave <dave@dave.test>", "dave.test", "dave wrote", "Hello", &[]), ago(2));
        self.account.sync().await;
        let _ = contact_of(&self.persona.store, CAROL);
        let _ = contact_of(&self.persona.store, DAVE);
        self
    }

    pub async fn send(&self, mail: &OutgoingMail) -> Result<Sent, SendFailure> {
        send(&self.account, mail).await
    }

    /// A send that must succeed.
    pub async fn sent(&self, mail: &OutgoingMail) -> Sent {
        match self.send(mail).await {
            Ok(s) => s,
            Err(e) => panic!("the send failed: {e:?}"),
        }
    }
}

/// A received mail from `from` (its `From`, written as given), whose sender her first provider
/// verified for `domain` (CM24), `marker` in its body; `extra` header lines are written after its
/// `Subject` (each a whole field without its CRLF). Its `Message-ID` is made from `marker`.
pub fn from_verified(from: &str, domain: &str, marker: &str, subject: &str, extra: &[&str]) -> Vec<u8> {
    let mut out = format!("{}\r\nFrom: {from}\r\nTo: person@one.test\r\nSubject: {subject}\r\n", dmarc_pass(domain));
    for e in extra {
        out.push_str(e);
        out.push_str("\r\n");
    }
    out.push_str(&format!(
        "Date: {}\r\nMessage-ID: <{}@{domain}>\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\nThe body of {marker}.\r\n",
        ago(2).to_rfc2822(),
        marker.replace(' ', "-")
    ));
    out.into_bytes()
}

/// The contact stub the store derived for `address`; the test fails if there is none.
pub fn contact_of(store: &MailStore, address: &str) -> ContactIdentity {
    store
        .contacts()
        .into_iter()
        .find(|c| c.address == address)
        .unwrap_or_else(|| panic!("precondition: the store holds a contact stub for {address}"))
        .identity
}

/// Her acts for `contact` in the inbox as of now (CM18); 0 when not listed.
pub async fn acts_for(p: &Persona, contact: &ContactIdentity) -> u32 {
    let additions = sovereign_comms::mail::MailAdditions::new(p.db.clone());
    let read = additions.read().await.unwrap_or_else(|e| panic!("her additions cannot be read: {e:?}"));
    let inbox = p.store.inbox(&read, chrono::Utc::now());
    inbox.entries.iter().find(|e| &e.contact == contact).map(|e| e.acts).unwrap_or(0)
}

/// The stored messages, not hidden, whose original holds `marker`.
pub fn shown_with(store: &MailStore, marker: &str) -> Vec<StoredMessage> {
    stored_with(store, marker).into_iter().filter(|m| !m.hidden).collect()
}

/// Every file under `dir`, by path.
pub fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    all_files(dir).into_iter().collect()
}

/// The files new or changed between two snapshots.
pub fn changed(before: &BTreeMap<PathBuf, Vec<u8>>, after: &BTreeMap<PathBuf, Vec<u8>>) -> Vec<PathBuf> {
    after.iter().filter(|(p, b)| before.get(*p) != Some(*b)).map(|(p, _)| p.clone()).collect()
}

/// The files under `dir` whose bytes hold `needle` in clear.
pub fn files_holding(dir: &Path, needle: &str) -> Vec<PathBuf> {
    all_files(dir).into_iter().filter(|(_, b)| contains(b, needle)).map(|(p, _)| p).collect()
}

// ---------------------------------------------------------------------------------------------
// The tests' ingest
// ---------------------------------------------------------------------------------------------

/// The persona's personal-data ingest, as the tests make it: each of [`IBAN`] and [`PHONE`] found
/// in a text is replaced by its record's token (`[pii:<record>]`), every occurrence by the same
/// token, in the body and in every field. An ingest records what it finds (CM10, ch. 09): each call
/// is counted, so that a test can hold that a send records nothing (SN6, SN8: « nothing is recorded
/// before a send that left »).
#[derive(Default)]
pub struct TestIngest {
    pub calls: AtomicUsize,
}

impl TestIngest {
    /// How many texts it was given: the records it would have made.
    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

pub fn tokenised(text: &str) -> String {
    text.replace(IBAN, &format!("[pii:{IBAN_RECORD}]")).replace(PHONE, &format!("[pii:{PHONE_RECORD}]"))
}

#[async_trait]
impl MailIngestHook for TestIngest {
    async fn tokenise(&self, _identity: &[u8], text: &str) -> Result<String, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(tokenised(text))
    }

    async fn tokenise_field(&self, _identity: &[u8], _field: MailField, text: &str) -> Result<String, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(tokenised(text))
    }
}

// ---------------------------------------------------------------------------------------------
// Reading what the submission server received
// ---------------------------------------------------------------------------------------------

/// The header fields of a message as received, each name in lower case, in order.
pub fn header_names(data: &[u8]) -> Vec<String> {
    let (headers, _) = mailparse::parse_headers(data).expect("the message received has a readable header");
    headers.iter().map(|h| h.get_key().to_ascii_lowercase()).collect()
}

/// How many fields named `name` the message's header holds.
pub fn header_count(data: &[u8], name: &str) -> usize {
    header_names(data).iter().filter(|n| n.eq_ignore_ascii_case(name)).count()
}

/// The first field named `name`, its value unfolded and its encoded words decoded.
pub fn header(data: &[u8], name: &str) -> Option<String> {
    let (headers, _) = mailparse::parse_headers(data).expect("the message received has a readable header");
    headers.iter().find(|h| h.get_key().eq_ignore_ascii_case(name)).map(|h| h.get_value())
}

/// The first field named `name`, as written (folding kept), without its name.
pub fn header_raw(data: &[u8], name: &str) -> Option<Vec<u8>> {
    let (headers, _) = mailparse::parse_headers(data).expect("the message received has a readable header");
    headers.iter().find(|h| h.get_key().eq_ignore_ascii_case(name)).map(|h| h.get_value_raw().to_vec())
}

/// The addresses (`addr-spec`) of the first field named `name`, as the mail address rules read
/// them, groups opened.
pub fn addresses(data: &[u8], name: &str) -> Vec<String> {
    let (headers, _) = mailparse::parse_headers(data).expect("the message received has a readable header");
    let Some(h) = headers.iter().find(|h| h.get_key().eq_ignore_ascii_case(name)) else { return vec![] };
    let list = mailparse::addrparse_header(h).unwrap_or_else(|e| panic!("the field {name} received is no address list: {e}"));
    single_addresses(&list)
}

/// The addresses (`addr-spec`) of a field's text, as the mail address rules read them.
pub fn addresses_of_text(text: &str) -> Vec<String> {
    if text.trim().is_empty() {
        return vec![];
    }
    let list = mailparse::addrparse(text).unwrap_or_else(|e| panic!("{text:?} is no address list: {e}"));
    single_addresses(&list)
}

fn single_addresses(list: &mailparse::MailAddrList) -> Vec<String> {
    let mut out = Vec::new();
    for a in list.iter() {
        match a {
            mailparse::MailAddr::Single(s) => out.push(s.addr.clone()),
            mailparse::MailAddr::Group(g) => out.extend(g.addrs.iter().map(|s| s.addr.clone())),
        }
    }
    out
}

/// The message's body, its transfer encoding undone (7bit, 8bit, quoted-printable, base64).
pub fn decoded_body(data: &[u8]) -> Vec<u8> {
    let parsed = mailparse::parse_mail(data).expect("the message received parses");
    parsed.get_body_raw().expect("the message's body decodes")
}

/// The message's body as received, its transfer encoding not undone.
pub fn raw_body(data: &[u8]) -> Vec<u8> {
    let (_, at) = mailparse::parse_headers(data).expect("the message received has a readable header");
    data[at..].to_vec()
}

/// The message ids (`<…>`) a field's value names, without their angle brackets, in order.
pub fn ids(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = value;
    while let Some(a) = rest.find('<') {
        let Some(b) = rest[a..].find('>') else { break };
        out.push(rest[a + 1..a + b].to_string());
        rest = &rest[a + b + 1..];
    }
    out
}

/// Every CR is followed by LF and every LF follows a CR.
pub fn only_crlf(bytes: &[u8]) -> bool {
    bytes.iter().enumerate().all(|(i, b)| match b {
        b'\r' => bytes.get(i + 1) == Some(&b'\n'),
        b'\n' => i > 0 && bytes[i - 1] == b'\r',
        _ => true,
    })
}

/// The name of the machine the tests run on, as its system names it; none when it cannot be read.
pub fn machine_name() -> Option<String> {
    for var in ["COMPUTERNAME", "HOSTNAME"] {
        if let Ok(v) = std::env::var(var) {
            if !v.trim().is_empty() {
                return Some(v.trim().to_string());
            }
        }
    }
    if let Ok(v) = std::fs::read_to_string("/etc/hostname") {
        if !v.trim().is_empty() {
            return Some(v.trim().to_string());
        }
    }
    let out = std::process::Command::new("hostname").output().ok()?;
    let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!v.is_empty()).then_some(v)
}

/// Whether `hay` holds `needle`, compared without case.
pub fn holds_without_case(hay: &[u8], needle: &str) -> bool {
    let hay = String::from_utf8_lossy(hay).to_lowercase();
    !needle.is_empty() && hay.contains(&needle.to_lowercase())
}

// ---------------------------------------------------------------------------------------------
// Personal items and the ledger
// ---------------------------------------------------------------------------------------------

/// The entity Carol's contact belongs to, in the persona's graph store.
pub const CAROL_ENTITY: &str = "entity:carol";

/// A message to Carol and Dave holding two personal items: the phone number in its subject, the
/// IBAN twice in its body.
pub fn with_personal_items(marker: &str) -> OutgoingMail {
    outgoing(CAROL, DAVE, &format!("{marker} call me at {PHONE}"), &format!("Pay to {IBAN}, I repeat: {IBAN}."))
}

/// Carol is a contact of the persona's graph store, found by her address, under her entity; Dave is
/// no contact.
pub async fn carol_is_a_contact(p: &Persona) {
    use sovereign_db::schema::{ChannelAddress, ChannelType, Contact};
    use sovereign_db::GraphDB;
    let mut carol = Contact::new("Carol".to_string(), false);
    carol.addresses.push(ChannelAddress { channel: ChannelType::Email, address: CAROL.to_string(), display_name: None, is_primary: true });
    carol.entity_id = Some(CAROL_ENTITY.to_string());
    p.db.create_contact(carol).await.expect("Carol's contact");
}

/// The persona's sharing ledger.
pub async fn ledger(p: &Persona) -> Vec<sovereign_db::schema::ShareRecord> {
    use sovereign_db::GraphDB;
    p.db.list_all_share_records().await.expect("the ledger is read")
}

/// The ledger's entries of [`with_personal_items`]'s two items to Carol and Dave, each as (record,
/// recipient); the test fails on an entry tied to neither Carol's contact nor Dave's address.
pub fn each_item_to_each_recipient(records: &[sovereign_db::schema::ShareRecord]) -> std::collections::BTreeSet<(String, String)> {
    records
        .iter()
        .map(|r| {
            let who = if r.to_entity_id == CAROL_ENTITY {
                "carol"
            } else if r.to_address.as_deref() == Some(DAVE) {
                "dave"
            } else {
                panic!("SN8: an entry is tied to neither Carol's contact nor Dave's address: {r:?}")
            };
            (r.pii_record_id.clone(), who.to_string())
        })
        .collect()
}

/// What [`each_item_to_each_recipient`] must give: each item to each recipient.
pub fn four_entries() -> std::collections::BTreeSet<(String, String)> {
    [
        (IBAN_RECORD, "carol"),
        (IBAN_RECORD, "dave"),
        (PHONE_RECORD, "carol"),
        (PHONE_RECORD, "dave"),
    ]
    .iter()
    .map(|(a, b)| (a.to_string(), b.to_string()))
    .collect()
}
