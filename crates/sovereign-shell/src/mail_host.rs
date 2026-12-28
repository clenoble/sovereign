//! The mail host (spec ch. 13, C-COMMS; ch. 02, LG): at every unlock, when mail is switched on
//! (CM23), the shell opens the persona's mail store, her accounts, their passwords and her consents,
//! opens her session on the mail gate, and gives the assistant the store as its mail source.
//! Switched off, it does none of it. The account form's gestures (CM26) and the fetch are done here.
//!
//! The one file of the shell where the mail engine is put together. Nothing here reaches a model:
//! the assistant reads the store only through its two mail tools (CM11), behind
//! `Orchestrator::set_mail_source`.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use sovereign_comms::channel::CommunicationChannel;
use sovereign_comms::channels::email::EmailChannel;
use sovereign_comms::config::EmailAccountConfig;
use sovereign_comms::gate::{
    AuthorityQuestion, ConsentError, ConsentKind, ConsentRecord, ConsentStore, Gate, GateConfig, GateLog, GateLogLine, Refusal, Server, SubmissionServer,
};
use sovereign_comms::mail::{
    known_provider, links, message_text, sender_name, AccountId, MailAccount, MailAccounts, MailAdditions, MailCredentials, MailPart,
    MailStore, MailStoreError, Nature, OutgoingMail, PasswordChoice as Kept, ProviderIdentifier, SendFailure, Sender, Sent, StoredBody, StoredMessage,
};
use sovereign_comms::mail_for_model::MailSource;

