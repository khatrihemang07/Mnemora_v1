//! The compile-time contract every Module implements.

use rusqlite::Connection;
use rusqlite_migration::{M, Migrations};
use serde_json::json;

use crate::activity::{Describer, Lender, Reverter};
use crate::blobs::BlobStore;
use crate::db::migrate::MigrationReport;
use crate::device::DeviceStore;
use crate::digest::Digester;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::settings::{SettingsRegistry, validate};
use crate::syncable::{Applied, Holdings, RemoteChange, Settled, SyncEntity};
use crate::tool::Tool;

/// A self-contained area of the app. Registered in one place by the app crate.
/// Modules never import each other; they share only core contracts and the event bus.
pub trait Module: Send + Sync {
    /// Stable id, also the Settings key prefix and the migration namespace.
    fn id(&self) -> &'static str;

    /// Whether the Module is on until the user switches it off (true, the default) or off until
    /// they opt in (Sync). A default-off Module is enabled when listed in the
    /// `core.enabled_optional_modules` Preference; Sync's own switch is a Device setting instead.
    fn default_enabled(&self) -> bool {
        true
    }

    /// This Module's own, independently versioned schema migrations.
    fn migrations(&self) -> Migrations<'static>;

    /// Declares this Module's Settings keys, defaults and validators.
    fn register_settings(&self, reg: &mut SettingsRegistry);

    /// The entities this Module keeps in step between devices, with the class of every field.
    /// None by default: a Module that declares none never syncs. See [`crate::syncable`].
    fn sync_entities(&self) -> &'static [SyncEntity] {
        &[]
    }

    /// Applies field values received from another device to one of this Module's entities,
    /// through its own repository and validation (ADR 0001): creating the entity when it is
    /// new here. Only the values that won the merge are passed. The result is not a new local
    /// change: nothing is recorded in the change log (Sync records the received change itself)
    /// and nothing new is stamped, but the Module's usual caches and indexes are kept in step.
    /// Returns the entity's full state afterwards. Never log the values.
    fn apply_remote(&self, _conn: &Connection, _change: &RemoteChange<'_>) -> AppResult<Applied> {
        Err(AppError::new(
            ErrorCode::Internal,
            "This Module does not take part in Sync",
        ))
    }

    /// Runs right after a remote change was applied and stored, in the same transaction, for
    /// work that must follow the stored record: a rule that decides something by comparing the
    /// change with the rest of the data and records the outcome as ordinary local changes
    /// (Todo's List name clash). Anything recorded here is stamped later than the record it
    /// follows, so it wins over it on every device. Idempotent: running it again after nothing
    /// changed records nothing.
    fn settle_remote(&self, _conn: &Connection, _change: &RemoteChange<'_>) -> AppResult<Settled> {
        Ok(Settled::default())
    }

    /// What this Module holds that a person would count (Entries, Tasks, List names): shown in
    /// the preview before two devices that both have data merge for the first time. Deleted
    /// things are not counted. Nothing by default.
    fn holdings(&self, _conn: &Connection) -> AppResult<Holdings> {
        Ok(Holdings::default())
    }

    /// Read-only Tools this Module offers the AI, so it can answer from the Module's data. None by
    /// default; the AI Module offers them only while this Module is on (ADR 0002 amendment).
    fn tools(&self) -> Vec<Box<dyn Tool>> {
        Vec::new()
    }

    /// How this Module's change-log records read as Activity. None by default: a Module that has
    /// none adds nothing to the Activity page.
    fn activity(&self) -> Option<Box<dyn Describer>> {
        None
    }

    /// How an Undo from Activity puts this Module's items back: which fields, and how they are
    /// written. None by default: a Module that has none has rows without an Undo.
    fn reverter(&self) -> Option<Box<dyn Reverter>> {
        None
    }

    /// How this Module describes a period for the `digest` Tool and the Reflections: its own section
    /// of what it holds now, with the Activity that explains it. None by default. The AI Module
    /// offers the Tool while at least one Module that is on has one (ADR 0002).
    fn digest(&self) -> Option<Box<dyn Digester>> {
        None
    }

    /// For a Module that owns no items but adds rows to other Modules' (Sync's Conflicts and
    /// automatic decisions): how its records read as rows on those items. None by default.
    fn activity_lender(&self) -> Option<Box<dyn Lender>> {
        None
    }

    /// Adds to the change log whatever this Module holds that the log does not (fully) describe:
    /// rows from before the log recorded every entity and field, from an older version or from
    /// an import. Sync sends the log, so it calls this before it first reads it; it must be
    /// deterministic and idempotent (see `changelog::backfill`, which does that per row), and it
    /// changes no row. `settings` is every Module's registered Preferences. Never log content.
    fn backfill_log(&self, _conn: &Connection, _settings: &SettingsRegistry) -> AppResult<()> {
        Ok(())
    }

    /// This Module's files, for Sync to move after the records (ADR 0030), made for the database
    /// `conn` is open on. `None` (the default) when the Module keeps no files, or this database
    /// has nowhere to keep them.
    fn blobs(&self, _conn: &Connection) -> Option<Box<dyn BlobStore>> {
        None
    }

    /// Work to do once per app start, after every Module's migrations ran (housekeeping, or upgrade steps keyed on what `report` says this run applied). No
    /// polling: nothing calls this again. Never log user content.
    fn on_startup(
        &self,
        _conn: &mut Connection,
        _device: &DeviceStore,
        _report: &MigrationReport,
    ) -> AppResult<()> {
        Ok(())
    }
}

