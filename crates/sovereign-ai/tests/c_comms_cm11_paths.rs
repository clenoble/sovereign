//! **C-COMMS CM11 — the closed list of paths by which mail reaches the model** (spec ch. 13, *Email,
//! read-only — contract (C-COMMS)*): « The paths: the assistant's tools that read mail, a closed
//! list in v0.0.14 (`search_messages`, `list_contacts`), called when the person's request is about
//! mail; a promoted message or attachment, which becomes an external document (ch. 04). No mail is
//! given as context to a turn that is not about mail. […] Mail arriving causes no model call and no
//! action. Nothing reads mail to a model by itself […]. The assistant does nothing to mail by
//! itself: an act on mail asked of it (promote, file, favourite, hide) goes through the action gate
//! (ch. 08). Its test lists the paths by a source scan and holds each. »
//!
//! The source scan, as LG1's (`sovereign-comms/tests/mail_gate_lg1_source.rs`) is for the network:
//! every place in this crate, the one that builds what the model reads, where mail is read or
//! written is listed below with what it is. A place not in the list fails the test until the list
//! is changed, by the test author, with the decision that allows it. Each path to the model in the
//! list is held by a behaviour (`src/orchestrator_c_comms_tests.rs`: tokenised, masked, fenced, the
//! sender's verdict said; a turn not about mail reads none).
//!
//! **The files read:** every `.rs` file under `crates/sovereign-ai/src/`. Test files are left out
//! (`*_tests.rs`, `tests.rs`, `*_harness.rs`, and what follows a `#[cfg(…test…)]` that opens a
//! `mod`), and so are line comments.
//!
//! **What reads mail:** the graph store's reads of messages, conversations and contacts (every
//! method of its trait that returns one), the mail surface's (`search_mail`, `mail_contacts`), and
//! the persona's mail store itself (`MailStore`, `message_text`, the mail module of
//! `sovereign-comms`). **What writes to mail:** the graph store's writes of messages, conversations
//! and contacts. A place is the file and the function the line is in (the last `fn` above it).
//!
//! **The list, as read on `main` at `2f2b0e1c` (2026-11-27) and decided for v0.0.14:**
//! - to the model: `tools.rs`, `execute_search_messages` (the tool `search_messages`) and
//!   `execute_list_contacts` (the tool `list_contacts`), the two tools the contract names;
//! - not to the model: the personal-data detection of a document, of the session log and of mail
//!   (contacts are what the detection matches a value against; its output is tokens), the seeding
//!   of sample data, and the workspace's counts (below);
//! - writes: the seeding of sample data only. No act on mail exists yet; the lot that builds one
//!   adds its place here with its gate's test.
//!
//! **Red today, for the contract's reason:** `orchestrator.rs`, `run_prepared_inner`, reads the
//! contacts (with their addresses) and the conversations (with their titles, which a sender writes)
//! for the intents `list_contacts` and `view_messages`, outside the two tools: unmasked, unfenced,
//! and not in the closed list.
//!
//! **The workspace's counts:** `llm/context.rs`, `gather_workspace_context_masked`, gives the model,
//! on every turn, the number of contacts and of unread conversations. The contract (v2.0.193):
//! « No mail is given as context to a turn that is not about mail (a count, such as the number of
//! unread conversations, is not mail: it carries nothing a sender chose). »
//!
//! **Every store method is classified:** a control reads `crates/sovereign-db/src/traits.rs` and
//! fails on any method whose name holds `message`, `conversation` or `contact` that is in neither
//! list below (as reads or as writes), so that a method added later fails until it is classified.
//!
//! **Its limits:** it reads names. Mail read under another name (a helper of another crate that
//! returns message bodies, a re-export under an alias) is not seen, nor is mail the shell pastes
//! into what the person asks. A function nested in another is taken for the place of the lines
//! below it. The mail surface's method names are those `sovereign-comms` names (`mail_for_model`).
//!
//! No seam: it compiles today. Written before the code, by another author than the implementer; the
//! implementer does not edit this file. A test that looks wrong is reported, not worked around.

use std::path::{Path, PathBuf};

