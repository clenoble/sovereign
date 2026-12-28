//! The mailbox survey's tool (`doc/plans`, the survey's rules SV1 to SV10): a developer tool, not a
//! product feature. It reads the structure of one mailbox, so that what the mail contract needs (the
//! special-use marks, the sizes, the provider's verdict line) is read from the person's own servers,
//! never from memory. Running it on her mailboxes is hers, when she chooses (`examples/mail_survey.rs`
//! reads her password at a prompt and asks her where the output goes).
//!
//! - **Read-only by structure (SV1):** `LOGIN`, `LIST`, `EXAMINE`, `FETCH` with `FLAGS`,
//!   `RFC822.SIZE`, `BODYSTRUCTURE` and `BODY.PEEK[HEADER]` only, and `LOGOUT`. Spam and trash are
//!   examined for their count, never fetched from (SV5).
//! - **Structure and counts only (SV2, SV6 to SV8):** the output never holds a value of a message,
//!   an address, a folder's own name or an exact size. The one value printed is the provider's
//!   `authserv-id`, its name, not hers, with its share.
//! - **Nothing a sender chose is printed as a name (SV11):** header field names, content types,
//!   charsets and parameter names are printed only from the tool's fixed lists; every other is
//!   counted or said as « another ».
//! - **Through the gate (SV9):** its own gate, session and consent, so the gate's roots vouch for the
//!   server before her password leaves.
//! - **It leaves only its output (SV10):** its consent and its gate's log live in a temporary
//!   directory under `scratch`, removed on every exit; the output is written last, and not at all
//!   on a failure.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use async_imap::imap_proto::types::{BodyStructure, ContentEncoding, ContentType};
use async_imap::types::{Flag, NameAttribute};
use chacha20poly1305::aead::{KeyInit, OsRng};
use chacha20poly1305::XChaCha20Poly1305;
use futures::StreamExt;
use sovereign_core::auth::PersonaKind;

use crate::config::EmailAccountConfig;
use crate::gate::{ConsentStore, Gate, GateConfig, GateLog, GateLogLine, Purpose, Request, Server};
use crate::mail::address::{authserv_id, header_fields, sender_address, without_comments};

const MIB: u64 = 1024 * 1024;
/// How many messages one `FETCH` asks for, so a large folder is read in parts.
const FETCH_CHUNK: u32 = 500;

/// Folder names that are spam, trash, her sent mail or her drafts, for a server that marks none of a
/// kind by special use: the mail engine's own lists (CM5, CM24), in English only.
const JUNK_NAMES: [&str; 7] =
    ["junk", "spam", "junk e-mail", "junk email", "bulk mail", "[gmail]/spam", "[google mail]/spam"];
const TRASH_NAMES: [&str; 7] =
    ["trash", "deleted items", "deleted messages", "bin", "[gmail]/trash", "[google mail]/trash", "[gmail]/bin"];
const SENT_NAMES: [&str; 6] = ["sent", "sent items", "sent messages", "sent mail", "[gmail]/sent mail", "[google mail]/sent mail"];
const DRAFTS_NAMES: [&str; 4] = ["drafts", "draft", "[gmail]/drafts", "[google mail]/drafts"];

// SV11: a word a sender chose is printed only when it is on one of these lists, matched whole and ignoring
// case; every other is counted. Exact names only, no prefix: a prefix such as « Content- » would let a sender's
// own word through (« Content-Ophelia »).

/// The standard header fields (RFC 5322, 2045, 2183, 2369, 2919, 8058, 8601, 6376, 8617, 7208, 3834).
const STANDARD_FIELDS: [&str; 54] = [
    "From", "Sender", "Reply-To", "To", "Cc", "Bcc", "Subject", "Date", "Message-ID", "In-Reply-To", "References",
    "Comments", "Keywords", "Received", "Return-Path", "Delivered-To", "Resent-Date", "Resent-From", "Resent-Sender",
    "Resent-To", "Resent-Cc", "Resent-Bcc", "Resent-Message-ID", "MIME-Version", "Content-Type",
    "Content-Transfer-Encoding", "Content-Disposition", "Content-ID", "Content-Description", "Content-Language",
    "Content-Location", "List-Id", "List-Unsubscribe", "List-Unsubscribe-Post", "List-Post", "List-Help",
    "List-Subscribe", "List-Owner", "List-Archive", "Authentication-Results", "DKIM-Signature", "ARC-Seal",
    "ARC-Message-Signature", "ARC-Authentication-Results", "Received-SPF", "Auto-Submitted", "Precedence",
    "Importance", "Priority", "Sensitivity", "Disposition-Notification-To", "Organization", "Thread-Topic",
    "Thread-Index",
];

/// The registered top-level media types.
const TOP_TYPES: [&str; 9] = ["text", "image", "audio", "video", "application", "multipart", "message", "font", "model"];

