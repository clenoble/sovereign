//! **SN1 — the release check of sending** (spec ch. 13, C-SEND, v2.0.277): « A second switch turns
//! sending on; reading's switch (CM23) does not. The decision is a line of the release's record, as
//! for reading, and the release gate reads the switch and that line and fails when they differ. **The
//! library** is `lettre` at 0.11.24 or later, its default features off, with `tokio1`,
//! `smtp-transport` and `builder` only; its `tracing` feature stays off, so that nothing of the
//! conversation with the server, the password's exchange included, can be logged. The release check
//! reads both. » SN12: « the release check failing with the switch on and no record's line, and with
//! `tracing` on ». And SN2's « The library is given the gate's stream; it opens no connection of its
//! own », as a source scan.
//!
//! **How reading's switch is checked at release, read on 2026-12-10:** CM23's decision is a line of
//! `doc/plans/RELEASE-v<version>-checklist.md` carrying the project owner's word; the gates compared
//! it with `EMAIL_ENABLED` (`crates/sovereign-shell/src/comms.rs`) by reading both (v0.0.14's
//! checklist, « The switch (CM23) »): no script or test makes that comparison, and the shell's
//! `c_comms_l4a_scans.rs` says so (« not held here »). What is mechanical for CM23 is the library's
//! version in `Cargo.lock` (`cm23_the_sending_library_is_not_linked_or_is_0_11_24_or_later`, run by the
//! release gate's step 4, `cargo test --workspace`). Sending's check is held the same way, as tests
//! the release gate's step 4 runs, and made mechanical where CM23's was not:
//! - **the switch** is read in the source the gate builds: `pub const SENDING_ENABLED: bool = …;` in
//!   `crates/sovereign-comms/src/` (a seam of `mail_send`'s);
//! - **the record's line** is a line of the release's checklist that holds the mark
//!   `<!-- C-SEND SN1: sending on -->` (a seam: the release owner writes it on the line that carries
//!   her word); the release is the shell's version (`crates/sovereign-shell/Cargo.toml`), as the
//!   checklists are named;
//! - they differ when sending is on with no such line, or the line is there with sending off. The
//!   comparison is a function of this file, held on both edges by fixtures, then run on the tree;
//! - **the library** is read in every manifest of the workspace (the root's `[workspace.dependencies]`
//!   and each crate's dependency tables, `[features]` forwarding included): where `lettre` is a
//!   dependency, its default features are off and its features, all entries together, are exactly
//!   `tokio1`, `smtp-transport` and `builder`; and every version of it in `Cargo.lock` is 0.11.24 or
//!   later. Where it is not a dependency, the library check has nothing to hold.
//!
//! **Where the record cannot be read:** `doc/plans/` is private and the public copy has none (its CI
//! runs `cargo test --workspace`). There the switch's comparison says so and holds nothing: the release
//! gate runs on the private tree. A checklist missing in the private tree counts as no line.
//!
//! **Red today, for a seam:** `SENDING_ENABLED` does not exist, so
//! `sn1_the_sending_switch_agrees_with_the_releases_record` fails on « the switch is not found ». The
//! library checks pass today because `lettre` is no dependency: they hold nothing until it is.
//!
//! **Its limits:** a feature turned on by a crate outside the workspace (a dependency that itself
//! depends on `lettre`) is not read: the lock does not record features. The source scan reads names.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap().to_path_buf()
}

// ======================================================================= the switch and the record

/// The mark of the record's line that decides sending on.
const RECORD_MARK: &str = "<!-- C-SEND SN1: sending on -->";

/// Every `.rs` file under `dir`, with its text.
fn rust_files(dir: &Path) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else { return out };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(rust_files(&p));
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push((p.clone(), std::fs::read_to_string(&p).unwrap_or_default()));
        }
    }
    out
}