/// What a listed place does with mail.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Use {
    /// A path to the model: the tool the contract names.
    ToTheModel(&'static str),
    /// Read, never given to the model, and why.
    NotToTheModel(&'static str),
}

/// A listed place: the file (relative to `src/`, `/`-separated; a trailing `/` stands for every
/// file under that folder), the function, and its use.
const READS: &[(&str, &str, Use)] = &[
    ("tools.rs", "execute_search_messages", Use::ToTheModel("search_messages")),
    ("tools.rs", "execute_list_contacts", Use::ToTheModel("list_contacts")),
    (
        "llm/context.rs",
        "gather_workspace_context_masked",
        Use::NotToTheModel("a count, such as the number of unread conversations, is not mail: it carries nothing a sender chose (the contract, v2.0.193)"),
    ),
    (
        "orchestrator.rs",
        "try_tokenize",
        Use::NotToTheModel("the session log's personal-data detection: the contacts are what a value is matched against"),
    ),
    (
        "docs_host.rs",
        "ingest",
        Use::NotToTheModel("a document's personal-data detection: the contacts are what a value is matched against"),
    ),
    (
        "pii/",
        "tokenise",
        Use::NotToTheModel("mail's personal-data detection: the contacts are what a value is matched against"),
    ),
    ("seed.rs", "seed_if_empty", Use::NotToTheModel("whether the sample data is seeded")),
];

const WRITES: &[(&str, &str, &str)] = &[("seed.rs", "seed_if_empty", "the sample data")];

/// The tools the contract names, in v0.0.14.
const THE_CLOSED_LIST: &[&str] = &["search_messages", "list_contacts"];

const READS_MAIL: &[&str] = &[
    ".get_contact(",
    ".list_contacts(",
    ".list_contacts_including_deleted(",
    ".find_contact_by_address(",
    ".get_message(",
    ".list_messages(",
    ".list_all_messages(",
    ".list_messages_in_time_range(",
    ".list_messages_including_deleted(",
    ".search_messages(",
    ".search_messages_by_token_hashes(",
    ".find_message_by_external_id(",
    ".get_conversation(",
    ".list_conversations(",
    ".list_conversations_including_deleted(",
    ".search_mail(",
    ".mail_contacts(",
    "MailStore",
    "message_text(",
    "sovereign_comms::mail::",
];

const WRITES_MAIL: &[&str] = &[
    ".create_message(",
    ".create_message_with_id(",
    ".update_message_read_status(",
    ".delete_message(",
    ".update_message_body(",
    ".update_message_pii_fields(",
    ".set_message_encryption(",
    ".create_conversation(",
    ".create_conversation_with_id(",
    ".update_conversation_unread(",
    ".update_conversation_last_message_at(",
    ".update_conversation_title(",
    ".delete_conversation(",
    ".link_conversation_to_thread(",
    ".create_contact(",
    ".create_contact_with_id(",
    ".update_contact(",
    ".update_contact_pii_fields(",
    ".delete_contact(",
    ".soft_delete_contact(",
    ".add_contact_address(",
    ".remove_contact_address(",
    ".set_contact_name_encryption(",
    ".set_contact_notes_encryption(",
    ".set_contact_addresses_encryption(",
    ".set_conversation_title_encryption(",
];

fn src() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// The non-test code of a file: what precedes a `#[cfg(…test…)]` that opens a `mod`, without line
/// comments.
fn non_test_code(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut end = lines.len();
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim();
        if t.starts_with("#[cfg(") && t.contains("test") {
            let next = lines[i + 1..].iter().map(|n| n.trim()).find(|n| !n.is_empty() && !n.starts_with("#["));
            if next.is_some_and(|n| n.starts_with("mod ") || n.starts_with("pub mod ") || n.starts_with("pub(crate) mod ")) {
                end = i;
                break;
            }
        }
    }
    lines[..end]
        .iter()
        .map(|l| match l.find("//") {
            Some(i) => l[..i].to_string(),
            None => l.to_string(),
        })
        .collect()
}

/// Every non-test `.rs` file under `dir`, with its path relative to `src/`.
fn sources(dir: &Path, root: &Path) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else { return out };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(sources(&p, root));
        } else if p.extension().is_some_and(|x| x == "rs") {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            if name.ends_with("_tests.rs") || name == "tests.rs" || name.ends_with("_harness.rs") {
                continue;
            }
            let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            let text = std::fs::read_to_string(&p).unwrap_or_default();
            out.push((rel, non_test_code(&text)));
        }
    }
    out
}

