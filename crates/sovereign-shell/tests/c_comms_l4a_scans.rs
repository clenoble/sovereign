//! **C-COMMS in the native shell, step L4a: the source scans** (spec ch. 13, *Email, read-only —
//! contract (C-COMMS)*; plan `v0.0.14-scope.md`, « L4 in steps, for the chain », step 1). The
//! behaviours of the same step are in `crates/sovereign-shell/src/c_comms_l4a_tests.rs`. These run in
//! the release gate's step 4 (`cargo test --workspace`, `scripts/prepublish.sh`, `_prepublish.bat`),
//! as every test of this crate does.
//!
//! **CM11 beyond one crate** — « Mail reaches the model only when the person asks about mail, masked
//! and fenced. […] The paths: the assistant's tools that read mail, a closed list in v0.0.14
//! (`search_messages`, `list_contacts`) […] Its test lists the paths by a source scan and holds
//! each. » The scan of the assistant's crate is `crates/sovereign-ai/tests/c_comms_cm11_paths.rs`; it
//! sees only that crate. Here, the same kind of scan over the shell, the host that will draw mail:
//! - every place of the shell's code where mail is read is listed, with what it does; a place not in
//!   the list fails until a test author adds it, with the decision that allows it;
//! - no listed place hands anything to a model: no place that reads mail holds a way into a model
//!   (the assistant's entry points, the chat's composer, a model given to a skill);
//! - the shell hands mail to the assistant by one way only, `Orchestrator::set_mail_source`, whose
//!   source the assistant's two mail tools read (held in `sovereign-ai`, masked and fenced).
//!
//!   **The crates the shell links that could call a model:** `sovereign-ai` (its scan, above) and
//!   `sovereign-skills`, whose model access (`SkillLlmAccess`) reaches only what its store access
//!   (`SkillDbAccess`) offers; a control below holds that it offers no mail. The other crates the shell
//!   links (`sovereign-docs`, `sovereign-editor`, `sovereign-p2p`, `sovereign-db`, `sovereign-core`,
//!   `sovereign-crypto`, `sovereign-comms`) call no model (read in their `Cargo.toml` and sources,
//!   2026-11-27: none depends on `sovereign-ai` or a model runtime).
//!
//! **The host** (the contract's status line: « no host constructs the engine or gives the assistant a
//! mail source »; ch. 02, *Network egress*, LG: « mail leaves and arrives only through it »):
//! - every unlock that installs the document service installs the mail host too;
//! - an orchestrator the shell builds later (its two lazy build sites) is given the mail source;
//! - the shell constructs the mail engine only with the gate and the persona's mail store, and opens
//!   no mail connection of its own.
//!
//! **CM23** — « One switch turns fetching and the account form on; compose and send stay compiled off
//! and unreachable (through v0.0.13 one constant gated all four). Whether the sending library stays
//! linked is read at the build. The release check holds that the sending library is at a version
//! without the known advisories (0.11.24 or later), or is not linked at all. The release gate checks
//! that reading is on because the release decided it, and that sending is off »:
//! - compose and send are compiled off: absent from the shell's code, or under a `cfg` that no build
//!   of the shell turns on;
//! - the sending library (`lettre`) is not in `Cargo.lock`, or every version of it there is 0.11.24 or
//!   later.
//!   « The release gate checks that reading is on because the release decided it » is **not held
//!   here**: the contract does not say where the release's decision is read from, so a test cannot
//!   tell a decision from a value (reported to the contract's author).
//!
//! **The files read:** every `.rs` file under `crates/sovereign-shell/src/`, less the test files: a
//! name ending in `_tests.rs`, `tests.rs`, any file declared as a module under `#[cfg(test)]`, and what
//! follows a `#[cfg(…test…)]` that opens a `mod`. Line and block comments are left out, and so is the
//! text of string and character literals (an address in a label is not code), except where a `cfg`
//! attribute's feature name is read.
//!
//! **What reads mail:** the graph store's reads of messages, conversations and contacts (the methods
//! the assistant's scan names), the mail surface's (`search_mail`, `mail_contacts`, `MailForModel`),
//! the persona's mail store and engine (`MailStore`, `sovereign_comms::mail::`, `EmailChannel`, the
//! shell's `sync_email`), and a message's original or a too-large line (`.original(`, `.too_large(`).
//! A place is the file and the function the line is in (the last `fn` above it).
//!
//! **What reaches a model:** the assistant's entry points the shell can call (`handle_chat`,
//! `handle_query`, `dispatch_chat`, `generate`, `assess_reliability`, `audit_document_change`,
//! `audit_change`, `consolidate_memory`, `idle_suggest`), the chat's composer (`.input.event(`,
//! `.input.key(`), and a model given to a skill (`SkillLlmAccess`, `llm: Some(`).
//!
//! **The list, as read on `main` at `41323b8a` (2026-11-27), and the host's place:** below
//! (`READS`). The host's code lives in `src/mail_host.rs` (a seam): every place there is the host's,
//! and that file holds no way into a model at all.
//!
//! **The seams this file names:**
//!
//! | Seam | What | Guarantee |
//! |---|---|---|
//! | `src/mail_host.rs` | the mail host's code: it opens the persona's mail store and accounts, constructs the engine through the gate, hands the store to the assistant | CM11 (the host reads mail and calls no model), the host |
//! | `App::install_mail_host` | called by every function that calls `install_document_service` | the host, at every unlock |
//! | `Orchestrator::set_mail_source` | called in every function holding `Orchestrator::new(`, or in a function of the shell it calls | the host, for an orchestrator built later |
//!
//! **Readings chosen** (reported with the tests):
//! - « Compiled off » is read as: no line of the shell's code that names compose or send (`compose_form`,
//!   `ComposeForm`, `open_compose`, `compose_send`, `handle_compose_click`, the `Compose` of the window
//!   on top, `OutgoingMessage`, `send_email`, `send_message(`, `SmtpTransport`, `lettre`) is compiled.
//!   A line is not compiled when it, or an item, statement or block that holds it, carries
//!   `#[cfg(feature = "F")]` (or its file `#![cfg(feature = "F")]`, or its module's declaration), where
//!   `F` is a feature of the shell's own `Cargo.toml`, not in `default`, and named by no build or
//!   release script (`*.bat` at the root, `scripts/*.sh`, `scripts/*.ps1`). Removing the code is the
//!   other way, and holds as well.
//! - « Unreachable » follows from « compiled off »: nothing compiled names them.
//! - The sending library is `lettre`, the one the dormant engine linked through v0.0.13.
//! - The host's later build sites: the two functions of `app.rs` that build an orchestrator lazily
//!   (`Orchestrator::new(`), where the document service is handed today through
//!   `wire_new_orchestrator` (whose signature the C-AREA walk's tests call, so the source is handed
//!   beside it, or by a function of the shell the site calls).
//!
//! **Its limits:** it reads names. Mail read under another name (a field of a panel that holds a
//! message's text, a helper of another crate that returns one) is not seen, and a function's callers
//! are not followed: a function that receives the inbox's text from another and hands it to a model
//! is seen only if it reads mail itself. A function nested in another is taken for the place of the
//! lines below it. The `cfg` reading is by lines and braces, not by Rust's parser.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

