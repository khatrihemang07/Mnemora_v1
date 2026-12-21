//! The Attachments Module's end of the owner contract (`mnemora_core::attach`).

use mnemora_core::attach::{AttachedName, AttachmentHooks, StagedFile};
use mnemora_core::error::AppResult;
use rusqlite::Connection;

use crate::service;

/// Keeps no state of its own: it works on the connection it is given, so one instance serves
/// every database in the process.
pub(crate) struct Hooks;

impl AttachmentHooks for Hooks {
    fn attach(
        &self,
        conn: &Connection,
        kind: &str,
        owner_id: &str,
        item_id: &str,
        files: &[StagedFile],
    ) -> AppResult<()> {
        service::attach_in(conn, kind, owner_id, item_id, files).map(|_| ())
    }

    fn remove(
        &self,
        conn: &Connection,
        kind: &str,
        owner_id: &str,
        attachment_ids: &[String],
    ) -> AppResult<()> {
        service::remove_in(conn, kind, owner_id, attachment_ids)
    }

    fn restore(&self, conn: &Connection, attachment_id: &str) -> AppResult<()> {
        service::restore_in(conn, attachment_id).map(|_| ())
    }

    fn live_count(&self, conn: &Connection, kind: &str, owner_id: &str) -> AppResult<u32> {
        crate::row::live_count(conn, kind, owner_id)
    }

    fn free_stamp(
        &self,
        conn: &Connection,
        kind: &str,
        owner_ids: &[String],
        stamp: i64,
    ) -> AppResult<i64> {
        service::free_stamp(conn, kind, owner_ids, stamp)
    }

    fn delete_owned(
        &self,
        conn: &Connection,
        kind: &str,
        owner_ids: &[String],
        stamp: i64,
    ) -> AppResult<()> {
        service::delete_owned(conn, kind, owner_ids, stamp)
    }

    fn restore_owned(
        &self,
        conn: &Connection,
        kind: &str,
        owner_ids: &[String],
        stamp: i64,
        now: i64,
    ) -> AppResult<()> {
        service::restore_owned(conn, kind, owner_ids, stamp, now)
    }

    fn owners_matching(
        &self,
        conn: &Connection,
        kind: &str,
        matching: &str,
    ) -> AppResult<Vec<(String, String)>> {
        service::owners_matching(conn, kind, matching)
    }

    fn names(&self, conn: &Connection, kind: &str, owner_id: &str) -> AppResult<Vec<AttachedName>> {
        service::names(conn, kind, owner_id)
    }
}
