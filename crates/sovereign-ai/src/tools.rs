//! Tool definitions, parsing, and execution for the chat agent loop.
//!
//! Tools are read-only (Observe level) — they query the database but never
//! modify data. Write operations go through the intent classifier and action
//! gate system which enforces trust and confirmation per the UX principles.

use serde::Deserialize;
use sovereign_crypto::account_key::AccountKey;
use sovereign_db::GraphDB;

use crate::llm::format::PromptFormatter;

/// Definition of a tool the model can call.
pub struct ToolDef {
    pub name: &'static str,
    pub description: &'static str,
    pub parameters: &'static str,
}

/// A parsed tool call from model output.
#[derive(Debug, Clone, Deserialize)]
pub struct ToolCall {
    pub name: String,
    pub arguments: serde_json::Value,
}

/// Result of executing a tool.
#[derive(Debug, Clone)]
pub struct ToolResult {
    pub tool_name: String,
    pub success: bool,
    pub output: String,
    /// A name the tool was given did not resolve: no exact match, or two or
    /// more (spec ch. 08, RT2: every later write of the turn is then shown).
    pub name_not_found: bool,
}

/// Read-only tools (Observe level — no confirmation needed).
pub const READ_TOOLS: &[ToolDef] = &[
    ToolDef {
        name: "search_documents",
        description: "Search documents by title or content keyword. Returns matching titles and IDs.",
        parameters: r#"{"query": "search term"}"#,
    },
    ToolDef {
        name: "list_threads",
        description: "List all threads (projects) with document counts.",
        parameters: "{}",
    },
    ToolDef {
        name: "get_document",
        description: "Get the full content of a document by title.",
        parameters: r#"{"title": "document title"}"#,
    },
    ToolDef {
        name: "list_documents",
        description: "List documents, optionally filtered by thread name.",
        parameters: r#"{"thread": "thread name (optional)"}"#,
    },
    ToolDef {
        name: "search_messages",
        description: "Search conversation messages by keyword.",
        parameters: r#"{"query": "search term"}"#,
    },
    ToolDef {
        name: "list_contacts",
        description: "List all contacts with their communication channels.",
        parameters: "{}",
    },
];

/// Write tools (Modify level — require action-gate confirmation).
pub const WRITE_TOOLS: &[ToolDef] = &[
    ToolDef {
        name: "create_document",
        description: "Create a new owned document. Requires user confirmation.",
        parameters: r#"{"title": "document title", "thread_name": "thread name (required: ask the user if they did not say)"}"#,
    },
    ToolDef {
        name: "create_thread",
        description: "Create a new thread (project). Requires user confirmation.",
        parameters: r#"{"name": "thread name"}"#,
    },
    ToolDef {
        name: "rename_thread",
        description: "Rename an existing thread. Requires user confirmation.",
        parameters: r#"{"old_name": "current thread name", "new_name": "new thread name"}"#,
    },
    ToolDef {
        name: "move_document",
        description: "Move a document to a different thread. Requires user confirmation.",
        parameters: r#"{"document_title": "document title", "thread_name": "destination thread name"}"#,
    },
];

/// All available tools (read + write), derived from READ_TOOLS and WRITE_TOOLS.
pub fn all_tools() -> impl Iterator<Item = &'static ToolDef> {
    READ_TOOLS.iter().chain(WRITE_TOOLS.iter())
}

/// Whether `name` is a tool the agent loop runs: one of [`all_tools`], or a tool offered only
/// in some states — the diagnosis of a quarantined log (C-LOG), offered while the persona has one
/// and answered by the orchestrator itself.
fn is_known_tool(name: &str) -> bool {
    #[cfg(feature = "encrypted-log")]
    if name == crate::log_diagnosis::DIAGNOSIS_TOOL {
        return true;
    }
    all_tools().any(|t| t.name == name)
}

/// Format tool definitions as a text block for the system prompt.
/// Uses the formatter's tool-call instruction format.
pub fn format_tool_descriptions(formatter: &dyn PromptFormatter) -> String {
    let mut out = String::from("You have access to these tools:\n");
    for tool in all_tools() {
        out.push_str(&format!(
            "- {}: {} Parameters: {}\n",
            tool.name, tool.description, tool.parameters
        ));
    }
    out.push('\n');
    out.push_str(&formatter.tool_call_format_instruction());
    out
}

/// Check if model output contains a tool call.
/// Uses the formatter's open tag; falls back to bare JSON detection.
pub fn has_tool_call(output: &str, formatter: Option<&dyn PromptFormatter>) -> bool {
    let open_tag = formatter.map_or("<tool_call>", |f| f.tool_call_open_tag());
    output.contains(open_tag) || has_bare_tool_json(output)
}

/// Check if the output contains bare tool-call JSON without `<tool_call>` tags.
/// Catches cases where the 3B model writes the JSON in code fences or inline.
fn has_bare_tool_json(output: &str) -> bool {
    // Strip markdown code fences if present
    let stripped = strip_code_fences(output);
    stripped.contains("\"name\"") && stripped.contains("\"arguments\"")
        && serde_json::from_str::<ToolCall>(&stripped).is_ok()
}

/// Strip markdown code fences (```json ... ``` or ``` ... ```) from output.
fn strip_code_fences(output: &str) -> String {
    let mut s = output.trim().to_string();
    // Remove opening fence like ```json or ```
    if s.starts_with("```") {
        if let Some(newline) = s.find('\n') {
            s = s[newline + 1..].to_string();
        }
    }
    // Remove closing fence
    if s.trim_end().ends_with("```") {
        if let Some(pos) = s.rfind("```") {
            s = s[..pos].to_string();
        }
    }
    s.trim().to_string()
}

/// Parse tool calls from model output.
/// Uses the formatter's open/close tags, with fallback to bare JSON.
pub fn parse_tool_calls(output: &str, formatter: Option<&dyn PromptFormatter>) -> Vec<ToolCall> {
    let open_tag = formatter.map_or("<tool_call>", |f| f.tool_call_open_tag());
    let close_tag = formatter.map_or("</tool_call>", |f| f.tool_call_close_tag());

    let mut calls = Vec::new();
    let mut remaining = output;

    // Primary: look for open_tag...close_tag delimiters containing JSON
    while let Some(start) = remaining.find(open_tag) {
        let after_tag = &remaining[start + open_tag.len()..];
        if let Some(end) = after_tag.find(close_tag) {
            let json_str = after_tag[..end].trim();
            if let Ok(call) = serde_json::from_str::<ToolCall>(json_str) {
                // GATING-003: validate the tool name against the registry in the
                // primary (tagged) path too — the bare-JSON fallback below
                // already does. An unknown/hallucinated name would otherwise be
                // accepted here and re-enter the prompt as junk on dispatch.
                if is_known_tool(&call.name) {
                    calls.push(call);
                }
            }
            remaining = &after_tag[end + close_tag.len()..];
        } else {
            break;
        }
    }

    // Fallback: try bare JSON or code-fenced JSON when no tags found
    if calls.is_empty() {
        let stripped = strip_code_fences(output);
        if let Ok(call) = serde_json::from_str::<ToolCall>(&stripped) {
            if is_known_tool(&call.name) {
                calls.push(call);
            }
        }
    }

    calls
}