/// The sending switch's value as written in `src`: the one line `pub const SENDING_ENABLED: bool =
/// true;` or `= false;`. `Err` when there is none, or more than one, or another value.
fn switch_in(src: &[(PathBuf, String)]) -> Result<bool, String> {
    let mut found = Vec::new();
    for (p, text) in src {
        for line in text.lines() {
            let code = line.split("//").next().unwrap_or("");
            let squeezed: String = code.chars().filter(|c| !c.is_whitespace()).collect();
            if let Some(rest) = squeezed.strip_prefix("pubconstSENDING_ENABLED:bool=") {
                let value = match rest {
                    "true;" => Ok(true),
                    "false;" => Ok(false),
                    other => Err(format!("{}: the switch is not written as a literal: {other}", p.display())),
                };
                found.push(value);
            }
        }
    }
    match found.len() {
        0 => Err("the sending switch is not found: no `pub const SENDING_ENABLED: bool = …;` in the source".into()),
        1 => found.pop().unwrap(),
        n => Err(format!("the sending switch is written {n} times")),
    }
}

/// Whether the release's record holds the line that decides sending on.
fn record_decides_sending_on(record: &str) -> bool {
    record.lines().any(|l| l.contains(RECORD_MARK))
}

/// The release check: the switch against the record (`None`: no checklist for the release).
fn switch_verdict(switch: bool, record: Option<&str>) -> Result<(), String> {
    let line = record.is_some_and(record_decides_sending_on);
    match (switch, line) {
        (true, false) => Err("sending is switched on, and the release's record holds no line that decides it".into()),
        (false, true) => Err("the release's record decides sending on, and the switch is off".into()),
        _ => Ok(()),
    }
}

/// The release's version: the shell's, as the checklists are named.
fn release_version(root: &Path) -> String {
    let manifest = std::fs::read_to_string(root.join("crates/sovereign-shell/Cargo.toml")).expect("the shell's manifest is read");
    let table: toml::Table = manifest.parse().expect("the shell's manifest parses");
    table["package"]["version"].as_str().expect("the shell's version").to_string()
}

/// SN1: « the release gate reads the switch and that line and fails when they differ ». Run on the
/// tree the gate builds.
#[test]
fn sn1_the_sending_switch_agrees_with_the_releases_record() {
    let root = root();
    let plans = root.join("doc/plans");
    if !plans.is_dir() {
        eprintln!("SN1: this copy has no `doc/plans/` (the public copy): the release's record is not here, and the switch's comparison holds nothing");
        return;
    }
    let switch = switch_in(&rust_files(&root.join("crates/sovereign-comms/src"))).unwrap_or_else(|e| panic!("SN1: {e}"));
    let version = release_version(&root);
    let checklist = plans.join(format!("RELEASE-v{version}-checklist.md"));
    let record = std::fs::read_to_string(&checklist).ok();
    if let Err(e) = switch_verdict(switch, record.as_deref()) {
        panic!("SN1: {e} (switch {switch}, record {})", checklist.display());
    }
}

/// SN12: « the release check failing with the switch on and no record's line ».
#[test]
fn sn1_the_release_check_fails_with_the_switch_on_and_no_records_line() {
    assert!(switch_verdict(true, None).is_err(), "the switch on, no checklist: the check passed");
    let record = "# Release v0.0.15\n\n- **The switch (CM23).** `EMAIL_ENABLED` on, her word: « oui ».\n";
    assert!(switch_verdict(true, Some(record)).is_err(), "the switch on, a checklist with reading's line only: the check passed");
    let record = format!("{record}- **Sending (C-SEND SN1).** on, her word: « oui ». {RECORD_MARK}\n");
    assert!(switch_verdict(true, Some(&record)).is_ok(), "the control: the switch on with its line passes");
}

