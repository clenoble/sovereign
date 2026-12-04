//! **C-COMMS CM11 — Mail reaches the model only when the person asks about mail, masked and fenced**
//! (spec ch. 13, *Email, read-only — contract (C-COMMS)*), the assistant's side.
//!
//! « - Mail arriving causes no model call and no action. Nothing reads mail to a model by itself;
//!     the personal-data sweep reads mail by patterns, with no model.
//!   - The paths: the assistant's tools that read mail, a closed list in v0.0.14
//!     (`search_messages`, `list_contacts`), called when the person's request is about mail; a
//!     promoted message or attachment, which becomes an external document (ch. 04). No mail is
//!     given as context to a turn that is not about mail.
//!   - Each path returns the tokenised body, masks what is not yet scanned, and fences the text as
//!     external content, so the injection defences apply (ch. 08, Injection detection and
//!     surfacing). A message's provenance says when its sender was not verified (CM24).
//!   - The assistant does nothing to mail by itself: an act on mail asked of it (promote, file,
//!     favourite, hide) goes through the action gate (ch. 08).
//!   - Its test lists the paths by a source scan and holds each. »
//! And CM24: « The model is told it too: its provenance says « sender not verified by {provider} »
//! (CM11). »
//!
//! The list of paths is `tests/c_comms_cm11_paths.rs` (the source scan); here, each path of the
//! list held through the assistant's turn, with the harness's fake model (`assistant_harness`): what
//! the model receives is read from the prompts it is given.
//!
//! **The seam** (none other; the mail surface is `sovereign-comms`'s, `mail_for_model`, named in
//! that crate's `tests/mail_engine/main.rs`):
//!
//! | Seam | Signature | Needed by |
//! |---|---|---|
//! | `Orchestrator::set_mail_source` | `pub fn set_mail_source(&self, source: Arc<dyn sovereign_comms::mail_for_model::MailSource>)`: where the assistant's mail tools read the persona's mail (in the shell, her mail store) | CM11 |
//!
//! What is held here:
//! - a turn not about mail (the model answers, or calls a tool that is not a mail tool) reads no
//!   mail, and no prompt of it holds any;
//! - `search_messages` reads the mail surface, and the model receives the tokenised body with each
//!   token by its label, never the value nor the raw token, fenced as external content;
//! - a body not yet scanned reaches the model masked: no value the patterns find, fenced;
//! - a sender not verified reaches the model said so: « sender not verified by {provider} » with
//!   the account's provider, « sender not verified » alone where no provider is known, and nothing
//!   of the kind for a verified sender (spec v2.0.193);
//! - `list_contacts` reads the mail surface's contacts, fenced;
//! - a message whose walk yields no text reaches the model as the line shown in its place, fenced
//!   (spec v2.0.193);
//! - a value left readable under the review threshold (its record « unreviewed ») is masked when
//!   read for the model (spec v2.0.193);
//! - a turn about mail, then a turn not about mail in the same session: no prompt of the second
//!   turn holds anything of the first turn's tool result. (The assistant's own answer read back as
//!   history is a question put to the contract's author; only the tool result is held here.)
//!
//! « Each path reads what the inbox shows on that device » (spec v2.0.194) is held on the mail
//! surface (`sovereign-comms`, `cm11_mail_for_model.rs`): the tools give the model what the surface
//! gives, which these tests already hold, so a fake surface here could add nothing.
//!
//! **For other lots, with the clause:** « a promoted message or attachment, which becomes an
//! external document » (CM12's lot: a promotion is not built); « an act on mail asked of it
//! (promote, file, favourite, hide) goes through the action gate » (each act's lot, with its gate's
//! test; none of these acts exists yet, and the source scan holds that no code of the assistant
//! writes to mail); « the personal-data sweep reads mail by patterns, with no model » (lot LS(b)).
//!
//! Written before the code by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

