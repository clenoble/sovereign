//! **CM29 — Mail's own files are written as Sovereign's sealed files are** (spec ch. 13, C-COMMS,
//! v2.0.287), its first part: « every file of a persona's mail area, the index, each kept message, the
//! accounts, the passwords kept on this device and the gate's consents, is written owner-only where the
//! system has modes, flushed to the disk before it takes the old file's place, under a temporary name no
//! other write uses, the folder flushed after. [...] No file of mail is written another way. » Its tests
//! line: « a scan of the mail crate's and the gate's sources finds no file written but through the
//! helper, with the list of what it read ».
//!
//! **The helper** is ch. 07's, *Private file writes*: `sovereign_crypto::fs_private::write_private` and
//! `write_private_new`. A call to either is « a write through the helper ».
//!
//! **The files read** (this test's reading of « the mail crate's and the gate's sources »): every `.rs`
//! file under `crates/sovereign-comms/src/` (the crate that holds mail: `mail/`, `gate/`, the email
//! channels, what the assistant and the hooks read of mail), except
//! - `survey.rs`: the mailbox survey writes one report at a path she chooses, outside her mail area
//!   (SV11), never a file of mail;
//! - `channels/signal.rs` and `channels/whatsapp.rs`: other channels than mail.
//!
//! Test files are left out (`*_tests.rs`, `tests.rs`, and what follows a `#[cfg(test)]` that opens a
//! `mod`), and so are line comments, as the LG1 scan (`mail_gate_lg1_source.rs`) reads them.
//!
//! **What writes a file another way** (the patterns): `fs::write` (std's and tokio's), `File::create`,
//! `File::options`, `OpenOptions`, `fs::copy`, `hard_link`, `NamedTempFile` and `persist(` (a temporary
//! file kept by the `tempfile` crate), and a `use` of `std::fs` or `tokio::fs` that brings `write` or
//! `copy` in by its bare name (a bare `File` is seen at its `File::create` or `File::options`). A rename
//! alone is not one: it moves a file, it writes none, and a temporary file renamed into place was written
//! by one of the above first (today's
//! `write_atomic`: `std::fs::write` to a temporary name, then a rename). Making a folder
//! (`create_dir_all`) is not a write of a file either.
//!
//! **The controls**, so that a scan that reads nothing, or sees nothing, cannot pass:
//! - the scanner, run on three small texts written here, finds today's kind of writer (a write to a
//!   temporary file then a rename), counts a call to the helper as one, and reads past a comment;
//! - the files that write mail's files today (`mail/mod.rs`, `mail/accounts.rs`, `mail/outgoing.rs`,
//!   `gate/consents.rs`) are among those read;
//! - the scan finds at least one write through the helper in what it read.
//!
//! **Its limits:** it reads names. A write under another name (an alias, a helper of another crate that
//! writes plainly) is not seen. Owner-only modes are held where they can be seen, after real writes, by
//! the shell's test `cm29_mail_files_tests.rs` (`cm29_every_kind_of_mail_file_is_owner_only_after_a_write`).
//!
//! No seam: it compiles today. **Today** the scan is red on `mail/mod.rs`'s `write_atomic` (`std::fs::write`
//! to a temporary name, then a rename), which the accounts' and the passwords' files go through as well,
//! and on `gate/consents.rs`'s own writer; and it finds no write through the helper.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this
//! file. A test that looks wrong is reported, not worked around.

use std::path::{Path, PathBuf};

fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

/// What writes a file another way than through the helper.
const WRITES_ANOTHER_WAY: &[&str] = &[
    "fs::write",
    "File::create",
    "File::options",
    "OpenOptions",
    "fs::copy",
    "hard_link",
    "NamedTempFile",
    "persist(",
];

/// A write through the helper.
const THROUGH_THE_HELPER: &[&str] = &["write_private(", "write_private_new("];

/// The names a `use` of `std::fs` or `tokio::fs` must not bring in bare.
const BARE_NAMES: &[&str] = &["write", "copy"];

/// The non-test code of a file: what precedes a `#[cfg(test)]` that opens a `mod`, without line
/// comments (as `mail_gate_lg1_source.rs` reads it).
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
    lines[..end]
        .iter()
        .map(|l| match l.find("//") {
            Some(i) => &l[..i],
            None => l,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Every `.rs` file under `dir`, test files and `skip` left out.
fn sources(dir: &Path, skip: &dyn Fn(&Path) -> bool) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else { return out };
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if skip(&p) {
            continue;
        }
        if p.is_dir() {
            out.extend(sources(&p, skip));
        } else if p.extension().is_some_and(|x| x == "rs") {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            if name.ends_with("_tests.rs") || name == "tests.rs" {
                continue;
            }
            let text = std::fs::read_to_string(&p).unwrap_or_default();
            out.push((p, non_test_code(&text)));
        }
    }
    out
}

