//! A scripted submission server, for the tests of sending (C-SEND): SMTP over implicit TLS (the
//! connection is TLS from its first byte, as on port 465), small and recording.
//!
//! It speaks enough SMTP (RFC 5321) and SMTP AUTH (RFC 4954, `PLAIN` and `LOGIN`) for a real
//! client to run against it, and it records what it receives once decrypted: every byte, each
//! command line, the argument of each greeting (`EHLO` or `HELO`), each login, and each message's
//! envelope and bytes as the standard delivers them (the dot-stuffing undone, the final `.` line
//! taken off).
//!
//! **Scripted on request** (the tests of SN9): it may refuse every login, refuse one recipient,
//! refuse a message once its data is read, or close the connection once a message's data is read,
//! before its last answer. Nothing of this changes how it answers a test that does not ask for it.
//!
//! **Honest** where the difference could hide a fault: no message is taken before a login that
//! succeeded; a message with no recipient accepted is refused; `RSET` forgets the transaction; a
//! command it does not know is answered `502` after it is recorded.
//!
//! Each connection's reads are bounded, so a client that stops answering never holds a test.

#![allow(dead_code)]

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::Engine;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

use crate::gate_support::Chain;

/// What the server says it can do, after its name.
pub const EXTENSIONS: [&str; 4] = ["AUTH PLAIN LOGIN", "8BITMIME", "SMTPUTF8", "SIZE 52428800"];

/// How long the server waits for each read of a connection.
const READ_BOUND: Duration = Duration::from_secs(30);

/// One message the server read whole: its connection's greeting, the login, the envelope and the
/// message's bytes as delivered (dot-stuffing undone, the final `.` line taken off).
#[derive(Clone, Debug, Default)]
pub struct Received {
    /// The argument of the connection's `EHLO` (or `HELO`), as sent.
    pub greeting: Option<String>,
    /// The login the connection authenticated with.
    pub login: Option<String>,
    /// The address of `MAIL FROM`, between its angle brackets.
    pub mail_from: Option<String>,
    /// The addresses of the `RCPT TO` it accepted, between their angle brackets, in order.
    pub rcpt_to: Vec<String>,
    /// The message, as delivered.
    pub data: Vec<u8>,
    /// Whether the server answered its data with `250` (accepted).
    pub accepted: bool,
}

#[derive(Default)]
struct Script {
    refuse_login: bool,
    refuse_recipient: Option<String>,
    refuse_message: bool,
    cut_before_last_answer: bool,
}

#[derive(Default)]
struct State {
    users: HashMap<String, String>,
    script: Script,
    /// TCP connections accepted.
    connections: usize,
    /// TLS handshakes completed on the server's side.
    handshakes: usize,
    /// Every byte received once decrypted, all connections.
    clear: Vec<u8>,
    /// Every command line, as received (without its CRLF), all connections. An `AUTH` line's
    /// credentials are recorded as sent.
    commands: Vec<String>,
    greetings: Vec<String>,
    /// Each login tried: the user and the password it carried, and whether it was accepted.
    logins: Vec<(String, String, bool)>,
    /// Every message read whole, accepted or not.
    received: Vec<Received>,
}

/// The scripted submission server.
pub struct SmtpServer {
    pub host: String,
    pub addr: SocketAddr,
    state: Arc<Mutex<State>>,
}

fn acceptor(chain: &Chain) -> TlsAcceptor {
    let certs: Vec<CertificateDer<'static>> = chain.certs.iter().map(|c| CertificateDer::from(c.clone())).collect();
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(chain.key.clone()));
    let cfg = rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .expect("protocol versions")
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .expect("server certificate");
    TlsAcceptor::from(Arc::new(cfg))
}