/// SN1: the line with the switch off fails too; neither passes.
#[test]
fn sn1_the_release_check_fails_with_the_records_line_and_the_switch_off() {
    let record = format!("- **Sending (C-SEND SN1).** on. {RECORD_MARK}\n");
    assert!(switch_verdict(false, Some(&record)).is_err(), "the line with the switch off: the check passed");
    assert!(switch_verdict(false, None).is_ok(), "the control: the switch off with no line passes");
    assert!(switch_verdict(false, Some("- **The switch (CM23).** on.\n")).is_ok(), "the control: reading's line alone is not sending's");
}

/// The switch is read as written: a literal, once.
#[test]
fn sn1_the_release_check_reads_the_switch_as_written() {
    let f = |text: &str| vec![(PathBuf::from("lib.rs"), text.to_string())];
    assert_eq!(switch_in(&f("pub const SENDING_ENABLED: bool = true;\n")), Ok(true));
    assert_eq!(switch_in(&f("pub const SENDING_ENABLED: bool = false; // decided by the release\n")), Ok(false));
    assert!(switch_in(&f("pub const SENDING_ENABLED: bool = crate::other::EMAIL_ENABLED;\n")).is_err(), "a switch that is not a literal is read");
    assert!(switch_in(&f("// pub const SENDING_ENABLED: bool = true;\n")).is_err(), "a commented-out switch is read");
    assert!(switch_in(&f("pub const SENDING_ENABLED: bool = true;\npub const SENDING_ENABLED: bool = false;\n")).is_err(), "two switches are read as one");
}

// ======================================================================= the library

/// The features the contract allows, all together exactly.
const ALLOWED: [&str; 3] = ["tokio1", "smtp-transport", "builder"];

/// What the workspace's manifests say of `lettre`, all entries together.
#[derive(Debug, Default)]
struct LibraryUse {
    /// Some entry names `lettre`.
    present: bool,
    /// An entry, or the workspace entry it inherits, keeps the default features.
    defaults_on: Vec<String>,
    /// Every feature named for it, by an entry or forwarded from a `[features]` table.
    features: BTreeSet<String>,
}

/// The dependency tables of a manifest: `dependencies`, `dev-dependencies`, `build-dependencies`,
/// each under `target.<cfg>` too, and the root's `workspace.dependencies`.
fn dependency_tables(t: &toml::Table) -> Vec<(&'static str, &toml::Table)> {
    let mut out = Vec::new();
    for key in ["dependencies", "dev-dependencies", "build-dependencies"] {
        if let Some(d) = t.get(key).and_then(|v| v.as_table()) {
            out.push((key, d));
        }
    }
    if let Some(targets) = t.get("target").and_then(|v| v.as_table()) {
        for (_, target) in targets {
            if let Some(target) = target.as_table() {
                for key in ["dependencies", "dev-dependencies", "build-dependencies"] {
                    if let Some(d) = target.get(key).and_then(|v| v.as_table()) {
                        out.push((key, d));
                    }
                }
            }
        }
    }
    if let Some(d) = t.get("workspace").and_then(|w| w.get("dependencies")).and_then(|v| v.as_table()) {
        out.push(("workspace.dependencies", d));
    }
    out
}

/// Whether the entry `name = value` is `lettre` (by its name, or renamed by `package`).
fn is_lettre(name: &str, value: &toml::Value) -> bool {
    name == "lettre" || value.get("package").and_then(|p| p.as_str()) == Some("lettre")
}