/// CM29: the four files mail opens at the unlock, named for the rest of the shell, which reads no mail.
pub(crate) use sovereign_comms::mail::MailPart as UnopenedPart;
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
/// What the inbox says, once after a fetch, while a folder holds more new mail than one fetch brings
/// (CM8b).
const MORE_WAITING: &str = "More mail is waiting on the server. It comes with the next fetch.";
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
    /// CM31: how many accounts' fetches are under way: while any is, a press starts nothing more.
    under_way: Arc<AtomicUsize>,
    /// The App's test seam, called inside each account's fetch with its server (CM8).
    fetch_fault: Arc<dyn Fn(&str) + Send + Sync>,
    /// C-SEND: what each send came to, by the number of the send, for the compose window that asked it.
    sent: Arc<Mutex<Vec<(u64, Result<Sent, SendFailure>)>>>,
    /// C-SEND: the number of the last send started.
    sends: Arc<AtomicU64>,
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
                // CM8b: a folder still holds new messages this fetch did not bring; said once, after
                // the fetch, however many folders or accounts have more waiting.
                if self.store.last_fetch(&id).is_some_and(|r| r.more_waiting) {
                    self.said.lock().unwrap_or_else(|e| e.into_inner()).push(MORE_WAITING.to_string());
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
        // CM31: a fetch under way was the closed host's.
        self.mail_fetching = None;
        // CM29: what did not open at the last unlock is said again only if it still does not.
        if let Some(part) = self.mail_unopened.take() {
            let sentence = crate::account_form::unopened_sentence(part);
            self.mail_said.retain(|(s, _)| *s != sentence);
        }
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
        // CM29: the files that are only read open first, the list of messages last, so that a file
        // that does not open leaves every other as it was: the store, once open, may write.
        let accounts = MailAccounts::open(&base, persona, store_key);
        let credentials = accounts.as_ref().ok().map(|_| MailCredentials::open(&base, persona, store_key, db.clone()));
        let consents = credentials.as_ref().is_some_and(|c| c.is_ok()).then(|| ConsentStore::open(&base, persona, key.derive_mail_consent_key()));
        let store = consents.as_ref().is_some_and(|c| c.is_ok()).then(|| MailStore::open_holding(&base, persona, store_key, self.mail_judging_hold.clone()));
        let unreadable = |e: &MailStoreError| matches!(e, MailStoreError::Unreadable(_));
        // Which file did not open, and whether it is one that cannot be read with the persona's key.
        let failed = match (&accounts, &credentials, &consents, &store) {
            (Err(e), ..) => Some((MailPart::Accounts, unreadable(e))),
            (_, Some(Err(e)), ..) => Some((MailPart::Passwords, unreadable(e))),
            (_, _, Some(Err(e)), _) => Some((MailPart::Permissions, matches!(e, ConsentError::Unreadable))),
            (_, _, _, Some(Err(e))) => Some((MailPart::Messages, unreadable(e))),
            _ => None,
        };
        if let Some((part, unreadable)) = failed {
            // Mail stays off for this persona; nothing of that file is read further or changed. Said in
            // Sovereign's words, naming the file by what it holds (CM29); the log names no file of hers.
            if unreadable {
                self.mail_unopened = Some(part);
                self.mail_say(crate::account_form::unopened_sentence(part));
            }
            return;
        }
        let (Some(Ok(store)), Ok(accounts), Some(Ok(credentials)), Some(Ok(consents))) = (store, accounts, credentials, consents) else {
            return;
        };
        self.mail_judging_said = None;
        self.mail_judging_now = store.judging_again();
        let mut config = (self.mail_gate_config)();
        // C-SEND SN1, the test seam: sending as a test sets it, whatever the release ships.
        match &self.sending_for_tests {
            Some(crate::app::SendingForTests::On(port, routes)) => {
                config.sending = true;
                config.sending_port = *port;
                config.submission_servers.extend(routes.iter().map(|(r, s)| SubmissionServer { reading: r.clone(), submission: s.clone() }));
            }
            Some(crate::app::SendingForTests::Off) => config.sending = false,
            None => {}
        }
        let gate = Arc::new(Gate::new(config));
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
            under_way: Arc::new(AtomicUsize::new(0)),
            fetch_fault: self.mail_fetch_fault.clone(),
            sent: Arc::new(Mutex::new(Vec::new())),
            sends: Arc::new(AtomicU64::new(0)),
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
                // CM8b: its last fetch that ended left a folder out.
                let folders_left_out = host.store.last_fetch(&id).is_some_and(|r| r.folders_left_out);
                AccountLine { address: a.config.username.clone(), server, choice: shown(a.password), authority, removed, trouble, folders_left_out }
            })
            .collect()
    }

    /// CM26, CM22: a fetch of every account of the open persona, on the runtime. An account a new
    /// authority's question waits on asks nothing of its server until she answers (LG4). No gesture
    /// of the shell calls it yet: the inbox's step does (L4d).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn fetch_mail(&mut self) {
        let (Some(host), Some(db)) = (self.mail_host.clone(), self.db.clone()) else { return };
        // CM31: a press while a fetch is under way starts nothing more.
        if host.under_way.load(Ordering::SeqCst) > 0 {
            return;
        }
        let waiting = self.comms_form.as_ref().and_then(|f| f.waiting_server().map(str::to_ascii_lowercase));
        let accounts: Vec<MailAccount> = host
            .accounts()
            .into_iter()
            .filter(|a| waiting.as_deref() != Some(a.config.imap_host.to_ascii_lowercase().as_str()))
            .collect();
        // CM27: a fetch that begins removes what the last one said, also when it says nothing.
        self.mail_said.clear();
        if accounts.is_empty() {
            return;
        }
        // CM31: from now until every account's fetch has ended, the fetch is shown and said.
        host.under_way.store(accounts.len(), Ordering::SeqCst);
        self.mail_say(FETCHING_MAIL.to_string());
        self.mail_fetching = Some((std::time::Instant::now(), self.mail_said_count));
        // The inbox drawn next shows it already.
        self.mail_fetch_shown();
        for account in accounts {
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
                // CM31: this account's fetch has ended, whatever its end.
                h.under_way.fetch_sub(1, Ordering::SeqCst);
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
            // CM8b: « more mail is waiting » is said once after a fetch, whatever the accounts.
            if s == MORE_WAITING && self.mail_said.iter().any(|(t, _)| t == MORE_WAITING) {
                continue;
            }
            self.mail_say(s);
        }
        // CM31: the end of a fetch under way, once every account's has ended: what it said stands; one
        // that said nothing says « Mail fetched. », so that the end is heard too.
        if let Some((_, said_at)) = self.mail_fetching {
            if host.under_way.load(Ordering::SeqCst) == 0 {
                self.mail_fetching = None;
                if !self.mail_said.iter().any(|(_, n)| *n > said_at) {
                    self.mail_say(MAIL_FETCHED.to_string());
                }
            }
        }
        self.mail_fetch_shown();
        // CM24: the judging's sentences are settled once a frame, before the inbox is drawn
        // (`mail_judging_step`), never here after it: a judging that ends between the two would leave
        // the drawing and the tree reading two states.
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
        // C-SEND: what each send came to, for the compose window that asked it.
        let sent = std::mem::take(&mut *host.sent.lock().unwrap_or_else(|e| e.into_inner()));
        for (send, outcome) in sent {
            self.compose_sent(send, outcome);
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
        // CM29: the file set aside, mail opened again with that part empty.
        if let Step::StartAgain(part) = step {
            self.mail_start_again(part);
            return;
        }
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
            Step::StartAgain(_) => {}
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

    /// CM29: « Start again »: the file that did not open renamed with its date, unchanged, beside the
    /// others, and mail opened again, with that part empty.
    pub(crate) fn mail_start_again(&mut self, part: MailPart) {
        self.comms_form = None;
        let (Some(persona), Some(base)) = (self.persona, self.persona.and_then(crate::comms::mail_area)) else { return };
        if let Err(e) = sovereign_comms::mail::set_aside(&base, persona, part) {
            tracing::warn!("mail: a file of mail could not be renamed to start again: {}", e.kind());
            return;
        }
        // The inbox on the sentence closes: it opens again on the mail.
        self.windows.retain(|w| !matches!(&w.content, crate::app::WindowContent::Inbox(ib) if ib.mail_unopened()));
        self.install_mail_host();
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

    /// Each frame, before the inbox is drawn: the judging's sentences, and the inbox refilled when it ends
    /// (CM24, v2.0.264).
    pub(crate) fn mail_judging_step(&mut self) {
        let Some(host) = self.mail_host.clone() else { return };
        // One reading a frame: the sentences, the list and the tree all rest on it.
        self.mail_judging_now = host.store.judging_again();
        self.mail_judging_sentences(&host);
        self.mail_inbox_refresh();
    }

    /// CM24 (v2.0.264): while the store judges its senders again, the inbox says so, as one status that
    /// stays while it lasts; when it ends, that sentence goes, and the originals that could not be
    /// opened are said once, their number with them.
    fn mail_judging_sentences(&mut self, host: &MailHost) {
        if self.mail_judging_now {
            let n = match self.mail_judging_said {
                Some(n) => n,
                None => {
                    self.mail_said_count += 1;
                    self.mail_judging_said = Some(self.mail_said_count);
                    self.mail_said_count
                }
            };
            if !self.mail_said.iter().any(|(s, _)| s == JUDGING_AGAIN) {
                self.mail_said.push((JUDGING_AGAIN.to_string(), n));
            }
            return;
        }
        if self.mail_judging_said.take().is_some() {
            self.mail_said.retain(|(s, _)| s != JUDGING_AGAIN);
        }
        if let Some(n) = host.store.take_judged_again() {
            // The inbox shows what the judging gave, as it shows what a fetch brought.
            host.generation.fetch_add(1, Ordering::SeqCst);
            if n > 0 {
                // Beside the sentence, a line of the shell's own log: a count, nothing of the mail.
                tracing::warn!("mail: {n} kept originals could not be opened when their senders were checked again");
                self.mail_say(could_not_be_checked(n));
            }
        }
    }

    /// CM31: whether the system asks for less motion, as the shell learns it; the dots are then drawn
    /// still.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn set_less_motion(&mut self, less: bool) {
        self.less_motion = less;
        self.mail_fetch_shown();
    }

    /// CM31: the inbox on top told of a fetch under way and of the motion asked, for its next drawing.
    fn mail_fetch_shown(&mut self) {
        let (fetching, less) = (self.mail_fetching.map(|(t, _)| t), self.less_motion);
        if let Some(m) = self.top_mail_inbox() {
            m.fetching = fetching;
            m.less_motion = less;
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

/// CM31: what a screen reader is told of a fetch under way, and of its end when it says nothing else.
pub(crate) const FETCHING_MAIL: &str = "Fetching mail.";
pub(crate) const MAIL_FETCHED: &str = "Mail fetched.";

/// A character that turns the direction of the text around it (CM19b): shown as a mark.
pub(crate) fn is_direction(c: char) -> bool {
    matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// CM24 (v2.0.264): what the inbox says while the store's senders are checked again.
const JUDGING_AGAIN: &str =
    "Checking the senders of your mail again, by an updated rule. Your messages are kept and will show when it is done.";

/// CM24 (v2.0.264): the originals that could not be opened when the senders were checked again.
fn could_not_be_checked(n: usize) -> String {
    if n == 1 {
        "1 message could not be checked again: its sender is shown as not verified.".to_string()
    } else {
        format!("{n} messages could not be checked again: their sender is shown as not verified.")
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

/// When the server received it, in the device's local time (ch. 13, CM27), as History writes a date.
fn day(m: &StoredMessage) -> String {
    m.received_at.map(sovereign_ai::local_time::history_format).unwrap_or_else(|| "date not known".into())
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
            // Bounded (a second reader's remark at L4d): a turn still running when she quits does not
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

    /// CM27: the list, her contacts in the crate's order (CM18), then « Not recognized ». While the
    /// store judges its senders again, none of its messages is listed (CM24, v2.0.264).
    fn inbox_entries(&self) -> Vec<Entry> {
        let Some(host) = &self.mail_host else { return Vec::new() };
        let Some(db) = self.db.clone() else { return Vec::new() };
        let judging = self.mail_judging_now;
        let additions = self.rt.block_on(MailAdditions::new(db).read()).unwrap_or_default();
        let messages: Vec<StoredMessage> = host.store.messages().into_iter().filter(|m| !m.hidden).collect();
        let mut out = Vec::new();
        let entries = if judging { Vec::new() } else { host.store.inbox(&additions, chrono::Utc::now()).entries };
        for e in entries {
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
        let any = !judging && host.store.messages().iter().any(|m| matches!(m.sender, Sender::NotVerified { .. }));
        if any {
            let what = if strangers == 1 { "1 message".to_string() } else { format!("{strangers} messages") };
            out.push(Entry { key: EntryKey::NotRecognized, name: format!("Not recognized, {what}") });
        }
        // CM27: after « Not recognized », the messages too large to fetch, while any exists.
        let large = host.store.all_too_large().len();
        if large > 0 {
            // CM8b: past the 100 lines kept per account, the entry says so; the lines shown are the 100.
            let past = host.accounts().iter().any(|a| host.store.too_large_past_kept(&AccountId::of(&a.config)));
            let name = if past {
                "Messages too large, more than 100".to_string()
            } else if large == 1 {
                "1 message too large".to_string()
            } else {
                format!("Messages too large, {large}")
            };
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
                    sovereign_ai::local_time::history_format(t.date)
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
        // CM24 (v2.0.264): no message is shown by a verdict not yet judged again.
        if self.mail_judging_now {
            return Vec::new();
        }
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
        let mut inbox = MailInbox::new(self.inbox_entries(), generation);
        inbox.sending = self.sending_on();
        inbox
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
        // One read of the vault for the whole view (a second reader's remark at L4d).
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
            Err(e) => {
                // C-READ RD1: a sentence, never the error's own text (`doc_error_message` logs what it
                // does not say).
                let why = sovereign_ai::docs_host::doc_error_message(&e);
                self.mail_gesture_say(format!("No document was made. {why}"))
            }
        }
    }

    /// What the inbox asked: a fetch, another level, a link for the browser, or one of her gestures.
    pub(crate) fn mail_inbox_step(&mut self, step: InboxStep) {
        let db = self.db.clone();
        let additions = db.clone().map(MailAdditions::new);
        let contact = || self.top_mail_inbox_ref().and_then(|m| m.contact_address()).and_then(|a| Some(self.mail_host.as_ref()?.store.contact_identity(&a)));
        match step {
            InboxStep::None => {}
            // CM29: the question, alone over the inbox; « Not now » closes the inbox, nothing changed.
            InboxStep::SetAside => {
                if let Some(part) = self.mail_unopened {
                    self.comms_form = Some(crate::account_form::AccountForm::asking_set_aside(part));
                }
            }
            InboxStep::NotNow => self.windows.retain(|w| !matches!(&w.content, crate::app::WindowContent::Inbox(_))),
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
                    DialogKind::Draft => self.compose_save_draft(thread),
                }
                self.mail_inbox_again();
            }
            InboxStep::Write => self.compose_open(None),
            InboxStep::Reply(id) => self.compose_open(Some(id)),
            InboxStep::ComposeSend => self.compose_check(),
            InboxStep::ComposeSendConfirmed => self.compose_start_send(),
            InboxStep::ComposeClosed { window } => self.compose_closed(window),
            InboxStep::ComposeSaveDraft => self.mail_open_dialog(DialogKind::Draft),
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

// ======================================================================= sending (C-SEND)

/// What a send that did not leave says in the compose window (SN9), in Sovereign's words: nothing
/// of a library's notation, the address a server refused shown with a sender's text's marks.
fn send_failure_in_words(f: &SendFailure) -> String {
    match f {
        SendFailure::Gate(r) => match r {
            Refusal::Sending => "Sending is not switched on in this version.".into(),
            Refusal::Tls(_) | Refusal::NewAuthority(_) => CERTIFICATE.into(),
            Refusal::NameNotFound => NO_ADDRESS.into(),
            Refusal::Unreachable => NOT_REACHED.into(),
            Refusal::TimedOut => NO_ANSWER.into(),
            Refusal::NotPublic => NOT_PUBLIC.into(),
            _ => SEND_NOT_SENT.into(),
        },
        SendFailure::CannotSendFromThisAccount => crate::mail_compose::NOT_AVAILABLE.into(),
        SendFailure::Address(a) if a.trim().is_empty() => "Write at least one address in To.".into(),
        SendFailure::Address(a) => format!("This is not an address: {}. Nothing was sent.", marked(a)),
        SendFailure::TooManyRecipients => "A message goes to 100 recipients at most. Nothing was sent.".into(),
        SendFailure::LoginRefused => LOGIN_REFUSED.into(),
        SendFailure::RecipientRefused(a) => format!("The server refused the recipient {}. The message was not sent to anyone.", marked(a)),
        SendFailure::MayNotHaveBeenSent => SEND_MAY_NOT.into(),
        _ => SEND_NOT_SENT.into(),
    }
}

const SEND_NOT_SENT: &str = "The message was not sent.";
/// A send that left, an entry of its sharing ledger refused by the store. Decision made by Claude
/// Fable 5.2 (2026-12-10), based on principles set by the project owner (2026-11-14).
const LEDGER_NOT_WRITTEN: &str = "The message was sent. Its entries in your sharing ledger could not be written.";
const SEND_MAY_NOT: &str = "The message may not have been sent. Check your Sent folder before sending it again.";

/// Where `value` stands whole in `text`, without regard to case: never inside a longer word or
/// number (SN6, « known »). Byte ranges of `text`, its words as she wrote them.
fn found_whole(text: &str, value: &str) -> Vec<(usize, usize)> {
    let v: Vec<char> = value.chars().flat_map(char::to_lowercase).collect();
    if v.is_empty() || !text.to_lowercase().contains(&value.to_lowercase()) {
        return Vec::new();
    }
    let at: Vec<(usize, char)> = text.char_indices().collect();
    let mut out = Vec::new();
    for s in 0..at.len() {
        let (mut k, mut j) = (0, s);
        while k < v.len() && j < at.len() {
            let low: Vec<char> = at[j].1.to_lowercase().collect();
            if v.len() - k < low.len() || v[k..k + low.len()] != low[..] {
                break;
            }
            k += low.len();
            j += 1;
        }
        if k < v.len() {
            continue;
        }
        let before = s == 0 || !at[s - 1].1.is_alphanumeric();
        let after = j >= at.len() || !at[j].1.is_alphanumeric();
        if before && after {
            out.push((at[s].0, if j < at.len() { at[j].0 } else { text.len() }));
        }
    }
    out
}

/// The personal items of what she wrote (SN6), each occurrence one line, by searches that record
/// nothing: the persona's patterns, in both of the locales the code uses, and the values her records
/// hold as confirmed or suspected (`known`: decision made by Claude Fable 5.2,
/// 2026-12-10, based on principles set by the project owner, 2026-11-14); the subject's first, then
/// the body's, each in its order, an occurrence found twice named once.
fn personal_items(subject: &str, body: &str, known: &[(sovereign_db::schema::PiiKind, String)]) -> Vec<String> {
    use sovereign_ai::pii::{regex::regex_stage, Locale};
    let mut out = Vec::new();
    for text in [subject, body] {
        let mut found: Vec<(usize, usize, sovereign_db::schema::PiiKind)> = Vec::new();
        for locale in [Locale::Generic, Locale::Swiss] {
            found.extend(regex_stage(text, locale).into_iter().map(|f| (f.start, f.end, f.kind)));
        }
        for (kind, value) in known {
            found.extend(found_whole(text, value).into_iter().map(|(s, e)| (s, e, kind.clone())));
        }
        // One line per occurrence: the longest of those that start first, none overlapping it.
        found.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
        let mut end = 0;
        for (s, e, kind) in found {
            if s < end || e > text.len() || !text.is_char_boundary(s) || !text.is_char_boundary(e) {
                continue;
            }
            out.push(crate::mail_compose::item_line(&kind, &text[s..e]));
            end = e;
        }
    }
    out
}

impl MailHost {
    /// C-SEND: a message sent from `account`, through the gate, by the engine.
    async fn send(&self, account: MailAccount, db: Arc<dyn sovereign_db::GraphDB>, mail: OutgoingMail, known: Vec<String>) -> Result<Sent, SendFailure> {
        let id = AccountId::of(&account.config);
        let Some(password) = self.credentials.password(&id).await else { return Err(SendFailure::NotSent) };
        let server = Server { host: account.config.imap_host.clone(), port: account.config.imap_port };
        // The account's consent covers sending (SN3); without it nothing leaves.
        let Some(consent) = self.consents.account_consent(&server) else { return Err(SendFailure::NotSent) };
        let mut channel = EmailChannel::new(account.config.clone(), db, password.to_string())
            .with_gate(self.gate.clone(), self.persona, consent)
            .with_mail_store(self.store.clone())
            .with_mail_ingest(self.ingest.clone());
        let provider = known_provider(&account.config.imap_host).or_else(|| account.provider_identifier.clone().map(ProviderIdentifier::Name));
        if let Some(p) = provider {
            channel = channel.with_provider(p);
        }
        channel.send_with_known(&mail, &known).await
    }
}

impl App {
    /// C-SEND SN1: sending is on, as the release decided it, unless a test's seam set it.
    pub(crate) fn sending_on(&self) -> bool {
        match self.sending_for_tests {
            Some(crate::app::SendingForTests::On(..)) => true,
            Some(crate::app::SendingForTests::Off) => false,
            None => sovereign_comms::SENDING_ENABLED,
        }
    }

    /// C-SEND SN1, the tests' seam: from the next `install_mail_host` on, sending is on as the
    /// release's switch puts it, and the host's gate sends to `port`, each reading server of `routes`
    /// deriving its submission server.
    #[cfg(test)]
    pub(crate) fn switch_sending_on_for_tests(&mut self, port: u16, routes: &[(&str, &str)]) {
        self.sending_for_tests =
            Some(crate::app::SendingForTests::On(port, routes.iter().map(|(r, s)| (r.to_string(), s.to_string())).collect()));
    }

    /// C-SEND SN1, the tests' seam: from the next `install_mail_host` on, sending is off, as
    /// with the release's switch off, whatever `SENDING_ENABLED` says and whatever an earlier
    /// `switch_sending_on_for_tests` put.
    #[cfg(test)]
    pub(crate) fn switch_sending_off_for_tests(&mut self) {
        self.sending_for_tests = Some(crate::app::SendingForTests::Off);
    }

    fn top_compose(&mut self) -> Option<&mut crate::mail_compose::Compose> {
        self.top_mail_inbox()?.compose.as_mut()
    }

    /// SN4: the compose window, empty for « Write », filled as « Reply » fills it (SN7), sending
    /// from the account the message came to.
    fn compose_open(&mut self, reply: Option<Vec<u8>>) {
        if !self.sending_on() {
            return;
        }
        let Some(host) = self.mail_host.clone() else { return };
        let accounts = host.accounts();
        if accounts.is_empty() {
            self.mail_gesture_say("Add an account first, with e on the canvas.".into());
            return;
        }
        let list: Vec<crate::mail_compose::ComposeAccount> = accounts
            .iter()
            .map(|a| crate::mail_compose::ComposeAccount { address: a.config.username.clone(), can_send: host.gate.submission_server(&a.config.imap_host).is_some() })
            .collect();
        let (to, subject, replying, from) = match reply {
            None => (String::new(), String::new(), None, 0),
            Some(id) => {
                let Some(m) = self.message_identity(&id) else { return };
                let Some(r) = host.store.reply(&m.identity) else {
                    self.mail_gesture_say("This message's original is not kept here: it cannot be answered.".into());
                    return;
                };
                let from = accounts.iter().position(|a| AccountId::of(&a.config) == m.account).unwrap_or(0);
                (r.to, r.subject, Some(id), from)
            }
        };
        if let Some(m) = self.top_mail_inbox() {
            m.compose = Some(crate::mail_compose::Compose::new(list, from, to, subject, replying));
            m.keep_focus = true;
        }
    }

    /// The message the compose window holds, as the engine takes it.
    fn compose_outgoing(&mut self) -> Option<(OutgoingMail, usize)> {
        let c = self.top_compose()?.clone();
        let replying_to = c.replying_to.as_ref().and_then(|id| self.message_identity(id)).map(|m| m.identity);
        Some((OutgoingMail { to: c.to, cc: c.cc, subject: c.subject, body: c.body, replying_to }, c.from))
    }

    /// « Send » (SN6): her recipients read, then the question when personal items would leave or an
    /// address is new to her; else the message leaves. Nothing is recorded before it has left.
    fn compose_check(&mut self) {
        let Some(c) = self.top_compose() else { return };
        if !c.can_send() || c.sending {
            return;
        }
        let Some((mail, _)) = self.compose_outgoing() else { return };
        let Some(host) = self.mail_host.clone() else { return };
        let list = match sovereign_comms::mail::recipients_as_written(&mail) {
            Ok(list) => list,
            Err(f) => {
                if let Some(c) = self.top_compose() {
                    c.status = Some(send_failure_in_words(&f));
                }
                return;
            }
        };
        let new: Vec<String> = list.iter().filter(|(_, a)| !host.store.knows_address(a)).map(|(w, _)| marked(w)).collect();
        let items = self.personal_items_of_a_send(&mail.subject, &mail.body);
        if items.is_empty() && new.is_empty() {
            self.compose_start_send();
        } else if let Some(c) = self.top_compose() {
            c.ask(items, new);
        }
    }

    /// SN6, « known »: the values of this persona's records held as confirmed or suspected, of any
    /// kind, not deleted, read now; a dismissed record is not among them. Read only: nothing is
    /// recorded.
    fn known_values(&self) -> Vec<(String, sovereign_db::schema::PiiKind, String)> {
        use sovereign_db::schema::ReviewState;
        let (Some(db), Some(key)) = (self.db.clone(), self.account_key.clone()) else { return Vec::new() };
        let records = self.rt.block_on(db.list_pii_records(None, None, None)).unwrap_or_default();
        records
            .into_iter()
            .filter(|r| r.deleted_at.is_none() && matches!(r.review_state, ReviewState::Confirmed | ReviewState::Unreviewed))
            .filter_map(|r| {
                let blob = sovereign_crypto::vault::EncryptedBlob::from_pair(r.value_encrypted.clone(), r.value_nonce.clone());
                let value = blob.decrypt_to_string(&key).ok()?;
                let id = r.id_string()?;
                (!value.trim().is_empty()).then(|| (id, r.kind.clone(), value.trim().to_string()))
            })
            .collect()
    }

    /// SN6's lines for a message with this subject and this body: what the patterns, the phone
    /// library (C-PHONE) and her known records find, each occurrence a line.
    pub(crate) fn personal_items_of_a_send(&self, subject: &str, body: &str) -> Vec<String> {
        let subject = subject.replace("\r\n", " ").replace(['\r', '\n'], " ");
        let known: Vec<(sovereign_db::schema::PiiKind, String)> = self.known_values().into_iter().map(|(_, k, v)| (k, v)).collect();
        personal_items(&subject, body, &known)
    }

    /// C-PHONE PH5: the thread on which this process built the phone library's tables, once it has.
    #[cfg(test)]
    pub(crate) fn phone_tables_built_on() -> Option<std::thread::ThreadId> {
        sovereign_ai::pii::phone::phone_tables_built_on()
    }

    /// The message leaves, on the runtime; what it came to returns through the host (SN9).
    fn compose_start_send(&mut self) {
        let Some((mail, from)) = self.compose_outgoing() else { return };
        // The records whose values the question named (SN6, « known »): their ids go with the send,
        // so that each is in the ledger with what the patterns find (SN8).
        let subject = mail.subject.replace("\r\n", " ").replace(['\r', '\n'], " ");
        let known: Vec<String> = self
            .known_values()
            .into_iter()
            .filter(|(_, _, v)| !found_whole(&subject, v).is_empty() || !found_whole(&mail.body, v).is_empty())
            .map(|(id, _, _)| id)
            .collect();
        let (Some(host), Some(db)) = (self.mail_host.clone(), self.db.clone()) else { return };
        let Some(account) = host.accounts().get(from).cloned() else { return };
        let send = host.sends.fetch_add(1, Ordering::SeqCst) + 1;
        if let Some(c) = self.top_compose() {
            c.sending = true;
            c.send = Some(send);
            c.status = Some(crate::mail_compose::SENDING.into());
        }
        self.rt.spawn(async move {
            let outcome = host.send(account, db, mail, known).await;
            let left = outcome.is_ok();
            host.sent.lock().unwrap_or_else(|e| e.into_inner()).push((send, outcome));
            // A message kept as sent: the inbox shows it at once (SN8).
            if left {
                host.generation.fetch_add(1, Ordering::SeqCst);
            }
        });
    }

    /// What the send came to: the window that asked it closes on a message that left, nothing of it
    /// kept; else it stays with her text and says why (SN9). Only the window that asked it: another
    /// one, opened after hers was closed, keeps what she writes there (SN4, SN9).
    fn compose_sent(&mut self, send: u64, outcome: Result<Sent, SendFailure>) {
        let inbox = self.windows.iter_mut().find_map(|w| match &mut w.content {
            super::WindowContent::Inbox(ib) => {
                ib.mail.as_mut().filter(|m| m.compose.as_ref().is_some_and(|c| c.send == Some(send)))
            }
            _ => None,
        });
        let Some(m) = inbox else { return };
        match outcome {
            Ok(sent) => {
                m.compose = None;
                // A ledger entry the store refused is said; the message has left (SN8, SN9).
                let said = if sent.ledger_written { "The message was sent." } else { LEDGER_NOT_WRITTEN };
                self.mail_gesture_say(said.into());
            }
            Err(f) => {
                if let Some(c) = m.compose.as_mut() {
                    c.sending = false;
                    c.send = None;
                    c.status = Some(send_failure_in_words(&f));
                }
            }
        }
    }

    /// SN4: the compose window closed, nothing of it kept; the inbox's window too when it was the one
    /// being closed.
    fn compose_closed(&mut self, window: bool) {
        if let Some(m) = self.top_mail_inbox() {
            m.compose = None;
        }
        if window && matches!(self.windows.last().map(|w| &w.content), Some(super::WindowContent::Inbox(_))) {
            self.windows.pop();
        }
    }

    /// SN4: closing the inbox's window while the compose window holds something written asks first.
    /// True when the window may close now.
    pub(crate) fn compose_lets_window_close(&mut self, wi: usize) -> bool {
        let Some(super::WindowContent::Inbox(ib)) = self.windows.get_mut(wi).map(|w| &mut w.content) else { return true };
        let Some(c) = ib.mail.as_mut().and_then(|m| m.compose.as_mut()) else { return true };
        matches!(c.close_request(true), InboxStep::ComposeClosed { .. })
    }

    /// SN4: « Save the draft »: a document of her workspace, hers, « To », « Cc » and the subject at its
    /// head, in the thread she chose; the compose window closes, nothing else of it is kept.
    fn compose_save_draft(&mut self, thread_id: String) {
        let Some(c) = self.top_compose().cloned() else { return };
        let Some(docs) = self.docs.clone() else { return };
        let subject = c.subject.replace("\r\n", " ").replace(['\r', '\n'], " ");
        let title = if subject.trim().is_empty() { "Draft".to_string() } else { format!("Draft: {}", subject.trim()) };
        let text = format!("To: {}\nCc: {}\nSubject: {}\n\n{}", c.to.trim(), c.cc.trim(), subject.trim(), c.body);
        // Hers by its trust and its provenance; not the editor's save, so what the ingest replaces
        // waits as suspected, as in a document made from a mail (ch. 09; the draft's addresses are
        // kept as every document's personal data is).
        let mut new = sovereign_ai::docs_host::new_user_document(title, thread_id.clone(), text);
        new.origin = sovereign_docs::Origin::Mail;
        let made = self.rt.block_on(docs.create(new));
        match made {
            Ok(_) => {
                if let Some(m) = self.top_mail_inbox() {
                    m.compose = None;
                }
                let name = Self::thread_name(&self.live_threads(), &thread_id);
                self.mail_gesture_say(format!("The draft was saved as a document in {name}."));
                self.load_workspace_now();
            }
            Err(e) => {
                let why = sovereign_ai::docs_host::doc_error_message(&e);
                self.mail_gesture_say(format!("The draft was not saved. {why}"));
            }
        }
    }
}
