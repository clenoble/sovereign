//! What the mail gate's tests stand on: test certificate authorities made in the test, a local TLS
//! server that records what it receives once decrypted, a raw listener that counts connections and
//! keeps the first bytes, a name resolver the test controls, and a recording log.
//!
//! Nothing here leaves loopback: every name the tests use ends in `.test` (reserved, never resolved
//! on the network) and is answered by the test's own resolver.

#![allow(dead_code)]

use std::collections::HashMap;
use std::future::Future;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rcgen::{
    BasicConstraints, Certificate, CertificateParams, DistinguishedName, DnType, IsCa, KeyPair,
    KeyUsagePurpose,
};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

use sovereign_comms::gate::{
    ConsentId, ConsentStore, Gate, GateConfig, GateLog, GateLogLine, PinnedProvider, Purpose,
    Request, Resolver, Roots, Server, Timeouts,
};
use sovereign_core::auth::PersonaKind;

// ---------------------------------------------------------------------------------------------
// Names and values
// ---------------------------------------------------------------------------------------------

/// The persona whose session is open in most tests.
pub const A: PersonaKind = PersonaKind::Primary;
/// The other persona.
pub const B: PersonaKind = PersonaKind::Duress;
/// Each persona's key for its consents' store (in the app, derived at its login).
pub const KEY_A: [u8; 32] = [0xA1; 32];
pub const KEY_B: [u8; 32] = [0xB2; 32];

/// A provider in the gate's pinned list (the test's list, standing in for Gmail or Fastmail).
pub const PINNED_HOST: &str = "imap.pinned.test";
/// A provider not in the list: pinned at its first connection.
pub const OTHER_HOST: &str = "imap.other.test";
/// A name no certificate of the tests is issued for, except the one made to be presented wrongly.
pub const ELSEWHERE_HOST: &str = "imap.elsewhere.test";

/// What the test writes as the person's credential once the gate hands it a stream.
pub const CREDENTIAL: &str = "S3cret-app-password-for-the-gate-tests";
/// What the test server answers as a mail's content.
pub const CONTENT: &str = "CONTENT-MARKER the subject of a private mail";

pub const GREETING: &[u8] = b"* OK the gate tests' server is ready\r\n";

/// The bounds the tests give the gate: short, so a missing bound shows within a test's time.
pub fn short_timeouts() -> Timeouts {
    Timeouts {
        resolve: Duration::from_millis(800),
        connect: Duration::from_millis(1500),
        read: Duration::from_millis(800),
    }
}

/// How long a test waits for anything to land on a listener before it says nothing came.
pub async fn settle() {
    tokio::time::sleep(Duration::from_millis(400)).await;
}

/// Awaits `f`, failing the test if it takes longer than `secs`: a gate with no bound must fail a
/// test, not hang it.
pub async fn within<F: Future>(secs: u64, what: &str, f: F) -> F::Output {
    match tokio::time::timeout(Duration::from_secs(secs), f).await {
        Ok(v) => v,
        Err(_) => panic!("{what}: no answer within {secs} s"),
    }
}

// ---------------------------------------------------------------------------------------------
// Test certificate authorities
// ---------------------------------------------------------------------------------------------

fn ca_params(cn: &str, org: &str) -> CertificateParams {
    let mut p = CertificateParams::default();
    let mut dn = DistinguishedName::new();
    dn.push(DnType::CommonName, cn);
    dn.push(DnType::OrganizationName, org);
    p.distinguished_name = dn;
    p.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    p.key_usages = vec![
        KeyUsagePurpose::KeyCertSign,
        KeyUsagePurpose::CrlSign,
        KeyUsagePurpose::DigitalSignature,
    ];
    p
}

/// A certificate authority made in the test: a root, or an issuing CA under another.
pub struct Ca {
    pub cn: String,
    pub org: String,
    pub cert: Certificate,
    pub key: KeyPair,
}

/// A chain a server presents (leaf first) and the leaf's private key (PKCS#8).
#[derive(Clone)]
pub struct Chain {
    pub certs: Vec<Vec<u8>>,
    pub key: Vec<u8>,
}

impl Ca {
    pub fn root(cn: &str, org: &str) -> Ca {
        let key = KeyPair::generate().expect("key");
        let cert = ca_params(cn, org).self_signed(&key).expect("self-signed root");
        Ca { cn: cn.into(), org: org.into(), cert, key }
    }

