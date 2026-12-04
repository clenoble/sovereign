//! **CM1 — Nothing is written to a mail server: the engine sends a closed list of commands.**
//!
//! « It sends only `CAPABILITY`, `LOGIN`, `LIST` (with its special-use extension), `EXAMINE`,
//! `UID SEARCH`, `UID FETCH`, `NOOP` and `LOGOUT`, and `UID FETCH` asks only for `BODY.PEEK[…]`,
//! `BODYSTRUCTURE`, `FLAGS`, `RFC822.SIZE`, `INTERNALDATE` and the server's own message id where it
//! offers one. Every mailbox is opened with `EXAMINE` […]. Its test: a recording IMAP server, given
//! every path of the engine (a first sync, a later sync, a new folder, a changed `UIDVALIDITY`, a
//! promotion), records no command outside the list and no flag change. »
//!
//! The recording server offers no message id of its own, so neither `X-GM-MSGID` nor `EMAILID` is
//! in the list here. A promotion is not a path of the engine yet (no gesture reaches it); CM8 says
//! it reads the kept original and makes no second trip to the server, and its test comes with it.

use std::collections::BTreeSet;

use crate::imap_server::{fetch_items, Command, ImapServer, Mark};
use crate::support::*;

const COMMANDS: [&str; 8] = ["CAPABILITY", "LOGIN", "LIST", "EXAMINE", "UID SEARCH", "UID FETCH", "NOOP", "LOGOUT"];

/// Every path of the engine, one after the other, against one account; each path's start marked.
struct EveryPath {
    servers: Servers,
    _device: Device,
    persona: Persona,
    paths: Vec<(&'static str, Mark)>,
    /// What the server held before the engine ran: (mailbox, bytes) → flags.
    flags_before: Vec<(String, Vec<u8>, BTreeSet<String>)>,
    /// The paths that failed. A test reads the server's record first, then holds that none failed.
    failures: Vec<String>,
}

impl EveryPath {
    /// Every path ran, and fetched mail: otherwise their commands would hold nothing.
    fn assert_every_path_ran(&self) {
        assert!(self.failures.is_empty(), "paths of the engine failed:\n  {}", self.failures.join("\n  "));
        assert!(
            !self.persona.store.messages().is_empty(),
            "the engine stored nothing: these paths did not fetch mail, so their commands hold nothing"
        );
    }

