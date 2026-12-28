//! C-HOST AT14 in the shell: **« Open X » opens it, on the desktop** (spec ch. 08, *Action
//! targets*, AT14, v2.0.234). Decision made by Claude Fable 5.2 (2026-12-01), based on principles
//! set by the project owner (2026-11-14).
//!
//! The contract, as the tests read it:
//! - the document the assistant's `open` (or `navigate`) names opens as a click on its card does,
//!   through the same function every opening of a document window goes through (AT8): its window
//!   opens on top, or, already open, comes to the front; the Chat stays open under it;
//! - a document no longer on the canvas (put in the trash since it was named) opens no window, and
//!   the click's notice says so (« Not on the canvas »); a document the editor cannot open opens no
//!   window, with its notice (ch. 12, E3);
//! - opening closes nothing, so no unsaved-edits prompt is asked;
//! - while the screen is locked nothing opens: an `open` that arrives after the lock is dropped.
//! - **only `open` and `navigate` open a window** (decision made by Claude Fable 5.2 (2026-12-01),
//!   based on principles set by the project owner (2026-11-14)): a `restore` or a find-and-replace
//!   asked by a sentence also sends `DocumentOpened`; it changes the document, its reply is its
//!   own, and no window opens or comes to the front. How the shell tells them apart is not read
//!   here: only what she sees.
//!
//! **The reply's words** (spec v2.0.235, AT14; decision made by Claude Fable 5.2 (2026-12-01),
//! based on principles set by the project owner (2026-11-14)): the reply to `open` and `navigate`
//! says « Opening '…' », never « Opened », written when the action runs. Tests 1 and 2 read it from
//! the chat's lines; nothing else here reads the reply.
//!
//! **The path.** Through v0.0.13 the orchestrator sent its event and the shell, which had no arm
//! for it, opened nothing: the fault was that nothing listened. So no test here calls the shell's
//! opening function to make the document open. Each one drives the assistant end to end: her
//! request goes to `App::dispatch_chat`, the orchestrator classifies it (a fake model answers the
//! classification), resolves the title against the store and sends its events on the shell's
//! orchestrator channel, and frames (`App::build_scene`) drain that channel, as the running shell
//! does.
//!
//! **Seams used** (all exist on the base this file was written on):
//!
//! | Seam | What it is | Used for |
//! |---|---|---|
//! | `Orchestrator::for_host_tests_with_model` (`sovereign-ai`, `test-support`) | an orchestrator over a fake model whose `generate` the test answers | the assistant, with no real model |
//! | `super::wire_new_orchestrator` | the shell's own wiring of a new orchestrator (decision channels, account key, document service) | wired as the shell wires its own |
//! | `App::orch` | the cell that holds the shell's orchestrator | the fake one installed there |
//! | `App::dispatch_chat` | her chat text sent to the orchestrator | her request |
//! | `App::orch_tx` / `App::orch_rx` | the orchestrator's channel to the shell | see « held in transit » below |
//! | `App::build_scene` | one frame: drains the channel, runs the editors | the shell's own handling |
//! | `App::windows` (last = on top), `Window::bounds`, `DocWindow::doc_id` | the window stack | what is open, and in what order |
//! | `App::notice` (`said`: title, body) | the notice on screen | « Not on the canvas », E3 |
//! | `App::unsaved_prompt` | the unsaved-edits prompt | none is asked |
//! | `App::locked` | the state the screen's gate reads (the login screen owns the shell while it is true) | the lock (see below) |
//! | `App::handle_click`, `App::card_at`, `App::frame_fit`, `App::test_view` | a click on the canvas | the click on a card, to compare with (test 8, and E3's notice) |
//! | `App::open_doc_window(card index)` | the card's own opening (the same one the tests of AT8 and E1 use) | setup only: a window already open (tests 3 and 6) |
//! | `editor_v2::route_key`, `EditorPane::has_unsaved` | typing in the editor | unsaved edits (test 6) |
//!
//! **Held in transit.** For the two cases where something must change between the naming and the
//! shell's handling (a document put in the trash; the lock), the test lets the orchestrator run to
//! the end of its action, takes its events off `orch_rx` before any frame, changes the state, then
//! puts the same events back on `orch_tx`, in the order sent, unchanged. The other tests do the
//! same with nothing in between, so every test delivers the events exactly as the orchestrator sent
//! them. A setup assertion checks that the orchestrator did send `DocumentOpened`.
//!
//! **The lock.** The desktop shell has, on this base, no action that locks a session once unlocked
//! (no lock key, no lock at the device's sleep): `App::locked` is what the gate reads, and these
//! tests set it, as the fixtures of other tests do to start on the login screen, and clear it as
//! the unlock does. « Nothing queued for after the unlock » is read as: once the flag is cleared,
//! frames open no window.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong,
//! not edit it):
//! - « On top »: the last window of `App::windows`. « The Chat stays open under it »: a Chat window
//!   is still in the stack, before the document's.
//! - « No second window »: exactly one window shows that document, and the number of windows is
//!   unchanged.
//! - E3's notice: the one a click on the same card gives (title « Document », its body beginning
//!   « This document can't be shown »), compared with it.
//! - « As a click does » (test 8): the window stack after the event, each window read as its kind,
//!   the title of the document it shows, and its bounds, equals the stack after a click on the card
//!   in a twin workspace; neither leaves a notice or an unsaved-edits prompt.
//!
//! Written before the code by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use vello::kurbo::{Point, Rect};
use sovereign_ai::docs_host::{new_user_document, testing};
use sovereign_ai::Orchestrator;
use sovereign_core::interfaces::OrchestratorEvent;
use sovereign_core::security::ActionDecision;
use sovereign_docs::{Edit, EditContent, Origin};
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::schema::{Document, Thread};
use sovereign_db::traits::GraphDB;
use sovereign_editor::host::ClipboardPrivacy;
use sovereign_editor::input::Modifiers;
use sovereign_editor::{Position, Selection};
use winit::keyboard::Key as WKey;

