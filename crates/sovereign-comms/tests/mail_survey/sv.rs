//! The survey's rules, each held through `survey::run` against the recording server.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use sovereign_comms::gate::{GateConfig, PinnedProvider, Roots, Timeouts};
use sovereign_comms::survey::{self, DmarcCounts, SizeBands, Survey};
use sovereign_comms::EmailAccountConfig;

use crate::gate_support::{all_files, Ca, MapResolver, TestDir, LOOPBACK};
use crate::imap_server::{fetch_items, ImapServer};
use crate::support::*;

const MIB: usize = 1024 * 1024;

/// The gate a test gives the tool: it trusts the test authority (normal validation and the pin),
/// resolves the tests' names to loopback, and allows loopback, for tests.
fn gate_trusting(ca: &Ca) -> GateConfig {
    let mut names = HashMap::new();
    names.insert(HOST_ONE.to_string(), vec![LOOPBACK]);
    names.insert(HOST_TWO.to_string(), vec![LOOPBACK]);
    GateConfig {
        normal_roots: Roots::Only(vec![ca.der()]),
        pinned: vec![PinnedProvider { hosts: vec![HOST_ONE.to_string(), HOST_TWO.to_string()], roots: vec![ca.der()] }],
        resolver: Arc::new(MapResolver(names)),
        timeouts: Timeouts { resolve: Duration::from_secs(5), connect: Duration::from_secs(10), read: Duration::from_secs(20) },
        allow_loopback_for_tests: true,
        ..GateConfig::builtin()
    }
}

/// One run's directories: its scratch and the folder its output goes in, both the test's own.
struct Run {
    dir: TestDir,
}

impl Run {
    fn new(tag: &str) -> Run {
        guard_data_dir();
        let dir = TestDir::new(&format!("survey-{tag}"));
        std::fs::create_dir_all(dir.path().join("scratch")).unwrap();
        std::fs::create_dir_all(dir.path().join("out")).unwrap();
        Run { dir }
    }
    fn scratch(&self) -> PathBuf {
        self.dir.path().join("scratch")
    }
    fn output(&self) -> PathBuf {
        self.dir.path().join("out").join("survey.txt")
    }
}

/// The tool's run on `server`'s account, bounded in time.
async fn run_with(
    server: &ImapServer,
    user: &str,
    password: &str,
    gate: GateConfig,
    run: &Run,
) -> Result<Survey, String> {
    let account = account_config(server, user);
    run_config(&account, password, gate, run).await
}

async fn run_config(account: &EmailAccountConfig, password: &str, gate: GateConfig, run: &Run) -> Result<Survey, String> {
    match tokio::time::timeout(
        Duration::from_secs(SYNC_BOUND_SECS),
        survey::run(account, password, gate, &run.scratch(), &run.output()),
    )
    .await
    {
        Ok(Ok(s)) => Ok(s),
        Ok(Err(e)) => Err(format!("the survey failed: {e:?}")),
        Err(_) => Err(format!("the survey did not end within {SYNC_BOUND_SECS} s")),
    }
}

async fn survey_of(servers: &Servers, run: &Run) -> (Survey, String) {
    let s = run_with(&servers.one, USER_ONE, PASSWORD, gate_trusting(&servers.ca), run)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let out = std::fs::read_to_string(run.output()).expect("the survey wrote its output where it was told");
    assert!(!out.trim().is_empty(), "the survey's output is empty");
    (s, out)
}

fn folder<'a>(s: &'a Survey, mark: &str) -> &'a survey::FolderReport {
    let found: Vec<_> = s.folders.iter().filter(|f| f.marks.iter().any(|m| m.eq_ignore_ascii_case(mark))).collect();
    assert_eq!(found.len(), 1, "expected one folder marked {mark}, found {}: {:?}", found.len(), s.folders);
    found[0]
}

/// The folder that holds no mark and is not skipped: the test server's INBOX, in these tests.
fn inbox(s: &Survey) -> &survey::FolderReport {
    let found: Vec<_> = s.folders.iter().filter(|f| f.marks.is_empty() && !f.skipped).collect();
    assert_eq!(found.len(), 1, "expected one unmarked folder surveyed (INBOX), found {}: {:?}", found.len(), s.folders);
    found[0]
}

