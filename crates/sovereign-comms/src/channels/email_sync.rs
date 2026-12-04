//! One sync of an account (spec ch. 13, C-COMMS), read-only by structure: the engine sends only
//! `LIST`, `EXAMINE`, `UID SEARCH` and `UID FETCH` here (with `LOGIN` and `LOGOUT` around them),
//! fetches with `BODY.PEEK[]` only, and opens every folder with `EXAMINE` (CM1).
//!
//! - Every folder but spam and trash (CM5).
//! - A cursor per account and folder on UIDs: a first sync goes back one month (`SINCE`), a later
//!   one fetches above the cursor only, whatever the message's date; a changed `UIDVALIDITY`
//!   discards the folder's cursor and fetches its month again (CM6).
//! - Each message kept under an identity computed from its bytes, once, with the folders it is in
//!   (CM7).
//! - At each sync, the flags and places of the messages already known are read again, by
//!   `UID FETCH … (FLAGS)`, which fetches no message: read state and place are the server's (CM2).
//! - A new message's size is asked before its body: one past the size bound is not fetched, and its
//!   folder keeps a line for it instead (CM8).
//! - Her own mail is known by the folder that holds it, never by its `From` (CM24).
//! - Each new message's text, as the MIME walk shows it, is given to the persona's ingest once,
//!   with its identity, before anything of the fetch is written; its tokenised body is stored with
//!   it. Without the ingest, or when it fails, the message is « not scanned » and retried at each
//!   fetch. A message with no text is given nothing, and stored as scanned with no text (CM9, CM10).

use std::collections::BTreeSet;

use futures::StreamExt;

use async_imap::types::{Flag, NameAttribute};
use async_imap::Session;

use crate::config::EmailAccountConfig;
use crate::error::CommsError;
use crate::gate::GateStream;
use crate::mail::{AccountId, Cursor, FolderSync, MailStore, StoredBody, MAX_MESSAGE_SIZE};
use crate::pii_hook::MailIngestHook;

/// How far back the first sync of a folder goes.
const FIRST_SYNC_DAYS: i64 = 30;
/// How many messages one `UID FETCH` asks for.
const FETCH_CHUNK: usize = 50;

/// Folder names that are spam or trash, for a server that marks neither by special use.
const JUNK_NAMES: [&str; 7] =
    ["junk", "spam", "junk e-mail", "junk email", "bulk mail", "[gmail]/spam", "[google mail]/spam"];
const TRASH_NAMES: [&str; 7] =
    ["trash", "deleted items", "deleted messages", "bin", "[gmail]/trash", "[google mail]/trash", "[gmail]/bin"];
/// Folder names that hold her sent mail or her drafts, for a server that marks none by special
/// use (in English only, as for spam and trash).
const SENT_NAMES: [&str; 6] = ["sent", "sent items", "sent messages", "sent mail", "[gmail]/sent mail", "[google mail]/sent mail"];
const DRAFTS_NAMES: [&str; 4] = ["drafts", "draft", "[gmail]/drafts", "[google mail]/drafts"];

fn fetch_failed(e: impl std::fmt::Display) -> CommsError {
    CommsError::FetchFailed(e.to_string())
}

/// The folders one sync fetches, those of them that hold her own mail, and among those the ones
/// that hold the mail she sent (her drafts not among them).
struct Folders {
    fetched: Vec<String>,
    hers: BTreeSet<String>,
    sent: BTreeSet<String>,
}

/// Syncs every folder of the account. Returns how many messages were new to the store.
pub(super) async fn sync_account(
    session: &mut Session<GateStream>,
    store: &MailStore,
    config: &EmailAccountConfig,
    provider_identifier: Option<&crate::mail::ProviderIdentifier>,
    ingest: Option<&dyn MailIngestHook>,
) -> Result<u32, CommsError> {
    let account = AccountId::of(config);
    let folders = folders_to_fetch(session).await?;
    let mut new = 0;
    // The messages this fetch already gave the ingest: the retry below does not ask again.
    let mut tried = std::collections::HashSet::new();
    for folder in &folders.fetched {
        new += sync_folder(session, store, &account, folder, provider_identifier, ingest, &mut tried).await?;
    }
    let fetched: BTreeSet<String> = folders.fetched.into_iter().collect();
    store.finish_account(&account, &fetched, &folders.hers, &folders.sent).map_err(fetch_failed)?;
    retry_not_scanned(store, &account, ingest, &tried).await?;
    Ok(new)
}


