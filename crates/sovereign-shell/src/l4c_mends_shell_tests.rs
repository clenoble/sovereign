//! **Three mends placed with step L4c** (plan `v0.0.14-scope.md`, « L4 in steps, for the chain »,
//! step 4, and spec ch. 09 at v2.0.205), in the native shell.
//!
//! 1. **LG7, the gate's account in the open persona's session log** (spec ch. 02, LG7: « Each
//!    request it lets through, and each it refuses, is written to the session log (ch. 08, *Session
//!    log*) with its persona, purpose, server and outcome, and never its content or a credential. A
//!    request is written in its own persona's log, never in another's. »). Until this step the shell
//!    wrote the gate's lines to its debug log (`tracing`).
//! 2. **SW10's sentence names messages** (spec ch. 09, SW5, the message half: « SW10's sentence
//!    names what was left: « 2 documents and 1 message could not be changed. Press « {button} »
//!    again to try them again. », « 1 message could not be changed. Press « {button} » again to try
//!    it again. »; documents alone read as before. »).
//! 3. **A review received from another device reaches this device's stored bodies** (SW5: « a
//!    device that holds the message applies it to its stored body when the state arrives »): the
//!    shell's wiring, read in the source. The behaviour, two devices and a sync round, is
//!    `tests/c_sweep_review_arrives.rs`.
//!
//! **How LG7 is read** (each a reading; the implementer may report one as wrong):
//! - « With its persona »: the line is in that persona's own log; no word for the persona is asked
//!   (the gate's own line says « this persona », so that a duress session's log does not say what it
//!   is).
//! - « Purpose »: the gate's word for it, « fetch mail ». « Server »: its name. « Outcome »: the line
//!   of a refused request says « refused », the line of a request let through does not.
//! - A request let through needs a server that passes TLS twice, which a headless test does not
//!   have: it is given to the log the shell handed the gate (`MailHost::gate_log`), as the gate gives
//!   it. A refused request goes through the gate itself: a fetch of an account added in the form,
//!   whose server's name finds no address.
//! - « Its own persona's log, never in another's »: the primary persona's log and the duress
//!   persona's, each read with its own key, each holds its own two lines and none of the other's.
//! - « Never to `tracing` »: a subscriber set for the child process sees no event naming any of the
//!   servers.
//! - The log is read as the session reads it, `SessionLog::load_recent_encrypted` over the persona's
//!   orchestrator state directory and its log key. The test's orchestrator holds that log, wired as
//!   the shell wires its own, before the mail host is installed.
//!
//! **The seams:**
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `MailHost::gate_log` | `pub(crate) fn gate_log(&self) -> Arc<dyn sovereign_comms::gate::GateLog>` | LG7: the log the shell gave this persona's session on the gate, the one `Gate::open` writes to |
//! | `App::pii_review_said` | as lot F named it | SW10: the outcome's ids name messages as `mail:<identity>`, as `ReviewRow::documents` says |
//! | `SyncService::on_pii_review_arrived`, `PiiReview::apply_received_review` | named in `tests/c_sweep_review_arrives.rs` | SW5: the shell gives its sync service the review over the persona's message bodies |
//!
//! The account form's helpers and its seams are `c_comms_l4c_tests.rs`'s.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use sovereign_ai::docs_host::testing;
use sovereign_ai::orchestrator::OrchestratorStatePaths;
use sovereign_ai::session_log::SessionLog;
use sovereign_ai::Orchestrator;
use sovereign_comms::gate::{GateConfig, GateLogLine, Outcome, Purpose, Server};
use sovereign_core::auth::PersonaKind;
use sovereign_crypto::account_key::AccountKey;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::GraphDB;

use super::c_comms_l4c_tests::{add_account, close_form, frames, until, Asked, Recording, ON_DEVICE};
use super::first_run_tests::{launch, notice_text, profile, shut_runtime, CHILD_VAR, H, W};
use super::App;

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= LG7

const P_REFUSED: &str = "imap.lg7-primary-refused.example";
const P_THROUGH: &str = "imap.lg7-primary-through.example";
const D_REFUSED: &str = "imap.lg7-duress-refused.example";
const D_THROUGH: &str = "imap.lg7-duress-through.example";
const P_ADDRESS: &str = "primary@lg7.example";
const D_ADDRESS: &str = "duress@lg7.example";

/// Every event the child process emits through `tracing`, with its fields.
fn captured() -> &'static Arc<Mutex<Vec<String>>> {
    static C: OnceLock<Arc<Mutex<Vec<String>>>> = OnceLock::new();
    C.get_or_init(|| Arc::new(Mutex::new(Vec::new())))
}