/// `manifests`: each manifest's path (for the messages) and text.
fn library_use(manifests: &[(String, String)]) -> Result<LibraryUse, String> {
    let mut out = LibraryUse::default();
    let mut workspace_defaults: Option<bool> = None;
    let mut inheriting: Vec<String> = Vec::new();
    for (path, text) in manifests {
        let t: toml::Table = text.parse().map_err(|e| format!("{path} does not parse: {e}"))?;
        let mut names_in_this: Vec<String> = Vec::new();
        for (table_name, deps) in dependency_tables(&t) {
            for (name, value) in deps {
                if !is_lettre(name, value) {
                    continue;
                }
                out.present = true;
                names_in_this.push(name.clone());
                let place = format!("{path} [{table_name}] {name}");
                match value {
                    toml::Value::String(_) => out.defaults_on.push(place.clone()),
                    toml::Value::Table(entry) => {
                        let inherits = entry.get("workspace").and_then(|w| w.as_bool()) == Some(true);
                        let defaults = entry
                            .get("default-features")
                            .or_else(|| entry.get("default_features"))
                            .and_then(|d| d.as_bool())
                            .unwrap_or(true);
                        if table_name == "workspace.dependencies" {
                            workspace_defaults = Some(defaults);
                        } else if inherits {
                            inheriting.push(place.clone());
                        } else if defaults {
                            out.defaults_on.push(place.clone());
                        }
                        if let Some(fs) = entry.get("features").and_then(|f| f.as_array()) {
                            out.features.extend(fs.iter().filter_map(|f| f.as_str()).map(str::to_string));
                        }
                    }
                    _ => return Err(format!("{place}: an entry neither a version nor a table")),
                }
            }
        }
        // `[features]` forwarding: `lettre/<feature>` or `lettre?/<feature>` (or by its local name).
        if let Some(features) = t.get("features").and_then(|f| f.as_table()) {
            for (_, list) in features {
                for item in list.as_array().into_iter().flatten().filter_map(|v| v.as_str()) {
                    if let Some((dep, feature)) = item.split_once('/') {
                        let dep = dep.trim_end_matches('?');
                        if dep == "lettre" || names_in_this.iter().any(|n| n == dep) {
                            out.features.insert(feature.to_string());
                        }
                    }
                }
            }
        }
    }
    if !inheriting.is_empty() {
        match workspace_defaults {
            Some(false) => {}
            Some(true) => out.defaults_on.extend(inheriting.into_iter().map(|p| format!("{p} (the workspace entry keeps the default features)"))),
            None => return Err(format!("{inheriting:?} inherit a workspace entry for lettre that the root does not hold")),
        }
    }
    Ok(out)
}

/// SN1's library check on what the manifests say.
fn library_verdict(manifests: &[(String, String)]) -> Result<(), String> {
    let u = library_use(manifests)?;
    if !u.present {
        return Ok(());
    }
    if !u.defaults_on.is_empty() {
        return Err(format!("lettre keeps its default features at {:?}", u.defaults_on));
    }
    let allowed: BTreeSet<String> = ALLOWED.iter().map(|s| s.to_string()).collect();
    if u.features.contains("tracing") {
        return Err(format!("lettre's `tracing` feature is on (features: {:?})", u.features));
    }
    if u.features != allowed {
        return Err(format!("lettre's features are {:?}, not exactly {:?}", u.features, allowed));
    }
    Ok(())
}

/// Every manifest of the workspace: the root's, and each crate's.
fn workspace_manifests(root: &Path) -> Vec<(String, String)> {
    let mut out = vec![("Cargo.toml".to_string(), std::fs::read_to_string(root.join("Cargo.toml")).expect("the root manifest"))];
    let mut crates: Vec<PathBuf> = std::fs::read_dir(root.join("crates")).expect("crates/").flatten().map(|e| e.path()).collect();
    crates.sort();
    for c in crates {
        let m = c.join("Cargo.toml");
        if let Ok(text) = std::fs::read_to_string(&m) {
            out.push((m.strip_prefix(root).unwrap_or(&m).display().to_string(), text));
        }
    }
    out
}

/// SN1: « its default features off, with `tokio1`, `smtp-transport` and `builder` only; its `tracing`
/// feature stays off ». Run on the workspace's manifests.
#[test]
fn sn1_the_sending_library_has_its_default_features_off_and_tokio1_smtp_transport_builder_only() {
    let manifests = workspace_manifests(&root());
    assert!(manifests.len() > 10, "the control: the workspace's manifests are read ({})", manifests.len());
    assert!(
        manifests.iter().any(|(p, t)| p.contains("sovereign-comms") && t.contains("async-imap")),
        "the control: the mail engine's manifest is among those read"
    );
    if let Err(e) = library_verdict(&manifests) {
        panic!("SN1: {e}");
    }
}

