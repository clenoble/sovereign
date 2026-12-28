//! Context gathering and multi-turn prompt assembly for the orchestrator.
//!
//! Builds workspace-aware prompts by querying the DB for current state,
//! converting session log entries into chat turns, and assembling multi-turn
//! ChatML prompts within a token budget.

use sovereign_db::GraphDB;

use super::format::PromptFormatter;
use crate::session_log::SessionEntry;

/// A single turn in conversation history.
#[derive(Debug, Clone)]
pub struct ChatTurn {
    pub role: ChatRole,
    pub content: String,
}

/// Role for a chat turn in the ChatML format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatRole {
    User,
    Assistant,
    Tool,
}

/// Snapshot of the workspace state for prompt injection.
#[derive(Debug, Clone)]
pub struct WorkspaceContext {
    pub thread_count: usize,
    pub doc_count: usize,
    pub thread_names: Vec<String>,
    pub recent_doc_titles: Vec<String>,
    pub contact_count: usize,
    pub unread_conversations: usize,
}

/// Gather workspace context from the database (fast read-only queries).
/// Document titles are masked as [`gather_workspace_context_masked`] masks
/// them without the account key: every detected value as its label.
pub async fn gather_workspace_context(db: &dyn GraphDB) -> WorkspaceContext {
    gather_workspace_context_masked(db, None).await
}

/// C-SWEEP SW3 (spec ch. 09): the workspace context, each recent document's
/// title masked where it is read, with the document's id (`mask`; `None`
/// reads one without the account key). Thread names are not covered (said in
/// the contract).
pub async fn gather_workspace_context_masked(
    db: &dyn GraphDB,
    mask: Option<&crate::pii::read_mask::ReadMask>,
) -> WorkspaceContext {
    let keyless;
    let mask = match mask {
        Some(m) => m,
        None => {
            keyless = crate::pii::read_mask::ReadMask::load(db, None).await;
            &keyless
        }
    };
    let threads = db.list_threads().await.unwrap_or_default();
    let docs = db.list_documents(None).await.unwrap_or_default();
    let contacts = db.list_contacts().await.unwrap_or_default();
    let conversations = db.list_conversations(None).await.unwrap_or_default();

    let unread = conversations.iter().filter(|c| c.unread_count > 0).count();

    // Sort by index to avoid cloning all titles — only clone the top 10.
    let mut indices: Vec<usize> = (0..docs.len()).collect();
    indices.sort_by(|&a, &b| docs[b].modified_at.cmp(&docs[a].modified_at));

    WorkspaceContext {
        thread_count: threads.len(),
        doc_count: docs.len(),
        // C-MERGE MG3: the names the model places documents in are the live
        // threads' only; the count is of all threads, as their lanes are
        // drawn (decision made by Claude Fable 5.2 (2026-11-17), based on principles set by the project owner
        // (2026-11-14)).
        thread_names: threads.iter().filter(|t| !t.is_ended()).take(10).map(|t| t.name.clone()).collect(),
        recent_doc_titles: indices
            .iter()
            .take(10)
            .map(|&i| mask.mask(&docs[i].id_string().unwrap_or_default(), &docs[i].title))
            .collect(),
        contact_count: contacts.len(),
        unread_conversations: unread,
    }
}

/// Format workspace context as a concise text block for the system prompt.
///
/// Thread names and recent document titles are user-data (external w.r.t.
/// the trusted system prompt) and may carry injected instructions, so they
/// are wrapped in a low-authority fence via [`crate::injection::fence_external`].
/// Use [`format_workspace_context_scanned`] when you also need the injection
/// matches to surface to the user.
pub fn format_workspace_context(ctx: &WorkspaceContext) -> String {
    format_workspace_context_scanned(ctx).0
}

/// Like [`format_workspace_context`] but also returns any injection matches
/// detected in the fenced external sections (thread names + doc titles), so
/// the caller can emit `InjectionDetected` events.
pub fn format_workspace_context_scanned(
    ctx: &WorkspaceContext,
) -> (String, Vec<crate::injection::InjectionMatch>) {
    let mut out = format!(
        "Workspace: {} threads, {} documents, {} contacts",
        ctx.thread_count, ctx.doc_count, ctx.contact_count
    );
    if ctx.unread_conversations > 0 {
        out.push_str(&format!(", {} unread conversations", ctx.unread_conversations));
    }
    out.push('\n');

    let mut matches = Vec::new();
    if !ctx.thread_names.is_empty() {
        let (fenced, m) =
            crate::injection::fence_external("thread names", &ctx.thread_names.join(", "));
        if let Some(m) = m {
            matches.push(m);
        }
        out.push_str(&fenced);
        out.push('\n');
    }
    if !ctx.recent_doc_titles.is_empty() {
        let (fenced, m) = crate::injection::fence_external(
            "recent document titles",
            &ctx.recent_doc_titles.join(", "),
        );
        if let Some(m) = m {
            matches.push(m);
        }
        out.push_str(&fenced);
        out.push('\n');
    }
    (out, matches)
}

