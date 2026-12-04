/** Typed wrappers around Tauri invoke() calls. */

import { invoke } from '@tauri-apps/api/core';

export interface AppStatus {
	documents: number;
	threads: number;
	contacts: number;
	orchestrator_available: boolean;
}

export interface DocSummary {
	id: string;
	title: string;
	thread_id: string;
	is_owned: boolean;
	modified_at: string;
}

export interface ThreadSummary {
	id: string;
	name: string;
	description: string;
}

export interface SearchHit {
	id: string;
	title: string;
	snippet: string;
}

export interface FullDocument {
	id: string;
	title: string;
	body: string;
	images: ContentImageDto[];
	videos: ContentVideoDto[];
	thread_id: string;
	is_owned: boolean;
	created_at: string;
	modified_at: string;
	/** The revision a save of this state is based on (C-DOC adoption step 2). */
	revision: string;
	/** C-SWEEP SW5 (spec ch. 09): the title and the text with each
	 *  personal-data token as its type's label (`get_document_labelled`), what
	 *  the phone shows; never the stored form `[pii:<id>]`. Seam by the test
	 *  author of lot LS(a). */
	labelled_title?: string;
	labelled_body?: string;
}

export interface ContentImageDto {
	path: string;
	caption: string;
}

export interface ContentVideoDto {
	path: string;
	caption: string;
	duration_secs: number | null;
	thumbnail_path: string | null;
}

export interface CommitSummary {
	id: string;
	message: string;
	timestamp: string;
	snapshot_title: string;
	snapshot_preview: string;
	/** Item C5 of v0.0.13 (spec ch. 03, *What cannot be read is never shown as
	 *  empty*): the backend's sentence when this version could not be read;
	 *  then the title and the preview are empty. Null when it was read. */
	could_not_read?: string | null;
	/** HN1-HN3 (spec ch. 12): the row's words, devices by their names and versions by their
	 *  local date and time, never a raw id; `message` stays the stored one. Seam by the test
	 *  author of HN on the phone. */
	shown_message?: string;
	/** HN2: the row's own time, `YYYY-MM-DD HH:MM` in local time; `timestamp` stays RFC 3339. */
	local_time?: string;
}

/** What `restore_commit` answers (HN4): the document, and the sentence when the version chosen
 *  was already the current one (nothing written). Seam by the test author of HN on the phone. */
export interface RestoredDto {
	document: FullDocument;
	already_current: string | null;
}

/** What `list_commits` answers from item C5 on (seam by its test author; the
 *  binding's type is the implementer's to change): the versions, or, when
 *  they could not be read, none and the backend's sentence in their place. */
export interface CommitListDto {
	commits: CommitSummary[];
	could_not_read: string | null;
}

/** The documents whose history this session could not read, for the phone's
 *  sync alerts: how many, and the backend's sentence (null when none). */
export interface HistoriesNotReadDto {
	count: number;
	sentence: string | null;
}

export interface SkillInfo {
	skill_name: string;
	actions: SkillActionInfo[];
}

export interface SkillActionInfo {
	action_id: string;
	label: string;
}

export interface SkillResultDto {
	kind: string;
	body?: string;
	images?: ContentImageDto[];
	videos?: ContentVideoDto[];
	file_name?: string;
	file_mime?: string;
	file_data_base64?: string;
	structured_kind?: string;
	structured_json?: string;
}

export interface ModelEntry {
	filename: string;
	size_mb: number;
	is_router: boolean;
	is_reasoning: boolean;
}

// Health / status
export const getStatus = () => invoke<AppStatus>('get_status');

// Chat
export const chatMessage = (message: string) => invoke<void>('chat_message', { message });

// Search
export const searchDocuments = (query: string) => invoke<SearchHit[]>('search_documents', { query });
export const searchQuery = (query: string) => invoke<void>('search_query', { query });

// Action gate
export const approveAction = () => invoke<void>('approve_action');
export const rejectAction = (reason: string) => invoke<void>('reject_action', { reason });

// Theme
export const toggleTheme = () => invoke<string>('toggle_theme');
export const getTheme = () => invoke<string>('get_theme');

// Document CRUD
export const getDocument = (id: string) => invoke<FullDocument>('get_document', { id });
/** Save through the document service. Refused (nothing written) when the
 *  document changed since `baseRevision` was read — the error then starts with
 *  `SAVE_CONFLICT_PREFIX`. Returns the document as stored (personal data
 *  replaced by tokens, the new revision). */
export const saveDocument = (
	id: string,
	title: string,
	body: string,
	images: ContentImageDto[],
	videos: ContentVideoDto[],
	baseRevision: string,
	explicit = false
) =>
	invoke<FullDocument>('save_document', { id, title, body, images, videos, baseRevision, explicit });
/** Start of the `save_document` error when the document changed elsewhere. */
export const SAVE_CONFLICT_PREFIX = 'conflict: ';
export const createDocument = (title: string, threadId: string) =>
	invoke<string>('create_document', { title, threadId });
export const closeDocument = (id: string) => invoke<void>('close_document', { id });

// Version history
export const listCommits = (docId: string) => invoke<CommitListDto>('list_commits', { docId });
/** Item C5: the count of histories this session could not read (its command
 *  is the implementer's to write and register). */
export const historiesNotRead = () => invoke<HistoriesNotReadDto>('histories_not_read');
/** C-LOG's host lot (spec ch. 08, DG3): what remains readable of the logged-in persona's most
 *  recent quarantine, for her window only; `null` when there is none. */
