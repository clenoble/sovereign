//! The mail host (spec ch. 13, C-COMMS; ch. 02, LG): at every unlock, when mail is switched on
//! (CM23), the shell opens the persona's mail store, her accounts, their passwords and her consents,
//! opens her session on the mail gate, and gives the assistant the store as its mail source.
//! Switched off, it does none of it. The account form's gestures (CM26) and the fetch are done here.
//!
//! The one file of the shell where the mail engine is put together. Nothing here reaches a model:
//! the assistant reads the store only through its two mail tools (CM11), behind
//! `Orchestrator::set_mail_source`.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use sovereign_comms::channel::CommunicationChannel;
use sovereign_comms::channels::email::EmailChannel;
use sovereign_comms::config::EmailAccountConfig;
use sovereign_comms::gate::{AuthorityQuestion, ConsentKind, ConsentRecord, ConsentStore, Gate, GateConfig, GateLog, GateLogLine, Refusal, Server};
use sovereign_comms::mail::{
    known_provider, links, message_text, sender_name, AccountId, MailAccount, MailAccounts, MailAdditions, MailCredentials, MailStore,
    Nature, PasswordChoice as Kept, ProviderIdentifier, Sender, StoredBody, StoredMessage,
};
use sovereign_comms::mail_for_model::MailSource;
use sovereign_comms::pii_hook::{MailBodies, MailIngestHook};
use sovereign_core::auth::PersonaKind;

use super::App;
use crate::account_form::{AccountForm, AccountLine, PasswordChoice, ServerFacts, Step, REMOVED};
use crate::mail_inbox::{ContactView, Dialog, DialogKind, Entry, EntryKey, Filled, Level, Line, MailInbox, Opened, Step as InboxStep};

/// The port mail is read on: implicit TLS only (LG4).
const IMAP_PORT: u16 = 993;

/// How many messages one pass of the sweep analyses before the next (C-SWEEP SW1: bounded batches).
const SWEEP_BATCH: usize = 50;

/// Whether the gate's built-in configuration pins this server's authorities (LG4).
fn pinned(server: &str) -> bool {
    let s = server.trim().trim_end_matches('.').to_ascii_lowercase();
    GateConfig::builtin().pinned.iter().any(|p| p.hosts.iter().any(|h| h.eq_ignore_ascii_case(&s)))
}

// CM26: why a fetch failed, written for a person; nothing of a library's own notation.
const LOGIN_REFUSED: &str = "The server refused the address or the password.";
const CERTIFICATE: &str = "The server's certificate did not pass validation.";
const NO_ADDRESS: &str = "The server's name has no address.";
const NOT_REACHED: &str = "The server could not be reached.";
const NO_ANSWER: &str = "The server did not answer in time.";
const NOT_PUBLIC: &str = "The server's address is not a public address.";
/// Any other failure, Sovereign's own refusals among them, which happen before any connection.
const ANY_OTHER: &str = "This account could not be fetched.";
/// How much of the server's own text is quoted, as a folder's name is cut (CM8).
const SERVER_TEXT_BOUND: usize = 256;

/// Why a fetch failed, in the contract's words (CM26): the gate's refusal when there is one; else a
/// login the server refused, with its own text quoted when it gave one; else any other failure.
fn refusal_in_words(refusal: Option<&Refusal>, error: &sovereign_comms::CommsError) -> String {
    match refusal {
        Some(Refusal::Tls(_)) => return CERTIFICATE.to_string(),
        Some(Refusal::NameNotFound) => return NO_ADDRESS.to_string(),
        Some(Refusal::Unreachable) => return NOT_REACHED.to_string(),
        Some(Refusal::TimedOut) => return NO_ANSWER.to_string(),
        Some(Refusal::NotPublic) => return NOT_PUBLIC.to_string(),
        Some(_) => return ANY_OTHER.to_string(),
        None => {}
    }
    match error {
        sovereign_comms::CommsError::AuthFailed(text) => match server_text(text) {
            Some(t) => format!("{LOGIN_REFUSED} The server said: \u{ab} {t} \u{bb}"),
            None => LOGIN_REFUSED.to_string(),
        },
        _ => ANY_OTHER.to_string(),
    }
}

/// The server's own text in a refused login, as the IMAP library reports a NO or BAD answer
/// (`… info: Some("…")`): shown with the marks of a sender's text, cut at 256 characters. None when
/// the answer carries no text of the server's.
fn server_text(reported: &str) -> Option<String> {
    let start = reported.find("info: Some(\"")? + "info: Some(\"".len();
    let rest = &reported[start..];
    let end = rest.rfind("\")")?;
    let text = marked(&rest[..end].replace("\\\"", "\"").replace("\\\\", "\\"));
    if text.is_empty() {
        return None;
    }
    Some(match text.char_indices().nth(SERVER_TEXT_BOUND) {
        Some((at, _)) => format!("{}\u{2026}", &text[..at]),
        None => text,
    })
}

/// The authority the gate pins for a provider, in the words a person knows it by (LG4), if it
/// pins one for this server.
fn pinned_authority(server: &str) -> Option<&'static str> {
    if !pinned(server) {
        return None;
    }
    match server.trim().trim_end_matches('.').to_ascii_lowercase().as_str() {
        "imap.gmail.com" => Some("Google Trust Services"),
        "imap.fastmail.com" => Some("Let's Encrypt"),
        _ => None,
    }
}

/// Whether a server is on her own network (LG5): a private, loopback or link-local address, or a
/// name of her network (one label, `.local`, `.lan`, `.home`, `.internal`).
fn own_network(server: &str) -> bool {
    let s = server.trim().trim_end_matches('.');
    if let Ok(ip) = s.trim_start_matches('[').trim_end_matches(']').parse::<std::net::IpAddr>() {
        return match ip {
            std::net::IpAddr::V4(v) => v.is_private() || v.is_loopback() || v.is_link_local() || v.is_unspecified(),
            std::net::IpAddr::V6(v) => {
                v.is_loopback() || v.is_unspecified() || (v.segments()[0] & 0xfe00) == 0xfc00 || (v.segments()[0] & 0xffc0) == 0xfe80
            }
        };
    }
    let lower = s.to_ascii_lowercase();
    !lower.contains('.') || [".local", ".lan", ".home", ".internal"].iter().any(|t| lower.ends_with(t))
}

fn shown(c: Kept) -> PasswordChoice {
    match c {
        Kept::PerDevice => PasswordChoice::PerDevice,
        Kept::AccountWide => PasswordChoice::AccountWide,
    }
}

fn kept(c: PasswordChoice) -> Kept {
    match c {
        PasswordChoice::PerDevice => Kept::PerDevice,
        PasswordChoice::AccountWide => Kept::AccountWide,
    }
}

/// LG7: the gate's account, written in the open persona's session log by its one writer, never to
/// `tracing`. Since v2.0.214 that writer is the slot the shell opened at the unlock, and each line is
/// written as it comes; a shell set up without it (no unlock) writes through the orchestrator, and a
/// line that comes before the orchestrator exists waits for it.
pub(crate) struct ShellGateLog {
    orch: Arc<tokio::sync::Mutex<Option<Arc<sovereign_ai::Orchestrator>>>>,
    waiting: Mutex<Vec<String>>,
    slot: Mutex<Option<Arc<sovereign_ai::session_log::SessionLogSlot>>>,
}

