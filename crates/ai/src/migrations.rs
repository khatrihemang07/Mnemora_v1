//! Append-only schema migrations for the AI Module.

use rusqlite_migration::{M, Migrations};

#[allow(clippy::too_many_lines)] // the append-only list of migrations
pub fn all() -> Migrations<'static> {
    Migrations::new(vec![
        M::up(
            // Entries are insert-only (ADR 0019): the tree is never edited, so there is no updated_at
            // and no deleted_at on them. Conversations are soft-deleted and may be renamed.
            "CREATE TABLE ai_conversations(
                 id TEXT PRIMARY KEY NOT NULL,
                 title TEXT NOT NULL,
                 created_at INTEGER NOT NULL,
                 updated_at INTEGER NOT NULL,
                 deleted_at INTEGER
             ) STRICT;
             CREATE TABLE ai_entries(
                 id TEXT PRIMARY KEY NOT NULL,
                 conversation_id TEXT NOT NULL REFERENCES ai_conversations(id),
                 parent_id TEXT REFERENCES ai_entries(id),
                 kind TEXT NOT NULL,
                 payload TEXT NOT NULL,
                 created_at INTEGER NOT NULL
             ) STRICT;
             CREATE INDEX ai_entries_conversation ON ai_entries(conversation_id, created_at);",
        ),
        M::up(
            // Providers and their usage are per device and never synced (the spec), so they stay
            // out of the sync registry. Keys are not here at all: they live in an owner-only file.
            "CREATE TABLE ai_providers(
                 id TEXT PRIMARY KEY NOT NULL,
                 name TEXT NOT NULL,
                 kind TEXT NOT NULL,
                 address TEXT NOT NULL,
                 created_at INTEGER NOT NULL,
                 updated_at INTEGER NOT NULL,
                 deleted_at INTEGER
             ) STRICT;
             CREATE TABLE ai_model_usage(
                 provider_id TEXT NOT NULL REFERENCES ai_providers(id),
                 model TEXT NOT NULL,
                 uses INTEGER NOT NULL,
                 last_used_at INTEGER NOT NULL,
                 PRIMARY KEY(provider_id, model)
             ) STRICT;
             ALTER TABLE ai_conversations ADD COLUMN provider_id TEXT;
             ALTER TABLE ai_conversations ADD COLUMN provider_name TEXT;
             ALTER TABLE ai_conversations ADD COLUMN model TEXT;",
        ),
        M::up(
            // Saved questions keep their manual order as a fractional-index key (ADR 0012), and are
            // soft-deleted so that Undo can bring one back where it was.
            "CREATE TABLE ai_saved_questions(
                 id TEXT PRIMARY KEY NOT NULL,
                 text TEXT NOT NULL,
                 sort_key TEXT NOT NULL,
                 created_at INTEGER NOT NULL,
                 updated_at INTEGER NOT NULL,
                 deleted_at INTEGER
             ) STRICT;
             CREATE INDEX ai_saved_questions_order ON ai_saved_questions(sort_key);",
        ),
        M::up("ALTER TABLE ai_providers ADD COLUMN allow_paid INTEGER NOT NULL DEFAULT 0;"),
        // The entry each Conversation shows on this device. It is device-local (the spec): never
        // synced, so it has no change-log row and no sync entity. Missing means the newest entry.
        M::up(
            "CREATE TABLE ai_visible_branches(
                 conversation_id TEXT PRIMARY KEY NOT NULL REFERENCES ai_conversations(id),
                 entry_id TEXT NOT NULL REFERENCES ai_entries(id),
                 updated_at INTEGER NOT NULL
             ) STRICT;",
        ),
        // Sync (ADR 0017, ADR 0019): a data version of its own, so a build that predates the AI
        // records pauses against this one. The index serves the walks up a Branch and the
        // parent lookups that a synced entry makes.
        M::up("CREATE INDEX ai_entries_parent ON ai_entries(parent_id);"),
        // Reflections (spec #143): one row per (kind, start date), so the id is derived from them and
        // two devices that make the same period meet in one row. `next` and `sources` are JSON.
        // There is no delete: a Reflection is only ever made again. Dismissed Next items are keyed by
        // a stable key (not by Reflection), so a Reflection made again keeps them; `deleted_at` is
        // the person taking a dismissal back.
        M::up(
            "CREATE TABLE ai_reflections(
                 id TEXT PRIMARY KEY NOT NULL,
                 kind TEXT NOT NULL CHECK(kind IN ('day', 'week', 'month')),
                 start_date TEXT NOT NULL,
                 end_date TEXT NOT NULL,
                 verdict TEXT NOT NULL,
                 body TEXT NOT NULL,
                 next TEXT NOT NULL,
                 sources TEXT NOT NULL,
                 made_at INTEGER NOT NULL,
                 provider_name TEXT NOT NULL,
                 model TEXT NOT NULL,
                 made_from INTEGER,
                 updated_at INTEGER NOT NULL,
                 UNIQUE(kind, start_date)
             ) STRICT;
             CREATE TABLE ai_next_dismissals(
                 id TEXT PRIMARY KEY NOT NULL,
                 key TEXT NOT NULL,
                 dismissed_on TEXT NOT NULL,
                 dismissed_at INTEGER NOT NULL,
                 updated_at INTEGER NOT NULL,
                 deleted_at INTEGER
             ) STRICT;",
        ),
        // What this device read when it made each Reflection: how far its change log went (local
        // sequence). Device-local on purpose, not synced: a sequence means something only on the
        // device that counted it. A mark counts only while `made_at` is the Reflection's own, so a
        // Reflection another device made again leaves it behind and staleness falls back to times.
        M::up(
            "CREATE TABLE ai_reflection_reads(
                 kind TEXT NOT NULL,
                 start_date TEXT NOT NULL,
                 made_at INTEGER NOT NULL,
                 read_seq INTEGER NOT NULL,
                 PRIMARY KEY(kind, start_date)
             ) STRICT;",
        ),
        // The Backlog of older Reflections to make (ADR 0027): per device and never synced, like
        // the marks above, so it has no change-log row and no sync entity. One row per period
        // queued (done is removal); the single settings row holds whether the person paused it and
        // why it stopped by itself.
        M::up(
            "CREATE TABLE ai_reflection_backlog(
                 kind TEXT NOT NULL CHECK(kind IN ('day', 'week', 'month')),
                 start_date TEXT NOT NULL,
                 end_date TEXT NOT NULL,
                 state TEXT NOT NULL CHECK(state IN ('waiting', 'making', 'failed')),
                 reason TEXT,
                 added_at INTEGER NOT NULL,
                 PRIMARY KEY(kind, start_date)
             ) STRICT;
             CREATE TABLE ai_reflection_backlog_state(
                 id INTEGER PRIMARY KEY NOT NULL CHECK(id = 1),
                 paused INTEGER NOT NULL,
                 stopped TEXT
             ) STRICT;
             INSERT INTO ai_reflection_backlog_state(id, paused, stopped) VALUES(1, 0, NULL);",
        ),
        // What the person did with a Next item (spec, "Handled"): a dismissal row that also says
        // what was done (`action`) and what it made or points at (`target_kind`, `target_id`).
        // A plain dismissal has no action. The columns are in the dismissal's sync group, so
        // dismissing, handling and taking back are one latest-wins action across devices. Adding
        // columns bumps this Module's data version, so a build without them pauses against this
        // one instead of dropping what was done.
        M::up(
            "ALTER TABLE ai_next_dismissals ADD COLUMN action TEXT;
             ALTER TABLE ai_next_dismissals ADD COLUMN target_kind TEXT;
             ALTER TABLE ai_next_dismissals ADD COLUMN target_id TEXT;",
        ),
        // A short detail of what was done (the new Due date) and every target as JSON (a split
        // makes several Tasks); `target_kind`/`target_id` keep the first for builds that read
        // only one. Same sync group and same data-version rule as the columns above (ADR 0003).
        M::up(
            "ALTER TABLE ai_next_dismissals ADD COLUMN detail TEXT;
             ALTER TABLE ai_next_dismissals ADD COLUMN targets TEXT;",
        ),
    ])
}
