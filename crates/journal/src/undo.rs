//! How an Undo from Activity puts an Entry back (see `mnemora_core::activity::undo`): its text
//! and its Page are content; everything else a record touched is derived.

use mnemora_core::activity::ItemRef;
use mnemora_core::activity::undo::{FieldRule, Reverter, field, text_field};
use mnemora_core::error::AppResult;
use mnemora_core::util::new_id;
use rusqlite::Connection;
use serde_json::{Map, Value};

use crate::error::JournalError;
use crate::service::{self, ENTITY};

const FIELDS: &[FieldRule] = &[text_field("body"), field("page_date")];

/// Journal's Undo seam.
pub(crate) struct EntryReverter;

impl Reverter for EntryReverter {
    fn module(&self) -> &'static str {
        crate::MODULE_ID
    }

    fn entities(&self) -> &'static [&'static str] {
        &[ENTITY]
    }

    fn undoable(&self, item: &ItemRef, _kind: &str) -> bool {
        item.entity == "entry"
    }

    fn fields(&self, _entity: &str) -> &'static [FieldRule] {
        FIELDS
    }

    fn put_back(
        &self,
        conn: &mut Connection,
        _entity: &str,
        id: &str,
        values: &Map<String, Value>,
    ) -> AppResult<()> {
        // Each is its own change, as the Entry's own commands make them.
        if let Some(text) = values.get("body") {
            let text = text
                .as_str()
                .ok_or(JournalError::Validation("Not Entry text"))?;
            service::update_entry(conn, id, text.to_owned(), &new_id())?;
        }
        if let Some(date) = values.get("page_date") {
            let date = date
                .as_str()
                .ok_or(JournalError::Validation("Not a Page date"))?;
            service::move_entry(conn, id, date)?;
        }
        Ok(())
    }

    fn delete(&self, conn: &mut Connection, _entity: &str, id: &str) -> AppResult<()> {
        service::delete_entry(conn, id)
    }

    fn restore(&self, conn: &mut Connection, _entity: &str, id: &str) -> AppResult<()> {
        service::restore_entry(conn, id).map(|_| ())
    }
}