// ======================================================================= reading the shell's code

fn shell() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn root() -> PathBuf {
    shell().parent().unwrap().parent().unwrap().to_path_buf()
}

/// One file of the shell's code, as read.
struct Source {
    /// Relative to `src/`, `/`-separated.
    rel: String,
    /// Each line without comments, string literals kept (for `cfg` feature names).
    kept: Vec<String>,
    /// Each line without comments and without the text of string and character literals.
    code: Vec<String>,
}

/// Lines without comments: `kept` keeps literals, `code` blanks their text. Strings may span lines.
fn strip(text: &str) -> (Vec<String>, Vec<String>) {
    let mut kept_all = Vec::new();
    let mut code_all = Vec::new();
    let mut in_str = false; // inside "…" (or a raw string, with `raw` hashes)
    let mut raw: Option<usize> = None;
    let mut in_block = 0usize;
    for line in text.lines() {
        let chars: Vec<char> = line.chars().collect();
        let mut kept = String::new();
        let mut code = String::new();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            let next = chars.get(i + 1).copied();
            if in_block > 0 {
                if c == '*' && next == Some('/') {
                    in_block -= 1;
                    i += 2;
                } else if c == '/' && next == Some('*') {
                    in_block += 1;
                    i += 2;
                } else {
                    i += 1;
                }
                continue;
            }
            if in_str {
                if let Some(h) = raw {
                    if c == '"' {
                        let closes = (0..h).all(|k| chars.get(i + 1 + k) == Some(&'#'));
                        if closes {
                            kept.push('"');
                            code.push('"');
                            for _ in 0..h {
                                kept.push('#');
                                code.push('#');
                            }
                            i += 1 + h;
                            in_str = false;
                            raw = None;
                            continue;
                        }
                    }
                    kept.push(c);
                    code.push(' ');
                    i += 1;
                    continue;
                }
                if c == '\\' {
                    kept.push(c);
                    code.push(' ');
                    if let Some(n) = next {
                        kept.push(n);
                        code.push(' ');
                    }
                    i += 2;
                    continue;
                }
                if c == '"' {
                    kept.push('"');
                    code.push('"');
                    in_str = false;
                    i += 1;
                    continue;
                }
                kept.push(c);
                code.push(' ');
                i += 1;
                continue;
            }
            if c == '/' && next == Some('/') {
                break;
            }
            if c == '/' && next == Some('*') {
                in_block += 1;
                i += 2;
                continue;
            }
            // A raw string: r"…", r#"…"#, br"…".
            let ident = |k: usize| chars[k].is_alphanumeric() || chars[k] == '_';
            let starts_raw = i == 0 || !ident(i - 1) || (chars[i - 1] == 'b' && (i == 1 || !ident(i - 2)));
            if c == 'r' && (next == Some('"') || next == Some('#')) && starts_raw {
                let mut h = 0;
                while chars.get(i + 1 + h) == Some(&'#') {
                    h += 1;
                }
                if chars.get(i + 1 + h) == Some(&'"') {
                    for k in 0..(2 + h) {
                        kept.push(chars[i + k]);
                        code.push(chars[i + k]);
                    }
                    i += 2 + h;
                    in_str = true;
                    raw = Some(h);
                    continue;
                }
            }
            if c == '"' {
                kept.push('"');
                code.push('"');
                in_str = true;
                i += 1;
                continue;
            }
            // A character literal ('x', '\n', '\u{…}', '{'); a lifetime ('a) is left as it is.
            if c == '\'' {
                let lit_end = if next == Some('\\') {
                    chars[i + 2..].iter().position(|x| *x == '\'').map(|p| i + 2 + p)
                } else if chars.get(i + 2) == Some(&'\'') {
                    Some(i + 2)
                } else {
                    None
                };
                if let Some(e) = lit_end {
                    for k in i..=e {
                        kept.push(chars[k]);
                    }
                    code.push('\'');
                    for _ in i + 1..e {
                        code.push(' ');
                    }
                    code.push('\'');
                    i = e + 1;
                    continue;
                }
            }
            kept.push(c);
            code.push(c);
            i += 1;
        }
        kept_all.push(kept);
        code_all.push(code);
    }
    (kept_all, code_all)
}

