//! **C-PHONE PH7 — the library, and what comes with it** (spec ch. 09, *Phone numbers as they are written*, read
//! at v2.0.284, read again at v2.0.285): « `phonenumber` 0.3.10 or later in its 0.3 line, its `quick-xml` at 0.41 or
//! later, and `quick-xml` 0.38.4 out of the lock. The release's audit names the warnings that reach a shipped build
//! with it and says why none is reached; a line of the release checks holds both. » PH8: « the release check reads
//! the library's version and the lock ».
//!
//! Read as files, as `crates/sovereign-comms/tests/mail_send_release_check.rs` reads `lettre`'s: every manifest of
//! ours, wherever the library is named (the root's, each crate's under `crates/`, `sovereign-skills` where the
//! patterns and the phone reading live among them, and the crates outside it: every `Cargo.toml` of the repository
//! outside the build, package and tool folders), and `Cargo.lock`. These tests run in the release gate's run of this
//! crate's suite (`doc/DEVELOPING.md`: `cargo test -p sovereign-ai --no-default-features --features encrypted-log`).
//!
//! **What the tree holds today** (read on 2026-12-10 at `0ffdd65d`): no manifest of the workspace names
//! `phonenumber`; the lock holds `phonenumber` 0.3.9+9.0.21, through the Signal feature that is not built
//! (`libsignal-service`), and it depends on `quick-xml` 0.38.4, which the lock holds. So every test here fails
//! today, each naming what it read.
//!
//! **Readings of this file's, not the contract's words** (the implementer may report one as wrong, not edit it):
//! - « 0.3.10 or later in its 0.3 line » is read in both places: every requirement a manifest writes for
//!   `phonenumber` asks for 0.3.10 or later below 0.4 (a requirement `"0.3.10"`, `"^0.3.10"`, `"~0.3.10"`,
//!   `">=0.3.10, <0.4"` or `"=0.3.x"` with x ≥ 10), and every `phonenumber` the lock resolves is 0.3.x with x ≥ 10
//!   (its build metadata, `+9.0.33`, set aside).
//! - « Its `quick-xml` at 0.41 or later »: each `phonenumber` of the lock that depends on `quick-xml` names a version
//!   of it the lock resolves at 0.41 or later.
//! - « `quick-xml` 0.38.4 out of the lock » (v2.0.285; at v2.0.284, « in no shipped build », which this file
//!   already read so): the lock holds no `quick-xml` 0.38.4, whatever brings it.
//! - « The release's audit names the warnings » (`heapless`, `atomic-polyfill`) is the audit's report, read by a
//!   person: not held here.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A test
//! that looks wrong is reported, not worked around.

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap().to_path_buf()
}

/// A version's three numbers, its pre-release and build metadata set aside.
fn numbers(v: &str) -> Option<(u64, u64, u64)> {
    let core = v.split(['+', '-']).next()?;
    let mut it = core.split('.');
    let major = it.next()?.trim().parse().ok()?;
    let minor = it.next().map(|x| x.trim().parse()).unwrap_or(Ok(0)).ok()?;
    let patch = it.next().map(|x| x.trim().parse()).unwrap_or(Ok(0)).ok()?;
    Some((major, minor, patch))
}

// ======================================================================= the lock

/// One package of the lock: its name, its version, and its dependencies as the lock writes them.
#[derive(Debug, Clone)]
struct Locked {
    name: String,
    version: String,
    dependencies: Vec<String>,
}

fn unquote(s: &str) -> String {
    s.trim().trim_end_matches(',').trim().trim_matches('"').to_string()
}

