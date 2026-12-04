//! **Two mends placed with step L4d** (plan `v0.0.14-scope.md`, « L4 in steps, for the chain »,
//! step 5), in the native shell.
//!
//! 1. **CM24 by domain, in the account form** (spec ch. 13, CM24 at v2.0.208, and CM26): « Known in
//!    v0.0.14: `imap.gmail.com` by the name `mx.google.com`, `imap.fastmail.com` by the domain
//!    `messagingengine.com` »; and the form says, « for a server whose provider's identifier is not
//!    known, « Sovereign does not know how {server} checks senders, so all its mail will be in « Not
//!    recognized ». » ». Until this mend, Fastmail's provider was not known, and the form said so of
//!    `imap.fastmail.com`. The verdict by domain, the table of known providers and a Fastmail
//!    account's fetch are held in `sovereign-comms`, `tests/mail_engine/cm24_by_domain.rs`.
//! 2. **LG7, the last lines before she quits** (spec ch. 02, LG7: « Each request it lets through, and
//!    each it refuses, is written to the session log (ch. 08, *Session log*) with its persona,
//!    purpose, server and outcome »). As built at L4c, the gate's log takes the orchestrator's cell by
//!    `try_lock`: while a chat turn holds the cell, a line waits for the next line or for the next
//!    orchestrator given the mail source, and the lines that waited when she quits are lost.
//!
//! **How LG7 is read here** (the implementer may report a reading as wrong, not edit it):
//! - « While a turn runs » is stood for by holding the shell's orchestrator cell (`App::orch`), as a
//!   turn holds it, on another thread, while the gate's line is given to the log the shell handed the
//!   gate (`MailHost::gate_log`, L4c's seam), as the gate gives it. A request let through needs a
//!   server that passes TLS twice, which a headless test does not have (as in L4c's LG7 test).
//! - The turn then ends (the cell is released), no other line comes and no orchestrator is built,
//!   and the shell closes as `main` closes it (`App::close_before_exit` with its bound). After that,
//!   the persona's session log, read as the session reads it (`SessionLog::load_recent_encrypted`
//!   over the persona's orchestrator directory and its log key), holds the line.
//! - It is not asked whether the line is written while the turn still runs, or after it.
//!
//! **The seams:** L4c's (`MailHost::gate_log`, `App::mail_gate_config`), C6's
//! (`App::close_before_exit`, `EXIT_CLOSE_BOUND`). Nothing new.
//!
//! Each test is one launch of this binary in a child process, on a temporary profile of its own
//! (`SOVEREIGN_DATA_DIR`): the session log and the mail stores live in the data directory.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::sync::Arc;
use std::time::Duration;

use accesskit::{Action, ActionRequest, NodeId, Role as AkRole, TreeId, TreeUpdate};
use sovereign_ai::docs_host::testing;
use sovereign_ai::orchestrator::OrchestratorStatePaths;
use sovereign_ai::session_log::SessionLog;
use sovereign_ai::Orchestrator;
use sovereign_comms::gate::{GateConfig, GateLogLine, Outcome, Purpose, Server};
use sovereign_core::auth::PersonaKind;
use sovereign_crypto::account_key::AccountKey;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::GraphDB;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::c_comms_l4c_tests::{frames, Asked, Recording};
use super::first_run_tests::{is_button, is_field, launch, profile, shut_runtime, CHILD_VAR, H, W};
use super::App;

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= the contract's words

fn unknown_provider(server: &str) -> String {
    format!("Sovereign does not know how {server} checks senders, so all its mail will be in \u{ab} Not recognized \u{bb}.")
}

/// The form's words, as L4c's tests hold them.
const ADD_AN_ACCOUNT: &str = "Add an account";
const SERVER_FIELD: &str = "Mail server";

// ======================================================================= a shell, unlocked

fn paths(persona: PersonaKind) -> OrchestratorStatePaths {
    OrchestratorStatePaths::for_persona(&sovereign_core::sovereign_dir(), persona)
}