/// Common subtypes.
const SUBTYPES: [&str; 32] = [
    "plain", "html", "enriched", "calendar", "csv", "rfc822-headers", "mixed", "alternative", "related", "signed",
    "encrypted", "report", "digest", "parallel", "pdf", "octet-stream", "zip", "msword", "ics", "pkcs7-signature",
    "pkcs7-mime", "pgp-signature", "pgp-encrypted", "rfc822", "delivery-status", "disposition-notification",
    "jpeg", "png", "gif", "webp", "svg+xml", "tiff",
];

/// Common charsets, beyond the ISO 8859 and Windows families, which are matched by their numbers.
const CHARSETS: [&str; 15] = [
    "utf-8", "us-ascii", "utf-16", "utf-7", "koi8-r", "koi8-u", "gb2312", "gbk", "gb18030", "big5", "shift_jis",
    "euc-jp", "euc-kr", "iso-2022-jp", "iso-2022-kr",
];

/// Common parameter names.
const PARAMETERS: [&str; 14] = [
    "charset", "boundary", "name", "filename", "format", "delsp", "type", "start", "protocol", "micalg",
    "report-type", "method", "smime-type", "size",
];

/// The list's own spelling of `word`, never the sender's, when it is on the list.
fn on_list(word: &str, list: &'static [&'static str]) -> Option<&'static str> {
    list.iter().copied().find(|w| w.eq_ignore_ascii_case(word))
}

/// A charset's name when it is a known one: the list, or an ISO 8859 or Windows code page by its number.
fn known_charset(cs: &str) -> Option<String> {
    let lower = cs.to_ascii_lowercase();
    if let Some(w) = on_list(&lower, &CHARSETS) {
        return Some(w.to_string());
    }
    let numbered = |prefix: &str, range: std::ops::RangeInclusive<u32>| {
        lower.strip_prefix(prefix).and_then(|n| n.parse::<u32>().ok()).filter(|n| range.contains(n)).map(|n| format!("{prefix}{n}"))
    };
    numbered("iso-8859-", 1..=16).or_else(|| numbered("windows-", 1250..=1258))
}

/// What the survey found, as its output says it.
#[derive(Clone, Debug)]
pub struct Survey {
    pub folders: Vec<FolderReport>,
    pub unmarked: Unmarked,
    pub verdict: VerdictReport,
    /// The header field names seen (SV11).
    pub field_names: FieldNames,
    /// Each part's structure (its type, charset, transfer encoding and parameters' names, each from the
    /// tool's lists or said as « another »), and how many parts have it (SV2, SV11).
    pub parts: BTreeMap<String, u64>,
    /// The deepest nesting of parts seen.
    pub deepest_parts: u64,
}

/// The header field names seen, counted by message: each standard one (the tool's list, in its own
/// spelling) in how many messages it appears; every other name counted, in how many messages, those
/// starting `X-` apart (SV11).
#[derive(Clone, Debug, Default)]
pub struct FieldNames {
    pub standard: BTreeMap<String, u64>,
    pub other: u64,
    pub x_prefixed: u64,
}

/// One folder, named by its special-use attribute or a number, never its own name (SV2).
#[derive(Clone, Debug)]
pub struct FolderReport {
    pub label: String,
    pub marks: Vec<String>,
    pub skipped: bool,
    pub messages: u64,
    pub sizes: SizeBands,
    pub largest_mib: Option<u64>,
    pub custom_keywords: u64,
}

/// Messages by `RFC822.SIZE` (SV7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct SizeBands {
    pub under_1_mib: u64,
    pub from_1_to_10_mib: u64,
    pub from_10_to_32_mib: u64,
    pub over_32_mib: u64,
}

/// For each kind no folder is marked with, whether a folder named so in English exists; `None`
/// where a folder carries the mark (SV6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unmarked {
    pub junk: Option<bool>,
    pub trash: Option<bool>,
    pub sent: Option<bool>,
    pub drafts: Option<bool>,
}

/// Each surveyed message's topmost `Authentication-Results` line, counted (SV8).
#[derive(Clone, Debug)]
pub struct VerdictReport {
    /// The `authserv-id` most messages' topmost line carries: the provider's name.
    pub provider_id: Option<String>,
    /// How many messages' topmost line carries `provider_id`: its share, « on N of M ».
    pub provider_on: u64,
    /// `provider_id` less its first label (SV8b): the provider's own name, under which a provider whose
    /// receiving servers each sign their own name writes them. `None` with two labels or fewer.
    pub provider_parent: Option<String>,
    /// How many messages' topmost line carries `provider_parent` itself, or a name ending with a dot and
    /// it: the provider's whole share. Never a name that only holds its letters.
    pub provider_parent_on: u64,
    /// Messages whose topmost line carries another id (never printed: a sender may have written it).
    pub with_another_topmost_id: u64,
    pub without_line: u64,
    /// The `dmarc=` result in the provider's line; `absent` where it has none, or there is no line.
    pub dmarc: DmarcCounts,
    pub dkim_or_spf_pass_without_dmarc_pass: u64,
    pub from_with_several_addresses: u64,
    /// How `provider_id`'s lines stand among each message's fields (CM24, v2.0.264).
    pub order: OrderCounts,
}