/// The files declared as modules under `#[cfg(test)]` in `text` (their file names).
fn test_modules(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if *l != "#[cfg(test)]" {
            continue;
        }
        let mut path = None;
        for n in &lines[i + 1..] {
            if n.is_empty() || n.starts_with("//") {
                continue;
            }
            if let Some(p) = n.strip_prefix("#[path = \"").and_then(|r| r.strip_suffix("\"]")) {
                path = Some(p.to_string());
                continue;
            }
            if n.starts_with("#[") {
                continue;
            }
            let decl = n.strip_prefix("pub(crate) ").or_else(|| n.strip_prefix("pub ")).unwrap_or(n);
            if let Some(name) = decl.strip_prefix("mod ").and_then(|r| r.strip_suffix(';')) {
                out.push(path.clone().unwrap_or(format!("{name}.rs")));
            }
            break;
        }
    }
    out
}

/// Every non-test `.rs` file of the shell, read.
fn sources() -> Vec<Source> {
    let src = shell().join("src");
    let mut files = Vec::new();
    collect(&src, &mut files);
    let mut test_files: BTreeSet<String> = BTreeSet::new();
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap_or_default();
        for m in test_modules(&text) {
            test_files.insert(Path::new(&m).file_name().unwrap().to_string_lossy().into_owned());
        }
    }
    let mut out = Vec::new();
    for f in files {
        let name = f.file_name().unwrap().to_string_lossy().into_owned();
        if name.ends_with("_tests.rs") || name == "tests.rs" || test_files.contains(&name) {
            continue;
        }
        let rel = f.strip_prefix(&src).unwrap().to_string_lossy().replace('\\', "/");
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        let (kept, code) = strip(&text);
        let end = test_mod_start(&kept).unwrap_or(kept.len());
        out.push(Source { rel, kept: kept[..end].to_vec(), code: code[..end].to_vec() });
    }
    out
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Where a `#[cfg(…test…)]` that opens an inline `mod` starts.
fn test_mod_start(lines: &[String]) -> Option<usize> {
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim();
        if t.starts_with("#[cfg(") && t.contains("test") {
            let next = lines[i + 1..].iter().map(|n| n.trim()).find(|n| !n.is_empty() && !n.starts_with("#["));
            if next.is_some_and(|n| (n.starts_with("mod ") || n.starts_with("pub mod ") || n.starts_with("pub(crate) mod ")) && n.ends_with('{')) {
                return Some(i);
            }
        }
    }
    None
}