    /// An issuing CA signed by this one.
    pub fn issue_ca(&self, cn: &str, org: &str) -> Ca {
        let key = KeyPair::generate().expect("key");
        let cert = ca_params(cn, org).signed_by(&key, &self.cert, &self.key).expect("issuing CA");
        Ca { cn: cn.into(), org: org.into(), cert, key }
    }

    /// This CA's own name and key, signed by `by`: a cross-sign, as GTS Root R4 is by GlobalSign.
    pub fn cross_signed_by(&self, by: &Ca) -> Vec<u8> {
        ca_params(&self.cn, &self.org)
            .signed_by(&self.key, &by.cert, &by.key)
            .expect("cross-sign")
            .der()
            .to_vec()
    }

    pub fn der(&self) -> Vec<u8> {
        self.cert.der().to_vec()
    }

    /// A server certificate for `host`, issued by this CA; the chain is [leaf, this CA].
    pub fn leaf_chain(&self, host: &str) -> Chain {
        let key = KeyPair::generate().expect("key");
        let mut p = CertificateParams::new(vec![host.to_string()]).expect("leaf params");
        let mut dn = DistinguishedName::new();
        dn.push(DnType::CommonName, host);
        p.distinguished_name = dn;
        let leaf = p.signed_by(&key, &self.cert, &self.key).expect("leaf");
        Chain { certs: vec![leaf.der().to_vec(), self.der()], key: key.serialize_der() }
    }
}

/// The tests' authorities.
/// - Pinned: two roots, A1 and A2 (a set, as a provider's authority has several generations).
/// - Other: a root the system trusts and the pinned list does not name.
/// - Untrusted: a root the system does not trust.
pub struct Pki {
    pub a1: Ca,
    pub a2: Ca,
    pub other: Ca,
    pub untrusted: Ca,
    /// Issuing CAs: under A1, under A2, under Other, under Untrusted.
    pub pinned_int: Ca,
    pub pinned_int2: Ca,
    pub other_int: Ca,
    pub untrusted_int: Ca,
}

impl Pki {
    pub fn new() -> Pki {
        let a1 = Ca::root("LG Test Pinned Root A1", "LG Test Pinned Authority");
        let a2 = Ca::root("LG Test Pinned Root A2", "LG Test Pinned Authority");
        let other = Ca::root("LG Test Other Root", "LG Test Other Authority");
        let untrusted = Ca::root("LG Test Untrusted Root", "LG Test Untrusted Authority");
        let pinned_int = a1.issue_ca("LG Test Pinned Issuing CA", "LG Test Pinned Authority");
        let pinned_int2 = a2.issue_ca("LG Test Pinned Issuing CA 2", "LG Test Pinned Authority");
        let other_int = other.issue_ca("LG Test Other Issuing CA", "LG Test Other Authority");
        let untrusted_int =
            untrusted.issue_ca("LG Test Untrusted Issuing CA", "LG Test Untrusted Authority");
        Pki { a1, a2, other, untrusted, pinned_int, pinned_int2, other_int, untrusted_int }
    }

    /// The roots the tests give the gate as « the system's trusted roots »: A1, A2 and Other.
    pub fn system_roots(&self) -> Vec<Vec<u8>> {
        vec![self.a1.der(), self.a2.der(), self.other.der()]
    }

    /// The test's pinned list: PINNED_HOST, pinned to {A1, A2}.
    pub fn pinned(&self) -> Vec<PinnedProvider> {
        vec![PinnedProvider { hosts: vec![PINNED_HOST.to_string()], roots: vec![self.a1.der(), self.a2.der()] }]
    }
}

// ---------------------------------------------------------------------------------------------
// The gate's configuration for tests
// ---------------------------------------------------------------------------------------------

/// A resolver the test controls: each name answers the addresses given, an unknown name is an error.
pub struct MapResolver(pub HashMap<String, Vec<IpAddr>>);

#[async_trait::async_trait]
impl Resolver for MapResolver {
    async fn resolve(&self, host: &str) -> std::io::Result<Vec<IpAddr>> {
        self.0.get(host).cloned().ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::NotFound, format!("no test address for {host}"))
        })
    }
}

/// A name server that never answers.
pub struct NeverAnswers;

#[async_trait::async_trait]
impl Resolver for NeverAnswers {
    async fn resolve(&self, _host: &str) -> std::io::Result<Vec<IpAddr>> {
        std::future::pending::<()>().await;
        unreachable!()
    }
}

pub const LOOPBACK: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

/// The test names, all on loopback.
pub fn loopback_resolver() -> Arc<dyn Resolver> {
    let mut m = HashMap::new();
    for h in [PINNED_HOST, OTHER_HOST, ELSEWHERE_HOST] {
        m.insert(h.to_string(), vec![LOOPBACK]);
    }
    Arc::new(MapResolver(m))
}