impl ShellGateLog {
    /// From now on, the lines go to the session log the shell opened at the unlock.
    pub(crate) fn write_to(&self, slot: Arc<sovereign_ai::session_log::SessionLogSlot>) {
        *self.slot.lock().unwrap_or_else(|e| e.into_inner()) = Some(slot);
        self.write(None);
    }

    fn write(&self, line: Option<String>) {
        let mut waiting = self.waiting.lock().unwrap_or_else(|e| e.into_inner());
        waiting.extend(line);
        if let Some(slot) = self.slot.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            for l in waiting.drain(..) {
                slot.with_log(|log| log.log_action("mail gate", &l));
            }
            return;
        }
        if let Ok(cell) = self.orch.try_lock() {
            if let Some(o) = cell.as_ref() {
                for l in waiting.drain(..) {
                    o.log_mail_gate(&l);
                }
            }
        }
    }
}

impl GateLog for ShellGateLog {
    fn record(&self, line: GateLogLine) {
        self.write(Some(line.to_string()));
    }
}

/// The persona's mail, as the shell holds it while she is logged in.
#[derive(Clone)]
pub(crate) struct MailHost {
    store: MailStore,
    gate: Arc<Gate>,
    consents: ConsentStore,
    accounts: MailAccounts,
    credentials: Arc<MailCredentials>,
    persona: PersonaKind,
    /// The persona's personal-data ingest of a message (CM10), by patterns, under her account key.
    #[cfg_attr(not(test), allow(dead_code))]
    ingest: Arc<dyn MailIngestHook>,
    /// The idle sweep over her messages not yet analysed, started at the unlock (C-SWEEP SW1).
    sweep: Option<tokio::task::AbortHandle>,
    log: Arc<ShellGateLog>,
    /// What a fetch brings back for the shell: the gate's refusals, and sentences to say.
    refusals: Arc<Mutex<Vec<Refusal>>>,
    said: Arc<Mutex<Vec<String>>>,
    /// Why an account could not be fetched, by the account, until a fetch of it succeeds or a new
    /// password is saved for it (CM26, CM27).
    trouble: Arc<Mutex<HashMap<AccountId, String>>>,
    /// How many fetches have ended: the inbox shows what the last one brought.
    generation: Arc<AtomicU64>,
    /// The App's test seam, called inside each account's fetch with its server (CM8).
    fetch_fault: Arc<dyn Fn(&str) + Send + Sync>,
}

impl MailHost {
    /// The persona's store, where the assistant's mail tools read (CM11).
    pub(crate) fn source(&self) -> Arc<dyn MailSource> {
        Arc::new(self.store.clone())
    }

    /// The persona's message bodies, for her review of a value found in a message (C-SWEEP SW5).
    pub(crate) fn bodies(&self) -> Arc<dyn MailBodies> {
        Arc::new(self.store.clone())
    }

    /// CM20: the persona's accounts, as the form adds and deletes them.
    pub(crate) fn accounts(&self) -> Vec<MailAccount> {
        self.accounts.accounts()
    }

    /// LG2, LG6: the consents the persona gave, as the gate keeps them.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn consent_records(&self) -> Vec<ConsentRecord> {
        self.consents.records()
    }

    /// LG7: the log the shell gave this persona's session on the gate.
    /// LG7: the gate's lines, from now on, in the session log the shell opened at the unlock.
    pub(crate) fn gate_log_to(&self, slot: Arc<sovereign_ai::session_log::SessionLogSlot>) {
        self.log.write_to(slot);
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn gate_log(&self) -> Arc<dyn GateLog> {
        self.log.clone()
    }

    fn close(&self) {
        if let Some(sweep) = &self.sweep {
            sweep.abort();
        }
        self.gate.close_session(self.persona);
    }

    /// One account's fetch, through the gate, with the consent she gave by adding it (LG2). An
    /// account whose password is no longer found asks nothing of the server and says so once (CM22);
    /// the gate's refusal comes back for the shell (LG4).
    #[cfg_attr(not(test), allow(dead_code))]
    /// A fetch of `server` failed: said once as a status, and on its account's line with the time of
    /// the try (CM26, CM27).
    fn say_fetch_failed(&self, account: &AccountId, server: &str, why: &str) {
        let at = chrono::Local::now().format("%H:%M:%S");
        self.trouble.lock().unwrap_or_else(|e| e.into_inner()).insert(account.clone(), format!("{server} could not be fetched at {at}: {why}"));
        self.said.lock().unwrap_or_else(|e| e.into_inner()).push(format!("{server} could not be fetched: {why}"));
    }

    /// CM8: a fetch whose task ended on a fault, whatever it was, is said as failed; the inbox shows
    /// what the fetches brought.
    fn fetch_failed(&self, account: &AccountId, server: &str) {
        self.say_fetch_failed(account, server, ANY_OTHER);
        self.generation.fetch_add(1, Ordering::SeqCst);
    }

    /// A new password saved for this account: the failure its line told of was a fetch made with
    /// the password before (CM26).
    fn forget_trouble(&self, account: &AccountId) {
        self.trouble.lock().unwrap_or_else(|e| e.into_inner()).remove(account);
    }

    async fn fetch_account(&self, account: MailAccount, db: Arc<dyn sovereign_db::GraphDB>) {
        let id = AccountId::of(&account.config);
        let Some(password) = self.credentials.password(&id).await else {
            self.said.lock().unwrap_or_else(|e| e.into_inner()).push(REMOVED.to_string());
            return;
        };
        let server = Server { host: account.config.imap_host.clone(), port: account.config.imap_port };
        // A fetch never writes a consent: without hers, nothing is fetched (CM26).
        let Some(consent) = self.consents.account_consent(&server) else { return };
        let slot = Arc::new(Mutex::new(None));
        let mut channel = EmailChannel::new(account.config.clone(), db, password.to_string())
            .with_gate(self.gate.clone(), self.persona, consent)
            .with_mail_store(self.store.clone())
            .with_mail_ingest(self.ingest.clone())
            .with_refusal_slot(slot.clone());
        // CM24: the providers known by their server; otherwise the identifier her account names.
        let provider = known_provider(&account.config.imap_host).or_else(|| account.provider_identifier.clone().map(ProviderIdentifier::Name));
        if let Some(p) = provider {
            channel = channel.with_provider(p);
        }
        // The test seam: a fault here stands for one of the engine's (CM8).
        (self.fetch_fault)(&account.config.imap_host);
        let fetched = match channel.connect().await {
            Ok(()) => channel.sync().await,
            Err(e) => Err(e),
        };
        let server = account.config.imap_host.clone();
        match fetched {
            Ok(r) => {
                self.forget_trouble(&id);
                // CM19: how many arrived, and for which account; no subject, no name.
                if r.new_messages > 0 {
                    let n = r.new_messages;
                    let what = if n == 1 { "1 new message".to_string() } else { format!("{n} new messages") };
                    self.said.lock().unwrap_or_else(|e| e.into_inner()).push(format!("{what} for {}", account.config.username));
                }
            }
            Err(e) => {
                let refusal = slot.lock().unwrap_or_else(|e| e.into_inner()).take();
                match refusal {
                    Some(Refusal::NewAuthority(q)) => self.refusals.lock().unwrap_or_else(|e| e.into_inner()).push(Refusal::NewAuthority(q)),
                    other => {
                        let why = refusal_in_words(other.as_ref(), &e);
                        self.say_fetch_failed(&id, &server, &why);
                    }
                }
            }
        }
        self.generation.fetch_add(1, Ordering::SeqCst);
    }
}