/// Extract the text response (non-tool-call portion) from model output.
pub fn extract_text_response(output: &str, formatter: Option<&dyn PromptFormatter>) -> String {
    let open_tag = formatter.map_or("<tool_call>", |f| f.tool_call_open_tag());
    let close_tag = formatter.map_or("</tool_call>", |f| f.tool_call_close_tag());

    let mut text = output.to_string();
    // Remove all open_tag...close_tag blocks
    while let Some(start) = text.find(open_tag) {
        if let Some(end_offset) = text[start..].find(close_tag) {
            text.replace_range(start..start + end_offset + close_tag.len(), "");
        } else {
            break;
        }
    }
    text.trim().to_string()
}

/// Check if a tool name is a write tool (requires action-gate confirmation).
pub fn is_write_tool(name: &str) -> bool {
    matches!(
        name,
        "create_document" | "create_thread" | "rename_thread" | "move_document"
    )
}

/// [`execute_write_tool_with_key`] without the account key, for the tests
/// that name no title holding personal data. Production code passes the key.
#[cfg(test)]
pub async fn execute_write_tool(
    call: &ToolCall,
    db: &dyn GraphDB,
    docs: Option<&sovereign_docs::DocumentService>,
) -> WriteToolResult {
    execute_write_tool_with_key(call, db, docs, None).await
}

/// Execute a write tool call against the database. Returns the result.
/// The caller is responsible for gating (confirmation) before calling this.
/// `docs` is the document service (C-DOC): documents are created through it,
/// so `create_document` is refused while there is none (no unlocked session).
///
/// `account_key` opens the personal-data records, so a document named by a
/// title that holds personal data resolves by all three forms of its title
/// (C-TPII, TP4); the orchestrator passes the key it holds since login.
pub async fn execute_write_tool_with_key(
    call: &ToolCall,
    db: &dyn GraphDB,
    docs: Option<&sovereign_docs::DocumentService>,
    account_key: Option<&AccountKey>,
) -> WriteToolResult {
    match call.name.as_str() {
        "create_document" => execute_create_document(call, db, docs).await,
        "create_thread" => execute_create_thread(call, docs).await,
        "rename_thread" => execute_rename_thread(call, db, docs).await,
        "move_document" => execute_move_document(call, db, docs, account_key).await,
        _ => WriteToolResult {
            tool_name: call.name.clone(),
            no_change: None,
            success: false,
            output: format!("Unknown write tool: {}", call.name),
            event: None,
        },
    }
}

/// Result from a write tool, including an optional OrchestratorEvent to emit.
#[derive(Debug, Clone)]
pub struct WriteToolResult {
    pub tool_name: String,
    /// The write did what was asked. False for a failure and for a write that
    /// had nothing to change (`no_change`).
    pub success: bool,
    pub output: String,
    pub event: Option<sovereign_core::interfaces::OrchestratorEvent>,
    /// The write had nothing to change (v0.0.12 item 11b, C2): nothing was
    /// written and nothing stamped; the reason, as the turn's outcome gives it
    /// ("No change: <tool> (<reason>)").
    pub no_change: Option<String>,
}

/// A write that had nothing to change: nothing written, no event; the model is
/// told so, and the turn's outcome says "No change" with `reason` (item 11b, C2).
fn no_change(call: &ToolCall, reason: String) -> WriteToolResult {
    WriteToolResult {
        tool_name: call.name.clone(),
        success: false,
        output: format!("No change: {reason}. Nothing was written."),
        event: None,
        no_change: Some(reason),
    }
}

async fn execute_create_document(
    call: &ToolCall,
    db: &dyn GraphDB,
    docs: Option<&sovereign_docs::DocumentService>,
) -> WriteToolResult {
    let title = call
        .arguments
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("Untitled Document")
        .to_string();

    let thread_name = call.arguments.get("thread_name").and_then(|v| v.as_str());

    // Resolve the thread. A thread *named* in the call resolves by its exact
    // name (v0.0.12 item 6, A1): no exact match → not done, nothing created,
    // close names offered. C-HOST AT10 (Céline, 2026-11-13: « Demander le
    // fil »): a call that names no thread creates nothing and asks which
    // thread — no fallback to the first thread, never an empty thread id.
    let refused = |output: String| WriteToolResult {
        tool_name: call.name.clone(),
        no_change: None,
        success: false,
        output,
        event: None,
    };
    let Some(tname) = thread_name.map(str::trim).filter(|n| !n.is_empty()) else {
        return refused(format!(
            "Document not created: no thread was named. Which thread should '{title}' go in? Nothing was created.
Ask the user this question; do not guess."
        ));
    };
    let thread = match crate::thread_names::resolve_thread_or_explain(db, tname).await {
        Ok(t) => t,
        Err(why) => return refused(format!("Document not created: {why}")),
    };
    // C-MERGE MG3: an ended thread takes no new document.
    if let Some(answer) = crate::thread_names::ended_answer(db, &thread).await {
        return refused(format!("Document not created: {answer}"));
    }
    let Some(thread_id) = thread.id_string() else {
        return refused(format!("Document not created: thread '{}' has no id", thread.name));
    };

    let Some(docs) = docs else {
        return WriteToolResult {
            tool_name: call.name.clone(),
            no_change: None,
            success: false,
            output: "Failed to create document: the workspace is locked".into(),
            event: None,
        };
    };
    // C-DOC adoption step 3: through the document service (a version from
    // creation, personal-data ingest, trust and provenance). The document is
    // empty and titled by the model under the action gate's confirmation: the
    // user's (owned), provenance *assistant*.
    let new = crate::docs_host::new_document(
        title.clone(),
        thread_id.clone(),
        "",
        sovereign_docs::Trust::Owned,
        sovereign_docs::Provenance::Assistant,
        sovereign_docs::Origin::Assistant,
    );
    match crate::docs_host::create(docs, new).await {
        Ok(created) => {
            let doc_id = created.id;
            WriteToolResult {
                tool_name: call.name.clone(),
                no_change: None,
                success: true,
                output: format!("Created document '{}' (id: {}) in thread {}", title, doc_id, thread_id),
                event: Some(sovereign_core::interfaces::OrchestratorEvent::DocumentCreated {
                    doc_id,
                    title,
                    thread_id,
                }),
            }
        }
        Err(e) => WriteToolResult {
            tool_name: call.name.clone(),
            no_change: None,
            success: false,
            output: format!("Failed to create document: {e}"),
            event: None,
        },
    }
}