/// How the provider's lines stand among a message's fields, counted over the messages that carry one
/// (CM24, v2.0.264). Names and counts only: a field off the survey's list is counted as « an X- name »
/// or « another name », never named.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OrderCounts {
    /// Messages with a line bearing the provider's id anywhere.
    pub with_its_line: u64,
    /// The length of its run (its topmost line and those bearing its id that follow with no other
    /// field between) → how many messages.
    pub run_lengths: BTreeMap<usize, u64>,
    /// The field right above its topmost line (« none » at the header's top) → how many messages.
    pub above: BTreeMap<String, u64>,
    /// The field right under the last line of its run (« none » at the header's end) → how many.
    pub under: BTreeMap<String, u64>,
    /// Messages where one of its run's lines continues on folded lines.
    pub folded: u64,
    /// Messages that carry a line bearing its id lower in the header, after another field.
    pub lower_line: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct DmarcCounts {
    pub pass: u64,
    pub fail: u64,
    pub none: u64,
    pub other: u64,
    pub absent: u64,
}

/// Why the survey stopped. Never her password, a value of a message, or a folder's name.
#[derive(Debug)]
pub enum SurveyError {
    /// The temporary directory under `scratch` could not be made.
    Scratch(String),
    /// Its own consent could not be kept.
    Consent(String),
    /// The gate refused the connection (its reason in words).
    Refused(String),
    /// The server did not greet, or closed.
    Server(String),
    /// The server refused the login.
    Login(String),
    /// A command failed.
    Imap(String),
    /// The output could not be written.
    Output(String),
}

impl fmt::Display for SurveyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SurveyError::Scratch(e) => write!(f, "the survey's temporary directory could not be made: {e}"),
            SurveyError::Consent(e) => write!(f, "the survey's consent could not be kept: {e}"),
            SurveyError::Refused(e) => write!(f, "the mail gate refused the connection: {e}"),
            SurveyError::Server(e) => write!(f, "the server did not answer: {e}"),
            SurveyError::Login(_) => f.write_str("the server refused the login"),
            SurveyError::Imap(e) => write!(f, "a read-only command failed: {e}"),
            SurveyError::Output(e) => write!(f, "the output could not be written: {e}"),
        }
    }
}

impl std::error::Error for SurveyError {}

/// The temporary directory, removed when it is dropped, on every exit.
struct Scratch(PathBuf);