/// Each message of the account still « not scanned », given to the ingest again; the bodies it
/// answers are saved together, once (CM9, CM10).
async fn retry_not_scanned(
    store: &MailStore,
    account: &AccountId,
    ingest: Option<&dyn MailIngestHook>,
    tried: &std::collections::HashSet<crate::mail::MessageIdentity>,
) -> Result<(), CommsError> {
    let Some(hook) = ingest else { return Ok(()) };
    let mut scans = Vec::new();
    for id in store.not_scanned(account).into_iter().filter(|id| !tried.contains(id)) {
        let Ok(raw) = store.original(&id) else { continue };
        let s = crate::mail::scan_message(id.as_bytes(), &raw, Some(hook)).await;
        if s.body != StoredBody::NotScanned {
            scans.push((id, s));
        }
    }
    store.keep_scanned(scans).map_err(fetch_failed)
}

/// The account's folders, but those the server marks `\Junk` or `\Trash` and, where it marks
/// none, those named as spam or trash (CM5); and among them, the folders the server marks `\Sent`
/// or `\Drafts`, or, where it marks none, those named so (CM24).
async fn folders_to_fetch(session: &mut Session<GateStream>) -> Result<Folders, CommsError> {
    struct Listed {
        name: String,
        selectable: bool,
        junk: bool,
        trash: bool,
        sent: bool,
        drafts: bool,
    }
    let mut listed = Vec::new();
    {
        let mut names = session.list(Some(""), Some("*")).await.map_err(fetch_failed)?;
        while let Some(n) = names.next().await {
            let n = n.map_err(fetch_failed)?;
            let attrs = n.attributes();
            listed.push(Listed {
                name: n.name().to_string(),
                selectable: !attrs.iter().any(|a| matches!(a, NameAttribute::NoSelect)),
                junk: attrs.iter().any(|a| matches!(a, NameAttribute::Junk)),
                trash: attrs.iter().any(|a| matches!(a, NameAttribute::Trash)),
                sent: attrs.iter().any(|a| matches!(a, NameAttribute::Sent)),
                drafts: attrs.iter().any(|a| matches!(a, NameAttribute::Drafts)),
            });
        }
    }
    let marks_junk = listed.iter().any(|l| l.junk);
    let marks_trash = listed.iter().any(|l| l.trash);
    let marks_sent = listed.iter().any(|l| l.sent);
    let marks_drafts = listed.iter().any(|l| l.drafts);
    let fetched: Vec<&Listed> = listed
        .iter()
        .filter(|l| l.selectable && !l.junk && !l.trash)
        .filter(|l| {
            let lower = l.name.to_lowercase();
            let junk_by_name = !marks_junk && JUNK_NAMES.contains(&lower.as_str());
            let trash_by_name = !marks_trash && TRASH_NAMES.contains(&lower.as_str());
            !junk_by_name && !trash_by_name
        })
        .collect();
    let hers = fetched
        .iter()
        .filter(|l| {
            let lower = l.name.to_lowercase();
            l.sent
                || l.drafts
                || (!marks_sent && SENT_NAMES.contains(&lower.as_str()))
                || (!marks_drafts && DRAFTS_NAMES.contains(&lower.as_str()))
        })
        .map(|l| l.name.clone())
        .collect();
    let sent = fetched
        .iter()
        .filter(|l| l.sent || (!marks_sent && SENT_NAMES.contains(&l.name.to_lowercase().as_str())))
        .map(|l| l.name.clone())
        .collect();
    Ok(Folders { fetched: fetched.into_iter().map(|l| l.name.clone()).collect(), hers, sent })
}

/// A set of UIDs as IMAP writes it, runs joined: `3:7,9,12:13`.
fn uid_set(uids: &[u32]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < uids.len() {
        let start = uids[i];
        let mut end = start;
        while i + 1 < uids.len() && uids[i + 1] == end + 1 {
            i += 1;
            end = uids[i];
        }
        out.push(if start == end { start.to_string() } else { format!("{start}:{end}") });
        i += 1;
    }
    out.join(",")
}

fn is_seen(f: &async_imap::types::Fetch) -> bool {
    f.flags().any(|fl| matches!(fl, Flag::Seen))
}