fn m(text: &str) -> Vec<(String, String)> {
    vec![("crates/sovereign-comms/Cargo.toml".to_string(), text.to_string())]
}

/// SN12: « the release check failing […] with `tracing` on », however it is turned on: named in the
/// entry, forwarded by a feature of the crate, or kept by the default features.
#[test]
fn sn1_the_release_check_fails_with_lettres_tracing_feature_on() {
    let ok = "[dependencies]\nlettre = { version = \"0.11.24\", default-features = false, features = [\"tokio1\", \"smtp-transport\", \"builder\"], optional = true }\n";
    assert_eq!(library_verdict(&m(ok)), Ok(()), "the control: the contract's features pass");

    let named = "[dependencies]\nlettre = { version = \"0.11.24\", default-features = false, features = [\"tokio1\", \"smtp-transport\", \"builder\", \"tracing\"] }\n";
    assert!(library_verdict(&m(named)).is_err(), "`tracing` named in the entry passed");

    let forwarded = format!("{ok}\n[features]\nsending = [\"lettre\", \"lettre/tracing\"]\n");
    assert!(library_verdict(&m(&forwarded)).is_err(), "`tracing` forwarded by a feature passed");
    let forwarded = format!("{ok}\n[features]\nsending = [\"dep:lettre\", \"lettre?/tracing\"]\n");
    assert!(library_verdict(&m(&forwarded)).is_err(), "`tracing` forwarded weakly by a feature passed");
}

/// The rest of the library's check: default features off, no other feature, wherever named.
#[test]
fn sn1_the_release_check_fails_with_lettres_default_features_or_another_feature() {
    let defaults = "[dependencies]\nlettre = { version = \"0.11.24\", features = [\"tokio1\", \"smtp-transport\", \"builder\"] }\n";
    assert!(library_verdict(&m(defaults)).is_err(), "the default features kept passed");
    assert!(library_verdict(&m("[dependencies]\nlettre = \"0.11.24\"\n")).is_err(), "a bare version (defaults on) passed");
    let hostname = "[dependencies]\nlettre = { version = \"0.11.24\", default-features = false, features = [\"tokio1\", \"smtp-transport\", \"builder\", \"hostname\"] }\n";
    assert!(library_verdict(&m(hostname)).is_err(), "a feature outside the three passed");
    let tls = "[dependencies]\nlettre = { version = \"0.11.24\", default-features = false, features = [\"tokio1\", \"smtp-transport\", \"builder\", \"tokio1-rustls-tls\"] }\n";
    assert!(library_verdict(&m(tls)).is_err(), "the library's own TLS passed");

    let root_entry = "[workspace.dependencies]\nlettre = { version = \"0.11.24\", default-features = false }\n";
    let member = "[dependencies]\nlettre = { workspace = true, features = [\"tokio1\", \"smtp-transport\", \"builder\"] }\n";
    let both = vec![("Cargo.toml".to_string(), root_entry.to_string()), ("crates/x/Cargo.toml".to_string(), member.to_string())];
    assert_eq!(library_verdict(&both), Ok(()), "the control: a workspace entry with defaults off, inherited with the three, passes");
    let root_on = "[workspace.dependencies]\nlettre = \"0.11.24\"\n";
    let both = vec![("Cargo.toml".to_string(), root_on.to_string()), ("crates/x/Cargo.toml".to_string(), member.to_string())];
    assert!(library_verdict(&both).is_err(), "an inherited entry keeping the defaults passed");
    let dev = "[dev-dependencies]\nlettre = { version = \"0.11.24\", default-features = false, features = [\"tokio1\", \"smtp-transport\", \"builder\", \"tracing\"] }\n";
    assert!(library_verdict(&m(dev)).is_err(), "`tracing` in a dev-dependency passed");
    let renamed = "[dependencies]\nmail-out = { package = \"lettre\", version = \"0.11.24\", default-features = false, features = [\"tokio1\", \"smtp-transport\", \"builder\"] }\n[features]\nx = [\"mail-out/tracing\"]\n";
    assert!(library_verdict(&m(renamed)).is_err(), "`tracing` on a renamed entry passed");
    assert_eq!(library_verdict(&m("[dependencies]\ntokio = \"1\"\n")), Ok(()), "the control: no lettre, nothing to hold");
}

