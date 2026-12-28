//! **The mail engine, read-only — contract C-COMMS.** First pass: CM1, CM6, CM7, and CM8's damaged
//! original. Second pass: CM2, CM8 (the MIME walk, text only, and the bounds), CM14 and CM24 (spec
//! ch. 13, *Email, read-only — contract (C-COMMS)*, specified 2026-11-26, read at v2.0.191).
//! Third pass (lot L2): CM9, CM10 and CM11, the engine's and the mail store's part (read at the
//! spec of 2026-11-27, `main` at `2f2b0e1c`).
//!
//! The engine runs against a recording IMAP server of the tests' own (`imap_server.rs`), over TLS,
//! behind the mail gate (ch. 02, LG) with the loopback allowance for tests. Nothing leaves loopback.
//! Run with the mail feature:
//! `cargo test -p sovereign-comms --features email --test mail_engine`.
//!
//! - `cm1_read_only`: the closed list of commands, the `UID FETCH` items, `EXAMINE`, no flag change,
//!   over every path of the engine that exists (the account's connection test, a first sync, a later
//!   sync with and without new mail, a new folder, a changed `UIDVALIDITY`).
//! - `cm6_cursors`: the first sync's month, the cursor's content, later syncs above the cursor, the
//!   cursor kept across a new engine and a reopened store, a new folder, a changed `UIDVALIDITY`,
//!   cursors per account and per persona.
//! - `cm8_damaged_original`: one damaged original does not close the store.
//! - `cm7_identity`: the same identity on two devices of a persona, another under another persona's
//!   key or anyone else's, not a plain hash nor the Message-ID, the Message-ID deciding neither
//!   deduplication nor folders, one message in several folders stored once, one message on two
//!   accounts stored twice; what an account is: its IMAP server's name in one form and its login,
//!   not its display name, its port or anything about sending.
//! - `cm2_place` (second pass): read state is the server's `\Seen` at the first fetch and at every
//!   sync after, re-read without fetching a message, and never set; a message moved between fetched
//!   folders keeps its identity and changes its folders; a message no longer in any fetched folder
//!   (deleted, in the trash, in spam) hidden on the device, its original kept, the hide kept across
//!   a reopening; undoable; her undo outlasting the server's place until it moves again; a message
//!   back in a fetched folder shown again by itself.
//! - `cm3_her_hide` (second pass, against CM2): her hide holds through syncs and a reopening and
//!   changes nothing on the server; a message she hid stays hidden when the server moves it back into
//!   a fetched folder, or between fetched folders, until she brings it back.
//! - `cm8_text` (second pass): the body shown (the first `text/plain` part, failing one the first
//!   `text/html` turned into plain text; an attachment's text never the body), Gmail-like and
//!   Fastmail-like structures, attachments by name, type and size, charsets and transfer encodings
//!   decoded, a part that cannot be decoded said as such; each bound (depth, number of parts,
//!   decoded size) said in the message's place, never a crash or a hang; through the engine, each
//!   message fetched whole once by `BODY.PEEK[]`, a message past the size bound neither fetched whole
//!   nor stored with one line in its place (size and date), and no remote content loaded.
//! - `cm14_addresses` (second pass): the From field read by the mail address rules and normalised
//!   (domain folded, local part as written); a display name, an encoded word or a comment never taken
//!   for the address; a quoted local part does not move the domain; no second address smuggled;
//!   contact stubs one per normalised address, never by display name, the same on two devices.
//! - `cm24_verified` (second pass): the verdict, a function of the headers and the account's
//!   identifier, as the contract lists its tests; through the engine, a sender not verified never
//!   mixed with a contact and making no stub, an account whose provider is not known verifying no
//!   one, her own mail known by the folder the server marks `\Sent` (and her drafts; where none is
//!   marked, the folder named `Sent` or `Drafts`, each mark read apart), never by its `From`; a
//!   From with two addresses not verified.
//! - `cm9_keys_once` (third pass): between two messages ingested in one fetch, no file the device
//!   already holds is written again; a fetch writes no message, contact or conversation row to the
//!   graph store; the store opened again opens every message it lists.
//! - `cm10_original_and_body` (third pass): each new message ingested once, with its identity and
//!   the text shown; the stored body the tokenised form; the original as served whatever the ingest
//!   did; a stored body not written again; « not scanned » without the persona's key or when the
//!   ingest fails, retried at each fetch, kept across a reopening; two devices give the ingest the
//!   same identity; a message whose walk yields no text ingested with nothing, stored as scanned.
//! - `cm11_mail_for_model` (third pass): what the store gives the assistant's mail tools: the
//!   tokenised body, a body not yet scanned marked so, each message's provenance, the contacts by
//!   their address, a message with no text as the line in its place, a hidden message not found.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! these files. A test that looks wrong is reported, not worked around. As committed this binary
//! does not compile: the seams below do not exist yet. That is the only reason it is red.
//!
//! # The seams: the smallest API the tests need (module `sovereign_comms::mail`, mail feature)
//!
//! The engine is reached as it is today, as `EmailChannel` given its gate (`with_gate`, LG1's seam)
//! and driven by `CommunicationChannel::sync` (one sync of the account, every folder) and `connect`.
//! The tests add the persona's mail store to it, and read the store back.
//!
//! | Seam | Signature | Needed by |
//! |---|---|---|
//! | `EmailChannel::with_mail_store` | `pub fn with_mail_store(self, store: MailStore) -> Self`: where this account's messages and cursors are kept; the persona is the store's | all |
//! | `MailStore` | `Clone`, a shared handle (two accounts of a persona share it, and the test reads it while the engine writes) | all |
//! | `MailStore::open` | `pub fn open(base: &Path, persona: PersonaKind, key: [u8; 32]) -> Result<MailStore, E>`, `E: Debug`: the persona's mail store on the device whose data directory is `base`; `key` is the persona's key that her devices share (in the app, derived at her login), and the identity's key comes from it. Opened again with the same arguments, it holds what was kept. | CM6, CM7 |
//! | `MailStore::messages` | `pub fn messages(&self) -> Vec<StoredMessage>`: every message the persona's store holds, all accounts | CM6, CM7 |
//! | `MailStore::cursor` | `pub fn cursor(&self, account: &AccountId, folder: &str) -> Option<Cursor>`: the folder named as the server lists it | CM6 |
//! | `StoredMessage` | `#[derive(Clone, Debug)] pub struct StoredMessage { pub identity: MessageIdentity, pub account: AccountId, pub folders: BTreeSet<String> }` (more `pub` fields allowed): `folders` as the server lists them | CM6, CM7 |
//! | `MailStore::original` | `pub fn original(&self, identity: &MessageIdentity) -> Result<Vec<u8>, Unreadable>`: the raw message as fetched (kept encrypted, read back in clear here), read from its file when asked, not at `open` | CM6, CM7, CM8 |
//! | `Unreadable` | a public type, `Debug`: the original's file is missing, or fails to open (altered, or not this persona's) | CM8 |
//! | `MessageIdentity` | `#[derive(Clone, Debug, PartialEq, Eq, Hash)]`, `pub fn as_bytes(&self) -> &[u8]` | CM7 |
//! | `AccountId` | `#[derive(Clone, Debug, PartialEq, Eq, Hash)]`, `pub fn of(config: &EmailAccountConfig) -> AccountId`: the account, the same on every device and in every persona that adds it | CM6, CM7 |
//! | `Cursor` | `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct Cursor { pub uid_validity: u32, pub last_uid: u32 }` | CM6 |
//!
//! **Added by the second pass** (none of the seams above changed):
//!
//! | Seam | Signature | Needed by |
//! |---|---|---|
//! | `StoredMessage::read_on_server` | `pub read_on_server: bool`: the server marks it `\Seen`, as read at the last sync | CM2 |
//! | `StoredMessage::hidden` | `pub hidden: bool`: hidden on this device (CM3's hide; CM2's, for a message no longer in any fetched folder). A hidden message stays in `messages()`, its original kept | CM2 |
//! | `StoredMessage::sender` | `pub sender: Sender` | CM14, CM24 |
//! | `Sender` | `#[derive(Clone, Debug, PartialEq, Eq)] pub enum Sender { Hers, Contact(ContactIdentity), NotVerified { address: Option<String> } }`: her own mail (held in the folder the server marks `\Sent`, or her drafts); a received message whose sender the provider verified, with its contact stub; a received message whose sender nobody verified, with the address it claims (normalised, as `sender_address`), none when its From holds no single address | CM14, CM24 |
//! | `MailStore::hide` | `pub fn hide(&self, identity: &MessageIdentity) -> Result<(), E>`, `E: Debug`: her hide (CM3), kept on the device; it holds through the server's moves until `bring_back` | CM3 |
//! | `MailStore::bring_back` | `pub fn bring_back(&self, identity: &MessageIdentity) -> Result<(), E>`, `E: Debug`: her undo of a hide, kept on the device | CM2 |
//! | `MailStore::contacts` | `pub fn contacts(&self) -> Vec<ContactStub>`: the contact stubs the persona's store derived | CM14, CM24 |
//! | `ContactStub` | `#[derive(Clone, Debug)] pub struct ContactStub { pub identity: ContactIdentity, pub address: String }` (more `pub` fields allowed): `address` normalised | CM14, CM24 |
//! | `ContactIdentity` | `#[derive(Clone, Debug, PartialEq, Eq, Hash)]`: derived from the normalised address | CM14 |
//! | `MailStore::too_large` | `pub fn too_large(&self, account: &AccountId, folder: &str) -> Vec<TooLarge>`: the lines a folder shows for messages past the size bound | CM8 |
//! | `TooLarge` | `#[derive(Clone, Debug)] pub struct TooLarge { pub size: u64, pub date: chrono::DateTime<chrono::Utc> }`: the size the server gives (`RFC822.SIZE`) and the message's date | CM8 |
//! | `MAX_MESSAGE_SIZE`, `MAX_DEPTH`, `MAX_PARTS`, `MAX_DECODED_SIZE` | `pub const`: `u64` bytes; `usize` levels of nested parts; `usize` parts; `usize` bytes. Their values are the implementer's | CM8 |
//! | `message_text` | `pub fn message_text(raw: &[u8]) -> MessageText`: the MIME walk of a message's bytes (in the app, its kept original); bounded for any bytes it is given | CM8 |
//! | `MessageText` | `#[derive(Clone, Debug)] pub struct MessageText { pub body: Body, pub attachments: Vec<Attachment> }` | CM8 |
//! | `Body` | `#[derive(Clone, Debug, PartialEq, Eq)] pub enum Body { Text(String), Undecodable, NoText, BoundReached(Bound) }`: the text shown; the part chosen cannot be decoded; no text part at all; a bound reached, said in the message's place | CM8 |
//! | `Bound` | `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Bound { Depth, Parts, DecodedSize }` | CM8 |
//! | `Attachment` | `#[derive(Clone, Debug, PartialEq, Eq)] pub struct Attachment { pub name: Option<String>, pub content_type: String, pub size: u64 }`: `size` the decoded size | CM8 |
//! | `sender_address` | `pub fn sender_address(raw: &[u8]) -> Option<String>`: the visible From's address, parsed by the mail address rules and normalised; none when it holds no address | CM14, CM24 |
//! | `verdict` | `pub fn verdict(raw: &[u8], provider_identifier: Option<&str>) -> Verdict`: the provider's verdict on a received message, for an account whose configuration names that identifier (`None`: not known) | CM24 |
//! | `Verdict` | `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Verdict { Verified, NotVerified }` | CM24 |
//! | `EmailChannel::with_provider_identifier` | `pub fn with_provider_identifier(self, identifier: &str) -> Self`: the provider's identifier the account's configuration names; without it, not known. A builder, so that `EmailAccountConfig`'s fields stay as they are | CM14, CM24 |
//!
//! **Added by the third pass** (lot L2: CM9, CM10, CM11; none of the seams above changed):
//!
//! | Seam | Signature | Needed by |
//! |---|---|---|
//! | `pii_hook::MailIngestHook` | `#[async_trait] pub trait MailIngestHook: Send + Sync { async fn tokenise(&self, identity: &[u8], text: &str) -> Result<String, String>; }`: the personal-data ingest of a fetched message's text, given the message's identity (`MessageIdentity::as_bytes`, CM7) and the text the MIME walk shows (`message_text`'s `Body::Text`); it returns the text with each value replaced by its token, its record keyed by that identity and the span. An error: the message is « not scanned ». Not behind the mail feature, so that the crate holding the pipeline implements it without the engine | CM9, CM10, CM11 |
//! | `EmailChannel::with_mail_ingest` | `pub fn with_mail_ingest(self, hook: Arc<dyn MailIngestHook>) -> Self`: the persona's ingest, given when her key is present; without it every new message is « not scanned » | CM9, CM10, CM11 |
//! | `StoredBody` | `#[derive(Clone, Debug, PartialEq, Eq)] pub enum StoredBody { Tokenised(String), NotScanned, NoText }` in `mail`: `NoText` a message whose walk yields no text, scanned with nothing (spec v2.0.193) | CM9, CM10 |
//! | `MailStore::body` | `pub fn body(&self, identity: &MessageIdentity) -> Option<StoredBody>`: the body the store keeps for a message it lists; `None` for a message it does not list | CM9, CM10 |
//! | `mail_for_model::MailSource` | `pub trait MailSource: Send + Sync { fn search_mail(&self, query: &str) -> Vec<MailForModel>; fn mail_contacts(&self) -> Vec<MailContact>; }`, not behind the mail feature: what the assistant's mail tools read (`sovereign-ai` holds the tools); a message whose text holds the query is among those `search_mail` gives; a message hidden on the device (CM3, CM2) is never among them (spec v2.0.194) | CM11 |
//! | `impl MailSource for MailStore` | behind the mail feature | CM11 |
//! | `mail_for_model::MailForModel` | `#[derive(Clone, Debug, PartialEq, Eq)] pub struct MailForModel { pub body: MailBody, pub provenance: MailProvenance }`, these fields exactly (the model side's tests build it) | CM11 |
//! | `mail_for_model::MailBody` | `#[derive(Clone, Debug, PartialEq, Eq)] pub enum MailBody { Tokenised(String), NotScanned(String), InPlace(String) }`: the tokenised body; or, not yet scanned, the text the MIME walk shows, which the tools mask at read; or, for a message whose walk yields no text, the line CM8 shows in its place (`line_in_place`) |
//! | `mail::line_in_place` | `pub fn line_in_place(body: &Body) -> Option<String>`: the line Sovereign shows in a message's place when its walk yields no text (CM8: `Undecodable`, `NoText`, `BoundReached`); `None` for `Body::Text`. Its words are the implementer's | CM10, CM11 | CM11 |
//! | `mail_for_model::MailProvenance` | `#[derive(Clone, Debug, PartialEq, Eq)] pub enum MailProvenance { Hers, Verified, NotVerified { provider: Option<String> } }`: `provider` the identifier the account's configuration names (`with_provider_identifier`), none where it names none | CM11, CM24 |
//! | `mail_for_model::MailContact` | `#[derive(Clone, Debug, PartialEq, Eq)] pub struct MailContact { pub address: String }`, this field exactly: a contact stub, by its normalised address | CM11 |
//!
//! The third pass's files: `ingest_hook.rs` (the ingest as the tests make it), `cm9_keys_once.rs`,
//! `cm10_original_and_body.rs`, `cm11_mail_for_model.rs`. Beside them, in `sovereign-ai`: the real
//! ingest and the display of a stored body (`src/pii/c_comms_mail_tests.rs`), the assistant's paths
//! (`src/orchestrator_c_comms_tests.rs`) and their closed list (`tests/c_comms_cm11_paths.rs`).
//!
//! and, as they are: `EmailChannel::new`, `EmailChannel::with_gate`, `CommunicationChannel::{connect,
//! sync}`, `EmailAccountConfig` (its fields unchanged: LG1's engine test builds it whole), and from
//! the gate `Gate`, `GateConfig`, `ConsentStore`, `Server`, `Roots`, `PinnedProvider`, `Timeouts`.
//!
//! **What the contract settles** (its author confirmed the tests' readings, 2026-11-26; spec
//! v2.0.181 and v2.0.182):
//! - « fetched » and the later sync: CM6 says « A later sync fetches the messages above the cursor
//!   only, whatever their date; re-reading the flags and folders of messages already known (CM2)
//!   fetches no message. » Here « fetched » is: a section of the message's body was served;
//! - the cursor after a first sync, CM6 (v2.0.186): « the highest UID the folder held then
//!   (`UIDNEXT` less one, as the server announces it on opening the folder; where it announces
//!   none, the last UID fetched), so a later sync fetches only what arrived after it, never a
//!   message older than the month. » A folder with nothing fetched and no `UIDNEXT` is not held:
//!   the contract says nothing of it;
//! - the `UID FETCH` items are held as CM1 lists them, strictly: `UID` and `ENVELOPE` are not in the
//!   list, so they fail (`UID FETCH` returns the UID by itself);
//! - « one month back »: `SINCE` compares dates, without time or zone (RFC 3501, §6.4.4), so the day
//!   either side is the protocol's grain; one month is 28 to 31 days. « Now » is the machine's
//!   clock, and no clock is given to the engine;
//! - a damaged original, CM8 (v2.0.187): « A message whose kept original is missing or cannot be
//!   read stays in the list, said unreadable; every other message opens as before, and nothing is
//!   deleted for it. » The test finds the originals' files only as « one new file under the
//!   device's directory per message fetched »;
//! - an account, CM7 (v2.0.184): « An account is its IMAP server's name, in the one form the gate
//!   reads it (ch. 02, LG4), and its login in lower case, nothing else folded (dots and a `+` suffix
//!   stay as written): not its display name, its port, or anything about sending. » LG4's one form:
//!   lower case, without a final dot. A login that is not an address is folded to lower case whole;
//!   unlike a contact's address (CM14), a login's case is folded. Only the account's name is
//!   folded: « the login is sent to the server as she typed it » (v2.0.185).
//!
//! **Still the tests' own choice:** the seams above; the identity's key derived from the key the
//! persona's store is opened with. The host in capitals or with a final dot is held by
//! `AccountId::of` alone: reaching a server under that name is the gate's (LG4's one form), not
//! driven through the engine here.
//!
//! **Not here, and why:** a promotion (CM12) is not a path of the engine yet; the providers'
//! samples (the same bytes for one message in two folders on Gmail and Fastmail) need the person's
//! real mail and her permission; filing into threads (CM17) is not built, so « the Message-ID
//! decides no filing » is held for folders only. L1 shows nothing: no window, no tree, nothing a
//! screen reader or the keyboard reaches.
//!
//! # Lot L3: CM20, CM21, CM16, and CM15's convergence (read at the spec of 2026-11-27, `main` at `cd2303ce`)
//!
//! - `cm20_accounts`: the configuration's list of accounts, kept across a reopening, under its
//!   persona, with no login in clear in any file (CM22 for this store); two accounts taken from it,
//!   each logging in with its own password only, keeping its own cursors and folders, its provider
//!   identifier deciding its own verdicts only.
//! - `cm21_password`: the two choices, an app password per device (it stays on the device, writes
//!   nothing to the store device sync carries, each device's its own) and one password account-wide
//!   (it travels, encrypted, a vault record of kind `Password`); changing the choice moves it;
//!   another persona does not find it (CM22 for this store); never in clear in a file, in the store
//!   that travels, in the configuration, or in what the engine traces.
//! - `cm16_threads`: joined by `In-Reply-To` or any entry of `References`, each alone enough, an
//!   ancestor named even when the parent was never fetched; never by subject; two messages carrying
//!   one `Message-ID` and answering nothing not joined by it, nor given one identity; her reply from
//!   `\Sent` and a reply to it in the conversation; a reply fetched before what it answers joined
//!   when that arrives; conversations kept across a reopening, identities and members; a loop of
//!   references ends; every message in exactly one conversation.
//! - `cm15_convergence`: two devices fetching the same new mail, in different orders, one of them
//!   after its store is opened again, end with one contact and one conversation each, holding the
//!   same messages; the store device sync carries, given to both, holds at most one of each.
//! - second pass of L3 (spec v2.0.195, v2.0.196): `cm16_threads` adds a sender not verified threaded
//!   only with others not verified, one conversation across her accounts holding both copies of a
//!   message received on both, and two personas sharing no conversation nor contact; `cm21_password`
//!   adds the per-device password not found by the other persona given her store; `cm22_deletion`:
//!   deleting an account on a device removes its entry, its per-device password, its messages and
//!   their files, its cursors, its hides, and the stubs and conversations only its messages name.
//!   Third pass (v2.0.199): deleting an account removes its account-wide password on every device;
//!   the other device keeps the account's entry and its mail, and another account's app password.
//!
//! Device sync is stood for by one graph store given to two devices (CM15, CM21): what a device
//! writes there is what travels; its data directory does not travel.
//!
//! **Added by lot L3** (module `sovereign_comms::mail`, mail feature; none of the seams above
//! changed):
//!
//! | Seam | Signature | Needed by |
//! |---|---|---|
//! | `MailStore::conversations` | `pub fn conversations(&self) -> Vec<Conversation>`: the conversations the persona's store holds, every stored message in exactly one | CM15, CM16 |
//! | `Conversation` | `#[derive(Clone, Debug)] pub struct Conversation { pub identity: ConversationIdentity, pub members: Vec<MessageIdentity> }` (more `pub` fields allowed): `members` in an order of the implementer's, each once | CM15, CM16 |
//! | `ConversationIdentity` | `#[derive(Clone, Debug, PartialEq, Eq, Hash)]`: kept across a reopening of the store | CM16 |
//! | `MailAccounts` | the persona's accounts' configuration on a device. `pub fn open(base: &Path, persona: PersonaKind, key: [u8; 32]) -> Result<MailAccounts, E>`, `E: Debug`, `key` as for `MailStore::open`; opened again with the same arguments, it holds what was added | CM20 |
//! | `MailAccounts::add` | `pub fn add(&self, account: MailAccount) -> Result<(), E>`, `E: Debug` | CM20, CM21 |
//! | `MailAccounts::accounts` | `pub fn accounts(&self) -> Vec<MailAccount>`, in an order of the implementer's | CM20, CM21 |
//! | `MailAccount` | `#[derive(Clone, Debug)] pub struct MailAccount { pub config: EmailAccountConfig, pub provider_identifier: Option<String>, pub password: PasswordChoice }`, these fields exactly (the tests build it): the account's server and login, the provider identifier its form names (CM24), the password choice she made; never the password | CM20, CM21 |
//! | `PasswordChoice` | `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum PasswordChoice { PerDevice, AccountWide }` | CM20, CM21 |
//! | `MailCredentials` | the persona's mail passwords: the account-wide one a record of the personal-data vault, which travels; the per-device one in the device's own encrypted store, under its persona, never synced (CM21, v2.0.195). `pub fn open(base: &Path, persona: PersonaKind, key: [u8; 32], vault: Arc<dyn GraphDB>) -> Result<MailCredentials, E>`, `E: Debug`: `base` the device's data directory (it does not travel), `vault` the persona's graph store (device sync carries it), `key` the persona's key that her devices share | CM20, CM21 |
//! | `MailCredentials::keep` | `pub async fn keep(&self, account: &AccountId, password: &str, choice: PasswordChoice) -> Result<(), E>`, `E: Debug`: the password she gives for the account, as she chooses; it replaces what was kept for that account on this device and, account-wide, for every device | CM20, CM21 |
//! | `MailAccounts::remove` | `pub fn remove(&self, account: &AccountId) -> Result<(), E>`, `E: Debug`: the account's entry, deleted on this device (CM22, v2.0.196) | CM22 |
//! | `MailCredentials::forget_on_device` | `pub fn forget_on_device(&self, account: &AccountId) -> Result<(), E>`, `E: Debug`: the account's per-device password, deleted on this device; nothing is said of an account-wide one (a question to the project owner) | CM22 |
//! | `MailCredentials::forget_everywhere` | `pub async fn forget_everywhere(&self, account: &AccountId) -> Result<(), E>`, `E: Debug`: the account's account-wide password, removed from the store that travels, so that no device finds it (CM22, v2.0.199: the project owner, 2026-11-27) | CM22 |
//! | `MailStore::delete_account` | `pub fn delete_account(&self, account: &AccountId) -> Result<(), E>`, `E: Debug`: its messages, originals, cursors and local hides, and the contact stubs and conversations only its messages name, deleted on this device (CM22) | CM22 |
//! | `MailCredentials::password` | `pub async fn password(&self, account: &AccountId) -> Option<zeroize::Zeroizing<String>>`: the password this device finds for the account (its own app password, or the account-wide one), none when it finds none | CM20, CM21 |
//!
//! and, as they are: `EmailChannel::{new, with_gate, with_mail_store, with_provider_identifier}`,
//! `MailStore::{open, messages, cursor, contacts}`, `AccountId::of`, `Sender`, and the graph
//! store's `list_pii_records`, `list_pii_records_including_deleted`, `list_contacts_including_deleted`
//! and `list_conversations_including_deleted` (on the in-memory store, `MockGraphDB`).
//!
//! **What the tests read, still their own choice:** a single message is a conversation of one; a
//! conversation is a row the store keeps, so its identity holds across a reopening (CM9 names the
//! keys a fetch mints for conversations); « stays on it » means nothing written to the store device
//! sync carries, not even a record marked deleted.
//!
//! **Not here, and why:** CM9 for conversations and contacts beyond a reopening (« no file written
//! again between two messages of one fetch » needs lot L2's ingest probe, not on `main` yet; L2's
//! tests hold that a fetch writes no conversation or contact row to the graph store); « nothing is
//! inherited through » threading, and the person's additions travelling (CM12, CM17, CM18, P3);
//! deleting the persona (the application's) and the additions staying until it goes (not built); what
//! becomes of an account-wide password when its account is deleted on one device (a question to the
//! project owner, 2026-11-27); CM23, a later lot; the account form, the password's choice drawn, and
//! the inbox's conversation tabs, the UI lot's.