/// A resolver that answers as the name system does: a name in capitals, or written with a final
/// dot, is the same name. Each of the test names, in any such spelling, is on loopback.
pub struct AnySpellingResolver(pub HashMap<String, Vec<IpAddr>>);

#[async_trait::async_trait]
impl Resolver for AnySpellingResolver {
    async fn resolve(&self, host: &str) -> std::io::Result<Vec<IpAddr>> {
        let plain = host.strip_suffix('.').unwrap_or(host).to_ascii_lowercase();
        self.0.get(&plain).cloned().ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::NotFound, format!("no test address for {host}"))
        })
    }
}

/// The test names, all on loopback, whatever their case and with or without a final dot.
pub fn any_spelling_resolver() -> Arc<dyn Resolver> {
    let mut m = HashMap::new();
    for h in [PINNED_HOST, OTHER_HOST, ELSEWHERE_HOST] {
        m.insert(h.to_string(), vec![LOOPBACK]);
    }
    Arc::new(AnySpellingResolver(m))
}

/// The gate's configuration in a test: the tests' roots as the system's, the test's pinned list,
/// the given resolver, short bounds, the loopback allowance as asked, and sending switched off.
/// Everything else is the shipped configuration's.
///
/// Sending is off here whatever the release ships: these tests hold the gate's reading rules (LG1
/// to LG7), among them that a sending purpose is refused as sending while sending is off (LG3, and
/// LG7's line for it). Sending switched on is held by C-SEND's own tests (`tests/mail_send/`),
/// which set it themselves. Through v0.0.14 the shipped switch was off, so `builtin()` gave the same.
pub fn config(pki: &Pki, resolver: Arc<dyn Resolver>, allow_loopback: bool) -> GateConfig {
    GateConfig {
        normal_roots: Roots::Only(pki.system_roots()),
        pinned: pki.pinned(),
        resolver,
        timeouts: short_timeouts(),
        allow_loopback_for_tests: allow_loopback,
        sending: false,
        ..GateConfig::builtin()
    }
}

// ---------------------------------------------------------------------------------------------
// Requests
// ---------------------------------------------------------------------------------------------

pub fn server(host: &str, port: u16) -> Server {
    Server { host: host.to_string(), port }
}

/// A complete request: the persona, « fetch mail », the consent, the server.
pub fn fetch(persona: PersonaKind, consent: &ConsentId, server: &Server) -> Request {
    Request {
        persona: Some(persona),
        purpose: Some(Purpose::FetchMail),
        consent: Some(consent.clone()),
        server: server.clone(),
    }
}

// ---------------------------------------------------------------------------------------------
// The recording log
// ---------------------------------------------------------------------------------------------

#[derive(Default)]
pub struct RecordingLog(pub Mutex<Vec<GateLogLine>>);

impl GateLog for RecordingLog {
    fn record(&self, line: GateLogLine) {
        self.0.lock().unwrap().push(line);
    }
}

impl RecordingLog {
    pub fn lines(&self) -> Vec<GateLogLine> {
        self.0.lock().unwrap().clone()
    }
}

// ---------------------------------------------------------------------------------------------
// A test directory (under SOVEREIGN_DATA_DIR when set, never the person's own)
// ---------------------------------------------------------------------------------------------

pub struct TestDir(pub PathBuf);

static DIRS: AtomicUsize = AtomicUsize::new(0);

impl TestDir {
    pub fn new(tag: &str) -> TestDir {
        let root = std::env::var_os("SOVEREIGN_DATA_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let p = root.join(format!(
            "mail-gate-{tag}-{}-{}",
            std::process::id(),
            DIRS.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).expect("test dir");
        TestDir(p)
    }
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Every file under `dir`, with its bytes.
pub fn all_files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else { return out };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(all_files(&p));
        } else if let Ok(b) = std::fs::read(&p) {
            out.push((p, b));
        }
    }
    out
}