/// Syncs one folder. Returns how many messages were new to the store.
async fn sync_folder(
    session: &mut Session<GateStream>,
    store: &MailStore,
    account: &AccountId,
    folder: &str,
    provider_identifier: Option<&crate::mail::ProviderIdentifier>,
    ingest: Option<&dyn MailIngestHook>,
    tried: &mut std::collections::HashSet<crate::mail::MessageIdentity>,
) -> Result<u32, CommsError> {
    let mailbox = session.examine(folder).await.map_err(fetch_failed)?;
    let uid_validity = mailbox
        .uid_validity
        .ok_or_else(|| CommsError::FetchFailed(format!("the server gave {folder} no UIDVALIDITY")))?;
    // A cursor under another UIDVALIDITY names other messages: it is discarded, and so is what the
    // store knew of the folder's UIDs.
    let cursor = store.cursor(account, folder).filter(|c| c.uid_validity == uid_validity);
    if cursor.is_none() {
        store.forget_folder(account, folder);
    }

    // The messages already known: their flags and whether the folder still holds them. A FLAGS
    // fetch serves no body.
    let mut still_there = Vec::new();
    let known = store.known_uids(account, folder);
    for chunk in known.chunks(FETCH_CHUNK * 20) {
        let mut answers = session.uid_fetch(uid_set(chunk), "(FLAGS)").await.map_err(fetch_failed)?;
        while let Some(f) = answers.next().await {
            let f = f.map_err(fetch_failed)?;
            if let Some(uid) = f.uid {
                if chunk.binary_search(&uid).is_ok() {
                    still_there.push((uid, is_seen(&f)));
                }
            }
        }
    }

    let mut uids: Vec<u32> = match cursor {
        None => {
            let since = (chrono::Utc::now() - chrono::Duration::days(FIRST_SYNC_DAYS)).format("%-d-%b-%Y");
            session.uid_search(format!("SINCE {since}")).await.map_err(fetch_failed)?.into_iter().collect()
        }
        Some(c) => {
            // `n:*` answers the last UID when none is above it: only those above the cursor count.
            let above = c.last_uid.saturating_add(1);
            session
                .uid_search(format!("UID {above}:*"))
                .await
                .map_err(fetch_failed)?
                .into_iter()
                .filter(|u| *u > c.last_uid)
                .collect()
        }
    };
    uids.sort_unstable();

    let mut last_uid = cursor.map(|c| c.last_uid).unwrap_or(0);
    let mut fetched = Vec::new();
    let mut too_large = Vec::new();
    for chunk in uids.chunks(FETCH_CHUNK) {
        // Each new message's size and date first: one past the bound is never fetched whole.
        let mut within: Vec<(u32, bool, Option<chrono::DateTime<chrono::Utc>>)> = Vec::new();
        {
            let mut answers =
                session.uid_fetch(uid_set(chunk), "(FLAGS RFC822.SIZE INTERNALDATE)").await.map_err(fetch_failed)?;
            while let Some(f) = answers.next().await {
                let f = f.map_err(fetch_failed)?;
                let Some(uid) = f.uid else { continue };
                if chunk.binary_search(&uid).is_err() {
                    continue;
                }
                last_uid = last_uid.max(uid);
                let size = f.size.map(u64::from).unwrap_or(0);
                let received = f.internal_date().map(|d| d.with_timezone(&chrono::Utc));
                if size > MAX_MESSAGE_SIZE {
                    too_large.push((uid, size, received.unwrap_or_default()));
                } else {
                    within.push((uid, is_seen(&f), received));
                }
            }
        }
        if within.is_empty() {
            continue;
        }
        within.sort_unstable_by_key(|w| w.0);
        let set: Vec<u32> = within.iter().map(|w| w.0).collect();
        let mut answers = session.uid_fetch(uid_set(&set), "(BODY.PEEK[])").await.map_err(fetch_failed)?;
        while let Some(f) = answers.next().await {
            let f = f.map_err(fetch_failed)?;
            let (Some(uid), Some(body)) = (f.uid, f.body()) else { continue };
            let Ok(at) = set.binary_search(&uid) else { continue };
            // A body larger than its announced size is still past the bound: not kept.
            if body.len() as u64 > MAX_MESSAGE_SIZE {
                continue;
            }
            fetched.push((uid, body.to_vec(), within[at].1, within[at].2));
        }
    }
    // Each message new to the store is ingested once, before anything of this folder is written;
    // one found twice in the folder is ingested once.
    let mut with_bodies = Vec::with_capacity(fetched.len());
    let mut done: std::collections::HashMap<crate::mail::MessageIdentity, crate::mail::Scanned> = std::collections::HashMap::new();
    for (uid, raw, seen, received_at) in fetched {
        let id = store.identity_of(account, &raw);
        let body = if store.holds(&id) {
            crate::mail::Scanned { body: StoredBody::NotScanned, subject: StoredBody::NotScanned, names: Vec::new(), unsafe_to_read: false }
        } else if let Some(b) = done.get(&id) {
            b.clone()
        } else {
            let b = crate::mail::scan_message(id.as_bytes(), &raw, ingest).await;
            tried.insert(id.clone());
            done.insert(id, b.clone());
            b
        };
        with_bodies.push((uid, raw, seen, received_at, body));
    }
    let fetched = with_bodies;
    // A first sync considered every message below UIDNEXT, fetched or older than the month: a
    // later sync starts above it, so that nothing older is fetched as « new ».
    if cursor.is_none() {
        if let Some(next) = mailbox.uid_next {
            last_uid = last_uid.max(next.saturating_sub(1));
        }
    }
    store
        .keep_folder(
            account,
            folder,
            FolderSync { still_there, fetched, too_large, cursor: Cursor { uid_validity, last_uid } },
            provider_identifier,
        )
        .map_err(fetch_failed)
}