use sovereign_comms::mail_for_model::{MailBody, MailContact, MailForModel, MailProvenance, MailSource};
use sovereign_comms::pii_hook::MailIngestHook;

use super::assistant_harness::*;
use super::*;

const EMAIL_VALUE: &str = "alice.private@example.test";
const IBAN_VALUE: &str = "CH93 0076 2011 6238 5295 7";
const PROVIDER: &str = "mx.one.test";

fn key() -> Arc<sovereign_crypto::account_key::AccountKey> {
    crate::docs_host::testing::account_key()
}

/// The persona's mail, as the tests give it to the assistant: what a search finds, the contacts,
/// and a record of every read.
struct FakeMail {
    found: Vec<MailForModel>,
    contacts: Vec<MailContact>,
    searches: Mutex<Vec<String>>,
    contact_reads: AtomicUsize,
}

impl FakeMail {
    fn new(found: Vec<MailForModel>, contacts: Vec<MailContact>) -> Arc<FakeMail> {
        Arc::new(FakeMail { found, contacts, searches: Mutex::new(vec![]), contact_reads: AtomicUsize::new(0) })
    }
    fn reads(&self) -> usize {
        self.searches.lock().unwrap().len() + self.contact_reads.load(AtomicOrdering::SeqCst)
    }
}

impl MailSource for FakeMail {
    fn search_mail(&self, query: &str) -> Vec<MailForModel> {
        self.searches.lock().unwrap().push(query.to_string());
        self.found.clone()
    }
    fn mail_contacts(&self) -> Vec<MailContact> {
        self.contact_reads.fetch_add(1, AtomicOrdering::SeqCst);
        self.contacts.clone()
    }
}

fn tool_call(name: &str, args: serde_json::Value) -> String {
    format!("<tool_call>\n{}\n</tool_call>", serde_json::json!({ "name": name, "arguments": args }))
}

/// A model that calls the tool first, then answers plainly.
fn first_then_answer(first: String) -> Script {
    Arc::new(move |_: &str, _: u32, i: usize| if i == 0 { first.clone() } else { "All set.".to_string() })
}

/// A world whose orchestrator holds the account key, as after a login, and reads `mail`.
async fn mail_world(tag: &str, script: Script, mail: Arc<FakeMail>) -> World {
    let w = world(tag, 4096, script).await;
    w.orch.set_pii_account_key(key());
    w.orch.set_mail_source(mail);
    w
}