impl SmtpServer {
    /// Starts the server on an ephemeral loopback port, presenting `chain` for `host`.
    pub async fn start(host: &str, chain: Chain) -> SmtpServer {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().unwrap();
        let state = Arc::new(Mutex::new(State::default()));
        let acceptor = acceptor(&chain);
        let (st, name) = (state.clone(), host.to_string());
        tokio::spawn(async move {
            loop {
                let Ok((tcp, _)) = listener.accept().await else { break };
                st.lock().unwrap().connections += 1;
                let (acceptor, st2, name2) = (acceptor.clone(), st.clone(), name.clone());
                tokio::spawn(async move {
                    let Ok(Ok(tls)) = tokio::time::timeout(READ_BOUND, acceptor.accept(tcp)).await else { return };
                    st2.lock().unwrap().handshakes += 1;
                    let _ = serve(tls, st2, &name2).await;
                });
            }
        });
        SmtpServer { host: host.to_string(), addr, state }
    }

    pub fn port(&self) -> u16 {
        self.addr.port()
    }

    /// A mailbox that may log in with `password`.
    pub fn add_user(&self, user: &str, password: &str) {
        self.state.lock().unwrap().users.insert(user.to_string(), password.to_string());
    }

    /// From now on, every login is refused (`535`).
    pub fn refuse_login(&self) {
        self.state.lock().unwrap().script.refuse_login = true;
    }

    /// From now on, `RCPT TO` naming `address` (compared without case) is refused (`550`).
    pub fn refuse_recipient(&self, address: &str) {
        self.state.lock().unwrap().script.refuse_recipient = Some(address.to_string());
    }

    /// From now on, a message whose data is read whole is refused (`554`).
    pub fn refuse_message(&self) {
        self.state.lock().unwrap().script.refuse_message = true;
    }

    /// From now on, once a message's data is read whole, the connection is closed before the
    /// server's last answer: the client never learns whether the message was taken.
    pub fn cut_before_last_answer(&self) {
        self.state.lock().unwrap().script.cut_before_last_answer = true;
    }

    /// TCP connections accepted.
    pub fn connections(&self) -> usize {
        self.state.lock().unwrap().connections
    }

    pub fn handshakes(&self) -> usize {
        self.state.lock().unwrap().handshakes
    }

    /// Every byte received once decrypted.
    pub fn clear_bytes(&self) -> Vec<u8> {
        self.state.lock().unwrap().clear.clone()
    }

    pub fn commands(&self) -> Vec<String> {
        self.state.lock().unwrap().commands.clone()
    }

    /// The argument of each greeting, in order.
    pub fn greetings(&self) -> Vec<String> {
        self.state.lock().unwrap().greetings.clone()
    }

    /// Each login tried: user, password, accepted.
    pub fn logins(&self) -> Vec<(String, String, bool)> {
        self.state.lock().unwrap().logins.clone()
    }

    /// Every message read whole, accepted or not.
    pub fn received(&self) -> Vec<Received> {
        self.state.lock().unwrap().received.clone()
    }

    /// The messages the server accepted.
    pub fn accepted(&self) -> Vec<Received> {
        self.received().into_iter().filter(|r| r.accepted).collect()
    }

    /// The one message the server accepted; the test fails if there is not exactly one.
    pub fn the_accepted(&self) -> Received {
        let all = self.accepted();
        assert_eq!(all.len(), 1, "expected the submission server to have accepted exactly one message, it accepted {}", all.len());
        all.into_iter().next().unwrap()
    }
}

/// A connection's reader: bytes kept between reads, every byte recorded.
struct Conn<S> {
    tls: S,
    buf: Vec<u8>,
    state: Arc<Mutex<State>>,
}

impl<S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin> Conn<S> {
    async fn more(&mut self) -> std::io::Result<bool> {
        let mut chunk = [0u8; 8192];
        let n = match tokio::time::timeout(READ_BOUND, self.tls.read(&mut chunk)).await {
            Ok(r) => r?,
            Err(_) => return Ok(false),
        };
        if n == 0 {
            return Ok(false);
        }
        self.state.lock().unwrap().clear.extend_from_slice(&chunk[..n]);
        self.buf.extend_from_slice(&chunk[..n]);
        Ok(true)
    }