/// The function a line is in: the last `fn <name>` at or above it.
fn function_of(lines: &[String], at: usize) -> String {
    for l in lines[..=at].iter().rev() {
        let mut from = 0;
        let mut found = None;
        while let Some(o) = l[from..].find("fn ") {
            let i = from + o;
            let before_ok = i == 0 || !(l.as_bytes()[i - 1].is_ascii_alphanumeric() || l.as_bytes()[i - 1] == b'_');
            let name: String = l[i + 3..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            if before_ok && !name.is_empty() {
                found = Some(name);
            }
            from = i + 3;
        }
        if let Some(n) = found {
            return n;
        }
    }
    String::new()
}

/// The lines of every function `name` in `s`: from its `fn` line to the brace that closes its body.
fn body_of<'a>(s: &'a Source, name: &str) -> Vec<&'a String> {
    let mut out = Vec::new();
    let mut n = 0;
    while n < s.code.len() {
        let l = &s.code[n];
        let opens_it = l.find(&format!("fn {name}")).is_some_and(|i| {
            let before_ok = i == 0 || !(l.as_bytes()[i - 1].is_ascii_alphanumeric() || l.as_bytes()[i - 1] == b'_');
            let after = l[i + 3 + name.len()..].chars().next();
            before_ok && !after.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
        });
        if !opens_it {
            n += 1;
            continue;
        }
        let mut depth = 0i32;
        let mut opened = false;
        while n < s.code.len() {
            let l = &s.code[n];
            out.push(l);
            for c in l.chars() {
                if c == '{' {
                    depth += 1;
                    opened = true;
                } else if c == '}' {
                    depth -= 1;
                }
            }
            n += 1;
            if opened && depth <= 0 || !opened && l.trim_end().ends_with(';') {
                break;
            }
        }
    }
    out
}

/// Every place of the shell's code where a line holds one of `patterns`: (file, function, line
/// number, the line).
fn places(srcs: &[Source], patterns: &[&str]) -> Vec<(String, String, usize, String)> {
    let mut out = Vec::new();
    for s in srcs {
        for (n, line) in s.code.iter().enumerate() {
            if patterns.iter().any(|p| line.contains(p)) {
                out.push((s.rel.clone(), function_of(&s.code, n), n + 1, line.trim().to_string()));
            }
        }
    }
    out
}

// ======================================================================= CM11 beyond one crate

/// What a listed place does with mail; every one of them gives none to a model.
#[derive(Clone, Copy, Debug)]
struct NotToTheModel(#[allow(dead_code)] &'static str);

/// The host's file: every place in it is the host's.
const HOST_FILE: &str = "mail_host.rs";

/// The listed places: file (relative to `src/`), function, and why it is not a way to the model.
const READS: &[(&str, &str, NotToTheModel)] = &[
    (
        "app.rs",
        "new",
        NotToTheModel("the taskbar's contacts, drawn from the store's contact rows; nothing is given to a model"),
    ),
    (
        "app.rs",
        "comms_form_sync",
        NotToTheModel("the dormant mail sync of v0.0.13 (`sync_email`), behind the switch; its result is a count shown in the form"),
    ),
    (
        "app.rs",
        "load_workspace_now",
        NotToTheModel("the taskbar's contacts, drawn from the store's contact rows at each load; nothing is given to a model"),
    ),
    ("panels.rs", "load_inbox", NotToTheModel("the inbox window's rows, drawn; nothing is given to a model")),
    (
        "panels.rs",
        "previous_value_label",
        NotToTheModel("a synced item's name in the previous values' window, drawn"),
    ),
    ("comms.rs", "", NotToTheModel("the import of the dormant mail engine, at the file's head")),
    (
        "comms.rs",
        "sync_email",
        NotToTheModel("the dormant mail engine's fetch into the store; it returns counts"),
    ),
    ("comms.rs", "send_email", NotToTheModel("the dormant compose's send, which CM23 compiles off")),
];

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
    "MailForModel",
    "MailStore",
    "sovereign_comms::mail::",
    "EmailChannel",
    "sync_email(",
    ".original(",
    ".too_large(",
];