/// Threads are written through the document service's one thread-write path
/// (THREAD-sync S1): refused while there is none (no unlocked session).
fn locked(call: &ToolCall, what: &str) -> WriteToolResult {
    WriteToolResult {
        tool_name: call.name.clone(),
        no_change: None,
        success: false,
        output: format!("Failed to {what}: the workspace is locked"),
        event: None,
    }
}

async fn execute_create_thread(call: &ToolCall, docs: Option<&sovereign_docs::DocumentService>) -> WriteToolResult {
    let name = call
        .arguments
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("New Thread")
        .to_string();

    let Some(docs) = docs else { return locked(call, "create thread") };
    match docs.thread_create(&name, "").await {
        Ok(tid) => {
            WriteToolResult {
                tool_name: call.name.clone(),
                no_change: None,
                success: true,
                output: format!("Created thread '{}' (id: {})", name, tid),
                event: Some(sovereign_core::interfaces::OrchestratorEvent::ThreadCreated {
                    thread_id: tid,
                    name,
                }),
            }
        }
        Err(e) => WriteToolResult {
            tool_name: call.name.clone(),
            no_change: None,
            success: false,
            output: format!("Failed to create thread: {e}"),
            event: None,
        },
    }
}

async fn execute_rename_thread(
    call: &ToolCall,
    db: &dyn GraphDB,
    docs: Option<&sovereign_docs::DocumentService>,
) -> WriteToolResult {
    let old_name = call
        .arguments
        .get("old_name")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let new_name = call
        .arguments
        .get("new_name")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    if old_name.is_empty() || new_name.is_empty() {
        return WriteToolResult {
            tool_name: call.name.clone(),
            no_change: None,
            success: false,
            output: "Both old_name and new_name are required.".into(),
            event: None,
        };
    }

    // v0.0.12 item 6, A1: the exact name only.
    let thread = crate::thread_names::resolve_thread_or_explain(db, old_name).await;

    if let Ok(thread) = &thread {
        let tid = thread.id_string().unwrap_or_default();
        // v0.0.12 item 11b, C2: the name it already has is no change, as on
        // the direct path (item 11: compared exactly, so a case-only rename is
        // a real rename).
        if new_name.trim() == thread.name.trim() {
            return no_change(call, format!("the thread is already named '{}'", thread.name));
        }
        let Some(docs) = docs else { return locked(call, "rename thread") };
        match docs.thread_update(&tid, Some(new_name), None).await {
            Ok(()) => WriteToolResult {
                tool_name: call.name.clone(),
                no_change: None,
                success: true,
                output: format!("Renamed thread '{}' to '{}'", thread.name, new_name),
                event: Some(sovereign_core::interfaces::OrchestratorEvent::ThreadRenamed {
                    thread_id: tid,
                    name: new_name.to_string(),
                }),
            },
            Err(e) => WriteToolResult {
                tool_name: call.name.clone(),
                no_change: None,
                success: false,
                output: format!("Failed to rename thread: {e}"),
                event: None,
            },
        }
    } else {
        let why = thread.err().unwrap_or_default();
        WriteToolResult {
            tool_name: call.name.clone(),
            no_change: None,
            success: false,
            output: format!("Thread not renamed: {why}"),
            event: None,
        }
    }
}

/// Moves through the document service's one move (v0.0.12 item 15, M2): a
/// stamped write of the thread alone, so the move travels. Refused while
/// there is no service (no unlocked session), as the thread writes are.
async fn execute_move_document(
    call: &ToolCall,
    db: &dyn GraphDB,
    docs: Option<&sovereign_docs::DocumentService>,
    account_key: Option<&AccountKey>,
) -> WriteToolResult {
    let doc_title = call
        .arguments
        .get("document_title")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let thread_name = call
        .arguments
        .get("thread_name")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    if doc_title.is_empty() || thread_name.is_empty() {
        return WriteToolResult {
            tool_name: call.name.clone(),
            no_change: None,
            success: false,
            output: "Both document_title and thread_name are required.".into(),
            event: None,
        };
    }

    // v0.0.12 item 23, T1: the document by its exact title only.
    // C-TPII (TP4): by the three forms of the title, the key given.
    let doc_resolved = crate::document_titles::resolve_document_or_explain(db, account_key, doc_title).await;
    // C-TPII: the document as stored, and its title as shown for the replies.
    let doc = doc_resolved.as_ref().ok().map(|n| &n.doc);
    let shown = doc_resolved.as_ref().map(|n| n.shown.as_str()).unwrap_or_default();
    // v0.0.12 item 6, A1: the target thread by its exact name only.
    let resolved = crate::thread_names::resolve_thread_or_explain(db, thread_name).await;
    let thread = resolved.as_ref().ok();

    if let (Some(doc), Some(thread)) = (doc, thread) {
        let doc_id = doc.id_string().unwrap_or_default();
        let tid = thread.id_string().unwrap_or_default();
        // v0.0.12 item 11b, C2: into the thread it is already in is no change,
        // as on the direct path (item 11).
        if doc.thread_id == tid {
            return no_change(call, format!("'{shown}' is already in '{}'", thread.name));
        }
        // C-MERGE MG3: an ended thread takes no moved document.
        if let Some(answer) = crate::thread_names::ended_answer(db, thread).await {
            return WriteToolResult {
                tool_name: call.name.clone(),
                no_change: None,
                success: false,
                output: format!("Document not moved: {answer}"),
                event: None,
            };
        }
        let Some(docs) = docs else { return locked(call, "move document") };
        match docs.move_to_thread(&doc_id, &tid).await {
            Ok(()) => WriteToolResult {
                tool_name: call.name.clone(),
                no_change: None,
                success: true,
                output: format!("Moved '{shown}' to thread '{}'", thread.name),
                event: Some(sovereign_core::interfaces::OrchestratorEvent::DocumentMoved {
                    doc_id,
                    new_thread_id: tid,
                }),
            },
            Err(e) => WriteToolResult {
                tool_name: call.name.clone(),
                no_change: None,
                success: false,
                output: format!("Failed to move document: {}", crate::docs_host::doc_error_message(&e)),
                event: None,
            },
        }
    } else {
        let mut msg = String::new();
        match &doc_resolved {
            Ok(_) => {}
            Err(crate::document_titles::Unresolved::NoMatch(why)) => {
                msg.push_str(&format!("Document '{}' not found: {} ", doc_title.trim(), sentence(why)));
            }
            Err(why) => msg.push_str(&format!("Not moved: {} ", sentence(why.message()))),
        }
        if let Err(why) = &resolved {
            msg.push_str(&format!("Not moved: {why}"));
        }
        WriteToolResult {
            tool_name: call.name.clone(),
            no_change: None,
            success: false,
            output: msg,
            event: None,
        }
    }
}