impl Scratch {
    fn new(under: &Path) -> Result<Scratch, SurveyError> {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let dir = under.join(format!("mail-survey-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| SurveyError::Scratch(e.to_string()))?;
        Ok(Scratch(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The gate's account of the survey's one connection, kept in memory only.
#[derive(Default)]
struct MemoryLog(Mutex<Vec<String>>);

impl GateLog for MemoryLog {
    fn record(&self, line: GateLogLine) {
        if let Ok(mut l) = self.0.lock() {
            l.push(line.to_string());
        }
    }
}

/// Where the survey stands, given once per folder as it opens it: numbers only, so it can carry no
/// name (the folder's rank, how many folders, its message count). For the console while she waits;
/// never written to the output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub folder: usize,
    pub of: usize,
    pub messages: u64,
}

/// Surveys one account and writes `output`; on a failure, writes nothing. `gate` is the gate's
/// configuration (the tool gives [`GateConfig::builtin`]); `scratch` is where it may make its
/// temporary directory, removed on every exit.
pub async fn run(
    account: &EmailAccountConfig,
    password: &str,
    gate: GateConfig,
    scratch: &Path,
    output: &Path,
) -> Result<Survey, SurveyError> {
    run_with_progress(account, password, gate, scratch, output, |_| {}).await
}

/// [`run`], telling `progress` where it stands once per folder.
pub async fn run_with_progress(
    account: &EmailAccountConfig,
    password: &str,
    gate: GateConfig,
    scratch: &Path,
    output: &Path,
    progress: impl FnMut(Progress),
) -> Result<Survey, SurveyError> {
    // A file already there is hers: the survey stops before it connects, and never touches it.
    if output.exists() {
        return Err(SurveyError::Output("a file is already at the output's path; it is kept".into()));
    }
    let tmp = Scratch::new(scratch)?;
    let result = survey(account, password, gate, &tmp.0, progress).await;
    drop(tmp);
    let survey = result?;
    write_new(output, render(&survey).as_bytes())?;
    Ok(survey)
}

/// Writes `bytes` to a new file at `path` (SV11's `create_new`: a file made there meanwhile is not
/// overwritten). On a failed write, the file this call made is removed, and only that one.
fn write_new(path: &Path, bytes: &[u8]) -> Result<(), SurveyError> {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| SurveyError::Output(e.to_string()))?;
    if let Err(e) = file.write_all(bytes).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = std::fs::remove_file(path);
        return Err(SurveyError::Output(e.to_string()));
    }
    Ok(())
}

async fn survey(
    account: &EmailAccountConfig,
    password: &str,
    config: GateConfig,
    tmp: &Path,
    progress: impl FnMut(Progress),
) -> Result<Survey, SurveyError> {
    let persona = PersonaKind::Primary;
    // A key for this run's consent only, never kept: the consent is removed with the directory.
    let mut key = [0u8; 32];
    key.copy_from_slice(&XChaCha20Poly1305::generate_key(&mut OsRng));
    let consents = ConsentStore::open(tmp, persona, key).map_err(|e| SurveyError::Consent(e.to_string()))?;
    let server = Server { host: account.imap_host.clone(), port: account.imap_port };
    let consent = consents.add_account(server.clone()).map_err(|e| SurveyError::Consent(e.to_string()))?;
    let gate = Gate::new(config);
    gate.open_session(consents, Arc::new(MemoryLog::default()));
    let request = Request { persona: Some(persona), purpose: Some(Purpose::FetchMail), consent: Some(consent), server };
    let result = async {
        let stream = gate.open(request).await.map_err(|r| SurveyError::Refused(r.to_string()))?;
        // CM8b: what the server sends is read within bounds before the library reads it.
        let mut client = async_imap::Client::new(crate::channels::imap_bound::Bounded::new(stream));
        client
            .read_response()
            .await
            .map_err(|e| SurveyError::Server(e.to_string()))?
            .ok_or_else(|| SurveyError::Server("the server closed before its greeting".into()))?;
        let mut session = client.login(&account.username, password).await.map_err(|(e, _)| SurveyError::Login(e.to_string()))?;
        let found = read_mailbox(&mut session, progress).await;
        let _ = session.logout().await;
        found
    }
    .await;
    gate.close_session(persona);
    result
}

/// A folder as `LIST` gives it.
struct Listed {
    name: String,
    marks: Vec<String>,
}

fn mark_of(a: &NameAttribute<'_>) -> Option<&'static str> {
    Some(match a {
        NameAttribute::All => "\\All",
        NameAttribute::Archive => "\\Archive",
        NameAttribute::Drafts => "\\Drafts",
        NameAttribute::Flagged => "\\Flagged",
        NameAttribute::Junk => "\\Junk",
        NameAttribute::Sent => "\\Sent",
        NameAttribute::Trash => "\\Trash",
        _ => return None,
    })
}

fn has(l: &Listed, mark: &str) -> bool {
    l.marks.iter().any(|m| m == mark)
}

fn named(l: &Listed, names: &[&str]) -> bool {
    names.contains(&l.name.to_lowercase().as_str())
}

/// What one message's header tells the verdict's counts.
struct LineSeen {
    /// The topmost `Authentication-Results` line's id, and that line, if there is one.
    topmost: Option<(String, String)>,
    several_from: bool,
    /// Every field in order: its name as the survey may print it, the id of an
    /// `Authentication-Results` line, and whether it continues on folded lines. No value.
    order: Vec<FieldSeen>,
}

struct FieldSeen {
    name: String,
    results_id: Option<String>,
    folded: bool,
}

/// A field's name as the survey prints it: a standard name in the list's spelling, any other only
/// as what kind it is (SV11).
fn printable_name(n: &str) -> String {
    match on_list(n.trim(), &STANDARD_FIELDS) {
        Some(w) => w.to_string(),
        None if n.trim().to_ascii_lowercase().starts_with("x-") => "an X- name".into(),
        None => "another name".into(),
    }
}

/// Whether each of the header's fields, as `header_fields` cuts them, continues on folded lines.
fn folds(header: &[u8]) -> Vec<bool> {
    let end = crate::mail::address::find_header_end(header);
    let head = String::from_utf8_lossy(&header[..end]);
    let mut out: Vec<bool> = Vec::new();
    for line in head.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(f) = out.last_mut() {
                *f = true;
            }
            continue;
        }
        if line.contains(':') {
            out.push(false);
        }
    }
    out
}

async fn read_mailbox(
    session: &mut async_imap::Session<crate::channels::imap_bound::MailStream>,
    mut progress: impl FnMut(Progress),
) -> Result<Survey, SurveyError> {
    let imap = |e: async_imap::error::Error| SurveyError::Imap(e.to_string());
    let mut listed = Vec::new();
    {
        let mut names = session.list(Some(""), Some("*")).await.map_err(imap)?;
        while let Some(n) = names.next().await {
            let n = n.map_err(imap)?;
            if n.attributes().iter().any(|a| matches!(a, NameAttribute::NoSelect)) {
                continue;
            }
            let marks = n.attributes().iter().filter_map(mark_of).map(String::from).collect();
            listed.push(Listed { name: n.name().to_string(), marks });
        }
    }
    let any_marked = |mark: &str| listed.iter().any(|l| has(l, mark));
    let fallback = |mark: &str, names: &[&str]| if any_marked(mark) { None } else { Some(listed.iter().any(|l| named(l, names))) };
    let unmarked = Unmarked {
        junk: fallback("\\Junk", &JUNK_NAMES),
        trash: fallback("\\Trash", &TRASH_NAMES),
        sent: fallback("\\Sent", &SENT_NAMES),
        drafts: fallback("\\Drafts", &DRAFTS_NAMES),
    };
    let skip = |l: &Listed| {
        has(l, "\\Junk")
            || has(l, "\\Trash")
            || (unmarked.junk.is_some() && named(l, &JUNK_NAMES))
            || (unmarked.trash.is_some() && named(l, &TRASH_NAMES))
    };

    let mut folders = Vec::new();
    let mut lines: Vec<LineSeen> = Vec::new();
    let mut fields = FieldNames::default();
    let mut parts: BTreeMap<String, u64> = BTreeMap::new();
    let mut deepest = 0u64;
    for (i, l) in listed.iter().enumerate() {
        let label = l.marks.first().cloned().unwrap_or_else(|| format!("folder {}", i + 1));
        let mailbox = session.examine(&l.name).await.map_err(imap)?;
        progress(Progress { folder: i + 1, of: listed.len(), messages: u64::from(mailbox.exists) });
        let mut report = FolderReport {
            label,
            marks: l.marks.clone(),
            skipped: skip(l),
            messages: u64::from(mailbox.exists),
            sizes: SizeBands::default(),
            largest_mib: None,
            custom_keywords: 0,
        };
        if !report.skipped && mailbox.exists > 0 {
            let mut largest = 0u64;
            let mut start = 1u32;
            while start <= mailbox.exists {
                let end = start.saturating_add(FETCH_CHUNK - 1).min(mailbox.exists);
                let mut answers = session
                    .fetch(format!("{start}:{end}"), "(FLAGS RFC822.SIZE BODYSTRUCTURE BODY.PEEK[HEADER])")
                    .await
                    .map_err(imap)?;
                while let Some(f) = answers.next().await {
                    let f = f.map_err(imap)?;
                    if let Some(size) = f.size {
                        let size = u64::from(size);
                        largest = largest.max(size);
                        match size {
                            s if s < MIB => report.sizes.under_1_mib += 1,
                            s if s < 10 * MIB => report.sizes.from_1_to_10_mib += 1,
                            s if s < 32 * MIB => report.sizes.from_10_to_32_mib += 1,
                            _ => report.sizes.over_32_mib += 1,
                        }
                    }
                    report.custom_keywords += f.flags().filter(|g| matches!(g, Flag::Custom(k) if !k.starts_with('\\'))).count() as u64;
                    if let Some(bs) = f.bodystructure() {
                        deepest = deepest.max(walk(bs, 1, &mut parts));
                    }
                    if let Some(header) = f.header() {
                        lines.push(read_header(header, &mut fields));
                    }
                }
                drop(answers);
                if end == mailbox.exists {
                    break;
                }
                start = end + 1;
            }
            if report.sizes != SizeBands::default() {
                largest_mib(&mut report, largest);
            }
        }
        folders.push(report);
    }
    Ok(Survey { folders, unmarked, verdict: count_lines(&lines), field_names: fields, parts, deepest_parts: deepest })
}

/// The largest size, rounded to the nearest MiB.
fn largest_mib(report: &mut FolderReport, largest: u64) {
    report.largest_mib = Some((largest + MIB / 2) / MIB);
}

/// One part's structure, in words, and the depth below it.
fn walk(bs: &BodyStructure<'_>, depth: u64, parts: &mut BTreeMap<String, u64>) -> u64 {
    match bs {
        BodyStructure::Multipart { common, bodies, .. } => {
            *parts.entry(describe(&common.ty, None)).or_default() += 1;
            bodies.iter().map(|b| walk(b, depth + 1, parts)).max().unwrap_or(depth)
        }
        BodyStructure::Message { common, other, body, .. } => {
            *parts.entry(describe(&common.ty, Some(&other.transfer_encoding))).or_default() += 1;
            walk(body, depth + 1, parts)
        }
        BodyStructure::Basic { common, other, .. } | BodyStructure::Text { common, other, .. } => {
            *parts.entry(describe(&common.ty, Some(&other.transfer_encoding))).or_default() += 1;
            depth
        }
    }
}

/// A part's type, its charset (the one parameter whose value is kept), its transfer encoding and
/// its parameters' names (SV2), each from the tool's lists, otherwise said as « another » or counted
/// (SV11): nothing here is a sender's own word.
fn describe(ty: &ContentType<'_>, encoding: Option<&ContentEncoding<'_>>) -> String {
    let top = on_list(&ty.ty, &TOP_TYPES).unwrap_or("another type");
    let sub = on_list(&ty.subtype, &SUBTYPES).unwrap_or("another subtype");
    let mut s = format!("{top}/{sub}");
    let params = ty.params.as_deref().unwrap_or(&[]);
    if let Some((_, cs)) = params.iter().find(|(k, _)| k.eq_ignore_ascii_case("charset")) {
        let cs = known_charset(cs).unwrap_or_else(|| "another charset".into());
        s.push_str(&format!(", charset {cs}"));
    }
    if let Some(e) = encoding {
        let e = match e {
            ContentEncoding::SevenBit => "7bit".to_string(),
            ContentEncoding::EightBit => "8bit".into(),
            ContentEncoding::Binary => "binary".into(),
            ContentEncoding::Base64 => "base64".into(),
            ContentEncoding::QuotedPrintable => "quoted-printable".into(),
            ContentEncoding::Other(_) => "another encoding".into(),
        };
        s.push_str(&format!(", {e}"));
    }
    let mut names: Vec<&'static str> = Vec::new();
    let mut others = 0usize;
    for (k, _) in params {
        match on_list(k, &PARAMETERS) {
            Some("charset") => {}
            Some(w) => names.push(w),
            None => others += 1,
        }
    }
    names.sort_unstable();
    names.dedup();
    if !names.is_empty() {
        s.push_str(&format!(", parameters: {}", names.join(" ")));
    }
    if others > 0 {
        s.push_str(&format!(", other parameters: {others}"));
    }
    s
}

/// A header's field names counted (SV11: a standard name in the list's spelling, any other only
/// counted), and what the verdict's counts need from it.
fn read_header(header: &[u8], names: &mut FieldNames) -> LineSeen {
    let fields = header_fields(header);
    let mut standard_here: Vec<&'static str> = Vec::new();
    let mut other_here: Vec<String> = Vec::new();
    for (n, _) in &fields {
        match on_list(n.trim(), &STANDARD_FIELDS) {
            Some(w) => standard_here.push(w),
            None => other_here.push(n.trim().to_ascii_lowercase()),
        }
    }
    standard_here.sort_unstable();
    standard_here.dedup();
    other_here.sort();
    other_here.dedup();
    for w in standard_here {
        *names.standard.entry(w.to_string()).or_default() += 1;
    }
    for n in other_here {
        if n.starts_with("x-") {
            names.x_prefixed += 1;
        } else {
            names.other += 1;
        }
    }
    let topmost = fields
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case("Authentication-Results"))
        .and_then(|(_, v)| authserv_id(v).map(|id| (id.to_ascii_lowercase(), v.clone())));
    let froms: Vec<&str> = fields.iter().filter(|(n, _)| n.eq_ignore_ascii_case("From")).map(|(_, v)| v.as_str()).collect();
    let several_from = froms.len() > 1 || (froms.len() == 1 && sender_address(header).is_none() && several_addresses(froms[0]));
    let folded = folds(header);
    let order = fields
        .iter()
        .enumerate()
        .map(|(i, (n, v))| FieldSeen {
            name: printable_name(n),
            results_id: n.eq_ignore_ascii_case("Authentication-Results").then(|| authserv_id(v).map(|id| id.to_ascii_lowercase())).flatten(),
            folded: folded.get(i).copied().unwrap_or(false),
        })
        .collect();
    LineSeen { topmost, several_from, order }
}

/// How `id`'s lines stand in each message's fields (CM24, v2.0.264).
fn count_order(lines: &[LineSeen], id: &str) -> OrderCounts {
    let mut c = OrderCounts::default();
    for l in lines {
        let bears = |f: &FieldSeen| f.results_id.as_deref() == Some(id);
        let Some(start) = l.order.iter().position(bears) else { continue };
        c.with_its_line += 1;
        let run = l.order[start..].iter().take_while(|f| bears(f)).count();
        let end = start + run;
        *c.run_lengths.entry(run).or_default() += 1;
        let above = if start == 0 { "none".to_string() } else { l.order[start - 1].name.clone() };
        *c.above.entry(above).or_default() += 1;
        let under = l.order.get(end).map(|f| f.name.clone()).unwrap_or_else(|| "none".into());
        *c.under.entry(under).or_default() += 1;
        if l.order[start..end].iter().any(|f| f.folded) {
            c.folded += 1;
        }
        if l.order[end..].iter().any(bears) {
            c.lower_line += 1;
        }
    }
    c
}

/// Whether an address field holds more than one address or a group: a comma or a colon outside
/// quotes, comments and angle brackets.
fn several_addresses(value: &str) -> bool {
    let v = without_comments(value);
    let (mut in_quote, mut in_angle, mut escaped) = (false, false, false);
    for c in v.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        match c {
            '\\' => escaped = true,
            '"' if !in_angle => in_quote = !in_quote,
            '<' if !in_quote => in_angle = true,
            '>' if !in_quote => in_angle = false,
            ',' | ':' if !in_quote && !in_angle => return true,
            _ => {}
        }
    }
    false
}

