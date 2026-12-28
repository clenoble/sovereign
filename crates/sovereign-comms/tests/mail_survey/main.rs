//! **The mailbox survey's tool** — its rules SV1 to SV5 (`v0.0.13-scope.md`, « The survey tool's
//! contract ») and SV6 to SV11 (`v0.0.14-scope.md`, under the survey's line, 2026-11-27; SV11 and
//! SV8's share after the first second run; SV8b, 2026-11-28). A developer
//! tool, not a product feature: it reads the structure of the person's two mailboxes, so that what
//! C-COMMS needs (the special-use marks, the sizes, her provider's verdict line) is read from her
//! servers before the release candidate, never from memory. Running it on her mailboxes is hers, when
//! she chooses.
//!
//! It runs against the recording IMAP server of the mail engine's tests (`../mail_engine/imap_server.rs`,
//! used as it is), over TLS, behind the mail gate with the loopback allowance for tests. Nothing
//! leaves loopback. Run with the mail feature:
//! `cargo test -p sovereign-comms --features email --test mail_survey`.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! these files. A test that looks wrong is reported, not worked around. As committed this binary does
//! not compile: the seam below does not exist yet. That is the only reason it is red.
//!
//! # The seam (module `sovereign_comms::survey`, mail feature)
//!
//! One function runs the whole survey of one account, as the tool's binary or example runs it after
//! reading her password at a prompt (SV3): it builds its gate from the configuration it is given,
//! opens its own session and consent, surveys, writes the output, and removes what it made.
//!
//! | Seam | Signature | Rules |
//! |---|---|---|
//! | `survey::run` | `pub async fn run(account: &EmailAccountConfig, password: &str, gate: GateConfig, scratch: &Path, output: &Path) -> Result<Survey, E>`, `E: Debug` | all |
//! | its arguments | `gate`: the gate's configuration (the binary gives `GateConfig::builtin()`; the tests give their roots, resolver and the loopback allowance). `scratch`: a directory under which it may make its temporary directory, which it removes on every exit, success or failure (SV10). `output`: the file it writes, the only one (SV4); on a failure it writes none | SV4, SV9, SV10 |
//! | `Survey` | `#[derive(Clone, Debug)] pub struct Survey { pub folders: Vec<FolderReport>, pub unmarked: Unmarked, pub verdict: VerdictReport, pub field_names: FieldNames }` (more `pub` fields allowed): what the output holds, for the tests to read without parsing it | SV2, SV5–SV8, SV11 |
//! | `FieldNames` | `#[derive(Clone, Debug)] pub struct FieldNames { pub standard: std::collections::BTreeMap<String, u64>, pub other: u64, pub x_prefixed: u64 }`: the header field names seen, each standard one (the tool's fixed list) with its count; every other name counted, those starting `X-` apart; how they are counted (by name or by occurrence) is the coder's | SV11 |
//! | `FolderReport` | `#[derive(Clone, Debug)] pub struct FolderReport { pub label: String, pub marks: Vec<String>, pub skipped: bool, pub messages: u64, pub sizes: SizeBands, pub largest_mib: Option<u64>, pub custom_keywords: u64 }`: `label` is the folder's special-use attribute or a number, never its name; `marks` its `LIST` special-use attributes as the server writes them (`\Junk`); `skipped` for spam and trash (SV5), whose `messages` is still counted; `largest_mib` rounded to the MiB, `None` for a skipped or empty folder; `custom_keywords` the keywords in `FLAGS` that are not system flags, counted | SV2, SV5, SV6, SV7 |
//! | `SizeBands` | `#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)] pub struct SizeBands { pub under_1_mib: u64, pub from_1_to_10_mib: u64, pub from_10_to_32_mib: u64, pub over_32_mib: u64 }`: messages by `RFC822.SIZE` | SV7 |
//! | `Unmarked` | `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct Unmarked { pub junk: Option<bool>, pub trash: Option<bool>, pub sent: Option<bool>, pub drafts: Option<bool> }`: for each kind no folder is marked with, whether a folder named so in English exists; `None` where a folder carries the mark | SV6 |
//! | `VerdictReport` | `#[derive(Clone, Debug)] pub struct VerdictReport { pub provider_id: Option<String>, pub provider_on: u64, pub with_another_topmost_id: u64, pub without_line: u64, pub dmarc: DmarcCounts, pub dkim_or_spf_pass_without_dmarc_pass: u64, pub from_with_several_addresses: u64 }`: over the messages of the folders surveyed (not spam or trash), each message's topmost `Authentication-Results` line; `provider_on` how many messages' topmost line carries `provider_id` (its share, « on N of M ») | SV8 |
//! | `VerdictReport`, SV8b | two more fields: `pub provider_parent: Option<String>`, `provider_id` less its first label, `None` when `provider_id` has two labels or fewer (or is `None`); `pub provider_parent_on: u64`, how many messages' topmost line's id is that parent or ends with a dot and that parent, ignoring case (0 when there is no parent) | SV8b |
//! | `DmarcCounts` | `#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)] pub struct DmarcCounts { pub pass: u64, pub fail: u64, pub none: u64, pub other: u64, pub absent: u64 }`: the `dmarc=` result in that line; `absent` where the line has none, or the message has no line | SV8 |
//!
//! **Readings of these tests', not the rules' words** (reported with them):
//! - « the authserv-id of the topmost line, which is the provider's name »: the one most messages'
//!   topmost line carries is `provider_id`, the one value the output prints (the tests' author, 2026-11-27). A
//!   topmost line with another id is counted, its id never printed: a sender can write a line that
//!   a provider does not remove, and its id is then the sender's words. « Whether it is the same in
//!   every message » is read from `with_another_topmost_id` and `without_line`, both zero.
//! - SV8b (`v0.0.14-scope.md`, under SV8, 2026-11-28): the parent is printed with its share as
//!   « N of M », as the identifier is; ignoring case is this test's reading (DNS names are), not the
//!   line's words. The identifiers under the parent other than the most frequent one stay unprinted,
//!   as SV8's other ids do.
//! - SV1's « no other command »: the commands are `CAPABILITY`, `LOGIN`, `LIST`, `EXAMINE`, `FETCH`,
//!   `UID FETCH`, `NOOP` and `LOGOUT`; the fetch items `BODYSTRUCTURE`, `BODY.PEEK[HEADER]`,
//!   `BODY.PEEK[HEADER.FIELDS (…)]`, `FLAGS` and `RFC822.SIZE` (`UID` went with SV11's « smaller »:
//!   nothing reads it). A skipped folder (SV5) may be opened by `EXAMINE` for its count, never
//!   fetched from.
//! - SV11: no word a sender chose is printed as a name; the words are matched ignoring case. SV4's
//!   output is opened as a new file: a file already at its path is neither overwritten nor
//!   truncated, and the run fails.
//! - SV2's « no value »: the output holds none of the recognisable values the tests give the server
//!   (subjects, addresses, display names, domains, message ids, dates, header values, attachment
//!   names, custom keywords, folders' own names, exact sizes, the login and the password). A header
//!   field's name is structure, and is printed.
//! - SV9's « through the gate »: a server the gate's roots do not vouch for is refused before her
//!   password leaves; the recording server then records no `LOGIN`.
//! - SV10's « nothing in her real data directory »: nothing is added under the run's
//!   `SOVEREIGN_DATA_DIR` beyond the tests' own directories; `scratch` is empty after the run, on a
//!   success and on a failure (a refused login, a refused server).
//!
//! **Not held here, and why:** SV3's prompt and SV4's choice of place are the binary's (it reads the
//! password at a prompt and takes the output's path from her); the second run reads them in its code.
//! The recording server describes every message's structure as one `text/plain` part (its own note),
//! so the tree of parts SV2 prints is not held part by part here; that its values are dropped is.
//! SV11's structure is held through the server's `deliver_with_bodystructure` (its author's, for
//! this test): a multipart whose subtype, a part's type and subtype, a charset and a parameter name
//! are words, and a parameter value given as a literal holding a line break.

#![cfg(feature = "email")]

#[path = "../mail_gate/support.rs"]
mod gate_support;

#[path = "../mail_engine/imap_server.rs"]
mod imap_server;
#[path = "../mail_engine/support.rs"]
mod support;

mod sv;

// CM24's mends in v0.0.15, first step (v2.0.264): the survey measures where each provider's lines stand.
mod cm24_mends_survey;