/// Strip `<think>...</think>` blocks from model output.
///
/// Safety net for models (like Qwen 3.5) that may emit thinking blocks
/// despite being instructed not to. Applied unconditionally — cheap no-op
/// for models that don't emit `<think>` blocks.
pub fn strip_think_blocks(output: &str) -> String {
    let mut result = output.to_string();
    while let Some(start) = result.find("<think>") {
        if let Some(end) = result[start..].find("</think>") {
            result.replace_range(start..start + end + "</think>".len(), "");
        } else {
            // Unclosed <think> block — remove from <think> to end
            result.truncate(start);
            break;
        }
    }
    result.trim().to_string()
}

/// [`execute_tool_masked`] without the account key, for the tests that name
/// no title holding personal data: every detected value is masked, a value she
/// dismissed too. Production code passes the mask and the key.
#[cfg(test)]
pub async fn execute_tool(call: &ToolCall, db: &dyn GraphDB) -> ToolResult {
    let mask = crate::pii::read_mask::ReadMask::load(db, None).await;
    execute_tool_masked(call, db, &mask, None, None).await
}

/// C-SWEEP SW3 (spec ch. 09): a read-only tool call, every document it reads
/// masked where it is read, with the document's id: its title and its body,
/// a value she dismissed in it left as written ([`crate::pii::read_mask`]).
/// Thread and contact names are not covered (said in the contract).
///
/// `account_key`: as [`execute_write_tool_with_key`]; it finds a title given
/// with its values or with its labels (C-TPII, TP4).
pub async fn execute_tool_masked(
    call: &ToolCall,
    db: &dyn GraphDB,
    mask: &crate::pii::read_mask::ReadMask,
    account_key: Option<&AccountKey>,
    mail: Option<&dyn sovereign_comms::mail_for_model::MailSource>,
) -> ToolResult {
    let mut name_not_found = false;
    let output = match call.name.as_str() {
        "search_documents" => execute_search_documents(call, db, mask).await,
        "list_threads" => execute_list_threads(db).await,
        "get_document" => execute_get_document(call, db, mask, account_key, &mut name_not_found).await,
        "list_documents" => execute_list_documents(call, db, mask, &mut name_not_found).await,
        "search_messages" => execute_search_messages(call, db, mail).await.for_model,
        "list_contacts" => execute_list_contacts(db, mail).await.for_model,
        _ => format!("Unknown tool: {}", call.name),
    };

    ToolResult {
        tool_name: call.name.clone(),
        success: !output.starts_with("Unknown tool"),
        output,
        name_not_found,
    }
}

async fn execute_search_documents(call: &ToolCall, db: &dyn GraphDB, mask: &crate::pii::read_mask::ReadMask) -> String {
    let query = call
        .arguments
        .get("query")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let docs = db.search_documents_by_title(query).await.unwrap_or_default();
    let matches: Vec<String> = docs
        .iter()
        .take(8)
        .map(|d| {
            let ownership = if d.is_owned { "owned" } else { "external" };
            let title = mask.mask(&d.id_string().unwrap_or_default(), &d.title);
            format!("- {} ({})", title, ownership)
        })
        .collect();

    if matches.is_empty() {
        format!("No documents found matching '{query}'.")
    } else {
        format!("Found {} documents:\n{}", matches.len(), matches.join("\n"))
    }
}

async fn execute_list_threads(db: &dyn GraphDB) -> String {
    let threads = db.list_threads().await.unwrap_or_default();
    let docs = db.list_documents(None).await.unwrap_or_default();

    let mut lines: Vec<String> = Vec::with_capacity(threads.len());
    for t in &threads {
        let tid = t.id_string().unwrap_or_default();
        let count = docs.iter().filter(|d| d.thread_id == tid).count();
        // C-MERGE (MG2, MG3; decision made by Claude Fable 5.2 (2026-11-17), based on principles set by the project
        // owner (2026-11-14)): an ended thread is listed, with its mark, so the model
        // can say what it holds and undo its merge by name.
        if t.is_ended() {
            let target = sovereign_db::merged_into_name(db, t).await;
            lines.push(format!(
                "- {} ({} documents; merged into '{}' on {})",
                t.name,
                count,
                target,
                crate::thread_names::ended_day(t)
            ));
        } else {
            lines.push(format!("- {} ({} documents)", t.name, count));
        }
    }
    if lines.is_empty() {
        "No threads found.".into()
    } else {
        lines.join("\n")
    }
}

async fn execute_get_document(
    call: &ToolCall,
    db: &dyn GraphDB,
    mask: &crate::pii::read_mask::ReadMask,
    account_key: Option<&AccountKey>,
    name_not_found: &mut bool,
) -> String {
    let title = call
        .arguments
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    // v0.0.12 item 23, T1: the document by its exact title only — the body of
    // a document whose title merely contains the given one never reaches the
    // model.
    // C-TPII (TP4): by the three forms of the title, the key given.
    // C-TPII: the document as stored. Its title reaches the model masked
    // (SW3, below), which shows a linked token as its label as the title as
    // shown does, and masks a value detected in it too.
    let doc = match crate::document_titles::resolve_document_or_explain(db, account_key, title).await {
        Ok(n) => n.doc,
        Err(crate::document_titles::Unresolved::NoMatch(why)) => {
            *name_not_found = true;
            return format!("Document '{}' not found: {}", title.trim(), sentence(&why));
        }
        Err(why) => {
            *name_not_found = matches!(why, crate::document_titles::Unresolved::Ambiguous(_));
            return format!("Document '{}' not read: {}", title.trim(), sentence(why.message()));
        }
    };
    {
        let ownership = if doc.is_owned { "owned" } else { "external" };
        // C-DOC adoption step 1: the model reads the document's text through
        // the v2 model (a v1 envelope or a v2 document used to reach it as
        // JSON, and the 500-character cut fell on the JSON). Tokens stay in
        // canonical form here; the masking below turns them into labels.
        let text = sovereign_docformat::plain_text_of(&doc.content);
        // C-SWEEP SW3: the document whole (title and body), masked where it
        // is read, with its id: tokens and detected values as their type's
        // labels, whether or not the sweep has passed (PII-001, PII-002); a
        // value she dismissed in it, as written.
        let id = doc.id_string().unwrap_or_default();
        let preview = mask.mask(&id, &text);
        let title = mask.mask(&id, &doc.title);
        // Char-safe truncation: never slice mid-codepoint.
        let truncated: String = preview.chars().take(500).collect();
        format!(
            "Title: {} ({})\nContent:\n{}",
            title, ownership, truncated
        )
    }
}

/// `s` ending as a sentence: a full stop added unless it already ends with
/// one (or a question mark).
fn sentence(s: &str) -> String {
    let s = s.trim_end();
    if s.ends_with(['.', '?', '!']) {
        s.to_string()
    } else {
        format!("{s}.")
    }
}