//!
//! # Step L4b: CM25's order, CM18, CM17, CM16, CM15 (read at spec v2.0.202, `main` at `90bd90e4`)
//!
//! Order, filing and what travels, computed in the crate the shell links and tested without a window
//! (D16; plan `v0.0.14-scope.md`, « L4 in steps, for the chain », step 2). Nothing here draws.
//!
//! - `cm25_order`: the date the server received each message (`INTERNALDATE`) kept with it, across a
//!   reopening; the earliest of its folders' dates; what the store gives the assistant's tools
//!   (`search_mail`, from which the commands' report is built) newest first by that date, never by
//!   the `Date` header (the contract's own test: received first, the latest `Date` header, listed
//!   last); a message whose date is not known after the dated ones.
//! - `cm18_inbox_order`: the count of deliberate acts (messages she sent, from the folder marked
//!   `\Sent`; documents she linked), over a window 30 days before `now` that slides; her drafts, mail
//!   received and mail opened count for nothing; a favourite in view however rare; a sender not
//!   verified never an entry.
//! - `cm17_filing`: nothing filed without her choice, not by a thread's name; a rule for a contact
//!   filing its messages held and later ones, no other contact's; one message filed alone; both
//!   undone; a rule never filing a sender not verified claiming the contact's address.
//! - `cm16_nothing_inherited`: a rule, a one-message filing, a favourite and what counts for a
//!   contact, none inherited by others in its conversation.
//! - `cm15_additions`: her additions made on one device found on the other by the identities that
//!   device computed from its own fetch, and undone there. The same through real device sync rounds:
//!   `crates/sovereign-p2p/tests/c_comms_cm15_additions_travel.rs`. The report keeping the order it
//!   is given: `crates/sovereign-ai/src/orchestrator_c_comms_l4b_tests.rs`.
//!
//! `imap_server.rs` gains `withhold_internal_date` (the server answers no `INTERNALDATE` for one
//! message, though asked), for CM25's « date not known ». `l4b_support.rs` holds the step's helpers.
//!
//! **Added by step L4b** (module `sovereign_comms::mail`, mail feature; none of the seams above
//! changed):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `StoredMessage::received_at` | `pub received_at: Option<chrono::DateTime<chrono::Utc>>` | the `INTERNALDATE` the server answered, to the second; the earliest of its folders' where it is in several; `None` when no folder's answer gave one (never its `Date` header, never the fetch's time); kept across a reopening (CM25) |
//! | `impl MailSource for MailStore`, `search_mail` | as it is | gives the messages newest first by `received_at`, those with none after the dated ones, for any query (CM25: the order is the crate's, and the report keeps it) |
//! | `MailAdditions` | `#[derive(Clone)] pub struct MailAdditions`; `pub fn new(synced: Arc<dyn sovereign_db::GraphDB>) -> MailAdditions` | her additions, kept in `synced`, the persona's graph store that device sync carries (CM15), keyed by a message's or a contact's identity, never by a local record id; nothing of them is kept only in a device's data directory |
//! | `MailAdditions::set_favourite` | `pub async fn set_favourite(&self, contact: &ContactIdentity, favourite: bool) -> Result<(), E>`, `E: Debug` (the same for every method below) | a favourite, or taken back (CM18) |
//! | `MailAdditions::set_nature` | `pub async fn set_nature(&self, contact: &ContactIdentity, nature: Nature) -> Result<(), E>` | a contact's nature, her choice; a later choice replaces the earlier (CM14, CM15) |
//! | `MailAdditions::file_contact` | `pub async fn file_contact(&self, contact: &ContactIdentity, thread_id: &str) -> Result<(), E>` | a filing rule for a contact, into the thread `thread_id` (CM17) |
//! | `MailAdditions::unfile_contact` | `pub async fn unfile_contact(&self, contact: &ContactIdentity) -> Result<(), E>` | the rule undone (CM17) |
//! | `MailAdditions::file_message` | `pub async fn file_message(&self, message: &MessageIdentity, thread_id: &str) -> Result<(), E>` | one message filed into a thread (CM17) |
//! | `MailAdditions::unfile_message` | `pub async fn unfile_message(&self, message: &MessageIdentity) -> Result<(), E>` | that filing undone (CM17) |
//! | `MailAdditions::link_document` | `pub async fn link_document(&self, contact: &ContactIdentity, document_id: &str, at: chrono::DateTime<chrono::Utc>) -> Result<(), E>` | a document linked to the contact at `at` (in the app, the time of her gesture): an act for CM18's count |
//! | `MailAdditions::read` | `pub async fn read(&self) -> Result<Additions, E>` | her additions as `synced` holds them now, on whichever device reads them |
//! | `Additions` | `#[derive(Clone, Debug)] pub struct Additions` (fields the implementer's); `pub fn is_favourite(&self, contact: &ContactIdentity) -> bool`; `pub fn nature(&self, contact: &ContactIdentity) -> Option<Nature>`; `pub fn contact_filing(&self, contact: &ContactIdentity) -> Option<String>`; `pub fn message_filing(&self, message: &MessageIdentity) -> Option<String>`; `pub fn linked_documents(&self, contact: &ContactIdentity) -> Vec<String>` | what she chose, as she chose it; the filings' values are thread ids, the documents' are document ids, in an order of the implementer's |
//! | `Nature` | `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Nature { Person, Organisation, Automatic }` | CM14's three natures |
//! | `MailStore::filed` | `pub fn filed(&self, additions: &Additions, message: &MessageIdentity) -> Option<String>` | the thread a message is filed in by her choice: her filing of that message, or her rule for its sender's contact (a verified sender only, CM24); nothing through a conversation (CM16), nothing by a name; `None` otherwise (CM17) |
//! | `MailStore::inbox` | `pub fn inbox(&self, additions: &Additions, now: chrono::DateTime<chrono::Utc>) -> Inbox` | the inbox's order, count and favourites as of `now` (CM18) |
//! | `Inbox` | `#[derive(Clone, Debug)] pub struct Inbox { pub window_start: chrono::DateTime<chrono::Utc>, pub entries: Vec<InboxEntry> }` (more `pub` fields allowed) | `window_start` 30 days before `now` (a day's grain allowed); `entries` in the inbox's order, each a contact stub of the store |
//! | `InboxEntry` | `#[derive(Clone, Debug)] pub struct InboxEntry { pub contact: ContactIdentity, pub address: String, pub acts: u32, pub favourite: bool }` (more `pub` fields allowed) | `acts` the deliberate acts in the window: her messages from the folder marked `\Sent` whose `To` names the address, by their date, and the documents linked, by `at`; mail received, opened or drafted counts for nothing |
//! | `MailStore::contact_identity` | `pub fn contact_identity(&self, address: &str) -> ContactIdentity` | the identity a stub of the normalised `address` has in this persona's store, the same on every device of hers (CM14); for the device-sync test, which fetches nothing |
//! | `MailStore::message_identity` | `pub fn message_identity(&self, account: &AccountId, raw: &[u8]) -> MessageIdentity` | the identity the store gives `raw` fetched in `account` (CM7); for the device-sync test |
//!
//! **Readings chosen where the contract leaves room** (each file's header says its own; the
//! implementer may report one as wrong, not edit it): a favourite is a contact's; « in view » is
//! read as « among the entries, before every entry that is no favourite and has no act »; « messages
//! sent » to a contact are read through `To` only, the date that places them in the window left
//! unread (the tests give the `Date` header the server's date); a rule is undone for its earlier and
//! later messages alike; neither the precedence of a rule over a one-message filing nor whether a
//! rule files her own mail is read.
//!
//! **Not here:** promotions (CM12) and her gestures that call these seams, the inbox drawn (later
//! steps); a local mark of reading on the device (CM2), which the inbox's step builds and which must
//! count for nothing as well; filing by institution (later than v0.0.14).
//!
//! # Step LS(b): the personal-data sweep on messages, and CM18's mend (read at spec v2.0.204, `main` at `40565b19`)
//!
//! - `lsb_message_sweep`: C-SWEEP's message half, the engine's part (ch. 09, SW1, SW2, SW5; ch. 13,
//!   CM10): a pass over the messages still « not scanned », of every account, bounded by its batch,
//!   each given to the ingest with its identity and the text the walk shows, as at the fetch; a
//!   failed scan tried again by a later pass; a message scanned at its fetch not swept; and the
//!   store's half of a dismissal, its tokenised body rewritten, kept, the original never changed.
//!   Its seams are in its header (`MailStore::sweep_unanalysed`, `MailSweepReport`, and the store's
//!   `pii_hook::MailBodies`). The review's half and the state of what is found are in `sovereign-ai`
//!   (`src/pii/c_sweep_messages_tests.rs`); when the shell runs it and what the window draws, in
//!   `sovereign-shell` (`src/c_sweep_messages_shell_tests.rs`).
//! - `cm18_sent_copy` (v2.0.203): a message she sent counts once for each contact in `To`, `Cc` or
//!   `Bcc` of her Sent copy, placed by the server's date of her Sent copy, failing that by the `Date`
//!   her client wrote. It reads what L4b's tests left unread (the paragraph above), on L4b's seams,
//!   and changes none of L4b's files.
//!
//! # A mend placed with step L4d: CM24 by domain (read at spec v2.0.209, `main` at `7147974c`)
//!
//! - `cm24_by_domain`: a provider whose receiving servers each sign their own name is known by its
//!   domain (Fastmail by `messagingengine.com`), at a label boundary; Gmail still by the whole name;
//!   the topmost provider line only; the table of providers known in v0.0.14; through the engine, a
//!   Fastmail account's senders verified. Its seams are in its header (`ProviderIdentifier`,
//!   `verdict_by`, `known_provider`, `EmailChannel::with_provider`); none above changes.
//!
//! # Step L4d: CM19b, the engine's and the store's part (read at spec v2.0.209)
//!
//! - `cm19b_fields`: the subject (decoded) and each attachment's name given to the ingest as their
//!   own fields, at the fetch and by the sweep, and kept tokenised beside the body; « not scanned »
//!   without the ingest; the body given as before. Its seams are in its header
//!   (`pii_hook::MailField`, `MailIngestHook::tokenise_field`, `MailStore::subject`,
//!   `MailStore::attachment_names`); none above changes.
//!
//! # CM24 at v2.0.251: « verified » also accepts the provider's pass for a parent domain
//!
//! - `cm24_parent_domain`: a pass for a parent of the `From`'s domain verifies, the equal domain
//!   still does; a sibling, a child, a name ending within a label, a domain of one label do not; two
//!   DMARC results, one for a parent, do not; ASCII case and a final dot change nothing, the Kelvin
//!   sign is not a `k`; for a configured identifier and Gmail (one line) and for Fastmail (a run).
//!   No new seam (`verdict_by`, `ProviderIdentifier`).
//!
//! # CM24 at v2.0.252: a DMARC result is a result of the method `dmarc`
//!
//! - `cm24_dmarc_method`: a relayed `x-arc-dmarc=pass` beside the provider's own `dmarc=none`, or
//!   with no result of its own, leaves the sender not verified; beside its own pass, verified (one
//!   result, not two); `dmarc/1` is the method; no other method whose name holds the word counts;
//!   for a configured identifier and Gmail (one line) and for Fastmail (a run). No new seam.

