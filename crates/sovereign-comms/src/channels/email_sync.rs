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

use async_imap::imap_proto::{AttributeValue, MailboxDatum, RequestId, Response, Status};
use async_imap::types::NameAttribute;
use async_imap::Session;

use crate::config::EmailAccountConfig;
use crate::error::CommsError;
use super::imap_bound::MailStream;
use crate::mail::{AccountId, Cursor, FolderSync, MailStore, StoredBody, MAX_MESSAGE_SIZE};
use crate::pii_hook::MailIngestHook;

/// How far back the first sync of a folder goes.
const FIRST_SYNC_DAYS: i64 = 30;
/// How many messages one `UID FETCH` asks for.
const FETCH_CHUNK: usize = 50;
/// The most new messages one fetch brings per folder, the oldest first; messages too large count
/// among them (CM8b).
const NEW_PER_FETCH: usize = 1_000;
/// The most bytes of messages asked and held at once: each group is kept before the next is asked
/// (CM8b).
const GROUP_BYTES: u64 = 64 * 1024 * 1024;
/// The most folders fetched per account, the inbox among them (CM8b).
const FOLDERS_PER_ACCOUNT: usize = 200;
/// The longest folder name fetched, in bytes (CM8b).
const NAME_BOUND: usize = 1_024;
/// The most names of a listing read (CM8b).
const LISTING_BOUND: usize = 10_000;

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

