//! How an Undo from Activity puts an Attachment back (see `mnemora_core::activity::undo`): a
//! file attached is removed again, and a file removed comes back. An Attachment has no content
//! field to put back; a rename or a reorder is no row.

use mnemora_core::activity::ItemRef;
use mnemora_core::activity::undo::{FieldRule, Reverter};
use mnemora_core::error::AppResult;
use rusqlite::Connection;
use serde_json::{Map, Value};

use crate::activity::{ATTACHED, REMOVED};
use crate::service::{self, ENTITY};

/// Attachments' Undo seam.
pub(crate) struct AttachmentReverter;

impl Reverter for AttachmentReverter {
    fn module(&self) -> &'static str {
        crate::MODULE_ID
    }

    fn entities(&self) -> &'static [&'static str] {
        &[ENTITY]
    }

    fn lends_to(&self) -> &'static [&'static str] {
        &["todo", "journal"]
    }

    fn undoable(&self, _item: &ItemRef, kind: &str) -> bool {
        kind == ATTACHED || kind == REMOVED
    }

    fn fields(&self, _entity: &str) -> &'static [FieldRule] {
        &[]
    }

    fn put_back(
        &self,
        _conn: &mut Connection,
        _entity: &str,
        _id: &str,
        _values: &Map<String, Value>,
    ) -> AppResult<()> {
        Ok(())
    }

    fn delete(&self, conn: &mut Connection, _entity: &str, id: &str) -> AppResult<()> {
        service::remove(conn, id, &|_, _, _, _| Ok(())).map(|_| ())
    }

    fn restore(&self, conn: &mut Connection, _entity: &str, id: &str) -> AppResult<()> {
        service::restore(conn, id).map(|_| ())
    }
}