/// A result of `method` in an `Authentication-Results` value: `pass`, `fail`…, lower case.
fn result_of(line: &str, method: &str) -> Option<String> {
    let v = without_comments(line);
    for resinfo in v.split(';').skip(1) {
        let Some(first) = resinfo.split_whitespace().next() else { continue };
        let Some((m, result)) = first.split_once('=') else { continue };
        if m.split('/').next().unwrap_or("").eq_ignore_ascii_case(method) {
            return Some(result.to_ascii_lowercase());
        }
    }
    None
}

fn count_lines(lines: &[LineSeen]) -> VerdictReport {
    let mut ids: HashMap<&str, u64> = HashMap::new();
    for l in lines {
        if let Some((id, _)) = &l.topmost {
            *ids.entry(id.as_str()).or_default() += 1;
        }
    }
    // The id most messages' topmost line carries; on a tie, the first in order, so the run is stable.
    let provider_id = ids.iter().max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0))).map(|(id, _)| id.to_string());
    let provider_on = provider_id.as_deref().and_then(|p| ids.get(p).copied()).unwrap_or(0);
    // SV8b: no list of public suffixes; the parent is the name less its first label, kept only when it
    // still has two labels, so a provider's own domain and never a top-level one.
    let provider_parent = provider_id
        .as_deref()
        .and_then(|p| p.split_once('.'))
        .map(|(_, rest)| rest)
        .filter(|rest| rest.contains('.'))
        .map(str::to_string);
    let provider_parent_on = match provider_parent.as_deref() {
        Some(parent) => {
            let under = format!(".{parent}");
            ids.iter().filter(|(id, _)| **id == parent || id.ends_with(&under)).map(|(_, n)| *n).sum()
        }
        None => 0,
    };
    let mut report = VerdictReport {
        provider_id: provider_id.clone(),
        provider_on,
        provider_parent,
        provider_parent_on,
        with_another_topmost_id: 0,
        without_line: 0,
        dmarc: DmarcCounts::default(),
        dkim_or_spf_pass_without_dmarc_pass: 0,
        from_with_several_addresses: 0,
        order: provider_id.as_deref().map(|id| count_order(lines, id)).unwrap_or_default(),
    };
    for l in lines {
        if l.several_from {
            report.from_with_several_addresses += 1;
        }
        match &l.topmost {
            None => {
                report.without_line += 1;
                report.dmarc.absent += 1;
            }
            Some((id, _)) if Some(id) != provider_id.as_ref() => report.with_another_topmost_id += 1,
            Some((_, line)) => {
                let dmarc = result_of(line, "dmarc");
                match dmarc.as_deref() {
                    Some("pass") => report.dmarc.pass += 1,
                    Some("fail") => report.dmarc.fail += 1,
                    Some("none") => report.dmarc.none += 1,
                    Some(_) => report.dmarc.other += 1,
                    None => report.dmarc.absent += 1,
                }
                let other_pass = result_of(line, "dkim").as_deref() == Some("pass") || result_of(line, "spf").as_deref() == Some("pass");
                if other_pass && dmarc.as_deref() != Some("pass") {
                    report.dkim_or_spf_pass_without_dmarc_pass += 1;
                }
            }
        }
    }
    report
}