export interface ReadableLogDto {
	entries: string[];
	after_the_break: number;
	order_not_guaranteed: boolean;
	earlier: string[];
}
export const quarantinedLogReadable = () => invoke<ReadableLogDto | null>('quarantined_log_readable');
/** C-LOG's host lot (spec ch. 08, DG4): deletes that quarantine; refused unless `confirmed`. */
export const deleteQuarantinedLog = (confirmed: boolean) => invoke<void>('delete_quarantined_log', { confirmed });
export const restoreCommit = (docId: string, commitId: string) =>
	invoke<RestoredDto>('restore_commit', { docId, commitId });

// Skills
export const listSkillsForDoc = (docTitle: string) =>
	invoke<SkillInfo[]>('list_skills_for_doc', { docTitle });
export const executeSkill = (skillName: string, action: string, docId: string, params: string) =>
	invoke<SkillResultDto>('execute_skill', { skillName, action, docId, params });
export const listAllSkills = () => invoke<SkillInfo[]>('list_all_skills');

// Model management
export const scanModels = () => invoke<ModelEntry[]>('scan_models');
export const assignModelRole = (filename: string, role: string) =>
	invoke<void>('assign_model_role', { filename, role });
export const deleteModel = (filename: string) => invoke<void>('delete_model', { filename });

// ---------------------------------------------------------------------------
// Phase 3: Canvas, Threads, Contacts, Messaging
// ---------------------------------------------------------------------------

export interface CanvasDocDto {
	id: string;
	title: string;
	thread_id: string;
	is_owned: boolean;
	spatial_x: number;
	spatial_y: number;
	created_at: string;
	modified_at: string;
	/** C-DOC G32 (spec ch. 03): the time the card is shown at — the last edit,
	 *  held to its thread's end date when the thread has ended (MG2). */
	shown_at: string;
	reliability_classification: string | null;
	reliability_score: number | null;
	source_url: string | null;
}

export interface ThreadDto {
	id: string;
	name: string;
	description: string;
	created_at: string;
	/** C-MERGE (spec ch. 03, MG1-MG3): the id of the thread this one was merged
	 *  into; absent or null when it is not ended. Fields by the B1 test author. */
	merged_into?: string | null;
	/** The name of that thread, for the lane's mark (MG2). */
	merged_into_name?: string | null;
	/** The end date (RFC 3339, UTC): the merge stamp's time (MG2). */
	ended_at?: string | null;
}

export interface RelationshipDto {
	id: string;
	from_doc_id: string;
	to_doc_id: string;
	relation_type: string;
	strength: number;
}

export interface ContactSummaryDto {
	id: string;
	name: string;
	avatar: string | null;
	unread_count: number;
	channels: string[];
}

export interface ContactDetailDto {
	id: string;
	name: string;
	avatar: string | null;
	notes: string;
	addresses: ChannelAddressDto[];
	conversations: ConversationDto[];
}

export interface ChannelAddressDto {
	channel: string;
	address: string;
	display_name: string | null;
	is_primary: boolean;
}

export interface ConversationDto {
	id: string;
	title: string;
	channel: string;
	participant_ids: string[];
	unread_count: number;
	last_message_at: string | null;
}

export interface MessageDto {
	id: string;
	conversation_id: string;
	direction: string;
	from_contact_id: string;
	subject: string | null;
	body: string;
	sent_at: string;
	read_status: string;
}

export interface MilestoneDto {
	id: string;
	title: string;
	timestamp: string;
	thread_id: string;
	description: string;
}

export interface CanvasMessageDto {
	id: string;
	conversation_id: string;
	thread_id: string;
	contact_id: string;
	subject: string;
	is_outbound: boolean;
	sent_at: string;
}

export interface CanvasData {
	documents: CanvasDocDto[];
	threads: ThreadDto[];
	relationships: RelationshipDto[];
	contacts: ContactSummaryDto[];
	milestones: MilestoneDto[];
	messages: CanvasMessageDto[];
}

// Canvas
export const canvasLoad = () => invoke<CanvasData>('canvas_load');
export const updateDocumentPosition = (id: string, x: number, y: number) =>
	invoke<void>('update_document_position', { id, x, y });
export const canvasLoadMessages = (tMin: string, tMax: string, limit?: number) =>
	invoke<CanvasMessageDto[]>('canvas_load_messages', { tMin, tMax, limit: limit ?? 200 });

// Thread CRUD
export const createThread = (name: string, description: string) =>
	invoke<ThreadDto>('create_thread', { name, description });
export const updateThread = (id: string, name?: string, description?: string) =>
	invoke<ThreadDto>('update_thread', { id, name: name ?? null, description: description ?? null });
export const deleteThread = (id: string) => invoke<void>('delete_thread', { id });
export const moveDocumentToThread = (docId: string, threadId: string) =>
	invoke<void>('move_document_to_thread', { docId, threadId });

// Contacts & messaging
export const listContacts = () => invoke<ContactSummaryDto[]>('list_contacts');
export const getContactDetail = (id: string) => invoke<ContactDetailDto>('get_contact_detail', { id });
export const listConversations = (contactId?: string) =>
	invoke<ConversationDto[]>('list_conversations', { contactId: contactId ?? null });
export const listMessages = (conversationId: string, before?: string, limit: number = 50) =>
	invoke<MessageDto[]>('list_messages', { conversationId, before: before ?? null, limit });
export const markMessageRead = (id: string) => invoke<void>('mark_message_read', { id });
export const createRelationship = (fromId: string, toId: string, relationType: string, strength: number) =>
	invoke<void>('create_relationship', { fromId, toId, relationType, strength });

// ---------------------------------------------------------------------------
// Phase 4: Auth, Onboarding, Settings, Document deletion
// ---------------------------------------------------------------------------