/// Format the latest vision scene caption as a system-prompt block. Returns ""
/// when there is no scene (or it is blank), so callers can append it
/// unconditionally.
pub fn format_vision_context(scene: Option<&str>) -> String {
    format_vision_context_scanned(scene).0
}

/// Like [`format_vision_context`] but also returns any injection match found
/// in the (untrusted) VLM caption. The caption is model-generated from camera
/// input an attacker can control (a sign held up to the lens), so it's fenced
/// as low-authority data.
pub fn format_vision_context_scanned(
    scene: Option<&str>,
) -> (String, Option<crate::injection::InjectionMatch>) {
    match scene {
        Some(s) if !s.trim().is_empty() => {
            let (fenced, m) = crate::injection::fence_external("camera scene caption", s.trim());
            (format!("\nVISION — what you currently see through the camera:\n{fenced}\n"), m)
        }
        _ => (String::new(), None),
    }
}

/// Convert session log entries into chat turns for prompt injection.
///
/// Only `user_input` entries with mode "chat" and `chat_response` entries
/// become turns. Other entries (search, action) are skipped to keep the
/// conversation focused on the chat flow.
pub fn session_entries_to_chat_turns(entries: &[SessionEntry]) -> Vec<ChatTurn> {
    let mut turns = Vec::new();
    for entry in entries {
        match entry.entry_type.as_str() {
            "user_input" => {
                if entry.mode.as_deref() == Some("chat") {
                    if let Some(ref content) = entry.content {
                        turns.push(ChatTurn {
                            role: ChatRole::User,
                            content: content.clone(),
                        });
                    }
                }
            }
            "chat_response" => {
                if let Some(ref content) = entry.content {
                    turns.push(ChatTurn {
                        role: ChatRole::Assistant,
                        content: content.clone(),
                    });
                }
            }
            _ => {}
        }
    }
    turns
}

/// Build a prompt from a full history using the given formatter.
///
/// Truncates history from the oldest turns to fit within `max_history_chars`.
/// If no formatter is provided, defaults to ChatML.
pub fn build_prompt_from_full_history(
    system: &str,
    history: &[ChatTurn],
    max_history_chars: usize,
    formatter: Option<&dyn PromptFormatter>,
) -> String {
    let default_fmt = super::format::ChatMLFormatter;
    let fmt: &dyn PromptFormatter = formatter.unwrap_or(&default_fmt);

    // Walk backward, accumulating character count to fit budget.
    let mut kept_turns: Vec<&ChatTurn> = Vec::new();
    let mut char_count = 0;
    for turn in history.iter().rev() {
        let turn_len = turn.content.len() + 30; // overhead for role tags
        if char_count + turn_len > max_history_chars {
            break;
        }
        char_count += turn_len;
        kept_turns.push(turn);
    }
    kept_turns.reverse();

    let owned_turns: Vec<ChatTurn> = kept_turns.into_iter().cloned().collect();
    fmt.format_conversation(system, &owned_turns)
}

