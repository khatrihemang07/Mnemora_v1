//! The Attachments Module: files on Comments, Entries and Task notes, kept once by the hash of
//! their bytes (ADR 0030).
//!
//! This is a crate of its own, not part of core, because Attachments are shared by two Modules
//! (Todo's Comments and Task notes, the Journal's Entries) and Modules never import each other:
//! both reach it through `mnemora_core::attach`, whose hooks this Module registers when it is
//! built. It owns the file store, the Attachment row and its sync, Activity and Undo, and the
//! clean-up of files nothing refers to.

#![forbid(unsafe_code)]

mod activity;
mod availability;
mod blobs;
mod error;
pub mod gc;
mod hooks;
mod migrations;
mod mime;
pub mod open;
pub mod protocol;
mod row;
mod service;
mod store;
mod sync;
#[cfg(test)]
mod tests;
mod thumb;
mod undo;

use mnemora_core::activity::{Lender, Reverter};
use mnemora_core::blobs::BlobStore;
use mnemora_core::db::migrate::MigrationReport;
use mnemora_core::device::DeviceStore;
use mnemora_core::error::AppResult;
use mnemora_core::module::Module;
use mnemora_core::settings::SettingsRegistry;
use mnemora_core::syncable::{Applied, RemoteChange, SyncEntity};
use mnemora_core::util::now_ms;
use rusqlite::Connection;
use rusqlite_migration::Migrations;

pub use availability::{have, thumbs_wanted, wanted};
pub use error::AttachmentError;
pub use row::Attachment;
pub use service::{Guard, attach_files, get, list, name_of, remove, reorder, restore};
pub use store::{Store, clean_name};

/// Module id: also the migration namespace and the change-log module name.
pub const MODULE_ID: &str = "attachments";

/// The Attachments Module.
pub struct AttachmentsModule;

impl AttachmentsModule {
    /// Builds the Module and registers its hooks, so Todo and the Journal can use Attachments
    /// without importing it.
    pub fn new() -> Self {
        mnemora_core::attach::register(&hooks::Hooks);
        Self
    }
}

impl Default for AttachmentsModule {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for AttachmentsModule {
    fn id(&self) -> &'static str {
        MODULE_ID
    }

    fn migrations(&self) -> Migrations<'static> {
        migrations::all()
    }

    fn register_settings(&self, _reg: &mut SettingsRegistry) {}

    fn sync_entities(&self) -> &'static [SyncEntity] {
        sync::ENTITIES
    }

    fn apply_remote(&self, conn: &Connection, change: &RemoteChange<'_>) -> AppResult<Applied> {
        match change.entity {
            service::ENTITY => sync::apply(conn, change),
            _ => Err(
                AttachmentError::Validation("Attachments does not sync that kind of record").into(),
            ),
        }
    }

    fn blobs(&self, conn: &Connection) -> Option<Box<dyn BlobStore>> {
        Store::beside(conn).map(|store| Box::new(blobs::FileBlobs(store)) as Box<dyn BlobStore>)
    }

    fn activity_lender(&self) -> Option<Box<dyn Lender>> {
        Some(Box::new(activity::AttachmentRows))
    }

    fn reverter(&self) -> Option<Box<dyn Reverter>> {
        Some(Box::new(undo::AttachmentReverter))
    }

    fn backfill_log(&self, conn: &Connection, _settings: &SettingsRegistry) -> AppResult<()> {
        sync::backfill(conn)
    }

    fn on_startup(
        &self,
        conn: &mut Connection,
        _device: &DeviceStore,
        _report: &MigrationReport,
    ) -> AppResult<()> {
        // Frees files nothing has referred to for 30 days. A failure is not the app's: the next
        // start tries again.
        if let Some(store) = Store::beside(conn)
            && let Err(e) = gc::collect(conn, &store, now_ms())
        {
            tracing::warn!(error = %e, "could not free unused attachment files");
        }
        Ok(())
    }
}