export interface AuthCheckResult {
	needs_onboarding: boolean;
	needs_login: boolean;
	crypto_enabled: boolean;
	/** v0.0.12 P5g: `auth.store` exists and setup did not finish; cleared by the backend at
	 *  the first login of either persona. */
	setup_incomplete: boolean;
}

export interface PasswordValidationDto {
	valid: boolean;
	errors: string[];
}

export interface UserProfileDto {
	user_id: string;
	designation: string;
	nickname: string | null;
	bubble_style: string;
	display_name: string | null;
}

export interface SaveProfileDto {
	nickname?: string;
	bubble_style?: string;
	display_name?: string;
}

export interface AppConfigDto {
	ai_model_dir: string;
	ai_router_model: string;
	ai_reasoning_model: string;
	ai_n_gpu_layers: number;
	ai_n_ctx: number;
	ai_prompt_format: string;
	crypto_enabled: boolean;
	crypto_keystroke_enabled: boolean;
	crypto_max_login_attempts: number;
	crypto_lockout_seconds: number;
	ui_theme: string;
}

export interface KeystrokeSampleDto {
	key: string;
	press_ms: number;
	release_ms: number;
}

export interface OnboardingData {
	nickname: string | null;
	bubble_style: string | null;
	seed_sample_data: boolean;
	password: string | null;
	duress_password: string | null;
	canary_phrase: string | null;
	/** v0.0.12 P5f: each confirmation is trimmed, and null exactly when its value is. */
	password_confirm: string | null;
	duress_confirm: string | null;
	canary_confirm: string | null;
	keystrokes: KeystrokeSampleDto[][];
}

// Auth
export const checkAuthState = () => invoke<AuthCheckResult>('check_auth_state');
/** The backend-owned designation the wizard should display (== what gets saved). */
export const getOnboardingDesignation = () => invoke<string>('onboarding_designation');
export const validatePassword = (password: string, keystrokes: KeystrokeSampleDto[]) =>
	invoke<string>('validate_password', { password, keystrokes });
export const validatePasswordPolicy = (password: string) =>
	invoke<PasswordValidationDto>('validate_password_policy', { password });

// Onboarding
/** v0.0.12 P5e: `{ incomplete: true }` means the account was created but setup did
 *  not finish (P2); a backend that returns nothing resolves to void/null. */
export const completeOnboarding = (data: OnboardingData) =>
	invoke<{ incomplete?: boolean } | null | void>('complete_onboarding', { data });

// Profile
export const getProfile = () => invoke<UserProfileDto>('get_profile');
export const saveProfile = (data: SaveProfileDto) =>
	invoke<void>('save_profile', { data });

// Config
export const getConfig = () => invoke<AppConfigDto>('get_config');

// Document deletion: one click moves the document to the trash (C-DOC
// adoption step 5). The host says what it did (v0.0.12 item 9, T3): moved it,
// or found it in the trash already (a deletion made elsewhere: no Undo).
export type DeleteOutcome = 'trashed' | 'already_in_trash';
export const deleteDocument = (id: string) => invoke<DeleteOutcome | null | undefined>('delete_document', { id });

// The trash (C-DOC adoption step 5, S5-9/S5-11)
export interface TrashEntryDto {
	id: string;
	title: string;
	thread_id: string;
	/** `null` when the thread was deleted. */
	thread_name: string | null;
	/** The deleted thread's old name when the thread is gone. */
	deleted_thread_name?: string | null;
	trashed_at: string;
	days_left: number;
}
export const listTrash = () => invoke<TrashEntryDto[]>('list_trash');
/** Into its thread, or into `threadId` (needed when its thread was deleted). */
export const restoreFromTrash = (id: string, threadId: string | null) =>
	invoke<void>('restore_from_trash', { id, threadId });
/** Empties what the trash view showed (`ids`, its lines when drawn; v0.0.12
 *  item 9, T1); the number purged. */
export const emptyTrash = (ids: string[]) => invoke<number>('empty_trash', { ids });

// ---------------------------------------------------------------------------
// Phase 5: Trust, Import, Comms
// ---------------------------------------------------------------------------

export interface TrustEntryDto {
	action: string;
	approval_count: number;
	auto_approve: boolean;
	last_rejected: string | null;
}

export interface CommsConfigDto {
	comms_available: boolean;
	email_configured: boolean;
	email_imap_host: string;
	email_imap_port: number;
	email_smtp_host: string;
	email_smtp_port: number;
	email_username: string;
	signal_configured: boolean;
	signal_phone: string;
}

export interface SaveCommsConfigDto {
	email_imap_host?: string;
	email_imap_port?: number;
	email_smtp_host?: string;
	email_smtp_port?: number;
	email_username?: string;
	signal_phone?: string;
}

// Trust dashboard
export const getTrustEntries = () => invoke<TrustEntryDto[]>('get_trust_entries');
export const resetTrustAction = (action: string) =>
	invoke<void>('reset_trust_action', { action });
export const resetTrustAll = () => invoke<void>('reset_trust_all');

// File import
export const importFile = (filePath: string, threadId?: string) =>
	invoke<CanvasDocDto>('import_file', { filePath, threadId: threadId ?? null });

// Comms config
export const getCommsConfig = () => invoke<CommsConfigDto>('get_comms_config');
export const saveCommsConfig = (data: SaveCommsConfigDto) =>
	invoke<void>('save_comms_config', { data });

// ---------------------------------------------------------------------------
// Web Browsing & Reliability
// ---------------------------------------------------------------------------

export interface FetchedPageDto {
	url: string;
	title: string;
	body_markdown: string;
	raw_text: string;
}

export interface ReliabilityResultDto {
	classification: 'Factual' | 'Opinion' | 'Fiction';
	final_score: number;
	raw_assessment: RubricScoreDto[];
}

