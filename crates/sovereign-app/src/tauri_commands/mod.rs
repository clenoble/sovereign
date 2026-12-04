pub mod ai;
pub mod auth;
#[cfg(feature = "encryption")]
pub mod backup;
pub mod browser;
pub mod canvas;
pub mod contacts;
pub mod access_recovery;
pub mod documents;
pub mod guardian;
pub mod mobile;
pub mod outside_link;
#[cfg(feature = "encryption")]
pub mod pairing;
pub mod sync_alerts;
pub mod pii;
pub mod quarantined_log;
#[cfg(feature = "encryption")]
pub mod recovery;
pub mod suggestions;
pub mod threads;
pub mod voice;
#[cfg(test)]
mod keystroke_dto_tests;
// SW10 (lot F, v0.0.14): written before the code by its test author.
#[cfg(test)]
mod sw10_outcome_dto_tests;

use std::collections::HashSet;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sovereign_core::interfaces::{FeedbackEvent, OrchestratorEvent};
use sovereign_core::security::ActionDecision;
use sovereign_db::GraphDB;
use sovereign_db::schema::{MessageDirection, ReadStatus, RelationType};
use tauri::State;

use crate::err::ToStringErr;
use crate::tauri_state::AppState;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Aggregated conversation stats per contact.
struct ContactAggregates {
    unread_by_contact: std::collections::HashMap<String, u32>,
    channels_by_contact: std::collections::HashMap<String, HashSet<String>>,
}

/// Compute unread counts and channel sets per contact from all conversations.
async fn aggregate_conversations(db: &dyn GraphDB) -> Result<ContactAggregates, String> {
    let conversations = db.list_conversations(None).await.str_err()?;
    let mut unread_by_contact: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    let mut channels_by_contact: std::collections::HashMap<String, HashSet<String>> = std::collections::HashMap::new();
    for conv in &conversations {
        for pid in &conv.participant_contact_ids {
            *unread_by_contact.entry(pid.clone()).or_default() += conv.unread_count;
            channels_by_contact
                .entry(pid.clone())
                .or_default()
                .insert(conv.channel.to_string());
        }
    }
    Ok(ContactAggregates { unread_by_contact, channels_by_contact })
}

// ---------------------------------------------------------------------------
// DTOs (serializable types returned to the frontend)
// ---------------------------------------------------------------------------

#[derive(Serialize)]
pub struct AppStatus {
    pub documents: usize,
    pub threads: usize,
    pub contacts: usize,
    pub orchestrator_available: bool,
}

#[derive(Serialize)]
pub struct DocSummary {
    pub id: String,
    pub title: String,
    pub thread_id: String,
    pub is_owned: bool,
    pub modified_at: String,
}

#[derive(Serialize)]
pub struct ThreadSummary {
    pub id: String,
    pub name: String,
    pub description: String,
}

#[derive(Serialize)]
pub struct SearchHit {
    pub id: String,
    pub title: String,
    pub snippet: String,
}