struct Capture(Arc<Mutex<Vec<String>>>);

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for Capture {
    fn on_event(&self, event: &tracing::Event<'_>, _ctx: tracing_subscriber::layer::Context<'_, S>) {
        struct Fields(String);
        impl tracing::field::Visit for Fields {
            fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
                self.0.push_str(&format!(" {}={value:?}", field.name()));
            }
        }
        let mut f = Fields(event.metadata().target().to_string());
        event.record(&mut f);
        self.0.lock().unwrap().push(f.0);
    }
}

fn capture_tracing() {
    use tracing_subscriber::layer::SubscriberExt;
    let sub = tracing_subscriber::registry().with(Capture(captured().clone()));
    tracing::subscriber::set_global_default(sub).expect("setup: the child process sets its own subscriber");
}

fn paths(persona: PersonaKind) -> OrchestratorStatePaths {
    OrchestratorStatePaths::for_persona(&sovereign_core::sovereign_dir(), persona)
}

/// A shell unlocked as `persona` with `key`, its orchestrator wired as the shell wires its own (so
/// it holds the persona's session log), mail on with a recording resolver.
fn unlocked_as(persona: PersonaKind, key: Arc<AccountKey>, tag: &str) -> (App, Asked) {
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
    (app, asked)
}

/// Each entry of `persona`'s session log, its fields joined.
fn log_lines(persona: PersonaKind, key: &AccountKey) -> Vec<String> {
    SessionLog::load_recent_encrypted(&paths(persona).dir, 100_000, &key.derive_session_log_key())
        .into_iter()
        .map(|e| {
            [Some(e.entry_type), e.action, e.details, e.content, e.mode, e.intent]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" | ")
        })
        .collect()
}

fn naming<'a>(lines: &'a [String], host: &str) -> Vec<&'a String> {
    lines.iter().filter(|l| l.contains(host)).collect()
}

/// One persona's two requests: one refused by the gate (a fetch of an account added in the form,
/// its server's name finding no address), one let through (given to the log the shell handed the
/// gate). Waits until the persona's log holds both.
fn two_requests(persona: PersonaKind, key: Arc<AccountKey>, address: &str, refused: &str, through: &str) {
    let (mut app, asked) = unlocked_as(persona, key.clone(), &format!("lg7-{refused}"));
    add_account(&mut app, address, refused, ON_DEVICE);
    close_form(&mut app);
    app.fetch_mail();
    assert!(until(&mut app, 15, |_| asked.count(refused) >= 1), "setup: the fetch reached the gate for {refused}");
    app.mail_host.as_ref().unwrap().gate_log().record(GateLogLine {
        persona: Some(persona),
        purpose: Some(Purpose::FetchMail),
        server: Server { host: through.to_string(), port: 993 },
        outcome: Outcome::LetThrough,
    });
    let k = key.clone();
    let ok = until(&mut app, 15, move |_| {
        let lines = log_lines(persona, &k);
        !naming(&lines, refused).is_empty() && !naming(&lines, through).is_empty()
    });
    assert!(ok, "LG7: the {persona:?} persona's log holds both requests: {:#?}", log_lines(persona, &key));
    shut_runtime(&mut app);
    std::mem::forget(app);
}

fn lg7_scenario() {
    capture_tracing();
    let primary = testing::account_key();
    let duress = Arc::new(AccountKey::from_bytes([0xD7; 32]));
    two_requests(PersonaKind::Primary, primary.clone(), P_ADDRESS, P_REFUSED, P_THROUGH);
    two_requests(PersonaKind::Duress, duress.clone(), D_ADDRESS, D_REFUSED, D_THROUGH);

    for (persona, key, refused, through, others) in [
        (PersonaKind::Primary, &primary, P_REFUSED, P_THROUGH, [D_REFUSED, D_THROUGH]),
        (PersonaKind::Duress, &duress, D_REFUSED, D_THROUGH, [P_REFUSED, P_THROUGH]),
    ] {
        let lines = log_lines(persona, key);
        let r = naming(&lines, refused);
        assert!(
            r.iter().any(|l| l.contains("fetch mail") && l.to_lowercase().contains("refused")),
            "LG7 ({persona:?}): the refused request's line names its purpose and its outcome: {r:#?}"
        );
        let t = naming(&lines, through);
        assert!(
            t.iter().any(|l| l.contains("fetch mail") && !l.to_lowercase().contains("refused")),
            "LG7 ({persona:?}): the line of the request let through names its purpose, and is not a refusal: {t:#?}"
        );
        for other in others {
            assert!(naming(&lines, other).is_empty(), "LG7: a request is never written in another persona's log: {other} in {persona:?}'s");
        }
        assert!(
            !lines.iter().any(|l| l.contains(super::c_comms_l4c_tests::SECRET)),
            "LG7 ({persona:?}): never a credential in the log"
        );
    }
    let events = captured().lock().unwrap().clone();
    for host in [P_REFUSED, P_THROUGH, D_REFUSED, D_THROUGH] {
        let found: Vec<&String> = events.iter().filter(|e| e.contains(host)).collect();
        assert!(found.is_empty(), "LG7: the gate's account goes to the session log, never to `tracing`: {found:#?}");
    }
}