/// Gives an orchestrator the persona's mail source, when the shell holds one (an orchestrator
/// built after the unlock, at its first use), and the gate's lines that waited for it (LG7).
pub(crate) fn give_mail_source(host: &Option<MailHost>, o: &sovereign_ai::Orchestrator) {
    if let Some(h) = host {
        o.set_mail_source(h.source());
        let waiting: Vec<String> = h.log.waiting.lock().unwrap_or_else(|e| e.into_inner()).drain(..).collect();
        for l in waiting {
            o.log_mail_gate(&l);
        }
    }
}

impl App {
    /// At every unlock, after the document service: with the switch on, the persona's mail store,
    /// accounts, passwords and consents are opened, her session on the gate is opened, and the
    /// orchestrator already built is given the store as its mail source. With it off, nothing is
    /// opened or given.
    pub(crate) fn install_mail_host(&mut self) {
        if let Some(old) = self.mail_host.take() {
            old.close();
        }
        self.comms_form = None;
        if !self.mail_switch {
            return;
        }
        let (Some(key), Some(persona), Some(db)) = (self.account_key.clone(), self.persona, self.db.clone()) else {
            return;
        };
        let Some(base) = crate::comms::mail_area(persona) else {
            return;
        };
        let store_key = key.derive_mail_store_key();
        let opened = (
            MailStore::open(&base, persona, store_key),
            MailAccounts::open(&base, persona, store_key),
            MailCredentials::open(&base, persona, store_key, db.clone()),
            ConsentStore::open(&base, persona, key.derive_mail_consent_key()),
        );
        let (Ok(store), Ok(accounts), Ok(credentials), Ok(consents)) = opened else {
            // Not said in the log: nothing of the persona's mail is named there.
            return;
        };
        let gate = Arc::new(Gate::new((self.mail_gate_config)()));
        let log = Arc::new(ShellGateLog { orch: self.orch.clone(), waiting: Mutex::new(Vec::new()), slot: Mutex::new(self.session_log_slot.clone()) });
        gate.open_session(consents.clone(), log.clone());
        let ingest: Arc<dyn MailIngestHook> = Arc::new(sovereign_ai::pii::mail::RegexMailIngest::new(db, key.clone()));
        // C-SWEEP SW1: once the session is open, the messages not yet analysed are swept, in
        // bounded batches; a fetch scans what it brings and retries the rest (CM10).
        let sweep = {
            let (store, ingest) = (store.clone(), ingest.clone());
            self.rt
                .spawn(async move {
                    loop {
                        let pass = store.sweep_unanalysed(&*ingest, SWEEP_BATCH).await;
                        if !pass.remaining || pass.analysed.is_empty() {
                            break;
                        }
                    }
                })
                .abort_handle()
        };
        let host = MailHost {
            store,
            gate,
            consents,
            accounts,
            credentials: Arc::new(credentials),
            persona,
            ingest,
            sweep: Some(sweep),
            log,
            refusals: Arc::new(Mutex::new(Vec::new())),
            said: Arc::new(Mutex::new(Vec::new())),
            trouble: Arc::new(Mutex::new(HashMap::new())),
            generation: Arc::new(AtomicU64::new(0)),
            fetch_fault: self.mail_fetch_fault.clone(),
        };
        let cell = self.orch.clone();
        let source = host.source();
        self.rt.block_on(async move {
            if let Some(o) = cell.lock().await.as_ref() {
                o.set_mail_source(source);
            }
        });
        self.mail_host = Some(host);
    }

    /// Whether this shell holds a mail engine for the open persona.
    #[cfg(test)]
    pub(crate) fn mail_host_installed(&self) -> bool {
        self.mail_host.is_some()
    }