use super::editor_v2::{self, route_key, SystemClipboard};
use super::first_run_tests::{shut_runtime, H, W};
use super::{App, WindowContent, WindowKind};

// ======================================================================= fixtures

/// `SOVEREIGN_DATA_DIR` when the run sets it (it should), otherwise a fresh temporary directory
/// set once for the process: never the user's `~/.sovereign`.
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
        let d = std::env::temp_dir().join(format!("sov-c-host-open-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::env::set_var("SOVEREIGN_DATA_DIR", &d);
        d
    });
}

/// An in-memory system clipboard: nothing here reaches hers.
#[derive(Default)]
struct MemClipboard(Option<String>);
impl SystemClipboard for MemClipboard {
    fn write_text(&mut self, text: &str, _privacy: ClipboardPrivacy) -> Result<(), String> {
        self.0 = Some(text.to_string());
        Ok(())
    }
    fn read_text(&mut self) -> Option<String> {
        self.0.clone()
    }
    fn change_count(&self) -> Option<u64> {
        None
    }
    fn clear(&mut self) -> Result<(), String> {
        self.0 = None;
        Ok(())
    }
}

/// A shell unlocked on an encrypted in-memory store with one thread, as `try_login` unlocks (no
/// auth store, no P2P), with no window open.
struct World {
    app: App,
    store: Arc<EncryptedGraphDB>,
    thread: String,
}

fn world(tag: &str) -> World {
    ensure_test_data_dir();
    editor_v2::use_test_system_clipboard(Box::new(MemClipboard::default()));
    let mut app = App::new();
    app.test_view = Some((W, H));
    let store: Arc<EncryptedGraphDB> = app.rt.block_on(testing::encrypted_memory_store(tag));
    let thread = app
        .rt
        .block_on(store.create_thread(Thread::new("Lane".into(), String::new())))
        .unwrap()
        .id_string()
        .unwrap();
    app.account_key = Some(testing::account_key());
    app.db = Some(store.clone() as Arc<dyn GraphDB>);
    app.persona = Some(sovereign_core::auth::PersonaKind::Primary);
    app.install_document_service(store.clone());
    // The one-time migration over the store as it was at the unlock, before any row is written.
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
    World { app, store, thread }
}