/// A `use` of `std::fs` or `tokio::fs` that brings one of `BARE_NAMES` in by its bare name.
fn bare_use(line: &str) -> bool {
    let t = line.trim();
    if !t.starts_with("use ") && !t.starts_with("pub use ") && !t.starts_with("pub(crate) use ") {
        return false;
    }
    let Some(at) = t.find("std::fs::").or_else(|| t.find("tokio::fs::")) else { return false };
    let rest = &t[at..];
    let rest = rest.split_once("fs::").map(|(_, r)| r).unwrap_or("");
    let names: Vec<&str> = rest
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|s| !s.is_empty())
        .collect();
    names.iter().any(|n| BARE_NAMES.contains(n))
}

/// What the scan found in `read`: the places that write another way, and the writes through the helper.
fn scan(read: &[(PathBuf, String)], root: &Path) -> (Vec<String>, Vec<String>) {
    let mut another_way = Vec::new();
    let mut helper = Vec::new();
    for (path, code) in read {
        let shown = path.strip_prefix(root).unwrap_or(path).display().to_string();
        for (n, line) in code.lines().enumerate() {
            let place = || format!("{shown}:{}: {}", n + 1, line.trim());
            if WRITES_ANOTHER_WAY.iter().any(|p| line.contains(p)) || bare_use(line) {
                another_way.push(place());
            }
            if THROUGH_THE_HELPER.iter().any(|p| line.contains(p)) {
                helper.push(place());
            }
        }
    }
    (another_way, helper)
}

/// The control: the scanner, run on texts written here, sees today's kind of writer, a helper's write,
/// and reads past a comment.
#[test]
fn cm29_the_scan_sees_a_plain_write_and_a_write_through_the_helper() {
    let root = PathBuf::from("control");
    let plain = "fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), E> {\n    let tmp = path.with_extension(\"tmp\");\n    std::fs::write(&tmp, bytes)?;\n    std::fs::rename(&tmp, path)?;\n    Ok(())\n}\n";
    let opened = "use std::fs::{self, write};\nfn keep(p: &Path) { let mut f = std::fs::OpenOptions::new().write(true).open(p).unwrap(); }\n";
    let helper = "fn save(&self) -> Result<(), E> {\n    // std::fs::write(&tmp, bytes) was the old way\n    sovereign_crypto::fs_private::write_private(&self.path, &sealed)?;\n    Ok(())\n}\n";
    let read = vec![
        (root.join("plain.rs"), non_test_code(plain)),
        (root.join("opened.rs"), non_test_code(opened)),
        (root.join("helper.rs"), non_test_code(helper)),
    ];
    let (another_way, through) = scan(&read, &root);
    assert!(
        another_way.iter().any(|p| p.starts_with("plain.rs:3:")),
        "the control: a write to a temporary file then a rename is seen: {another_way:?}"
    );
    assert!(
        another_way.iter().any(|p| p.starts_with("opened.rs:1:")) && another_way.iter().any(|p| p.starts_with("opened.rs:2:")),
        "the control: a bare `write` brought in by a `use`, and an `OpenOptions`, are seen: {another_way:?}"
    );
    assert!(
        !another_way.iter().any(|p| p.starts_with("helper.rs")),
        "the control: a comment is read past, and a write through the helper is not a write another way: {another_way:?}"
    );
    assert_eq!(through.len(), 1, "the control: the helper's write is counted once: {through:?}");
}

#[test]
fn cm29_no_file_of_mail_is_written_but_through_the_protected_helper() {
    let root = crates();
    let src = root.join("sovereign-comms").join("src");
    let left_out = [src.join("survey.rs"), src.join("channels").join("signal.rs"), src.join("channels").join("whatsapp.rs")];
    let skip = move |p: &Path| left_out.iter().any(|l| l == p);
    let read = sources(&src, &skip);

    let list: Vec<String> = read.iter().map(|(p, _)| p.strip_prefix(&root).unwrap_or(p).display().to_string().replace('\\', "/")).collect();
    println!("CM29 scan, the files read ({}):\n{}", list.len(), list.join("\n"));

    for must in ["mail/mod.rs", "mail/accounts.rs", "mail/outgoing.rs", "gate/consents.rs"] {
        assert!(
            list.iter().any(|l| l.ends_with(&format!("sovereign-comms/src/{must}"))),
            "the control: `{must}`, which writes mail's files today, is among the files read:\n{}",
            list.join("\n")
        );
    }

    let (another_way, through) = scan(&read, &root);
    println!("CM29 scan, the writes through the helper ({}):\n{}", through.len(), through.join("\n"));
    assert!(
        another_way.is_empty(),
        "CM29: no file of mail is written another way than through the protected helper (ch. 07, `fs_private::write_private` \
         or `write_private_new`); {} places write another way:\n{}\n\nThe files read ({}):\n{}",
        another_way.len(),
        another_way.join("\n"),
        list.len(),
        list.join("\n")
    );
    assert!(
        !through.is_empty(),
        "CM29, the control: the scan finds at least one write through the helper in the files read ({}):\n{}",
        list.len(),
        list.join("\n")
    );
}