const REACHES_A_MODEL: &[&str] = &[
    "handle_chat(",
    "handle_query(",
    "dispatch_chat(",
    ".generate(",
    "assess_reliability(",
    "audit_document_change(",
    "audit_change(",
    "consolidate_memory(",
    "idle_suggest(",
    ".input.event(",
    ".input.key(",
    "SkillLlmAccess",
    "llm: Some(",
];

fn listed(file: &str, f: &str) -> bool {
    file == HOST_FILE || READS.iter().any(|(ef, efn, _)| *ef == file && *efn == f)
}

#[test]
fn cm11_shell_the_control_the_scan_reads_the_shell_and_sees_both_kinds_of_line() {
    let srcs = sources();
    assert!(srcs.len() > 30, "the control: the shell's sources are read ({} files)", srcs.len());
    for f in ["app.rs", "panels.rs", "comms.rs"] {
        assert!(srcs.iter().any(|s| s.rel == f), "the control: {f} is read");
    }
    for f in ["csay_tests.rs", "a11y_spoken.rs", "first_run_tests.rs"] {
        assert!(!srcs.iter().any(|s| s.rel == f), "the control: the test file {f} is left out");
    }
    let reads = places(&srcs, READS_MAIL);
    assert!(
        reads.iter().any(|(f, func, _, _)| f == "panels.rs" && func == "load_inbox"),
        "the control: the inbox's reads are seen: {reads:#?}"
    );
    let models = places(&srcs, REACHES_A_MODEL);
    assert!(
        models.iter().any(|(_, _, _, l)| l.contains("handle_chat(")),
        "the control: the chat's way into the model is seen: {models:#?}"
    );
}

/// CM11: « Its test lists the paths by a source scan and holds each. » Mail is read in the shell only
/// in the places listed (or in the host's file).
#[test]
fn cm11_shell_mail_is_read_only_in_the_places_listed() {
    let srcs = sources();
    let not_listed: Vec<String> = places(&srcs, READS_MAIL)
        .into_iter()
        .filter(|(file, f, _, _)| !listed(file, f))
        .map(|(file, f, n, line)| format!("src/{file}:{n}, in {f}: {line}"))
        .collect();
    assert!(
        not_listed.is_empty(),
        "mail is read in the shell where the list does not say ({} places):\n{}",
        not_listed.len(),
        not_listed.join("\n")
    );
}

/// CM11: « No mail is given as context to a turn that is not about mail »; the paths to the model are
/// the assistant's two tools. No place of the shell that reads mail holds a way into a model, and the
/// host's file holds none at all.
#[test]
fn cm11_shell_no_place_that_reads_mail_hands_anything_to_a_model() {
    let srcs = sources();
    let reading: BTreeSet<(String, String)> =
        places(&srcs, READS_MAIL).into_iter().map(|(file, f, _, _)| (file, f)).collect();
    let mut wrong = Vec::new();
    for (file, f, n, line) in places(&srcs, REACHES_A_MODEL) {
        if file == HOST_FILE || reading.contains(&(file.clone(), f.clone())) {
            wrong.push(format!("src/{file}:{n}, in {f}, which reads mail: {line}"));
        }
    }
    assert!(wrong.is_empty(), "CM11: a place of the shell that reads mail reaches a model:\n{}", wrong.join("\n"));
}