fn done(w: World) {
    let mut app = w.app;
    shut_runtime(&mut app);
    std::mem::forget(app);
}

impl World {
    /// A document created through the service, the canvas reloaded and framed. Its card's id.
    fn add_doc(&mut self, title: &str, text: &str) -> String {
        let docs = self.app.docs.clone().expect("unlocked: a document service");
        let out = self.app.rt.block_on(docs.create(new_user_document(title, &self.thread, text))).unwrap();
        self.reload();
        out.id
    }

    /// A row as writers before the service left it: content the editor refuses (E3).
    fn add_raw(&mut self, title: &str, content: &str) -> String {
        let mut d = Document::new(title.into(), self.thread.clone(), true);
        d.content = content.into();
        let id = self.app.rt.block_on(self.store.create_document(d)).unwrap().id_string().unwrap();
        self.reload();
        id
    }

    fn reload(&mut self) {
        self.app.load_workspace_now();
        self.app.frame_fit();
        frames(&mut self.app, 2);
    }

    fn card(&self, id: &str) -> usize {
        self.app.cards.iter().position(|c| c.id == id).unwrap_or_else(|| panic!("setup: no card for {id}"))
    }

    /// The Chat, opened as she opens it.
    fn open_chat(&mut self) {
        self.app.focus_or_toggle(WindowKind::Chat);
        frames(&mut self.app, 1);
        assert!(chat_index(&self.app).is_some(), "setup: the Chat is open");
    }

    /// A document's window opened from its card (setup only).
    fn open_from_card(&mut self, id: &str) {
        let ci = self.card(id);
        self.app.open_doc_window(ci);
        frames(&mut self.app, 1);
        assert_eq!(doc_windows(&self.app, id), 1, "setup: the document's window is open");
    }