    /// One line, without its CRLF; `None` when the connection ends first.
    async fn line(&mut self) -> std::io::Result<Option<String>> {
        loop {
            if let Some(i) = self.buf.windows(2).position(|w| w == b"\r\n") {
                let line: Vec<u8> = self.buf.drain(..i + 2).take(i).collect();
                return Ok(Some(String::from_utf8_lossy(&line).into_owned()));
            }
            if !self.more().await? {
                return Ok(None);
            }
        }
    }

    /// A message's data up to its final `.` line, the dot-stuffing undone; `None` when the
    /// connection ends first.
    async fn data(&mut self) -> std::io::Result<Option<Vec<u8>>> {
        loop {
            if self.buf.starts_with(b".\r\n") {
                self.buf.drain(..3);
                return Ok(Some(Vec::new()));
            }
            if let Some(i) = self.buf.windows(5).position(|w| w == b"\r\n.\r\n") {
                let raw: Vec<u8> = self.buf.drain(..i + 5).take(i + 2).collect();
                return Ok(Some(undo_dot_stuffing(&raw)));
            }
            if !self.more().await? {
                return Ok(None);
            }
        }
    }

    async fn say(&mut self, text: &str) -> std::io::Result<()> {
        self.tls.write_all(text.as_bytes()).await?;
        self.tls.flush().await
    }
}

/// Lines that begin with a dot lose one (RFC 5321, §4.5.2). Lines end with CRLF; a lone CR or LF is
/// part of its line.
fn undo_dot_stuffing(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len());
    let mut at_line_start = true;
    let mut i = 0;
    while i < raw.len() {
        if at_line_start && raw[i] == b'.' {
            i += 1;
            at_line_start = false;
            continue;
        }
        at_line_start = false;
        out.push(raw[i]);
        if raw[i] == b'\n' && i > 0 && raw[i - 1] == b'\r' {
            at_line_start = true;
        }
        i += 1;
    }
    out
}

/// The address between the first `<` and the `>` after it.
fn bracketed(arg: &str) -> String {
    match (arg.find('<'), arg.find('>')) {
        (Some(a), Some(b)) if a < b => arg[a + 1..b].to_string(),
        _ => arg.trim().to_string(),
    }
}

fn b64(text: &str) -> String {
    let bytes = base64::engine::general_purpose::STANDARD.decode(text.trim()).unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}