pub fn contains(hay: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

// ---------------------------------------------------------------------------------------------
// A gate with persona A's session open
// ---------------------------------------------------------------------------------------------

pub struct Setup {
    pub pki: Pki,
    pub dir: TestDir,
    pub gate: Arc<Gate>,
    pub store_a: ConsentStore,
    pub log_a: Arc<RecordingLog>,
}

impl Setup {
    /// The tests' authorities, names on loopback, the loopback allowance on, A's session open.
    pub fn new(tag: &str) -> Setup {
        let pki = Pki::new();
        let cfg = config(&pki, loopback_resolver(), true);
        Setup::with_config(tag, pki, cfg)
    }

    pub fn with_config(tag: &str, pki: Pki, cfg: GateConfig) -> Setup {
        let dir = TestDir::new(tag);
        let gate = Arc::new(Gate::new(cfg));
        let store_a = ConsentStore::open(dir.path(), A, KEY_A).expect("A's consents' store opens");
        let log_a = Arc::new(RecordingLog::default());
        gate.open_session(store_a.clone(), log_a.clone());
        Setup { pki, dir, gate, store_a, log_a }
    }

    /// Persona A adds an account on `server`: her consent.
    pub fn account_a(&self, server: &Server) -> ConsentId {
        self.store_a.add_account(server.clone()).expect("A's account is added")
    }
}

// ---------------------------------------------------------------------------------------------
// A local TLS server
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Greets after the handshake, then answers every read with a mail's content.
    Answer,
    /// Greets after the handshake, then reads and never answers again.
    GreetThenSilent,
}

#[derive(Default)]
pub struct Seen {
    /// TCP connections accepted.
    pub tcp: AtomicUsize,
    /// TLS handshakes completed on the server's side.
    pub handshakes: AtomicUsize,
    /// Every byte received once decrypted: what an engine would have sent.
    pub app_data: Mutex<Vec<u8>>,
    /// Connections that ended (closed by the client, or broken) after a handshake.
    pub ended: AtomicUsize,
    /// The server name each ClientHello carried, byte for byte as the client sent it (read from the
    /// raw record before the handshake: the TLS library's own server side gives it lowercased).
    pub sni: Mutex<Vec<String>>,
}

/// The server name (SNI, RFC 6066) in a raw TLS record holding a ClientHello, as sent.
pub fn sni_of_client_hello(rec: &[u8]) -> Option<String> {
    fn take<'a>(b: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
        if b.len() < n {
            return None;
        }
        let (h, t) = b.split_at(n);
        *b = t;
        Some(h)
    }
    fn len16(b: &mut &[u8]) -> Option<usize> {
        take(b, 2).map(|x| ((x[0] as usize) << 8) | x[1] as usize)
    }
    let mut b = rec;
    let header = take(&mut b, 5)?;
    if header[0] != 0x16 {
        return None;
    }
    let hs = take(&mut b, 4)?;
    if hs[0] != 0x01 {
        return None;
    }
    take(&mut b, 2 + 32)?; // version, random
    let sid = take(&mut b, 1)?[0] as usize;
    take(&mut b, sid)?;
    let suites = len16(&mut b)?;
    take(&mut b, suites)?;
    let comp = take(&mut b, 1)?[0] as usize;
    take(&mut b, comp)?;
    let ext_len = len16(&mut b)?;
    let mut exts = take(&mut b, ext_len)?;
    while !exts.is_empty() {
        let kind = len16(&mut exts)?;
        let n = len16(&mut exts)?;
        let mut data = take(&mut exts, n)?;
        if kind == 0 {
            let _list = len16(&mut data)?;
            let name_type = take(&mut data, 1)?[0];
            let name_len = len16(&mut data)?;
            let name = take(&mut data, name_len)?;
            return (name_type == 0).then(|| String::from_utf8_lossy(name).into_owned());
        }
    }
    None
}

