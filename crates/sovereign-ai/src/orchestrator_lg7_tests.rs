//! v0.0.14 lot F — **LG7, what the session does when its log no longer matches it** (spec ch. 08, C-LOG):
//! « The session then stops logging, and says so. No history is read from that log and no line is written
//! to it until the next login; the assistant stays usable; the next login quarantines the log, as today. »
//! « It says, once, by the event the login's notice travels as » the sentence below.
//!
//! The contract's tests: « during a session, the log and its anchor are replaced by an earlier copy of both:
//! the next turn's history holds nothing from the log, the sentence is said once, no line is written to the
//! log after it, and the login after it quarantines, as today. »
//!
//! Driven through the orchestrator as the hosts drive it: a login is `set_session_log_key` on an
//! orchestrator over the persona's real layout (the log in `<base>/orchestrator`, the beacon in
//! `<base>/crypto`); a turn's read is `load_session_entries`, which the chat loop calls; an entry is written
//! through the slot the orchestrator holds. The event is `ActionRejected` with the action « session log »,
//! the one the login's notice travels as. The slot-level reads (no history, the session's own log read
//! whole) are in `lg7_history_read_tests.rs`.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this
//! file. A test that looks wrong is reported, not worked around.

use super::*;
use sovereign_core::auth::PersonaKind;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;

const KEY: [u8; 32] = [0x47; 32];

/// The sentence, whole (spec ch. 08, LG7, decided 2026-11-24).
const SENTENCE: &str = "Your assistant's conversation log could not be verified: it may have been changed while \
                        Sovereign was open, or a write was cut short (a full disk). The assistant goes on without \
                        its earlier messages and writes nothing more to this log, which is checked at your next \
                        login. Nothing was deleted.";

