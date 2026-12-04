//! **CM8 — the mail parser leaves the reading path, but for the date** (spec ch. 13, C-COMMS, CM8,
//! read at v2.0.221):
//!
//! « in a value, only the needed parameters are read, the first occurrence of each, in one pass, by
//! Sovereign's own reader; […] the mail parser leaves the reading path: a leaf's body is decoded by
//! Sovereign (its transfer encoding, then its charset); the one call kept is the date's, handed the
//! `Date` value only, within its bound. »
//!
//! A source scan, as the shell's scans of step L4a are (`crates/sovereign-shell/tests/c_comms_l4a_scans.rs`):
//! every place of this crate's code that names the mail parser (`mailparse`) is listed, and the only
//! one allowed is a call of its date reading (`mailparse::dateparse(`). The behaviours of the same
//! lines (the needed fields and parameters, the bounds, the date within its bound) are held in
//! `tests/mail_engine/cm8_header_needed_only.rs`.
//!
//! **The files read:** every `.rs` file under `crates/sovereign-comms/src/`, the crate's tests inside
//! it included (a test module is code of the crate too, and none needs the parser). Line and block
//! comments are left out, and so is the text of string and character literals (a word in a message
//! or a doc is not a call).
//!
//! **Readings of this test's, not the contract's words** (the implementer may report one as wrong,
//! not edit it):
//! - « Leaves the reading path » is read as: no line of the crate's code names the parser but to call
//!   its date reading. An import of the parser (`use mailparse::…`), a type of it, a function of it
//!   other than `dateparse`, or a path to it through another name (`extern crate mailparse as …`) is a
//!   place not allowed. The parser may stay a dependency, for the date.
//! - « Handed the `Date` value only, within its bound » is not read here (a scan cannot see what a call
//!   is handed); the date's bound is held by its behaviour, in the file above.
//!
//! **Its limits:** it reads names. A parser reached under another crate's name, or a function of
//! another crate that parses a message for this one, is not seen.
//!
//! **Seams:** none.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::path::{Path, PathBuf};

/// The text of `src` with comments, and the text of string and character literals, replaced by
/// spaces; line breaks kept, so that a line number still names its line.
fn code_only(src: &str) -> String {
    let c: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    let blank = |out: &mut String, ch: char| out.push(if ch == '\n' { '\n' } else { ' ' });
    while i < c.len() {
        let ch = c[i];
        let next = c.get(i + 1).copied();
        if ch == '/' && next == Some('/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if ch == '/' && next == Some('*') {
            // Block comments nest in Rust.
            let mut depth = 0;
            while i < c.len() {
                if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                    depth += 1;
                    out.push_str("  ");
                    i += 2;
                } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    out.push_str("  ");
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    blank(&mut out, c[i]);
                    i += 1;
                }
            }
            continue;
        }
        // A raw string: r"…", r#"…"#, br"…".
        let raw_start = if ch == 'r' && (next == Some('"') || next == Some('#')) && (i == 0 || !is_ident(c[i - 1])) {
            Some(i + 1)
        } else if ch == 'b' && next == Some('r') && matches!(c.get(i + 2), Some('"') | Some('#')) && (i == 0 || !is_ident(c[i - 1])) {
            Some(i + 2)
        } else {
            None
        };
        if let Some(mut j) = raw_start {
            let mut hashes = 0;
            while c.get(j) == Some(&'#') {
                hashes += 1;
                j += 1;
            }
            if c.get(j) == Some(&'"') {
                for k in i..=j {
                    blank(&mut out, c[k]);
                }
                j += 1;
                loop {
                    if j >= c.len() {
                        break;
                    }
                    if c[j] == '"' && (0..hashes).all(|h| c.get(j + 1 + h) == Some(&'#')) {
                        for _ in 0..=hashes {
                            out.push(' ');
                        }
                        j += 1 + hashes;
                        break;
                    }
                    blank(&mut out, c[j]);
                    j += 1;
                }
                i = j;
                continue;
            }
        }
        if ch == '"' {
            out.push(' ');
            i += 1;
            while i < c.len() && c[i] != '"' {
                if c[i] == '\\' && i + 1 < c.len() {
                    blank(&mut out, c[i]);
                    i += 1;
                }
                blank(&mut out, c[i]);
                i += 1;
            }
            out.push(' ');
            i += 1;
            continue;
        }
        if ch == '\'' {
            // A character literal ('a', '\n', '\u{e9}'), not a lifetime ('a in <'a>).
            let close = if next == Some('\\') {
                (i + 2..c.len().min(i + 12)).find(|&k| c[k] == '\'')
            } else if c.get(i + 2) == Some(&'\'') {
                Some(i + 2)
            } else {
                None
            };
            if let Some(k) = close {
                for _ in i..=k {
                    out.push(' ');
                }
                i = k + 1;
                continue;
            }
        }
        out.push(ch);
        i += 1;
    }
    out
}

fn is_ident(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let p = e.unwrap().path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Every place where the code names `word` as a whole identifier: (file, line, the line's code).
fn places(word: &str) -> Vec<(String, usize, String, String)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    files.sort();
    assert!(files.len() > 10, "setup: the crate's sources are found ({} files under {})", files.len(), src.display());
    let mut out = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        let code = code_only(&text);
        let rel = f.strip_prefix(&src).unwrap().to_string_lossy().replace('\\', "/");
        for (n, line) in code.lines().enumerate() {
            let mut from = 0;
            while let Some(at) = line[from..].find(word) {
                let a = from + at;
                let b = a + word.len();
                let before = line[..a].chars().next_back();
                let after = line[b..].chars().next();
                if !before.is_some_and(is_ident) && !after.is_some_and(is_ident) {
                    out.push((rel.clone(), n + 1, line[b..].to_string(), line.trim().to_string()));
                }
                from = b;
            }
        }
    }
    out
}

#[test]
fn cm8_the_scan_reads_code_not_comments_or_literals() {
    let src = "// mailparse::parse_mail(x)\n/* mailparse /* nested */ mailparse::x */ let s = \"mailparse::parse_mail\";\n\
               let r = r#\"mailparse::y\"#; let c = 'm'; fn f<'a>(x: &'a str) {}\nmailparse::dateparse(v);\n";
    let code = code_only(src);
    assert_eq!(code.lines().count(), src.lines().count(), "line breaks are kept");
    assert_eq!(code.matches("mailparse").count(), 1, "only the call outside comments and literals is code: {code:?}");
    assert!(code.contains("fn f<'a>(x: &'a str)"), "a lifetime is code: {code:?}");
}

/// CM8: « the mail parser leaves the reading path […]; the one call kept is the date's ».
#[test]
fn cm8_the_mail_parser_is_called_only_for_the_date() {
    let all = places("mailparse");
    let not_allowed: Vec<String> = all
        .iter()
        .filter(|(_, _, after, _)| !after.trim_start().starts_with("::") || !after.trim_start()[2..].trim_start().starts_with("dateparse"))
        .map(|(f, n, _, line)| format!("{f}:{n}: {line}"))
        .collect();
    assert!(
        not_allowed.is_empty(),
        "CM8: the mail parser is named on the reading path other than to read a date ({} places):\n{}",
        not_allowed.len(),
        not_allowed.join("\n")
    );
    // Its date reading named under another name would escape the line above.
    let aliased: Vec<String> =
        places("dateparse").iter().filter(|(_, _, _, line)| !line.contains("mailparse")).map(|(f, n, _, line)| format!("{f}:{n}: {line}")).collect();
    assert!(aliased.is_empty(), "the date's reading is reached other than as the mail parser's call: {aliased:?}");
}
