//! What CM8b's tests stand on, beside the mail engine's own support (`../mail_engine/support.rs`):
//! the contract's numbers, answers built to pass a bound, the reading of the server's record, and a
//! child process for what could abort.

#![allow(dead_code)]

use std::collections::BTreeSet;
use std::process::Command as Process;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use sovereign_comms::mail::{MailStore, MAX_MESSAGE_SIZE};

use crate::imap_server::{fetch_items, Command, ImapServer, Interfere, Served};
use crate::support::*;

pub const MIB: u64 = 1024 * 1024;

// ---------------------------------------------------------------------------------------------
// The contract's numbers (CM8b, spec v2.0.269), as it writes them
// ---------------------------------------------------------------------------------------------

/// « a line, outside a message's bytes, of at most 4 MiB ».
pub const LINE_BOUND: u64 = 4 * MIB;
/// « lists nested at most 100 deep ».
pub const DEPTH_BOUND: usize = 100;
/// « groups of at most 64 MiB ».
pub const GROUP_BOUND: u64 = 64 * MIB;
/// « at most 1,000 new messages per folder ».
pub const NEW_PER_FETCH: usize = 1_000;
/// « at most 200 per account are fetched ».
pub const FOLDERS_PER_ACCOUNT: usize = 200;
/// « a folder whose name is longer than 1,024 bytes is not fetched ».
pub const NAME_BOUND: usize = 1_024;
/// « at most 100 lines are kept per account ».
pub const TOO_LARGE_LINES: usize = 100;

// ---------------------------------------------------------------------------------------------
// Mails
// ---------------------------------------------------------------------------------------------

/// A plain mail of exactly `size` bytes (its body lines of `x`), `marker` in its subject and its
/// first body line.
pub fn mail_of_size(marker: &str, size: u64, date: DateTime<Utc>) -> Vec<u8> {
    let mut raw = format!(
        "From: A Sender <sender@example.test>\r\n\
         To: person@one.test\r\n\
         Subject: {marker}\r\n\
         Date: {}\r\n\
         Message-ID: <{}@example.test>\r\n\
         MIME-Version: 1.0\r\n\
         Content-Type: text/plain; charset=UTF-8\r\n\
         \r\n\
         {marker}\r\n",
        date.to_rfc2822(),
        marker.replace(' ', "-")
    )
    .into_bytes();
    assert!((raw.len() as u64) < size, "setup: {size} bytes cannot hold the mail's header");
    let mut line = 0;
    while (raw.len() as u64) < size {
        if line == 76 && (raw.len() as u64) + 2 <= size {
            raw.extend_from_slice(b"\r\n");
            line = 0;
        } else {
            raw.push(b'x');
            line += 1;
        }
    }
    raw
}

/// A small mail whose `marker` is unique: distinct bytes, so that each is a message of its own (CM7).
pub fn small(marker: &str, date: DateTime<Utc>) -> Vec<u8> {
    mail(marker, &format!("{}@example.test", marker.replace(' ', "-")), date)
}

/// A size past the size bound, distinct for each `i`: what the server announces for a message too
/// large, without the test holding its megabytes (`deliver_announcing_size`).
pub fn too_large_size(i: usize) -> u64 {
    MAX_MESSAGE_SIZE + 1 + 1_000 * i as u64
}

/// The listing's names: her inbox first, 9,998 folders marked as trash, then « Within » 10,000th
/// and « Beyond » 10,001st, each holding a message.
pub fn ten_thousand_and_one(server: &crate::imap_server::ImapServer, user: &str) {
    for f in ["Sent", "Archive", "Junk", "Trash"] {
        server.remove_mailbox(user, f);
    }
    for i in 0..9_998 {
        server.add_mailbox(user, &format!("Bin {i:05}"), Some("\\Trash"), 6_000 + i as u32);
    }
    server.add_mailbox(user, "Within", None, 20_000);
    server.add_mailbox(user, "Beyond", None, 20_001);
    let names = server.mailbox_names(user);
    assert_eq!(names.len(), 10_001, "setup: a listing of 10,001 names");
    assert_eq!((names[0].as_str(), names[9_999].as_str(), names[10_000].as_str()), ("INBOX", "Within", "Beyond"), "setup: the inbox first, « Within » 10,000th, « Beyond » 10,001st");
    for f in ["INBOX", "Within", "Beyond"] {
        server.deliver(user, f, &small(&format!("cm8b listed in {f}"), ago(1)), ago(1));
    }
}