/// The packages of `lock` (a `Cargo.lock`'s text).
fn locked_packages(lock: &str) -> Vec<Locked> {
    let mut out: Vec<Locked> = Vec::new();
    let mut in_deps = false;
    for line in lock.lines() {
        let l = line.trim();
        if l == "[[package]]" {
            out.push(Locked { name: String::new(), version: String::new(), dependencies: Vec::new() });
            in_deps = false;
            continue;
        }
        let Some(p) = out.last_mut() else { continue };
        if in_deps {
            if l.starts_with(']') {
                in_deps = false;
            } else if !l.is_empty() {
                p.dependencies.push(unquote(l));
            }
            continue;
        }
        if let Some(v) = l.strip_prefix("name = ") {
            p.name = unquote(v);
        } else if let Some(v) = l.strip_prefix("version = ") {
            p.version = unquote(v);
        } else if l.starts_with("dependencies = [") {
            let rest = l.trim_start_matches("dependencies = [").trim();
            if let Some(inline) = rest.strip_suffix(']') {
                p.dependencies.extend(inline.split(',').map(unquote).filter(|d| !d.is_empty()));
            } else {
                in_deps = true;
            }
        }
    }
    out
}

/// The versions of `name` that `dep` (one entry of a package's dependency list) names: the one it writes, or every
/// version of `name` in the lock when it writes none (the lock writes a version only when it holds several).
fn versions_named(dep: &str, name: &str, packages: &[Locked]) -> Vec<String> {
    let mut parts = dep.split_whitespace();
    if parts.next() != Some(name) {
        return Vec::new();
    }
    match parts.next() {
        Some(v) => vec![v.to_string()],
        None => packages.iter().filter(|p| p.name == name).map(|p| p.version.clone()).collect(),
    }
}

/// The lock's verdict on PH7: `Err` with what it read when a line of PH7 does not hold.
fn lock_verdict(lock: &str) -> Result<(), String> {
    let packages = locked_packages(lock);
    let phone: Vec<&Locked> = packages.iter().filter(|p| p.name == "phonenumber").collect();
    if phone.is_empty() {
        return Err("the lock holds no `phonenumber`".into());
    }
    let mut wrong = Vec::new();
    for p in &phone {
        match numbers(&p.version) {
            Some((0, 3, patch)) if patch >= 10 => {}
            _ => wrong.push(format!("`phonenumber` {} is not 0.3.10 or later in its 0.3 line", p.version)),
        }
        for d in &p.dependencies {
            for v in versions_named(d, "quick-xml", &packages) {
                match numbers(&v) {
                    Some((0, minor, _)) if minor >= 41 => {}
                    Some((major, _, _)) if major >= 1 => {}
                    _ => wrong.push(format!("`phonenumber` {} depends on `quick-xml` {v}, not 0.41 or later", p.version)),
                }
            }
        }
    }
    for q in packages.iter().filter(|p| p.name == "quick-xml" && p.version == "0.38.4") {
        let users: Vec<String> = packages
            .iter()
            .filter(|p| p.dependencies.iter().any(|d| versions_named(d, "quick-xml", &packages).contains(&q.version)))
            .map(|p| format!("{} {}", p.name, p.version))
            .collect();
        wrong.push(format!("the lock holds `quick-xml` 0.38.4 (used by {users:?})"));
    }
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(wrong.join("; "))
    }
}

/// PH7: the lock resolves `phonenumber` at 0.3.10 or later in its 0.3 line, its `quick-xml` at 0.41 or later, and
/// holds no `quick-xml` 0.38.4. Run on the tree the gate builds.
#[test]
fn ph7_the_lock_holds_the_phone_library_at_0_3_10_or_later_its_quick_xml_at_0_41_or_later_and_no_quick_xml_0_38_4() {
    let lock = std::fs::read_to_string(root().join("Cargo.lock")).expect("the lock is read");
    if let Err(e) = lock_verdict(&lock) {
        panic!("PH7: {e}");
    }
}