/// Runs one chat turn on `message`, approving every proposal.
async fn chat_turn(w: &mut World, message: &str) {
    let (dtx, drx) = tokio::sync::mpsc::channel(8);
    w.orch.set_decision_rx(drx);
    w.rec.take_events();
    let rec = w.rec.clone();
    let done = std::sync::atomic::AtomicBool::new(false);
    let orch = &w.orch;
    let turn = async {
        let r = orch.execute_action("chat", None, message).await;
        done.store(true, std::sync::atomic::Ordering::SeqCst);
        r
    };
    let driver = async {
        for _ in 0..20_000 {
            let n = proposals(&rec.take_events()).len();
            for _ in 0..n {
                let _ = dtx.send(ActionDecision::Approve).await;
            }
            if done.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
    };
    let (res, ()) = tokio::join!(turn, driver);
    res.unwrap();
}

/// The tool's turn as the model received it: in the prompt of the model call after the tool, the
/// last turn that begins with `[<tool>]`.
fn tool_turn(w: &World, tool: &str) -> String {
    let calls = w.rec.calls();
    assert!(calls.len() >= 2, "precondition: the model was called again after the tool: {} call(s)", calls.len());
    let prompt = &calls[1].prompt;
    let marker = format!("[{tool}]");
    let at = prompt.rfind(&marker).unwrap_or_else(|| panic!("precondition: the tool's turn is in the prompt: {prompt}"));
    let rest = &prompt[at..];
    let end = rest.find("<|im_end|>").unwrap_or(rest.len());
    rest[..end].to_string()
}

/// Whether every occurrence of `needle` in `text` lies inside a fence for external content (between
/// a `<<untrusted …>>` line and the `<<end …>>` that closes it), and there is at least one.
fn only_fenced(text: &str, needle: &str) -> bool {
    let mut fences = Vec::new();
    let mut from = 0;
    while let Some(o) = text[from..].find("<<untrusted ").map(|o| from + o) {
        let Some(c) = text[o..].find("<<end ").map(|c| o + c) else { break };
        fences.push((o, c));
        from = c + 1;
    }
    let at: Vec<usize> = text.match_indices(needle).map(|(i, _)| i).collect();
    !at.is_empty() && at.iter().all(|i| fences.iter().any(|(o, c)| o < i && i < c))
}

fn message(body: MailBody, provenance: MailProvenance) -> MailForModel {
    MailForModel { body, provenance }
}

// ------------------------------------------------------------ not about mail --

#[tokio::test]
async fn cm11_a_turn_not_about_mail_reads_no_mail_and_gives_the_model_none() {
    let mail = FakeMail::new(
        vec![message(MailBody::Tokenised("Zeppelin quarterly figures attached.".into()), MailProvenance::Verified)],
        vec![MailContact { address: "zeppelin.contact@example.test".into() }],
    );

    // The model answers.
    let mut w = mail_world("cm11-not-mail-answer", answer("Here is an idea for your garden."), mail.clone()).await;
    chat_turn(&mut w, "give me an idea for my garden").await;
    // The model calls a tool that reads no mail.
    let mut w2 = mail_world("cm11-not-mail-tool", first_then_answer(tool_call("list_threads", serde_json::json!({}))), mail.clone()).await;
    w2.thread("Garden").await;
    chat_turn(&mut w2, "which projects do I have?").await;

    assert_eq!(mail.reads(), 0, "a turn not about mail read the persona's mail");
    for (w, what) in [(&w, "answered"), (&w2, "calling list_threads")] {
        let calls = w.rec.calls();
        assert!(!calls.is_empty(), "precondition: the model was called ({what})");
        for c in &calls {
            assert!(!c.prompt.contains("Zeppelin"), "a turn not about mail gave the model mail ({what}): {}", c.prompt);
            assert!(!c.prompt.contains("zeppelin.contact"), "a turn not about mail gave the model a contact ({what})");
        }
    }
}

// ------------------------------------------------------------ search_messages --

#[tokio::test]
async fn cm11_search_messages_gives_the_model_the_tokenised_body_by_its_labels_fenced() {
    // The body as the mail ingest stored it, its record in the persona's store.
    let store = crate::docs_host::testing::encrypted_memory_store("cm11-tokenised-records").await;
    let tokenised = crate::pii::mail::RegexMailIngest::new(store.clone() as Arc<dyn GraphDB>, key())
        .tokenise(&[0x5A; 32], &format!("Zeppelin invoice: write to {EMAIL_VALUE} today."))
        .await
        .expect("the ingest runs");
    assert!(tokenised.contains("[pii:") && !tokenised.contains(EMAIL_VALUE), "precondition: tokenised: {tokenised}");

    let mail = FakeMail::new(vec![message(MailBody::Tokenised(tokenised), MailProvenance::Verified)], vec![]);
    let script = first_then_answer(tool_call("search_messages", serde_json::json!({ "query": "Zeppelin" })));
    let mut w = mail_world("cm11-search-tokenised", script, mail.clone()).await;
    // The records live in the persona's store: the same store the assistant reads.
    for r in store.list_pii_records(None, None, None).await.unwrap() {
        assert!(w.store.create_pii_record_with_id(r).await.unwrap(), "precondition: the record is copied to the persona's store");
    }
    chat_turn(&mut w, "find the Zeppelin invoice in my mail").await;

    assert_eq!(mail.searches.lock().unwrap().clone(), vec!["Zeppelin".to_string()], "search_messages did not read the persona's mail");
    let turn = tool_turn(&w, "search_messages");
    assert!(turn.contains("Zeppelin invoice"), "the control: the message reached the model: {turn}");
    assert!(!turn.contains(EMAIL_VALUE), "a value reached the model: {turn}");
    assert!(!turn.contains("[pii:"), "a raw token reached the model: {turn}");
    assert!(turn.contains(sovereign_db::schema::PiiKind::Email.label()), "the token is not given by its label: {turn}");
    assert!(only_fenced(&turn, "Zeppelin invoice"), "the body reached the model outside a fence for external content: {turn}");
}

#[tokio::test]
async fn cm11_a_body_not_yet_scanned_reaches_the_model_masked_and_fenced() {
    let body = format!("Zeppelin reminder: write to {EMAIL_VALUE}, and pay to {IBAN_VALUE}.");
    let mail = FakeMail::new(vec![message(MailBody::NotScanned(body), MailProvenance::Verified)], vec![]);
    let script = first_then_answer(tool_call("search_messages", serde_json::json!({ "query": "Zeppelin" })));
    let mut w = mail_world("cm11-search-pending", script, mail.clone()).await;
    chat_turn(&mut w, "find the Zeppelin reminder in my mail").await;

    let turn = tool_turn(&w, "search_messages");
    assert!(turn.contains("Zeppelin reminder"), "the control: the message reached the model: {turn}");
    assert!(!turn.contains(EMAIL_VALUE), "a value of a body not yet scanned reached the model: {turn}");
    assert!(!turn.contains("2011 6238 5295"), "a value of a body not yet scanned reached the model: {turn}");
    assert!(only_fenced(&turn, "Zeppelin reminder"), "the body reached the model outside a fence for external content: {turn}");
}

#[tokio::test]
async fn cm11_a_sender_not_verified_reaches_the_model_said_so() {
    let cases = [
        ("cm11-prov-provider", MailProvenance::NotVerified { provider: Some(PROVIDER.into()) }, Some(format!("sender not verified by {PROVIDER}"))),
        ("cm11-prov-unknown", MailProvenance::NotVerified { provider: None }, Some("sender not verified".to_string())),
        ("cm11-prov-verified", MailProvenance::Verified, None),
        ("cm11-prov-hers", MailProvenance::Hers, None),
    ];
    for (tag, provenance, said) in cases {
        let mail = FakeMail::new(vec![message(MailBody::Tokenised("Zeppelin notice: your account.".into()), provenance.clone())], vec![]);
        let script = first_then_answer(tool_call("search_messages", serde_json::json!({ "query": "Zeppelin" })));
        let mut w = mail_world(tag, script, mail).await;
        chat_turn(&mut w, "find the Zeppelin notice in my mail").await;
        let turn = tool_turn(&w, "search_messages");
        assert!(turn.contains("Zeppelin notice"), "the control ({provenance:?}): the message reached the model: {turn}");
        match said {
            Some(words) => {
                assert!(turn.contains(&words), "the model was not told « {words} » for {provenance:?}: {turn}");
                if matches!(provenance, MailProvenance::NotVerified { provider: None }) {
                    assert!(!turn.contains("not verified by"), "a provider was named where none is known: {turn}");
                }
            }
            None => assert!(!turn.contains("not verified"), "the model was told « not verified » for {provenance:?}: {turn}"),
        }
    }
}

// --------------------------------------------------------------- list_contacts --

/// CM11 (spec v2.0.197): « A contact's address reaches it masked too, by its label, as a body's
/// personal data does. »
#[tokio::test]
async fn cm11_list_contacts_reads_the_mail_contacts_masked_by_their_label_and_fenced() {
    let mail = FakeMail::new(vec![], vec![MailContact { address: "ann.zeppelin@verified.example.test".into() }]);
    let script = first_then_answer(tool_call("list_contacts", serde_json::json!({})));
    let mut w = mail_world("cm11-contacts", script, mail.clone()).await;
    chat_turn(&mut w, "who are my mail contacts?").await;

    assert!(mail.contact_reads.load(AtomicOrdering::SeqCst) >= 1, "list_contacts did not read the persona's mail contacts");
    let turn = tool_turn(&w, "list_contacts");
    assert!(turn.contains("<<untrusted "), "the contacts reached the model outside a fence for external content: {turn}");
    for c in w.rec.calls() {
        assert!(!c.prompt.contains("ann.zeppelin"), "a contact's address reached the model unmasked: {}", c.prompt);
    }
    assert!(turn.contains(sovereign_db::schema::PiiKind::Email.label()), "the contact's address is not given by its label: {turn}");
}

// --------------------------------------------------- a message with no text --

#[tokio::test]
async fn cm11_a_message_with_no_text_reaches_the_model_as_the_line_in_its_place_fenced() {
    let line = "Kestrel: this message's text cannot be read.";
    let mail = FakeMail::new(vec![message(MailBody::InPlace(line.into()), MailProvenance::Verified)], vec![]);
    let script = first_then_answer(tool_call("search_messages", serde_json::json!({ "query": "message" })));
    let mut w = mail_world("cm11-in-place", script, mail.clone()).await;
    chat_turn(&mut w, "is there a message I could not read?").await;
    let turn = tool_turn(&w, "search_messages");
    assert!(turn.contains(line), "the line in the message's place did not reach the model: {turn}");
    assert!(only_fenced(&turn, "Kestrel"), "the line reached the model outside a fence for external content: {turn}");
}

// ------------------------------------------------- under the review threshold --

#[tokio::test]
async fn cm11_a_value_left_readable_under_the_review_threshold_is_masked_for_the_model() {
    let store = crate::docs_host::testing::encrypted_memory_store("cm11-under-threshold-records").await;
    let text = format!("Zeppelin note: write to {EMAIL_VALUE} today.");
    let kept = crate::pii::mail::RegexMailIngest::new(store.clone() as Arc<dyn GraphDB>, key())
        .with_config(crate::pii::pipeline::PipelineConfig { review_threshold: 1.5, ..Default::default() })
        .tokenise(&[0x5B; 32], &text)
        .await
        .expect("the ingest runs");
    assert_eq!(kept, text, "precondition: under the threshold the value is left readable");

    let mail = FakeMail::new(vec![message(MailBody::Tokenised(kept), MailProvenance::Verified)], vec![]);
    let script = first_then_answer(tool_call("search_messages", serde_json::json!({ "query": "Zeppelin" })));
    let mut w = mail_world("cm11-under-threshold", script, mail).await;
    for r in store.list_pii_records(None, None, None).await.unwrap() {
        assert!(w.store.create_pii_record_with_id(r).await.unwrap(), "precondition: the record is copied to the persona's store");
    }
    chat_turn(&mut w, "find the Zeppelin note in my mail").await;
    let turn = tool_turn(&w, "search_messages");
    assert!(turn.contains("Zeppelin note"), "the control: the message reached the model: {turn}");
    assert!(!turn.contains(EMAIL_VALUE), "a value left readable under the threshold reached the model: {turn}");
}

// ------------------------------------------------------------ a second turn --

/// Needs the session's log keyed, as the shell keys it at login (the encrypted log feature): without
/// a key no history is read back, and the second turn could hold nothing of the first.
#[cfg(feature = "encrypted-log")]
#[tokio::test]
async fn cm11_a_turn_not_about_mail_after_one_about_mail_holds_nothing_of_its_tool_result() {
    let store = crate::docs_host::testing::encrypted_memory_store("cm11-second-turn-records").await;
    let tokenised = crate::pii::mail::RegexMailIngest::new(store.clone() as Arc<dyn GraphDB>, key())
        .tokenise(&[0x5C; 32], &format!("Lindenhof receipt: write to {EMAIL_VALUE} today."))
        .await
        .expect("the ingest runs");
    let mail = FakeMail::new(vec![message(MailBody::Tokenised(tokenised), MailProvenance::Verified)], vec![]);
    // The first turn calls the tool, then answers; every later call answers plainly.
    let first = tool_call("search_messages", serde_json::json!({ "query": "receipt" }));
    let script: Script = Arc::new(move |_: &str, _: u32, i: usize| if i == 0 { first.clone() } else { "Done.".to_string() });
    let mut w = mail_world("cm11-second-turn", script, mail).await;
    // The session's log keyed, as after a login: history is read back from one turn to the next.
    w.orch.set_session_log_key([0x4C; 32]);
    for r in store.list_pii_records(None, None, None).await.unwrap() {
        assert!(w.store.create_pii_record_with_id(r).await.unwrap(), "precondition: the record is copied to the persona's store");
    }

    chat_turn(&mut w, "find my receipt in my mail").await;
    let after_first = w.rec.calls().len();
    let turn = tool_turn(&w, "search_messages");
    assert!(turn.contains("Lindenhof"), "precondition: the first turn's tool result reached the model: {turn}");

    chat_turn(&mut w, "give me an idea for my garden").await;
    let calls = w.rec.calls();
    assert!(calls.len() > after_first, "precondition: the second turn called the model");
    assert!(
        calls[after_first..].iter().any(|c| c.prompt.contains("find my receipt")),
        "the control: the second turn reads the session's history back (the first turn's request is in it)"
    );
    let label = sovereign_db::schema::PiiKind::Email.label();
    for c in &calls[after_first..] {
        assert!(!c.prompt.contains("Lindenhof"), "the second turn, not about mail, holds the first turn's message: {}", c.prompt);
        assert!(!c.prompt.contains("search_messages result"), "the second turn, not about mail, holds the first turn's fenced tool result: {}", c.prompt);
        assert!(!c.prompt.contains(label), "the second turn, not about mail, holds a label of the first turn's message: {}", c.prompt);
    }
}

// ------------------------------------------------------- a long search result --

/// CM11: « Mail reaches the model only when the person asks about mail, masked and fenced. » A tool
/// turn too long for the chat loop's history budget must not empty the next prompt: a prompt that
/// holds neither her request nor the mail she asked about gives the model no mail at all, on a turn
/// about mail. Five long messages match; the prompt after the tool turn holds her request and part
/// of the result, fenced.
#[tokio::test]
async fn cm11_a_long_search_result_leaves_her_request_and_part_of_the_mail_in_the_next_prompt() {
    let long = |i: usize| format!("Fulmar report {i}: {}", "the colony counts are steady along the cliffs. ".repeat(45));
    let found: Vec<MailForModel> = (1..=5).map(|i| message(MailBody::Tokenised(long(i)), MailProvenance::Verified)).collect();
    assert!(found.iter().all(|m| matches!(&m.body, MailBody::Tokenised(t) if t.len() >= 2000)), "precondition: each message is long");
    let mail = FakeMail::new(found, vec![]);
    let script = first_then_answer(tool_call("search_messages", serde_json::json!({ "query": "colony" })));
    let mut w = mail_world("cm11-long-result", script, mail).await;
    let request = "find the seabird colony reports in my mail";
    chat_turn(&mut w, request).await;

    let calls = w.rec.calls();
    assert!(calls.len() >= 2, "precondition: the model was called again after the tool: {} call(s)", calls.len());
    let prompt = &calls[1].prompt;
    assert!(prompt.contains(request), "the prompt after the tool turn lost her request: {prompt}");
    assert!(prompt.contains("Fulmar report"), "the prompt after the tool turn holds nothing of the mail she asked about: {prompt}");
    assert!(only_fenced(prompt, "Fulmar report"), "the mail reached the model outside a fence for external content: {prompt}");
}

// ------------------------------------------------- the trace of a turn that stopped --
//
// Spec ch. 08, *Chat agent loop*, the trace saved when a turn reaches the round limit (v2.0.198):
// « A round of one of the assistant's mail tools (ch. 13, C-COMMS CM11: `search_messages`,
// `list_contacts`) keeps its tool, its arguments and what came of it, and in the place of its result
// a line of Sovereign's own saying that mail was read and is not kept: nothing of a message's text or
// of an address. Every other round is kept as above. » And CM12: « An assistant's trace is not a way
// in: the trace of a turn that stopped keeps nothing of a mail it read. » Decided by the project
// owner (2026-11-27). A count is allowed in the line: CM11, « a count […] is not mail ».
//
// The trace is read where it is kept: the document the turn's outcome names.

/// Words and an address of the mail the turn reads; none may reach the trace.
const MAIL_WORDS: &[&str] = &["Fulmar", "Stac Lee", "cliff colony", "ann.zeppelin", "verified.example.test"];

/// The trace's text of one round: from its step's heading to the next step's (or the end).
fn step_text<'a>(trace: &'a str, n: usize, tool: &str) -> &'a str {
    let head = format!("Step {n}: {tool}");
    let at = trace.find(&head).unwrap_or_else(|| panic!("the trace has no « {head} »:\n{trace}"));
    let rest = &trace[at..];
    let end = rest[head.len()..].find("Step ").map(|e| e + head.len()).unwrap_or(rest.len());
    &rest[..end]
}