    /// Whether the mail account form is shown.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn mail_account_form_open(&self) -> bool {
        self.comms_form.as_ref().is_some_and(|f| f.shown())
    }

    /// The form's lines: each account, where its password is kept, the authority its connection
    /// trusts once known (LG4), and whether its password is still found here (CM22).
    pub(crate) fn account_lines(&self) -> Vec<AccountLine> {
        let Some(host) = &self.mail_host else { return Vec::new() };
        let records = host.consents.records();
        host.accounts()
            .into_iter()
            .map(|a| {
                let id = AccountId::of(&a.config);
                let removed = self.rt.block_on(host.credentials.password(&id)).is_none();
                let server = a.config.imap_host.clone();
                // CM26: a pinned provider names its pinned authority from the moment it is added;
                // another server, the authority kept for it at its first connection.
                let authority = pinned_authority(&server).map(str::to_string).or_else(|| {
                    records.iter().find_map(|r| match &r.kind {
                        ConsentKind::Authority { host: h, name } if h.eq_ignore_ascii_case(&server) => Some(name.clone()),
                        _ => None,
                    })
                });
                let trouble = host.trouble.lock().unwrap_or_else(|e| e.into_inner()).get(&id).cloned();
                AccountLine { address: a.config.username.clone(), server, choice: shown(a.password), authority, removed, trouble }
            })
            .collect()
    }

    /// CM26, CM22: a fetch of every account of the open persona, on the runtime. An account a new
    /// authority's question waits on asks nothing of its server until she answers (LG4). No gesture
    /// of the shell calls it yet: the inbox's step does (L4d).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn fetch_mail(&mut self) {
        let (Some(host), Some(db)) = (self.mail_host.clone(), self.db.clone()) else { return };
        // CM27: a fetch that begins removes what the last one said, also when it says nothing.
        self.mail_said.clear();
        let waiting = self.comms_form.as_ref().and_then(|f| f.waiting_server().map(str::to_ascii_lowercase));
        for account in host.accounts() {
            if waiting.as_deref() == Some(account.config.imap_host.to_ascii_lowercase().as_str()) {
                continue;
            }
            let (h, db) = (host.clone(), db.clone());
            let server = account.config.imap_host.clone();
            let id = AccountId::of(&account.config);
            let fetch = self.rt.spawn(async move { h.fetch_account(account, db).await });
            // CM8: a fetch that fails is said, whatever made it fail: a fault that ends the task
            // is said as a failure of that account's fetch, on its line and once as a status.
            let h = host.clone();
            self.rt.spawn(async move {
                if let Err(e) = fetch.await {
                    if e.is_panic() {
                        h.fetch_failed(&id, &server);
                    }
                }
            });
        }
    }

    /// LG4, CM26: the gate refused a fetch for a new authority; her question, on top.
    pub(crate) fn mail_authority_question(&mut self, question: AuthorityQuestion) {
        match &mut self.comms_form {
            Some(f) => f.ask_authority(question),
            None => self.comms_form = Some(AccountForm::asking(question)),
        }
    }

    /// Each frame: what the fetches brought back, and what the form says of the server typed.
    pub(crate) fn mail_host_drain(&mut self) {
        let Some(host) = self.mail_host.clone() else { return };
        let refusals: Vec<Refusal> = host.refusals.lock().unwrap_or_else(|e| e.into_inner()).drain(..).collect();
        for r in refusals {
            if let Refusal::NewAuthority(q) = r {
                self.mail_authority_question(q);
            }
        }
        let said: Vec<String> = host.said.lock().unwrap_or_else(|e| e.into_inner()).drain(..).collect();
        let heard = !said.is_empty();
        for s in said {
            self.mail_say(s);
        }
        // CM27: the inbox closed, what was said about mail leaves with it.
        let inbox_open = self.windows.iter().any(|w| matches!(w.content, crate::app::WindowContent::Inbox(_)));
        if self.mail_inbox_was_open && !inbox_open {
            self.mail_said.clear();
        }
        self.mail_inbox_was_open = inbox_open;
        // CM26: the open form's lines are read again after a fetch said something.
        if heard {
            self.account_lines_again();
        }
        // LG7: the gate's lines that waited for the orchestrator, written when it is free.
        host.log.write(None);
        self.mail_inbox_refresh();
        if let Some(f) = &mut self.comms_form {
            let facts = f.typed_server().map(|s| ServerFacts {
                provider_known: known_provider(s).is_some(),
                pinned: pinned(s),
                own_network: own_network(s),
            });
            f.set_facts(facts.unwrap_or_default());
        }
    }

    /// What the form asked: the host does it, and the form shows its outcome.
    pub(crate) fn account_form_step(&mut self, step: Step) {
        let Some(host) = self.mail_host.clone() else {
            if matches!(step, Step::Close | Step::Refuse) {
                self.comms_form = None;
            }
            return;
        };
        match step {
            Step::None => {}
            Step::Close => self.comms_form = None,
            Step::Add { address, server, password, choice } => {
                let config = EmailAccountConfig {
                    imap_host: server.clone(),
                    imap_port: IMAP_PORT,
                    smtp_host: String::new(),
                    smtp_port: 0,
                    // A known limit of v0.0.14: the address is the login.
                    username: address,
                    display_name: None,
                };
                let id = AccountId::of(&config);
                let provider_identifier = match known_provider(&server) {
                    Some(ProviderIdentifier::Name(n)) => Some(n),
                    _ => None,
                };
                let account = MailAccount { config, provider_identifier, password: kept(choice) };
                let done = host
                    .accounts
                    .add(account)
                    .map_err(|e| e.to_string())
                    .and_then(|_| self.rt.block_on(host.credentials.keep(&id, &password, kept(choice))).map_err(|e| e.to_string()))
                    // Adding is her consent (LG2), written now and only now.
                    .and_then(|_| host.consents.add_account(Server { host: server, port: IMAP_PORT }).map(|_| ()).map_err(|e| format!("{e:?}")));
                self.after_account_step(done);
            }
            Step::SavePassword { index, password, choice } => {
                let Some(mut account) = host.accounts().get(index).cloned() else { return };
                let id = AccountId::of(&account.config);
                // CM26: the failure on its line told of the password before; nothing connects.
                host.forget_trouble(&id);
                let done = self.rt.block_on(host.credentials.keep(&id, &password, kept(choice))).map_err(|e| e.to_string()).and_then(|_| {
                    account.password = kept(choice);
                    host.accounts.add(account).map_err(|e| e.to_string())
                });
                self.after_account_step(done);
            }
            Step::Delete(index) => {
                let Some(account) = host.accounts().get(index).cloned() else { return };
                let id = AccountId::of(&account.config);
                let server = Server { host: account.config.imap_host.clone(), port: account.config.imap_port };
                let password = match account.password {
                    Kept::AccountWide => self.rt.block_on(host.credentials.forget_everywhere(&id)).map_err(|e| e.to_string()),
                    Kept::PerDevice => host.credentials.forget_on_device(&id).map_err(|e| e.to_string()),
                };
                let done = password
                    .and_then(|_| host.store.delete_account(&id).map_err(|e| e.to_string()))
                    .and_then(|_| match host.consents.account_consent(&server) {
                        Some(c) => host.consents.delete_account(&c).map_err(|e| format!("{e:?}")),
                        None => Ok(()),
                    })
                    .and_then(|_| host.accounts.remove(&id).map_err(|e| e.to_string()));
                // CM26: deleting an account forgets its failure line as well.
                if done.is_ok() {
                    host.forget_trouble(&id);
                }
                self.after_account_step(done);
            }
            Step::Refuse => self.after_authority(),
            Step::Trust(q) => {
                if let Err(e) = host.consents.accept_authority(&q) {
                    if let Some(f) = &mut self.comms_form {
                        f.set_status(Some(format!("The authority could not be kept: {e:?}")));
                    }
                }
                self.after_authority();
            }
        }
    }

    fn after_account_step(&mut self, done: Result<(), String>) {
        let lines = self.account_lines();
        if let Some(f) = &mut self.comms_form {
            f.set_lines(lines);
            match done {
                Ok(()) => f.back_to_list(),
                Err(e) => f.set_status(Some(format!("Not saved: {e}"))),
            }
        }
        // CM27: Settings › Comms follows an account added or deleted while it is open.
        self.rebuild_settings_windows();
    }

    fn after_authority(&mut self) {
        let Some(f) = &mut self.comms_form else { return };
        f.dialog_answered();
        if !f.shown() {
            self.comms_form = None;
        }
        // CM26: her answer is a step on an account; the open form's lines show it at once.
        self.account_lines_again();
    }

    /// The open form's lines read again (CM26).
    fn account_lines_again(&mut self) {
        if !self.comms_form.as_ref().is_some_and(|f| f.shown()) {
            return;
        }
        let lines = self.account_lines();
        if let Some(f) = &mut self.comms_form {
            f.set_lines(lines);
        }
    }

    /// A sentence about mail, said once as its own status and drawn in the inbox (CM27).
    pub(crate) fn mail_say(&mut self, sentence: String) {
        self.mail_said_count += 1;
        self.mail_said.push((sentence, self.mail_said_count));
    }

    /// A sentence a gesture in the inbox said: it removes what was said before it (CM27).
    fn mail_gesture_say(&mut self, sentence: String) {
        self.mail_said.clear();
        self.mail_say(sentence);
    }
}

/// A sender's text as one line of the inbox, a name or an address: control and direction-override
/// characters shown as marks, never obeyed (CM19b); its line breaks and runs of spaces as single
/// spaces. For what is shown only: an address is kept, compared and opened as written.
pub(crate) fn marked(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let direction = matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}');
        if c.is_whitespace() {
            out.push(' ');
        } else if c.is_control() || direction {
            out.push_str(&format!("[U+{:04X}]", c as u32));
        } else {
            out.push(c);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A message's text as the inbox shows it: its line breaks kept, every other control or
/// direction-override character a mark (CM19b).
fn marked_body(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.replace("\r\n", "\n").chars() {
        let direction = matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}');
        if c == '\n' || c == '\t' {
            out.push(c);
        } else if c.is_control() || direction {
            out.push_str(&format!("[U+{:04X}]", c as u32));
        } else {
            out.push(c);
        }
    }
    out.trim_end().to_string()
}

/// The characters of a folder's name shown in a too-large message's line (CM27).
const FOLDER_NAME_BOUND: usize = 256;