/// CM11, the crates the shell links: a skill's model access reaches only what its store access
/// offers, and that offers no mail (no method on messages, conversations, contacts or mail).
#[test]
fn cm11_shell_a_skill_is_offered_no_mail() {
    let traits = root().join("crates").join("sovereign-skills").join("src").join("traits.rs");
    let text = std::fs::read_to_string(&traits).expect("the skills' traits are read");
    let (_, code) = strip(&text);
    let start = code.iter().position(|l| l.contains("trait SkillDbAccess")).expect("the control: SkillDbAccess is found");
    let mut depth = 0i32;
    let mut methods = Vec::new();
    for l in &code[start..] {
        if let Some(i) = l.find("fn ") {
            let name: String = l[i + 3..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            methods.push(name);
        }
        depth += l.matches('{').count() as i32 - l.matches('}').count() as i32;
        if depth == 0 && l.contains('}') {
            break;
        }
    }
    assert!(methods.len() >= 3, "the control: the store access's methods are read: {methods:?}");
    let mail: Vec<&String> = methods
        .iter()
        .filter(|m| ["message", "conversation", "contact", "mail"].iter().any(|w| m.contains(w)))
        .collect();
    assert!(mail.is_empty(), "CM11: a skill, which may be given a model, is offered mail: {mail:?}");
}

// ======================================================================= the host

/// The host at every unlock: every function of the shell that installs the document service (the
/// login, the setup, the recovery) installs the mail host too.
#[test]
fn host_every_unlock_that_installs_the_document_service_installs_the_mail_host() {
    let srcs = sources();
    let sites: BTreeSet<(String, String)> = places(&srcs, &[".install_document_service("])
        .into_iter()
        .map(|(file, f, _, _)| (file, f))
        .collect();
    assert!(!sites.is_empty(), "the control: the unlocks that install the document service are found");
    let mut missing = Vec::new();
    for (file, f) in &sites {
        let s = srcs.iter().find(|s| &s.rel == file).unwrap();
        if !body_of(s, f).iter().any(|l| l.contains(".install_mail_host(")) {
            missing.push(format!("src/{file}, {f}"));
        }
    }
    assert!(missing.is_empty(), "the host: an unlock installs the document service and not the mail host: {missing:?}");
}

/// The host, for an orchestrator built after the unlock: each function of the shell that builds one
/// (`Orchestrator::new(`) gives it the mail source, itself or through a function of the shell it
/// calls.
#[test]
fn host_an_orchestrator_built_later_is_given_the_mail_source() {
    let srcs = sources();
    let givers: BTreeSet<String> = places(&srcs, &[".set_mail_source("]).into_iter().map(|(_, f, _, _)| f).collect();
    let sites: BTreeSet<(String, String)> =
        places(&srcs, &["Orchestrator::new("]).into_iter().map(|(file, f, _, _)| (file, f)).collect();
    assert!(sites.len() >= 2, "the control: the shell's lazy build sites are found: {sites:?}");
    let mut missing = Vec::new();
    for (file, f) in &sites {
        let s = srcs.iter().find(|s| &s.rel == file).unwrap();
        let body = body_of(s, f);
        let gives = body.iter().any(|l| l.contains(".set_mail_source(") || givers.iter().any(|g| g != f && l.contains(&format!("{g}("))));
        if !gives {
            missing.push(format!("src/{file}, {f}"));
        }
    }
    assert!(missing.is_empty(), "the host: an orchestrator built here is not given the mail source: {missing:?}");
}

/// LG: « mail leaves and arrives only through it ». Every place of the shell's compiled code that
/// constructs the mail engine gives it the gate and the persona's mail store.
#[test]
fn host_the_engine_is_constructed_only_with_the_gate_and_the_persona_s_store() {
    let srcs = sources();
    let off = features_off();
    let whole = files_off(&srcs, &off);
    let mut wrong = Vec::new();
    for (file, f, n, line) in places(&srcs, &["EmailChannel::new("]) {
        let s = srcs.iter().find(|s| s.rel == file).unwrap();
        // Code compiled off (CM23's reading, below) constructs nothing.
        if whole.contains(&file) || compiled_off(s, n - 1, &off, &depths(&s.code)) {
            continue;
        }
        let body = body_of(s, &f);
        for needed in [".with_gate(", ".with_mail_store("] {
            if !body.iter().any(|l| l.contains(needed)) {
                wrong.push(format!("src/{file}:{n}, in {f}: {line} — without {needed}"));
            }
        }
    }
    assert!(wrong.is_empty(), "the host: the mail engine is constructed outside the gate or the persona's store:\n{}", wrong.join("\n"));
}

/// LG1's words, for the shell: the shell opens no mail connection of its own.
#[test]
fn host_the_shell_opens_no_mail_connection_of_its_own() {
    let srcs = sources();
    let opens = places(
        &srcs,
        &["TcpStream::connect", "TcpStream::from_std", "std::net::TcpStream", "TcpSocket", "TlsConnector", "ClientConnection", "SmtpTransport", "async_imap"],
    );
    assert!(
        opens.is_empty(),
        "the host: the shell opens a connection outside the mail gate:\n{}",
        opens.iter().map(|(file, f, n, l)| format!("src/{file}:{n}, in {f}: {l}")).collect::<Vec<_>>().join("\n")
    );
}

// ======================================================================= CM23

/// Names of compose and send in the shell's code (the « Compose » of the window on top is matched
/// as a whole word).
const COMPOSE_OR_SEND: &[&str] = &[
    "compose_form",
    "ComposeForm",
    "open_compose",
    "compose_send",
    "handle_compose_click",
    "OutgoingMessage",
    "send_email",
    "send_message(",
    "SmtpTransport",
    "lettre",
];

fn names_compose_or_send(code: &str) -> bool {
    if COMPOSE_OR_SEND.iter().any(|p| code.contains(p)) {
        return true;
    }
    let b = code.as_bytes();
    let mut from = 0;
    while let Some(o) = code[from..].find("Compose") {
        let i = from + o;
        let before = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
        let j = i + "Compose".len();
        let after = j >= b.len() || !(b[j].is_ascii_alphanumeric() || b[j] == b'_');
        if before && after {
            return true;
        }
        from = j;
    }
    false
}

/// The shell's features no build turns on: declared in its `Cargo.toml`, not in `default`, named by
/// no build or release script.
fn features_off() -> Vec<String> {
    let manifest = std::fs::read_to_string(shell().join("Cargo.toml")).unwrap();
    let mut in_features = false;
    let mut declared = Vec::new();
    let mut default = Vec::new();
    for l in manifest.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            in_features = t == "[features]";
            continue;
        }
        if !in_features || t.starts_with('#') || t.is_empty() {
            continue;
        }
        if let Some((name, value)) = t.split_once('=') {
            let name = name.trim().trim_matches('"').to_string();
            if name == "default" {
                default = value.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_')).filter(|s| !s.is_empty()).map(str::to_string).collect();
            } else {
                declared.push(name);
            }
        }
    }
    let mut scripts = String::new();
    let r = root();
    for dir in [r.clone(), r.join("scripts")] {
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().is_some_and(|x| x == "bat" || x == "sh" || x == "ps1") {
                    scripts.push_str(&std::fs::read_to_string(&p).unwrap_or_default());
                    scripts.push('\n');
                }
            }
        }
    }
    declared
        .into_iter()
        .filter(|f| !default.contains(f))
        .filter(|f| !scripts.lines().any(|l| l.contains("--features") && l.contains(f.as_str())))
        .collect()
}