// ---------------------------------------------------------------------------------------------
// Answers built to pass a bound
// ---------------------------------------------------------------------------------------------

/// An untagged answer whose lists are nested `levels` deep, past any counting of the levels the
/// answer adds around them: a `FETCH` carrying a `BODYSTRUCTURE` of `levels` multiparts, one in the
/// other, each a list. Its line is short: `levels` of 200,000 makes about 2 MB.
pub fn nested_answer(levels: usize) -> Vec<u8> {
    let leaf = "(\"TEXT\" \"PLAIN\" (\"CHARSET\" \"UTF-8\") NIL NIL \"7BIT\" 1 1)";
    let mut s = String::with_capacity(levels * 10 + 128);
    s.push_str("* 1 FETCH (BODYSTRUCTURE ");
    for _ in 0..levels {
        s.push('(');
    }
    s.push_str(leaf);
    for _ in 0..levels {
        s.push_str(" \"MIXED\")");
    }
    s.push_str(")\r\n");
    s.into_bytes()
}

/// An untagged answer whose lists are nested exactly `depth` deep, the answer's own outermost list
/// counting as the first (CM8b, v2.0.270): a `FETCH` (its list: level 1) carrying a `BODYSTRUCTURE`
/// of `depth - 2` multiparts, one in the other, around one text part (the innermost list) whose
/// parameters are `NIL`, so that no list is deeper than it. A valid answer: a reader that keeps the
/// bound reads one of 100 as any other answer.
pub fn nested_exactly(depth: usize) -> Vec<u8> {
    assert!(depth >= 2, "setup: a FETCH with a body structure is two lists deep at least");
    let wraps = depth - 2;
    let leaf = "(\"TEXT\" \"PLAIN\" NIL NIL NIL \"7BIT\" 1 1)";
    let mut s = String::with_capacity(wraps * 10 + 128);
    s.push_str("* 1 FETCH (BODYSTRUCTURE ");
    for _ in 0..wraps {
        s.push('(');
    }
    s.push_str(leaf);
    for _ in 0..wraps {
        s.push_str(" \"MIXED\")");
    }
    s.push_str(")\r\n");
    let bytes = s.into_bytes();
    assert_eq!(depth_of(&bytes), depth, "setup: the answer is nested exactly {depth} deep");
    bytes
}

/// The deepest nesting of parentheses in `bytes`, outside quoted strings.
pub fn depth_of(bytes: &[u8]) -> usize {
    let (mut d, mut max, mut quoted) = (0usize, 0usize, false);
    for b in bytes {
        match b {
            b'"' => quoted = !quoted,
            b'(' if !quoted => {
                d += 1;
                max = max.max(d);
            }
            b')' if !quoted => d = d.saturating_sub(1),
            _ => {}
        }
    }
    max
}

/// An untagged answer whose one line, before its line end, is `length` bytes long.
pub fn long_line(length: u64) -> Vec<u8> {
    let mut v = Vec::with_capacity(length as usize + 2);
    v.extend_from_slice(b"* OK ");
    while (v.len() as u64) < length {
        v.push(b'x');
    }
    v.extend_from_slice(b"\r\n");
    v
}