#![cfg(feature = "email")]

#[path = "../mail_gate/support.rs"]
mod gate_support;

mod imap_server;
mod support;

// Lot L3 (the accounts, the password, conversations and their convergence).
mod cm15_convergence;
mod cm16_threads;
mod cm20_accounts;
mod cm21_password;
mod cm22_deletion;

mod cm1_read_only;
mod cm6_cursors;
mod cm7_identity;
mod cm8_damaged_original;

mod cm14_addresses;
mod cm24_verified;
mod cm2_place;
mod cm3_her_hide;
mod cm8_text;

mod ingest_hook;
mod cm9_keys_once;
mod cm10_original_and_body;
mod cm11_mail_for_model;

// Step L4b (order, filing and what travels).
mod l4b_support;
mod cm15_additions;
mod cm16_nothing_inherited;
mod cm17_filing;
mod cm18_inbox_order;
mod cm25_order;

// Step LS(b) (the sweep on messages) and CM18's mend.
mod cm18_sent_copy;
mod lsb_message_sweep;

// A mend placed with step L4d.
mod cm24_by_domain;

// Step L4d: CM19b, the subject and the attachments' names tokenised beside the body.
mod cm19b_fields;

// CM8 at v2.0.217: nothing a sender writes can panic or abort, every reading bounded.
mod cm8_hostile;