/// Whether a line (comments out, literals kept) carries `#[cfg(feature = "F")]` (or `#![cfg(…)]`) for
/// a feature `F` in `off`.
fn cfg_off(kept: &str, off: &[String]) -> bool {
    let squeezed: String = kept.chars().filter(|c| !c.is_whitespace()).collect();
    off.iter().any(|f| squeezed.contains(&format!("#[cfg(feature=\"{f}\")]")) || squeezed.contains(&format!("#![cfg(feature=\"{f}\")]")))
}

/// The depth of braces, parentheses and brackets before each line (a parameter list holds its
/// parameters as a block holds its statements).
fn depths(code: &[String]) -> Vec<i32> {
    let mut out = Vec::with_capacity(code.len() + 1);
    let mut d = 0i32;
    for l in code {
        out.push(d);
        d += l.chars().filter(|c| matches!(c, '{' | '(' | '[')).count() as i32
            - l.chars().filter(|c| matches!(c, '}' | ')' | ']')).count() as i32;
    }
    out.push(d);
    out
}

/// The attribute lines of the statement or item that line `c` ends or is: the line itself, then
/// upward over the attribute lines and the lines of the same statement (a multi-line signature).
fn attributes_of(s: &Source, c: usize) -> Vec<String> {
    let mut out = vec![s.kept[c].clone()];
    let mut parens = s.code[c].matches(')').count() as i32 - s.code[c].matches('(').count() as i32;
    let mut k = c;
    while k > 0 {
        let prev = s.code[k - 1].trim();
        if prev.is_empty() {
            k -= 1;
            continue;
        }
        if prev.starts_with("#[") || prev.starts_with("#![") {
            out.push(s.kept[k - 1].clone());
            k -= 1;
            continue;
        }
        let ends = prev.ends_with(';') || prev.ends_with('{') || prev.ends_with('}') || prev.ends_with(',');
        if ends && parens <= 0 {
            break;
        }
        parens += prev.matches(')').count() as i32 - prev.matches('(').count() as i32;
        k -= 1;
    }
    out
}

/// Whether line `i` of `s` is compiled off: it, or an item, statement, block or list that holds it, carries
/// a `cfg` of a feature in `off`.
fn compiled_off(s: &Source, i: usize, off: &[String], depth: &[i32]) -> bool {
    let mut lines = vec![i];
    let mut d = depth[i];
    let mut j = i;
    while d > 0 && j > 0 {
        j -= 1;
        if depth[j] < d && depth[j + 1] >= d {
            lines.push(j);
            d = depth[j];
        }
    }
    lines.iter().any(|c| attributes_of(s, *c).iter().any(|a| cfg_off(a, off)))
}