/// CM8 (v2.0.218): a message that cannot be read safely, in its place and opened.
const NOT_READ_SAFELY_LINE: &str = "could not be read safely";
const NOT_READ_SAFELY: &str = "This message could not be read safely. Its original is kept.";

/// Whether Sovereign can show an attachment's text (v0.0.14: a text part only).
fn has_text(a: &sovereign_comms::mail::Attachment) -> bool {
    a.content_type.to_ascii_lowercase().starts_with("text/")
}

fn day(m: &StoredMessage) -> String {
    m.received_at.map(|d| d.format("%Y-%m-%d %H:%M").to_string()).unwrap_or_else(|| "date not known".into())
}

fn nature_word(n: Nature) -> &'static str {
    match n {
        Nature::Person => "Person",
        Nature::Organisation => "Organisation",
        Nature::Automatic => "Automatic",
    }
}

fn unread(m: &StoredMessage) -> bool {
    !matches!(m.sender, Sender::Hers) && !m.read_on_server && !m.read_here
}

impl App {
    /// LG7, at closing: the gate's lines that still wait are written, the orchestrator's lock waited
    /// for, so that a request that left is never without its account.
    pub(crate) fn flush_mail_gate_log(&mut self) {
        let Some(host) = &self.mail_host else { return };
        let log = host.log.clone();
        let cell = self.orch.clone();
        self.rt.block_on(async move {
            // Bounded (the laptop's remark at L4d): a turn still running when she quits does not
            // hold the window open; its lines are then not written.
            let Ok(guard) = tokio::time::timeout(super::EXIT_CLOSE_BOUND, cell.lock()).await else { return };
            if let Some(o) = guard.as_ref() {
                let waiting: Vec<String> = log.waiting.lock().unwrap_or_else(|e| e.into_inner()).drain(..).collect();
                for l in waiting {
                    o.log_mail_gate(&l);
                }
            }
        });
    }

    /// What a token of the persona's vault is shown as (CM10): its label.
    fn shown_text(&self, tokenised: &str) -> String {
        if self.mail_vault.borrow().is_none() {
            let records = match &self.db {
                Some(db) => self.rt.block_on(db.list_pii_records(None, None, None)).unwrap_or_default(),
                None => Vec::new(),
            };
            self.mail_vault.replace(Some(records));
        }
        let vault = self.mail_vault.borrow();
        sovereign_ai::pii::mail::body_for_display(tokenised, vault.as_deref().unwrap_or_default())
    }

    fn shown_field(&self, body: Option<StoredBody>, none: &str) -> String {
        match body {
            Some(StoredBody::Tokenised(t)) => marked(&self.shown_text(&t)),
            Some(StoredBody::NotScanned) => "Not yet scanned".into(),
            Some(StoredBody::NoText) | None => none.into(),
        }
    }

    fn sender_shown(&self, host: &MailHost, m: &StoredMessage) -> String {
        if matches!(m.sender, Sender::Hers) {
            return "You".into();
        }
        let raw = host.store.original(&m.identity).ok();
        let name = raw.as_deref().and_then(sender_name).map(|n| marked(&n));
        name.or_else(|| raw.as_deref().and_then(sovereign_comms::mail::sender_address).map(|a| marked(&a))).unwrap_or_else(|| "Unknown sender".into())
    }

    /// CM27: the list, her contacts in the crate's order (CM18), then « Not recognized ».
    fn inbox_entries(&self) -> Vec<Entry> {
        let Some(host) = &self.mail_host else { return Vec::new() };
        let Some(db) = self.db.clone() else { return Vec::new() };
        let additions = self.rt.block_on(MailAdditions::new(db).read()).unwrap_or_default();
        let messages: Vec<StoredMessage> = host.store.messages().into_iter().filter(|m| !m.hidden).collect();
        let mut out = Vec::new();
        for e in host.store.inbox(&additions, chrono::Utc::now()).entries {
            let theirs: Vec<&StoredMessage> = messages.iter().filter(|m| m.sender == Sender::Contact(e.contact.clone())).collect();
            let latest = theirs.iter().max_by_key(|m| m.received_at).copied();
            let mut parts = vec![latest.map(|m| self.sender_shown(host, m)).unwrap_or_else(|| marked(&e.address)), marked(&e.address)];
            let n = theirs.iter().filter(|m| unread(m)).count();
            if n > 0 {
                parts.push(format!("{n} unread"));
            }
            if e.favourite {
                parts.push("Favourite".into());
            }
            if let Some(nature) = additions.nature(&e.contact) {
                parts.push(nature_word(nature).into());
            }
            out.push(Entry { key: EntryKey::Contact(e.address.clone()), name: parts.join(", ") });
        }
        let strangers = messages.iter().filter(|m| matches!(m.sender, Sender::NotVerified { .. })).count();
        // Listed while it holds mail, hidden included, so that its hidden messages stay reachable (CM28).
        let any = host.store.messages().iter().any(|m| matches!(m.sender, Sender::NotVerified { .. }));
        if any {
            let what = if strangers == 1 { "1 message".to_string() } else { format!("{strangers} messages") };
            out.push(Entry { key: EntryKey::NotRecognized, name: format!("Not recognized, {what}") });
        }
        // CM27: after « Not recognized », the messages too large to fetch, while any exists.
        let large = host.store.all_too_large().len();
        if large > 0 {
            let name = if large == 1 { "1 message too large".to_string() } else { format!("Messages too large, {large}") };
            out.push(Entry { key: EntryKey::TooLarge, name });
        }
        out
    }

    /// CM27: one line per message too large to fetch, its size, the date the server gives, its
    /// folder and its account. It has no identity, so nothing it wrote is read or shown.
    fn too_large_lines(&self) -> Vec<Line> {
        let Some(host) = &self.mail_host else { return Vec::new() };
        let accounts = host.accounts();
        let mut large = host.store.all_too_large();
        large.sort_by(|a, b| b.2.date.cmp(&a.2.date));
        large
            .into_iter()
            .map(|(account, folder, t)| {
                let account = accounts.iter().find(|a| AccountId::of(&a.config) == account).map(|a| a.config.username.clone()).unwrap_or_default();
                // The folder's name is the server's, neither hers nor ours: whole up to 256 characters,
                // past them cut on a character and ended with « … », then with a sender's text's marks.
                // Decision made by Claude Fable 5.2 (2026-11-30), based on principles set by the project
                // owner (2026-11-14).
                let folder = if folder.chars().count() > FOLDER_NAME_BOUND {
                    format!("{}\u{2026}", folder.chars().take(FOLDER_NAME_BOUND).collect::<String>())
                } else {
                    folder
                };
                let folder = marked(&folder);
                let name = format!(
                    "A message too large to fetch: {:.1} MB, received {}, in {folder} ({account})",
                    t.size as f64 / 1_000_000.0,
                    t.date.format("%Y-%m-%d %H:%M")
                );
                Line { id: Vec::new(), name, extra: String::new() }
            })
            .collect()
    }

    /// The messages of an entry, newest first by the date the server received them (CM25).
    fn inbox_messages(&self, key: &EntryKey) -> Vec<StoredMessage> {
        self.entry_messages(key, false)
    }