export interface RubricScoreDto {
	indicator: string;
	analysis: string;
	score: number;
}

export interface Rect {
	x: number;
	y: number;
	width: number;
	height: number;
}

// Embedded browser commands
export const openBrowser = (url: string, bounds: Rect) =>
	invoke<void>('open_browser', { url, bounds });
export const closeBrowserCmd = () => invoke<void>('close_browser');
export const navigateBrowser = (url: string) =>
	invoke<void>('navigate_browser', { url });
export const browserBack = () => invoke<void>('browser_back');
export const browserForward = () => invoke<void>('browser_forward');
export const browserRefresh = () => invoke<void>('browser_refresh');
export const setBrowserBounds = (bounds: Rect) =>
	invoke<void>('set_browser_bounds', { bounds });
export const setBrowserVisible = (visible: boolean) =>
	invoke<void>('set_browser_visible', { visible });

// Web page fetch & extraction
export const fetchWebPage = (url: string) =>
	invoke<FetchedPageDto>('fetch_web_page', { url });

// Reliability assessment
export const assessReliability = (text: string) =>
	invoke<ReliabilityResultDto>('assess_reliability', { text });
export const reassessReliability = (docId: string) =>
	invoke<ReliabilityResultDto>('reassess_reliability', { docId });

// Memory consolidation — AI-suggested links
export interface SuggestionDto {
	id: string;
	from_doc_id: string;
	from_title: string;
	to_doc_id: string;
	to_title: string;
	relation_type: string;
	strength: number;
	rationale: string;
	source: string;
}

export const listPendingSuggestions = () =>
	invoke<SuggestionDto[]>('list_pending_suggestions');

export const acceptLinkSuggestion = (id: string) =>
	invoke<void>('accept_link_suggestion', { id });

export const dismissLinkSuggestion = (id: string) =>
	invoke<void>('dismiss_link_suggestion', { id });

export const triggerConsolidation = () =>
	invoke<number>('trigger_consolidation');

// Alerts on changes from paired devices (C-WIRE 13: alerts, not reviews).
// A change from one of your devices applies on its own; one that looks
// suspicious is listed until dismissed. Dismissing changes nothing.
export interface SyncAlertDto {
	doc_id: string;
	title: string;
	/** The sending device's peer id. */
	device: string;
	/** Its name when it is a paired device; empty otherwise. */
	device_name: string;
	/** What was found, in words (no document text). */
	finding: string;
	/** The version before the change; null for a first arrival. */
	previous_version: string | null;
}

/** The open alerts, or, when they could not be read, the sentence said in
 *  their place (spec ch. 03, *What cannot be read is never shown as empty*).
 *  The sentence comes worded by the backend (`sovereign-docs`). */
export interface SyncAlertsDto {
	/** Newest first; empty when they could not be read. */
	alerts: SyncAlertDto[];
	/** The sentence when they could not be read; null when they were. */
	could_not_check: string | null;
}

export const listSyncAlerts = () => invoke<SyncAlertsDto>('list_sync_alerts');

export const dismissSyncAlert = (docId: string) => invoke<void>('dismiss_sync_alert', { docId });

// Previous values of synced items (rows a sync replaced; restorable).
export interface PreviousValueDto {
	id: string;
	label: string;
	device: string;
	device_name: string;
	/** RFC3339 */
	at: string;
	can_restore: boolean;
}

export const listPreviousValues = () => invoke<PreviousValueDto[]>('list_previous_values');

/** `null` when the previous value is back; otherwise the notice shown on its
 *  entry (spec ch. 05, *A restore that fails is said*): « Not restored: {what} —
 *  {why} », and nothing changed, or « No answer from sync yet for {what}. It may
 *  still be restored. » when sync took it but has not answered yet. */
export const restorePreviousValue = (id: string) => invoke<string | null>('restore_previous_value', { id });

export const forgetPreviousValue = (id: string) => invoke<void>('forget_previous_value', { id });

// Documents whose thread was deleted here (S5-12, spec ch. 03, *Thread deletion
// and the fallback lane*): a live document still in a deleted thread asks what
// to do — move it to an existing thread, create a new thread for it, or put it
// in the trash. Computed by the document service, never a stored alert.
export interface OrphanDto {
	doc_id: string;
	title: string;
	/** The deleted thread it is still in. */
	thread_id: string;
	/** That thread's old name (from its tombstone); null when unknown. */
	deleted_thread_name: string | null;
	/** The peer id of the device its current state came from (this device's own for a write made here). */
	device: string;
	/** Its name when it is a paired device; empty otherwise. */
	device_name: string;
}

/** One of the three ways out (serde: `#[serde(tag = "kind", rename_all = "snake_case")]`). */
export type OrphanResolutionDto =
	| { kind: 'move_to'; thread_id: string }
	| { kind: 'new_thread'; name: string }
	| { kind: 'trash' };

/** The documents whose thread was deleted, or, when they could not be read,
 *  the sentence said in their place (spec ch. 03, *What cannot be read is
 *  never shown as empty*), worded by the backend. */
export interface OrphansDto {
	/** Empty when they could not be read. */
	orphans: OrphanDto[];
	/** The sentence when they could not be read; null when they were. */
	could_not_check: string | null;
}

export const listOrphanedDocuments = () => invoke<OrphansDto>('list_orphaned_documents');

export const resolveOrphan = (docId: string, resolution: OrphanResolutionDto) =>
	invoke<void>('resolve_orphan', { docId, resolution });

/** The same way out for the documents of the deleted thread `threadId` that
 *  the group showed (`docIds`, as drawn; v0.0.12 item 9, T2); how many. */
