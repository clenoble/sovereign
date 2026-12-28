//! Phone numbers as they are written (spec ch. 09, C-PHONE): the forms the regex stage's own pattern
//! misses, recognised by `phonenumber`, a library that knows each country's numbering.
//!
//! Only a candidate of our own pattern reaches the library (PH2): a run of ASCII digits with the
//! separators of a written number, 7 to 15 digits, at most 30 characters, not inside a longer word
//! or number. A candidate that starts with « + » is read with no default country; any other with
//! Switzerland (PH3). Each reading is held so that a failure inside the library reads as « not a
//! number » (PH4). The library's tables are built once, on a thread of their own, never on the
//! caller's (PH5).
//!
//! It lives beside the patterns, so that one detection serves every caller: the regex stage of
//! `sovereign-ai` and the redactor skill alike (decision made by Claude Fable 5.2 (2026-12-10), based
//! on principles set by the project owner (2026-11-14)).

use std::sync::{Condvar, Mutex, OnceLock};
use std::thread::ThreadId;

/// The most digits a candidate holds: the international maximum (PH2).
const MAX_DIGITS: usize = 15;
/// The fewest digits a candidate holds (PH2).
const MIN_DIGITS: usize = 7;
/// The longest a candidate is, in characters (PH2).
const MAX_LEN: usize = 30;

/// A character a candidate may hold besides its digits.
fn separator(c: char) -> bool {
    matches!(c, ' ' | '.' | '/' | '-' | '(' | ')')
}

/// The candidates of `text` given to the library (PH2), as byte spans: each maximal run of ASCII
/// digits and a written number's separators, a « + » only as its first character, trimmed of the
/// separators at its edges (a bracket that opens it, or closes it, stays), kept only when it holds
/// 7 to 15 digits, is at most 30 characters long, and touches no letter or digit of any script on
/// either side. A run is never cut to fit: past the bounds it gives nothing.
pub fn phone_candidates(text: &str) -> Vec<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if !(c.is_ascii_digit() || c == '+' || c == '(') {
            i += 1;
            continue;
        }
        // The run: from here, a « + » only at its start.
        let start = i;
        let mut j = i + 1;
        while j < bytes.len() {
            let d = bytes[j] as char;
            if bytes[j] < 0x80 && (d.is_ascii_digit() || separator(d)) {
                j += 1;
            } else {
                break;
            }
        }
        i = j.max(start + 1);
        // Trim the separators at its end; a closing bracket stays when an opening one is before it.
        // The first opening bracket is found once, so the trim stays linear in the run's length.
        let first_open = bytes[start..j].iter().position(|&b| b == b'(').map(|p| start + p);
        let mut end = j;
        while end > start {
            let d = bytes[end - 1] as char;
            if d.is_ascii_digit() || (d == ')' && first_open.is_some_and(|o| o < end - 1)) {
                break;
            }
            end -= 1;
        }
        let run = &text[start..end];
        let digits = run.chars().filter(|d| d.is_ascii_digit()).count();
        if !(MIN_DIGITS..=MAX_DIGITS).contains(&digits) || run.len() > MAX_LEN {
            continue;
        }
        let before = text[..start].chars().next_back();
        let after = text[j..].chars().next();
        // Glued after: nothing trimmed at its end, and a letter or digit right behind it.
        let glued_after = text[end..j].is_empty() && after.is_some_and(char::is_alphanumeric);
        if before.is_some_and(|b| b.is_alphanumeric()) || glued_after {
            continue;
        }
        out.push((start, end));
    }
    out
}

/// The thread the library's tables were built on, once they are (PH5).
static BUILT_ON: OnceLock<ThreadId> = OnceLock::new();
/// The tables built (or their building failed), for the callers that wait.
static READY: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());
/// The building started.
static STARTED: OnceLock<()> = OnceLock::new();

/// Starts building the library's tables on a thread of their own, once a process; returns at once.
/// The shell calls it at the unlock, so that the first detection finds them built (PH5).
pub fn warm_phone_tables() {
    STARTED.get_or_init(|| {
        let spawned = std::thread::Builder::new().name("phone number tables".into()).spawn(|| {
            let _ = BUILT_ON.set(std::thread::current().id());
            // The first use builds every table; a failure there is a failure of every reading.
            let _ = std::panic::catch_unwind(|| phonenumber::parse(Some(phonenumber::country::Id::CH), "044 668 18 00"));
            let (lock, cv) = &READY;
            *lock.lock().unwrap_or_else(|e| e.into_inner()) = true;
            cv.notify_all();
        });
        if spawned.is_err() {
            // No thread could be made: the readings stay off, the patterns still run (PH1).
            let (lock, cv) = &READY;
            *lock.lock().unwrap_or_else(|e| e.into_inner()) = true;
            cv.notify_all();
        }
    });
}

/// The thread on which this process built the library's tables, once it has (PH5).
pub fn phone_tables_built_on() -> Option<ThreadId> {
    BUILT_ON.get().copied()
}

/// Waits until the tables are built, starting their building if needed: never on the caller's thread.
fn tables_ready() -> bool {
    warm_phone_tables();
    let (lock, cv) = &READY;
    let mut ready = lock.lock().unwrap_or_else(|e| e.into_inner());
    while !*ready {
        ready = cv.wait(ready).unwrap_or_else(|e| e.into_inner());
    }
    BUILT_ON.get().is_some()
}

/// Whether the library says `candidate` is a valid phone number: « + » read with no default country,
/// any other with Switzerland (PH3); a failure inside it reads as « not a number » (PH4).
fn valid(candidate: &str) -> bool {
    let country = if candidate.starts_with('+') { None } else { Some(phonenumber::country::Id::CH) };
    std::panic::catch_unwind(|| phonenumber::parse(country, candidate).map(|n| phonenumber::is_valid(&n)).unwrap_or(false)).unwrap_or(false)
}

/// The spans of `text` that are phone numbers by the library, among its candidates that `taken`
/// (the spans other patterns already found) does not overlap (PH1).
pub fn written_phone_numbers(text: &str, taken: &[(usize, usize)]) -> Vec<(usize, usize)> {
    // The spans taken, by their start, each with the furthest end among it and those before it: a
    // candidate overlaps one when, among the spans that start before its end, one ends after its
    // start. Found by a binary search, so the filter grows with the candidates and the spans, not
    // with their product.
    let mut by_start: Vec<(usize, usize)> = taken.to_vec();
    by_start.sort_unstable();
    let mut furthest = Vec::with_capacity(by_start.len());
    let mut end_so_far = 0;
    for &(_, te) in &by_start {
        end_so_far = end_so_far.max(te);
        furthest.push(end_so_far);
    }
    let overlaps = |s: usize, e: usize| {
        let before_end = by_start.partition_point(|&(ts, _)| ts < e);
        before_end > 0 && furthest[before_end - 1] > s
    };
    let candidates: Vec<(usize, usize)> = phone_candidates(text).into_iter().filter(|&(s, e)| !overlaps(s, e)).collect();
    if candidates.is_empty() || !tables_ready() {
        return Vec::new();
    }
    candidates.into_iter().filter(|(s, e)| valid(&text[*s..*e])).collect()
}