    /// A click on document `id`'s card, where the pointer finds it, clear of the windows and of
    /// the lane labels drawn over the cards.
    fn click_card(&mut self, id: &str) {
        let ci = self.card(id);
        let mut at = None;
        let mut y = 0.0;
        'scan: while y < H {
            let mut x = 0.0;
            while x < W {
                let p = Point::new(x, y);
                if self.app.card_at(x, y, W, H) == Some(ci)
                    && !self.app.windows.iter().any(|w| w.bounds.contains(p))
                    && crate::lane_rename::label_at(p, &self.app.label_rects).is_none()
                {
                    at = Some((x, y));
                    // Further in than the card's edge.
                    if self.app.card_at(x + 6.0, y + 6.0, W, H) == Some(ci) {
                        at = Some((x + 6.0, y + 6.0));
                    }
                    break 'scan;
                }
                x += 4.0;
            }
            y += 4.0;
        }
        let (x, y) = at.unwrap_or_else(|| panic!("setup: the card of {id} is under the pointer nowhere on screen"));
        self.app.handle_click(x, y);
        frames(&mut self.app, 3);
    }

    /// Her request, `action` on the document titled `title`, run by the assistant to the end of
    /// its action; its events taken off the shell's channel before any frame (« held in transit »,
    /// in the header).
    fn assistant_events(&mut self, action: &str, title: &str) -> Vec<OrchestratorEvent> {
        install_fake_model(&mut self.app, router(action, title));
        self.app.dispatch_chat(format!("{action} {title}"));
        self.held_until_outcome(action)
    }

    /// The events on the shell's channel up to the action's outcome and what follows it, taken
    /// off before any frame. The orchestrator must have sent `DocumentOpened` among them.
    fn held_until_outcome(&mut self, action: &str) -> Vec<OrchestratorEvent> {
        let end = Instant::now() + Duration::from_secs(30);
        let mut held = Vec::new();
        loop {
            match self.app.orch_rx.recv_timeout(Duration::from_millis(50)) {
                Ok(ev) => {
                    let last = matches!(ev, OrchestratorEvent::ActionExecuted { .. });
                    held.push(ev);
                    if last {
                        break;
                    }
                }
                Err(_) => assert!(Instant::now() < end, "setup: the assistant ran `{action}` within 30 s: {held:?}"),
            }
        }
        // What follows the outcome (the bubble back to idle).
        while let Ok(ev) = self.app.orch_rx.recv_timeout(Duration::from_millis(150)) {
            held.push(ev);
        }
        assert!(
            held.iter().any(|e| matches!(e, OrchestratorEvent::DocumentOpened { .. })),
            "setup: the orchestrator sent its `DocumentOpened` for `{action}`: {held:?}"
        );
        held
    }

    /// Her sentence for an action that asks first (`restore`, `find_replace`): the router answers
    /// `action` on `title`; the shell shows the proposal (frames); she approves it as the button
    /// does (`App::decide_action`, given again until the prompt closes, since an answer to a prompt
    /// shown less than its minimum time is dropped). Its events, held up to the outcome.
    fn approved_events(&mut self, action: &str, title: &str, sentence: &str) -> Vec<OrchestratorEvent> {
        install_fake_model(&mut self.app, router(action, title));
        self.app.dispatch_chat(sentence.into());
        let end = Instant::now() + Duration::from_secs(30);
        while self.app.pending_action.is_none() {
            assert!(Instant::now() < end, "setup: `{sentence}` was proposed within 30 s; chat {:#?}", chat_lines(&self.app));
            frames(&mut self.app, 1);
            std::thread::sleep(Duration::from_millis(10));
        }
        let end = Instant::now() + Duration::from_secs(10);
        while self.app.pending_action.is_some() {
            assert!(Instant::now() < end, "setup: the approval of `{sentence}` was taken within 10 s");
            frames(&mut self.app, 1);
            std::thread::sleep(crate::approval::MIN_VISIBLE / 4);
            self.app.decide_action(ActionDecision::Approve);
        }
        self.held_until_outcome(action)
    }

    /// The document's text as the service reads it.
    fn stored_text(&self, id: &str) -> String {
        let docs = self.app.docs.clone().expect("unlocked: a document service");
        self.app.rt.block_on(docs.read(id)).unwrap().plain_text()
    }

    /// A document created with `first`, then rewritten to `second` by an assistant write: two
    /// versions, the previous one holding `first`.
    fn add_two_versions(&mut self, title: &str, first: &str, second: &str) -> String {
        let id = self.add_doc(title, first);
        let docs = self.app.docs.clone().expect("unlocked: a document service");
        let base = self.app.rt.block_on(docs.read(&id)).unwrap().revision;
        let edit = Edit {
            base,
            title: None,
            content: Some(EditContent::PlainText(second.into())),
            origin: Origin::Assistant,
            explicit: false,
            pasted_tokens: vec![],
        };
        self.app.rt.block_on(docs.save(&id, edit)).unwrap();
        self.reload();
        assert!(self.app.rt.block_on(docs.versions(&id)).unwrap().len() >= 2, "setup: the document has two versions");
        assert!(self.stored_text(&id).contains(second), "setup: the document holds its second text");
        id
    }

    /// The events put back on the shell's channel, in the order sent, then frames.
    fn deliver(&mut self, held: Vec<OrchestratorEvent>) {
        for ev in held {
            self.app.orch_tx.send(ev).unwrap();
        }
        frames(&mut self.app, 3);
    }

    /// Her request run by the assistant and handled by the shell.
    fn ask(&mut self, action: &str, title: &str) {
        let held = self.assistant_events(action, title);
        self.deliver(held);
    }
}

