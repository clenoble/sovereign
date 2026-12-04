//! **The session log opened at the unlock** (spec v2.0.214; decision made by Claude Fable 5.2
//! (2026-11-28), based on principles set by the project owner (2026-11-14)), in the native shell.
//!
//! - Ch. 02, the mail gate's account (LG7): « In the shell the persona's session log is opened at the
//!   unlock, with its key, and has its one writer from then; each line of the gate is written as it
//!   comes, whether or not she uses the assistant, and the assistant, when it is built, writes
//!   through that same writer. So the fetch at the unlock (C-COMMS CM27) is in her log even in a
//!   session where she never opens the chat. »
//! - Ch. 08, C-LOG LG5: « From v0.0.14 the shell opens the log at the unlock itself, with its key,
//!   and keeps its one writer, which the assistant is handed when it is built […]. So the check, a
//!   log quarantined and a key that cannot be installed (logging off for the session) are said at the
//!   unlock […]. The phone's host […] keeps opening the log with its assistant. »
//!
//! **How it is read here** (the implementer may report a reading as wrong, not edit it):
//! - « The unlock » is the shell's own login (`App::auth_submit` through `unlock_done`), with the
//!   unlock faked as in `clog_login_tests.rs` (`AuthWork::unlock` hands back a session over an
//!   in-memory store and the test account key). Mail is switched on before the login, with a
//!   resolver that writes down each name and finds no address (`c_comms_l4c_tests.rs`'s
//!   `Recording`), so the fetch at the unlock goes through the gate and is refused there, and nothing
//!   reaches a network.
//! - Her account (a server, its consent, a password kept on this device) is added in an earlier
//!   session of the same profile, through the account form, as L4c's tests add one.
//! - « In her log »: the persona's session log, read as the session reads it
//!   (`SessionLog::load_recent_encrypted` over the persona's orchestrator directory and its log key),
//!   holds a line naming the server, the purpose « fetch mail » and « refused », after she quits as
//!   `main` quits (`App::close_before_exit` with `EXIT_CLOSE_BOUND`), in a session where no assistant
//!   was built.
//! - « The assistant, when it is built, writes through that same writer »: the assistant is built as
//!   a chat builds it, its model faked (no model loads in a headless test): an orchestrator over a
//!   fake model at the persona's paths, then what the shell's build sites do to it before putting it
//!   in the shell's cell: `wire_new_orchestrator`, then `hand_session_log` (the seam below), then
//!   `give_mail_source`. A chat turn then runs, and a second fetch is refused at the gate. After she
//!   quits, the log is one chain: it verifies (`quarantine_unverifiable` finds nothing to set
//!   aside), and its lines read in order: the gate's line of the unlock, then her chat turn, then the
//!   gate's line of the second fetch. Two writers on one log break its chain at the line after the
//!   other writer's.
//! - « A key that cannot be installed […] said at the unlock »: the persona's log directory cannot be
//!   made (a file stands where it would be); after the login alone, with no chat, the shell says, in
//!   its chat or its notice, that logging is off for the session, in the words the assistant already
//!   uses for it (« Nothing from this session will be recorded »). The check and the quarantine said
//!   at the unlock are `clog_login_tests.rs`'s (already held).
//! - The phone is unchanged: nothing is asked of it here.
//!
//! **The seams:**
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `App::session_log_hand` | `pub(crate) fn session_log_hand(&self) -> SessionLogHand`, `SessionLogHand: Clone + Send + Sync + 'static` | what the shell hands an orchestrator it builds after the unlock: the open persona's session log, opened at the unlock with its key, and its one writer |
//! | `hand_session_log` (in `app`) | `pub(crate) fn hand_session_log(o: &mut sovereign_ai::Orchestrator, hand: &SessionLogHand)` | called by each build site after `wire_new_orchestrator` (whose signature other tests call, so the log is handed beside it): from then the orchestrator writes its lines, and reads its history, through the shell's writer; whatever `wire_new_orchestrator` opened is set aside and writes nothing. With no log opened at the unlock (no key), it changes nothing. |
//!
//! Each test is one launch of this binary in a child process, on a temporary profile of its own
//! (`SOVEREIGN_DATA_DIR`): the session log and the mail stores live in the data directory.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::sync::Arc;