/// The files compiled off as a whole: a `#![cfg(feature = "F")]` at their top, or a module
/// declaration under `#[cfg(feature = "F")]`.
fn files_off(srcs: &[Source], off: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for s in srcs {
        if s.kept.iter().take(40).any(|l| l.trim_start().starts_with("#![") && cfg_off(l, off)) {
            out.insert(s.rel.clone());
        }
        for (i, l) in s.code.iter().enumerate() {
            let t = l.trim();
            let decl = t.strip_prefix("pub(crate) ").or_else(|| t.strip_prefix("pub ")).unwrap_or(t);
            if let Some(name) = decl.strip_prefix("mod ").and_then(|r| r.strip_suffix(';')) {
                let attrs = attributes_of(s, i);
                if attrs.iter().any(|a| cfg_off(a, off)) {
                    let path = attrs
                        .iter()
                        .find_map(|a| a.trim().strip_prefix("#[path = \"").and_then(|r| r.strip_suffix("\"]")).map(str::to_string))
                        .unwrap_or(format!("{name}.rs"));
                    out.insert(path);
                }
            }
        }
    }
    out
}

/// CM23: « compose and send stay compiled off and unreachable (through v0.0.13 one constant gated all
/// four) ». No line of the shell's compiled code names compose or send.
#[test]
fn cm23_compose_and_send_are_compiled_off_in_the_shell() {
    let srcs = sources();
    let off = features_off();
    let whole = files_off(&srcs, &off);
    let mut compiled = Vec::new();
    for s in &srcs {
        if whole.contains(&s.rel) {
            continue;
        }
        let depth = depths(&s.code);
        for (i, l) in s.code.iter().enumerate() {
            if names_compose_or_send(l) && !compiled_off(s, i, &off, &depth) {
                compiled.push(format!("src/{}:{}: {}", s.rel, i + 1, l.trim()));
            }
        }
    }
    assert!(
        compiled.is_empty(),
        "CM23: compose or send is compiled into the shell ({} lines; features off in every build: {off:?}):\n{}",
        compiled.len(),
        compiled.join("\n")
    );
}

/// The versions of `name` in a `Cargo.lock`'s text.
fn locked_versions(lock: &str, name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let lines: Vec<&str> = lock.lines().collect();
    for (i, l) in lines.iter().enumerate() {
        if l.trim() == format!("name = \"{name}\"") {
            if let Some(v) = lines.get(i + 1).and_then(|n| n.trim().strip_prefix("version = \"")).and_then(|r| r.strip_suffix('"')) {
                out.push(v.to_string());
            }
        }
    }
    out
}

/// Whether `version` is 0.11.24 or later (a pre-release of 0.11.24 is not).
fn at_least_0_11_24(version: &str) -> bool {
    let (core, pre) = match version.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (version, None),
    };
    let n: Vec<u64> = core.split('.').map(|p| p.parse().unwrap_or(0)).collect();
    let v = (n.first().copied().unwrap_or(0), n.get(1).copied().unwrap_or(0), n.get(2).copied().unwrap_or(0));
    v > (0, 11, 24) || (v == (0, 11, 24) && pre.is_none())
}

/// CM23: « Whether the sending library stays linked is read at the build. The release check holds
/// that the sending library is at a version without the known advisories (0.11.24 or later), or is
/// not linked at all. » Read in the workspace's `Cargo.lock`, the one every build uses (`--locked`).
#[test]
fn cm23_the_sending_library_is_not_linked_or_is_0_11_24_or_later() {
    let lock = std::fs::read_to_string(root().join("Cargo.lock")).expect("the workspace's Cargo.lock is read");
    assert!(
        !locked_versions(&lock, "tokio").is_empty(),
        "the control: the lock's packages are read (tokio is found)"
    );
    let old: Vec<String> = locked_versions(&lock, "lettre").into_iter().filter(|v| !at_least_0_11_24(v)).collect();
    assert!(old.is_empty(), "CM23: the sending library is linked at a version with known advisories: lettre {old:?}");
}

/// The comparison the release check reads, on its edges (the control of the test above).
#[test]
fn cm23_the_release_checks_comparison_reads_versions_as_the_contract_says() {
    for v in ["0.11.24", "0.11.25", "0.12.0", "1.0.0"] {
        assert!(at_least_0_11_24(v), "{v} is 0.11.24 or later");
    }
    for v in ["0.11.23", "0.11.24-rc.1", "0.10.99", "0.9.30"] {
        assert!(!at_least_0_11_24(v), "{v} is earlier than 0.11.24");
    }
    let lock = "[[package]]\nname = \"lettre\"\nversion = \"0.11.19\"\nsource = \"x\"\n";
    assert_eq!(locked_versions(lock, "lettre"), vec!["0.11.19".to_string()]);
}
