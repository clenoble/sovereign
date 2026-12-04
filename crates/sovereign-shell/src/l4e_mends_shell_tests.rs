//! **The mend placed with step L4e: the provider named as a person knows it** (plan
//! `v0.0.14-scope.md`, « L4 in steps, for the chain », step 6; spec ch. 13, C-COMMS at v2.0.211).
//!
//! The contract's words:
//! - CM27: « « Not recognized » lists its messages the same way, each with its address and « Sender
//!   not verified by {provider} » (CM24). **{provider} is named as a person knows it:** « Gmail » and
//!   « Fastmail » for the providers Sovereign knows, the identifier the account's configuration names
//!   for another, and « Sender not verified » alone when there is none. The model's provenance line
//!   (CM11) names them the same way. »
//! - CM11: « A message's provenance says when its sender was not verified (CM24): « sender not
//!   verified by {provider} », the provider named as the inbox names it (CM27: « Gmail », « Fastmail
//!   », else the account's configured identifier), or « sender not verified » alone where it is not
//!   known. »
//! - CM24: « Known in v0.0.14: `imap.gmail.com` by the name `mx.google.com`, `imap.fastmail.com` by
//!   the domain `messagingengine.com` ».
//!
//! As built at L4d, the inbox and the assistant's tools name the provider by its identifier: a
//! Fastmail account's stranger reads « Sender not verified by messagingengine.com ».
//!
//! **Against L4d's tests:** `c_comms_l4d_tests.rs` holds « Sender not verified by {provider} » with
//! `{provider}` the identifier her account's configuration names, for servers no table knows
//! (`imap.one.test` naming `mx.one.test`). That is « the identifier the account's configuration
//! names for another »: no conflict. The second test here holds the same for the model's line, and
//! the case of none. It passes before the mend (written 2026-11-28, on `main` at spec v2.0.211): it
//! is there so that the mend changes neither case.
//!
//! **How it is read** (the implementer may report a reading as wrong, not edit it):
//! - The fixture is a real fetch, as in L4d: the mail engine's recording IMAP server on loopback,
//!   named `imap.gmail.com` and `imap.fastmail.com` (the gate trusts a test authority for them and
//!   lets loopback through, through `App::mail_gate_config`). The accounts are written as the form
//!   writes them: for Gmail the configuration names `mx.google.com`, for Fastmail it names none (the
//!   form keeps a provider's name only, `account_form_step`'s `Add`); the server says who the provider
//!   is (`known_provider`).
//! - « In the inbox »: a line of « Not recognized » holds « Sender not verified by Gmail » or « …
//!   by Fastmail » in its strings, and the opened message's provenance line does too; no string of
//!   the tree, while the inbox is shown at any level the test visits, holds `messagingengine.com` or
//!   `mx.google.com`.
//! - « The model's provenance line »: what the tool `search_messages` writes for each message (CM11).
//!   It is read through her command `view_messages`, whose report in her chat is built from the same
//!   read of the same tool, with the same provenance words (CM25: « the provenance « sender not
//!   verified » (CM24) stays with its message »), over the persona's mail as the shell's host gives it
//!   (`MailHost::source`), and an orchestrator over a fake model wired as the shell wires its own (as
//!   L4a's tests reach the report). Her chat holds « sender not verified by Gmail » and « … by
//!   Fastmail », and no line holds either identifier.
//! - « Nothing when none »: an account of a server no table knows, whose configuration names no
//!   identifier: its stranger's line says « Sender not verified » and no string of that line holds «
//!   Sender not verified by »; her chat says « (sender not verified) » for it.
//!
//! **The seams:** L4a's, L4c's and L4d's (`App::mail_gate_config`, `install_mail_host`,
//! `fetch_mail`, `MailHost::source`, `Orchestrator::for_host_tests_with_model`,
//! `wire_new_orchestrator`). Nothing new.
//!
//! Each test is one launch of this binary in a child process, on a temporary profile of its own.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use accesskit::{Action, ActionRequest, NodeId, Role as AkRole, TreeId, TreeUpdate};
use chrono::{DateTime, Utc};
use sovereign_ai::docs_host::testing;
use sovereign_ai::Orchestrator;
use sovereign_comms::gate::{ConsentStore, GateConfig, PinnedProvider, Resolver, Roots, Server, Timeouts};
use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailCredentials, PasswordChoice};
use sovereign_comms::mail_for_model::MailSource;
use sovereign_comms::EmailAccountConfig;
use sovereign_core::auth::PersonaKind;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::GraphDB;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::first_run_tests::{launch, profile, shut_runtime, CHILD_VAR, H, W};
use super::{App, WindowContent, WindowKind};
use crate::gate_support::{Ca, LOOPBACK};
use crate::imap_server::ImapServer;

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= the contract's words