/// A shell unlocked as the primary persona on an encrypted in-memory store, its orchestrator wired
/// as the shell wires its own (so that it holds the persona's session log), mail on with a resolver
/// that writes down each name and finds no address.
fn unlocked(tag: &str, key: Arc<AccountKey>) -> (App, Asked) {
    let persona = PersonaKind::Primary;
    let mut app = App::new();
    app.test_view = Some((W, H));
    let store: Arc<EncryptedGraphDB> = app.rt.block_on(testing::encrypted_memory_store(tag));
    app.account_key = Some(key);
    app.db = Some(store.clone() as Arc<dyn GraphDB>);
    app.persona = Some(persona);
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

    let db = app.db.clone().unwrap();
    let generate: Arc<dyn Fn(&str, u32) -> anyhow::Result<String> + Send + Sync> = Arc::new(|_p: &str, _m: u32| Ok("{}".into()));
    let mut o = Orchestrator::for_host_tests_with_model(db, app.orch_tx.clone(), paths(persona), 4096, generate);
    let (orch, dc, ic, ak, docs) =
        (app.orch.clone(), app.decision_rx_cell.clone(), app.injection_decision_rx_cell.clone(), app.account_key.clone(), app.docs.clone());
    app.rt.block_on(async move {
        super::wire_new_orchestrator(&mut o, &dc, &ic, &ak, &docs).await;
        *orch.lock().await = Some(Arc::new(o));
    });

    let asked = Asked::default();
    let a = asked.clone();
    app.mail_gate_config = Arc::new(move || GateConfig { resolver: Arc::new(Recording(a.clone())), ..GateConfig::builtin() });
    app.mail_switch = true;
    app.install_mail_host();
    assert!(app.mail_host_installed(), "setup: the persona's mail host is installed");
    frames(&mut app, 2);
    (app, asked)
}

// ======================================================================= the tree, as read

fn tree(app: &mut App) -> TreeUpdate {
    frames(app, 1);
    app.build_a11y_tree()
}

fn spoken(up: &TreeUpdate, id: NodeId) -> String {
    crate::a11y_spoken::spoken_name(&up.nodes, id)
}

fn role(up: &TreeUpdate, id: NodeId) -> AkRole {
    up.nodes.iter().find(|(i, _)| *i == id).map(|(_, n)| n.role()).unwrap_or(AkRole::Unknown)
}

/// Every string the tree holds: each node's spoken name, label, value and description.
fn strings(up: &TreeUpdate) -> Vec<String> {
    let mut v = Vec::new();
    for (id, n) in &up.nodes {
        v.push(spoken(up, *id));
        v.extend(n.label().map(str::to_string));
        v.extend(n.value().map(str::to_string));
        v.extend(n.description().map(str::to_string));
    }
    v
}

fn dump(up: &TreeUpdate) -> String {
    up.nodes.iter().map(|(id, n)| format!("{id:?} {:?} {:?} value={:?}", n.role(), spoken(up, *id), n.value())).collect::<Vec<_>>().join("\n")
}

/// The form's adding view, the server field holding `server`, as she types it.
fn typed_server(app: &mut App, server: &str) -> TreeUpdate {
    app.key_pressed(&Key::Character("e".into()), Some("e"), ModifiersState::empty());
    frames(app, 2);
    assert!(app.mail_account_form_open(), "setup: `e` opens the account form while mail is on");
    let up = tree(app);
    let add = up
        .nodes
        .iter()
        .map(|(id, _)| *id)
        .find(|id| is_button(role(&up, *id)) && spoken(&up, *id) == ADD_AN_ACCOUNT)
        .unwrap_or_else(|| panic!("setup: « {ADD_AN_ACCOUNT} » is in the form:\n{}", dump(&up)));
    app.a11y_action(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: add, data: None });
    frames(app, 2);
    for _ in 0..30 {
        let up = tree(app);
        if is_field(role(&up, up.focus)) && spoken(&up, up.focus) == SERVER_FIELD {
            break;
        }
        app.key_pressed(&Key::Named(NamedKey::Tab), None, ModifiersState::empty());
    }
    let up = tree(app);
    assert!(spoken(&up, up.focus) == SERVER_FIELD, "setup: Tab reaches the field « {SERVER_FIELD} »:\n{}", dump(&up));
    for c in server.chars() {
        let t = c.to_string();
        app.key_pressed(&Key::Character(t.as_str().into()), Some(&t), ModifiersState::empty());
    }
    frames(app, 3);
    tree(app)
}