// CM8 at v2.0.219: every reading through the one bounded walk, whatever a message's line ends.
mod cm8_line_ends;

// CM8 at v2.0.221: only what is needed is read from a header, every field and list bounded.
mod cm8_header_needed_only;

// CM8 at v2.0.224: a field identified first, then bounded.
mod cm8_two_steps;

// CM8 at v2.0.226: a text part that names no charset, UTF-8 when valid, windows-1252 otherwise.
mod cm8_no_charset;

// CM24 at v2.0.241: the provider's lines at the top read as one, exactly one DMARC result.
mod cm24_provider_lines;

// CM24 at v2.0.243: how a known provider writes its results decides which lines are read (Gmail one
// line, Fastmail a run); a DMARC result in every spelling; the domains compared by ASCII case only.
mod cm24_one_line_provider;

// CM24 at v2.0.251: « verified » also accepts the provider's pass for a parent domain of the From's.
mod cm24_parent_domain;

// CM24 at v2.0.252: a DMARC result is a result of the method dmarc, never a relayed verdict.
mod cm24_dmarc_method;

// CM24's mends in v0.0.15, first step (v2.0.264): a line's items read by the standard's grammar, and
// kept verdicts judged again when the rule changes.
mod cm24_mends_items;
mod cm24_mends_judged_again;

// CM24's second step in v0.0.15 (v2.0.296): the provider's line is the topmost `Authentication-Results`
// field of the whole header.
mod cm24_second_step_position;
