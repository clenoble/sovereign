//! CM8b: « Every answer is read within bounds before any library reads it: a line, outside a
//! message's bytes, of at most 4 MiB; a message's bytes of at most the size bound (CM8); lists
//! nested at most 100 deep. Past one, the connection is closed and the fetch said as failed. The
//! same holds for every reader of a server's answers: the fetch, and the structure survey that
//! measures her mailboxes. » and « A bound reached ends the fetch, said as a fetch that fails (CM8),
//! on the account's line and once in the inbox, never as a crash or a hang. What earlier fetches kept
//! stays, the folders already done this fetch keep what they brought, and nothing is deleted for
//! it. »
//!
//! Its tests (v2.0.270): « an answer nested past its depth (101 with its outermost list, and far past
//! it), a line past its bound and a message's bytes past the size bound each end the fetch, said as
//! failed, with nothing aborted and what was kept before still there; an answer nested exactly 100
//! deep read as before; the same nestings given to the survey ». The depth counts « the answer's own
//! outermost list as the first »; « past one, no command follows but the session's end ».
//!
//! Each runs in a child process: a reading that recurses past its stack aborts the process, and the
//! child's death is the failure. Inside it, every call is bounded in time (a hang fails).

use std::sync::Arc;

use sovereign_comms::mail::MAX_MESSAGE_SIZE;

use crate::bound_support::*;
use crate::imap_server::Interfere;
use crate::support::*;

const CHILD_VAR: &str = "CM8B_ANSWERS_CHILD";
const ENTRY: &str = "cm8b_answers::child_entry";

/// Exactly at the bound, and just past it, the answer's own outermost list the first (v2.0.270).
const AT_BOUND: usize = DEPTH_BOUND;
const JUST_PAST: usize = DEPTH_BOUND + 1;
/// Levels far past the bound: a reader that recurses once a level overflows its stack.
const FAR_PAST: usize = 200_000;

// ---------------------------------------------------------------------------------------------
// The fetch
// ---------------------------------------------------------------------------------------------

#[test]
fn cm8b_an_answer_nested_101_deep_ends_the_fetch_said_as_failed_and_keeps_what_was_kept() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_nested_just_past");
}

#[test]
fn cm8b_an_answer_nested_200000_deep_ends_the_fetch_said_as_failed_with_nothing_aborted() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_nested_far_past");
}

#[test]
fn cm8b_an_answer_nested_exactly_100_deep_is_read_as_before_by_the_fetch() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_nested_at_bound");
}

#[test]
fn cm8b_a_line_past_4_mib_ends_the_fetch_said_as_failed_and_keeps_what_was_kept() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_long_line");
}

#[test]
fn cm8b_a_message_s_bytes_past_the_size_bound_end_the_fetch_said_as_failed_and_keep_what_was_kept() {
    in_a_child(ENTRY, CHILD_VAR, "fetch_bytes_past_the_size_bound");
}

// ---------------------------------------------------------------------------------------------
// The survey
// ---------------------------------------------------------------------------------------------

#[test]
fn cm8b_the_same_nesting_given_to_the_survey_ends_it_as_failed_with_nothing_aborted() {
    in_a_child(ENTRY, CHILD_VAR, "survey_nested_far_past");
}

#[test]
fn cm8b_an_answer_nested_101_deep_given_to_the_survey_ends_it_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "survey_nested_just_past");
}

#[test]
fn cm8b_an_answer_nested_exactly_100_deep_given_to_the_survey_is_read_as_before() {
    in_a_child(ENTRY, CHILD_VAR, "survey_nested_at_bound");
}

#[test]
fn cm8b_a_line_past_4_mib_given_to_the_survey_ends_it_as_failed() {
    in_a_child(ENTRY, CHILD_VAR, "survey_long_line");
}

/// One scenario, run by its parent test in a child process.
#[test]
#[ignore = "a scenario, run by its parent test in a child process"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    let rt = runtime();
    match scenario.as_str() {
        "fetch_nested_just_past" => rt.block_on(scenarios::fetch_poisoned(Interfere::Before(nested_exactly(JUST_PAST)), "an answer nested 101 deep")),
        "fetch_nested_at_bound" => rt.block_on(scenarios::fetch_read_as_before(nested_exactly(AT_BOUND))),
        "fetch_nested_far_past" => rt.block_on(scenarios::fetch_poisoned(Interfere::Before(nested_answer(FAR_PAST)), "an answer nested 200,000 deep")),
        "fetch_long_line" => rt.block_on(scenarios::fetch_poisoned(Interfere::Before(long_line(LINE_BOUND + 2)), "a line past 4 MiB")),
        "fetch_bytes_past_the_size_bound" => rt.block_on(scenarios::fetch_bytes_past_the_size_bound()),
        "survey_nested_far_past" => rt.block_on(scenarios::survey_poisoned(Interfere::Before(nested_answer(FAR_PAST)), "an answer nested 200,000 deep")),
        "survey_nested_just_past" => rt.block_on(scenarios::survey_poisoned(Interfere::Before(nested_exactly(JUST_PAST)), "an answer nested 101 deep")),
        "survey_nested_at_bound" => rt.block_on(scenarios::survey_read_as_before(nested_exactly(AT_BOUND))),
        "survey_long_line" => rt.block_on(scenarios::survey_poisoned(Interfere::Before(long_line(LINE_BOUND + 2)), "a line past 4 MiB")),
        other => panic!("unknown scenario {other}"),
    }
}