struct Env {
    base: PathBuf,
    db: Arc<dyn GraphDB>,
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

async fn env(tag: &str) -> Env {
    use sovereign_db::surreal::{StorageMode, SurrealGraphDB};
    let db = SurrealGraphDB::new(StorageMode::Memory).await.unwrap();
    db.connect().await.unwrap();
    db.init_schema().await.unwrap();
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let base = std::env::temp_dir().join(format!("sov-lg7-{tag}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    Env { base, db: Arc::new(db) }
}

impl Env {
    fn paths(&self) -> OrchestratorStatePaths {
        OrchestratorStatePaths::for_persona(&self.base, PersonaKind::Primary)
    }
    fn dir(&self) -> PathBuf {
        self.paths().dir
    }
    fn log(&self) -> PathBuf {
        self.dir().join("session_log.jsonl")
    }
    fn anchor(&self) -> PathBuf {
        self.dir().join("session_log.anchor")
    }
    fn copy(&self) -> (Vec<u8>, Vec<u8>) {
        (fs::read(self.log()).expect("the log"), fs::read(self.anchor()).expect("its anchor"))
    }
    fn put_back(&self, (log, anchor): &(Vec<u8>, Vec<u8>)) {
        fs::write(self.log(), log).expect("the log put back");
        fs::write(self.anchor(), anchor).expect("its anchor put back");
    }
    /// A login: the orchestrator the host builds, then the log key installed. The receiver of its events.
    fn login(&self) -> (Orchestrator, Receiver<OrchestratorEvent>) {
        let paths = self.paths();
        let (tx, rx) = std::sync::mpsc::channel();
        let mut orch = Orchestrator::for_test(self.db.clone(), tx, paths.dir.clone());
        orch.session_log_beacon = paths.beacon.clone();
        orch.set_session_log_key(KEY);
        (orch, rx)
    }
    fn quarantines(&self) -> usize {
        fs::read_dir(self.dir())
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .filter(|e| e.file_name().to_string_lossy().starts_with("quarantine-"))
                    .count()
            })
            .unwrap_or(0)
    }
}

fn say(orch: &Orchestrator, text: &str) {
    orch.session_log.with_log(|log| log.log_user_input("chat", text, "chat"));
}

fn history(orch: &Orchestrator) -> Vec<String> {
    orch.load_session_entries(1000).into_iter().filter_map(|e| e.content).collect()
}

/// The reasons of the session log's notices sent since the last call.
fn notices(rx: &Receiver<OrchestratorEvent>) -> Vec<String> {
    rx.try_iter()
        .filter_map(|e| match e {
            OrchestratorEvent::ActionRejected { action, reason } if action == "session log" => Some(reason),
            _ => None,
        })
        .collect()
}

/// A session of four entries whose log and anchor are then put back to the copy taken after two.
async fn rolled_back(tag: &str) -> (Env, Orchestrator, Receiver<OrchestratorEvent>, (Vec<u8>, Vec<u8>)) {
    let e = env(tag).await;
    let (orch, rx) = e.login();
    let at_login = notices(&rx);
    assert!(at_login.is_empty(), "precondition: a fresh log opens with no notice; got {at_login:?}");
    say(&orch, "one");
    say(&orch, "two");
    let earlier = e.copy();
    say(&orch, "three");
    say(&orch, "four");
    assert_eq!(history(&orch), ["one", "two", "three", "four"], "precondition: the session reads its own four entries");
    assert!(notices(&rx).is_empty(), "precondition: no notice while the log is the session's own");
    e.put_back(&earlier);
    (e, orch, rx, earlier)
}

/// LG7: the next turn's history holds nothing from the log, and the sentence is said once, however many
/// turns read after it.
///
/// Red today: the read gives « one » and « two », and nothing is said.
#[tokio::test]
async fn lg7_a_log_put_back_during_the_session_is_said_once_and_gives_no_history() {
    let (_e, orch, rx, _) = rolled_back("said-once").await;

    let first = history(&orch);
    assert!(first.is_empty(), "LG7: no history from a log that is no longer the session's; the turn read {first:?}");
    let second = history(&orch);
    assert!(second.is_empty(), "LG7: nor at the turn after; it read {second:?}");

    let said = notices(&rx);
    assert_eq!(
        said.iter().filter(|n| n.contains(SENTENCE)).count(),
        1,
        "LG7: the sentence, whole, said once by the session log's event; the notices were {said:?}"
    );
}

/// LG7: « no line is written to it until the next login »: once the read found the log altered, an entry
/// the session would log leaves the file as it was put back.
///
/// Red today: the session goes on appending to the put-back log.
#[tokio::test]
async fn lg7_no_line_is_written_to_the_log_after_it_is_found_altered() {
    let (e, orch, _rx, earlier) = rolled_back("nothing-written").await;

    let read = history(&orch);
    assert!(read.is_empty(), "precondition of this test (LG7's read): the turn read {read:?}");
    say(&orch, "five");
    orch.log_action("search", "found 1 document");

    assert_eq!(e.copy(), earlier, "LG7: nothing is written to the log, nor to its anchor, after it is found altered");
}

/// LG7: « the next login quarantines the log, as today »: after a turn has read the put-back log, a new
/// login on the same directory sets the log aside and says so with the login's notice. (What that turn read
/// is held by the tests above.)
///
/// Green today, and must stay so.
#[tokio::test]
async fn lg7_the_login_after_it_quarantines_as_today() {
    let (e, orch, _rx, _) = rolled_back("next-login").await;

    let _ = history(&orch);
    drop(orch);

    assert_eq!(e.quarantines(), 0, "precondition: nothing quarantined during the session");
    let (_next, rx) = e.login();
    assert_eq!(e.quarantines(), 1, "the login after it quarantines the put-back log, as today (LG2)");
    let said = notices(&rx);
    assert!(
        said.iter().any(|n| n.contains("could not be verified")),
        "and says so with the login's notice, as today; the notices were {said:?}"
    );
}

/// LG7, the other side: a session whose log only grew reads it whole after each turn, says nothing, and
/// keeps writing.
///
/// Green today, and must stay so.
#[tokio::test]
async fn lg7_a_session_whose_log_only_grew_reads_it_says_nothing_and_writes() {
    let e = env("grown").await;
    let (orch, rx) = e.login();
    let words = ["one", "two", "three"];
    for (i, w) in words.iter().enumerate() {
        say(&orch, w);
        assert_eq!(history(&orch), words[..=i], "after entry {}, the turn reads all the session's entries", i + 1);
    }
    let said = notices(&rx);
    assert!(said.is_empty(), "nothing is said of a log that is the session's own; the notices were {said:?}");
    let before = fs::read(e.log()).unwrap().len();
    say(&orch, "four");
    assert!(fs::read(e.log()).unwrap().len() > before, "the session still writes to its own log");
}