async fn execute_list_documents(
    call: &ToolCall,
    db: &dyn GraphDB,
    mask: &crate::pii::read_mask::ReadMask,
    name_not_found: &mut bool,
) -> String {
    let thread_name = call.arguments.get("thread").and_then(|v| v.as_str());

    let docs = if let Some(tname) = thread_name {
        // v0.0.12 item 6, A1: the thread by its exact name only.
        match crate::thread_names::resolve_thread(db, tname).await {
            Ok(thread) => {
                let tid = thread.id_string().unwrap_or_default();
                db.list_documents(Some(&tid)).await.unwrap_or_default()
            }
            Err(why) => {
                *name_not_found = matches!(
                    why,
                    crate::document_titles::Unresolved::NoMatch(_) | crate::document_titles::Unresolved::Ambiguous(_)
                );
                return format!("No documents listed: {why}");
            }
        }
    } else {
        db.list_documents(None).await.unwrap_or_default()
    };

    let lines: Vec<String> = docs
        .iter()
        .take(15)
        .map(|d| {
            let ownership = if d.is_owned { "owned" } else { "external" };
            let title = mask.mask(&d.id_string().unwrap_or_default(), &d.title);
            format!("- {} ({})", title, ownership)
        })
        .collect();

    if lines.is_empty() {
        "No documents found.".into()
    } else {
        format!("{} documents:\n{}", docs.len(), lines.join("\n"))
    }
}

/// How much of one message's text the model is given, as a document's preview is cut.
const MAIL_TEXT_CHARS: usize = 300;
/// The whole result's bound: well under the chat loop's history budget (about 3 500 characters),
/// so that her request and the result both reach the model's next prompt.
const MAIL_RESULT_CHARS: usize = 2000;

/// What one of the two mail tools read, in its two forms: as the model is given it, fenced, and as
/// her chat shows it (C-COMMS CM25), from the same read.
pub(crate) struct MailListing {
    /// The tool's result for the model: each item fenced as external content (CM11).
    pub(crate) for_model: String,
    /// Sovereign's outcome line in her chat: a first line that says what is listed and how many,
    /// then one line per item; without the fence's lines, with what the fence does to the text, and
    /// a sender's control characters shown as marks (CM25, CM19b).
    pub(crate) for_her: String,
}

impl MailListing {
    /// A result with nothing listed: the same sentence for both.
    fn nothing(line: String) -> MailListing {
        MailListing { for_model: line.clone(), for_her: line }
    }
}

