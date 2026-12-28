//! **CM8b — what the engine reports after a fetch, for the inbox and the form to say it** (spec
//! ch. 13, C-COMMS, read at v2.0.269, brought to v2.0.270). The bounds themselves are held in `../mail_sync_bound/`, which
//! builds against the code as it is; this binary needs the seams below, and does not build until
//! they exist. That is the only reason it is red.
//!
//! « While a folder has more waiting, the inbox says it once, after the fetch: « More mail is waiting
//! on the server. It comes with the next fetch. » »; « When either leaves a folder out, the account's
//! line in the form says it: « Some folders were not fetched: too many, or a name too long. » »;
//! « Past 100, the entry says « Messages too large, more than 100 », and the lines shown are the 100
//! kept. » The words are the shell's (`crates/sovereign-shell/src/c_comms_cm8b_tests.rs`); here, that
//! the engine knows each, after the fetch that found it.
//!
//! Run: `cargo test -p sovereign-comms --features email --test mail_sync_bound_reports`.
//!
//! # The seams (module `sovereign_comms::mail`, mail feature)
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `FetchReport` | `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct FetchReport { pub more_waiting: bool, pub folders_left_out: bool }` (more `pub` fields allowed) | what the account's last fetch found that she is told after it |
//! | `MailStore::last_fetch` | `pub fn last_fetch(&self, account: &AccountId) -> Option<FetchReport>` | after a fetch of the account that ended without failing: `more_waiting` when a folder it fetched still holds new messages it did not bring (past the 1,000 one fetch brings); `folders_left_out` when it left a folder out (past the 200, spam and trash not counted; a name longer than 1,024 bytes; or a name past the listing's 10,000th, v2.0.270); spam and trash themselves are no folder left out. `None` before any such fetch on this store's handle. Whether it survives the store opened again, and what a fetch that fails leaves in it, are the coder's |
//! | `MailStore::too_large_past_kept` | `pub fn too_large_past_kept(&self, account: &AccountId) -> bool` | the account met more messages too large than the 100 lines it keeps (« past 100 »); false while it met 100 or fewer |
//!
//! **Readings:** the report is read after the fetch, as the inbox reads it; « past 100 » is 101 and
//! more, 100 is not past it.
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

#[path = "../mail_sync_bound/bound_support.rs"]
mod bound_support;

mod reports;