/// The lock's check, held on its edges by fixtures: it fails on each line that does not hold, and passes the one
/// that does.
#[test]
fn ph7_the_locks_check_fails_on_each_line_and_passes_the_good_lock() {
    let pkg = |name: &str, version: &str, deps: &[&str]| {
        let mut s = format!("[[package]]\nname = \"{name}\"\nversion = \"{version}\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n");
        if !deps.is_empty() {
            s.push_str("dependencies = [\n");
            for d in deps {
                s.push_str(&format!(" \"{d}\",\n"));
            }
            s.push_str("]\n");
        }
        s.push('\n');
        s
    };
    let good = format!(
        "version = 4\n\n{}{}{}",
        pkg("phonenumber", "0.3.10+9.0.33", &["either", "quick-xml 0.41.0", "regex"]),
        pkg("quick-xml", "0.41.0", &["memchr"]),
        pkg("quick-xml", "0.42.0", &["memchr"]),
    );
    assert!(lock_verdict(&good).is_ok(), "the good lock passes: {:?}", lock_verdict(&good));
    let old = format!("version = 4\n\n{}{}", pkg("phonenumber", "0.3.9+9.0.21", &["quick-xml"]), pkg("quick-xml", "0.41.0", &[]));
    assert!(lock_verdict(&old).is_err(), "`phonenumber` 0.3.9 fails");
    let next = format!("version = 4\n\n{}{}", pkg("phonenumber", "0.4.0", &["quick-xml"]), pkg("quick-xml", "0.41.0", &[]));
    assert!(lock_verdict(&next).is_err(), "`phonenumber` 0.4 is not its 0.3 line");
    let old_xml = format!("version = 4\n\n{}{}", pkg("phonenumber", "0.3.10+9.0.33", &["quick-xml"]), pkg("quick-xml", "0.40.1", &[]));
    assert!(lock_verdict(&old_xml).is_err(), "its `quick-xml` 0.40 fails");
    let both = format!(
        "version = 4\n\n{}{}{}{}",
        pkg("phonenumber", "0.3.10+9.0.33", &["quick-xml 0.41.0"]),
        pkg("quick-xml", "0.38.4", &[]),
        pkg("quick-xml", "0.41.0", &[]),
        pkg("other-crate", "1.0.0", &["quick-xml 0.38.4"]),
    );
    assert!(lock_verdict(&both).is_err(), "`quick-xml` 0.38.4 anywhere in the lock fails");
    assert!(lock_verdict("version = 4\n").is_err(), "a lock without the library fails");
}

// ======================================================================= the manifests

