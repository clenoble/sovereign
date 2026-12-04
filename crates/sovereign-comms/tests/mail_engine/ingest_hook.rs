//! The personal-data ingest the engine is given, as the tests make it (third pass: CM9, CM10, CM11).
//!
//! In the app the hook is the regex ingest of the crate that holds the personal-data pipeline: it
//! writes a record for each value it finds, keyed by the message's identity and the span, and
//! returns the text with each value replaced by its token. Here it is a fake that the test steers:
//! it replaces the values it is told of by tokens made from the identity it was given and the
//! value's place, records every call, can be made to fail, and can run a probe at each call (CM9
//! reads the device's files there). Its records are not this binary's concern: the real ingest's
//! records are held where it lives (`sovereign-ai`, the mail ingest's tests).

#![allow(dead_code)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use sovereign_comms::pii_hook::MailIngestHook;

/// Values the tests write in mails, each one a kind the real ingest's patterns find.
pub const EMAIL_VALUE: &str = "alice.private@example.test";
pub const IBAN_VALUE: &str = "CH93 0076 2011 6238 5295 7";

/// One call the engine made.
#[derive(Clone, Debug)]
pub struct Call {
    pub identity: Vec<u8>,
    pub text: String,
}

pub struct FakeIngest {
    values: Vec<String>,
    fail: AtomicBool,
    calls: Mutex<Vec<Call>>,
    probe: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
}

impl FakeIngest {
    /// A hook that tokenises `values` wherever they occur.
    pub fn new(values: &[&str]) -> Arc<FakeIngest> {
        Arc::new(FakeIngest {
            values: values.iter().map(|v| v.to_string()).collect(),
            fail: AtomicBool::new(false),
            calls: Mutex::new(Vec::new()),
            probe: Mutex::new(None),
        })
    }

    /// A hook that fails every call, as the pipeline does when it cannot run.
    pub fn failing(values: &[&str]) -> Arc<FakeIngest> {
        let h = FakeIngest::new(values);
        h.fail.store(true, Ordering::SeqCst);
        h
    }

    pub fn set_failing(&self, fail: bool) {
        self.fail.store(fail, Ordering::SeqCst);
    }

    /// Runs `probe` at the start of every call, before anything is answered.
    pub fn set_probe(&self, probe: impl Fn() + Send + Sync + 'static) {
        *self.probe.lock().unwrap() = Some(Box::new(probe));
    }

    pub fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }

    /// How many calls named `identity`.
    pub fn calls_for(&self, identity: &[u8]) -> usize {
        self.calls.lock().unwrap().iter().filter(|c| c.identity == identity).count()
    }

    /// What this hook answers for `text` given `identity`, when it does not fail.
    pub fn tokenised(&self, identity: &[u8], text: &str) -> String {
        let mut out = text.to_string();
        for v in &self.values {
            while let Some(at) = out.find(v.as_str()) {
                out.replace_range(at..at + v.len(), &token(identity, at));
            }
        }
        out
    }
}

/// The account's engine, given `hook` as its personal-data ingest (the persona's key present).
pub fn ingested(account: crate::support::Account, hook: Arc<FakeIngest>) -> crate::support::Account {
    crate::support::Account { id: account.id, channel: account.channel.with_mail_ingest(hook) }
}

/// The fake's token for a value at `start` in a message of identity `identity`: made from both, so
/// that a token stored under another message's identity, or for another place, is told apart.
pub fn token(identity: &[u8], start: usize) -> String {
    let hex: String = identity.iter().take(6).map(|b| format!("{b:02x}")).collect();
    format!("[pii:mail{hex}at{start}]")
}

#[async_trait]
impl MailIngestHook for FakeIngest {
    async fn tokenise(&self, identity: &[u8], text: &str) -> Result<String, String> {
        if let Some(p) = self.probe.lock().unwrap().as_ref() {
            p();
        }
        self.calls.lock().unwrap().push(Call { identity: identity.to_vec(), text: text.to_string() });
        if self.fail.load(Ordering::SeqCst) {
            return Err("the test's ingest fails, as the pipeline does when it cannot run".into());
        }
        Ok(self.tokenised(identity, text))
    }
}