    /// The messages of an entry, hidden on this device or not, newest first.
    fn entry_messages(&self, key: &EntryKey, hidden: bool) -> Vec<StoredMessage> {
        let Some(host) = &self.mail_host else { return Vec::new() };
        let mut v: Vec<StoredMessage> = host
            .store
            .messages()
            .into_iter()
            .filter(|m| m.hidden == hidden)
            .filter(|m| match key {
                EntryKey::NotRecognized => matches!(m.sender, Sender::NotVerified { .. }),
                EntryKey::TooLarge => false,
                EntryKey::Contact(address) => match &m.sender {
                    Sender::Contact(c) => *c == host.store.contact_identity(address),
                    Sender::Hers => m.sent_by_her && m.recipients.iter().any(|r| r == address),
                    Sender::NotVerified { .. } => false,
                },
            })
            .collect();
        v.sort_by(|a, b| b.received_at.cmp(&a.received_at));
        v
    }

    fn inbox_lines(&self, key: &EntryKey) -> Vec<Line> {
        if *key == EntryKey::TooLarge {
            return self.too_large_lines();
        }
        let Some(host) = &self.mail_host else { return Vec::new() };
        let accounts = host.accounts();
        let two = accounts.len() > 1;
        let additions = self.additions_now();
        let threads = self.live_threads();
        self.inbox_messages(key)
            .iter()
            .map(|m| {
                let mut parts = vec![self.sender_shown(host, m), self.shown_field(host.store.subject(&m.identity), "(no subject)"), day(m)];
                if unread(m) {
                    parts.push("unread".into());
                }
                // CM8: its line ends so; nothing it wrote past what the walk read is shown.
                if m.unsafe_to_read {
                    parts.push(NOT_READ_SAFELY_LINE.into());
                }
                let mut extra = Vec::new();
                if let Sender::NotVerified { address } = &m.sender {
                    extra.push(address.as_deref().map(marked).unwrap_or_else(|| "no address".into()));
                    extra.push(self.not_verified_line(host, m));
                }
                if two {
                    if let Some(a) = accounts.iter().find(|a| AccountId::of(&a.config) == m.account) {
                        extra.push(a.config.username.clone());
                    }
                }
                // CM28: where it is filed, by her or by her rule (CM17).
                if let Some(t) = host.store.filed(&additions, &m.identity) {
                    extra.push(format!("In {}", Self::thread_name(&threads, &t)));
                }
                Line { id: m.identity.as_bytes().to_vec(), name: parts.join(", "), extra: extra.join(", ") }
            })
            .collect()
    }

    fn not_verified_line(&self, host: &MailHost, m: &StoredMessage) -> String {
        match host.store.provider_of(&m.account) {
            Some(p) => format!("Sender not verified by {p}"),
            None => "Sender not verified".into(),
        }
    }