/// What the trace keeps in the place of a round's result: between « Result, as the assistant saw
/// it: » and « What came of it ».
fn result_part(step: &str) -> &str {
    let from = step.find("Result").map(|i| i).unwrap_or(0);
    let to = step.find("What came of it").unwrap_or(step.len());
    &step[from..to]
}

/// A turn whose model calls `search_messages`, then `list_contacts`, then `search_documents` at
/// every later round, until the round limit; the text of the trace it saved.
async fn trace_of_a_mail_turn(tag: &str) -> (World, String) {
    let found = vec![
        message(
            MailBody::Tokenised("Fulmar report: the cliff colony at Stac Lee is steady, write to ann.zeppelin@verified.example.test".into()),
            MailProvenance::Verified,
        ),
        message(MailBody::NotScanned("Fulmar recount near Stac Lee next week.".into()), MailProvenance::NotVerified { provider: Some(PROVIDER.into()) }),
    ];
    let mail = FakeMail::new(found, vec![MailContact { address: "ann.zeppelin@verified.example.test".into() }]);
    let calls = [
        tool_call("search_messages", serde_json::json!({ "query": "colony" })),
        tool_call("list_contacts", serde_json::json!({})),
        tool_call("search_documents", serde_json::json!({ "query": "Puffin" })),
    ];
    let script: Script = Arc::new(move |_: &str, _: u32, i: usize| calls[i.min(2)].clone());
    let w = mail_world(tag, script, mail).await;
    let birds = w.thread("Birds").await;
    w.doc("Puffin census", &birds, "Counts of the puffins on the east slope.").await;

    w.rec.take_events();
    let done = std::sync::atomic::AtomicBool::new(false);
    let mut seen: Vec<OrchestratorEvent> = vec![];
    let turn = async {
        let r = w.orch.execute_action("chat", None, "what did the seabird people write to me?").await;
        done.store(true, std::sync::atomic::Ordering::SeqCst);
        r
    };
    let drive = async {
        for _ in 0..20_000 {
            seen.extend(w.rec.take_events());
            if done.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
    };
    let (res, ()) = tokio::join!(turn, drive);
    res.unwrap();
    seen.extend(w.rec.take_events());
    let outcome = seen
        .iter()
        .find_map(|e| match e {
            OrchestratorEvent::ChatTurnEnded { outcome } => Some(outcome.clone()),
            _ => None,
        })
        .expect("the turn ended");
    let doc_id = match &outcome.end {
        ChatEnd::RoundLimit { trace: sovereign_core::interfaces::TraceLink::Saved { doc_id, .. }, .. } => doc_id.clone(),
        other => panic!("precondition: the turn reached the round limit and saved its trace: {other:?}"),
    };
    let text = sovereign_docformat::plain_text_of(&w.store.get_document(&doc_id).await.unwrap().content);
    (w, text)
}

/// Holds one mail round of the trace: its tool, its arguments, what came of it, a line in the place
/// of its result, and nothing of the mail.
fn holds_a_mail_round(trace: &str, n: usize, tool: &str, argument: &str) {
    let step = step_text(trace, n, tool);
    assert!(step.contains(argument), "the trace's {tool} step lost its arguments:\n{step}");
    assert!(step.contains("Executed"), "the trace's {tool} step lost what came of it:\n{step}");
    let result = result_part(step);
    let line: String = result.replace("Result, as the assistant saw it:", "").replace("```", "");
    assert!(!line.trim().is_empty(), "the trace's {tool} step holds no line in the place of its result:\n{step}");
    for w in MAIL_WORDS {
        assert!(!step.contains(w), "the trace's {tool} step keeps « {w} » of the mail it read:\n{step}");
    }
    assert!(!result.contains("<<untrusted"), "the trace's {tool} step keeps the tool's result, fenced, not a line of Sovereign's own:\n{step}");
    assert!(
        !result.contains(sovereign_db::schema::PiiKind::Email.label()),
        "the trace's {tool} step keeps an address, by its label, of the mail it read:\n{step}"
    );
}

#[tokio::test]
async fn cm12_the_trace_keeps_a_search_messages_round_as_its_tool_arguments_outcome_and_a_line_never_the_mail() {
    let (_w, trace) = trace_of_a_mail_turn("trace-search-messages").await;
    holds_a_mail_round(&trace, 1, "search_messages", "colony");
    for w in MAIL_WORDS {
        assert!(!trace.contains(w), "the trace keeps « {w} » of the mail its turn read:\n{trace}");
    }
}

#[tokio::test]
async fn cm12_the_trace_keeps_a_list_contacts_round_as_its_tool_arguments_outcome_and_a_line_never_an_address() {
    let (_w, trace) = trace_of_a_mail_turn("trace-list-contacts").await;
    holds_a_mail_round(&trace, 2, "list_contacts", "{}");
}

#[tokio::test]
async fn cm12_in_the_same_turn_another_read_tools_round_is_kept_whole_as_the_model_saw_it() {
    let (w, trace) = trace_of_a_mail_turn("trace-other-round").await;
    let step = step_text(&trace, 3, "search_documents");
    assert!(step.contains("Puffin"), "the trace's search_documents step lost its arguments:\n{step}");
    // What the model saw of that round: its tool turn in the prompt of the call after it.
    let calls = w.rec.calls();
    assert!(calls.len() >= 4, "precondition: the model was called after the third round: {} call(s)", calls.len());
    let prompt = &calls[3].prompt;
    let at = prompt.rfind("[search_documents]").expect("precondition: the third round's tool turn is in the prompt");
    let seen = &prompt[at..];
    let seen = &seen[..seen.find("<|im_end|>").unwrap_or(seen.len())];
    let body = seen.trim_start_matches("[search_documents]").trim();
    assert!(body.contains("Puffin census"), "precondition: the document search found the document: {body}");
    for line in body.lines().map(str::trim).filter(|l| !l.is_empty()) {
        assert!(step.contains(line), "the trace's search_documents step is not the result as the model saw it: « {line} » missing in:\n{step}");
    }
}