const GMAIL: &str = "Gmail";
const FASTMAIL: &str = "Fastmail";
const NOT_RECOGNIZED: &str = "Not recognized";

fn inbox_words(provider: &str) -> String {
    format!("Sender not verified by {provider}")
}

const INBOX_WORDS_NONE: &str = "Sender not verified";

fn model_words(provider: &str) -> String {
    format!("sender not verified by {provider}")
}

/// The identifiers a person does not know her provider by.
const IDENTIFIERS: &[&str] = &["messagingengine.com", "mx.google.com"];

// ======================================================================= the fixture

const PASSWORD: &str = "app-password-for-the-provider-tests";

fn ago_hours(h: i64) -> DateTime<Utc> {
    Utc::now() - chrono::Duration::hours(h)
}

fn mail(above: &[String], from: &str, to: &str, subject: &str, date: DateTime<Utc>, id: &str, body: &str) -> Vec<u8> {
    let mut out = String::new();
    for l in above {
        out.push_str(l);
        out.push_str("\r\n");
    }
    out.push_str(&format!(
        "From: {from}\r\nTo: {to}\r\nSubject: {subject}\r\nDate: {}\r\nMessage-ID: <{id}>\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\n{body}\r\n",
        date.to_rfc2822()
    ));
    out.into_bytes()
}

fn results(authserv: &str, dmarc: &str, domain: &str) -> String {
    format!("Authentication-Results: {authserv};\r\n\tdkim=pass header.d={domain} header.s=s1;\r\n\tdmarc={dmarc} header.from={domain}")
}

#[derive(Clone, Default)]
struct Asked(Arc<Mutex<Vec<String>>>);

struct Names {
    on_loopback: HashMap<String, Vec<IpAddr>>,
    asked: Asked,
}

#[async_trait::async_trait]
impl Resolver for Names {
    async fn resolve(&self, host: &str) -> std::io::Result<Vec<IpAddr>> {
        self.asked.0.lock().unwrap().push(host.to_string());
        self.on_loopback
            .get(&host.to_ascii_lowercase())
            .cloned()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, format!("no test address for {host}")))
    }
}

fn gate_config(ca_der: Vec<u8>, hosts: &[String], asked: Asked) -> GateConfig {
    let mut on_loopback = HashMap::new();
    for h in hosts {
        on_loopback.insert(h.clone(), vec![LOOPBACK]);
    }
    GateConfig {
        normal_roots: Roots::Only(vec![ca_der.clone()]),
        pinned: vec![PinnedProvider { hosts: hosts.to_vec(), roots: vec![ca_der] }],
        resolver: Arc::new(Names { on_loopback, asked }),
        timeouts: Timeouts { resolve: Duration::from_secs(5), connect: Duration::from_secs(10), read: Duration::from_secs(20) },
        allow_loopback_for_tests: true,
        ..GateConfig::builtin()
    }
}

fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.build_scene(W, H);
    }
}