    fn commands_of(&self) -> Vec<(&'static str, Command)> {
        let all = self.servers.one.commands();
        all.into_iter()
            .enumerate()
            .map(|(i, c)| {
                let path = self
                    .paths
                    .iter()
                    .rev()
                    .find(|(_, m)| m.commands_at() <= i)
                    .map(|(p, _)| *p)
                    .unwrap_or("before any path");
                (path, c)
            })
            .collect()
    }
}

fn flags_by_content(server: &ImapServer, user: &str) -> Vec<(String, Vec<u8>, BTreeSet<String>)> {
    let contents = server.contents_snapshot();
    let flags = server.flags_snapshot();
    let mut out = Vec::new();
    for ((u, mb), (_, msgs)) in contents {
        if u != user {
            continue;
        }
        for (uid, raw) in msgs {
            out.push((mb.clone(), raw, flags[&(u.clone(), mb.clone(), uid)].clone()));
        }
    }
    out.sort();
    out
}

async fn every_path(tag: &str) -> EveryPath {
    let servers = Servers::start().await;
    let one = &servers.one;
    // A mailbox as a person has it: read and unread mail, a month old and older, in every kind of
    // folder.
    one.deliver(USER_ONE, "INBOX", &mail("cm1 old inbox", "cm1-old@example.test", ago(45)), ago(45));
    one.deliver_with_flags(USER_ONE, "INBOX", &mail("cm1 read inbox", "cm1-read@example.test", ago(10)), ago(10), &["\\Seen"]);
    one.deliver(USER_ONE, "INBOX", &mail("cm1 unread inbox", "cm1-unread@example.test", ago(3)), ago(3));
    one.deliver_with_flags(USER_ONE, "INBOX", &mail("cm1 flagged inbox", "cm1-flagged@example.test", ago(2)), ago(2), &["\\Flagged"]);
    one.deliver_with_flags(USER_ONE, "Sent", &mail("cm1 sent", "cm1-sent@example.test", ago(5)), ago(5), &["\\Seen"]);
    one.deliver(USER_ONE, "Archive", &mail("cm1 archived", "cm1-archived@example.test", ago(4)), ago(4));
    one.deliver(USER_ONE, "Junk", &mail("cm1 junk", "cm1-junk@example.test", ago(1)), ago(1));
    one.deliver(USER_ONE, "Trash", &mail("cm1 trash", "cm1-trash@example.test", ago(1)), ago(1));

    let device = Device::new(tag, &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(one, USER_ONE);
    let flags_before = flags_by_content(one, USER_ONE);
    let mut paths = Vec::new();
    let mut failures = Vec::new();
    let mut note = |path: &str, r: Result<(), String>| {
        if let Err(e) = r {
            failures.push(format!("{path}: {e}"));
        }
    };

    paths.push(("the account's connection test", one.mark()));
    note("the account's connection test", account.try_connect().await);

    paths.push(("a first sync", one.mark()));
    note("a first sync", account.try_sync().await);

    paths.push(("a later sync, with new mail", one.mark()));
    one.deliver(USER_ONE, "INBOX", &mail("cm1 new inbox", "cm1-new@example.test", ago(0)), ago(0));
    note("a later sync, with new mail", account.try_sync().await);

    paths.push(("a later sync, with nothing new", one.mark()));
    note("a later sync, with nothing new", account.try_sync().await);

    paths.push(("a new folder", one.mark()));
    one.add_mailbox(USER_ONE, "Projects", None, 7000);
    one.deliver(USER_ONE, "Projects", &mail("cm1 projects old", "cm1-p-old@example.test", ago(50)), ago(50));
    one.deliver(USER_ONE, "Projects", &mail("cm1 projects recent", "cm1-p-new@example.test", ago(6)), ago(6));
    note("a new folder", account.try_sync().await);

    paths.push(("a changed UIDVALIDITY", one.mark()));
    one.renumber(USER_ONE, "INBOX", 5000);
    note("a changed UIDVALIDITY", account.try_sync().await);

    EveryPath { servers, _device: device, persona, paths, flags_before, failures }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm1_every_path_of_the_engine_sends_only_the_listed_commands() {
    let run = every_path("cm1-commands").await;
    let outside: Vec<String> = run
        .commands_of()
        .into_iter()
        .filter(|(_, c)| !COMMANDS.contains(&c.name.as_str()))
        .map(|(path, c)| format!("  on {path}: {}", c.shown()))
        .collect();
    assert!(
        outside.is_empty(),
        "commands outside the closed list (CAPABILITY, LOGIN, LIST, EXAMINE, UID SEARCH, UID FETCH, NOOP, LOGOUT):\n{}",
        outside.join("\n")
    );
    run.assert_every_path_ran();
}

/// Whether a `UID FETCH` item is one the contract lists. The server offers no message id of its own.
fn listed_item(item: &str) -> bool {
    let up = item.to_ascii_uppercase();
    if let Some(rest) = up.strip_prefix("BODY.PEEK[") {
        // `BODY.PEEK[section]`, with a partial `<origin.count>` allowed after it.
        let Some(close) = rest.rfind(']') else { return false };
        let tail = &rest[close + 1..];
        return tail.is_empty()
            || (tail.starts_with('<')
                && tail.ends_with('>')
                && tail[1..tail.len() - 1].split('.').all(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())));
    }
    matches!(up.as_str(), "BODYSTRUCTURE" | "FLAGS" | "RFC822.SIZE" | "INTERNALDATE")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm1_uid_fetch_asks_only_for_the_listed_items() {
    let run = every_path("cm1-items").await;
    let cmds = run.commands_of();
    let fetches: Vec<&(&str, Command)> = cmds.iter().filter(|(_, c)| c.name == "UID FETCH").collect();
    let mut wrong = Vec::new();
    for (path, c) in &fetches {
        if c.args.len() != 2 {
            wrong.push(format!("  on {path}: a modifier or a missing item list: {}", c.shown()));
            continue;
        }
        for item in fetch_items(&c.args) {
            if !listed_item(&item) {
                wrong.push(format!("  on {path}: the item {item} in {}", c.shown()));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "UID FETCH items outside BODY.PEEK[…], BODYSTRUCTURE, FLAGS, RFC822.SIZE, INTERNALDATE:\n{}",
        wrong.join("\n")
    );
    // Not vacuous: bodies were asked for, by UID FETCH, on these paths.
    assert!(
        fetches.iter().any(|(_, c)| fetch_items(&c.args).iter().any(|i| i.to_ascii_uppercase().starts_with("BODY.PEEK["))),
        "no UID FETCH asked for a body by BODY.PEEK on any path:\n{}",
        show(&cmds.iter().map(|(_, c)| c.clone()).collect::<Vec<_>>())
    );
    run.assert_every_path_ran();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm1_every_mailbox_is_opened_with_examine() {
    let run = every_path("cm1-examine").await;
    let cmds = run.commands_of();
    let selects: Vec<String> = cmds
        .iter()
        .filter(|(_, c)| c.name == "SELECT")
        .map(|(p, c)| format!("  on {p}: {}", c.shown()))
        .collect();
    assert!(selects.is_empty(), "mailboxes opened with SELECT:\n{}", selects.join("\n"));
    assert!(cmds.iter().any(|(_, c)| c.name == "EXAMINE"), "no mailbox was opened with EXAMINE on any path");
    // Every command that reads a mailbox ran in one the server held read-only.
    let not_read_only: Vec<String> = cmds
        .iter()
        .filter(|(_, c)| matches!(c.name.as_str(), "UID SEARCH" | "UID FETCH" | "SEARCH" | "FETCH"))
        .filter(|(_, c)| !matches!(c.open, Some((_, true))))
        .map(|(p, c)| format!("  on {p}: {}", c.shown()))
        .collect();
    assert!(
        not_read_only.is_empty(),
        "commands that read a mailbox not opened with EXAMINE:\n{}",
        not_read_only.join("\n")
    );
    run.assert_every_path_ran();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm1_no_flag_changes_on_the_server() {
    let run = every_path("cm1-flags").await;
    let changes = run.servers.one.flag_changes();
    assert!(
        changes.is_empty(),
        "the server changed flags:\n{}",
        changes
            .iter()
            .map(|c| format!("  {} UID {}: {:?} -> {:?}, by {}", c.mailbox, c.uid, c.before, c.after, c.by))
            .collect::<Vec<_>>()
            .join("\n")
    );
    // The same, read from the server's mailboxes: every message there before the engine ran has the
    // flags it had (the unread one is still unread), wherever its UID went.
    let after = flags_by_content(&run.servers.one, USER_ONE);
    for (mb, raw, flags) in &run.flags_before {
        let now = after.iter().find(|(m, r, _)| m == mb && r == raw).map(|(_, _, f)| f);
        assert_eq!(
            now,
            Some(flags),
            "a message in {mb} changed on the server (flags, or gone): {}",
            String::from_utf8_lossy(raw).lines().find(|l| l.starts_with("Subject:")).unwrap_or("")
        );
    }
    // Not vacuous: the engine fetched mail the server holds unread.
    assert!(
        served_marker(&run.servers.one.served(), "cm1 unread inbox"),
        "the unread message was never fetched, so its flags hold nothing"
    );
    run.assert_every_path_ran();
}