/// An orchestrator over a fake model whose every answer is `answer`, wired as the shell wires its
/// own (`wire_new_orchestrator`), in the app's cell.
fn install_fake_model(app: &mut App, answer: String) {
    let db = app.db.clone().expect("unlocked: a store");
    let generate: Arc<dyn Fn(&str, u32) -> anyhow::Result<String> + Send + Sync> =
        Arc::new(move |_prompt: &str, _max: u32| Ok(answer.clone()));
    // Each orchestrator of these tests keeps its state in a folder of its own. In the shared one, the approvals
    // of every test in the run were counted together in its trust state, and past five in a row a `restore` was
    // approved by earned trust with no question shown, so a test that waits for the question waited in vain (two
    // failures in ten runs, 2026-12-19). What these tests hold is the question and the window, not earned trust.
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let mut paths = crate::crypto::orchestrator_state_paths(app.persona);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    paths.dir = paths.dir.join(format!("host-open-test-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&paths.dir).expect("setup: the orchestrator's own folder");
    let mut o = Orchestrator::for_host_tests_with_model(db, app.orch_tx.clone(), paths, 4096, generate);
    let (orch, dc, ic, ak, docs) = (
        app.orch.clone(),
        app.decision_rx_cell.clone(),
        app.injection_decision_rx_cell.clone(),
        app.account_key.clone(),
        app.docs.clone(),
    );
    app.rt.block_on(async move {
        super::wire_new_orchestrator(&mut o, &dc, &ic, &ak, &docs).await;
        *orch.lock().await = Some(Arc::new(o));
    });
}

/// The router's answer: `action` on the document titled `target`, confidently.
fn router(action: &str, target: &str) -> String {
    serde_json::json!({ "action": action, "target": target, "confidence": 0.97 }).to_string()
}

fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.build_scene(W, H);
    }
}

// ======================================================================= what is seen

fn doc_windows(app: &App, id: &str) -> usize {
    app.windows.iter().filter(|w| matches!(&w.content, WindowContent::Doc(d) if d.doc_id == id)).count()
}

fn doc_index(app: &App, id: &str) -> Option<usize> {
    app.windows.iter().position(|w| matches!(&w.content, WindowContent::Doc(d) if d.doc_id == id))
}

fn any_doc_window(app: &App) -> bool {
    app.windows.iter().any(|w| matches!(&w.content, WindowContent::Doc(_)))
}

fn chat_index(app: &App) -> Option<usize> {
    app.windows.iter().position(|w| matches!(&w.content, WindowContent::Chat(_)))
}

fn top_is(app: &App, id: &str) -> bool {
    matches!(app.windows.last().map(|w| &w.content), Some(WindowContent::Doc(d)) if d.doc_id == id)
}

/// The window stack, bottom to top, as (its kind, the document it shows).
fn stack(app: &App) -> Vec<String> {
    app.windows.iter().map(|w| format!("{:?}", (std::mem::discriminant(&w.content.kind()), shown_by(app, &w.content)))).collect()
}

fn shown_by(app: &App, c: &WindowContent) -> String {
    match c {
        WindowContent::Doc(d) => app.cards.iter().find(|k| k.id == d.doc_id).map(|k| k.title.clone()).unwrap_or(d.doc_id.clone()),
        _ => String::new(),
    }
}

fn bounds(app: &App) -> Vec<Rect> {
    app.windows.iter().map(|w| w.bounds).collect()
}

fn notice(app: &App) -> Option<(String, String)> {
    app.notice.as_ref().map(|n| (n.said.0.to_string(), n.said.1.to_string()))
}

/// Every line of the chat's own text.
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

/// The reply (AT14, spec v2.0.235): « Opening '…' », never « Opened ».
fn assert_reply_opening(app: &App, title: &str, what: &str) {
    let lines = chat_lines(app);
    let want = format!("Opening '{title}'");
    assert!(lines.iter().any(|l| l.contains(&want)), "{what}: the reply says « {want} »: {lines:#?}");
    assert!(!lines.iter().any(|l| l.contains("Opened")), "{what}: the reply never says « Opened »: {lines:#?}");
}

/// Window on top, the Chat under it, one window for the document.
fn assert_opened_on_top(app: &App, id: &str, what: &str) {
    assert_eq!(doc_windows(app, id), 1, "{what}: one window shows the document: {:?}", stack(app));
    assert!(top_is(app, id), "{what}: its window is on top: {:?}", stack(app));
    let chat = chat_index(app).unwrap_or_else(|| panic!("{what}: the Chat stays open: {:?}", stack(app)));
    assert!(chat < doc_index(app, id).unwrap(), "{what}: the Chat is under it: {:?}", stack(app));
    assert!(app.unsaved_prompt.is_none(), "{what}: no unsaved-edits prompt");
}