/// The versions of `name` in a `Cargo.lock`'s text.
fn locked_versions(lock: &str, name: &str) -> Vec<String> {
    let lines: Vec<&str> = lock.lines().collect();
    let mut out = Vec::new();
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

/// SN1: « `lettre` at 0.11.24 or later », in the lock every build uses (`--locked`).
#[test]
fn sn1_the_sending_library_is_0_11_24_or_later_in_the_lock() {
    let lock = std::fs::read_to_string(root().join("Cargo.lock")).expect("the workspace's Cargo.lock is read");
    assert!(!locked_versions(&lock, "tokio").is_empty(), "the control: the lock's packages are read (tokio is found)");
    let old: Vec<String> = locked_versions(&lock, "lettre").into_iter().filter(|v| !at_least_0_11_24(v)).collect();
    assert!(old.is_empty(), "SN1: the sending library is locked at a version before 0.11.24: lettre {old:?}");
    for v in ["0.11.24", "0.11.30", "0.12.0"] {
        assert!(at_least_0_11_24(v), "{v}");
    }
    for v in ["0.11.23", "0.11.24-rc.1", "0.10.4"] {
        assert!(!at_least_0_11_24(v), "{v}");
    }
}

// ======================================================================= the library's own connections

/// What opens a connection of the sending library's own: its transports and its connection's
/// constructors that take an address. `connect_with_transport` (a stream given) is not among them.
const LIBRARY_CONNECTS: &[&str] = &[
    "SmtpTransport",
    "connect_tokio1",
    "connect_asyncstd1",
    "NetworkStream::connect",
    "SmtpConnection::connect(",
    "starttls_relay",
    "builder_dangerous",
    "from_url(",
];

/// The code of a file without line comments, and without what follows a `#[cfg(test)]` that opens
/// a `mod`.
fn non_test_code(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut end = lines.len();
    for (i, l) in lines.iter().enumerate() {
        if l.trim() == "#[cfg(test)]" {
            let next = lines[i + 1..].iter().find(|n| !n.trim().is_empty());
            if next.is_some_and(|n| n.trim_start().starts_with("mod ") || n.trim_start().starts_with("pub mod ")) {
                end = i;
                break;
            }
        }
    }
    lines[..end].iter().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n")
}

/// SN2: « The library is given the gate's stream; it opens no connection of its own. » No code of
/// the mail engine calls a way of the library that opens its own connection.
#[test]
fn sn2_the_mail_engine_calls_none_of_the_sending_librarys_own_connections() {
    let src = root().join("crates/sovereign-comms/src");
    let files = rust_files(&src);
    assert!(files.iter().any(|(p, _)| p.ends_with("email.rs")), "the control: the mail engine's files are read");
    let mut found = Vec::new();
    for (p, text) in &files {
        let name = p.file_name().unwrap().to_string_lossy();
        if name.ends_with("_tests.rs") || name == "tests.rs" {
            continue;
        }
        for (n, line) in non_test_code(text).lines().enumerate() {
            for pat in LIBRARY_CONNECTS {
                if line.contains(pat) {
                    found.push(format!("{}:{}: {}", p.strip_prefix(&src).unwrap_or(p).display(), n + 1, line.trim()));
                }
            }
        }
    }
    assert!(found.is_empty(), "SN2: the mail engine opens a connection of the sending library's own:\n{}", found.join("\n"));
}