export const resolveOrphansOfThread = (threadId: string, docIds: string[], resolution: OrphanResolutionDto) =>
	invoke<number>('resolve_orphans_of_thread', { threadId, docIds, resolution });

// Documents the one-time conversion could not read (v0.0.12 item 7 V2b, B1–B2):
// the heading, the meaning and each line come worded by the backend
// (`sovereign-docs`); the frontend holds no copy. Nothing to act on.
export interface UnreadableDocumentsDto {
	heading: string;
	meaning: string;
	/** One line per document: short id, "(in the trash)" when so, last modified date. */
	lines: string[];
	/** When the list itself could not be read: the sentence said under the
	 *  heading, in place of the meaning and the lines. Absent when the list
	 *  was read (the backend sends it only then, so the list keeps its three
	 *  fields of v0.0.12 item 7 V2b). */
	could_not_check?: string | null;
}

export const listUnreadableDocuments = () => invoke<UnreadableDocumentsDto>('list_unreadable_documents');

// Save web page as document
export const saveWebPage = (
	url: string,
	title: string,
	content: string,
	threadId?: string,
	classification?: string,
	score?: number,
	assessmentJson?: string
) =>
	invoke<CanvasDocDto>('save_web_page', {
		url,
		title,
		content,
		threadId: threadId ?? null,
		classification: classification ?? null,
		score: score ?? null,
		assessmentJson: assessmentJson ?? null
	});

/** Item 9, FC1 (spec ch. 03): a thread offered when she is asked which one.
 *  `created_at` is RFC 3339 (UTC); the window shows it in local time, in
 *  History's format (`YYYY-MM-DD HH:MM`). */
export interface ThreadOffered {
	id: string;
	name: string;
	documents: number;
	created_at: string;
}

/** Item 9, FC1 and FC2: what to do with a name a find-or-create looks for.
 *  Also the `structured_json` of a skill result of kind `ask_thread`. */
export type ThreadForName =
	| { kind: 'use'; id: string }
	| { kind: 'create' }
	| { kind: 'ask'; name: string; threads: ThreadOffered[] };

/** Item 9, FC1 and FC2: asked by the browser for « Web » before it saves. */
export const threadForName = (name: string) => invoke<ThreadForName>('thread_for_name', { name });

/** Item 9, FC2: her answer, remembered: `threadId` is the thread for `name`. */
export const rememberThreadChoice = (name: string, threadId: string) =>
	invoke<void>('remember_thread_choice', { name, threadId });

// ---------------------------------------------------------------------------
// PII management & dashboard
// ---------------------------------------------------------------------------

export type PiiAccessLevel =
	| 'preview'
	| 'masked_sample'
	| 'reveal'
	| 'raw_original';

export type EntityKindString = 'self' | 'org' | 'person' | 'service';

export type ReviewStateString = 'unreviewed' | 'confirmed' | 'dismissed';

export interface PiiEntity {
	id: string;
	name: string;
	kind: EntityKindString;
	domains: string[];
	contact_ids: string[];
	notes: string;
	is_owned: boolean;
	created_at: string;
	modified_at: string;
}

export interface PiiSourceRef {
	source_kind: 'document' | 'message' | 'contact' | 'session_log' | 'user_input';
	source_id: string;
	span_start: number;
	span_end: number;
}

export interface PiiRecord {
	id: string;
	/** snake_case kind: "email" | "phone" | "ssn" | "credit_card" | "ipv4" | "avs"
	 *  | "iban" | "passport" | "dob" | "address" | "person_name" | "org_name"
	 *  | "password" | "api_token" | "bank_account" | "document_id" | "note" | "other" */
	kind: string;
	label: string | null;
	entity_id: string | null;
	stored_secret: boolean;
	confidence: number;
	review_state: ReviewStateString;
	discovered_at: string;
	last_revealed_at: string | null;
	use_count: number;
	sources: PiiSourceRef[];
}

export interface ResolvedBody {
	body: string;
	access_level: PiiAccessLevel;
}

/** Resolve every `[pii:<id>]` token in a Document or Message body. */
export const resolvePiiTokens = (
	sourceKind: 'document' | 'message',
	sourceId: string,
	accessLevel: PiiAccessLevel
) =>
	invoke<ResolvedBody>('resolve_pii_tokens', {
		sourceKind,
		sourceId,
		accessLevel
	});

/** List all entities (excludes soft-deleted), ordered by name. */
export const listPiiEntities = () => invoke<PiiEntity[]>('list_pii_entities');

/** Fetch one entity by ID. */
export const getPiiEntity = (id: string) =>
	invoke<PiiEntity>('get_pii_entity', { id });

/** List PiiRecords with optional filters. All AND-combined. */
export const listPiiRecords = (
	entityId?: string | null,
	reviewState?: ReviewStateString | null,
	storedSecret?: boolean | null
) =>
	invoke<PiiRecord[]>('list_pii_records', {
		entityId: entityId ?? null,
		reviewState: reviewState ?? null,
		storedSecret: storedSecret ?? null
	});

/** Mark an Unreviewed record as Confirmed. L2 Annotate. */
export const confirmPiiRecord = (id: string) =>
	invoke<void>('confirm_pii_record', { id });

/** Mark an Unreviewed record as Dismissed (false positive). L2 Annotate. */
export const dismissPiiRecord = (id: string) =>
	invoke<void>('dismiss_pii_record', { id });

/** Soft-delete a PiiRecord. L5 Destruct — caller must confirm first. */
export const redactPiiRecord = (id: string) =>
	invoke<void>('redact_pii_record', { id });

/** Reveal a single PiiRecord's plaintext value. L3 Modify — bumps
 *  last_revealed_at server-side. */
export const revealPiiRecord = (id: string) =>
	invoke<string>('reveal_pii_record', { id });