use sovereign_ai::docs_host::testing;
use sovereign_ai::orchestrator::OrchestratorStatePaths;
use sovereign_ai::session_log::SessionLog;
use sovereign_ai::Orchestrator;
use sovereign_comms::gate::GateConfig;
use sovereign_core::auth::PersonaKind;
use sovereign_crypto::account_key::AccountKey;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::GraphDB;

use super::c_comms_l4c_tests::{add_account, close_form, frames, until, Asked, Recording, ON_DEVICE};
use super::first_run_tests::{
    first_frame, frames_until, launch, login_settled, notice_text, profile, shut_runtime, submit_login, CHILD_VAR, DURESS, H,
    PRIMARY, W,
};
use super::App;
use crate::auth_work::{AuthWork, Session};

fn module() -> &'static str {
    module_path!()
}

const SERVER: &str = "imap.lg5-at-the-unlock.example";
const ADDRESS: &str = "ada@lg5-at-the-unlock.example";
/// Her chat turn, with no personal data in it, so that it is logged as typed.
const CHAT: &str = "which lanes did I open this week";
/// The words the assistant already says when the log cannot be opened.
const LOGGING_OFF: &str = "Nothing from this session will be recorded";

// ======================================================================= the unlock, faked

/// `AuthWork::unlock` opens the primary's session over an in-memory store with `key`, whatever the
/// password (as `clog_login_tests.rs` fakes it).
struct FakeUnlock {
    session: Session,
}

impl FakeUnlock {
    fn new(app: &App, tag: &str, key: Arc<AccountKey>) -> Arc<FakeUnlock> {
        let db = app.rt.block_on(testing::encrypted_memory_store(tag));
        let mk = sovereign_crypto::master_key::MasterKey::generate();
        Arc::new(FakeUnlock {
            session: (
                PersonaKind::Primary,
                db,
                key,
                Arc::new(sovereign_crypto::device_key::DeviceKey::derive(&mk, tag).unwrap()),
                Arc::new(sovereign_crypto::kek::Kek::generate()),
            ),
        })
    }
}

impl AuthWork for FakeUnlock {
    fn create_store(&self, _primary: &[u8], _duress: &[u8]) -> anyhow::Result<sovereign_crypto::auth::AuthStore> {
        Err(anyhow::anyhow!("not used by these tests"))
    }
    fn install(&self, _store: &sovereign_crypto::auth::AuthStore, _password: &[u8]) -> anyhow::Result<Session> {
        Err(anyhow::anyhow!("not used by these tests"))
    }
    fn unlock(&self, _password: &[u8]) -> anyhow::Result<Session> {
        Ok(self.session.clone())
    }
    fn recover(&self, _new_password: &[u8]) -> anyhow::Result<Session> {
        Err(anyhow::anyhow!("not used by these tests"))
    }
}

fn paths() -> OrchestratorStatePaths {
    OrchestratorStatePaths::for_persona(&sovereign_core::sovereign_dir(), PersonaKind::Primary)
}

/// Each entry of the primary persona's session log, its fields joined, in the log's order.
fn log_lines(key: &AccountKey) -> Vec<String> {
    SessionLog::load_recent_encrypted(&paths().dir, 100_000, &key.derive_session_log_key())
        .into_iter()
        .map(|e| [Some(e.entry_type), e.action, e.details, e.content, e.mode, e.intent].into_iter().flatten().collect::<Vec<_>>().join(" | "))
        .collect()
}

/// The gate's lines of a refused fetch of `SERVER`, by their place in the log.
fn refused_at(lines: &[String]) -> Vec<usize> {
    lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.contains(SERVER) && l.contains("fetch mail") && l.to_lowercase().contains("refused"))
        .map(|(i, _)| i)
        .collect()
}

