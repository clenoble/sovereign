//! **C-SEND SN10 — The assistant drafts in its own window, never in the compose window** (spec ch. 13,
//! *Email, sending — contract (C-SEND)*, v2.0.277): « It has no tool that opens, fills or sends a
//! message, and no action of the gate is given to it for sending. » The threat model: « The
//! assistant reads what she shows it; it never writes, fills or sends a message. » The Chat's copy
//! (« a Chat reply can be copied » by each hand) is the shell's round.
//!
//! Held three ways:
//! - **its tools** (`tools::all_tools`, and the log's diagnosis tool where it is built): none whose
//!   name or description opens, fills or sends a message;
//! - **the actions it can run** (the orchestrator's lists of handled actions, read in its source,
//!   `HANDLED_ACTIONS` and `P2P_HANDLED_ACTIONS`): none of them sends, composes, replies or drafts a
//!   message;
//! - **what of the mail crate it reaches** (a source scan of `crates/sovereign-ai/src/`, test files
//!   left out): only `sovereign_comms::mail_for_model` (what its mail tools read) and
//!   `sovereign_comms::pii_hook` (the ingest it gives the engine), a closed list. So neither the
//!   network gate (`sovereign_comms::gate`, its `SendMail` purpose), nor the engine (`channels`,
//!   `mail`, its send), nor the sending library is given to it.
//!
//! **How the test reads « opens, fills or sends a message »:** a name that holds a word of sending
//! (`send`, `compose`, `draft`, `reply`, `forward`, `outgoing`, `smtp`, `submit`), or a word of writing
//! (`open`, `fill`, `write`, `new`, `create`) beside a word of a message (`message`, `mail`, `email`);
//! a description that holds a word of sending. Its control holds that the rule finds such names and
//! leaves the reading tools alone (`search_messages`, `list_contacts`).
//!
//! **Its limits:** it reads names. A tool or an action that sends under another name, or a way to
//! the engine through another crate, is not seen; the shell's round holds that no host gives the
//! assistant the engine.
//!
//! No seam: it compiles today, and it is green today because no such tool, action or path exists;
//! it holds that none is added. Written before the code, by another author than the implementer; the
//! implementer does not edit this file. A test that looks wrong is reported, not worked around.

use std::path::{Path, PathBuf};

const SENDING: &[&str] = &["send", "compose", "draft", "reply", "forward", "outgoing", "smtp", "submit"];
const WRITING: &[&str] = &["open", "fill", "write", "new", "create"];
const MESSAGE: &[&str] = &["message", "mail"];

/// Whether a tool's or an action's name opens, fills or sends a message.
fn name_writes_a_message(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    SENDING.iter().any(|w| n.contains(w)) || (WRITING.iter().any(|w| n.contains(w)) && MESSAGE.iter().any(|w| n.contains(w)))
}

/// The words of a description that say a tool sends, composes, drafts or replies (« sender » is
/// not one: a tool may search by sender).
const SENDING_WORDS: &[&str] = &[
    "send", "sends", "sending", "compose", "composes", "composing", "draft", "drafts", "drafting", "reply", "replies",
    "replying", "forward", "forwards", "forwarding", "submit", "submits", "smtp",
];

/// Whether a description says the tool sends, composes, drafts or replies.
fn description_writes_a_message(description: &str) -> bool {
    let d = description.to_ascii_lowercase();
    d.split(|c: char| !c.is_ascii_alphanumeric()).any(|word| SENDING_WORDS.contains(&word))
}

#[test]
fn sn10_the_rule_finds_a_tool_that_writes_a_message_and_leaves_the_reading_tools() {
    for name in ["send_email", "compose_message", "reply_to_message", "draft_mail", "open_compose", "fill_message", "create_email", "forward_message", "new_mail"] {
        assert!(name_writes_a_message(name), "the control: {name} is not found");
    }
    for name in ["search_messages", "list_contacts", "view_messages", "open_inbox", "search_documents", "create_document"] {
        assert!(!name_writes_a_message(name), "the control: {name} is taken for a tool that writes a message");
    }
    assert!(description_writes_a_message("Sends an email to a contact."));
    assert!(!description_writes_a_message("Search conversation messages by keyword."));
    assert!(!description_writes_a_message("Search messages by their sender."));
}

/// SN10: « It has no tool that opens, fills or sends a message. »
#[test]
fn sn10_the_assistants_tools_hold_none_that_opens_fills_or_sends_a_message() {
    let tools: Vec<_> = sovereign_ai::tools::all_tools().collect();
    assert!(tools.iter().any(|t| t.name == "search_messages"), "the control: the assistant's tools are read (search_messages is found)");
    let mut found: Vec<String> = tools
        .iter()
        .filter(|t| name_writes_a_message(t.name) || description_writes_a_message(t.description))
        .map(|t| format!("{}: {}", t.name, t.description))
        .collect();
    #[cfg(feature = "encrypted-log")]
    {
        let (name, description) = (sovereign_ai::log_diagnosis::DIAGNOSIS_TOOL, sovereign_ai::log_diagnosis::DIAGNOSIS_TOOL_DESCRIPTION);
        if name_writes_a_message(name) || description_writes_a_message(description) {
            found.push(format!("{name}: {description}"));
        }
    }
    found.sort();
    assert!(found.is_empty(), "SN10: the assistant has a tool that opens, fills or sends a message:\n{}", found.join("\n"));
}