/// A sender's text as one line of her chat: control and direction-override characters shown as
/// marks, never obeyed (CM19b), and its line breaks and runs of spaces as single spaces.
fn one_line_for_her(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let direction = matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}');
        if c.is_whitespace() {
            out.push(' ');
        } else if c.is_control() || direction {
            out.push_str(&format!("[U+{:04X}]", c as u32));
        } else {
            out.push(c);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// C-COMMS CM11: the persona's mail, as the tool `search_messages` gives it to the model. Each
/// message's tokenised body with its tokens by their labels, a body not yet scanned masked at read,
/// each fenced as external content; a sender not verified said so, by its provider where the
/// account names one (CM24). Only what the inbox shows on that device is found. The same messages,
/// for her chat, without the fence's lines (CM25).
pub(crate) async fn execute_search_messages(
    call: &ToolCall,
    db: &dyn GraphDB,
    mail: Option<&dyn sovereign_comms::mail_for_model::MailSource>,
) -> MailListing {
    use sovereign_comms::mail_for_model::{MailBody, MailProvenance};
    let query = call.arguments.get("query").and_then(|v| v.as_str()).unwrap_or("");
    let Some(mail) = mail else {
        return MailListing::nothing("No mail is available.".into());
    };
    let found = mail.search_mail(query);
    if found.is_empty() {
        return MailListing::nothing(if query.is_empty() {
            "No messages found.".into()
        } else {
            format!("No messages matching '{query}'.")
        });
    }
    let records = db.list_pii_records(None, None, None).await.unwrap_or_default();
    let mut parts: Vec<String> = Vec::new();
    let mut hers: Vec<String> = Vec::new();
    let mut used = 0usize;
    for m in found.iter().take(5) {
        // The whole body is masked before it is cut, so a value across the cut cannot leak.
        let text = match &m.body {
            MailBody::Tokenised(t) => crate::pii::mail::body_for_display(t, &records),
            MailBody::NotScanned(t) => crate::pii::resolve::redact_raw_regex(t, crate::pii::Locale::Swiss),
            // Sovereign's own line, in the place of a message with no text (CM8).
            MailBody::InPlace(line) => line.clone(),
        };
        let text: String = text.chars().take(MAIL_TEXT_CHARS).collect();
        let said = match &m.provenance {
            MailProvenance::Hers => " (sent by you)".to_string(),
            MailProvenance::Verified => String::new(),
            MailProvenance::NotVerified { provider: Some(p) } => format!(" (sender not verified by {p})"),
            MailProvenance::NotVerified { provider: None } => " (sender not verified)".to_string(),
        };
        let (fenced, _) = crate::injection::fence_external("mail message", &text);
        let part = format!("\n- a message{said}:\n{fenced}");
        if used + part.chars().count() > MAIL_RESULT_CHARS && !parts.is_empty() {
            break;
        }
        used += part.chars().count();
        parts.push(part);
        let (redacted, _) = crate::injection::redact_external(&text);
        hers.push(format!("{}{said}", one_line_for_her(&redacted)));
    }
    let mut for_model = format!("Found {} messages, {} shown:", found.len(), parts.len());
    for p in parts {
        for_model.push_str(&p);
    }
    let n = hers.len();
    let mut for_her = match (n, found.len()) {
        (1, 1) => "1 message listed".to_string(),
        (n, all) if n == all => format!("{n} messages listed"),
        (n, all) => format!("{n} of {all} messages listed"),
    };
    for h in hers {
        for_her.push('\n');
        for_her.push_str(&h);
    }
    MailListing { for_model, for_her }
}

/// C-COMMS CM11: the persona's mail contacts, as the tool `list_contacts` gives them, by their
/// address, fenced as external content (a sender chose them). The same contacts, for her chat,
/// one per line (CM25).
pub(crate) async fn execute_list_contacts(
    _db: &dyn GraphDB,
    mail: Option<&dyn sovereign_comms::mail_for_model::MailSource>,
) -> MailListing {
    let Some(mail) = mail else {
        return MailListing::nothing("No mail is available.".into());
    };
    let contacts = mail.mail_contacts();
    if contacts.is_empty() {
        return MailListing::nothing("No contacts found.".into());
    }
    let shown: Vec<&str> = contacts.iter().take(50).map(|c| c.address.as_str()).collect();
    let lines: Vec<String> = shown.iter().map(|a| format!("- {a}")).collect();
    let (fenced, _) = crate::injection::fence_external("mail contacts", &lines.join("\n"));
    let for_model = format!("{} contacts:\n{fenced}", shown.len());
    let mut for_her = match (shown.len(), contacts.len()) {
        (1, 1) => "1 contact listed".to_string(),
        (n, all) if n == all => format!("{n} contacts listed"),
        (n, all) => format!("{n} of {all} contacts listed"),
    };
    for a in shown {
        let (redacted, _) = crate::injection::redact_external(a);
        for_her.push('\n');
        for_her.push_str(&one_line_for_her(&redacted));
    }
    MailListing { for_model, for_her }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_tool_calls_valid() {
        let output = r#"Let me search for that.
<tool_call>
{"name": "search_documents", "arguments": {"query": "meeting notes"}}
</tool_call>"#;
        let calls = parse_tool_calls(output, None);
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].name, "search_documents");
        assert_eq!(
            calls[0].arguments.get("query").unwrap().as_str().unwrap(),
            "meeting notes"
        );
    }

    #[test]
    fn parse_tool_calls_empty() {
        let output = "Hello! I can help with that.";
        let calls = parse_tool_calls(output, None);
        assert!(calls.is_empty());
    }

    #[test]
    fn parse_tool_calls_malformed_json() {
        let output = "<tool_call>\n{not valid json}\n</tool_call>";
        let calls = parse_tool_calls(output, None);
        assert!(calls.is_empty());
    }

    #[test]
    fn parse_tool_calls_no_closing_tag() {
        let output = "<tool_call>\n{\"name\": \"test\", \"arguments\": {}}";
        let calls = parse_tool_calls(output, None);
        assert!(calls.is_empty());
    }

    #[test]
    fn has_tool_call_true() {
        assert!(has_tool_call("some text <tool_call> stuff </tool_call>", None));
    }

    #[test]
    fn has_tool_call_false() {
        assert!(!has_tool_call("just a normal response", None));
    }

    #[test]
    fn has_tool_call_bare_json() {
        let output = r#"{"name": "create_document", "arguments": {"title": "Test"}}"#;
        assert!(has_tool_call(output, None));
    }

    #[test]
    fn has_tool_call_code_fenced() {
        let output = "```json\n{\"name\": \"create_document\", \"arguments\": {\"title\": \"Test\"}}\n```";
        assert!(has_tool_call(output, None));
    }

    #[test]
    fn parse_tool_calls_bare_json() {
        let output = r#"{"name": "create_document", "arguments": {"title": "Test"}}"#;
        let calls = parse_tool_calls(output, None);
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].name, "create_document");
    }

    #[test]
    fn parse_tool_calls_code_fenced() {
        let output = "```json\n{\"name\": \"create_thread\", \"arguments\": {\"name\": \"Marketing\"}}\n```";
        let calls = parse_tool_calls(output, None);
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].name, "create_thread");
    }

    #[test]
    fn parse_tool_calls_bare_json_unknown_tool_ignored() {
        let output = r#"{"name": "unknown_tool", "arguments": {}}"#;
        let calls = parse_tool_calls(output, None);
        assert!(calls.is_empty());
    }

    #[test]
    fn extract_text_response_strips_tool_blocks() {
        let output = "Here's what I found:\n<tool_call>\n{\"name\":\"search\",\"arguments\":{}}\n</tool_call>\nDone!";
        let text = extract_text_response(output, None);
        assert_eq!(text, "Here's what I found:\n\nDone!");
    }

    #[test]
    fn extract_text_response_no_tool() {
        let output = "Just a response.";
        let text = extract_text_response(output, None);
        assert_eq!(text, "Just a response.");
    }

    #[test]
    fn format_tool_descriptions_contains_all_tools() {
        let fmt = crate::llm::format::ChatMLFormatter;
        let desc = format_tool_descriptions(&fmt);
        for tool in all_tools() {
            assert!(desc.contains(tool.name), "Missing tool: {}", tool.name);
        }
        assert!(desc.contains("<tool_call>"));
    }

    #[test]
    fn is_write_tool_checks() {
        assert!(is_write_tool("create_document"));
        assert!(is_write_tool("create_thread"));
        assert!(is_write_tool("rename_thread"));
        assert!(is_write_tool("move_document"));
        assert!(!is_write_tool("search_documents"));
        assert!(!is_write_tool("list_threads"));
        assert!(!is_write_tool("get_document"));
    }

    #[test]
    fn write_tools_have_correct_names() {
        let names: Vec<&str> = WRITE_TOOLS.iter().map(|t| t.name).collect();
        assert!(names.contains(&"create_document"));
        assert!(names.contains(&"create_thread"));
        assert!(names.contains(&"rename_thread"));
        assert!(names.contains(&"move_document"));
    }

    #[test]
    fn read_tools_have_correct_names() {
        let names: Vec<&str> = READ_TOOLS.iter().map(|t| t.name).collect();
        assert!(names.contains(&"search_documents"));
        assert!(names.contains(&"list_threads"));
        assert!(!names.contains(&"create_document"));
    }

    // --- Async tests using MockGraphDB ---

    use sovereign_db::mock::MockGraphDB;
    use sovereign_db::schema::{Document, Thread};

    fn mock_db() -> MockGraphDB {
        MockGraphDB::new()
    }

    fn tool_call(name: &str, args: serde_json::Value) -> ToolCall {
        ToolCall { name: name.into(), arguments: args }
    }

    #[tokio::test]
    async fn execute_search_documents_finds_match() {
        let db = mock_db();
        db.create_document(Document::new("Meeting Notes".into(), "t:1".into(), true)).await.unwrap();
        db.create_document(Document::new("Grocery List".into(), "t:1".into(), false)).await.unwrap();

        let call = tool_call("search_documents", serde_json::json!({"query": "meeting"}));
        let result = execute_tool(&call, &db).await;
        assert!(result.success);
        assert!(result.output.contains("Meeting Notes"));
        assert!(!result.output.contains("Grocery"));
    }

    #[tokio::test]
    async fn execute_search_documents_no_match() {
        let db = mock_db();
        db.create_document(Document::new("Alpha".into(), "t:1".into(), true)).await.unwrap();

        let call = tool_call("search_documents", serde_json::json!({"query": "zzz"}));
        let result = execute_tool(&call, &db).await;
        assert!(result.success);
        assert!(result.output.contains("No documents found"));
    }

    #[tokio::test]
    async fn execute_list_threads_with_counts() {
        let db = mock_db();
        let t = db.create_thread(Thread::new("Work".into(), "".into())).await.unwrap();
        let tid = t.id_string().unwrap();
        db.create_document(Document::new("Doc A".into(), tid.clone(), true)).await.unwrap();
        db.create_document(Document::new("Doc B".into(), tid.clone(), true)).await.unwrap();

        let call = tool_call("list_threads", serde_json::json!({}));
        let result = execute_tool(&call, &db).await;
        assert!(result.success);
        assert!(result.output.contains("Work"));
        assert!(result.output.contains("2 documents"));
    }

    #[tokio::test]
    async fn execute_get_document_found() {
        let db = mock_db();
        db.create_document(Document::new("My Notes".into(), "t:1".into(), true)).await.unwrap();

        // v0.0.12 item 23, T1: the exact title (case and spaces ignored), never a partial one.
        let call = tool_call("get_document", serde_json::json!({"title": "my notes"}));
        let result = execute_tool(&call, &db).await;
        assert!(result.success);
        assert!(result.output.contains("My Notes"));
        assert!(result.output.contains("owned"));
    }

    /// C-DOC adoption step 1: the model gets the document's text whatever its
    /// stored form — never the stored JSON — and personal data only as tokens
    /// or labels, never as values.
    #[tokio::test]
    async fn execute_get_document_reads_v2_v1_and_raw_as_text() {
        let text = "Visit [pii:pii_record:e1] and mail bob@example.com";
        let v2 = format!(
            r#"{{"format":"sovereign.doc","v":2,"blocks":[{{"type":"text","id":"00000000000000000000000000000f01","text":"{text}"}},{{"type":"image","id":"00000000000000000000000000000f02","ref":{{"path":"/i.png"}},"alt":"a"}},{{"type":"text","id":"00000000000000000000000000000f03","text":"Second block"}}]}}"#
        );
        let v1 = sovereign_core::content::ContentFields { body: text.into(), ..Default::default() }.serialize();
        for (title, content, scanned) in [
            ("Alpha v2", v2.clone(), false),
            ("Beta v1", v1.clone(), false),
            ("Gamma raw", text.to_string(), false),
            ("Delta v2 scanned", v2.clone(), true),
        ] {
            let db = mock_db();
            let mut d = Document::new(title.into(), "t:1".into(), true);
            d.content = content;
            if scanned {
                d.pii_scanned_at = Some(chrono::Utc::now());
            }
            db.create_document(d).await.unwrap();
            let call = tool_call("get_document", serde_json::json!({ "title": title }));
            let out = execute_tool(&call, &db).await.output;
            assert!(out.contains("Visit "), "{title}: {out}");
            assert!(!out.contains("sovereign.doc") && !out.contains("\"body\"") && !out.contains("\"text\""), "{title}: {out}");
            assert!(!out.contains("bob@example.com"), "{title}: a raw value reached the model");
            assert!(out.contains("[Email]"), "{title}: {out}");
            // The token is never resolved to a value: canonical, or a label.
            assert!(out.contains("[pii:pii_record:e1]") || out.contains("[pii]"), "{title}: {out}");
            if title.contains("v2") {
                assert!(out.contains("Second block"), "{title}: {out}");
            }
        }
    }

    #[tokio::test]
    async fn execute_get_document_not_found() {
        let db = mock_db();
        let call = tool_call("get_document", serde_json::json!({"title": "nonexistent"}));
        let result = execute_tool(&call, &db).await;
        assert!(result.success);
        assert!(result.output.contains("not found"));
    }

    #[tokio::test]
    async fn execute_list_documents_all() {
        let db = mock_db();
        db.create_document(Document::new("A".into(), "t:1".into(), true)).await.unwrap();
        db.create_document(Document::new("B".into(), "t:1".into(), false)).await.unwrap();

        let call = tool_call("list_documents", serde_json::json!({}));
        let result = execute_tool(&call, &db).await;
        assert!(result.success);
        assert!(result.output.contains("2 documents"));
    }

    #[tokio::test]
    async fn execute_list_documents_filtered_by_thread() {
        let db = mock_db();
        let t1 = db.create_thread(Thread::new("Work".into(), "".into())).await.unwrap();
        let t2 = db.create_thread(Thread::new("Personal".into(), "".into())).await.unwrap();
        let tid1 = t1.id_string().unwrap();
        let tid2 = t2.id_string().unwrap();
        db.create_document(Document::new("Work Doc".into(), tid1, true)).await.unwrap();
        db.create_document(Document::new("Home Doc".into(), tid2, true)).await.unwrap();

        let call = tool_call("list_documents", serde_json::json!({"thread": "Work"}));
        let result = execute_tool(&call, &db).await;
        assert!(result.success);
        assert!(result.output.contains("1 documents"));
        assert!(result.output.contains("Work Doc"));
    }

    /// C-COMMS CM11 (lot L2, v0.0.14): `list_contacts` reads the mail surface only. A contact
    /// that sits in the graph store, with no mail source given, is not shown to the model:
    /// neither its name nor its address. (Until v0.0.14 this test asserted the opposite, that
    /// the tool listed the graph store's contacts; CM11 removes that path.)
    #[tokio::test]
    async fn execute_list_contacts_shows_no_graph_store_contact_without_a_mail_source() {
        let db = mock_db();
        let mut contact = sovereign_db::schema::Contact::new("Alice".into(), false);
        contact.addresses.push(sovereign_db::schema::ChannelAddress {
            channel: sovereign_db::schema::ChannelType::Email,
            address: "alice@example.com".into(),
            display_name: None,
            is_primary: true,
        });
        db.create_contact(contact).await.unwrap();

        let call = tool_call("list_contacts", serde_json::json!({}));
        let result = execute_tool(&call, &db).await;
        assert!(!result.output.contains("Alice"), "a graph-store contact reached the model: {}", result.output);
        assert!(
            !result.output.contains("alice@example.com"),
            "a graph-store contact's address reached the model: {}",
            result.output
        );
    }

    /// C-DOC adoption step 3: the assistant creates through the document
    /// service — a version from creation, owned, provenance *assistant*.
    /// Updated for C-HOST AT10 (spec ch. 08, LH test author, 2026-11-14): the
    /// call names its thread; a call that names none creates nothing
    /// (`orchestrator_lh_tests::at10_write_tool_create_document_without_thread_creates_nothing`).
    #[tokio::test]
    async fn execute_write_tool_create_document() {
        use crate::docs_host::{build_document_service, testing};
        let store = testing::encrypted_memory_store("tool-create").await;
        let docs = build_document_service(store.clone(), Some(testing::account_key()), "t".into());
        let default = store.create_thread(Thread::new("Default".into(), "".into())).await.unwrap().id_string().unwrap();

        let call = tool_call("create_document", serde_json::json!({"title": "New Doc", "thread_name": "Default"}));
        let result = execute_write_tool(&call, store.as_ref(), Some(&docs)).await;
        assert!(result.success, "{}", result.output);
        assert!(result.output.contains("New Doc"));
        assert!(result.event.is_some());

        let listed = docs.list(None).await.unwrap();
        assert_eq!(listed.len(), 1);
        let view = docs.read(&listed[0].id).await.unwrap();
        assert_eq!(view.title, "New Doc");
        assert_eq!(view.thread_id, default, "in the thread named");
        assert_eq!(view.trust, sovereign_docs::Trust::Owned);
        assert_eq!(view.provenance, sovereign_docs::Provenance::Assistant);
        assert_eq!(docs.versions(&listed[0].id).await.unwrap().len(), 1, "a version from creation");
    }

    /// Without a document service (no unlocked session) nothing is created.
    /// The call names its thread (C-HOST AT10), so only the service is missing.
    #[tokio::test]
    async fn execute_write_tool_create_document_without_a_service_creates_nothing() {
        let db = mock_db();
        db.create_thread(Thread::new("Default".into(), "".into())).await.unwrap();
        let call = tool_call("create_document", serde_json::json!({"title": "New Doc", "thread_name": "Default"}));
        let result = execute_write_tool(&call, &db, None).await;
        assert!(!result.success);
        assert!(result.event.is_none());
        assert!(db.list_documents(None).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn execute_write_tool_create_thread() {
        // THREAD-sync S1: the assistant creates threads through the document
        // service's stamped path. Same checks as before, plus that the thread
        // is in the store and stamped.
        use crate::docs_host::{build_document_service, testing};
        let store = testing::encrypted_memory_store("tool-create-thread").await;
        let docs = build_document_service(store.clone(), Some(testing::account_key()), "t".into());
        let call = tool_call("create_thread", serde_json::json!({"name": "Marketing"}));
        let result = execute_write_tool(&call, store.as_ref(), Some(&docs)).await;
        assert!(result.success, "{}", result.output);
        assert!(result.output.contains("Marketing"));
        assert!(result.event.is_some());
        let threads = store.list_threads().await.unwrap();
        assert_eq!(threads.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), vec!["Marketing"]);
        let id = threads[0].id_string().unwrap();
        assert!(docs.thread_stamp(&id).await.unwrap().is_some(), "written through the stamped path");
    }

    #[tokio::test]
    async fn execute_write_tool_rename_thread() {
        use crate::docs_host::{build_document_service, testing};
        let store = testing::encrypted_memory_store("tool-rename-thread").await;
        let docs = build_document_service(store.clone(), Some(testing::account_key()), "t".into());
        let id = docs.thread_create("Old Name", "").await.unwrap();
        let before = docs.thread_stamp(&id).await.unwrap();

        let call = tool_call("rename_thread", serde_json::json!({"old_name": "Old Name", "new_name": "New Name"}));
        let result = execute_write_tool(&call, store.as_ref(), Some(&docs)).await;
        assert!(result.success, "{}", result.output);
        assert!(result.output.contains("Renamed"));
        assert_eq!(store.get_thread(&id).await.unwrap().name, "New Name");
        assert!(docs.thread_stamp(&id).await.unwrap() > before, "a new stamp: the rename travels");
    }

    /// Without a document service (no unlocked session) no thread is created
    /// or renamed (THREAD-sync S1: a path without a service does not write).
    #[tokio::test]
    async fn execute_write_tool_thread_writes_without_a_service_write_nothing() {
        let db = mock_db();
        let call = tool_call("create_thread", serde_json::json!({"name": "Marketing"}));
        let result = execute_write_tool(&call, &db, None).await;
        assert!(!result.success);
        assert!(result.event.is_none());
        assert!(db.list_threads().await.unwrap().is_empty());

        db.create_thread(Thread::new("Old Name".into(), "".into())).await.unwrap();
        let call = tool_call("rename_thread", serde_json::json!({"old_name": "Old Name", "new_name": "New Name"}));
        let result = execute_write_tool(&call, &db, None).await;
        assert!(!result.success);
        assert_eq!(db.list_threads().await.unwrap()[0].name, "Old Name");
    }

    /// v0.0.12 lanes lot, M2 (rewritten by the lot's test author: it moved
    /// with no document service, through the store's unstamped move): the
    /// tool moves through the document service — same checks as before, plus
    /// that the document is in the new thread under a new stamp. Without a
    /// service: `orchestrator_lanes_tests.rs`.
    #[tokio::test]
    async fn execute_write_tool_move_document() {
        use crate::docs_host::{build_document_service, new_user_document, testing};
        let store = testing::encrypted_memory_store("tool-move-document").await;
        let docs = build_document_service(store.clone(), Some(testing::account_key()), "t".into());
        let tid1 = docs.thread_create("Source", "").await.unwrap();
        let tid2 = docs.thread_create("Dest", "").await.unwrap();
        let id = docs.create(new_user_document("My Doc", &tid1, "text")).await.unwrap().id;
        let before = docs.stored_state(&id).await.unwrap().meta.stamp;

        let call = tool_call("move_document", serde_json::json!({"document_title": "My Doc", "thread_name": "Dest"}));
        let result = execute_write_tool(&call, store.as_ref(), Some(&docs)).await;
        assert!(result.success, "{}", result.output);
        assert!(result.output.contains("Moved"));
        assert_eq!(docs.read(&id).await.unwrap().thread_id, tid2);
        assert!(docs.stored_state(&id).await.unwrap().meta.stamp > before, "a stamped move: it travels");
    }

    // --- strip_think_blocks tests ---

    #[test]
    fn strip_think_blocks_removes_thinking() {
        let output = "<think>Let me reason about this...</think>Here is the answer.";
        assert_eq!(strip_think_blocks(output), "Here is the answer.");
    }

    #[test]
    fn strip_think_blocks_no_think() {
        let output = "Just a normal response with no thinking.";
        assert_eq!(strip_think_blocks(output), output);
    }

    #[test]
    fn strip_think_blocks_unclosed() {
        let output = "Preamble<think>partial thinking that never closes";
        assert_eq!(strip_think_blocks(output), "Preamble");
    }

    #[test]
    fn strip_think_blocks_multiple() {
        let output = "<think>first</think>A<think>second</think>B";
        assert_eq!(strip_think_blocks(output), "AB");
    }

    #[test]
    fn strip_think_blocks_preserves_tool_call() {
        let output = "<think>reasoning</think>\n<tool_call>\n{\"name\":\"search_documents\",\"arguments\":{\"query\":\"test\"}}\n</tool_call>";
        let stripped = strip_think_blocks(output);
        assert!(stripped.contains("<tool_call>"));
        assert!(stripped.contains("search_documents"));
        assert!(!stripped.contains("<think>"));
    }

    #[test]
    fn strip_think_blocks_empty_think() {
        let output = "<think></think>Answer";
        assert_eq!(strip_think_blocks(output), "Answer");
    }
}