/// Whether a command asks a message's bytes (a body section, whole or in part), not its size,
/// flags or date.
pub fn asks_bodies(c: &Command) -> bool {
    if c.name != "UID FETCH" && c.name != "FETCH" {
        return false;
    }
    fetch_items(&c.args).iter().any(|i| {
        let u = i.to_ascii_uppercase();
        u.starts_with("BODY[") || u.starts_with("BODY.PEEK[") || u == "RFC822" || u == "RFC822.TEXT"
    })
}

/// Whether a command opens a mailbox.
pub fn opens(c: &Command) -> bool {
    c.name == "EXAMINE" || c.name == "SELECT"
}

/// The bytes a body-asking command asks of the messages it names, by UID, given each message's
/// size: a whole section its whole size, a partial `<o.n>` what is left of `n` from `o`.
pub fn bytes_asked(c: &Command, uids_in_folder: &[(u32, u64)]) -> (Vec<u32>, u64) {
    let set = c.args.first().and_then(|t| t.text()).unwrap_or("").to_string();
    let max = uids_in_folder.iter().map(|(u, _)| *u).max().unwrap_or(0);
    let parsed = crate::imap_server::ParsedSet::parse(&set);
    let mut uids = Vec::new();
    let mut total = 0u64;
    let items = fetch_items(&c.args);
    for (uid, size) in uids_in_folder {
        if c.name == "UID FETCH" && !parsed.contains(*uid, max) {
            continue;
        }
        uids.push(*uid);
        for i in &items {
            let u = i.to_ascii_uppercase();
            if !(u.starts_with("BODY[") || u.starts_with("BODY.PEEK[") || u == "RFC822" || u == "RFC822.TEXT") {
                continue;
            }
            let partial = u.rfind(']').map(|p| &u[p + 1..]).filter(|t| t.starts_with('<'));
            match partial.and_then(|t| t.trim_start_matches('<').trim_end_matches('>').split_once('.')) {
                Some((o, n)) => {
                    let (o, n): (u64, u64) = (o.parse().unwrap_or(0), n.parse().unwrap_or(0));
                    total += n.min(size.saturating_sub(o));
                }
                None => total += size,
            }
        }
    }
    (uids, total)
}

// ---------------------------------------------------------------------------------------------
// The poison: an interference armed once, and what it saw
// ---------------------------------------------------------------------------------------------

/// What an interference armed by [`arm_after_bodies`] saw when it fired.
#[derive(Clone, Debug, Default)]
pub struct Fired {
    /// The connection and the command (its place in the server's record) it fired at.
    pub at: Option<(usize, usize)>,
    /// How many body sections the server had served when it fired.
    pub served: usize,
}

/// From now on, the first command opening a mailbox after `bodies` more body sections were served
/// gets `poison` before its answer (or, with `Interfere::Close`, no answer). Once only.
pub fn arm_after_bodies(server: &ImapServer, bodies: usize, poison: Interfere) -> Arc<Mutex<Fired>> {
    let start = server.served_count();
    let fired = Arc::new(Mutex::new(Fired::default()));
    let f = fired.clone();
    let mut poison = Some(poison);
    server.interfere(move |c, served| {
        if poison.is_some() && opens(c) && served >= start + bodies {
            let mut f = f.lock().unwrap();
            f.at = Some((c.conn, 0));
            f.served = served;
            return poison.take();
        }
        None
    });
    fired
}

/// From now on, the first command matching `when` gets `poison`. Once only.
pub fn arm_at(server: &ImapServer, mut when: impl FnMut(&Command) -> bool + Send + 'static, poison: Interfere) -> Arc<Mutex<Fired>> {
    let fired = Arc::new(Mutex::new(Fired::default()));
    let f = fired.clone();
    let mut poison = Some(poison);
    server.interfere(move |c, served| {
        if poison.is_some() && when(c) {
            let mut f = f.lock().unwrap();
            f.at = Some((c.conn, 0));
            f.served = served;
            return poison.take();
        }
        None
    });
    fired
}