    /// CM27: a message, opened; she opened it here, so it is read here (CM2).
    fn inbox_opened(&self, id: &[u8]) -> Option<Opened> {
        let host = self.mail_host.as_ref()?;
        let m = host.store.messages().into_iter().find(|m| m.identity.as_bytes() == id)?;
        let _ = host.store.mark_read_here(&m.identity);
        let raw = host.store.original(&m.identity).ok();
        let accounts = host.accounts();
        let account = accounts.iter().find(|a| AccountId::of(&a.config) == m.account).map(|a| a.config.username.clone()).unwrap_or_default();
        let from = match &m.sender {
            Sender::Hers => format!("From: You ({account})"),
            _ => {
                let address = raw.as_deref().and_then(sovereign_comms::mail::sender_address).unwrap_or_default();
                format!("From: {} <{}>", self.sender_shown(host, &m), marked(&address))
            }
        };
        let mut parts = vec![from];
        if matches!(m.sender, Sender::NotVerified { .. }) {
            parts.push(self.not_verified_line(host, &m));
        }
        parts.push(format!("To: {}", m.recipients.iter().map(|r| marked(r)).collect::<Vec<_>>().join(", ")));
        parts.push(format!("Date: {}", day(&m)));
        parts.push(format!("Account: {account}"));
        parts.push(format!("Subject: {}", self.shown_field(host.store.subject(&m.identity), "(no subject)")));
        // CM8: one sentence where its text would be, nothing of its attachments or links.
        if m.unsafe_to_read {
            let additions = self.additions_now();
            let filed = host.store.filed(&additions, &m.identity).map(|t| Self::thread_name(&self.live_threads(), &t));
            let filed_by_her = additions.message_filing(&m.identity).is_some();
            return Some(Opened { parts, body: NOT_READ_SAFELY.into(), filed, filed_by_her, ..Default::default() });
        }
        let body = match host.store.body(&m.identity) {
            Some(StoredBody::Tokenised(t)) => self.shown_text(&t),
            Some(StoredBody::NotScanned) => raw
                .as_deref()
                .map(|r| match message_text(r).body {
                    sovereign_comms::mail::Body::Text(t) => sovereign_ai::pii::resolve::redact_raw_regex(&t, sovereign_ai::pii::Locale::Swiss),
                    other => sovereign_comms::mail::line_in_place(&other).unwrap_or_default(),
                })
                .unwrap_or_default(),
            _ => raw.as_deref().and_then(|r| sovereign_comms::mail::line_in_place(&message_text(r).body)).unwrap_or_default(),
        };
        let names = host.store.attachment_names(&m.identity).unwrap_or_default();
        let attachments = raw
            .as_deref()
            .map(|r| message_text(r).attachments)
            .unwrap_or_default()
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let name = self.shown_field(names.get(i).cloned(), "an attachment with no name");
                format!("{name} ({}, {} bytes)", a.content_type, a.size)
            })
            .collect();
        let links = raw.as_deref().map(links).unwrap_or_default().into_iter().map(|(t, a)| (marked(&t), a)).collect();
        // CM16: the other messages of its conversation, newest first.
        let mut others: Vec<StoredMessage> = Vec::new();
        if let Some(c) = host.store.conversations().into_iter().find(|c| c.members.contains(&m.identity)) {
            let all = host.store.messages();
            others = all.into_iter().filter(|o| c.members.contains(&o.identity) && o.identity != m.identity && !o.hidden).collect();
            others.sort_by(|a, b| b.received_at.cmp(&a.received_at));
        }
        let conversation = others
            .iter()
            .map(|o| format!("In its conversation: {}, {}, {}", self.sender_shown(host, o), self.shown_field(host.store.subject(&o.identity), "(no subject)"), day(o)))
            .collect();
        let additions = self.additions_now();
        let filed = host.store.filed(&additions, &m.identity).map(|t| Self::thread_name(&self.live_threads(), &t));
        let filed_by_her = additions.message_filing(&m.identity).is_some();
        Some(Opened { parts, body: marked_body(&body), attachments, links, conversation, filed, filed_by_her })
    }

    /// The inbox's list, as `i` opens it with mail on.
    pub(crate) fn mail_inbox_list(&self) -> MailInbox {
        self.mail_vault.replace(None);
        let generation = self.mail_host.as_ref().map(|h| h.generation.load(Ordering::SeqCst)).unwrap_or(0);
        MailInbox::new(self.inbox_entries(), generation)
    }

    /// Her live threads, as every chooser of the shell offers them (C-MERGE MG3): (id, name).
    fn live_threads(&self) -> Vec<(String, String)> {
        let Some(db) = self.db.clone() else { return Vec::new() };
        self.rt
            .block_on(db.list_threads())
            .unwrap_or_default()
            .into_iter()
            .filter(|t| t.deleted_at.is_none() && !t.is_ended())
            .filter_map(|t| Some((t.id_string()?, t.name.clone())))
            .collect()
    }

    fn additions_now(&self) -> sovereign_comms::mail::Additions {
        match self.db.clone() {
            Some(db) => self.rt.block_on(MailAdditions::new(db).read()).unwrap_or_default(),
            None => Default::default(),
        }
    }

    fn thread_name(threads: &[(String, String)], id: &str) -> String {
        threads.iter().find(|t| t.0 == id).map(|t| t.1.clone()).unwrap_or_else(|| "a thread no longer here".into())
    }

    /// A contact's name as its entry shows it (CM27): its latest message's claim, else its address.
    fn contact_name(&self, address: &str) -> String {
        let Some(host) = &self.mail_host else { return address.to_string() };
        let contact = host.store.contact_identity(address);
        let latest = host.store.messages().into_iter().filter(|m| m.sender == Sender::Contact(contact.clone())).max_by_key(|m| m.received_at);
        latest.map(|m| self.sender_shown(host, &m)).unwrap_or_else(|| marked(address))
    }

    /// The view's messages that are hidden on this device (CM3), each as a line.
    fn hidden_of(&self, key: &EntryKey) -> Vec<(Vec<u8>, String)> {
        let Some(host) = &self.mail_host else { return Vec::new() };
        self.entry_messages(key, true)
            .into_iter()
            .map(|m| (m.identity.as_bytes().to_vec(), format!("{}, {}, {}", self.sender_shown(host, &m), self.shown_field(host.store.subject(&m.identity), "(no subject)"), day(&m))))
            .collect()
    }

    fn fill_level(&self, level: &Level) -> Filled {
        // One read of the vault for the whole view (the laptop's remark at L4d).
        self.mail_vault.replace(None);
        match level {
            Level::List => Filled { entries: self.inbox_entries(), ..Default::default() },
            Level::Lines(k) => {
                let contact = match k {
                    EntryKey::Contact(address) => self.mail_host.as_ref().map(|host| {
                        let identity = host.store.contact_identity(address);
                        let additions = self.additions_now();
                        let threads = self.live_threads();
                        ContactView {
                            name: self.contact_name(address),
                            favourite: additions.is_favourite(&identity),
                            nature: additions.nature(&identity).map(|n| match n {
                                Nature::Person => 0,
                                Nature::Organisation => 1,
                                Nature::Automatic => 2,
                            }),
                            rule: additions.contact_filing(&identity).map(|t| Self::thread_name(&threads, &t)),
                        }
                    }),
                    EntryKey::NotRecognized | EntryKey::TooLarge => None,
                };
                Filled { lines: self.inbox_lines(k), contact, hidden: self.hidden_of(k), ..Default::default() }
            }
            Level::Message(_, id) => Filled { opened: self.inbox_opened(id), ..Default::default() },
        }
    }

    fn top_mail_inbox(&mut self) -> Option<&mut MailInbox> {
        match self.windows.last_mut().map(|w| &mut w.content) {
            Some(super::WindowContent::Inbox(ib)) => ib.mail.as_mut(),
            _ => None,
        }
    }

    /// Whether the inbox shows one of its dialogs, on top of its toast (SQ7).
    pub(crate) fn mail_dialog_open(&self) -> bool {
        self.windows.iter().any(|w| matches!(&w.content, super::WindowContent::Inbox(ib) if ib.mail.as_ref().is_some_and(|m| m.dialog_open())))
    }

    /// Each frame: an inbox shown with mail is filled again after a fetch ended.
    pub(crate) fn mail_inbox_refresh(&mut self) {
        let Some(generation) = self.mail_host.as_ref().map(|h| h.generation.load(Ordering::SeqCst)) else { return };
        let Some(level) = self.top_mail_inbox().filter(|m| m.generation != generation && !m.dialog_open()).map(|m| m.level.clone()) else { return };
        // An opened message is not opened again by a fetch: its list is what moves.
        if let Level::Message(..) = level {
            if let Some(m) = self.top_mail_inbox() {
                m.generation = generation;
            }
            return;
        }
        self.mail_inbox_go(level);
    }

    /// The inbox at `level`, filled anew.
    fn mail_inbox_go(&mut self, level: Level) {
        let generation = self.mail_host.as_ref().map(|h| h.generation.load(Ordering::SeqCst)).unwrap_or(0);
        let filled = self.fill_level(&level);
        if let Some(m) = self.top_mail_inbox() {
            m.fill(level, filled, generation);
        }
    }

    /// The level shown, filled again after a gesture changed it.
    fn mail_inbox_again(&mut self) {
        if let Some(level) = self.top_mail_inbox().map(|m| m.level.clone()) {
            let generation = self.mail_host.as_ref().map(|h| h.generation.load(Ordering::SeqCst)).unwrap_or(0);
            // The opened message is read again without being marked anew.
            let filled = self.fill_level(&level);
            if let Some(m) = self.top_mail_inbox() {
                m.fill(level, filled, generation);
            }
        }
    }

    fn message_identity(&self, id: &[u8]) -> Option<StoredMessage> {
        self.mail_host.as_ref()?.store.messages().into_iter().find(|m| m.identity.as_bytes() == id)
    }

    /// CM3: hidden on this device, the toast offering its undo (SQ7); nothing travels, nothing is sent.
    fn mail_hide(&mut self, id: Vec<u8>) {
        let Some(m) = self.message_identity(&id) else { return };
        let Some(host) = &self.mail_host else { return };
        if host.store.hide(&m.identity).is_err() {
            self.mail_gesture_say("The message could not be hidden.".into());
            return;
        }
        self.delete_notice = Some(crate::delete_notice::DeleteNotice::hidden_message(id, std::time::Instant::now()));
        // Out of the lists: the view it was opened from.
        let up = match self.top_mail_inbox().map(|m| m.level.clone()) {
            Some(Level::Message(k, _)) => Some(Level::Lines(k)),
            other => other,
        };
        if let Some(level) = up {
            self.mail_inbox_go(level);
        }
    }

    /// CM3: a hidden message brought back, by « Bring back » or the toast's undo.
    pub(crate) fn mail_bring_back(&mut self, id: &[u8]) -> bool {
        let Some(m) = self.message_identity(id) else { return false };
        let Some(host) = &self.mail_host else { return false };
        let done = host.store.bring_back(&m.identity).is_ok();
        self.mail_inbox_again();
        done
    }

    fn mail_open_dialog(&mut self, kind: DialogKind) {
        let threads = self.live_threads();
        let sources = match (&kind, self.top_mail_inbox().and_then(|m| m.opened_id())) {
            (DialogKind::Make, Some(id)) if self.message_identity(&id).is_some_and(|m| m.unsafe_to_read) => {
                // CM8: nothing is made from a message that cannot be read safely, nor its attachments.
                vec![("The message's text, which could not be read safely".to_string(), false)]
            }
            (DialogKind::Make, Some(id)) => {
                let mut v = vec![("The message's text".to_string(), true)];
                if let (Some(host), Some(m)) = (&self.mail_host, self.message_identity(&id)) {
                    let names = host.store.attachment_names(&m.identity).unwrap_or_default();
                    let raw = host.store.original(&m.identity).ok();
                    let attachments = raw.as_deref().map(|r| message_text(r).attachments).unwrap_or_default();
                    for (i, a) in attachments.iter().enumerate() {
                        let name = self.shown_field(names.get(i).cloned(), "with no name");
                        // Only a text attachment can be made into a document in v0.0.14 (CM28).
                        if has_text(a) {
                            v.push((format!("The attachment {name}"), true));
                        } else {
                            v.push((format!("The attachment {name}, no text Sovereign can show yet"), false));
                        }
                    }
                }
                v
            }
            _ => Vec::new(),
        };
        let (sources, choosable): (Vec<String>, Vec<bool>) = sources.into_iter().unzip();
        if let Some(m) = self.top_mail_inbox() {
            m.open_dialog(Dialog::new(kind, sources, threads).with_choosable(choosable));
        }
    }

    /// CM12, CM28: a document made from the opened message's text or one of its attachments, in the
    /// thread she chose: external, with the message's provenance (ch. 04), titled by its subject as
    /// the inbox shows it; linked to the contact at its time (CM18).
    fn mail_make_document(&mut self, source: usize, thread_id: String) {
        let Some(id) = self.top_mail_inbox().and_then(|m| m.opened_id()) else { return };
        let Some(m) = self.message_identity(&id) else { return };
        // CM8: no document from a message that cannot be read safely.
        if m.unsafe_to_read {
            return;
        }
        let (Some(host), Some(docs), Some(db)) = (&self.mail_host, self.docs.clone(), self.db.clone()) else { return };
        let Ok(raw) = host.store.original(&m.identity) else {
            self.mail_gesture_say("The message's original is not kept here: no document was made.".into());
            return;
        };
        let title = self.shown_field(host.store.subject(&m.identity), "A message with no subject");
        let (part, text) = if source == 0 {
            let body = match message_text(&raw).body {
                sovereign_comms::mail::Body::Text(t) => t,
                other => sovereign_comms::mail::line_in_place(&other).unwrap_or_default(),
            };
            // Sovereign's line first: the sender as the inbox shows it, and the date (ch. 04).
            let head = format!("From {}, {}", self.sender_shown(host, &m), day(&m));
            (sovereign_docs::MailPart::Text, format!("{head}\n\n{}", body.replace("\r\n", "\n").trim_end()))
        } else {
            let place = source - 1;
            match sovereign_comms::mail::attachment_bytes(&raw, place) {
                Some((a, bytes)) if has_text(&a) => {
                    (sovereign_docs::MailPart::Attachment(place as u32), String::from_utf8_lossy(&bytes).replace("\r\n", "\n").trim_end().to_string())
                }
                // Not choosable in the dialog (CM28); nothing is made from it.
                Some(_) | None => {
                    self.mail_gesture_say("The attachment could not be read: no document was made.".into());
                    return;
                }
            }
        };
        let verdict = match &m.sender {
            Sender::Contact(_) => sovereign_docs::MailVerdict::Verified,
            Sender::Hers => sovereign_docs::MailVerdict::Hers,
            Sender::NotVerified { .. } => sovereign_docs::MailVerdict::NotVerified { provider: host.store.provider_of(&m.account) },
        };
        let hex: String = m.identity.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
        let new = sovereign_docs::NewDocument {
            title,
            thread_id: thread_id.clone(),
            content: sovereign_docs::NewContent::Text(text),
            trust: sovereign_docs::Trust::External,
            provenance: sovereign_docs::Provenance::Mail { message: hex, part, verdict },
            origin: sovereign_docs::Origin::Mail,
            created_at: None,
            modified_at: None,
        };
        let contact = match &m.sender {
            Sender::Contact(c) => Some(c.clone()),
            _ => None,
        };
        let made = self.rt.block_on(docs.create(new));
        let threads = self.live_threads();
        match made {
            Ok(out) => {
                if let Some(c) = contact {
                    let _ = self.rt.block_on(MailAdditions::new(db).link_document(&c, &out.id, chrono::Utc::now()));
                }
                let name = Self::thread_name(&threads, &thread_id);
                self.mail_gesture_say(format!("Document made in {name}."));
                self.load_workspace_now();
            }
            Err(e) => self.mail_gesture_say(format!("No document was made: {e}")),
        }
    }

    /// What the inbox asked: a fetch, another level, a link for the browser, or one of her gestures.
    pub(crate) fn mail_inbox_step(&mut self, step: InboxStep) {
        let db = self.db.clone();
        let additions = db.clone().map(MailAdditions::new);
        let contact = || self.top_mail_inbox_ref().and_then(|m| m.contact_address()).and_then(|a| Some(self.mail_host.as_ref()?.store.contact_identity(&a)));
        match step {
            InboxStep::None => {}
            InboxStep::Fetch => self.fetch_mail(),
            InboxStep::Link(address) => self.open_in_browser(address),
            InboxStep::Go(level) => self.mail_inbox_go(level),
            InboxStep::Hide(id) => self.mail_hide(id),
            InboxStep::BringBack(id) => {
                self.mail_bring_back(&id);
            }
            InboxStep::Open(kind) => self.mail_open_dialog(kind),
            InboxStep::Confirm(kind, source, thread) => {
                match kind {
                    DialogKind::Make => self.mail_make_document(source, thread),
                    DialogKind::FileMessage => {
                        let id = self.top_mail_inbox().and_then(|m| m.opened_id());
                        if let (Some(a), Some(m)) = (&additions, id.and_then(|i| self.message_identity(&i))) {
                            let _ = self.rt.block_on(a.file_message(&m.identity, &thread));
                        }
                    }
                    DialogKind::FileContact(_) => {
                        if let (Some(a), Some(c)) = (&additions, contact()) {
                            let _ = self.rt.block_on(a.file_contact(&c, &thread));
                        }
                    }
                }
                self.mail_inbox_again();
            }
            InboxStep::UndoFiling(id) => {
                if let (Some(a), Some(m)) = (&additions, self.message_identity(&id)) {
                    let _ = self.rt.block_on(a.unfile_message(&m.identity));
                }
                self.mail_inbox_again();
            }
            InboxStep::Favourite(on) => {
                if let (Some(a), Some(c)) = (&additions, contact()) {
                    let _ = self.rt.block_on(a.set_favourite(&c, on));
                }
                self.mail_inbox_again();
            }
            InboxStep::Nature(i) => {
                let nature = [Nature::Person, Nature::Organisation, Nature::Automatic][i.min(2)];
                if let (Some(a), Some(c)) = (&additions, contact()) {
                    let _ = self.rt.block_on(a.set_nature(&c, nature));
                }
                self.mail_inbox_again();
            }
            InboxStep::StopFiling => {
                if let (Some(a), Some(c)) = (&additions, contact()) {
                    let _ = self.rt.block_on(a.unfile_contact(&c));
                }
                self.mail_inbox_again();
            }
        }
    }

    fn top_mail_inbox_ref(&self) -> Option<&MailInbox> {
        match self.windows.last().map(|w| &w.content) {
            Some(super::WindowContent::Inbox(ib)) => ib.mail.as_ref(),
            _ => None,
        }
    }
}
