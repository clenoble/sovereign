//! A lane in time order (spec ch. 03, C-DOC, G32; decided by the project owner, 2026-11-25).
//!
//! One order for the documents of a lane, which both hosts take instead of
//! sorting by themselves: the last edit (`modified_at`) at the stored
//! precision, then the creation (`created_at`), then the id. No two
//! documents tie, so « the next one » always has one answer.
//!
//! The time a document is **shown** at is a field apart: its last edit, held
//! to its thread's end date when the thread has ended (C-MERGE, MG2). The
//! order does not use it; holding to a fixed date never reverses two
//! documents, so the two agree wherever the shown times differ.
//!
//! The lane a document is drawn in is its thread's while the thread is live
//! (not deleted; an ended thread is still a lane). Otherwise it is the
//! Unfiled lane, which holds the documents of every thread that cannot be
//! resolved. `earlier` and `later` walk the lane a document is drawn in, and
//! do not wrap around.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use sovereign_db::schema::{Document, Thread};
use sovereign_db::traits::GraphDB;

use crate::service::{store_err, summary_of, DocumentService};
use crate::types::{DocError, DocId, DocumentSummary};

/// A document of a lane, with the time it is shown at.
#[derive(Clone, Debug)]
pub struct InTime {
    pub summary: DocumentSummary,
    /// The last edit, held to the thread's end date when the thread has
    /// ended (MG2). Not used by the order.
    pub shown_at: DateTime<Utc>,
}

/// The key a lane's order sorts by: the last edit at the stored precision,
/// then the creation, then the id. A total order: only one document has a
/// given key.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TimeKey {
    modified_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
    id: DocId,
}

/// The one comparison of a lane's order (G32), for the service and for any
/// host that must order documents it already holds.
pub fn time_key(summary: &DocumentSummary) -> TimeKey {
    TimeKey { modified_at: summary.modified_at, created_at: summary.created_at, id: summary.id.clone() }
}

/// [`time_key`], read from a store row: for a host that holds the store's
/// rows rather than summaries (the desktop's canvas). The same key.
pub fn time_key_of_row(row: &Document) -> TimeKey {
    TimeKey { modified_at: row.modified_at, created_at: row.created_at, id: row.id_string().unwrap_or_default() }
}

/// The time a document edited at `modified_at` is shown at in a lane whose
/// thread ended at `ended_at` (MG2): never later than the end date.
pub fn shown_time(modified_at: DateTime<Utc>, ended_at: Option<DateTime<Utc>>) -> DateTime<Utc> {
    match ended_at {
        Some(end) => modified_at.min(end),
        None => modified_at,
    }
}

/// A thread's end date, when it has ended (MG2).
fn end_of(t: &Thread) -> Option<DateTime<Utc>> {
    if t.is_ended() {
        t.ended_at
    } else {
        None
    }
}

/// The lanes' threads among `threads`: each live thread's raw id and its end date.
fn lanes_of(threads: Vec<Thread>) -> HashMap<String, Option<DateTime<Utc>>> {
    threads
        .into_iter()
        .filter(|t| t.deleted_at.is_none())
        .filter_map(|t| t.id_string().map(|id| (id, end_of(&t))))
        .collect()
}

/// The lanes' threads of the store: each live thread's raw id and its end date.
async fn live_threads(docs: &DocumentService) -> Result<HashMap<String, Option<DateTime<Utc>>>, DocError> {
    Ok(lanes_of(docs.store().list_threads().await.map_err(store_err)?))
}

/// `rows`, without those in the trash, each with its shown time, in the one order.
fn ordered(
    rows: Vec<Document>,
    ended_at: impl Fn(&Document) -> Option<DateTime<Utc>>,
) -> Vec<(Document, DateTime<Utc>)> {
    let mut out: Vec<(Document, DateTime<Utc>)> = rows
        .into_iter()
        .filter(|d| d.deleted_at.is_none())
        .map(|d| {
            let shown_at = shown_time(d.modified_at, ended_at(&d));
            (d, shown_at)
        })
        .collect();
    out.sort_by_cached_key(|(d, _)| time_key_of_row(d));
    out
}