/// The output: structure and counts, in plain lines.
fn render(s: &Survey) -> String {
    let mut out = String::new();
    out.push_str("Mailbox survey: structure and counts only (no message's content, address or name).\n\n");
    out.push_str("Folders\n");
    for f in &s.folders {
        let marks = if f.marks.is_empty() { "no special-use mark".to_string() } else { f.marks.join(" ") };
        out.push_str(&format!("- {}: {}; {} messages", f.label, marks, f.messages));
        if f.skipped {
            out.push_str(", skipped (spam or trash: counted, not read)\n");
            continue;
        }
        let b = f.sizes;
        out.push_str(&format!(
            "; by size: {} under 1 MiB, {} from 1 to 10 MiB, {} from 10 to 32 MiB, {} over 32 MiB",
            b.under_1_mib, b.from_1_to_10_mib, b.from_10_to_32_mib, b.over_32_mib
        ));
        if let Some(m) = f.largest_mib {
            out.push_str(&format!("; the largest about {m} MiB"));
        }
        out.push_str(&format!("; custom keywords: {}\n", f.custom_keywords));
    }
    out.push_str("\nKinds no folder is marked with: whether a folder is named so in English\n");
    for (kind, v) in [("spam", s.unmarked.junk), ("trash", s.unmarked.trash), ("sent", s.unmarked.sent), ("drafts", s.unmarked.drafts)] {
        let said = match v {
            None => "a folder carries the mark".to_string(),
            Some(true) => "not marked; a folder is named so: yes".into(),
            Some(false) => "not marked; a folder is named so: no".into(),
        };
        out.push_str(&format!("- {kind}: {said}\n"));
    }
    let v = &s.verdict;
    out.push_str("\nThe provider's verdict line (each message's topmost Authentication-Results line)\n");
    let surveyed = v.provider_on + v.with_another_topmost_id + v.without_line;
    match v.provider_id.as_deref() {
        Some(id) => out.push_str(&format!(
            "- the provider's id: {id}, on {} of {surveyed} messages (check that it is your provider's before you pass this file on)\n",
            v.provider_on
        )),
        None => out.push_str(&format!("- the provider's id: none seen, in {surveyed} messages\n")),
    }
    if let Some(parent) = v.provider_parent.as_deref() {
        out.push_str(&format!(
            "- its parent name: {parent}, on {} of {surveyed} messages (that name itself, or a name ending with .{parent})\n",
            v.provider_parent_on
        ));
    }
    out.push_str(&format!("- messages whose topmost line has another id: {}\n", v.with_another_topmost_id));
    out.push_str(&format!("- messages with no such line: {}\n", v.without_line));
    let d = v.dmarc;
    out.push_str(&format!(
        "- dmarc in the provider's line: {} pass, {} fail, {} none, {} other, {} absent\n",
        d.pass, d.fail, d.none, d.other, d.absent
    ));
    out.push_str(&format!("- a DKIM or SPF pass with no DMARC pass: {}\n", v.dkim_or_spf_pass_without_dmarc_pass));
    out.push_str(&format!("- From fields with more than one address: {}\n", v.from_with_several_addresses));
    if v.provider_id.is_some() {
        let o = &v.order;
        out.push_str(&format!("\nWhere the provider's lines stand (in the {} messages that carry one)\n", o.with_its_line));
        for (len, n) in &o.run_lengths {
            let lines = if *len == 1 { "1 line".to_string() } else { format!("{len} lines") };
            out.push_str(&format!("- its run, {lines}: {n} messages\n"));
        }
        for (name, n) in &o.above {
            out.push_str(&format!("- the field right above its first line, {name}: {n} messages\n"));
        }
        for (name, n) in &o.under {
            out.push_str(&format!("- the field right under its last line, {name}: {n} messages\n"));
        }
        out.push_str(&format!("- a line of its run continued on folded lines: {} messages\n", o.folded));
        out.push_str(&format!("- a line with its id lower in the header, after another field: {} messages\n", o.lower_line));
    }
    out.push_str("\nHeader field names (in how many messages; only the standard ones are named)\n");
    for (name, n) in &s.field_names.standard {
        out.push_str(&format!("- {name}: {n}\n"));
    }
    out.push_str(&format!("- other field names starting X-: {}\n", s.field_names.x_prefixed));
    out.push_str(&format!("- other field names: {}\n", s.field_names.other));
    out.push_str(&format!("\nParts (how many have each structure; the deepest nesting: {})\n", s.deepest_parts));
    for (part, n) in &s.parts {
        out.push_str(&format!("- {part}: {n}\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comma_or_a_group_outside_quotes_is_several_addresses() {
        assert!(several_addresses("a@b.test, c@d.test"));
        assert!(several_addresses("Friends: a@b.test;"));
        assert!(!several_addresses("\"Doe, Jane\" <jane@b.test>"));
        assert!(!several_addresses("Jane (work, home) <jane@b.test>"));
        assert!(!several_addresses("<a@b.test>"));
    }

    #[test]
    fn only_listed_words_come_out_in_the_list_s_spelling() {
        assert_eq!(on_list("content-type", &STANDARD_FIELDS), Some("Content-Type"));
        assert_eq!(on_list("Content-Ophelia", &STANDARD_FIELDS), None);
        assert_eq!(on_list("X-Alice-Smith", &STANDARD_FIELDS), None);
        assert_eq!(known_charset("UTF-8").as_deref(), Some("utf-8"));
        assert_eq!(known_charset("ISO-8859-15").as_deref(), Some("iso-8859-15"));
        assert_eq!(known_charset("windows-1252").as_deref(), Some("windows-1252"));
        assert_eq!(known_charset("iso-8859-99"), None);
        assert_eq!(known_charset("quillink-charset"), None);
    }

    #[test]
    fn a_result_is_read_from_its_method_only() {
        let line = " mx.one.test; dkim=pass header.d=x.test; spf=fail (comment; dmarc=pass) smtp.mailfrom=y.test; dmarc=none";
        assert_eq!(result_of(line, "dkim").as_deref(), Some("pass"));
        assert_eq!(result_of(line, "spf").as_deref(), Some("fail"));
        assert_eq!(result_of(line, "dmarc").as_deref(), Some("none"));
        assert_eq!(result_of(line, "arc"), None);
    }
}
