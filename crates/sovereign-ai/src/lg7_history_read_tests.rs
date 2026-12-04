//! v0.0.14 lot F — **LG7, the history read during a session is the session's own** (spec ch. 08, C-LOG):
//! « The session holds the count and the head of the last entry it wrote or verified, and the read checks
//! the log against them: a log shorter than that count, or whose entry at that count is not that head,
//! gives the model no history from it. »
//!
//! The contract's tests: « during a session, the log and its anchor are replaced by an earlier copy of
//! both: the next turn's history holds nothing from the log, and the login after it quarantines, as today.
//! A log that the session has only grown passes, entry by entry. » A third case follows from the same
//! sentence: a log of the same length that is another history (another log, sealed under the same key)
//! is not the session's own either.
//!
//! Driven through the slot the orchestrator holds (`SessionLogSlot`): `install_key` is the login,
//! `with_log` writes an entry, `load_recent` is the read each turn makes. The next login is a new slot on
//! the same directory: its check failing is what makes the hosts quarantine (LG2, as today).
//!
//! What the session says when the read finds a roll-back, and whether it stops, is decided before the code
//! (the contract) and is not held here yet.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this
//! file. A test that looks wrong is reported, not worked around.

use std::fs;
use std::path::PathBuf;

use super::SessionLogSlot;

const KEY: [u8; 32] = [0x4c; 32];

/// A log directory and, beside it, the persona's area holding the beacon (outside the log's directory,
/// as LG2 places it). Removed when dropped.
struct Place {
    root: PathBuf,
    dir: PathBuf,
    beacon: PathBuf,
}

impl Place {
    fn new(tag: &str) -> Self {
        let root = std::env::temp_dir().join(format!("lg7-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let dir = root.join("orchestrator");
        let crypto = root.join("crypto");
        fs::create_dir_all(&crypto).expect("the persona's area");
        Place { beacon: crypto.join("session_log.beacon"), dir, root }
    }

    fn log(&self) -> PathBuf {
        self.dir.join("session_log.jsonl")
    }

    fn anchor(&self) -> PathBuf {
        self.dir.join("session_log.anchor")
    }

    /// The log and its anchor, as bytes.
    fn copy(&self) -> (Vec<u8>, Vec<u8>) {
        (fs::read(self.log()).expect("the log"), fs::read(self.anchor()).expect("its anchor"))
    }

    /// Puts back a copy of the log and its anchor, both together; the beacon is not touched.
    fn put_back(&self, (log, anchor): &(Vec<u8>, Vec<u8>)) {
        fs::write(self.log(), log).expect("the log put back");
        fs::write(self.anchor(), anchor).expect("its anchor put back");
    }

    /// A login on this place: a slot, and the key installed with the beacon.
    fn login(&self) -> SessionLogSlot {
        let slot = SessionLogSlot::open(&self.dir);
        slot.install_key(KEY, Some(&self.beacon)).expect("the log verifies at login");
        slot
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn say(slot: &SessionLogSlot, text: &str) {
    slot.with_log(|log| log.log_user_input("keyboard", text, "chat"));
}

/// What the next turn's read gives the model: the entries' texts, in order.
fn history(slot: &SessionLogSlot) -> Vec<String> {
    slot.load_recent(100).into_iter().filter_map(|e| e.content).collect()
}

/// LG7: « during a session, the log and its anchor are replaced by an earlier copy of both: the next
/// turn's history holds nothing from the log, and the login after it quarantines, as today. »
///
/// Red today: the read checks the log against its own anchor only, so the earlier copy reads as a log of
/// two entries, « one » and « two ».
#[test]
fn lg7_a_log_put_back_to_an_earlier_copy_during_the_session_gives_no_history() {
    let p = Place::new("rolled-back");
    let slot = p.login();
    say(&slot, "one");
    say(&slot, "two");
    let earlier = p.copy();
    say(&slot, "three");
    say(&slot, "four");
    assert_eq!(history(&slot), ["one", "two", "three", "four"], "precondition: the session reads its own four entries");

    p.put_back(&earlier);
    let read = history(&slot);
    assert!(
        read.is_empty(),
        "LG7: a log shorter than the session's count gives the model no history from it; the read gave {read:?}"
    );

    let next = SessionLogSlot::open(&p.dir);
    assert!(
        next.install_key(KEY, Some(&p.beacon)).is_err(),
        "the login after it finds the roll-back, as today (LG2): its check fails, and the hosts quarantine"
    );
}

/// LG7: « whose entry at that count is not that head »: a log of the session's length that is another
/// history, sealed under the same key, with its own anchor, put in place during the session.
///
/// Red today: that log verifies against its own anchor, so the read gives the other history.
#[test]
fn lg7_another_log_of_the_same_length_gives_no_history() {
    let other = Place::new("other-history");
    {
        let o = other.login();
        say(&o, "elsewhere one");
        say(&o, "elsewhere two");
    }
    let p = Place::new("same-length");
    let slot = p.login();
    say(&slot, "one");
    say(&slot, "two");
    assert_eq!(history(&slot), ["one", "two"], "precondition: the session reads its own two entries");

    p.put_back(&other.copy());
    let read = history(&slot);
    assert!(
        read.is_empty(),
        "LG7: a log whose entry at the session's count is not the session's head gives no history; the read gave {read:?}"
    );
}

/// LG7: « A log that the session has only grown passes, entry by entry. »
///
/// Green today, and must stay so: the check against the session's count and head must not refuse the
/// session's own log, after any entry.
#[test]
fn lg7_a_log_the_session_only_grew_reads_whole_after_each_entry() {
    let p = Place::new("grown");
    let slot = p.login();
    let words = ["one", "two", "three", "four", "five"];
    for (i, w) in words.iter().enumerate() {
        say(&slot, w);
        assert_eq!(history(&slot), words[..=i], "after entry {}, the session reads all its entries", i + 1);
    }
}

/// LG7 across a login: a session that opens an existing log holds the count and head it verified, and
/// reads that log whole, then each entry it adds.
///
/// Green today, and must stay so.
#[test]
fn lg7_a_session_reads_the_log_it_verified_at_login_and_what_it_adds() {
    let p = Place::new("relogin");
    {
        let first = p.login();
        say(&first, "one");
        say(&first, "two");
    }
    let slot = p.login();
    assert_eq!(history(&slot), ["one", "two"], "the log verified at login is read whole");
    say(&slot, "three");
    assert_eq!(history(&slot), ["one", "two", "three"], "and what the session adds to it");
}

/// LG7 across a login, rolled back: the session that verified two entries at login, then wrote a third,
/// reads nothing once the log is put back to the copy taken at login.
///
/// Red today: the copy verifies against its own anchor.
#[test]
fn lg7_a_log_put_back_to_its_login_state_after_an_entry_gives_no_history() {
    let p = Place::new("relogin-rolled-back");
    {
        let first = p.login();
        say(&first, "one");
        say(&first, "two");
    }
    let slot = p.login();
    let at_login = p.copy();
    say(&slot, "three");
    assert_eq!(history(&slot), ["one", "two", "three"], "precondition");

    p.put_back(&at_login);
    let read = history(&slot);
    assert!(read.is_empty(), "LG7: the session wrote a third entry; a log of two is not its own; the read gave {read:?}");
}