// ======================================================================= the scenarios

mod scenarios {
    use super::*;

    /// CM24, CM26: Fastmail's server is known (by its domain), so the form does not say its mail
    /// will all be in « Not recognized »; Gmail's neither; a server of no known provider still is.
    pub(super) fn cm24_the_form_knows_fastmail_and_gmail_and_not_another_server() {
        for (server, known) in [("imap.fastmail.com", true), ("imap.gmail.com", true), ("imap.example.org", false)] {
            let (mut app, _) = unlocked(&format!("l4d-mend-{server}"), testing::account_key());
            let up = typed_server(&mut app, server);
            let says = strings(&up).iter().any(|s| s.contains(&unknown_provider(server)));
            if known {
                assert!(!says, "CM24: {server}'s provider is known in v0.0.14, and the form said it is not:\n{}", dump(&up));
            } else {
                assert!(says, "CM26: the sentence for a server of no known provider, whole, before she adds:\n{}", dump(&up));
            }
            shut_runtime(&mut app);
            std::mem::forget(app);
        }
    }

    /// LG7: a request let through while a turn holds the orchestrator's cell, the turn then ended,
    /// the shell closed: its line is in the open persona's session log.
    pub(super) fn lg7_a_line_given_while_a_turn_runs_is_in_the_log_after_the_shell_closes() {
        const THROUGH: &str = "imap.lg7-during-a-turn.example";
        let key = testing::account_key();
        let (mut app, _) = unlocked("l4d-mend-lg7", key.clone());
        let log = app.mail_host.as_ref().expect("the mail host").gate_log();

        // A turn holds the cell, on another thread, until it is told to end.
        let cell = app.orch.clone();
        let (held_tx, held_rx) = std::sync::mpsc::channel::<()>();
        let (end_tx, end_rx) = std::sync::mpsc::channel::<()>();
        let turn = std::thread::spawn(move || {
            let guard = cell.blocking_lock();
            held_tx.send(()).unwrap();
            let _ = end_rx.recv_timeout(Duration::from_secs(30));
            drop(guard);
        });
        held_rx.recv_timeout(Duration::from_secs(10)).expect("setup: the turn holds the orchestrator's cell");

        log.record(GateLogLine {
            persona: Some(PersonaKind::Primary),
            purpose: Some(Purpose::FetchMail),
            server: Server { host: THROUGH.to_string(), port: 993 },
            outcome: Outcome::LetThrough,
        });
        frames(&mut app, 3);

        // The turn ends; nothing else is given to the log; she quits.
        end_tx.send(()).unwrap();
        turn.join().unwrap();
        drop(log);
        let closed = app.close_before_exit(super::super::EXIT_CLOSE_BOUND);
        let _ = closed;

        let lines: Vec<String> = SessionLog::load_recent_encrypted(&paths(PersonaKind::Primary).dir, 100_000, &key.derive_session_log_key())
            .into_iter()
            .map(|e| [Some(e.entry_type), e.action, e.details, e.content, e.mode, e.intent].into_iter().flatten().collect::<Vec<_>>().join(" | "))
            .collect();
        assert!(
            lines.iter().any(|l| l.contains(THROUGH) && l.contains("fetch mail")),
            "LG7: the request let through while a turn ran is in her session log once the shell has closed: {lines:#?}"
        );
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
    cm24_the_form_knows_fastmail_and_gmail_and_not_another_server,
    lg7_a_line_given_while_a_turn_runs_is_in_the_log_after_the_shell_closes,
);