// ======================================================================= the tests

/// 1. `open` for a live document: its window opens on top; the Chat stays open under it. The reply
/// says « Opening '…' ».
#[test]
fn open_by_the_assistant_opens_the_document_on_top_with_the_chat_under_it() {
    let mut w = world("at14-open");
    let id = w.add_doc("Harbour plan", "zebra-harbour");
    w.open_chat();
    w.ask("open", "Harbour plan");
    assert_opened_on_top(&w.app, &id, "open");
    assert_reply_opening(&w.app, "Harbour plan", "open");
    done(w);
}

/// 2. `navigate` for a live document: the same.
#[test]
fn navigate_by_the_assistant_opens_the_document_on_top_with_the_chat_under_it() {
    let mut w = world("at14-navigate");
    let id = w.add_doc("Orchard notes", "zebra-orchard");
    w.open_chat();
    w.ask("navigate", "Orchard notes");
    assert_opened_on_top(&w.app, &id, "navigate");
    assert_reply_opening(&w.app, "Orchard notes", "navigate");
    done(w);
}

/// 3. A document whose window is already open behind another comes to the front; no second
/// window, nothing closed.
#[test]
fn open_of_a_document_already_open_brings_its_window_to_the_front() {
    let mut w = world("at14-front");
    let a = w.add_doc("Alpha brief", "zebra-alpha");
    let b = w.add_doc("Beta brief", "zebra-beta");
    w.open_chat();
    w.open_from_card(&a);
    w.open_from_card(&b);
    assert!(top_is(&w.app, &b), "setup: Beta is on top, Alpha behind it: {:?}", stack(&w.app));
    let before = w.app.windows.len();
    w.ask("open", "Alpha brief");
    assert_opened_on_top(&w.app, &a, "already open");
    assert_eq!(w.app.windows.len(), before, "no second window, nothing closed: {:?}", stack(&w.app));
    assert_eq!(doc_windows(&w.app, &b), 1, "Beta's window stays open: {:?}", stack(&w.app));
    done(w);
}

/// 4. A document put in the trash between the naming and the event: no window, and the click's
/// notice « Not on the canvas ».
#[test]
fn a_document_put_in_the_trash_since_it_was_named_opens_no_window_and_says_so() {
    let mut w = world("at14-trash");
    let id = w.add_doc("Gone memo", "zebra-gone");
    w.open_chat();
    let held = w.assistant_events("open", "Gone memo");
    // Between the naming and the shell's handling: the document goes to the trash, and the canvas
    // reloads without it.
    let docs = w.app.docs.clone().unwrap();
    w.app.rt.block_on(docs.trash(&id)).unwrap();
    w.reload();
    assert!(!w.app.cards.iter().any(|c| c.id == id), "setup: the document is no longer on the canvas");
    w.app.notice = None;
    w.deliver(held);
    assert!(!any_doc_window(&w.app), "no window opens: {:?}", stack(&w.app));
    let said = notice(&w.app).expect("a notice says the document is not on the canvas");
    assert_eq!(said.0, "Not on the canvas", "the click's notice: {said:?}");
    assert!(chat_index(&w.app).is_some(), "the Chat stays open");
    done(w);
}