/// The connection the server interfered on, waited for (at most `secs`) to have ended, by either
/// side; and every command received on it after the interference. « Past one, no command follows
/// but the session's end » (v2.0.270): no command after the interference but a `LOGOUT`, and the
/// session over, its connection ended, once the fetch has returned.
pub fn connection_after_interference(server: &ImapServer, secs: u64) -> (bool, Vec<Command>) {
    let i = server.interferences();
    assert_eq!(i.len(), 1, "setup: the server interfered once: {i:?}");
    let (conn, at) = (i[0].conn, i[0].at);
    let end = Instant::now() + Duration::from_secs(secs);
    let mut ended = false;
    while Instant::now() < end {
        if server.ended_connections().contains(&conn) {
            ended = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let after: Vec<Command> = server.commands_from(at + 1).into_iter().filter(|c| c.conn == conn).collect();
    (ended, after)
}

/// Asserts nothing was asked on the connection the server interfered on but the session's end, and
/// that the session ended.
pub fn assert_connection_closed(server: &ImapServer, what: &str) {
    let (ended, after) = connection_after_interference(server, 10);
    assert!(ended, "CM8b: {what}: past a bound no command follows but the session's end, yet the session stays open after the fetch");
    let asked: Vec<String> = after.iter().filter(|c| c.name != "LOGOUT").map(|c| c.shown()).collect();
    assert!(asked.is_empty(), "CM8b: {what}: past a bound no command follows but the session's end, yet the engine went on asking:\n{}", asked.join("\n"));
}

// ---------------------------------------------------------------------------------------------
// The store, read back
// ---------------------------------------------------------------------------------------------

/// The markers among `markers` that the store holds a message for (each read from its original).
pub fn stored_markers(store: &MailStore, markers: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for m in store.messages() {
        let raw = original(store, &m);
        for k in markers {
            if contains(&raw, k) {
                out.insert(k.clone());
            }
        }
    }
    out
}

/// The UIDs of `folder` whose whole body (no partial) was served, among `served`.
pub fn served_whole(served: &[Served], folder: &str) -> Vec<u32> {
    served.iter().filter(|s| s.mailbox == folder && s.section.eq_ignore_ascii_case("BODY[]") || s.mailbox == folder && s.section.eq_ignore_ascii_case("RFC822")).map(|s| s.uid).collect()
}

/// A tokio runtime with workers, for the tests that run outside `#[tokio::test]` (a child, a timed
/// fetch on a thread of its own).
pub fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread().worker_threads(4).enable_all().build().expect("a runtime")
}

// ---------------------------------------------------------------------------------------------
// A child process, for what could abort
// ---------------------------------------------------------------------------------------------

/// Runs the test `entry` (an ignored test of this binary, a module path) with `scenario` in a child
/// process on a data directory of its own; fails unless it ran and passed. A child that aborts (a
/// stack overflow, an allocation refused) fails here: « never as a crash or a hang », « nothing
/// aborted ».
pub fn in_a_child(entry: &str, var: &str, scenario: &str) {
    let exe = std::env::current_exe().expect("the test binary");
    let dir = std::env::temp_dir().join(format!(
        "sov-cm8b-{}-{}-{scenario}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("the child's data directory");
    let out = Process::new(exe)
        .args(["--exact", entry, "--ignored", "--nocapture", "--test-threads=1"])
        .env(var, scenario)
        .env("SOVEREIGN_DATA_DIR", &dir)
        .output()
        .expect("the child starts");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let tail = |s: &str| s.chars().rev().take(6000).collect::<Vec<_>>().into_iter().rev().collect::<String>();
    assert!(
        out.status.success() && stdout.contains("1 passed"),
        "`{scenario}` did not end and pass in its own process (status {:?}): a server cannot exhaust the device (CM8b).\n\
         --- stdout (tail)\n{}\n--- stderr (tail)\n{}",
        out.status,
        tail(&stdout),
        tail(&stderr)
    );
    let _ = std::fs::remove_dir_all(&dir);
}