/// LG7: a request let through and one refused, each in the open persona's session log with its
/// purpose, server and outcome; the other persona's log holds neither; no line of them goes to
/// `tracing`.
#[test]
fn lg7_the_gates_account_is_in_the_open_personas_session_log_never_another_nor_tracing() {
    let p = profile();
    launch(module(), "lg7", p.path());
}

#[test]
#[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    match scenario.as_str() {
        "lg7" => lg7_scenario(),
        other => panic!("unknown scenario {other}"),
    }
}

// ======================================================================= SW10, messages named

fn ensure_test_data_dir() {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        if let Some(d) = std::env::var_os("SOVEREIGN_DATA_DIR") {
            return d.into();
        }
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let d = std::env::temp_dir().join(format!("sov-l4c-mends-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::env::set_var("SOVEREIGN_DATA_DIR", &d);
        d
    });
}

fn open_shell() -> App {
    ensure_test_data_dir();
    let mut app = App::new();
    app.locked = false;
    app
}

fn outcome(rewritten: &[&str], left: &[&str]) -> sovereign_ai::pii::review::ReviewOutcome {
    sovereign_ai::pii::review::ReviewOutcome {
        rewritten: rewritten.iter().map(|s| s.to_string()).collect(),
        left: left.iter().map(|s| s.to_string()).collect(),
    }
}

const MAIL_ID: &str = "mail:3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c";
const MAIL_ID_2: &str = "mail:4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d";

/// SW10 (ch. 09, v2.0.205): « 2 documents and 1 message could not be changed. Press « {button} »
/// again to try them again. »
#[test]
fn sw10_two_documents_and_one_message_left_are_both_named() {
    let mut app = open_shell();
    app.pii_review_said(
        sovereign_db::schema::ReviewState::Dismissed,
        &outcome(&[MAIL_ID_2], &["document:b", "document:c", MAIL_ID]),
    );
    let said = notice_text(&app).unwrap_or_else(|| panic!("a notice says what was left"));
    assert!(
        said.contains("2 documents and 1 message could not be changed. Press \u{ab} Dismiss \u{bb} again to try them again."),
        "the sentence, whole: {said:?}"
    );
    assert!(!said.contains("mail:") && !said.contains("3c3c"), "no message named: {said:?}");
}

/// SW10: « 1 message could not be changed. Press « {button} » again to try it again. »
#[test]
fn sw10_one_message_left_alone_is_named_in_the_singular() {
    let mut app = open_shell();
    app.pii_review_said(sovereign_db::schema::ReviewState::Confirmed, &outcome(&["document:a"], &[MAIL_ID]));
    let said = notice_text(&app).unwrap_or_else(|| panic!("a notice says what was left"));
    assert!(
        said.contains("1 message could not be changed. Press \u{ab} Keep \u{bb} again to try it again."),
        "the sentence, whole: {said:?}"
    );
    assert!(!said.contains("document"), "no document was left, none is counted: {said:?}");
}

/// SW10: « documents alone read as before ».
#[test]
fn sw10_documents_alone_read_as_before() {
    let mut app = open_shell();
    app.pii_review_said(sovereign_db::schema::ReviewState::Dismissed, &outcome(&[MAIL_ID], &["document:b", "document:c"]));
    let said = notice_text(&app).unwrap_or_else(|| panic!("a notice says what was left"));
    assert!(
        said.contains("2 documents could not be changed. Press \u{ab} Dismiss \u{bb} again to try them again."),
        "the sentence, as before: {said:?}"
    );
    assert!(!said.contains("message"), "no message was left, none is named: {said:?}");
}

// ======================================================================= SW5, the shell's wiring

/// Every source file of the shell that is not a test.
fn shell_sources() -> String {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = String::new();
    let mut stack = vec![dir];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs")
                && !p.file_stem().is_some_and(|s| s.to_string_lossy().ends_with("_tests"))
            {
                out.push_str(&std::fs::read_to_string(&p).unwrap());
            }
        }
    }
    out
}

/// SW5 (ch. 09, v2.0.205): « Her review reaches every device that holds the message. […] a device
/// that holds the message applies it to its stored body when the state arrives ». Read in the
/// source: the shell gives its sync service a hook for the reviews that arrive
/// (`on_pii_review_arrived`), and the hook applies them over the persona's message bodies
/// (`apply_received_review`, with `with_mail`). Its limits: it reads names, not that the code runs;
/// the behaviour is held in `tests/c_sweep_review_arrives.rs`.
#[test]
fn sw5_the_shell_applies_a_review_received_by_sync_to_its_message_bodies_read_in_the_source() {
    let src = shell_sources();
    assert!(src.contains("on_pii_review_arrived("), "the shell gives its sync service the hook for reviews that arrive");
    assert!(src.contains("apply_received_review("), "the hook applies the received review on this device");
}