fn until(app: &mut App, secs: u64, mut cond: impl FnMut(&mut App) -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < end {
        app.build_scene(W, H);
        if cond(app) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    cond(app)
}

fn area() -> std::path::PathBuf {
    crate::comms::mail_area(PersonaKind::Primary).expect("the persona's mail area")
}

fn write_account(app: &App, host: &str, port: u16, user: &str, provider: Option<&str>) {
    let key = app.account_key.as_ref().unwrap().derive_mail_store_key();
    let config =
        EmailAccountConfig { imap_host: host.to_string(), imap_port: port, smtp_host: String::new(), smtp_port: 0, username: user.to_string(), display_name: None };
    let id = AccountId::of(&config);
    MailAccounts::open(&area(), PersonaKind::Primary, key)
        .expect("setup: the accounts' configuration opens")
        .add(MailAccount { config, provider_identifier: provider.map(str::to_string), password: PasswordChoice::PerDevice })
        .expect("setup: the account is added");
    let creds = MailCredentials::open(&area(), PersonaKind::Primary, key, app.db.clone().unwrap()).expect("setup: the passwords open");
    app.rt.block_on(creds.keep(&id, PASSWORD, PasswordChoice::PerDevice)).expect("setup: her password is kept");
    ConsentStore::open(&area(), PersonaKind::Primary, app.account_key.as_ref().unwrap().derive_mail_consent_key())
        .expect("setup: the consents open")
        .add_account(Server { host: host.to_string(), port })
        .expect("setup: her consent is kept");
}

fn unlocked(tag: &str) -> App {
    let mut app = App::new();
    app.test_view = Some((W, H));
    let store: Arc<EncryptedGraphDB> = app.rt.block_on(testing::encrypted_memory_store(tag));
    app.account_key = Some(testing::account_key());
    app.db = Some(store.clone() as Arc<dyn GraphDB>);
    app.persona = Some(PersonaKind::Primary);
    app.install_document_service(store);
    if let Some(task) = app.migration_task.take() {
        let _ = app.rt.block_on(task);
    }
    app.wizard = None;
    app.locked = false;
    app.load_workspace_now();
    frames(&mut app, 3);
    app.notice = None;
    app.delete_notice = None;
    app.windows.clear();
    app
}

/// One account to fetch: its server's name, its login, the identifier its configuration names, and
/// the mail it holds.
struct Account {
    host: &'static str,
    user: &'static str,
    provider: Option<&'static str>,
    mail: Vec<Vec<u8>>,
}

struct Fixture {
    app: App,
    servers: Vec<ImapServer>,
}

fn logouts(servers: &[ImapServer]) -> Vec<usize> {
    servers.iter().map(|s| s.commands().iter().filter(|c| c.name == "LOGOUT").count()).collect()
}

/// Her accounts, each on its own recording server, fetched once.
fn with_accounts(tag: &str, accounts: Vec<Account>) -> Fixture {
    let mut app = unlocked(tag);
    let ca = Ca::root("C-COMMS L4e Mend Test Root", "C-COMMS L4e Mend Test Authority");
    let mut servers = Vec::new();
    for a in &accounts {
        let s = app.rt.block_on(ImapServer::start(a.host, ca.leaf_chain(a.host)));
        s.add_user(a.user, PASSWORD);
        for (i, m) in a.mail.iter().enumerate() {
            s.deliver(a.user, "INBOX", m, ago_hours(10 + i as i64));
        }
        write_account(&app, a.host, s.port(), a.user, a.provider);
        servers.push(s);
    }
    let hosts: Vec<String> = accounts.iter().map(|a| a.host.to_string()).collect();
    let der = ca.der();
    let asked = Asked::default();
    app.mail_gate_config = Arc::new(move || gate_config(der.clone(), &hosts, asked.clone()));
    app.mail_switch = true;
    app.install_mail_host();
    assert!(app.mail_host_installed(), "setup: the mail host is installed");
    let mut f = Fixture { app, servers };
    // Let a fetch the host may start by itself end, then fetch.
    let mut last = logouts(&f.servers);
    let mut since = Instant::now();
    let end = Instant::now() + Duration::from_secs(60);
    while Instant::now() < end && since.elapsed() < Duration::from_secs(2) {
        frames(&mut f.app, 1);
        std::thread::sleep(Duration::from_millis(15));
        let now = logouts(&f.servers);
        if now != last {
            last = now;
            since = Instant::now();
        }
    }
    let before = logouts(&f.servers);
    f.app.fetch_mail();
    let servers = &f.servers;
    let ok = until(&mut f.app, 60, |_| logouts(servers).iter().zip(&before).all(|(n, b)| n > b));
    assert!(ok, "setup: the fetch reached every account and ended");
    // The store holds every message the servers hold.
    let held: usize = f.servers.iter().map(|s| s.contents_snapshot().values().map(|(_, m)| m.len()).sum::<usize>()).sum();
    let key = f.app.account_key.as_ref().unwrap().derive_mail_store_key();
    let ok = until(&mut f.app, 60, |_| {
        sovereign_comms::mail::MailStore::open(&area(), PersonaKind::Primary, key).is_ok_and(|s| s.messages().len() == held)
    });
    assert!(ok, "setup: the fetch stored every message the servers hold ({held})");
    frames(&mut f.app, 20);
    f.app.notice = None;
    f
}

fn done(mut f: Fixture) {
    shut_runtime(&mut f.app);
    std::mem::forget(f);
}

// ======================================================================= the tree, as read

struct T {
    up: TreeUpdate,
}

impl T {
    fn of(app: &mut App) -> T {
        frames(app, 1);
        T { up: app.build_a11y_tree() }
    }
    fn node(&self, id: NodeId) -> Option<&accesskit::Node> {
        self.up.nodes.iter().find(|(i, _)| *i == id).map(|(_, n)| n)
    }
    fn spoken(&self, id: NodeId) -> String {
        crate::a11y_spoken::spoken_name(&self.up.nodes, id)
    }
    fn under(&self, from: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut stack = vec![from];
        while let Some(id) = stack.pop() {
            if out.contains(&id) {
                continue;
            }
            if let Some(n) = self.node(id) {
                out.push(id);
                for c in n.children().iter().rev() {
                    stack.push(*c);
                }
            }
        }
        out
    }
    fn reachable(&self) -> Vec<NodeId> {
        self.under(self.up.tree.as_ref().map(|t| t.root).unwrap_or(NodeId(0)))
    }
    fn strings_of(&self, id: NodeId) -> Vec<String> {
        let mut v = Vec::new();
        for i in self.under(id) {
            v.push(self.spoken(i));
            if let Some(n) = self.node(i) {
                v.extend(n.label().map(str::to_string));
                v.extend(n.value().map(str::to_string));
                v.extend(n.description().map(str::to_string));
            }
        }
        v
    }
    fn strings(&self) -> Vec<String> {
        self.reachable().into_iter().flat_map(|id| self.strings_of(id)).collect()
    }
    fn items(&self) -> Vec<NodeId> {
        self.reachable().into_iter().filter(|id| self.node(*id).is_some_and(|n| n.role() == AkRole::ListItem)).collect()
    }
    fn item_holding(&self, part: &str) -> Option<NodeId> {
        self.items().into_iter().find(|id| self.spoken(*id).contains(part))
    }
    fn dump(&self) -> String {
        self.reachable()
            .iter()
            .map(|id| format!("{id:?} {:?} {:?} {:?}", self.node(*id).unwrap().role(), self.spoken(*id), self.node(*id).unwrap().description()))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn no_identifier(t: &T, where_: &str) {
    for s in t.strings() {
        for id in IDENTIFIERS {
            assert!(!s.contains(id), "CM27: {where_}: the provider is named as a person knows it, never « {id} »: {s:?}");
        }
    }
}

fn click(app: &mut App, id: NodeId) {
    app.a11y_action(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: id, data: None });
    frames(app, 3);
}

fn open_not_recognized(app: &mut App) -> T {
    app.key_pressed(&Key::Character("i".into()), Some("i"), ModifiersState::empty());
    frames(app, 3);
    let t = T::of(app);
    no_identifier(&t, "the inbox's list");
    let entry = t.items().into_iter().find(|id| t.spoken(*id).starts_with(NOT_RECOGNIZED)).unwrap_or_else(|| panic!("setup: « {NOT_RECOGNIZED} »:\n{}", t.dump()));
    click(app, entry);
    T::of(app)
}

/// The strings of the line of « Not recognized » whose subject is `subject`.
fn line(t: &T, subject: &str) -> Vec<String> {
    let id = t.item_holding(subject).unwrap_or_else(|| panic!("setup: the line of « {subject} »:\n{}", t.dump()));
    t.strings_of(id)
}

// ======================================================================= the model's line, through her report

/// An orchestrator over a fake model that classifies every request as `view_messages`, wired as
/// the shell wires its own, reading the persona's mail as the shell's host gives it.
fn install_fake_model(app: &mut App) {
    let mail: Arc<dyn MailSource> = app.mail_host.as_ref().expect("the mail host").source();
    let answer = serde_json::json!({ "action": "view_messages", "target": null, "confidence": 0.97 }).to_string();
    let db = app.db.clone().unwrap();
    let generate: Arc<dyn Fn(&str, u32) -> anyhow::Result<String> + Send + Sync> = Arc::new(move |_p: &str, _m: u32| Ok(answer.clone()));
    let paths = crate::crypto::orchestrator_state_paths(app.persona);
    let mut o = Orchestrator::for_host_tests_with_model(db, app.orch_tx.clone(), paths, 4096, generate);
    let (orch, dc, ic, ak, docs) =
        (app.orch.clone(), app.decision_rx_cell.clone(), app.injection_decision_rx_cell.clone(), app.account_key.clone(), app.docs.clone());
    app.rt.block_on(async move {
        super::wire_new_orchestrator(&mut o, &dc, &ic, &ak, &docs).await;
        o.set_mail_source(mail);
        *orch.lock().await = Some(Arc::new(o));
    });
}

fn chat_lines(app: &App) -> Vec<String> {
    app.windows
        .iter()
        .filter_map(|w| match &w.content {
            WindowContent::Chat(c) => Some(c.msgs.iter().flat_map(|m| m.text.lines().map(str::to_string)).collect::<Vec<_>>()),
            _ => None,
        })
        .flatten()
        .collect()
}

fn chat_len(app: &App) -> usize {
    app.windows
        .iter()
        .find_map(|w| match &w.content {
            WindowContent::Chat(c) => Some(c.msgs.len()),
            _ => None,
        })
        .unwrap_or(0)
}

/// Her request « show my messages », and the report it brings to her chat.
fn her_report(app: &mut App) -> Vec<String> {
    if app.windows.iter().any(|w| matches!(w.content, WindowContent::Inbox(_))) {
        app.key_pressed(&Key::Named(NamedKey::Escape), None, ModifiersState::empty());
        frames(app, 3);
    }
    install_fake_model(app);
    app.focus_or_toggle(WindowKind::Chat);
    frames(app, 3);
    let before = chat_len(app);
    app.dispatch_chat("show my messages".into());
    let ok = until(app, 30, |a| chat_len(a) > before + 1 || chat_lines(a).iter().any(|l| l.contains("not verified")));
    assert!(ok, "setup: the report reached her chat: {:#?}", chat_lines(app));
    frames(app, 5);
    chat_lines(app)
}

// ======================================================================= the scenarios

mod scenarios {
    use super::*;

    const S_GMAIL: &str = "Gmail prize waiting";
    const S_FASTMAIL: &str = "Fastmail notice pending";
    const S_CAROL: &str = "Hello from Carol";

    /// CM27, CM11: a Gmail and a Fastmail account's strangers read « Sender not verified by Gmail »
    /// and « … by Fastmail » in the inbox, and the model's line names them the same way; never by
    /// their identifiers.
    pub(super) fn cm27_cm11_gmail_and_fastmail_named_as_a_person_knows_them() {
        let gmail = Account {
            host: "imap.gmail.com",
            user: "person@gmail.example",
            provider: Some("mx.google.com"),
            mail: vec![mail(&[results("mx.google.com", "fail", "prizes.test")], "Prizes <win@prizes.test>", "person@gmail.example", S_GMAIL, ago_hours(10), "g1@prizes.test", "Claim it now.")],
        };
        let fastmail = Account {
            host: "imap.fastmail.com",
            user: "person@fastmail.example",
            provider: None,
            mail: vec![
                mail(&[results("ams-mx-02.messagingengine.com", "fail", "bank.test")], "Bank <alerts@bank.test>", "person@fastmail.example", S_FASTMAIL, ago_hours(11), "f1@bank.test", "Your account."),
                mail(&[results("phl-mx-05.messagingengine.com", "pass", "good.test")], "Carol <carol@good.test>", "person@fastmail.example", S_CAROL, ago_hours(12), "f2@good.test", "Hello!"),
            ],
        };
        let mut f = with_accounts("l4e-mend-known", vec![gmail, fastmail]);
        let t = open_not_recognized(&mut f.app);
        let g = line(&t, S_GMAIL);
        assert!(g.iter().any(|s| s.contains(&inbox_words(GMAIL))), "CM27: a Gmail account's stranger: « {} »: {g:?}", inbox_words(GMAIL));
        let fm = line(&t, S_FASTMAIL);
        assert!(fm.iter().any(|s| s.contains(&inbox_words(FASTMAIL))), "CM27: a Fastmail account's stranger: « {} »: {fm:?}", inbox_words(FASTMAIL));
        assert!(t.item_holding(S_CAROL).is_none(), "setup: Fastmail's verdict by domain verified Carol:\n{}", t.dump());
        no_identifier(&t, "« Not recognized »'s lines");
        let id = t.item_holding(S_FASTMAIL).unwrap();
        click(&mut f.app, id);
        let t = T::of(&mut f.app);
        assert!(t.strings().iter().any(|s| s.contains(&inbox_words(FASTMAIL))), "CM27: the opened message's provenance line names Fastmail:\n{}", t.dump());
        no_identifier(&t, "an opened message");

        let report = her_report(&mut f.app);
        for p in [GMAIL, FASTMAIL] {
            assert!(report.iter().any(|l| l.contains(&model_words(p))), "CM11: the model's provenance line names « {p} » as the inbox does: {report:#?}");
        }
        for l in &report {
            for id in IDENTIFIERS {
                assert!(!l.contains(id), "CM11: the model's line names the provider as a person knows it, never « {id} »: {l:?}");
            }
        }
        done(f);
    }

    const S_THREE: &str = "Offer from three";
    const S_FOUR: &str = "Offer from four";

    /// CM27, CM11: another provider by the identifier her account names; nothing when it names none.
    pub(super) fn cm27_cm11_another_provider_by_its_identifier_and_none_when_none() {
        let three = Account {
            host: "imap.three.test",
            user: "person@three.test",
            provider: Some("mx.three.test"),
            mail: vec![mail(&[], "Shop <deals@shop.test>", "person@three.test", S_THREE, ago_hours(10), "t1@shop.test", "Buy.")],
        };
        let four = Account {
            host: "imap.four.test",
            user: "person@four.test",
            provider: None,
            mail: vec![mail(&[], "Club <news@club.test>", "person@four.test", S_FOUR, ago_hours(11), "t2@club.test", "Join.")],
        };
        let mut f = with_accounts("l4e-mend-other", vec![three, four]);
        let t = open_not_recognized(&mut f.app);
        let l3 = line(&t, S_THREE);
        assert!(l3.iter().any(|s| s.contains(&inbox_words("mx.three.test"))), "CM27: another provider by the identifier her account names: {l3:?}");
        let l4 = line(&t, S_FOUR);
        assert!(l4.iter().any(|s| s.contains(INBOX_WORDS_NONE)), "CM27: « {INBOX_WORDS_NONE} » alone when there is none: {l4:?}");
        assert!(!l4.iter().any(|s| s.contains("Sender not verified by")), "CM27: no provider named when there is none: {l4:?}");

        let report = her_report(&mut f.app);
        assert!(report.iter().any(|l| l.contains(&model_words("mx.three.test"))), "CM11: the configured identifier for another: {report:#?}");
        assert!(report.iter().any(|l| l.contains("(sender not verified)")), "CM11: « sender not verified » alone where it is not known: {report:#?}");
        done(f);
    }
}

// ======================================================================= the launches

macro_rules! launched {
    ($($name:ident),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                let p = profile();
                launch(module(), stringify!($name), p.path());
            }
        )*
    };
}

launched!(cm27_cm11_gmail_and_fastmail_named_as_a_person_knows_them, cm27_cm11_another_provider_by_its_identifier_and_none_when_none);

/// One launch, run by its parent test in a child process on a profile of its own.
#[test]
#[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    match scenario.as_str() {
        "cm27_cm11_gmail_and_fastmail_named_as_a_person_knows_them" => scenarios::cm27_cm11_gmail_and_fastmail_named_as_a_person_knows_them(),
        "cm27_cm11_another_provider_by_its_identifier_and_none_when_none" => scenarios::cm27_cm11_another_provider_by_its_identifier_and_none_when_none(),
        other => panic!("unknown scenario {other}"),
    }
}
