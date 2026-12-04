//! TLS from the first byte, and the server's certificate validated twice (LG4): normal validation
//! against the system's roots and the server's name, then a second validation whose only anchors
//! are the provider's pinned roots. The handshake is aborted when either fails, so nothing of the
//! engine's is ever written to a server that failed.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{verify_tls12_signature, verify_tls13_signature, CryptoProvider};
use rustls::pki_types::{CertificateDer, ServerName, TrustAnchor, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};
use tokio::net::TcpStream;
use tokio_rustls::client::TlsStream;
use tokio_rustls::TlsConnector;

/// A set of trust anchors, each with its certificate and its name in words.
#[derive(Debug, Default)]
pub(crate) struct Anchors {
    anchors: Vec<TrustAnchor<'static>>,
    ders: Vec<Vec<u8>>,
    names: Vec<String>,
}

/// A root by its name and organisation, as the person reads it.
fn root_name(der: &[u8]) -> String {
    match x509_parser::parse_x509_certificate(der) {
        Ok((_, cert)) => {
            let s = cert.subject();
            let cn = s.iter_common_name().next().and_then(|a| a.as_str().ok());
            let org = s.iter_organization().next().and_then(|a| a.as_str().ok());
            match (cn, org) {
                (Some(cn), Some(org)) if cn != org => format!("{cn} ({org})"),
                (Some(cn), _) => cn.to_string(),
                (None, Some(org)) => org.to_string(),
                (None, None) => "an unnamed authority".into(),
            }
        }
        Err(_) => "an unreadable authority".into(),
    }
}

impl Anchors {
    pub(crate) fn from_der(ders: impl IntoIterator<Item = Vec<u8>>) -> Anchors {
        let mut a = Anchors::default();
        for der in ders {
            a.push(der);
        }
        a
    }

    fn push(&mut self, der: Vec<u8>) {
        if self.ders.contains(&der) {
            return;
        }
        let Ok(anchor) = webpki::anchor_from_trusted_cert(&CertificateDer::from(der.as_slice()))
            .map(|a| a.to_owned())
        else {
            return;
        };
        self.names.push(root_name(&der));
        self.anchors.push(anchor);
        self.ders.push(der);
    }

    /// This set and `more`.
    pub(crate) fn with(&self, more: Vec<Vec<u8>>) -> Anchors {
        Anchors::from_der(self.ders.iter().cloned().chain(more))
    }

    fn find(&self, anchor: &TrustAnchor<'_>) -> Option<usize> {
        self.anchors.iter().position(|a| {
            a.subject.as_ref() == anchor.subject.as_ref()
                && a.subject_public_key_info.as_ref() == anchor.subject_public_key_info.as_ref()
        })
    }
}

/// A root a chain led to.
#[derive(Clone, Debug)]
pub(crate) struct Presented {
    pub name: String,
    pub der: Vec<u8>,
}

/// What the verifier found.
#[derive(Clone, Debug)]
pub(crate) enum Verdict {
    /// Normal validation failed.
    Normal(String),
    /// Normal validation passed and the pin did not.
    Pin { presented: Presented, expected: Vec<String> },
    /// Both passed (or normal validation passed and nothing is pinned yet).
    Passed { presented: Presented },
}

#[derive(Debug)]
struct Verifier {
    provider: Arc<CryptoProvider>,
    normal: Arc<Anchors>,
    /// `None`: an account on a provider not in the list, at its first connection.
    pin: Option<Anchors>,
    verdict: Arc<Mutex<Option<Verdict>>>,
}

impl Verifier {
    fn check(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        now: UnixTime,
    ) -> Verdict {
        let algs = self.provider.signature_verification_algorithms.all;
        let ee = match webpki::EndEntityCert::try_from(end_entity) {
            Ok(ee) => ee,
            Err(e) => return Verdict::Normal(format!("the server's certificate does not parse: {e}")),
        };
        // Normal validation: the system's roots, then the server's name.
        let presented = match ee.verify_for_usage(
            algs,
            &self.normal.anchors,
            intermediates,
            now,
            webpki::KeyUsage::server_auth(),
            None,
            None,
        ) {
            Ok(path) => match self.normal.find(path.anchor()) {
                Some(i) => Presented { name: self.normal.names[i].clone(), der: self.normal.ders[i].clone() },
                None => return Verdict::Normal("the chain's root is not among the trusted roots".into()),
            },
            Err(e) => return Verdict::Normal(format!("the chain is not trusted: {e}")),
        };
        if let Err(e) = ee.verify_is_valid_for_subject_name(server_name) {
            return Verdict::Normal(format!("the certificate is not for this server: {e}"));
        }
        // The pin: a second path, anchored on the pinned roots only, so that the answer does not
        // depend on the path built through a cross-sign.
        let Some(pin) = &self.pin else { return Verdict::Passed { presented } };
        match ee.verify_for_usage(
            algs,
            &pin.anchors,
            intermediates,
            now,
            webpki::KeyUsage::server_auth(),
            None,
            None,
        ) {
            Ok(_) => Verdict::Passed { presented },
            Err(_) => Verdict::Pin { presented, expected: pin.names.clone() },
        }
    }
}

impl ServerCertVerifier for Verifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let verdict = self.check(end_entity, intermediates, server_name, now);
        let passed = matches!(verdict, Verdict::Passed { .. });
        *self.verdict.lock().unwrap() = Some(verdict);
        if passed {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::General("the server's certificate was refused by the mail gate".into()))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(message, cert, dss, &self.provider.signature_verification_algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(message, cert, dss, &self.provider.signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider.signature_verification_algorithms.supported_schemes()
    }
}

/// The TLS handshake, bounded by `bound`, with both validations. Returns the stream, or the error,
/// and what the verifier found (none when the handshake failed before the certificate).
pub(crate) async fn handshake(
    tcp: TcpStream,
    host: &str,
    normal: Arc<Anchors>,
    pin: Option<Anchors>,
    bound: Duration,
) -> (std::io::Result<TlsStream<TcpStream>>, Option<Verdict>) {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let verdict = Arc::new(Mutex::new(None));
    let verifier = Verifier { provider: provider.clone(), normal, pin, verdict: verdict.clone() };
    let config = match rustls::ClientConfig::builder_with_provider(provider).with_safe_default_protocol_versions() {
        Ok(b) => b.dangerous().with_custom_certificate_verifier(Arc::new(verifier)).with_no_client_auth(),
        Err(e) => return (Err(std::io::Error::other(e)), None),
    };
    let name = match ServerName::try_from(host.trim_start_matches('[').trim_end_matches(']').to_string()) {
        Ok(n) => n,
        Err(e) => return (Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, e)), None),
    };
    let connector = TlsConnector::from(Arc::new(config));
    let result = match tokio::time::timeout(bound, connector.connect(name, tcp)).await {
        Ok(r) => r,
        Err(_) => Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "the TLS handshake took too long")),
    };
    let found = verdict.lock().unwrap().take();
    (result, found)
}