async fn serve<S>(tls: S, state: Arc<Mutex<State>>, host: &str) -> std::io::Result<()>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
{
    let mut c = Conn { tls, buf: Vec::new(), state: state.clone() };
    c.say(&format!("220 {host} ESMTP the tests' submission server\r\n")).await?;
    let mut greeting: Option<String> = None;
    let mut login: Option<String> = None;
    let mut tx = Received::default();
    while let Some(line) = c.line().await? {
        state.lock().unwrap().commands.push(line.clone());
        let (verb, arg) = match line.split_once(' ') {
            Some((v, a)) => (v.to_ascii_uppercase(), a.to_string()),
            None => (line.to_ascii_uppercase(), String::new()),
        };
        match verb.as_str() {
            "EHLO" | "HELO" => {
                greeting = Some(arg.clone());
                state.lock().unwrap().greetings.push(arg);
                tx = Received::default();
                if verb == "EHLO" {
                    let mut answer = format!("250-{host}\r\n");
                    for (i, e) in EXTENSIONS.iter().enumerate() {
                        let sep = if i + 1 == EXTENSIONS.len() { ' ' } else { '-' };
                        answer.push_str(&format!("250{sep}{e}\r\n"));
                    }
                    c.say(&answer).await?;
                } else {
                    c.say(&format!("250 {host}\r\n")).await?;
                }
            }
            "AUTH" => {
                let mut parts = arg.split_whitespace();
                let mechanism = parts.next().unwrap_or("").to_ascii_uppercase();
                let initial = parts.next().map(str::to_string);
                let (user, password) = match mechanism.as_str() {
                    "PLAIN" => {
                        let response = match initial {
                            Some(r) => r,
                            None => {
                                c.say("334 \r\n").await?;
                                match c.line().await? {
                                    Some(l) => l,
                                    None => return Ok(()),
                                }
                            }
                        };
                        let decoded = b64(&response);
                        let mut fields = decoded.split('\0');
                        let _authzid = fields.next();
                        (fields.next().unwrap_or("").to_string(), fields.next().unwrap_or("").to_string())
                    }
                    "LOGIN" => {
                        let user = match initial {
                            Some(u) => b64(&u),
                            None => {
                                c.say("334 VXNlcm5hbWU6\r\n").await?;
                                match c.line().await? {
                                    Some(l) => b64(&l),
                                    None => return Ok(()),
                                }
                            }
                        };
                        c.say("334 UGFzc3dvcmQ6\r\n").await?;
                        let password = match c.line().await? {
                            Some(l) => b64(&l),
                            None => return Ok(()),
                        };
                        (user, password)
                    }
                    _ => {
                        c.say("504 5.5.4 Unrecognized authentication type\r\n").await?;
                        continue;
                    }
                };
                let ok = {
                    let st = state.lock().unwrap();
                    !st.script.refuse_login && st.users.get(&user).is_some_and(|p| *p == password)
                };
                state.lock().unwrap().logins.push((user.clone(), password, ok));
                if ok {
                    login = Some(user);
                    c.say("235 2.7.0 Authentication successful\r\n").await?;
                } else {
                    c.say("535 5.7.8 Authentication credentials invalid\r\n").await?;
                }
            }
            "MAIL" => {
                if login.is_none() {
                    c.say("530 5.7.0 Authentication required\r\n").await?;
                    continue;
                }
                tx = Received { greeting: greeting.clone(), login: login.clone(), ..Received::default() };
                tx.mail_from = Some(bracketed(&arg));
                c.say("250 2.1.0 Ok\r\n").await?;
            }
            "RCPT" => {
                if tx.mail_from.is_none() {
                    c.say("503 5.5.1 Error: need MAIL command\r\n").await?;
                    continue;
                }
                let address = bracketed(&arg);
                let refused = state
                    .lock()
                    .unwrap()
                    .script
                    .refuse_recipient
                    .as_ref()
                    .is_some_and(|r| r.eq_ignore_ascii_case(&address));
                if refused {
                    c.say(&format!("550 5.1.1 <{address}>: Recipient address rejected: User unknown\r\n")).await?;
                } else {
                    tx.rcpt_to.push(address);
                    c.say("250 2.1.5 Ok\r\n").await?;
                }
            }
            "DATA" => {
                if tx.mail_from.is_none() || tx.rcpt_to.is_empty() {
                    c.say("554 5.5.1 Error: no valid recipients\r\n").await?;
                    continue;
                }
                c.say("354 End data with <CR><LF>.<CR><LF>\r\n").await?;
                let Some(data) = c.data().await? else { return Ok(()) };
                let (cut, refuse) = {
                    let st = state.lock().unwrap();
                    (st.script.cut_before_last_answer, st.script.refuse_message)
                };
                let mut done = std::mem::take(&mut tx);
                done.data = data;
                done.accepted = !cut && !refuse;
                state.lock().unwrap().received.push(done);
                if cut {
                    // The connection ends here, before the answer that says whether the message
                    // was taken.
                    let _ = c.tls.shutdown().await;
                    return Ok(());
                }
                if refuse {
                    c.say("554 5.7.1 Message rejected\r\n").await?;
                } else {
                    c.say("250 2.0.0 Ok: queued\r\n").await?;
                }
            }
            "RSET" => {
                tx = Received::default();
                c.say("250 2.0.0 Ok\r\n").await?;
            }
            "NOOP" => c.say("250 2.0.0 Ok\r\n").await?,
            "QUIT" => {
                c.say("221 2.0.0 Bye\r\n").await?;
                return Ok(());
            }
            _ => c.say("502 5.5.2 Error: command not recognized\r\n").await?,
        }
    }
    Ok(())
}
