//! Append-only schema migrations for Attachments.

use rusqlite_migration::{M, Migrations};

pub fn all() -> Migrations<'static> {
    Migrations::new(vec![
        // One row per file attached to one owner (ADR 0030). The same bytes attached twice are
        // two rows and one file. `item_id` is the Task or Entry the owner is on, so Activity
        // finds a Comment's files without reading Todo's tables. No foreign keys: rows arrive
        // from other devices in any order, and a row outlives its owner's soft delete.
        M::up(
            "CREATE TABLE attachments(
             id TEXT PRIMARY KEY NOT NULL,
             owner_kind TEXT NOT NULL CHECK (owner_kind IN ('comment', 'entry', 'task_notes')),
             owner_id TEXT NOT NULL,
             item_id TEXT NOT NULL,
             sha256 TEXT NOT NULL,
             name TEXT NOT NULL,
             mime TEXT NOT NULL,
             size INTEGER NOT NULL,
             width INTEGER,
             height INTEGER,
             sort_key TEXT NOT NULL,
             created_at INTEGER NOT NULL,
             updated_at INTEGER NOT NULL,
             deleted_at INTEGER
         ) STRICT;
         CREATE INDEX attachments_owner
             ON attachments(owner_kind, owner_id, sort_key) WHERE deleted_at IS NULL;
         CREATE INDEX attachments_item ON attachments(item_id);
         CREATE INDEX attachments_sha ON attachments(sha256);",
        ),
        // File names are searchable. External content, kept in step by triggers; deleted rows
        // stay indexed (Undo) and queries filter on `deleted_at`. Keyed on the implicit rowid,
        // which VACUUM may renumber: never VACUUM without rebuilding `attachments_fts`.
        M::up(
            "CREATE VIRTUAL TABLE attachments_fts USING fts5(
                 name, content='attachments', content_rowid='rowid',
                 tokenize='unicode61 remove_diacritics 2', prefix='2 3'
             );
             CREATE TRIGGER attachments_fts_insert AFTER INSERT ON attachments BEGIN
                 INSERT INTO attachments_fts(rowid, name) VALUES (new.rowid, new.name);
             END;
             CREATE TRIGGER attachments_fts_delete AFTER DELETE ON attachments BEGIN
                 INSERT INTO attachments_fts(attachments_fts, rowid, name)
                 VALUES ('delete', old.rowid, old.name);
             END;
             CREATE TRIGGER attachments_fts_update AFTER UPDATE OF name ON attachments BEGIN
                 INSERT INTO attachments_fts(attachments_fts, rowid, name)
                 VALUES ('delete', old.rowid, old.name);
                 INSERT INTO attachments_fts(rowid, name) VALUES (new.rowid, new.name);
             END;",
        ),
    ])
}