/// 5. A document the editor cannot open: no window, and E3's notice, the one a click on its card
/// gives.
#[test]
fn a_document_the_editor_cannot_open_opens_no_window_with_the_notice_of_e3() {
    let mut w = world("at14-e3");
    let id = w.add_raw("Refused form", r#"{"format":"sovereign.doc","v":2,"blocks":"zebra-json-marker"}"#);
    w.open_chat();
    w.app.notice = None;
    w.ask("open", "Refused form");
    assert!(doc_windows(&w.app, &id) == 0 && !any_doc_window(&w.app), "no window opens: {:?}", stack(&w.app));
    let by_event = notice(&w.app).expect("a notice says why it cannot be shown (E3)");
    assert_eq!(by_event.0, "Document", "E3's notice: {by_event:?}");
    assert!(by_event.1.starts_with("This document can't be shown"), "E3's notice: {by_event:?}");
    assert!(!by_event.1.contains("zebra-json-marker") && !by_event.1.contains("{\""), "never the stored JSON: {by_event:?}");
    // The click on its card, for comparison.
    w.app.notice = None;
    w.click_card(&id);
    assert!(!any_doc_window(&w.app), "setup: a click opens no window either");
    let by_click = notice(&w.app).expect("setup: the click's notice");
    assert_eq!(by_event, by_click, "the same notice as a click on its card");
    done(w);
}

/// 6. A document open with unsaved edits, then `open` of another: no unsaved-edits prompt,
/// nothing closed, the edits still there.
#[test]
fn opening_another_document_closes_nothing_and_asks_no_unsaved_edits_prompt() {
    let mut w = world("at14-unsaved");
    let a = w.add_doc("Draft letter", "zebra-draft");
    let b = w.add_doc("Second sheet", "zebra-second");
    w.open_chat();
    w.open_from_card(&a);
    {
        let wi = doc_index(&w.app, &a).unwrap();
        let WindowContent::Doc(d) = &mut w.app.windows[wi].content else { unreachable!() };
        let p = d.editor_pane_mut().expect("setup: the window holds the editor");
        p.set_focus(true);
        let blk = &p.editor.document().blocks()[0];
        let at = Position { block: blk.id(), offset: blk.text().unwrap_or("").len() };
        p.editor.set_selection(Selection::caret(at));
        for c in " zebra-unsaved".chars() {
            let t = c.to_string();
            route_key(&mut p.editor, &WKey::Character(t.as_str().into()), Some(&t), Modifiers::NONE);
        }
        assert!(p.has_unsaved(), "setup: the draft has unsaved edits");
    }
    let before = w.app.windows.len();
    w.ask("open", "Second sheet");
    assert!(w.app.unsaved_prompt.is_none(), "no unsaved-edits prompt is asked");
    assert!(top_is(&w.app, &b), "the second document opens on top: {:?}", stack(&w.app));
    assert_eq!(w.app.windows.len(), before + 1, "nothing closed: {:?}", stack(&w.app));
    let wi = doc_index(&w.app, &a).expect("the draft's window stays open");
    let WindowContent::Doc(d) = &w.app.windows[wi].content else { unreachable!() };
    let text = d.editor_pane().expect("the draft's editor").editor.document().plain_text();
    assert!(text.contains("zebra-unsaved"), "the edits are still there: {text:?}");
    done(w);
}

/// 7. While locked: an `open` that arrives after the lock is dropped; nothing opens, then or after
/// the unlock.
#[test]
fn an_open_that_arrives_while_locked_is_dropped_and_nothing_opens_after_the_unlock() {
    let mut w = world("at14-locked");
    let id = w.add_doc("Locked note", "zebra-locked");
    w.open_chat();
    // The lock, then the assistant's action.
    w.app.locked = true;
    frames(&mut w.app, 2);
    let held = w.assistant_events("open", "Locked note");
    w.deliver(held);
    frames(&mut w.app, 3);
    assert!(!any_doc_window(&w.app), "nothing opens while locked: {:?}", stack(&w.app));
    // The unlock.
    w.app.locked = false;
    w.app.wizard = None;
    frames(&mut w.app, 5);
    assert_eq!(doc_windows(&w.app, &id), 0, "nothing queued for after the unlock: {:?}", stack(&w.app));
    assert!(!any_doc_window(&w.app), "no window opens after the unlock: {:?}", stack(&w.app));
    done(w);
}

/// 8. The same path as a click: the window stack after the event equals the stack after a click on
/// its card, in a twin workspace.
#[test]
fn the_window_after_the_assistants_open_is_the_window_after_a_click_on_its_card() {
    let title = "Twin report";
    let mut by_event = world("at14-same-event");
    let e_id = by_event.add_doc(title, "zebra-twin");
    by_event.open_chat();
    by_event.ask("open", title);

    let mut by_click = world("at14-same-click");
    let c_id = by_click.add_doc(title, "zebra-twin");
    by_click.open_chat();
    by_click.click_card(&c_id);
    assert!(top_is(&by_click.app, &c_id), "setup: the click opened its window on top: {:?}", stack(&by_click.app));

    assert!(doc_index(&by_event.app, &e_id).is_some(), "the assistant's open opened a window: {:?}", stack(&by_event.app));
    assert_eq!(stack(&by_event.app), stack(&by_click.app), "the same windows, in the same order");
    assert_eq!(bounds(&by_event.app), bounds(&by_click.app), "at the same places");
    assert_eq!(notice(&by_event.app), notice(&by_click.app), "the same notice (none)");
    assert!(by_event.app.unsaved_prompt.is_none() && by_click.app.unsaved_prompt.is_none());
    let pane = |a: &App, id: &str| {
        let wi = doc_index(a, id).unwrap();
        matches!(&a.windows[wi].content, WindowContent::Doc(d) if d.editor_pane().is_some())
    };
    assert!(pane(&by_event.app, &e_id) && pane(&by_click.app, &c_id), "both windows hold the editor");
    done(by_event);
    done(by_click);
}

/// 9. Only `open` and `navigate` open a window. A `restore` and a find-and-replace asked by a
/// sentence (each proposed, then approved as the button does) send `DocumentOpened` too: the
/// document is changed, the reply is their own, and the window stack is as it was: no new window,
/// the window of another document on top stays on top, and the document's own window, open
/// behind it, does not come to the front.
#[test]
fn restore_and_find_replace_by_a_sentence_open_no_window_and_bring_none_to_the_front() {
    const TITLE: &str = "Ledger page";
    for (action, own_window_behind) in
        [("restore", false), ("restore", true), ("find_replace", false), ("find_replace", true)]
    {
        let case = format!("{action}, its own window {}", if own_window_behind { "open behind" } else { "closed" });
        let mut w = world(&format!("at14-only-{action}-{own_window_behind}"));
        let id = w.add_two_versions(TITLE, "zebra-first ink", "zebra-second ink");
        let other = w.add_doc("Other paper", "zebra-other");
        w.open_chat();
        if own_window_behind {
            w.open_from_card(&id);
        }
        w.open_from_card(&other);
        assert!(top_is(&w.app, &other), "setup ({case}): the other document's window is on top");
        let (before, before_bounds) = (stack(&w.app), bounds(&w.app));

        let (sentence, reply) = match action {
            "restore" => (format!("restore {TITLE}"), "Restored"),
            _ => (format!("replace \"zebra-second\" with \"zebra-third\" in {TITLE}"), "Find & Replace skill: replaced"),
        };
        let held = w.approved_events(action, TITLE, &sentence);
        w.deliver(held);
        frames(&mut w.app, 3);

        let text = w.stored_text(&id);
        match action {
            "restore" => assert!(
                text.contains("zebra-first") && !text.contains("zebra-second"),
                "{case}: the document is restored to its previous version: {text:?}"
            ),
            _ => assert!(
                text.contains("zebra-third") && !text.contains("zebra-second"),
                "{case}: the text is replaced: {text:?}"
            ),
        }
        let lines = chat_lines(&w.app);
        assert!(lines.iter().any(|l| l.contains(reply)), "{case}: the reply is its own (« {reply} … »): {lines:#?}");
        assert_eq!(stack(&w.app), before, "{case}: the window stack is as it was");
        assert_eq!(bounds(&w.app), before_bounds, "{case}: the windows are where they were");
        assert!(top_is(&w.app, &other), "{case}: the other document's window stays on top: {:?}", stack(&w.app));
        assert_eq!(
            doc_windows(&w.app, &id),
            usize::from(own_window_behind),
            "{case}: no window of the document opens: {:?}",
            stack(&w.app)
        );
        assert!(w.app.unsaved_prompt.is_none(), "{case}: no unsaved-edits prompt");
        done(w);
    }
}