/// A mail of about `size` bytes (its body padded), received with `above` written above its headers.
fn sized(marker: &str, size: usize) -> Vec<u8> {
    let mut raw = received(marker, "A Sender <sender@example.test>", &[], ago(3));
    while raw.len() < size {
        raw.extend_from_slice(b"padding padding padding padding padding padding padding padding padding.\r\n");
    }
    raw
}

// ---------------------------------------------------------------------------------------------
// SV1: read-only by structure
// ---------------------------------------------------------------------------------------------

const COMMANDS: [&str; 8] = ["CAPABILITY", "LOGIN", "LIST", "EXAMINE", "FETCH", "UID FETCH", "NOOP", "LOGOUT"];

fn item_allowed(item: &str) -> bool {
    let up = item.to_ascii_uppercase();
    matches!(up.as_str(), "BODYSTRUCTURE" | "FLAGS" | "RFC822.SIZE" | "BODY.PEEK[HEADER]")
        || (up.starts_with("BODY.PEEK[HEADER.FIELDS (") && up.ends_with(")]") && !up.contains(".NOT"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sv1_the_tool_sends_only_read_only_commands_and_the_listed_fetch_items() {
    let servers = Servers::start().await;
    let one = &servers.one;
    one.deliver_with_flags(USER_ONE, "INBOX", &mail("sv1 inbox", "sv1-a@example.test", ago(3)), ago(3), &["\\Seen"]);
    one.deliver(USER_ONE, "Archive", &mail("sv1 archive", "sv1-b@example.test", ago(40)), ago(40));
    one.deliver(USER_ONE, "Sent", &mail("sv1 sent", "sv1-c@example.test", ago(2)), ago(2));
    one.deliver(USER_ONE, "Junk", &mail("sv1 junk", "sv1-d@example.test", ago(2)), ago(2));
    one.deliver(USER_ONE, "Trash", &mail("sv1 trash", "sv1-e@example.test", ago(2)), ago(2));
    let before = one.contents_snapshot();
    let flags_before = one.flags_snapshot();
    let run = Run::new("sv1");
    survey_of(&servers, &run).await;

    let cmds = one.commands();
    assert!(cmds.iter().any(|c| c.name == "EXAMINE"), "the survey opened no folder");
    let outside: Vec<_> = cmds.iter().filter(|c| !COMMANDS.contains(&c.name.as_str())).map(|c| c.shown()).collect();
    assert!(outside.is_empty(), "commands outside SV1's list:\n{}", outside.join("\n"));
    let bad_items: Vec<String> = cmds
        .iter()
        .filter(|c| c.name == "FETCH" || c.name == "UID FETCH")
        .flat_map(|c| fetch_items(&c.args).into_iter().filter(|i| !item_allowed(i)).map(move |i| format!("{i} in {}", c.shown())))
        .collect();
    assert!(bad_items.is_empty(), "fetch items outside SV1's list:\n{}", bad_items.join("\n"));
    let in_skipped: Vec<_> = cmds
        .iter()
        .filter(|c| (c.name == "FETCH" || c.name == "UID FETCH") && c.open.as_ref().is_some_and(|(m, _)| m == "Junk" || m == "Trash"))
        .map(|c| c.shown())
        .collect();
    assert!(in_skipped.is_empty(), "the survey fetched from spam or trash (SV5):\n{}", in_skipped.join("\n"));
    let not_read_only: Vec<_> =
        cmds.iter().filter(|c| c.open.as_ref().is_some_and(|(_, ro)| !ro)).map(|c| c.shown()).collect();
    assert!(not_read_only.is_empty(), "a command ran in a folder not opened read-only:\n{}", not_read_only.join("\n"));
    assert!(one.served().iter().all(|s| s.section == "BODY[HEADER]" || s.section.starts_with("BODY[HEADER.FIELDS")),
        "a body was served beyond the header: {:?}", one.served().iter().map(|s| &s.section).collect::<Vec<_>>());
    assert!(one.flag_changes().is_empty(), "the survey changed flags on the server");
    assert_eq!(one.flags_snapshot(), flags_before, "the server's flags changed");
    assert_eq!(one.contents_snapshot(), before, "the server's contents changed");
}

// ---------------------------------------------------------------------------------------------
// SV2: structure and counts only
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sv2_the_output_holds_structure_and_counts_and_no_value() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let date = ago(6);
    let date_text = date.to_rfc2822();
    let rich = format!(
        "Authentication-Results: mx.one.test; dkim=pass header.d=quartermaine-secret.test; dmarc=pass header.from=quartermaine-secret.test\r\n\
         From: Ophelia Quartermaine <ophelia.q@quartermaine-secret.test>\r\n\
         To: person@one.test\r\n\
         Subject: Zanzibar subject 7731\r\n\
         Date: {date_text}\r\n\
         Message-ID: <unique-mid-5521@quartermaine-secret.test>\r\n\
         X-Survey-Probe: probe-value-9182\r\n\
         MIME-Version: 1.0\r\n\
         Content-Type: multipart/mixed; boundary=\"zz-boundary-4410\"\r\n\
         \r\n\
         --zz-boundary-4410\r\n\
         Content-Type: text/plain; charset=UTF-8\r\n\r\nBody words that must not appear 6630.\r\n\
         --zz-boundary-4410\r\n\
         Content-Type: application/pdf; name=\"tax-return-secret-2026.pdf\"\r\n\
         Content-Disposition: attachment; filename=\"tax-return-secret-2026.pdf\"\r\n\r\nJVBERi0=\r\n\
         --zz-boundary-4410--\r\n"
    )
    .into_bytes();
    // Her own folder, « Projets Céline Confidentiel », named as IMAP writes it (modified UTF-7, RFC 3501 §5.1.3).
    one.add_mailbox(USER_ONE, "Projets C&AOk-line Confidentiel", None, 7400);
    one.deliver_with_flags(USER_ONE, "Projets C&AOk-line Confidentiel", &rich, date, &["\\Seen", "$KeywordSecret88"]);
    // A message whose exact size is recognisable.
    let mut exact = received("sv2 exact size", "Someone <someone@sizes-secret.test>", &[], ago(4));
    exact.resize(1_234_567, b'x');
    one.deliver(USER_ONE, "INBOX", &exact, ago(4));
    let run = Run::new("sv2");
    let (s, out) = survey_of(&servers, &run).await;

    for value in [
        "Ophelia",
        "Quartermaine",
        "ophelia.q",
        "quartermaine-secret.test",
        "sizes-secret.test",
        "someone@",
        "Zanzibar",
        "7731",
        "unique-mid-5521",
        "probe-value-9182",
        "zz-boundary-4410",
        "6630",
        "tax-return-secret-2026",
        "KeywordSecret88",
        "Projets",
        "Confidentiel",
        "Céline",
        "C&AOk-line",
        "1234567",
        "1 234 567",
        "1,234,567",
        &date_text,
        USER_ONE,
        PASSWORD,
    ] {
        assert!(!out.contains(value), "the survey's output holds a value, {value:?}:\n{out}");
    }
    // A standard field's name is structure, and printed; a name off the fixed list is counted, not
    // printed (SV11).
    assert!(out.contains("Subject"), "the output does not name the standard header fields it saw:\n{out}");
    assert!(!out.to_lowercase().contains("survey-probe"), "a field name off the fixed list is printed (SV11):\n{out}");
    assert!(s.field_names.x_prefixed >= 1, "the field name X-Survey-Probe is not counted: {:?}", s.field_names);
    // A folder is named by its special-use attribute or a number, never its own name.
    let names: BTreeSet<&str> = ["INBOX", "Sent", "Archive", "Junk", "Trash", "Projets C&AOk-line Confidentiel"].into_iter().collect();
    for f in &s.folders {
        assert!(
            !names.contains(f.label.as_str()) || f.marks.iter().any(|m| m.trim_start_matches('\\') == f.label.trim_start_matches('\\')),
            "a folder is labelled by its own name, {:?}",
            f.label
        );
        assert!(!f.label.contains("Projets"), "a folder is labelled by its own name, {:?}", f.label);
    }
    // The custom keyword is counted, not printed.
    let total_keywords: u64 = s.folders.iter().map(|f| f.custom_keywords).sum();
    assert_eq!(total_keywords, 1, "the custom keyword is not counted once: {:?}", s.folders);
}

// ---------------------------------------------------------------------------------------------
// SV5: spam and trash skipped, counted
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sv5_spam_and_trash_are_skipped_and_only_counted() {
    let servers = Servers::start().await;
    let one = &servers.one;
    for i in 0..3 {
        one.deliver(USER_ONE, "Junk", &received(&format!("sv5 junk {i}"), "J <j@junk.test>", &[&dmarc_pass("junk.test")], ago(2)), ago(2));
    }
    for i in 0..2 {
        one.deliver(USER_ONE, "Trash", &received(&format!("sv5 trash {i}"), "T <t@trash.test>", &[&dmarc_pass("trash.test")], ago(2)), ago(2));
    }
    one.deliver(USER_ONE, "INBOX", &received("sv5 inbox", "I <i@inbox.test>", &[], ago(2)), ago(2));
    let run = Run::new("sv5");
    let (s, _) = survey_of(&servers, &run).await;
    let junk = folder(&s, "\\Junk");
    let trash = folder(&s, "\\Trash");
    assert!(junk.skipped && trash.skipped, "spam or trash was not skipped: {junk:?} {trash:?}");
    assert_eq!((junk.messages, trash.messages), (3, 2), "spam and trash are not counted");
    assert!(!inbox(&s).skipped);
    assert_eq!(s.verdict.dmarc.pass, 0, "spam's or trash's messages were counted in the verdict line: {:?}", s.verdict);
    assert_eq!(s.verdict.dmarc.absent, 1, "INBOX's message is not the only one in the verdict line's counts: {:?}", s.verdict);
}

// ---------------------------------------------------------------------------------------------
// SV6: the special-use marks
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sv6_each_folder_s_marks_and_no_named_fallback_where_a_mark_exists() {
    let servers = Servers::start().await;
    let run = Run::new("sv6-marked");
    let (s, _) = survey_of(&servers, &run).await;
    assert!(inbox(&s).marks.is_empty(), "INBOX has no special-use mark");
    for mark in ["\\Sent", "\\Archive", "\\Junk", "\\Trash"] {
        folder(&s, mark);
    }
    assert_eq!(s.unmarked.junk, None, "a folder is marked \\Junk: no fallback by name is asked");
    assert_eq!(s.unmarked.trash, None);
    assert_eq!(s.unmarked.sent, None);
    assert_eq!(s.unmarked.drafts, Some(false), "no folder is marked \\Drafts and none is named so");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sv6_where_a_kind_is_unmarked_whether_a_folder_named_so_in_english_exists() {
    let servers = Servers::start().await;
    let one = &servers.one;
    one.set_special_use(USER_ONE, "Junk", None);
    one.set_special_use(USER_ONE, "Sent", None);
    one.add_mailbox(USER_ONE, "Drafts", None, 7500);
    one.deliver(USER_ONE, "Junk", &mail("sv6 in unmarked junk", "sv6-j@example.test", ago(2)), ago(2));
    let run = Run::new("sv6-unmarked");
    let (s, _) = survey_of(&servers, &run).await;
    assert_eq!(s.unmarked.junk, Some(true), "no folder marked \\Junk, one named Junk: not said");
    assert_eq!(s.unmarked.sent, Some(true), "no folder marked \\Sent, one named Sent: not said");
    assert_eq!(s.unmarked.drafts, Some(true), "no folder marked \\Drafts, one named Drafts: not said");
    assert_eq!(s.unmarked.trash, None, "Trash is still marked");
    // Spam found by its name is skipped as marked spam is (SV5, CM5).
    let fetched_junk: Vec<_> = one
        .commands()
        .into_iter()
        .filter(|c| (c.name == "FETCH" || c.name == "UID FETCH") && c.open.as_ref().is_some_and(|(m, _)| m == "Junk"))
        .collect();
    assert!(fetched_junk.is_empty(), "spam known by its English name was fetched from");
}

// ---------------------------------------------------------------------------------------------
// SV7: the sizes
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sv7_messages_by_size_band_and_the_largest_rounded_to_the_mib() {
    let servers = Servers::start().await;
    let one = &servers.one;
    for (marker, size) in [("sv7 small", MIB / 2), ("sv7 two", 2 * MIB + 10), ("sv7 fifteen", 15 * MIB + 10), ("sv7 large", 33 * MIB + 300 * 1024)] {
        one.deliver(USER_ONE, "INBOX", &sized(marker, size), ago(3));
    }
    let run = Run::new("sv7");
    let (s, _) = survey_of(&servers, &run).await;
    let i = inbox(&s);
    assert_eq!(i.messages, 4);
    assert_eq!(
        i.sizes,
        SizeBands { under_1_mib: 1, from_1_to_10_mib: 1, from_10_to_32_mib: 1, over_32_mib: 1 },
        "the messages are not counted in their size bands"
    );
    let largest = i.largest_mib.expect("the largest size is given");
    assert!((33..=34).contains(&largest), "the largest size, 33.3 MiB, is given as {largest} MiB");
    let sent = folder(&s, "\\Sent");
    assert_eq!(sent.sizes, SizeBands::default());
    assert_eq!(sent.largest_mib, None, "an empty folder gives a largest size");
}

// ---------------------------------------------------------------------------------------------
// SV8: the provider's verdict line
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sv8_the_provider_s_line_counted_never_its_values() {
    let servers = Servers::start().await;
    let one = &servers.one;
    let lines: [(&str, &str, Vec<String>); 8] = [
        ("sv8 pass", "A <a@pass-domain.test>", vec![dmarc_pass("pass-domain.test")]),
        ("sv8 fail", "B <b@fail-domain.test>", vec!["Authentication-Results: mx.one.test; spf=pass smtp.mailfrom=fail-domain.test; dmarc=fail header.from=fail-domain.test".into()]),
        ("sv8 none", "C <c@none-domain.test>", vec!["Authentication-Results: mx.one.test; dmarc=none header.from=none-domain.test".into()]),
        ("sv8 other", "D <d@other-domain.test>", vec!["Authentication-Results: mx.one.test; dmarc=temperror header.from=other-domain.test".into()]),
        ("sv8 dkim only", "E <e@dkim-domain.test>", vec!["Authentication-Results: mx.one.test; dkim=pass header.d=dkim-domain.test".into()]),
        ("sv8 no line", "F <f@noline-domain.test>", vec![]),
        ("sv8 forged id", "G <g@forged-domain.test>", vec!["Authentication-Results: attacker-chosen-id.test; dmarc=pass header.from=forged-domain.test".into()]),
        ("sv8 two addresses", "h1@two-domain.test, h2@two-domain.test", vec![]),
    ];
    for (marker, from, above) in &lines {
        let above: Vec<&str> = above.iter().map(String::as_str).collect();
        one.deliver(USER_ONE, "INBOX", &received(marker, from, &above, ago(2)), ago(2));
    }
    let run = Run::new("sv8");
    let (s, out) = survey_of(&servers, &run).await;
    let v = &s.verdict;
    assert_eq!(v.provider_id.as_deref(), Some(PROVIDER_ONE), "the provider's authserv-id is not the one most messages carry");
    assert_eq!(v.provider_on, 5, "the provider's share is not the messages whose topmost line carries it: {v:?}");
    assert!(out.contains("5 of 8"), "the provider's authserv-id is not printed with its share, « on 5 of 8 »:\n{out}");
    assert_eq!(v.with_another_topmost_id, 1, "a topmost line with another id is not counted: {v:?}");
    assert_eq!(v.without_line, 2, "messages with no Authentication-Results line are not counted: {v:?}");
    assert_eq!(
        v.dmarc,
        DmarcCounts { pass: 1, fail: 1, none: 1, other: 1, absent: 3 },
        "the provider's line's dmarc= results are not counted (a line with another id is counted apart, a message with no line as absent)"
    );
    assert_eq!(v.dkim_or_spf_pass_without_dmarc_pass, 2, "a DKIM or SPF pass with no DMARC pass is not counted: {v:?}");
    assert_eq!(v.from_with_several_addresses, 1, "a From with two addresses is not counted: {v:?}");
    assert!(out.contains(PROVIDER_ONE), "the provider's authserv-id is not in the output:\n{out}");
    for value in ["attacker-chosen-id", "pass-domain", "fail-domain", "dkim-domain", "forged-domain", "two-domain", "h1@", "header.from="] {
        assert!(!out.contains(value), "the output holds a value of a verdict line, {value:?}:\n{out}");
    }
}

// ---------------------------------------------------------------------------------------------
// SV9: through the gate
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sv9_a_server_the_gate_s_roots_do_not_vouch_for_never_receives_the_password() {
    let servers = Servers::start().await;
    let stranger = Ca::root("Another Authority", "Not The Provider's");
    let run = Run::new("sv9");
    let r = run_with(&servers.one, USER_ONE, PASSWORD, gate_trusting(&stranger), &run).await;
    assert!(r.is_err(), "the survey ran against a server its gate's roots do not vouch for");
    let logins: Vec<_> = servers.one.commands().into_iter().filter(|c| c.name == "LOGIN").collect();
    assert!(logins.is_empty(), "the password was sent to a server the gate's roots do not vouch for");
    assert!(!run.output().exists(), "a failed survey wrote an output");
    assert!(all_files(&run.scratch()).is_empty() && empty_dir(&run.scratch()), "a failed survey left files in its scratch");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sv9_a_server_the_gate_refuses_by_name_is_never_reached() {
    // The account names a server the gate cannot resolve (not in the tests' resolver): no connection.
    let servers = Servers::start().await;
    let run = Run::new("sv9-unknown");
    let mut account = account_config(&servers.one, USER_ONE);
    account.imap_host = "imap.unknown-provider.test".into();
    let r = run_config(&account, PASSWORD, gate_trusting(&servers.ca), &run).await;
    assert!(r.is_err(), "the survey ran against a server the gate cannot resolve");
    assert!(servers.one.commands().is_empty(), "something reached the recording server");
    assert!(!run.output().exists());
    assert!(empty_dir(&run.scratch()), "a failed survey left something in its scratch");
}

// ---------------------------------------------------------------------------------------------
// SV10: what it leaves
// ---------------------------------------------------------------------------------------------

fn empty_dir(p: &Path) -> bool {
    std::fs::read_dir(p).map(|mut d| d.next().is_none()).unwrap_or(true)
}

/// The entries directly under the run's data directory that are not the tests' own directories.
fn data_dir_entries() -> BTreeSet<String> {
    let root = PathBuf::from(std::env::var_os("SOVEREIGN_DATA_DIR").expect("the tests set a data directory"));
    std::fs::read_dir(&root)
        .map(|d| {
            d.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| !n.starts_with("mail-gate-"))
                .collect()
        })
        .unwrap_or_default()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sv10_a_run_leaves_only_its_output() {
    let servers = Servers::start().await;
    servers.one.deliver(USER_ONE, "INBOX", &mail("sv10 one", "sv10-a@example.test", ago(2)), ago(2));
    let run = Run::new("sv10");
    let before = data_dir_entries();
    survey_of(&servers, &run).await;
    assert!(empty_dir(&run.scratch()), "the survey left something in its scratch: {:?}", all_files(&run.scratch()));
    let out_dir: Vec<_> = std::fs::read_dir(run.output().parent().unwrap()).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).collect();
    assert_eq!(out_dir, vec![run.output()], "the survey wrote more than its output where it was told");
    assert_eq!(data_dir_entries(), before, "the survey added something to the data directory");
    let written = std::fs::read(run.output()).unwrap();
    assert!(!contains(&written, PASSWORD), "the password is in the output");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sv10_a_refused_login_leaves_nothing() {
    let servers = Servers::start().await;
    let run = Run::new("sv10-refused");
    let before = data_dir_entries();
    let r = run_with(&servers.one, USER_ONE, "not-the-password", gate_trusting(&servers.ca), &run).await;
    assert!(r.is_err(), "the survey succeeded with a wrong password");
    assert!(!run.output().exists(), "a failed survey wrote an output");
    assert!(empty_dir(&run.scratch()), "a failed survey left something in its scratch: {:?}", all_files(&run.scratch()));
    assert_eq!(data_dir_entries(), before, "a failed survey added something to the data directory");
}

// ---------------------------------------------------------------------------------------------
// SV11: nothing a sender chose printed as a name
// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sv11_no_word_a_sender_chose_is_printed_as_a_name() {
    let servers = Servers::start().await;
    let one = &servers.one;
    // Field names that are a person's name, with and without `X-`; a line folded without its
    // leading space, so that a value's words look like a field's name; a content type, a charset
    // and a parameter name made of words.
    let raw = "From: A Sender <sender@example.test>\r\n\
               To: person@one.test\r\n\
               Subject: Re: lunch\r\n\
               with Bertrand Quillfeather: Tuesday\r\n\
               Date: Mon, 23 Nov 2026 10:00:00 +0000\r\n\
               Message-ID: <sv11@example.test>\r\n\
               X-Alice-Smithfield: hello\r\n\
               Ophelia-Nightingale-Field: hello\r\n\
               MIME-Version: 1.0\r\n\
               Content-Type: application/x-zanzibar-contract; charset=quillink-charset; marmaladeparam=1\r\n\
               \r\n\
               body\r\n";
    one.deliver(USER_ONE, "INBOX", raw.as_bytes(), ago(2));
    one.deliver(USER_ONE, "INBOX", &mail("sv11 plain", "sv11-plain@example.test", ago(2)), ago(2));
    let run = Run::new("sv11");
    let (s, out) = survey_of(&servers, &run).await;
    let lower = out.to_lowercase();
    for word in [
        "alice", "smithfield", "ophelia", "nightingale", "bertrand", "quillfeather", "tuesday", "lunch", "zanzibar", "x-zanzibar",
        "quillink", "marmalade",
    ] {
        assert!(!lower.contains(word), "a word a sender chose is printed, {word:?}:\n{out}");
    }
    let names = &s.field_names;
    assert!(names.standard.get("From").copied().unwrap_or(0) >= 1, "the standard field From is not counted: {names:?}");
    assert!(lower.contains("from"), "the standard field names are not printed:\n{out}");
    for key in names.standard.keys() {
        let k = key.to_lowercase();
        for word in ["alice", "ophelia", "bertrand", "with "] {
            assert!(!k.contains(word), "a sender's word is counted as a standard field name, {key:?}");
        }
    }
    assert!(names.x_prefixed >= 1, "a field name starting X- is not counted apart: {names:?}");
    assert!(names.other >= 1, "a field name off the fixed list is not counted: {names:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sv11_the_output_is_a_new_file_and_one_already_there_is_kept() {
    let servers = Servers::start().await;
    servers.one.deliver(USER_ONE, "INBOX", &mail("sv11 create new", "sv11-new@example.test", ago(2)), ago(2));
    let run = Run::new("sv11-create-new");
    std::fs::write(run.output(), b"a file of hers already at this path").unwrap();
    let r = run_with(&servers.one, USER_ONE, PASSWORD, gate_trusting(&servers.ca), &run).await;
    assert!(r.is_err(), "the survey wrote over a file already at its output's path");
    assert_eq!(std::fs::read(run.output()).unwrap(), b"a file of hers already at this path", "a file already at the output's path was changed");
    assert!(empty_dir(&run.scratch()), "a failed survey left something in its scratch");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sv11_no_word_a_sender_chose_in_the_structure_is_printed() {
    let servers = Servers::start().await;
    let one = &servers.one;
    // The server describes this message's structure as a sender could make it: a multipart whose
    // subtype, a part's type and subtype, a charset and a parameter name are words, and a parameter
    // value given as a literal holding a line break (imap-proto accepts a literal there).
    let literal = "hello\r\nwalrusvalue";
    let structure = format!(
        "((\"TEXT\" \"PLAIN\" (\"CHARSET\" \"quillcharset\") NIL NIL \"7BIT\" 10 1)\
         (\"ZEPHYRTYPE\" \"MARMOSETSUB\" (\"PERIWINKLEPARAM\" {{{}}}\r\n{literal}) NIL NIL \"BASE64\" 100) \
         \"ORCHIDMIX\" (\"BOUNDARY\" \"b1\") NIL NIL)",
        literal.len()
    );
    one.deliver_with_bodystructure(USER_ONE, "INBOX", &mail("sv11 structure", "sv11-structure@example.test", ago(2)), ago(2), &structure);
    let run = Run::new("sv11-structure");
    let (_, out) = survey_of(&servers, &run).await;
    let lower = out.to_lowercase();
    for word in ["zephyrtype", "marmosetsub", "periwinkleparam", "quillcharset", "orchidmix", "walrusvalue"] {
        assert!(!lower.contains(word), "a word a sender chose in the structure is printed, {word:?}:\n{out}");
    }
}

// ---------------------------------------------------------------------------------------------
// SV8b: the provider's share by its parent name
// ---------------------------------------------------------------------------------------------

/// A topmost verdict line written by the receiving server `id`.
fn line_by(id: &str) -> String {
    format!("Authentication-Results: {id}; dmarc=pass header.from=sender-sv8b.test")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sv8b_the_parent_name_counts_its_servers_and_not_its_look_alikes() {
    let servers = Servers::start().await;
    let one = &servers.one;
    // Four receiving servers under one parent, the first the most frequent; the parent itself; and
    // two names that hold the parent's letters without being under it.
    let ids = [
        "phl-mx-01.mailhost-sv8b.test",
        "phl-mx-01.mailhost-sv8b.test",
        "phl-mx-02.mailhost-sv8b.test",
        "NYC-MX-03.MailHost-SV8B.test",
        "ams-mx-04.mailhost-sv8b.test",
        "mailhost-sv8b.test",
        "xmailhost-sv8b.test",
        "mailhost-sv8b.test.example",
    ];
    for (i, id) in ids.iter().enumerate() {
        let marker = format!("sv8b {i}");
        one.deliver(USER_ONE, "INBOX", &received(&marker, "S <s@sender-sv8b.test>", &[&line_by(id)], ago(2)), ago(2));
    }
    let run = Run::new("sv8b");
    let (s, out) = survey_of(&servers, &run).await;
    let v = &s.verdict;
    assert_eq!(v.provider_id.as_deref(), Some("phl-mx-01.mailhost-sv8b.test"), "the most frequent identifier is not the provider's: {v:?}");
    assert_eq!(v.provider_on, 2, "the identifier's own share changed with SV8b: {v:?}");
    assert_eq!(
        v.provider_parent.as_deref(),
        Some("mailhost-sv8b.test"),
        "the parent is not the identifier less its first label: {v:?}"
    );
    assert_eq!(
        v.provider_parent_on, 6,
        "the parent's share is not its four servers (case ignored) and itself, without the two look-alikes: {v:?}"
    );
    assert!(out.contains("mailhost-sv8b.test"), "the parent is not printed:\n{out}");
    assert!(out.contains("6 of 8"), "the parent is not printed with its share, « 6 of 8 »:\n{out}");
    for value in ["phl-mx-02", "nyc-mx-03", "NYC-MX-03", "ams-mx-04", "xmailhost", "test.example", "sender-sv8b", "header.from="] {
        assert!(!out.contains(value), "the output holds another identifier or a verdict line's value, {value:?}:\n{out}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sv8b_an_identifier_of_two_labels_has_no_parent() {
    let servers = Servers::start().await;
    let one = &servers.one;
    for i in 0..3 {
        let marker = format!("sv8b short {i}");
        one.deliver(USER_ONE, "INBOX", &received(&marker, "S <s@sender-sv8b.test>", &[&line_by("shorthost.test")], ago(2)), ago(2));
    }
    let run = Run::new("sv8b-short");
    let (s, out) = survey_of(&servers, &run).await;
    let v = &s.verdict;
    assert_eq!(v.provider_id.as_deref(), Some("shorthost.test"), "the identifier is not read: {v:?}");
    assert_eq!(v.provider_parent, None, "an identifier of two labels is given a parent: {v:?}");
    assert_eq!(v.provider_parent_on, 0, "a share is counted with no parent: {v:?}");
    assert!(out.contains("3 of 3"), "the identifier's share is not printed:\n{out}");
}