/// Reads the answers to the command tagged `id`, giving each untagged one to `each`, until the
/// command's own tagged status. An answer counts only with its tagged OK: a NO, a BAD, or a
/// connection that ends first is a failed fetch of the folder, so that nothing is decided on a part of
/// an answer (CM6, CM8b; decision made by Claude Fable 5.2 (2026-12-11), based on principles set by
/// the project owner (2026-11-14)).
async fn until_tagged_ok(
    session: &mut Session<MailStream>,
    id: &RequestId,
    mut each: impl FnMut(&Response<'_>),
) -> Result<(), CommsError> {
    loop {
        let Some(answer) = session.read_response().await.map_err(fetch_failed)? else {
            return Err(fetch_failed("the connection ended before the server's answer was complete"));
        };
        match answer.parsed() {
            Response::Done { tag, status, .. } if tag == id => {
                return match status {
                    Status::Ok => Ok(()),
                    _ => Err(fetch_failed("the server did not complete its answer")),
                };
            }
            other => each(other),
        }
    }
}

/// `UID SEARCH query`, the UIDs it answers, counted only with its tagged OK.
async fn uid_search_whole(session: &mut Session<MailStream>, query: &str) -> Result<Vec<u32>, CommsError> {
    let id = session.run_command(format!("UID SEARCH {query}")).await.map_err(fetch_failed)?;
    let mut uids = Vec::new();
    until_tagged_ok(session, &id, |r| {
        if let Response::MailboxData(MailboxDatum::Search(found)) = r {
            uids.extend(found.iter().copied());
        }
    })
    .await?;
    Ok(uids)
}

/// One new message as the answer to its size and date tells it.
struct Sized {
    uid: u32,
    size: u64,
    seen: bool,
    received: Option<chrono::DateTime<chrono::Utc>>,
}

/// `UID FETCH set (FLAGS RFC822.SIZE INTERNALDATE)`, counted only with its tagged OK.
async fn sizes_whole(session: &mut Session<MailStream>, set: String) -> Result<Vec<Sized>, CommsError> {
    let id = session.run_command(format!("UID FETCH {set} (FLAGS RFC822.SIZE INTERNALDATE)")).await.map_err(fetch_failed)?;
    let mut sized = Vec::new();
    until_tagged_ok(session, &id, |r| {
        let Response::Fetch(_, attrs) = r else { return };
        let (mut uid, mut size, mut seen, mut received) = (None, 0u64, false, None);
        for a in attrs {
            match a {
                AttributeValue::Uid(u) => uid = Some(*u),
                AttributeValue::Rfc822Size(n) => size = u64::from(*n),
                AttributeValue::Flags(flags) => seen = flags.iter().any(|f| f.eq_ignore_ascii_case("\\Seen")),
                AttributeValue::InternalDate(d) => {
                    received = chrono::DateTime::parse_from_str(d, "%d-%b-%Y %H:%M:%S %z").ok().map(|d| d.with_timezone(&chrono::Utc))
                }
                _ => {}
            }
        }
        if let Some(uid) = uid {
            sized.push(Sized { uid, size, seen, received });
        }
    })
    .await?;
    Ok(sized)
}

/// The folders one sync fetches, those of them that hold her own mail, and among those the ones
/// that hold the mail she sent (her drafts not among them).
struct Folders {
    fetched: Vec<String>,
    hers: BTreeSet<String>,
    sent: BTreeSet<String>,
    /// A bound left a folder out (CM8b).
    left_out: bool,
}

/// Syncs every folder of the account. Returns how many messages were new to the store.
pub(super) async fn sync_account(
    session: &mut Session<MailStream>,
    store: &MailStore,
    config: &EmailAccountConfig,
    provider_identifier: Option<&crate::mail::ProviderIdentifier>,
    ingest: Option<&dyn MailIngestHook>,
) -> Result<u32, CommsError> {
    let account = AccountId::of(config);
    let folders = folders_to_fetch(session).await?;
    let mut new = 0;
    let mut more_waiting = false;
    // The messages this fetch already gave the ingest: the retry below does not ask again.
    let mut tried = std::collections::HashSet::new();
    for folder in &folders.fetched {
        let (n, more) = sync_folder(session, store, &account, folder, provider_identifier, ingest, &mut tried).await?;
        new += n;
        more_waiting |= more;
    }
    let left_out = folders.left_out;
    let fetched: BTreeSet<String> = folders.fetched.into_iter().collect();
    store.finish_account(&account, &fetched, &folders.hers, &folders.sent).map_err(fetch_failed)?;
    retry_not_scanned(store, &account, ingest, &tried).await?;
    store.set_last_fetch(&account, crate::mail::FetchReport { more_waiting, folders_left_out: left_out });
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
async fn folders_to_fetch(session: &mut Session<MailStream>) -> Result<Folders, CommsError> {
    struct Listed {
        name: String,
        selectable: bool,
        junk: bool,
        trash: bool,
        sent: bool,
        drafts: bool,
    }
    let mut listed = Vec::new();
    let mut left_out = false;
    {
        // The listing counts only with its tagged OK (CM8b): a listing cut, or answered NO or BAD,
        // fails the fetch, and no folder is taken as gone for it.
        let id = session.run_command(r#"LIST "" "*""#).await.map_err(fetch_failed)?;
        let mut count = 0usize;
        until_tagged_ok(session, &id, |r| {
            let Response::MailboxData(MailboxDatum::List { name_attributes: attrs, name, .. }) = r else { return };
            // A listing is read no further than its 10,000th name (CM8b): the rest is passed over
            // as it arrives, and said as folders left out.
            count += 1;
            if count > LISTING_BOUND {
                left_out = true;
                return;
            }
            listed.push(Listed {
                name: name.to_string(),
                selectable: !attrs.iter().any(|a| matches!(a, NameAttribute::NoSelect)),
                junk: attrs.iter().any(|a| matches!(a, NameAttribute::Junk)),
                trash: attrs.iter().any(|a| matches!(a, NameAttribute::Trash)),
                sent: attrs.iter().any(|a| matches!(a, NameAttribute::Sent)),
                drafts: attrs.iter().any(|a| matches!(a, NameAttribute::Drafts)),
            });
        })
        .await?;
    }
    let marks_junk = listed.iter().any(|l| l.junk);
    let marks_trash = listed.iter().any(|l| l.trash);
    let marks_sent = listed.iter().any(|l| l.sent);
    let marks_drafts = listed.iter().any(|l| l.drafts);
    // The inbox is asked for by its name, listed or not, and always fetched; the others follow in
    // the order the server lists them, spam and trash not among them (CM5), at most 200 in all, a
    // name of at most 1,024 bytes (CM8b; the inbox kept whatever the listing: decision made by
    // Claude Fable 5.2, 2026-12-09, based on principles set by the project owner, 2026-11-14).
    let mut others: Vec<&Listed> = Vec::new();
    for l in listed
        .iter()
        .filter(|l| l.selectable && !l.junk && !l.trash && !l.name.eq_ignore_ascii_case("INBOX"))
        .filter(|l| {
            let lower = l.name.to_lowercase();
            let junk_by_name = !marks_junk && JUNK_NAMES.contains(&lower.as_str());
            let trash_by_name = !marks_trash && TRASH_NAMES.contains(&lower.as_str());
            !junk_by_name && !trash_by_name
        })
    {
        if l.name.len() > NAME_BOUND || others.len() + 1 >= FOLDERS_PER_ACCOUNT {
            left_out = true;
            continue;
        }
        others.push(l);
    }
    let fetched = others;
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
    // As the listing spells it when it names it, so that its cursor stays its own.
    let inbox = listed.iter().find(|l| l.name.eq_ignore_ascii_case("INBOX")).map(|l| l.name.clone()).unwrap_or_else(|| "INBOX".into());
    let mut names = vec![inbox];
    names.extend(fetched.into_iter().map(|l| l.name.clone()));
    Ok(Folders { fetched: names, hers, sent, left_out })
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

/// A new message met by a fetch, in UID order: past the size bound (CM8), or within it.
enum Met {
    TooLarge(u32, u64, chrono::DateTime<chrono::Utc>),
    Within { uid: u32, size: u64, seen: bool, received: Option<chrono::DateTime<chrono::Utc>> },
}

impl Met {
    fn uid(&self) -> u32 {
        match self {
            Met::TooLarge(u, _, _) => *u,
            Met::Within { uid, .. } => *uid,
        }
    }
}

/// Syncs one folder. Returns how many messages were new to the store, and whether the folder still
/// holds new messages this fetch did not bring (CM8b).
async fn sync_folder(
    session: &mut Session<MailStream>,
    store: &MailStore,
    account: &AccountId,
    folder: &str,
    provider_identifier: Option<&crate::mail::ProviderIdentifier>,
    ingest: Option<&dyn MailIngestHook>,
    tried: &mut std::collections::HashSet<crate::mail::MessageIdentity>,
) -> Result<(u32, bool), CommsError> {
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
    // fetch serves no body, and counts only with its tagged OK (CM8b): one cut, or answered NO or
    // BAD, fails the fetch, and no message is taken as removed for it.
    let mut still_there = Vec::new();
    let known = store.known_uids(account, folder);
    for chunk in known.chunks(FETCH_CHUNK * 20) {
        let id = session.run_command(format!("UID FETCH {} (FLAGS)", uid_set(chunk))).await.map_err(fetch_failed)?;
        until_tagged_ok(session, &id, |r| {
            let Response::Fetch(_, attrs) = r else { return };
            let (mut uid, mut seen) = (None, false);
            for a in attrs {
                match a {
                    AttributeValue::Uid(u) => uid = Some(*u),
                    AttributeValue::Flags(flags) => seen = flags.iter().any(|f| f.eq_ignore_ascii_case("\\Seen")),
                    _ => {}
                }
            }
            if let Some(uid) = uid {
                if chunk.binary_search(&uid).is_ok() {
                    still_there.push((uid, seen));
                }
            }
        })
        .await?;
    }

    // A first sync goes back one month from the day it began (CM6); one stopped at its count of
    // new messages goes on with that same month above its cursor (CM8b); a later sync fetches above
    // the cursor whatever the message's date.
    let first_since = match cursor {
        None => Some(chrono::Utc::now().date_naive() - chrono::Duration::days(FIRST_SYNC_DAYS)),
        Some(c) => c.first_since,
    };
    let mut uids: Vec<u32> = match (cursor, first_since) {
        (None, Some(since)) => {
            let since = since.format("%-d-%b-%Y");
            uid_search_whole(session, &format!("SINCE {since}")).await?
        }
        (Some(c), since) => {
            // `n:*` answers the last UID when none is above it: only those above the cursor count.
            let above = c.last_uid.saturating_add(1);
            let query = match since {
                Some(d) => format!("UID {above}:* SINCE {}", d.format("%-d-%b-%Y")),
                None => format!("UID {above}:*"),
            };
            uid_search_whole(session, &query).await?.into_iter().filter(|u| *u > c.last_uid).collect()
        }
        (None, None) => Vec::new(),
    };
    uids.sort_unstable();
    // At most 1,000 new messages, the oldest first by their UIDs (CM8b).
    let more_waiting = uids.len() > NEW_PER_FETCH;
    uids.truncate(NEW_PER_FETCH);

    // Each new message's size and date first: one past the bound is never fetched whole (CM8).
    let mut met: Vec<Met> = Vec::with_capacity(uids.len());
    for chunk in uids.chunks(FETCH_CHUNK) {
        for Sized { uid, size, seen, received } in sizes_whole(session, uid_set(chunk)).await? {
            if chunk.binary_search(&uid).is_err() {
                continue;
            }
            if size > MAX_MESSAGE_SIZE {
                met.push(Met::TooLarge(uid, size, received.unwrap_or_default()));
            } else {
                met.push(Met::Within { uid, size, seen, received });
            }
        }
    }
    met.sort_unstable_by_key(Met::uid);
    met.dedup_by_key(|m| m.uid());

    // The messages' bytes are asked and kept in groups of at most 64 MiB, each kept before the next
    // is asked; the cursor stands after the last message kept (CM8b).
    let mut cursor_now = Cursor { uid_validity, last_uid: cursor.map(|c| c.last_uid).unwrap_or(0), first_since };
    let mut new = 0;
    let mut kept_once = false;
    let mut group: Vec<(u32, bool, Option<chrono::DateTime<chrono::Utc>>)> = Vec::new();
    let mut group_bytes = 0u64;
    let mut large: Vec<(u32, u64, chrono::DateTime<chrono::Utc>)> = Vec::new();
    let mut upto = cursor_now.last_uid;
    let mut still_there = Some(still_there);
    for m in met {
        if let Met::Within { size, .. } = m {
            if !group.is_empty() && group_bytes + size > GROUP_BYTES {
                cursor_now.last_uid = upto;
                let (n, cut) = keep_group(session, store, account, folder, provider_identifier, ingest, tried, &mut group, &mut large, &mut still_there, cursor_now, kept_once, first_since).await?;
                new += n;
                kept_once = true;
                group_bytes = 0;
                if cut {
                    // A group cut short: nothing after it in the folder is kept by this fetch (CM8b).
                    return Ok((new, true));
                }
            }
        }
        upto = upto.max(m.uid());
        match m {
            Met::TooLarge(uid, size, date) => large.push((uid, size, date)),
            Met::Within { uid, size, seen, received } => {
                group.push((uid, seen, received));
                group_bytes += size;
            }
        }
    }
    // The last group, and the folder's state when nothing new came. A first sync with nothing of its
    // month left is over: it considered every message below `UIDNEXT`, and a later sync starts above
    // it, so that nothing older is fetched as « new » (CM6).
    cursor_now.last_uid = upto;
    if first_since.is_some() && !more_waiting {
        cursor_now.first_since = None;
        if let Some(next) = mailbox.uid_next {
            cursor_now.last_uid = cursor_now.last_uid.max(next.saturating_sub(1));
        }
    }
    let (n, cut) = keep_group(session, store, account, folder, provider_identifier, ingest, tried, &mut group, &mut large, &mut still_there, cursor_now, kept_once, first_since).await?;
    Ok((new + n, more_waiting || cut))
}

/// Asks one group's bodies, gives each message new to the store to the ingest once, and keeps the
/// group with the lines too large met before it and the cursor after it (CM8b). The first group of a
/// folder's fetch carries what the folder still holds of the known messages. Returns how many
/// messages were new, and whether the group was cut short: a message asked and not kept, so that
/// nothing after it in the folder is kept by this fetch.
#[allow(clippy::too_many_arguments)]
async fn keep_group(
    session: &mut Session<MailStream>,
    store: &MailStore,
    account: &AccountId,
    folder: &str,
    provider_identifier: Option<&crate::mail::ProviderIdentifier>,
    ingest: Option<&dyn MailIngestHook>,
    tried: &mut std::collections::HashSet<crate::mail::MessageIdentity>,
    group: &mut Vec<(u32, bool, Option<chrono::DateTime<chrono::Utc>>)>,
    large: &mut Vec<(u32, u64, chrono::DateTime<chrono::Utc>)>,
    still_there: &mut Option<Vec<(u32, bool)>>,
    cursor: Cursor,
    continues: bool,
    month: Option<chrono::NaiveDate>,
) -> Result<(u32, bool), CommsError> {
    let mut fetched = Vec::new();
    if !group.is_empty() {
        let set: Vec<u32> = group.iter().map(|w| w.0).collect();
        let mut answers = session.uid_fetch(uid_set(&set), "(BODY.PEEK[])").await.map_err(fetch_failed)?;
        // The group is counted by the bytes that arrive, whatever size the server announced (CM8b,
        // v2.0.271): the first body that would take it past 64 MiB is not kept, nor any after it;
        // the answers are still read to their end, so that the next command reads its own.
        let mut kept_bytes = 0u64;
        let mut refused: Option<u32> = None;
        while let Some(f) = answers.next().await {
            let f = f.map_err(fetch_failed)?;
            let (Some(uid), Some(body)) = (f.uid, f.body()) else { continue };
            let Ok(at) = set.binary_search(&uid) else { continue };
            let len = body.len() as u64;
            // A body larger than its announced size is still past the bound: not kept.
            if len > MAX_MESSAGE_SIZE {
                continue;
            }
            let fits = fetched.is_empty() || kept_bytes + len <= GROUP_BYTES;
            if refused.is_some_and(|r| uid > r) || !fits {
                refused = Some(refused.map_or(uid, |r| r.min(uid)));
                continue;
            }
            kept_bytes += len;
            fetched.push((uid, body.to_vec(), group[at].1, group[at].2));
        }
        // A body that arrived after a refused one, with a lower UID: kept only if below it.
        if let Some(r) = refused {
            fetched.retain(|f| f.0 < r);
        }
    }
    // A message asked and not received (the connection ended, or it left the folder meanwhile) is
    // not passed: the cursor stands before it, and the lines too large met after it wait for the
    // next fetch, which meets them again (CM8b: the cursor stands after the last message kept).
    let mut cursor = cursor;
    let received: std::collections::HashSet<u32> = fetched.iter().map(|f| f.0).collect();
    let first_missing = group.iter().map(|w| w.0).filter(|u| !received.contains(u)).min();
    if let Some(first_missing) = first_missing {
        cursor.last_uid = cursor.last_uid.min(first_missing - 1);
        // A first sync not over keeps its month (CM6, CM8b).
        cursor.first_since = cursor.first_since.or(month);
        large.retain(|l| l.0 < first_missing);
    }
    group.clear();
    // Each message new to the store is ingested once, before anything of this group is written;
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
    store
        .keep_folder(
            account,
            folder,
            FolderSync {
                still_there: still_there.take().unwrap_or_default(),
                fetched: with_bodies,
                too_large: std::mem::take(large),
                cursor,
                continues,
            },
            provider_identifier,
        )
        .map(|n| (n, first_missing.is_some()))
        .map_err(fetch_failed)
}