/// An earlier session of the profile: her account added in the form (server, consent, a password
/// kept on this device), with no assistant built. The profile's `auth.store` is made first.
fn account_added_earlier(key: Arc<AccountKey>) {
    crate::crypto::create_auth_store(PRIMARY.as_bytes(), DURESS.as_bytes()).expect("setup: create auth.store");
    let mut app = App::new();
    app.test_view = Some((W, H));
    let store: Arc<EncryptedGraphDB> = app.rt.block_on(testing::encrypted_memory_store("lg5-unlock-earlier"));
    app.account_key = Some(key);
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
    app.windows.clear();
    let asked = Asked::default();
    let a = asked.clone();
    app.mail_gate_config = Arc::new(move || GateConfig { resolver: Arc::new(Recording(a.clone())), ..GateConfig::builtin() });
    app.mail_switch = true;
    app.install_mail_host();
    assert!(app.mail_host_installed(), "setup: the persona's mail host is installed");
    add_account(&mut app, ADDRESS, SERVER, ON_DEVICE);
    close_form(&mut app);
    shut_runtime(&mut app);
    std::mem::forget(app);
}

/// A new session of the profile: the shell's own login, mail on with the recording resolver.
/// Returns the app, unlocked, and what the gate's resolver was asked.
fn logged_in(key: Arc<AccountKey>, tag: &str) -> (App, Asked) {
    let mut app = App::new();
    app.test_view = Some((W, H));
    first_frame(&mut app);
    app.auth_work = FakeUnlock::new(&app, tag, key);
    let asked = Asked::default();
    let a = asked.clone();
    app.mail_gate_config = Arc::new(move || GateConfig { resolver: Arc::new(Recording(a.clone())), ..GateConfig::builtin() });
    app.mail_switch = true;
    submit_login(&mut app, PRIMARY);
    assert!(frames_until(&mut app, 60, login_settled), "setup: the login ends");
    assert!(!app.locked, "setup: the session opens: {:?}", app.auth_form.error);
    (app, asked)
}

/// What the shell said in its chat and its notice.
fn said(app: &App) -> Vec<String> {
    let mut v: Vec<String> = app.first_chat().map(|c| c.msgs.iter().map(|m| m.text.clone()).collect()).unwrap_or_default();
    v.extend(notice_text(app));
    v
}

// ======================================================================= the scenarios

mod scenarios {
    use super::*;

    /// LG7, ch. 02: a session with the fetch at the unlock and no chat; after she quits, her log
    /// holds the gate's line.
    pub(super) fn a_fetch_at_the_unlock_with_no_chat_is_in_her_log() {
        let key = testing::account_key();
        account_added_earlier(key.clone());
        let before = refused_at(&log_lines(&key)).len();

        let (mut app, asked) = logged_in(key.clone(), "lg5-unlock-no-chat");
        assert!(until(&mut app, 15, |_| asked.count(SERVER) >= 1), "setup: the fetch at the unlock reached the gate for {SERVER}");
        let k = key.clone();
        let _ = until(&mut app, 10, move |_| refused_at(&log_lines(&k)).len() > before);
        assert!(app.orch.blocking_lock().is_none(), "setup: no assistant was built in this session");
        let _ = app.close_before_exit(super::super::EXIT_CLOSE_BOUND);

        let lines = log_lines(&key);
        assert!(
            refused_at(&lines).len() > before,
            "LG7: the fetch at the unlock, in a session where she never opened the chat, is in her session log once she quits: {lines:#?}"
        );
    }