/// Shared with `cm8b_size_in_text.rs`, whose poisons follow a status answer's text.
pub(crate) mod scenarios {
    use std::collections::HashMap;
    use std::path::PathBuf;
    use std::time::Duration;

    use sovereign_comms::gate::{GateConfig, PinnedProvider, Roots, Timeouts};
    use sovereign_comms::survey;

    use super::*;
    use crate::gate_support::{all_files, Ca, MapResolver, TestDir, LOOPBACK};

    const EARLIER: [&str; 3] = ["cm8b earlier inbox one", "cm8b earlier inbox two", "cm8b earlier archive"];
    const NEW_INBOX: [&str; 2] = ["cm8b new inbox one", "cm8b new inbox two"];
    const NEW_ARCHIVE: [&str; 2] = ["cm8b new archive one", "cm8b new archive two"];

    /// The mails each scenario delivered, by marker, as delivered.
    #[derive(Default)]
    struct Delivered(HashMap<&'static str, Vec<u8>>);

    impl Delivered {
        fn deliver(&mut self, server: &crate::imap_server::ImapServer, folder: &str, marker: &'static str, days: i64) -> u32 {
            let date = ago(days);
            let raw = small(marker, date);
            self.0.insert(marker, raw.clone());
            server.deliver(USER_ONE, folder, &raw, date)
        }
        fn raw(&self, marker: &str) -> &[u8] {
            self.0.get(marker).expect("setup: delivered")
        }
    }

    /// An earlier fetch kept three messages; then two new ones arrived in INBOX and two in Archive.
    async fn earlier_then_new(tag: &str) -> (Servers, Device, Persona, Account, Delivered) {
        let servers = Servers::start().await;
        let mut d = Delivered::default();
        d.deliver(&servers.one, "INBOX", EARLIER[0], 3);
        d.deliver(&servers.one, "INBOX", EARLIER[1], 3);
        d.deliver(&servers.one, "Archive", EARLIER[2], 3);
        let device = Device::new(tag, &servers);
        let persona = device.persona(A, MAIL_KEY_A);
        let mut account = persona.account(&servers.one, USER_ONE);
        account.sync().await;
        for m in EARLIER {
            the_stored(&persona.store, m);
        }
        for m in NEW_INBOX {
            d.deliver(&servers.one, "INBOX", m, 1);
        }
        for m in NEW_ARCHIVE {
            d.deliver(&servers.one, "Archive", m, 1);
        }
        (servers, device, persona, account, d)
    }

    /// What earlier fetches kept stays, each original as it was; nothing is deleted.
    fn earlier_still_there(persona: &Persona, d: &Delivered, what: &str) {
        for m in EARLIER {
            let found = stored_with(&persona.store, m);
            assert_eq!(found.len(), 1, "CM8b: {what}: what an earlier fetch kept stays, yet {m:?} is not in the store once");
            assert_eq!(original(&persona.store, &found[0]), d.raw(m), "CM8b: {what}: what an earlier fetch kept stays as it was: {m:?}'s original changed");
        }
    }

    /// The folders whose new messages were all served before `served_before` (a count of the server's
    /// served sections) keep what they brought. Returns how many folders were so done.
    fn done_folders_keep(servers: &Servers, persona: &Persona, d: &Delivered, served_before: usize, what: &str) -> usize {
        let served = servers.one.served_light_since(0);
        let before = &served[..served_before.min(served.len())];
        let mut done = 0;
        for (folder, markers) in [("INBOX", &NEW_INBOX[..]), ("Archive", &NEW_ARCHIVE[..])] {
            let new_uids: Vec<u32> = markers.iter().map(|m| servers.one.uid_of(USER_ONE, folder, d.raw(m)).expect("setup: delivered")).collect();
            let whole = served_whole(before, folder);
            if new_uids.iter().all(|u| whole.contains(u)) {
                done += 1;
                for m in markers {
                    assert_eq!(
                        stored_with(&persona.store, m).len(),
                        1,
                        "CM8b: {what}: the folders already done this fetch keep what they brought, yet {m:?} of {folder} is not stored"
                    );
                }
            }
        }
        done
    }

    /// A fetch whose answer, at the first opening of a folder after one folder's new messages were
    /// served, carries `poison`.
    pub async fn fetch_poisoned(poison: Interfere, what: &str) {
        let (servers, _device, persona, mut account, d) = earlier_then_new("cm8b-poisoned").await;
        let fired = arm_after_bodies(&servers.one, NEW_INBOX.len(), poison);
        let r = account.try_sync().await;
        let fired = fired.lock().unwrap().clone();
        assert!(fired.at.is_some(), "setup: the poison was given: the engine opened a folder after one folder's new messages");
        assert!(r.is_err(), "CM8b: {what} ends the fetch, said as a fetch that fails; the fetch returned Ok");
        let e = r.unwrap_err();
        assert!(!e.contains("did not end within"), "CM8b: {what} ends the fetch, never as a hang: {e}");
        assert_connection_closed(&servers.one, what);
        earlier_still_there(&persona, &d, what);
        let done = done_folders_keep(&servers, &persona, &d, fired.served, what);
        assert!(done >= 1, "setup: one folder's new messages were all served before the poison");
    }

    /// A message whose bytes are past the size bound, though the server announced a small size, in
    /// Archive; INBOX's new messages are fetched before it (the inbox first, then the others in the
    /// server's order).
    pub async fn fetch_bytes_past_the_size_bound() {
        let what = "a message's bytes past the size bound";
        let servers = Servers::start().await;
        let mut d = Delivered::default();
        d.deliver(&servers.one, "INBOX", EARLIER[0], 3);
        d.deliver(&servers.one, "INBOX", EARLIER[1], 3);
        d.deliver(&servers.one, "Archive", EARLIER[2], 3);
        let device = Device::new("cm8b-bytes-past", &servers);
        let persona = device.persona(A, MAIL_KEY_A);
        let mut account = persona.account(&servers.one, USER_ONE);
        account.sync().await;
        for m in NEW_INBOX {
            d.deliver(&servers.one, "INBOX", m, 1);
        }
        let liar = mail_of_size("cm8b bytes past the bound", MAX_MESSAGE_SIZE + 1, ago(1));
        let liar_uid = servers.one.deliver_announcing_size(USER_ONE, "Archive", &liar, ago(1), 2_000);
        let at = servers.one.command_count();
        let r = account.try_sync().await;
        assert!(r.is_err(), "CM8b: {what} ends the fetch, said as a fetch that fails; the fetch returned Ok");
        let e = r.unwrap_err();
        assert!(!e.contains("did not end within"), "CM8b: {what} ends the fetch, never as a hang: {e}");
        // The connection: the command that asked the liar's bytes, and nothing after it but a LOGOUT.
        let cmds = servers.one.commands_from(at);
        let asked = cmds
            .iter()
            .position(|c| asks_bodies(c) && c.open.as_ref().is_some_and(|(m, _)| m == "Archive"))
            .expect("setup: the engine asked Archive's new message");
        let conn = cmds[asked].conn;
        let after: Vec<String> = cmds[asked + 1..].iter().filter(|c| c.conn == conn && c.name != "LOGOUT").map(|c| c.shown()).collect();
        assert!(after.is_empty(), "CM8b: {what}: no command follows but the session's end, yet the engine went on asking:\n{}", after.join("\n"));
        let end = std::time::Instant::now() + Duration::from_secs(10);
        while std::time::Instant::now() < end && !servers.one.ended_connections().contains(&conn) {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(servers.one.ended_connections().contains(&conn), "CM8b: {what}: the session ends, yet it stays open after the fetch");
        assert!(stored_with(&persona.store, "cm8b bytes past the bound").is_empty(), "CM8b: {what}: the message past the bound was stored");
        earlier_still_there(&persona, &d, what);
        // INBOX, fetched before Archive, keeps what it brought.
        let served = servers.one.served_light_since(0);
        let liar_at = served.iter().position(|s| s.mailbox == "Archive" && s.uid == liar_uid).expect("setup: the liar's bytes were served");
        let whole = served_whole(&served[..liar_at], "INBOX");
        let new_uids: Vec<u32> = NEW_INBOX.iter().map(|m| servers.one.uid_of(USER_ONE, "INBOX", d.raw(m)).unwrap()).collect();
        assert!(new_uids.iter().all(|u| whole.contains(u)), "setup: INBOX's new messages were served before Archive's (the inbox first)");
        for m in NEW_INBOX {
            assert_eq!(stored_with(&persona.store, m).len(), 1, "CM8b: {what}: the folders already done this fetch keep what they brought, yet {m:?} is not stored");
        }
    }

    /// An answer nested exactly 100 deep, at the first opening of a folder after one folder's new
    /// messages were served: read as any answer, the fetch ends well and keeps every new message.
    pub async fn fetch_read_as_before(answer: Vec<u8>) {
        let what = "an answer nested exactly 100 deep";
        let (servers, _device, persona, mut account, d) = earlier_then_new("cm8b-at-bound").await;
        let fired = arm_after_bodies(&servers.one, NEW_INBOX.len(), Interfere::Before(answer));
        let r = account.try_sync().await;
        assert!(fired.lock().unwrap().at.is_some(), "setup: the answer was given: the engine opened a folder after one folder's new messages");
        assert!(r.is_ok(), "CM8b: {what} is read as before; the fetch failed: {r:?}");
        earlier_still_there(&persona, &d, what);
        for m in NEW_INBOX.iter().chain(NEW_ARCHIVE.iter()) {
            assert_eq!(stored_with(&persona.store, m).len(), 1, "CM8b: {what} is read as before: {m:?} is stored");
        }
    }

    /// The survey given an answer nested exactly 100 deep at the first mailbox it opens: it ends well
    /// and writes its output.
    pub async fn survey_read_as_before(answer: Vec<u8>) {
        let what = "an answer nested exactly 100 deep";
        let servers = Servers::start().await;
        servers.one.deliver(USER_ONE, "INBOX", &small("cm8b survey at bound one", ago(2)), ago(2));
        servers.one.deliver(USER_ONE, "Archive", &small("cm8b survey at bound two", ago(2)), ago(2));
        let dir = TestDir::new("cm8b-survey-at-bound");
        let scratch: PathBuf = dir.path().join("scratch");
        let out_dir: PathBuf = dir.path().join("out");
        std::fs::create_dir_all(&scratch).unwrap();
        std::fs::create_dir_all(&out_dir).unwrap();
        let output = out_dir.join("survey.txt");
        let fired = arm_at(&servers.one, opens, Interfere::Before(answer));
        let account = account_config(&servers.one, USER_ONE);
        let r = tokio::time::timeout(
            Duration::from_secs(SYNC_BOUND_SECS),
            survey::run(&account, PASSWORD, gate_trusting(&servers.ca), &scratch, &output),
        )
        .await
        .unwrap_or_else(|_| panic!("CM8b: the survey given {what} did not end within {SYNC_BOUND_SECS} s"));
        assert!(fired.lock().unwrap().at.is_some(), "setup: the answer was given: the survey opened a mailbox");
        assert!(r.is_ok(), "CM8b: {what} given to the survey is read as before; it failed: {r:?}");
        assert!(output.exists(), "CM8b: the survey that read {what} as before writes its output");
    }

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

    /// The survey of an account whose server gives `poison` before its answer to the first mailbox
    /// the survey opens.
    pub async fn survey_poisoned(poison: Interfere, what: &str) {
        let servers = Servers::start().await;
        servers.one.deliver(USER_ONE, "INBOX", &small("cm8b survey one", ago(2)), ago(2));
        servers.one.deliver(USER_ONE, "Archive", &small("cm8b survey two", ago(2)), ago(2));
        let dir = TestDir::new("cm8b-survey");
        let scratch: PathBuf = dir.path().join("scratch");
        let out_dir: PathBuf = dir.path().join("out");
        std::fs::create_dir_all(&scratch).unwrap();
        std::fs::create_dir_all(&out_dir).unwrap();
        let output = out_dir.join("survey.txt");
        let fired = arm_at(&servers.one, opens, poison);
        let account = account_config(&servers.one, USER_ONE);
        let r = tokio::time::timeout(
            Duration::from_secs(SYNC_BOUND_SECS),
            survey::run(&account, PASSWORD, gate_trusting(&servers.ca), &scratch, &output),
        )
        .await;
        assert!(fired.lock().unwrap().at.is_some(), "setup: the poison was given: the survey opened a mailbox");
        let r = r.unwrap_or_else(|_| panic!("CM8b: {what} given to the survey ends it, never as a hang: it did not end within {SYNC_BOUND_SECS} s"));
        assert!(r.is_err(), "CM8b: {what} given to the survey ends it as failed (« the same holds for every reader of a server's answers »); it returned Ok");
        assert_connection_closed(&servers.one, &format!("the survey, {what}"));
        assert!(!output.exists(), "CM8b: a survey that fails writes no output (SV4)");
        assert!(all_files(&scratch).is_empty(), "CM8b: a survey that fails leaves nothing in its scratch (SV10)");
    }
}