/// Every manifest of the workspace: the root's and each crate's, with their paths.
fn workspace_manifests(root: &Path) -> Vec<(String, String)> {
    /// Folders that hold no manifest of ours: builds, the frontend's packages, the version control's and the tools'.
    const SKIPPED: [&str; 5] = ["target", "node_modules", ".git", ".claude", ".cargo"];
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        entries.sort();
        for p in entries {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if p.is_dir() {
                if !SKIPPED.contains(&name) {
                    walk(root, &p, out);
                }
            } else if name == "Cargo.toml" {
                if let Ok(text) = std::fs::read_to_string(&p) {
                    let rel = p.strip_prefix(root).unwrap_or(&p).display().to_string().replace('\\', "/");
                    out.push((rel, text));
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out
}

/// Every crate of ours is read, `sovereign-skills` (where the patterns live) and `sovereign-ai` among them, and the
/// crates outside `crates/` (the excluded WebAssembly skill) too: the check reads the library wherever it is named.
#[test]
fn ph7_the_manifests_read_are_every_crate_of_ours() {
    let read: Vec<String> = workspace_manifests(&root()).into_iter().map(|(p, _)| p).collect();
    for expected in [
        "Cargo.toml",
        "crates/sovereign-skills/Cargo.toml",
        "crates/sovereign-ai/Cargo.toml",
        "crates/sovereign-shell/Cargo.toml",
        "crates/sovereign-app/Cargo.toml",
        "skills/word-count-wasm/Cargo.toml",
    ] {
        assert!(read.iter().any(|p| p == expected), "PH7: the check reads {expected}: {read:?}");
    }
}

/// The requirement a manifest's line writes for `phonenumber`: `Some(None)` for `workspace = true`, `Some(Some(req))`
/// for a version requirement, `None` when the line does not name it as a dependency.
fn phone_requirement(line: &str) -> Option<Option<String>> {
    let code = line.split('#').next().unwrap_or("").trim();
    let (key, value) = code.split_once('=')?;
    let key = key.trim().trim_matches('"');
    let value = value.trim();
    // The dotted forms: `phonenumber.workspace = true`, `phonenumber.version = "…"`.
    match key {
        "phonenumber" => {}
        "phonenumber.workspace" => return Some(None),
        "phonenumber.version" => return Some(Some(value.trim_matches('"').to_string())),
        _ => return None,
    }
    if let Some(s) = value.strip_prefix('"') {
        return Some(Some(s.trim_end_matches('"').to_string()));
    }
    let squeezed: String = value.chars().filter(|c| !c.is_whitespace()).collect();
    if squeezed.contains("workspace=true") {
        return Some(None);
    }
    let at = value.find("version")?;
    let after = &value[at + "version".len()..];
    let q = after.find('"')?;
    let rest = &after[q + 1..];
    let end = rest.find('"')?;
    Some(Some(rest[..end].to_string()))
}

/// Whether a version requirement asks for 0.3.10 or later in the 0.3 line only.
fn requirement_holds(req: &str) -> bool {
    let parts: Vec<&str> = req.split(',').map(str::trim).filter(|p| !p.is_empty()).collect();
    let mut lowest_ok = false;
    let mut below_04 = false;
    for p in &parts {
        let (op, v) = match p {
            _ if p.starts_with(">=") => (">=", &p[2..]),
            _ if p.starts_with("<=") => ("<=", &p[2..]),
            _ if p.starts_with('>') => (">", &p[1..]),
            _ if p.starts_with('<') => ("<", &p[1..]),
            _ if p.starts_with('=') => ("=", &p[1..]),
            _ if p.starts_with('^') => ("^", &p[1..]),
            _ if p.starts_with('~') => ("~", &p[1..]),
            _ => ("^", &p[..]),
        };
        let Some((major, minor, patch)) = numbers(v.trim()) else { return false };
        let at_least = (major, minor, patch) >= (0, 3, 10);
        match op {
            // A caret or tilde on 0.3.x stays in the 0.3 line.
            "^" | "~" => {
                lowest_ok |= (major, minor) == (0, 3) && at_least;
                below_04 |= (major, minor) == (0, 3);
            }
            "=" => {
                lowest_ok |= (major, minor) == (0, 3) && at_least;
                below_04 |= (major, minor) == (0, 3);
            }
            ">=" => lowest_ok |= at_least && (major, minor) == (0, 3),
            ">" => lowest_ok |= (major, minor, patch) >= (0, 3, 9) && (major, minor) == (0, 3),
            "<" => below_04 |= (major, minor, patch) <= (0, 4, 0) && (major, minor, patch) > (0, 3, 10),
            "<=" => below_04 |= (major, minor) == (0, 3),
            _ => return false,
        }
    }
    lowest_ok && below_04
}

/// The manifests' verdict on PH7.
fn manifests_verdict(manifests: &[(String, String)]) -> Result<(), String> {
    let mut named = 0;
    let mut wrong = Vec::new();
    for (path, text) in manifests {
        // The table form, `[dependencies.phonenumber]` (or any `[….phonenumber]`): its `version` and `workspace`
        // lines are read as the inline form's.
        let mut in_table = false;
        for (n, line) in text.lines().enumerate() {
            let code = line.split('#').next().unwrap_or("").trim();
            if code.starts_with('[') {
                in_table = code.trim_end_matches(']').ends_with(".phonenumber");
                continue;
            }
            let read = if in_table {
                match code.split_once('=') {
                    Some((k, v)) if k.trim() == "version" => Some(Some(v.trim().trim_matches('"').to_string())),
                    Some((k, v)) if k.trim() == "workspace" && v.trim() == "true" => Some(None),
                    _ => None,
                }
            } else {
                phone_requirement(line)
            };
            match read {
                None => {}
                Some(None) => named += 1,
                Some(Some(req)) => {
                    named += 1;
                    if !requirement_holds(&req) {
                        wrong.push(format!("{path}:{}: `phonenumber = \"{req}\"` does not ask for 0.3.10 or later in its 0.3 line", n + 1));
                    }
                }
            }
        }
    }
    if named == 0 {
        return Err("no manifest of the workspace names `phonenumber`".into());
    }
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(wrong.join("; "))
    }
}

/// PH7: the manifests ask for `phonenumber` 0.3.10 or later in its 0.3 line. Run on the tree the gate builds.
#[test]
fn ph7_the_manifests_ask_for_the_phone_library_at_0_3_10_or_later_in_its_0_3_line() {
    if let Err(e) = manifests_verdict(&workspace_manifests(&root())) {
        panic!("PH7: {e}");
    }
}

/// The manifests' check, held on its edges by fixtures.
#[test]
fn ph7_the_manifests_check_reads_each_form_of_requirement() {
    let m = |text: &str| vec![("crates/x/Cargo.toml".to_string(), text.to_string())];
    for good in [
        "[dependencies]\nphonenumber = \"0.3.10\"\n",
        "[dependencies]\nphonenumber = \"^0.3.10\"\n",
        "[dependencies]\nphonenumber = \"~0.3.11\"\n",
        "[dependencies]\nphonenumber = { version = \"0.3.10\", default-features = false }\n",
        "[dependencies]\nphonenumber = \">=0.3.10, <0.4\"\n",
        "[dependencies]\nphonenumber = \"=0.3.10\"\n",
        "[dependencies.phonenumber]\nversion = \"0.3.12\"\n",
        "[dependencies]\nphonenumber.version = \"0.3.10\"\n",
    ] {
        assert!(manifests_verdict(&m(good)).is_ok(), "{good:?} holds: {:?}", manifests_verdict(&m(good)));
    }
    for bad in [
        "[dependencies]\nphonenumber = \"0.3.9\"\n",
        "[dependencies]\nphonenumber = \"0.3\"\n",
        "[dependencies]\nphonenumber = \">=0.3.10\"\n",
        "[dependencies]\nphonenumber = \"0.4\"\n",
        "[dependencies]\nphonenumber = \"*\"\n",
        "[dependencies]\nregex = \"1\"\n",
        "[dependencies.phonenumber]\nversion = \"0.3.9\"\n",
    ] {
        assert!(manifests_verdict(&m(bad)).is_err(), "{bad:?} fails");
    }
    let ws = vec![
        ("Cargo.toml".to_string(), "[workspace.dependencies]\nphonenumber = \"0.3.10\"\n".to_string()),
        ("crates/x/Cargo.toml".to_string(), "[dependencies]\nphonenumber = { workspace = true }\n".to_string()),
    ];
    assert!(manifests_verdict(&ws).is_ok(), "a workspace dependency holds: {:?}", manifests_verdict(&ws));
}

/// The library named in two crates, the patterns' and another: each requirement is read, and one that asks for too
/// little fails, naming its manifest, though the other holds.
#[test]
fn ph7_the_manifests_check_reads_the_library_in_every_crate_that_names_it() {
    let two = |skills: &str, ai: &str| {
        vec![
            ("crates/sovereign-skills/Cargo.toml".to_string(), format!("[dependencies]\nphonenumber = \"{skills}\"\n")),
            ("crates/sovereign-ai/Cargo.toml".to_string(), format!("[dependencies]\nphonenumber = \"{ai}\"\n")),
        ]
    };
    assert!(manifests_verdict(&two("0.3.10", "0.3.11")).is_ok(), "both hold: {:?}", manifests_verdict(&two("0.3.10", "0.3.11")));
    let e = manifests_verdict(&two("0.3.9", "0.3.10")).expect_err("the patterns' crate asking for 0.3.9 fails");
    assert!(e.contains("crates/sovereign-skills/Cargo.toml"), "the failure names the manifest: {e}");
    let e = manifests_verdict(&two("0.3.10", "0.3")).expect_err("another crate asking for 0.3 fails");
    assert!(e.contains("crates/sovereign-ai/Cargo.toml"), "the failure names the manifest: {e}");
    let only_skills = vec![("crates/sovereign-skills/Cargo.toml".to_string(), "[dependencies]\nphonenumber = \"0.3.10\"\n".to_string())];
    assert!(manifests_verdict(&only_skills).is_ok(), "the library named in the patterns' crate alone holds");
}
