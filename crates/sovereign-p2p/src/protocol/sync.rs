use serde::{Deserialize, Serialize};

/// Tables that participate in the row-level sync protocol. Documents
/// have their own commit-chain track via `EncryptedCommit`; everything
/// else moves through `EncryptedRow`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SyncTable {
    Thread,
    Entity,
    PiiRecord,
    ShareRecord,
    // P2: full data coverage.
    Contact,
    Message,
    Conversation,
    Milestone,
    Relationship,
    SuggestedLink,
    /// The person's mail additions (spec ch. 13, C-COMMS, CM15).
    MailAddition,
}

impl SyncTable {
    pub fn as_str(&self) -> &'static str {
        match self {
            SyncTable::Thread => "thread",
            SyncTable::Entity => "entity",
            SyncTable::PiiRecord => "pii_record",
            SyncTable::ShareRecord => "share_record",
            SyncTable::Contact => "contact",
            SyncTable::Message => "message",
            SyncTable::Conversation => "conversation",
            SyncTable::Milestone => "milestone",
            SyncTable::Relationship => "related_to",
            SyncTable::SuggestedLink => "suggested_link",
            SyncTable::MailAddition => "mail_addition",
        }
    }
}

/// A row-level sync envelope. The `ciphertext` is JSON-of-row encrypted
/// under the device-pair transport key; receivers decrypt the envelope
/// and persist the inner row. PII records additionally carry their own
/// AccountKey-encrypted value inside the row body.
///
/// `modified_at` (or the table-specific equivalent — `discovered_at` for
/// PiiRecord, `shared_at` for ShareRecord) stays in the clear so the
/// receiver can perform LWW conflict resolution without decrypting first.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedRow {
    pub id: String,
    pub ciphertext: String,
    pub nonce: String,
    pub modified_at: String,
    /// Soft-delete marker (mirrors the row's `deleted_at`); receivers
    /// honour this without decrypting the body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted_at: Option<String>,
    /// Lamport counter of the write this row carries (P1.3 / P2P-003).
    /// Conflict resolution orders by `(version_counter, version_device)`,
    /// never by the forgeable `modified_at`.
    #[serde(default)]
    pub version_counter: u64,
    /// The device that made the write identified by `version_counter`.
    #[serde(default)]
    pub version_device: String,
    /// Base64 Ed25519 signature by the SENDING device's identity key over
    /// the canonical envelope encoding (see `sync_service::row_sig_bytes`).
    /// Receivers verify against the public key embedded in the sender's
    /// libp2p PeerId and reject the row otherwise — unsigned rows from
    /// pre-P1.3 builds are rejected too (fail closed, like P2P-002).
    #[serde(default)]
    pub signature: String,
}

/// An encrypted commit for sync transport.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedCommit {
    /// The commit ID.
    pub commit_id: String,
    /// The document this commit belongs to.
    pub document_id: String,
    /// Parent commit ID (for chain verification).
    pub parent_commit: Option<String>,
    /// Base64-encoded encrypted commit snapshot.
    pub encrypted_snapshot: String,
    /// Base64-encoded nonce for the snapshot.
    pub nonce: String,
    /// Commit message (not encrypted — metadata).
    pub message: String,
    /// ISO-8601 timestamp.
    pub timestamp: String,
    /// AUTOCOMMIT-001 / P2P-001: the authoring device's identity (its libp2p
    /// PeerId string). `apply_commits` requires this to equal the verified
    /// sender, so a paired peer can't forge a document update "from" another
    /// device. Empty on pre-signing peers (rejected).
    #[serde(default)]
    pub version_device: String,
    /// Base64 Ed25519 signature by the authoring device over the envelope
    /// (see `commit_sig_bytes`). Empty = unsigned (rejected, like rows).
    #[serde(default)]
    pub signature: String,
    /// C-WIRE (spec ch. 05, draft 2026-10-15): the document's wire state —
    /// trust, trust decision with its stamp, provenance, creation time,
    /// stamps, author device — AEAD-sealed under the pair key like the
    /// snapshot, base64. Empty from a peer on an older build. Covered by the
    /// signature once step 4 is built. Contract field: nothing fills it yet.
    #[serde(default)]
    pub sealed_wire: String,
    /// Nonce paired with `sealed_wire`, base64.
    #[serde(default)]
    pub wire_nonce: String,
}

/// Result of comparing two manifests.
#[derive(Debug, Clone)]
pub struct SyncDiff {
    /// Documents we need from the remote.
    pub need_from_remote: Vec<String>,
    /// Documents the remote needs from us.
    pub push_to_remote: Vec<String>,
    /// Documents that diverged (both sides have changes).
    pub conflicts: Vec<SyncConflict>,
    /// Documents that are in sync.
    pub in_sync: Vec<String>,
}

/// A sync conflict between two devices.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncConflict {
    pub doc_id: String,
    pub local_head: Option<String>,
    pub remote_head: Option<String>,
    pub local_commit_count: u32,
    pub remote_commit_count: u32,
}

impl SyncDiff {
    /// Whether there's anything to sync.
    pub fn has_work(&self) -> bool {
        !self.need_from_remote.is_empty()
            || !self.push_to_remote.is_empty()
            || !self.conflicts.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypted_commit_serde() {
        let commit = EncryptedCommit {
            commit_id: "commit:abc".into(),
            document_id: "document:123".into(),
            parent_commit: None,
            encrypted_snapshot: "base64data".into(),
            nonce: "base64nonce".into(),
            message: "initial".into(),
            timestamp: "2026-01-01T00:00:00Z".into(),
            version_device: String::new(),
            signature: String::new(),
            sealed_wire: String::new(),
            wire_nonce: String::new(),
        };
        let json = serde_json::to_string(&commit).unwrap();
        let back: EncryptedCommit = serde_json::from_str(&json).unwrap();
        assert_eq!(back.commit_id, "commit:abc");
    }

    #[test]
    fn sync_diff_has_work() {
        let empty = SyncDiff {
            need_from_remote: vec![],
            push_to_remote: vec![],
            conflicts: vec![],
            in_sync: vec!["doc:1".into()],
        };
        assert!(!empty.has_work());

        let with_need = SyncDiff {
            need_from_remote: vec!["doc:2".into()],
            push_to_remote: vec![],
            conflicts: vec![],
            in_sync: vec![],
        };
        assert!(with_need.has_work());
    }

    #[test]
    fn sync_conflict_serde() {
        let conflict = SyncConflict {
            doc_id: "document:abc".into(),
            local_head: Some("commit:local".into()),
            remote_head: Some("commit:remote".into()),
            local_commit_count: 5,
            remote_commit_count: 7,
        };
        let json = serde_json::to_string(&conflict).unwrap();
        let back: SyncConflict = serde_json::from_str(&json).unwrap();
        assert_eq!(back.local_commit_count, 5);
        assert_eq!(back.remote_commit_count, 7);
    }
}