// ── C-SWEEP (spec ch. 09, lot LS(a)): the review, its signal, the labels.
// Signatures by the test author of lot LS(a); the bodies are the implementer's.

/** One type of personal data in the review window (SW5). */
export interface ReviewGroupDto {
	kind: string;
	/** The type's name as shown (« IBAN », « E-mail », …). */
	label: string;
	rows: ReviewRowDto[];
}

/** One record in the review window; its value is never sent. */
export interface ReviewRowDto {
	record_id: string;
	state: ReviewStateString;
	/** `PII suspected - TBC`, `PII confirmed` or `PII dismissed` (Céline, 2026-11-17). */
	state_words: string;
	documents: string[];
}

/** A review gesture, on one record or several selected; never a whole type. */
export type ReviewGesture = 'confirm' | 'dismiss' | 'take_back_dismissal' | 'take_back_confirmation';

export interface ReviewOutcomeDto {
	rewritten: string[];
	/** SW10 (v0.0.14): the documents that could not be rewritten now. Field by
	 *  the test author of lot F. */
	left?: string[];
}

/** SW6: how many suspected values wait; the status words, null when none. */
export interface PiiSignalDto {
	waiting: number;
	status: string | null;
}

export interface PiiNoticeDto {
	title: string;
	body: string;
}

export interface LabelledDocumentDto {
	title: string;
	body: string;
}

/** `pii_review_groups`: the review window, grouped by type. */
export const listPiiReviewGroups = (): Promise<ReviewGroupDto[]> => invoke<ReviewGroupDto[]>('pii_review_groups');

/** `pii_review`: `gesture` on the records `recordIds`. */
export const reviewPiiRecords = (gesture: ReviewGesture, recordIds: string[]): Promise<ReviewOutcomeDto> =>
	invoke<ReviewOutcomeDto>('pii_review', { gesture, recordIds });

/** `pii_signal`: the queue's signal now. */
export const getPiiSignal = (): Promise<PiiSignalDto> => invoke<PiiSignalDto>('pii_signal');

/** `pii_login_notice`: once after a login; the notice if the queue has grown. */
export const takePiiLoginNotice = (): Promise<PiiNoticeDto | null> => invoke<PiiNoticeDto | null>('pii_login_notice');

/** `get_document_labelled`: a document's title and text, tokens as labels. */
export const getDocumentLabelled = (id: string): Promise<LabelledDocumentDto> =>
	invoke<LabelledDocumentDto>('get_document_labelled', { id });

export interface VaultEntryInput {
	/** snake_case PiiKind */
	kind: string;
	label?: string | null;
	entity_id?: string | null;
	value: string;
}

/** Create a vault entry — user-entered secret encrypted under DeviceKey. */
export const createVaultEntry = (input: VaultEntryInput) =>
	invoke<PiiRecord>('create_vault_entry', { input });

export interface ShareRecord {
	id: string;
	pii_record_id: string;
	to_entity_id: string;
	via_message_id: string | null;
	via_url: string | null;
	shared_at: string;
	/** lowercase channel: "email" | "signal" | "whatsapp" | "sms"
	 *  | "matrix" | "phone" | "web" | "other" */
	channel: string;
}

/** List sharing-ledger entries where the recipient is `entityId`,
 *  most recent first. */
export const listShareRecordsForEntity = (entityId: string) =>
	invoke<ShareRecord[]>('list_share_records_for_entity', { entityId });

// ---------------------------------------------------------------------------
// Browser-PII (step 8) — signup capture, autofill, password gen, cookies
// ---------------------------------------------------------------------------

export interface PasswordPolicy {
	length: number;
	include_uppercase: boolean;
	include_lowercase: boolean;
	include_digits: boolean;
	include_symbols: boolean;
	exclude_ambiguous: boolean;
}

export const defaultPasswordPolicy = (): PasswordPolicy => ({
	length: 24,
	include_uppercase: true,
	include_lowercase: true,
	include_digits: true,
	include_symbols: true,
	exclude_ambiguous: true
});

/** Generate a password using the provided policy (or the default). */
export const generatePassword = (policy?: PasswordPolicy) =>
	invoke<string>('generate_password', { policy: policy ?? defaultPasswordPolicy() });

/** Trigger a JS scan of the active browser webview for input fields.
 *  Results arrive asynchronously as the `browser-form-extracted`
 *  Tauri event. */
export const extractFormFields = () =>
	invoke<void>('extract_form_fields');

export interface BrowserFormField {
	/** snake_case kind: "password" | "email" | "phone" | "first_name"
	 *  | "last_name" | "address" | "text" */
	kind: string;
	selector: string;
	value: string;
	placeholder: string;
	label: string;
}

export interface BrowserFormExtraction {
	url: string;
	fields: BrowserFormField[];
}

export interface SignupFieldInput {
	kind: string;
	label?: string | null;
	value: string;
}

export interface SignupCaptureInput {
	url: string;
	entity_id?: string | null;
	fields: SignupFieldInput[];
}

export interface SignupCaptureResult {
	entity_id: string;
	record_ids: string[];
	share_record_count: number;
	entity_created: boolean;
}

/** Commit a signup capture: resolve/create entity, write one PiiRecord
 *  per field, write one Web-channel ShareRecord per record. L4 Transmit. */
export const commitSignupCapture = (input: SignupCaptureInput) =>
	invoke<SignupCaptureResult>('commit_signup_capture', { input });

/** Decrypt a vault entry's plaintext value and inject it into the
 *  active browser webview's input matching `selector`. L3 Modify. */
export const autofillPiiRecord = (recordId: string, selector: string) =>
	invoke<void>('autofill_pii_record', { recordId, selector });