#[derive(Serialize, Debug)]
pub struct FullDocument {
    pub id: String,
    pub title: String,
    pub body: String,
    pub images: Vec<ContentImageDto>,
    pub videos: Vec<ContentVideoDto>,
    pub thread_id: String,
    pub is_owned: bool,
    pub created_at: String,
    pub modified_at: String,
    /// The revision a save of this state must be based on (C-DOC adoption
    /// step 2): `save_document` refuses a save on any other revision.
    pub revision: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ContentImageDto {
    pub path: String,
    pub caption: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ContentVideoDto {
    pub path: String,
    pub caption: String,
    pub duration_secs: Option<f64>,
    pub thumbnail_path: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CommitSummaryDto {
    pub id: String,
    pub message: String,
    pub timestamp: String,
    pub snapshot_title: String,
    pub snapshot_preview: String,
    /// `sovereign_docs::VERSION_COULD_NOT_BE_READ` when this version could not
    /// be read: then `snapshot_title` and `snapshot_preview` are empty, never
    /// its ciphertext. `None` when it was read (item C5 of v0.0.13; seam by its
    /// test author).
    pub could_not_read: Option<String>,
}

#[derive(Serialize)]
pub struct SkillInfo {
    pub skill_name: String,
    pub actions: Vec<SkillActionInfo>,
}

#[derive(Serialize)]
pub struct SkillActionInfo {
    pub action_id: String,
    pub label: String,
}

#[derive(Serialize)]
pub struct SkillResultDto {
    pub kind: String,
    pub body: Option<String>,
    pub images: Option<Vec<ContentImageDto>>,
    pub videos: Option<Vec<ContentVideoDto>>,
    pub file_name: Option<String>,
    pub file_mime: Option<String>,
    pub file_data_base64: Option<String>,
    pub structured_kind: Option<String>,
    pub structured_json: Option<String>,
}

#[derive(Serialize)]
pub struct ModelEntryDto {
    pub filename: String,
    pub size_mb: f64,
    pub is_router: bool,
    pub is_reasoning: bool,
}

// -- Phase 3 DTOs --

#[derive(Serialize)]
pub struct CanvasMessageDto {
    pub id: String,
    pub conversation_id: String,
    pub thread_id: String,
    pub contact_id: String,
    pub subject: String,
    pub is_outbound: bool,
    pub sent_at: String,
}

#[derive(Serialize)]
pub struct CanvasData {
    pub documents: Vec<CanvasDocDto>,
    pub threads: Vec<ThreadDto>,
    pub relationships: Vec<RelationshipDto>,
    pub contacts: Vec<ContactSummaryDto>,
    pub milestones: Vec<MilestoneDto>,
    pub messages: Vec<CanvasMessageDto>,
}

#[derive(Serialize)]
pub struct CanvasDocDto {
    pub id: String,
    pub title: String,
    pub thread_id: String,
    pub is_owned: bool,
    pub spatial_x: f32,
    pub spatial_y: f32,
    pub created_at: String,
    pub modified_at: String,
    /// C-DOC G32 (spec ch. 03): the time the card is shown at — the last
    /// edit, held to its thread's end date when the thread has ended (MG2).
    pub shown_at: String,
    pub reliability_classification: Option<String>,
    pub reliability_score: Option<f32>,
    pub source_url: Option<String>,
}

#[derive(Serialize)]
pub struct ThreadDto {
    pub id: String,
    pub name: String,
    pub description: String,
    pub created_at: String,
    /// C-MERGE (spec ch. 03, MG1-MG3): the raw id of the thread this one was
    /// merged into; `None` when it is not ended. Fields by the B1 test author.
    pub merged_into: Option<String>,
    /// The name of that thread, for the lane's mark (MG2).
    pub merged_into_name: Option<String>,
    /// The end date (RFC 3339, UTC): the merge stamp's time (MG2).
    pub ended_at: Option<String>,
}

#[derive(Serialize)]
pub struct RelationshipDto {
    pub id: String,
    pub from_doc_id: String,
    pub to_doc_id: String,
    pub relation_type: String,
    pub strength: f32,
}

#[derive(Serialize)]
pub struct ContactSummaryDto {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub unread_count: u32,
    pub channels: Vec<String>,
}

#[derive(Serialize)]
pub struct ContactDetailDto {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub notes: String,
    pub addresses: Vec<ChannelAddressDto>,
    pub conversations: Vec<ConversationDto>,
}

#[derive(Serialize)]
pub struct ChannelAddressDto {
    pub channel: String,
    pub address: String,
    pub display_name: Option<String>,
    pub is_primary: bool,
}

#[derive(Serialize)]
pub struct ConversationDto {
    pub id: String,
    pub title: String,
    pub channel: String,
    pub participant_ids: Vec<String>,
    pub unread_count: u32,
    pub last_message_at: Option<String>,
}

#[derive(Serialize)]
pub struct MessageDto {
    pub id: String,
    pub conversation_id: String,
    pub direction: String,
    pub from_contact_id: String,
    pub subject: Option<String>,
    pub body: String,
    pub sent_at: String,
    pub read_status: String,
}

#[derive(Serialize)]
pub struct MilestoneDto {
    pub id: String,
    pub title: String,
    pub timestamp: String,
    pub thread_id: String,
    pub description: String,
}

// -- Phase 4 DTOs --

#[derive(Serialize)]
pub struct AuthCheckResult {
    pub needs_onboarding: bool,
    pub needs_login: bool,
    pub crypto_enabled: bool,
    /// v0.0.12 lot 1, P2: `auth.store` exists but the setup did not finish
    /// (killed after the store, or a later step failed, P2b). The frontend
    /// shows the notice once, after the next successful login: "Setup was
    /// interrupted before it finished. Your account works; your safety phrase
    /// and typing profile may not have been saved." That login writes the
    /// `onboarding_done` marker, so the flag is false from the launch after.
    pub setup_incomplete: bool,
}

/// What `complete_onboarding` and `complete_onboarding_paired` report when
/// they succeed (v0.0.12 lot 1, P2b). Once `auth.store` is written the account
/// exists, so a later failure (the salt file, the session, sample documents,
/// the safety phrase, the typing profile, the marker) does not fail the
/// command: it succeeds with `incomplete: true`, the wizard goes to the login
/// screen, and the first login shows P2's notice.
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnboardingOutcome {
    pub incomplete: bool,
}

#[derive(Serialize)]
pub struct PasswordValidationDto {
    pub valid: bool,
    pub errors: Vec<String>,
}

#[derive(Serialize)]
pub struct UserProfileDto {
    pub user_id: String,
    pub designation: String,
    pub nickname: Option<String>,
    pub bubble_style: String,
    pub display_name: Option<String>,
}

#[derive(Deserialize)]
pub struct SaveProfileDto {
    pub nickname: Option<String>,
    pub bubble_style: Option<String>,
    pub display_name: Option<String>,
}

#[derive(Serialize)]
pub struct AppConfigDto {
    pub ai_model_dir: String,
    pub ai_router_model: String,
    pub ai_reasoning_model: String,
    pub ai_n_gpu_layers: i32,
    pub ai_n_ctx: u32,
    pub ai_prompt_format: String,
    pub crypto_enabled: bool,
    pub crypto_keystroke_enabled: bool,
    pub crypto_max_login_attempts: u32,
    pub crypto_lockout_seconds: u32,
    pub ui_theme: String,
}

#[derive(Deserialize)]
#[allow(dead_code)] // crypto-gated fields only read with encryption feature
pub struct OnboardingData {
    pub nickname: Option<String>,
    pub bubble_style: Option<String>,
    pub seed_sample_data: bool,
    pub password: Option<String>,
    /// v0.0.12 lot 1, P3: the second entry of each value typed twice. A given
    /// password, duress password or safety phrase whose confirmation is
    /// absent or differs is refused before anything is written.
    #[serde(default)]
    pub password_confirm: Option<String>,
    pub duress_password: Option<String>,
    #[serde(default)]
    pub duress_confirm: Option<String>,
    pub canary_phrase: Option<String>,
    #[serde(default)]
    pub canary_confirm: Option<String>,
    pub keystrokes: Vec<Vec<KeystrokeSampleDto>>,
}

/// One typing sample sent with login or onboarding.
///
/// Typing timings are optional input (spec ch. 07, *Keystroke dynamics*; finding 20): a
/// missing, partial or malformed sample never makes the command's arguments fail to decode.
/// Such a sample decodes to an unusable one (empty `key`, zero timings) which consumers
/// skip — see [`KeystrokeSampleDto::is_usable`].
#[derive(Clone, Debug)]
#[allow(dead_code)] // fields only read with encryption feature
pub struct KeystrokeSampleDto {
    pub key: String,
    pub press_ms: u64,
    pub release_ms: u64,
}

#[allow(dead_code)] // only read with encryption feature
impl KeystrokeSampleDto {
    /// A sample whose key and both timings were present and well-formed.
    pub fn is_usable(&self) -> bool {
        !self.key.is_empty()
    }
}

impl<'de> Deserialize<'de> for KeystrokeSampleDto {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let v = serde_json::Value::deserialize(deserializer)?;
        let key = v.get("key").and_then(|k| k.as_str());
        let press = v.get("press_ms").and_then(|p| p.as_u64());
        let release = v.get("release_ms").and_then(|r| r.as_u64());
        Ok(match (key, press, release) {
            (Some(key), Some(press_ms), Some(release_ms)) if !key.is_empty() => {
                KeystrokeSampleDto { key: key.to_string(), press_ms, release_ms }
            }
            // Anything else is ignored downstream, never refused here.
            _ => KeystrokeSampleDto { key: String::new(), press_ms: 0, release_ms: 0 },
        })
    }
}