fn src() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// The quoted names of the constant list `name` in `text` (`const NAME: &[&str] = &[ … ];`).
fn listed(text: &str, name: &str) -> Vec<String> {
    let start = text.find(&format!("const {name}: &[&str] = &[")).unwrap_or_else(|| panic!("the list {name} is not found"));
    let body = &text[start..];
    let end = body.find("];").expect("the list ends");
    let mut out = Vec::new();
    for line in body[..end].lines() {
        let code = line.split("//").next().unwrap_or("");
        let mut rest = code;
        while let Some(a) = rest.find('"') {
            let Some(b) = rest[a + 1..].find('"') else { break };
            out.push(rest[a + 1..a + 1 + b].to_string());
            rest = &rest[a + 2 + b..];
        }
    }
    out
}

/// SN10: « no action of the gate is given to it for sending »: of the actions the assistant can
/// run, none sends, composes, replies or drafts a message.
#[test]
fn sn10_the_actions_the_assistant_can_run_hold_none_that_writes_a_message() {
    let text = std::fs::read_to_string(src().join("orchestrator.rs")).expect("orchestrator.rs is read");
    let mut actions = listed(&text, "HANDLED_ACTIONS");
    actions.extend(listed(&text, "P2P_HANDLED_ACTIONS"));
    assert!(actions.iter().any(|a| a == "view_messages"), "the control: the handled actions are read (view_messages is found): {actions:?}");
    let found: Vec<&String> = actions.iter().filter(|a| name_writes_a_message(a)).collect();
    assert!(found.is_empty(), "SN10: the assistant can run an action that writes a message: {found:?}");
}

/// The modules of the mail crate the assistant may name: what its mail tools read, and the ingest.
const MAIL_CRATE_ALLOWED: &[&str] = &["sovereign_comms::mail_for_model", "sovereign_comms::pii_hook"];

/// Every `.rs` file under `dir`, test files left out, with its non-test code.
fn sources(dir: &Path) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else { return out };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(sources(&p));
        } else if p.extension().is_some_and(|x| x == "rs") {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            if name.ends_with("_tests.rs") || name == "tests.rs" || name.ends_with("_harness.rs") {
                continue;
            }
            let text = std::fs::read_to_string(&p).unwrap_or_default();
            out.push((p, non_test_code(&text)));
        }
    }
    out
}

/// The code of a file without line comments, and without what follows a `#[cfg(…test…)]` that opens
/// a `mod`.
fn non_test_code(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut end = lines.len();
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim();
        if t.starts_with("#[cfg(") && t.contains("test") {
            let next = lines[i + 1..].iter().find(|n| !n.trim().is_empty() && !n.trim().starts_with("#["));
            if next.is_some_and(|n| n.trim_start().starts_with("mod ") || n.trim_start().starts_with("pub mod ") || n.trim_start().starts_with("pub(crate) mod ")) {
                end = i;
                break;
            }
        }
    }
    lines[..end].iter().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n")
}

/// SN10: the assistant reaches the mail crate only through what its mail tools read and the
/// ingest; nothing of the gate, the engine or the sending library.
#[test]
fn sn10_the_assistant_reaches_nothing_of_the_mail_crate_but_what_its_tools_read_and_the_ingest() {
    let files = sources(&src());
    assert!(files.len() > 20, "the control: the assistant's sources are read ({} files)", files.len());
    assert!(
        files.iter().any(|(_, code)| code.contains("sovereign_comms::mail_for_model")),
        "the control: the assistant's use of the mail crate is seen"
    );
    let mut found = Vec::new();
    for (p, code) in &files {
        for (n, line) in code.lines().enumerate() {
            let mut rest = line;
            while let Some(at) = rest.find("sovereign_comms") {
                let path: String = rest[at..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == ':').collect();
                let allowed = MAIL_CRATE_ALLOWED.iter().any(|a| path.starts_with(a));
                if !allowed {
                    found.push(format!("{}:{}: {}", p.strip_prefix(src()).unwrap_or(p).display(), n + 1, line.trim()));
                }
                rest = &rest[at + "sovereign_comms".len()..];
            }
            for name in ["SendMail", "EmailChannel", "OutgoingMail", "OutgoingMessage", "SendFailure", "lettre"] {
                if line.contains(name) {
                    found.push(format!("{}:{}: {}", p.strip_prefix(src()).unwrap_or(p).display(), n + 1, line.trim()));
                }
            }
        }
    }
    found.sort();
    found.dedup();
    assert!(found.is_empty(), "SN10: the assistant reaches the mail crate beyond what its tools read and the ingest:\n{}", found.join("\n"));
}
