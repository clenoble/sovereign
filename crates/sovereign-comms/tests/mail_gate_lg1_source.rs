//! **LG1 — Mail reaches the network only through the gate** (spec ch. 02, *Network egress*,
//! specified 2026-11-26): « The mail engine opens no socket of its own: it asks the gate for a
//! connection, and the gate opens it. A source scan holds that no code of the mail engine, nor of
//! the crates it links for mail, opens a TCP or TLS connection outside the gate. »
//!
//! **The files read:** every `.rs` file under
//! - `crates/sovereign-comms/src/` (the mail engine, wherever it is placed in the crate), except
//!   the gate's own module, `src/gate.rs` or `src/gate/`;
//! - `crates/sovereign-core/src/` and `crates/sovereign-db/src/`, the workspace's crates the mail
//!   engine links.
//!
//! Test files are left out (`*_tests.rs`, `tests.rs`, and what follows a `#[cfg(test)]` that opens a
//! `mod`), and so are line comments.
//!
//! **What opens a connection** (the patterns): `TcpStream::connect`, `TcpStream::from_std`,
//! `std::net::TcpStream`, `TcpSocket`, `UdpSocket`, `TlsConnector` (native-tls, tokio-native-tls,
//! tokio-rustls), `ClientConnection` (rustls), and the sending library's transports, which open
//! their own connections (`SmtpTransport`, which also matches `AsyncSmtpTransport`).
//!
//! **Its limits:** it reads names. A connection opened under another name (a library's own
//! `connect` helper, a re-export under an alias) is not seen, and the third-party crates themselves
//! are not read. The behavioural half of LG1 is `mail_gate` (the gate's API) and
//! `mail_gate_lg1_engine.rs` (the engine driven through a refusing gate).
//!
//! No seam: it compiles today, and it is red today for the contract's reason. Today's
//! `channels/email.rs` opens its own IMAP connection (`TcpStream::connect`, `TlsConnector`) and its
//! own SMTP transport.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::path::{Path, PathBuf};

fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

const OPENS_A_CONNECTION: &[&str] = &[
    "TcpStream::connect",
    "TcpStream::from_std",
    "std::net::TcpStream",
    "TcpSocket",
    "UdpSocket",
    "TlsConnector",
    "ClientConnection",
    "SmtpTransport",
];

/// The non-test code of a file: what precedes a `#[cfg(test)]` that opens a `mod`, without line
/// comments.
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
    for e in rd.flatten() {
        let p = e.path();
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

#[test]
fn lg1_no_code_of_the_mail_engine_nor_of_the_crates_it_links_opens_a_connection_outside_the_gate() {
    let root = crates();
    let comms_src = root.join("sovereign-comms").join("src");
    let gate_file = comms_src.join("gate.rs");
    let gate_dir = comms_src.join("gate");
    let is_gate = move |p: &Path| p == gate_file.as_path() || p == gate_dir.as_path();

    let mut read = Vec::new();
    read.extend(sources(&comms_src, &is_gate));
    read.extend(sources(&root.join("sovereign-core").join("src"), &|_| false));
    read.extend(sources(&root.join("sovereign-db").join("src"), &|_| false));

    assert!(
        read.iter().any(|(p, code)| p.starts_with(&comms_src) && code.to_lowercase().contains("imap")),
        "the control: the mail engine's files (those that speak IMAP) are among those read"
    );
    assert!(read.len() > 20, "the control: the three crates' sources are read ({} files)", read.len());

    let mut found = Vec::new();
    for (path, code) in &read {
        for (n, line) in code.lines().enumerate() {
            for pat in OPENS_A_CONNECTION {
                if line.contains(pat) {
                    found.push(format!(
                        "{}:{}: {}",
                        path.strip_prefix(&root).unwrap_or(path).display(),
                        n + 1,
                        line.trim()
                    ));
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "code outside the gate opens a connection ({} places):\n{}",
        found.len(),
        found.join("\n")
    );
}