/// Core's own Module: the `settings` table and the app-wide preferences.
pub struct CoreModule;

impl Module for CoreModule {
    fn id(&self) -> &'static str {
        "core"
    }

    fn migrations(&self) -> Migrations<'static> {
        Migrations::new(vec![
            M::up(
                "CREATE TABLE settings(
                 module TEXT NOT NULL,
                 key TEXT NOT NULL,
                 value TEXT NOT NULL,
                 updated_at INTEGER NOT NULL,
                 PRIMARY KEY(module, key)
             ) STRICT",
            ),
            // App-wide change log (ADR 0008). The partial unique index is what lets one editing
            // session keep a single record per entity.
            M::up(
                "CREATE TABLE change_log(
                 id TEXT PRIMARY KEY NOT NULL,
                 module TEXT NOT NULL,
                 entity TEXT NOT NULL,
                 entity_id TEXT NOT NULL,
                 op TEXT NOT NULL,
                 session_id TEXT,
                 snapshot TEXT NOT NULL,
                 at INTEGER NOT NULL
             ) STRICT;
             CREATE INDEX change_log_entity ON change_log(entity, entity_id);
             CREATE UNIQUE INDEX change_log_session
                 ON change_log(entity, entity_id, session_id) WHERE session_id IS NOT NULL;",
            ),
            // Sync (ADR 0017): every record knows its origin device, hybrid logical clock
            // (ms + counter) and sequence. `seq` is this database's own append order and also
            // bumps when a session's record is rewritten; `origin_seq` is the sequence at the
            // origin device (equal to `seq` for records made here, kept as received for records
            // from other devices). Existing rows get this device (filled at startup, once the
            // device id is known), the clock `at`/0, and a sequence in (at, insertion) order,
            // which is the order Task History has always shown.
            M::up(
                "ALTER TABLE change_log ADD COLUMN origin_device TEXT NOT NULL DEFAULT '';
             ALTER TABLE change_log ADD COLUMN hlc_ms INTEGER NOT NULL DEFAULT 0;
             ALTER TABLE change_log ADD COLUMN hlc_counter INTEGER NOT NULL DEFAULT 0;
             ALTER TABLE change_log ADD COLUMN seq INTEGER NOT NULL DEFAULT 0;
             ALTER TABLE change_log ADD COLUMN origin_seq INTEGER NOT NULL DEFAULT 0;
             UPDATE change_log SET hlc_ms = at;
             UPDATE change_log SET seq = ordered.n, origin_seq = ordered.n
                 FROM (SELECT id, ROW_NUMBER() OVER (ORDER BY at, rowid) AS n FROM change_log) AS ordered
                 WHERE ordered.id = change_log.id;
             CREATE UNIQUE INDEX change_log_seq ON change_log(seq);
             CREATE UNIQUE INDEX change_log_origin ON change_log(origin_device, origin_seq);
             CREATE INDEX change_log_clock
                 ON change_log(entity, entity_id, hlc_ms, hlc_counter, origin_device, origin_seq);
             CREATE TABLE device_clock(
                 id INTEGER PRIMARY KEY NOT NULL CHECK (id = 1),
                 device_id TEXT NOT NULL,
                 ms INTEGER NOT NULL,
                 counter INTEGER NOT NULL,
                 seq INTEGER NOT NULL
             ) STRICT;
             INSERT INTO device_clock(id, device_id, ms, counter, seq)
                 SELECT 1, '', COALESCE(MAX(hlc_ms), 0), 0, COALESCE(MAX(seq), 0) FROM change_log;",
            ),
            // Sync (ADR 0017): `fields` holds only what a record changed, as `{field: value}`
            // with the origin's values (a received record keeps them as sent, so any device can
            // relay it). Older rows have none, which reads as "every field of the snapshot".
            // The indexes serve the per-entity clock fold and the per-origin stream and vector.
            M::up(
                "ALTER TABLE change_log ADD COLUMN fields TEXT;
             CREATE INDEX change_log_entity_seq ON change_log(entity, seq);
             CREATE INDEX change_log_entity_origin ON change_log(entity, origin_device, origin_seq);",
            ),
            // Holds that keep Sync from replacing text being typed (local, never synced; see
            // `editing`). Cleared at every start.
            M::up(
                "CREATE TABLE editing_sessions(
                 entity TEXT NOT NULL,
                 entity_id TEXT NOT NULL,
                 scope TEXT NOT NULL,
                 touched_at INTEGER NOT NULL,
                 PRIMARY KEY(entity, entity_id, scope)
             ) STRICT;",
            ),
            // Sync (ADR 0017, text merge): `prev` holds, for each field a record changed, the
            // value it replaced on the author's device, as `{field: old value}`. A receiver
            // merges two devices' texts three-way against it. Older rows have none, which
            // means "unknown": their text simply replaces.
            M::up("ALTER TABLE change_log ADD COLUMN prev TEXT;"),
            // Sync (Resolved automatically): a record that deletes keeps what its device held of
            // the other devices' records of that kind of entity, `{device: origin sequence}`,
            // so an edit made without knowing of the delete can be told from one the delete
            // followed. Absent for every other record and for deletes made before this.
            M::up("ALTER TABLE change_log ADD COLUMN seen TEXT;"),
            // Activity marks (ADR 0021): `source` (NULL: typed in the app; `widget`,
            // `quick_add`, `automatic`), the record an undo reverses (`undo_device`,
            // `undo_seq`: the other record's origin device and sequence), `existed_at` (a
            // back-filled create: the item's real created date, UTC ms) and `backfilled`.
            //
            // Back-fill heuristic for rows written before the columns existed. A back-fill
            // writes `session_id IS NULL` creates stamped at the row's last change, so a
            // `create` whose `at` is more than 60 s after the `created_at` in its snapshot (every
            // entity keeps one: Task, List, Comment, Entry, Conversation, AI entry, Saved
            // question) is taken for a back-filled one; a typed one is stamped within moments
            // of its creation. Its `existed_at` is that `created_at`. The back-fill `update`s
            // of the same run are not identifiable exactly; an `update` with no session whose
            // `at` equals that entity's back-filled create `at` (one run stamps all of an
            // entity's records at once) is marked `backfilled` too. A create with no readable
            // `created_at` (Preferences) is left alone.
            M::up(
                "ALTER TABLE change_log ADD COLUMN source TEXT;
             ALTER TABLE change_log ADD COLUMN undo_device TEXT;
             ALTER TABLE change_log ADD COLUMN undo_seq INTEGER;
             ALTER TABLE change_log ADD COLUMN existed_at INTEGER;
             ALTER TABLE change_log ADD COLUMN backfilled INTEGER NOT NULL DEFAULT 0;
             UPDATE change_log
                SET backfilled = 1, existed_at = json_extract(snapshot, '$.created_at')
              WHERE op = 'create' AND session_id IS NULL
                AND json_type(snapshot, '$.created_at') = 'integer'
                AND at - json_extract(snapshot, '$.created_at') > 60000;
             UPDATE change_log SET backfilled = 1
              WHERE op = 'update' AND session_id IS NULL AND EXISTS (
                SELECT 1 FROM change_log c
                 WHERE c.entity = change_log.entity AND c.entity_id = change_log.entity_id
                   AND c.op = 'create' AND c.backfilled = 1 AND c.at = change_log.at);
             CREATE INDEX change_log_when
                ON change_log(COALESCE(existed_at, at), hlc_ms, hlc_counter);
             CREATE INDEX change_log_undo ON change_log(undo_device, undo_seq)
                WHERE undo_device IS NOT NULL;",
            ),
        ])
    }

    fn on_startup(
        &self,
        conn: &mut Connection,
        device: &DeviceStore,
        _report: &MigrationReport,
    ) -> AppResult<()> {
        // First: every later write is stamped with this device.
        crate::hlc::set_device_id(conn, &device.device_id())?;
        // No editor survives a restart: nothing is held back any more.
        crate::editing::clear(conn)?;
        crate::settings::move_look_and_feel_to_device(conn, device)?;
        crate::settings::adopt_journal_settings(conn, device)
    }

    fn sync_entities(&self) -> &'static [SyncEntity] {
        crate::settings::sync::ENTITIES
    }

    fn backfill_log(&self, conn: &Connection, settings: &SettingsRegistry) -> AppResult<()> {
        crate::settings::sync::backfill(conn, settings)
    }

    fn activity(&self) -> Option<Box<dyn Describer>> {
        Some(Box::new(crate::settings::activity::SettingsActivity))
    }

    fn apply_remote(&self, conn: &Connection, change: &RemoteChange<'_>) -> AppResult<Applied> {
        match change.entity {
            crate::settings::ENTITY => crate::settings::sync::apply(conn, change),
            _ => Err(AppError::new(
                ErrorCode::Internal,
                "Core does not sync that kind of record",
            )),
        }
    }

    fn register_settings(&self, reg: &mut SettingsRegistry) {
        let m = self.id();
        reg.register_device(
            m,
            "theme",
            json!("system"),
            validate::one_of(&["system", "light", "dark", "oled"]),
        );
        reg.register_device(
            m,
            "density",
            json!("comfortable"),
            validate::one_of(&["comfortable", "compact"]),
        );
        reg.register_device(
            m,
            "text_size",
            json!("m"),
            validate::one_of(&["s", "m", "l"]),
        );
        reg.register_device(
            m,
            "font",
            json!("serif"),
            validate::one_of(&["serif", "sans"]),
        );
        reg.register_device(
            m,
            "page_width",
            json!("default"),
            validate::one_of(&["narrow", "default", "wide"]),
        );
        reg.register_device(m, "reduce_motion", json!(false), validate::boolean());
        // Empty means "use the OS first name".
        reg.register(m, "display_name", json!(""), validate::text(60));
        reg.register(
            m,
            "time_format",
            json!("12h"),
            validate::one_of(&["24h", "12h"]),
        );
        reg.register(
            m,
            "date_format",
            json!("long"),
            validate::one_of(&["long", "short", "iso"]),
        );
        reg.register(
            m,
            "week_start",
            json!("mon"),
            validate::one_of(&["mon", "sun"]),
        );
        // New installs get Home + Journal + Todo; a saved choice always wins over this default.
        // An install that never saved its tabs gets Todo appended by this default alone; one that
        // did (the Journal pins ["home"] for those that never chose) keeps what it has.
        reg.register_device(
            m,
            "phone_tabs",
            json!(["home", "journal", "todo"]),
            validate::string_list(4),
        );
        // Set when the tabs are saved from Settings: a saved value without it was only ever
        // pinned by an upgrade, so a Module arriving later may still add its tab.
        reg.register_device(m, "phone_tabs_edited", json!(false), validate::boolean());
        // The Activity page's filters (JSON text) and whether its first-open explainer was
        // dismissed: per device, like the page's other looks (#116).
        reg.register_device(m, "activity_filters", json!(""), validate::text(4000));
        reg.register_device(
            m,
            "activity_explainer_seen",
            json!(false),
            validate::boolean(),
        );
        // Ids of Modules switched off. A list of the exceptions, so a new Module is on by default.
        reg.register(m, "disabled_modules", json!([]), validate::string_list(64));
        // Ids of default-off Modules the user opted into. Enabled = (default on and not in
        // `disabled_modules`) or (default off and listed here).
        reg.register(
            m,
            "enabled_optional_modules",
            json!([]),
            validate::string_list(64),
        );
    }
}