fn in_order(rows: Vec<Document>, ended_at: impl Fn(&Document) -> Option<DateTime<Utc>>) -> Vec<InTime> {
    ordered(rows, ended_at).into_iter().map(|(d, shown_at)| InTime { summary: summary_of(d), shown_at }).collect()
}

/// The store rows of every lane at once, for a host that draws them all and
/// needs the rows' other fields (the phone's canvas): those in the trash left
/// out, the rest in the one order, earliest first, each with the shown time
/// of the lane it is drawn in, given the store's `threads` (deleted ones are
/// not lanes). Each lane's rows keep among themselves the order
/// [`DocumentService::in_time`] and [`DocumentService::in_unfiled`] give.
pub fn rows_in_time(rows: Vec<Document>, threads: Vec<Thread>) -> Vec<(Document, DateTime<Utc>)> {
    let lanes = lanes_of(threads);
    ordered(rows, |d| lanes.get(&d.thread_id).copied().flatten())
}

/// The neighbour of `id` in `lane`, one step towards its start (`step` -1)
/// or its end (`step` +1); `None` at either end.
fn neighbour(lane: &[InTime], id: &str, step: isize) -> Result<Option<DocId>, DocError> {
    let at = lane.iter().position(|d| d.summary.id == id).ok_or_else(|| DocError::NotFound(id.to_string()))?;
    Ok(at.checked_add_signed(step).and_then(|i| lane.get(i)).map(|d| d.summary.id.clone()))
}

impl DocumentService {
    /// A thread's live documents (not in the trash) in time order, earliest
    /// first, each with its shown time (G32). The shown time is held to the
    /// thread's end date while the thread is a lane that has ended (MG2); a
    /// deleted thread is not a lane, and its documents are drawn in the
    /// Unfiled lane ([`Self::in_unfiled`]).
    pub async fn in_time(&self, thread_id: &str) -> Result<Vec<InTime>, DocError> {
        let end = live_threads(self).await?.get(thread_id).copied().flatten();
        let rows = self.store().list_documents(Some(thread_id)).await.map_err(store_err)?;
        Ok(in_order(rows, |_| end))
    }

    /// The Unfiled lane in time order, earliest first (G32): every live
    /// document whose thread is not a live thread here, of whichever missing
    /// thread. Unfiled has no end date: each is shown at its last edit.
    pub async fn in_unfiled(&self) -> Result<Vec<InTime>, DocError> {
        let lanes: HashSet<String> = live_threads(self).await?.into_keys().collect();
        let rows = self.store().list_documents(None).await.map_err(store_err)?;
        let rows = rows.into_iter().filter(|d| !lanes.contains(&d.thread_id)).collect();
        Ok(in_order(rows, |_| None))
    }

    /// The lane document `id` is drawn in, in time order (G32).
    async fn lane_of(&self, id: &str) -> Result<Vec<InTime>, DocError> {
        let d = self.load(id).await?;
        if d.deleted_at.is_some() {
            return Err(DocError::InTrash(id.to_string()));
        }
        if live_threads(self).await?.contains_key(&d.thread_id) {
            self.in_time(&d.thread_id).await
        } else {
            self.in_unfiled().await
        }
    }

    /// The document before `id` in the order of the lane it is drawn in, or
    /// `None` at the start; no wrap (G32). A document in the trash is in no
    /// lane: [`DocError::InTrash`].
    pub async fn earlier(&self, id: &str) -> Result<Option<DocId>, DocError> {
        neighbour(&self.lane_of(id).await?, id, -1)
    }

    /// The document after `id` in the order of the lane it is drawn in, or
    /// `None` at the end; no wrap (G32).
    pub async fn later(&self, id: &str) -> Result<Option<DocId>, DocError> {
        neighbour(&self.lane_of(id).await?, id, 1)
    }
}
