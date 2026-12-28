//! **CM8b — A server cannot exhaust the device either** (spec ch. 13, C-COMMS, first read at
//! v2.0.269, `596f5afc`; brought to v2.0.270, `15280243`, and v2.0.271, `5476107b`), the engine's part, through what exists: the fetch
//! (`CommunicationChannel::sync`), the survey (`survey::run`), the store read back (`MailStore::
//! {messages, original, cursor, too_large, all_too_large}`) and the recording server's own record.
//! No new seam: this binary builds against the code as it is, so that it runs, and fails, before the
//! code is written. What needs the engine's report (more mail waiting, folders left out, more than
//! 100 lines too large) is in `../mail_sync_bound_reports/`, apart, so that a seam not yet given does
//! not keep these from building. What the inbox and the form say is in the shell
//! (`crates/sovereign-shell/src/c_comms_cm8b_tests.rs`).
//!
//! Run: `cargo test -p sovereign-comms --features email --test mail_sync_bound`.
//!
//! The contract, at v2.0.269 (v2.0.270 made it precise: the failed fetch's words, CM26's « This
//! account could not be fetched. »; the nesting counted from the answer's outermost list, past one no
//! command but the session's end; a first sync stopped at its 1,000th goes on with the same month;
//! messages too large count among the 1,000; spam and trash outside the 200; a listing read no
//! further than its 10,000th name; the cost held by reading at the second run, not by a timed test):
//!
//! « The server is trusted to hold the mail, not with the device's memory, its disk or its
//! stability: what it sends is read within bounds, as a sender's message is (CM8), whoever answers at
//! the account's address. Decided for v0.0.15 by the project owner (2026-12-03).
//! - A bound reached ends the fetch, said as a fetch that fails (CM8), on the account's line and once
//!   in the inbox, never as a crash or a hang. What earlier fetches kept stays, the folders already
//!   done this fetch keep what they brought, and nothing is deleted for it.
//! - Every answer is read within bounds before any library reads it: a line, outside a message's
//!   bytes, of at most 4 MiB; a message's bytes of at most the size bound (CM8); lists nested at most
//!   100 deep. Past one, the connection is closed and the fetch said as failed. The same holds for
//!   every reader of a server's answers: the fetch, and the structure survey that measures her
//!   mailboxes.
//! - One fetch holds a bounded share of a folder at once: the messages' bytes are asked and kept in
//!   groups of at most 64 MiB, each group kept before the next is asked, so what is held in memory
//!   does not follow the folder's size. Nothing is lost between two groups: a fetch that ends after a
//!   group has kept it, and the folder's cursor (CM6) stands after the last message kept.
//! - One fetch brings at most 1,000 new messages per folder, the oldest first by their UIDs; the
//!   cursor stands after the last one, and the next fetch goes on from there, so none is skipped and
//!   none is fetched twice. While a folder has more waiting, the inbox says it once, after the fetch:
//!   « More mail is waiting on the server. It comes with the next fetch. »
//! - The folders: at most 200 per account are fetched: the inbox always, wherever the server lists
//!   it, then the others in the order the server lists them; a folder whose name is longer than
//!   1,024 bytes is not fetched. When either leaves a folder out, the account's line in the form says
//!   it: « Some folders were not fetched: too many, or a name too long. » A bound never takes away
//!   the one folder every account has.
//! - Messages too large (CM8, CM27): at most 100 lines are kept per account, the first met; each
//!   folder's name is kept once, not once per line. Past 100, the entry says « Messages too large,
//!   more than 100 », and the lines shown are the 100 kept.
//! - What a fetch costs grows with what it brings, never with its square: telling which known
//!   messages a folder still holds, and which lines too large are still there, takes time in
//!   proportion to their number, and the store is never held for longer than one group's keeping.
//! - Its tests, against a scripted server: [...] »
//!
//! The files, each with its readings in its header:
//! - `cm8b_answers`: a line past 4 MiB, an answer nested 101 deep (its outermost list the first) and
//!   one 200,000 deep, and a message's bytes past the size bound, each ending the fetch as failed, no
//!   command after but the session's end, nothing aborted (each in a child process), what earlier
//!   fetches kept still there and the folders done keeping what they brought; one nested exactly 100
//!   deep read as before; the same nestings, and the line, given to the survey.
//! - `cm8b_new_messages`: 1,500 new in a folder, 1,000 then 500, none twice, none skipped, the
//!   cursor after the 1,000th; at a later fetch and at a folder's first; a first sync stopped at its
//!   1,000th going on with the same month and no older message; messages too large counted among
//!   the 1,000.
//! - `cm8b_groups`: three messages of 30 MiB asked in groups of at most 64 MiB, each kept before the
//!   next is asked; a fetch that fails after its first group keeps it, its cursor after it; five
//!   messages announced at 1 KiB and sent at 30 MiB, kept by the bytes that arrive (v2.0.271).
//! - `cm8b_folders`: 300 folders, the inbox listed last, spam and trash among them uncounted: the
//!   inbox and the first 199 others fetched; a name of 1,025 bytes not fetched, one of 1,024 fetched;
//!   a listing of 10,001 names read to its 10,000th; the inbox fetched when listed 10,001st or not
//!   listed at all (v2.0.271).
//! - `cm8b_too_large`: 150 messages too large, 100 lines; the first met; 100 per account across its
//!   folders; a folder's name kept once.
//!
//! « What a fetch costs grows with what it brings, never with its square » and the store's lock are
//! « held by reading, at the second run » (v2.0.270): no test here.
//!
//! **The recording server** (`../mail_engine/imap_server.rs`) gained, for these tests, a size it can
//! lie about, a mailbox listed last or removed, many messages delivered at once, and interference
//! with its answers (bytes before an answer, or the connection closed instead of it), recorded with
//! the end of each connection. Its sets are now read once per command and its messages found by UID
//! range: the same answers, in time proportional to what is asked.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! these files. A test that looks wrong is reported, not worked around.

#![cfg(feature = "email")]

#[path = "../mail_gate/support.rs"]
mod gate_support;

#[path = "../mail_engine/imap_server.rs"]
mod imap_server;
#[path = "../mail_engine/support.rs"]
mod support;

mod bound_support;

mod cm8b_answers;
mod cm8b_folders;
mod cm8b_groups;
mod cm8b_new_messages;
mod cm8b_too_large;
// An answer the fetch decides on counts only when its tagged OK was read (v0.0.15, 2026-12-11).
mod cm8b_tagged_ok;
// A size in braces at the end of a status answer's text announces no bytes (v0.0.15, 2026-12-18).
mod cm8b_size_in_text;
// The folder listing and the known messages' flags count only with their tagged OK (v0.0.15, 2026-12-19).
mod cm8b_tagged_ok_listing_flags;