export interface BrowserCookie {
	name: string;
	value: string;
	domain: string;
	path: string;
	/** ISO-8601 string or null for session cookies. */
	expires: string | null;
	http_only: boolean;
	secure: boolean;
	/** "strict" | "lax" | "none" | "" */
	same_site: string;
}

/** List cookies attributable to an entity via its `domains[]`. Returns
 *  empty when the entity has no domains or the browser isn't open. */
export const listCookiesForEntity = (entityId: string) =>
	invoke<BrowserCookie[]>('list_cookies_for_entity', { entityId });

/** Delete one cookie by (name, domain, path). L5 Destruct. */
export const deleteCookie = (name: string, domain: string, path: string) =>
	invoke<void>('delete_cookie', { name, domain, path });

/** Bulk-delete every cookie matching one of the entity's domains.
 *  Returns the count actually removed. L5 Destruct. */
export const clearEntityCookies = (entityId: string) =>
	invoke<number>('clear_entity_cookies', { entityId });

// Voice (push-to-talk). The STT loop itself is wake-word driven on the
// backend; these signal the UI listening/idle state via a synthetic
// `voice-event` emit.
export const startListening = () => invoke<void>('start_listening');
export const stopListening = () => invoke<void>('stop_listening');

// ---------------------------------------------------------------------------
// Phase 3c — P2P sync (pairing UI lands in Phase 5)
// ---------------------------------------------------------------------------

export interface PairedDevice {
	peer_id: string;
	device_name: string;
	paired_at: string;
}

/** Devices this device has paired with. Empty list on encryption-only
 *  builds (no `p2p` feature) or pre-login. */
export const listPairedDevices = () =>
	invoke<PairedDevice[]>('list_paired_devices');

/** Drop a paired device record. The device may re-appear via mDNS
 *  on the same network; "forget" removes the persistent record so it
 *  no longer shows in Settings, but doesn't ban future re-pairing. */
export const forgetPairedDevice = (peerId: string) =>
	invoke<void>('forget_paired_device', { peerId });

/** PR2 (spec ch. 05; v0.0.13, item C3): the source side's question when a
 *  device joins under a name a paired device already has. `candidates` are
 *  the paired devices of that name, other than the one that just joined. */
export interface SameNameQuestion {
	new_peer_id: string;
	new_device_name: string;
	candidates: PairedDevice[];
}

/** PR2: the question the backend holds, if any; asked once a pairing is
 *  reported (`device-paired`). */
export const sameNameQuestion = () => invoke<SameNameQuestion | null>('same_name_question');

/** PR1 and PR2: her answer. A peer id, « Replace it »: that device's record
 *  goes. `null`, « Keep both »: every record stays. */
export const answerSameName = (replace: string | null) =>
	invoke<void>('answer_same_name', { replace });

/** Trigger a sync with every paired peer. Returns the number of
 *  StartSync commands queued (0 if the P2P node isn't running). */
export const triggerSyncNow = () => invoke<number>('trigger_sync_now');

/** C-SUP SU3: the gesture « Restart sync »: a fresh node with the open
 *  session's keys. Rejects with the start's reason when it fails. */
export const restartSyncCmd = () => invoke<void>('restart_sync');

/** C-SUP SU1: whether the open session's sync is stopped (its node ended by
 *  itself, or did not start). Asked by the login once its reset is done. */
export const syncIsStoppedCmd = () => invoke<boolean>('sync_is_stopped');

/** Report the network class so the P2P sync gate (wifi_only on Android)
 *  knows whether to allow auto-sync. kind: 'wifi' | 'cellular' | 'offline'. */
export const setConnectivityState = (kind: string) =>
	invoke<void>('set_connectivity_state', { kind });

/** Disarm the active pairing offer (P3.1) — called when the pairing
 *  panel closes so a stale QR can't be redeemed later. */
export const cancelPairing = () => invoke<void>('cancel_pairing');

export interface P2pSettings {
	available: boolean;
	enabled: boolean;
	device_name: string;
	enable_mdns: boolean;
	wifi_only: boolean;
	running: boolean;
	/** True while the node runs without the DNS transport (no system resolver
	 *  config, as on Android): it syncs on the local network and with
	 *  addresses given by IP only (v0.0.12 item 12). */
	without_dns: boolean;
}

/** Read-only view of the P2P configuration for Settings → Devices.
 *  Editing still happens via config.toml (see P3.2 gap note). */
export const getP2pSettings = () => invoke<P2pSettings>('get_p2p_settings');

export interface GeneratePairQrResult {
	qr_payload_b64: string;
	pin: string;
	expires_at: number;
}

/** Existing device → arm the P2P node with a pairing offer and return
 *  it for QR display, plus the pairing code (`pin` field; 10 symbols,
 *  case-insensitive). Since P3.1 the QR carries NO secrets — the code
 *  is proven online with at most three attempts; the offer is
 *  single-use and expires after ~120 s. */
export const generatePairQr = () =>
	invoke<GeneratePairQrResult>('generate_pair_qr');

export interface PairPayloadPreview {
	source_peer_id: string;
	source_device_name: string;
	issued_at: number;
	expires_at: number;
}

/** New device → decode the (plaintext) offer and preview metadata
 *  (source device name, expiry). Doesn't persist anything; the `pin`
 *  is ignored since P3.1 (the code is only proven during the
 *  handshake) and kept for API compatibility. */
export const consumePairQrPreview = (qrPayloadB64: string, pin: string) =>
	invoke<PairPayloadPreview>('consume_pair_qr_preview', {
		input: { qr_payload_b64: qrPayloadB64, pin }
	});