/// Peeks at a connection's first TLS record, without consuming it, and returns its server name.
async fn peek_sni(tcp: &tokio::net::TcpStream) -> Option<String> {
    let mut buf = vec![0u8; 16 * 1024];
    let read = async {
        loop {
            let n = tcp.peek(&mut buf).await.ok()?;
            if n == 0 {
                return None;
            }
            if n >= 5 {
                let want = 5 + (((buf[3] as usize) << 8) | buf[4] as usize);
                if n >= want || n == buf.len() {
                    return sni_of_client_hello(&buf[..n.min(want)]);
                }
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(1), read).await.ok().flatten()
}

pub struct TlsServer {
    pub addr: SocketAddr,
    pub seen: Arc<Seen>,
    chain: Arc<Mutex<Chain>>,
}

fn acceptor_for(chain: &Chain) -> TlsAcceptor {
    let certs: Vec<CertificateDer<'static>> =
        chain.certs.iter().map(|c| CertificateDer::from(c.clone())).collect();
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(chain.key.clone()));
    let cfg = rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .expect("protocol versions")
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .expect("server certificate");
    TlsAcceptor::from(Arc::new(cfg))
}

impl TlsServer {
    pub async fn start(chain: Chain, mode: Mode) -> TlsServer {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().unwrap();
        let seen = Arc::new(Seen::default());
        let chain = Arc::new(Mutex::new(chain));
        let (seen2, chain2) = (seen.clone(), chain.clone());
        tokio::spawn(async move {
            loop {
                let Ok((tcp, _)) = listener.accept().await else { break };
                seen2.tcp.fetch_add(1, Ordering::SeqCst);
                let acceptor = acceptor_for(&chain2.lock().unwrap());
                let seen3 = seen2.clone();
                tokio::spawn(async move {
                    if let Some(name) = peek_sni(&tcp).await {
                        seen3.sni.lock().unwrap().push(name);
                    }
                    let Ok(mut tls) = acceptor.accept(tcp).await else { return };
                    seen3.handshakes.fetch_add(1, Ordering::SeqCst);
                    let _ = tls.write_all(GREETING).await;
                    let _ = tls.flush().await;
                    let mut buf = [0u8; 4096];
                    loop {
                        match tls.read(&mut buf).await {
                            Ok(0) | Err(_) => {
                                seen3.ended.fetch_add(1, Ordering::SeqCst);
                                break;
                            }
                            Ok(n) => {
                                seen3.app_data.lock().unwrap().extend_from_slice(&buf[..n]);
                                if mode == Mode::Answer {
                                    let reply = format!(
                                        "* 1 FETCH (BODY[HEADER.FIELDS (SUBJECT)] {{{}}}\r\nSubject: {CONTENT}\r\n)\r\na1 OK done\r\n",
                                        CONTENT.len() + 11
                                    );
                                    let _ = tls.write_all(reply.as_bytes()).await;
                                    let _ = tls.flush().await;
                                }
                            }
                        }
                    }
                });
            }
        });
        TlsServer { addr, seen, chain }
    }

    /// The chain presented from the next connection on.
    pub fn set_chain(&self, chain: Chain) {
        *self.chain.lock().unwrap() = chain;
    }

    pub fn tcp(&self) -> usize {
        self.seen.tcp.load(Ordering::SeqCst)
    }
    pub fn app_data(&self) -> Vec<u8> {
        self.seen.app_data.lock().unwrap().clone()
    }
    pub fn ended(&self) -> usize {
        self.seen.ended.load(Ordering::SeqCst)
    }
    /// The server names the connections' ClientHellos carried, as sent, in order.
    pub fn sni(&self) -> Vec<String> {
        self.seen.sni.lock().unwrap().clone()
    }
}

// ---------------------------------------------------------------------------------------------
// A raw listener: counts connections and keeps their first bytes
// ---------------------------------------------------------------------------------------------

#[derive(Default)]
pub struct RawSeen {
    pub conns: AtomicUsize,
    pub first_bytes: Mutex<Vec<u8>>,
}

pub struct RawListener {
    pub addr: SocketAddr,
    pub seen: Arc<RawSeen>,
}

impl RawListener {
    /// On an ephemeral loopback port. `hold`: keep each connection open and silent (a server that
    /// never answers); otherwise close it once its first bytes are read.
    pub async fn start(hold: bool) -> RawListener {
        let l = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        Self::serve(l, hold)
    }

    /// On a given loopback port, when the machine lets the test bind it (a low port may not be).
    pub async fn try_on_port(port: u16) -> Option<RawListener> {
        TcpListener::bind(("127.0.0.1", port)).await.ok().map(|l| Self::serve(l, false))
    }

    fn serve(listener: TcpListener, hold: bool) -> RawListener {
        let addr = listener.local_addr().unwrap();
        let seen = Arc::new(RawSeen::default());
        let seen2 = seen.clone();
        tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else { break };
                seen2.conns.fetch_add(1, Ordering::SeqCst);
                let seen3 = seen2.clone();
                tokio::spawn(async move {
                    let mut buf = [0u8; 512];
                    if let Ok(Ok(n)) =
                        tokio::time::timeout(Duration::from_secs(2), sock.read(&mut buf)).await
                    {
                        let mut fb = seen3.first_bytes.lock().unwrap();
                        if fb.is_empty() {
                            fb.extend_from_slice(&buf[..n]);
                        }
                    }
                    if hold {
                        tokio::time::sleep(Duration::from_secs(60)).await;
                    }
                    drop(sock);
                });
            }
        });
        RawListener { addr, seen }
    }

    pub fn conns(&self) -> usize {
        self.seen.conns.load(Ordering::SeqCst)
    }
    pub fn first_bytes(&self) -> Vec<u8> {
        self.seen.first_bytes.lock().unwrap().clone()
    }
}