/// Character-to-token estimate using the formatter's chars-per-token ratio.
/// Defaults to 3.5 (Qwen/ChatML) if no formatter provided.
pub fn estimate_tokens(text: &str, formatter: Option<&dyn PromptFormatter>) -> usize {
    let cpt = formatter.map_or(3.5, |f| f.chars_per_token());
    (text.len() as f64 / cpt).ceil() as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_history_produces_valid_chatml() {
        let prompt = build_prompt_from_full_history("You are helpful.", &[], 6000, None);
        assert!(prompt.starts_with("<|im_start|>system\n"));
        assert!(prompt.contains("You are helpful."));
        assert!(prompt.ends_with("<|im_start|>assistant\n"));
    }

    #[test]
    fn multi_turn_history_included() {
        let turns = vec![
            ChatTurn {
                role: ChatRole::User,
                content: "hello".into(),
            },
            ChatTurn {
                role: ChatRole::Assistant,
                content: "hi there".into(),
            },
            ChatTurn {
                role: ChatRole::User,
                content: "list threads".into(),
            },
        ];
        let prompt = build_prompt_from_full_history("sys", &turns, 6000, None);
        assert!(prompt.contains("<|im_start|>user\nhello\n<|im_end|>"));
        assert!(prompt.contains("<|im_start|>assistant\nhi there\n<|im_end|>"));
        assert!(prompt.contains("<|im_start|>user\nlist threads\n<|im_end|>"));
    }

    #[test]
    fn history_truncation_keeps_recent() {
        let turns: Vec<ChatTurn> = (0..20)
            .map(|i| ChatTurn {
                role: ChatRole::User,
                content: format!("message number {i} with some extra text for length"),
            })
            .collect();
        // Very small budget — only a few turns should fit
        let prompt = build_prompt_from_full_history("sys", &turns, 200, None);
        // Should NOT contain the earliest messages
        assert!(!prompt.contains("message number 0"));
        // Should contain the latest
        assert!(prompt.contains("message number 19"));
    }

    #[test]
    fn session_entries_to_chat_turns_filters_correctly() {
        let entries = vec![
            SessionEntry {
                ts: "2026-02-18T09:15:00Z".into(),
                entry_type: "user_input".into(),
                content: Some("search notes".into()),
                mode: Some("text".into()),
                intent: Some("search".into()),
                action: None,
                details: None,
            },
            SessionEntry {
                ts: "2026-02-18T14:30:00Z".into(),
                entry_type: "user_input".into(),
                content: Some("what threads?".into()),
                mode: Some("chat".into()),
                intent: Some("chat".into()),
                action: None,
                details: None,
            },
            SessionEntry {
                ts: "2026-02-18T14:30:03Z".into(),
                entry_type: "chat_response".into(),
                content: Some("You have 4 threads.".into()),
                action: None,
                details: None,
                mode: None,
                intent: None,
            },
            SessionEntry {
                ts: "2026-02-18T15:00:00Z".into(),
                entry_type: "orchestrator_action".into(),
                content: None,
                action: Some("search".into()),
                details: Some("found 1".into()),
                mode: None,
                intent: None,
            },
        ];

        let turns = session_entries_to_chat_turns(&entries);
        // Only chat user_input + chat_response should be kept
        assert_eq!(turns.len(), 2);
        assert_eq!(turns[0].role, ChatRole::User);
        assert_eq!(turns[0].content, "what threads?");
        assert_eq!(turns[1].role, ChatRole::Assistant);
        assert_eq!(turns[1].content, "You have 4 threads.");
    }

    #[test]
    fn format_workspace_context_basic() {
        let ctx = WorkspaceContext {
            thread_count: 4,
            doc_count: 14,
            thread_names: vec!["Research".into(), "Development".into()],
            recent_doc_titles: vec!["Project Plan".into(), "Budget".into()],
            contact_count: 5,
            unread_conversations: 2,
        };
        let text = format_workspace_context(&ctx);
        assert!(text.contains("4 threads"));
        assert!(text.contains("14 documents"));
        assert!(text.contains("5 contacts"));
        assert!(text.contains("2 unread"));
        assert!(text.contains("Research, Development"));
        assert!(text.contains("Project Plan, Budget"));
    }

    #[test]
    fn format_vision_context_present_and_absent() {
        assert_eq!(format_vision_context(None), "");
        assert_eq!(format_vision_context(Some("   ")), "");
        let s = format_vision_context(Some("a person making a shush sign"));
        assert!(s.contains("VISION"));
        assert!(s.contains("a person making a shush sign"));
    }

    #[test]
    fn tool_turn_rendered_correctly() {
        let turns = vec![
            ChatTurn {
                role: ChatRole::User,
                content: "search for X".into(),
            },
            ChatTurn {
                role: ChatRole::Assistant,
                content: "<tool_call>\n{\"name\":\"search\"}\n</tool_call>".into(),
            },
            ChatTurn {
                role: ChatRole::Tool,
                content: "[search] Found 2 results.".into(),
            },
        ];
        let prompt = build_prompt_from_full_history("sys", &turns, 6000, None);
        assert!(prompt.contains("<|im_start|>tool\n[search] Found 2 results.\n<|im_end|>"));
    }

    #[test]
    fn estimate_tokens_rough() {
        // "hello world" = 11 chars → ~4 tokens
        let tokens = estimate_tokens("hello world", None);
        assert!(tokens >= 3 && tokens <= 5);
    }
}
