//! What two devices say to each other. JSON on the wire (the network transport frames it); the
//! types here are the whole protocol of a session.

use std::collections::BTreeMap;

use mnemora_core::changelog::RecordRef;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The version vector: for each entity, the highest origin sequence held per origin device.
pub type Vector = BTreeMap<String, BTreeMap<String, i64>>;

/// One change, as it travels: who made it, when, and the fields it changed with the origin's
/// values. Any device that holds it can pass it on unchanged.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WireRecord {
    /// Owning Module id.
    pub module: String,
    /// Entity kind.
    pub entity: String,
    /// Id of the changed entity.
    pub entity_id: String,
    /// What the origin did (`create`, `update`, ...).
    pub op: String,
    /// The origin's editing session. The same session arriving again replaces the earlier
    /// record: the origin rewrote it.
    pub session_id: Option<String>,
    /// The origin's wall-clock milliseconds.
    pub at: i64,
    /// The device that made the change.
    pub origin_device: String,
    /// Its sequence on that device.
    pub origin_seq: i64,
    /// Hybrid logical clock, milliseconds.
    pub hlc_ms: i64,
    /// Hybrid logical clock, counter.
    pub hlc_counter: i64,
    /// Changed fields only (whole groups), `{field: value}`.
    pub fields: Map<String, Value>,
    /// For the fields among `fields`: what this change replaced on the origin device. For a
    /// text it is what a receiver merges two devices' edits against (absent for a first record
    /// or one whose earlier text is unknown, and then the text simply replaces); for any other
    /// field it tells a change made after another one from a change made beside it.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub prev: Map<String, Value>,
    /// For a delete: what the origin held of the other devices' records of this kind of entity,
    /// `{device: highest origin sequence}`. An edit above it was made without knowing of the
    /// delete. Absent for any other record, and for deletes made by older versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<BTreeMap<String, i64>>,
    /// Where the change came from (`widget`, `quick_add`, `automatic`); absent when typed in
    /// the app, and for records of older versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The record this change reverses (a toast Undo), if it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undo_of: Option<RecordRef>,
    /// For a back-filled create: when the item really came to exist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existed_at: Option<i64>,
    /// Written by a back-fill on the origin, not when the change happened.
    #[serde(default, skip_serializing_if = "is_false")]
    pub backfilled: bool,
}

// serde's `skip_serializing_if` hands over a reference.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(b: &bool) -> bool {
    !*b
}

/// A message of a sync session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Message {
    /// First message each way: who this is and what it already holds.
    Hello {
        /// Sender's device id.
        device: String,
        /// Sender's version vector.
        vector: Vector,
        /// Sender can move files after the records (ADR 0030). Absent from older versions,
        /// which read as "cannot": they then sync records exactly as before.
        #[serde(default, skip_serializing_if = "is_false")]
        blobs: bool,
    },
    /// A run of records the receiver lacks, oldest first by clock. The receiver applies it in
    /// one transaction and answers with [`Message::Ack`].
    Batch {
        /// The records.
        records: Vec<WireRecord>,
        /// Nothing follows this batch.
        last: bool,
        /// On the first batch: how many records the whole stream holds, for progress.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        total: Option<usize>,
    },
    /// The batch before was applied and stored.
    Ack,
    /// What the sender still lacks of the files its records refer to, said once the record
    /// stream is done in both directions. Thumbnails are sent before files.
    BlobWant {
        /// Thumbnails wanted.
        thumbs: Vec<BlobRef>,
        /// Files wanted.
        files: Vec<BlobRef>,
    },
    /// A chunk of a file or thumbnail, from byte `offset` of `size`. The last chunk ends at
    /// `size`.
    BlobData {
        /// A thumbnail rather than a file.
        thumb: bool,
        /// SHA-256 of the file (a thumbnail is named by the file it is of).
        sha: String,
        /// Size of the whole thing.
        size: u64,
        /// Where this chunk starts.
        offset: u64,
        /// The bytes, base64.
        data: String,
    },
    /// The chunk before was kept (`ok`), or refused. `next` is how many bytes of it the
    /// receiver now holds.
    BlobAck {
        /// A thumbnail rather than a file.
        thumb: bool,
        /// SHA-256 of the file.
        sha: String,
        /// Kept, and for the last chunk, checked and stored.
        ok: bool,
        /// Bytes of it held now.
        next: u64,
    },
    /// The sender has nothing more to send in this exchange.
    BlobDone,
}

impl Message {
    /// Whether this belongs to the file exchange that follows the records.
    pub fn is_blob(&self) -> bool {
        matches!(
            self,
            Self::BlobWant { .. } | Self::BlobData { .. } | Self::BlobAck { .. } | Self::BlobDone
        )
    }
}

/// A file or thumbnail wanted: its hash, and how much of it is already here (to continue from).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlobRef {
    /// SHA-256, lowercase hex.
    pub sha: String,
    /// Bytes already received and kept.
    #[serde(default)]
    pub have: u64,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_record_from_an_older_peer_reads_without_the_marks() {
        let old = json!({
            "module": "todo", "entity": "task", "entity_id": "t1", "op": "create",
            "session_id": null, "at": 1, "origin_device": "a", "origin_seq": 1,
            "hlc_ms": 1, "hlc_counter": 0, "fields": {}
        });
        let record: WireRecord = serde_json::from_value(old.clone()).unwrap();
        assert_eq!(record.source, None);
        assert_eq!(record.undo_of, None);
        assert_eq!(record.existed_at, None);
        assert!(!record.backfilled);
        assert_eq!(
            serde_json::to_value(&record).unwrap(),
            old,
            "unmarked records stay byte-compatible"
        );
    }

    #[test]
    fn messages_have_a_stable_json_shape() {
        let hello = Message::Hello {
            device: "a".into(),
            vector: Vector::from([("task".into(), BTreeMap::from([("b".into(), 4)]))]),
            blobs: false,
        };
        assert_eq!(
            serde_json::to_value(&hello).unwrap(),
            json!({"type": "hello", "device": "a", "vector": {"task": {"b": 4}}})
        );
        assert_eq!(
            serde_json::to_value(Message::Ack).unwrap(),
            json!({"type": "ack"})
        );
        let can = Message::Hello {
            device: "a".into(),
            vector: Vector::new(),
            blobs: true,
        };
        assert_eq!(
            serde_json::to_value(&can).unwrap(),
            json!({"type": "hello", "device": "a", "vector": {}, "blobs": true})
        );
        let old: Message =
            serde_json::from_value(json!({"type": "hello", "device": "a", "vector": {}})).unwrap();
        assert!(matches!(old, Message::Hello { blobs: false, .. }));
        let back: Message = serde_json::from_value(serde_json::to_value(&hello).unwrap()).unwrap();
        assert_eq!(back, hello);
    }
}