export interface CompletePairedOnboardingInput {
	qr_payload_b64: string;
	pin: string;
	/** New local passphrase for this device — different from the
	 *  source device is fine. */
	password: string;
	/** v0.0.12 P5f: the trimmed confirmation of `password`. */
	password_confirm: string;
	duress_password?: string | null;
	nickname?: string | null;
	bubble_style?: string | null;
	canary_phrase?: string | null;
	/** Accepted for API symmetry but ignored — paired devices skip
	 *  seeding because their real data arrives through sync. */
	seed_sample_data: boolean;
}

/** New device → full onboarding using an imported AccountKey. After
 *  this returns Ok, the next `validate_password` unlocks the imported
 *  AccountKey and the user lands in a fully synced workspace. */
export const completeOnboardingPaired = (input: CompletePairedOnboardingInput) =>
	invoke<void>('complete_onboarding_paired', { input });

/** Local libp2p PeerId for display in the Settings → Devices section.
 *  Empty string when the p2p feature is off or the identity key isn't
 *  loaded. */
export const getLocalPeerId = () => invoke<string>('get_local_peer_id');

// ---------------------------------------------------------------------------
// Guardian Access Recovery — Feature 1 (v0.1).
//
// Real backend commands on feat/backup-m1-security @ e74d445 (verified
// field-for-field 2026-07-11). Guardians Shamir-split a dedicated Recovery
// Key that wraps the account secrets — they restore ACCOUNT ACCESS, not
// data. Two owner surfaces below:
//   Surface 1 — guardian roster + in-person enrollment (Settings).
//   Surface 2 — the pre-login access-recovery wizard.
// Feature 2 (crowd DATA backup: backup_now / hosting / fragments) is
// deferred to Phase 2 and intentionally not surfaced in v0.1.
// ---------------------------------------------------------------------------

// ---- Surface 1: guardian roster + enrollment (logged-in) ------------------

export interface GuardianSlotDto {
	/** null for an un-enrolled slot. */
	label: string | null;
	enrolled: boolean;
	enrolled_at: string | null;
}

export interface GuardianRosterDto {
	enrolled_count: number;
	total: number; // 5
	/** True only when all 5 are enrolled — recovery becomes usable. */
	armed: boolean;
	guardians: GuardianSlotDto[];
}

export interface BeginEnrollmentResult {
	/** base64url of the offer — render as a QR for the guardian to scan. */
	qr_payload_b64: string;
	/** Short code the owner reads aloud in person. */
	code: string;
	shard_id: string;
	enrolled_count: number;
	total: number;
}

/** The owner's guardian roster (X/5, armed only at 5). Empty before setup. */
export const listGuardians = () => invoke<GuardianRosterDto>('list_guardians');

/** Arm an in-person enrollment offer for the NEXT guardian (hands out one
 *  Recovery-Key share; the first call also provisions the pre-login recovery
 *  card). Rejects once all 5 are enrolled. */
export const beginGuardianEnrollment = () =>
	invoke<BeginEnrollmentResult>('begin_guardian_enrollment');

// ---- Surface 2: access recovery (pre-login) -------------------------------

export type AccessRecoveryPhase = 'awaiting_shares' | 'ready' | 'installed' | 'failed';

export interface AccessGuardianDto {
	guardian_id: string;
	released: boolean;
}

export interface AccessRecoveryStatusDto {
	recovery_id: string;
	phase: AccessRecoveryPhase;
	shares_collected: number;
	threshold: number; // 3
	guardians: AccessGuardianDto[];
	error: string | null;
}

/** Pre-login gate for "Forgot your password? Recover with your guardians" —
 *  true iff this device holds a recovery card + bundle. Callable before
 *  login (no unlock required). */
export const accessRecoveryAvailable = () =>
	invoke<boolean>('access_recovery_available');

/** The frozen SEAM-A sentinel: `resume_access_recovery` rejects with exactly
 *  this string when the passphrase does not open the sealed recovery state. */
export const WRONG_PASSPHRASE = 'wrong-passphrase';

/** Begin access recovery from this device's own card + bundle. The NEW
 *  passphrase is chosen first (RECOVERY-001, SEAM-A): the backend seals the
 *  in-progress shares under it before any guardian is contacted, and holds it
 *  in memory for `finalize`. Rejects on an empty passphrase. */
export const startAccessRecovery = (newPassphrase: string) =>
	invoke<AccessRecoveryStatusDto>('start_access_recovery', { newPassphrase });

/** Re-open an in-progress recovery after an app restart: re-derives the seal
 *  key from the new passphrase chosen at start. Rejects with
 *  {@link WRONG_PASSPHRASE} when it does not match. */
export const resumeAccessRecovery = (passphrase: string) =>
	invoke<AccessRecoveryStatusDto>('resume_access_recovery', { passphrase });

/** Drive one network round across the multi-day wait — the wizard's slow
 *  (45s) timer calls this. Needs the recovery session opened by start/resume
 *  in this app run; otherwise rejects ("recovery session not open"). */
export const accessRecoveryPoll = () =>
	invoke<AccessRecoveryStatusDto | null>('access_recovery_poll');

/** Cheap read on mount / resume — no network. */
export const accessRecoveryStatus = () =>
	invoke<AccessRecoveryStatusDto | null>('access_recovery_status');

/** Reconstruct the Recovery Key from the collected shares, re-wrap the
 *  account secrets under the new passphrase held by the recovery session
 *  (set at start/resume — no passphrase travels on this call), install, and
 *  unlock the session. Resolves with `phase: "installed"`. */
export const accessRecoveryFinalize = () =>
	invoke<AccessRecoveryStatusDto>('access_recovery_finalize');

/** Abandon the recovery attempt. */
export const cancelAccessRecovery = () => invoke<void>('cancel_access_recovery');