    /// LG7, LG5: the gate's line of the unlock, then the assistant built and a chat turn, then a
    /// second fetch: one log, one chain, its lines in order.
    pub(super) fn the_assistant_built_later_writes_through_the_same_writer() {
        let key = testing::account_key();
        account_added_earlier(key.clone());
        let before = refused_at(&log_lines(&key)).len();

        let (mut app, asked) = logged_in(key.clone(), "lg5-unlock-then-chat");
        assert!(until(&mut app, 15, |_| asked.count(SERVER) >= 1), "setup: the fetch at the unlock reached the gate for {SERVER}");
        let k = key.clone();
        let in_log = until(&mut app, 10, move |_| refused_at(&log_lines(&k)).len() > before);
        assert!(app.orch.blocking_lock().is_none(), "setup: no assistant is built yet");
        assert!(in_log, "LG7: the gate's line of the unlock is in her log before the assistant is built: {:#?}", log_lines(&key));

        // The assistant, built as a chat builds it, its model faked.
        let hand = app.session_log_hand();
        let db = app.db.clone().unwrap();
        let generate: Arc<dyn Fn(&str, u32) -> anyhow::Result<String> + Send + Sync> = Arc::new(|_p: &str, _m: u32| Ok("{}".into()));
        let mut o = Orchestrator::for_host_tests_with_model(db, app.orch_tx.clone(), paths(), 4096, generate);
        let (orch, dc, ic, ak, docs, mail) = (
            app.orch.clone(),
            app.decision_rx_cell.clone(),
            app.injection_decision_rx_cell.clone(),
            app.account_key.clone(),
            app.docs.clone(),
            app.mail_host.clone(),
        );
        app.rt.block_on(async move {
            super::super::wire_new_orchestrator(&mut o, &dc, &ic, &ak, &docs).await;
            super::super::hand_session_log(&mut o, &hand);
            super::super::mail_host::give_mail_source(&mail, &o);
            *orch.lock().await = Some(Arc::new(o));
        });
        let o = app.orch.blocking_lock().clone().expect("the assistant is in the shell's cell");
        let _ = app.rt.block_on(o.handle_chat(CHAT));
        drop(o);
        frames(&mut app, 3);

        // A second fetch, refused at the gate as the first.
        app.fetch_mail();
        assert!(until(&mut app, 15, |_| asked.count(SERVER) >= 2), "setup: the second fetch reached the gate for {SERVER}");
        let k = key.clone();
        let _ = until(&mut app, 10, move |_| refused_at(&log_lines(&k)).len() > before + 1);
        let _ = app.close_before_exit(super::super::EXIT_CLOSE_BOUND);

        let p = paths();
        let checked = sovereign_ai::session_log::quarantine_unverifiable(&p.dir, key.derive_session_log_key(), Some(&p.beacon));
        assert!(
            matches!(checked, Ok(None)),
            "LG5: one writer: her log, written by the gate and the assistant in one session, verifies as one chain (found {checked:?})"
        );
        let lines = log_lines(&key);
        let gate = refused_at(&lines);
        let chat = lines.iter().position(|l| l.contains(CHAT));
        assert!(gate.len() >= before + 2, "LG7: both fetches are in her log: {lines:#?}");
        let Some(chat) = chat else { panic!("LG5: the assistant's chat turn is in the same log: {lines:#?}") };
        let (first, last) = (gate[before], *gate.last().unwrap());
        assert!(
            first < chat && chat < last,
            "LG5: one log, in order: the unlock's fetch ({first}), her chat turn ({chat}), the second fetch ({last}): {lines:#?}"
        );
    }

    /// LG5: a key that cannot be installed (the log's directory cannot be made) is said at the
    /// unlock, with no chat.
    pub(super) fn a_key_that_cannot_be_installed_is_said_at_the_unlock() {
        let key = testing::account_key();
        crate::crypto::create_auth_store(PRIMARY.as_bytes(), DURESS.as_bytes()).expect("setup: create auth.store");
        let p = paths();
        if let Some(parent) = p.dir.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(&p.dir, b"not a directory").expect("setup: a file stands where the log's directory would be");

        let (mut app, _) = logged_in(key, "lg5-unlock-off");
        let ok = until(&mut app, 15, |a| said(a).iter().any(|s| s.contains(LOGGING_OFF)));
        assert!(app.orch.blocking_lock().is_none(), "setup: no assistant was built in this session");
        assert!(
            ok,
            "LG5: a log key that cannot be installed (logging off for the session) is said at the unlock, with no chat: {:#?}",
            said(&app)
        );
        shut_runtime(&mut app);
        std::mem::forget(app);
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

        /// One launch, run by its parent test in a child process on a profile of its own.
        #[test]
        #[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
        fn child_entry() {
            let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
            match scenario.as_str() {
                $(stringify!($name) => scenarios::$name(),)*
                other => panic!("unknown scenario {other}"),
            }
        }
    };
}

launched!(
    a_fetch_at_the_unlock_with_no_chat_is_in_her_log,
    the_assistant_built_later_writes_through_the_same_writer,
    a_key_that_cannot_be_installed_is_said_at_the_unlock,
);