/// The function a line is in: the last `fn <name>` at or above it.
fn function_of(lines: &[String], at: usize) -> String {
    for l in lines[..=at].iter().rev() {
        if let Some(i) = l.find("fn ") {
            let before_ok = i == 0 || !l.as_bytes()[i - 1].is_ascii_alphanumeric() && l.as_bytes()[i - 1] != b'_';
            let name: String = l[i + 3..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            if before_ok && !name.is_empty() {
                return name;
            }
        }
    }
    String::new()
}

fn listed(file: &str, f: &str, entry_file: &str, entry_fn: &str) -> bool {
    let file_ok = if entry_file.ends_with('/') { file.starts_with(entry_file) } else { file == entry_file };
    file_ok && f == entry_fn
}

/// Every place where a line of the crate's code holds one of `patterns`: (file, function, line
/// number, the line).
fn places(patterns: &[&str]) -> Vec<(String, String, usize, String)> {
    let root = src();
    let mut out = Vec::new();
    for (file, lines) in sources(&root, &root) {
        for (n, line) in lines.iter().enumerate() {
            if patterns.iter().any(|p| line.contains(p)) {
                out.push((file.clone(), function_of(&lines, n), n + 1, line.trim().to_string()));
            }
        }
    }
    out
}

#[test]
fn cm11_the_control_the_scan_reads_the_crate_and_finds_the_two_tools() {
    let root = src();
    let read = sources(&root, &root);
    assert!(read.len() > 30, "the control: the crate's sources are read ({} files)", read.len());
    assert!(read.iter().any(|(f, _)| f == "tools.rs"), "the control: tools.rs is read");
    let found = places(READS_MAIL);
    for tool in THE_CLOSED_LIST {
        assert!(
            found.iter().any(|(file, f, _, _)| READS
                .iter()
                .any(|(ef, efn, u)| *u == Use::ToTheModel(tool) && listed(file, f, ef, efn))),
            "the control: the tool {tool} reads mail where the list says it does"
        );
    }
}

#[test]
fn cm11_the_list_holds_no_path_to_the_model_but_the_contracts_tools() {
    for (file, f, u) in READS {
        if let Use::ToTheModel(tool) = u {
            assert!(THE_CLOSED_LIST.contains(tool), "{file}, {f}: {tool} is not one of the contract's tools");
        }
    }
}

#[test]
fn cm11_mail_is_read_only_in_the_places_listed() {
    let mut not_listed = Vec::new();
    for (file, f, n, line) in places(READS_MAIL) {
        if !READS.iter().any(|(ef, efn, _)| listed(&file, &f, ef, efn)) {
            not_listed.push(format!("src/{file}:{n}, in {f}: {line}"));
        }
    }
    assert!(
        not_listed.is_empty(),
        "mail is read where the closed list does not say ({} places):\n{}",
        not_listed.len(),
        not_listed.join("\n")
    );
}

#[test]
fn cm11_the_assistant_writes_to_mail_nowhere_but_the_places_listed() {
    let mut not_listed = Vec::new();
    for (file, f, n, line) in places(WRITES_MAIL) {
        if !WRITES.iter().any(|(ef, efn, _)| listed(&file, &f, ef, efn)) {
            not_listed.push(format!("src/{file}:{n}, in {f}: {line}"));
        }
    }
    assert!(
        not_listed.is_empty(),
        "the assistant's crate writes to mail where no act's gate is listed ({} places):\n{}",
        not_listed.len(),
        not_listed.join("\n")
    );
}

/// The store's methods (in `crates/sovereign-db/src/traits.rs`) whose name holds `message`,
/// `conversation` or `contact`.
fn store_methods_on_mail() -> Vec<String> {
    let traits = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("sovereign-db").join("src").join("traits.rs");
    let text = std::fs::read_to_string(&traits).expect("the store's trait is read");
    let mut out = Vec::new();
    for line in text.lines() {
        let Some(i) = line.find("fn ") else { continue };
        if i > 0 && (line.as_bytes()[i - 1].is_ascii_alphanumeric() || line.as_bytes()[i - 1] == b'_') {
            continue;
        }
        let name: String = line[i + 3..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        if ["message", "conversation", "contact"].iter().any(|w| name.contains(w)) && !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

#[test]
fn cm11_every_store_method_on_messages_conversations_or_contacts_is_classified() {
    let methods = store_methods_on_mail();
    assert!(methods.len() > 20, "the control: the store's methods on mail are read ({} found)", methods.len());
    let classified = |m: &str| {
        let call = format!(".{m}(");
        READS_MAIL.contains(&call.as_str()) || WRITES_MAIL.contains(&call.as_str())
    };
    let missing: Vec<&String> = methods.iter().filter(|m| !classified(m)).collect();
    assert!(
        missing.is_empty(),
        "store methods on messages, conversations or contacts are in neither list (reads nor writes): {missing:?}"
    );
}
