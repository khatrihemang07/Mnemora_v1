//! The AI Module: Conversations, their entries and the Runs that answer questions. Read-only: it
//! never changes Journal or Task data. The loop and the Provider contract live in
//! `mnemora-harness` (ADR 0018); storage follows ADR 0019.

#![forbid(unsafe_code)]

mod activity;
mod conversations;
mod error;
mod keys;
mod markdown;
mod migrations;
mod origin;
mod prompt;
mod provider;
mod provider_store;
mod reflections;
mod reflections_backlog;
mod reflections_cascade;
mod reflections_dates;
mod reflections_engine;
mod reflections_make;
mod reflections_next;
mod reflections_parse;
mod reflections_period;
mod reflections_plan;
mod reflections_prompt;
mod reflections_proposal;
mod reflections_runtime;
mod reflections_store;
mod reflections_tool;
mod run;
mod running;
mod saved;
mod saved_store;
mod service;
mod steering;
mod store;
mod sync;
mod sync_apply;
mod title;
mod tools;
mod types;
mod unresolved;

use mnemora_core::activity::Describer;
use mnemora_core::db::Connection;
use mnemora_core::error::AppResult;
use mnemora_core::module::Module;
use mnemora_core::settings::{SettingsRegistry, validate};
use mnemora_core::syncable::{Applied, RemoteChange, SyncEntity};
use rusqlite_migration::Migrations;
use serde_json::json;

pub use conversations::{
    PAGE_MAX, delete as delete_conversation, list as list_conversations,
    markdown as conversation_markdown, question_text, rename as rename_conversation,
    restore as restore_conversation, set_leaf, show_branch,
};
pub use error::AiError;
pub use keys::KeyStore;
pub use mnemora_providers::WrapperProvider;
pub use origin::Origin;
pub use prompt::{INTENT_PARAGRAPH, NUDGE, PERIOD_PARAGRAPH};
pub use provider::{
    ConnectionTest, KeyState, ModelList, ModelUsage, ModelUse, NewProvider, ProviderKind,
    ProviderRecord, ProviderUpdate, ProviderView, build,
};
pub use reflections::{
    dismiss as dismiss_next, get_handled as get_reflection, handle as handle_next,
    handled_keys as handled_next_keys, handled_of as handled_next,
    is_dismissed as is_next_dismissed, latest_day_before as latest_day_reflection_before,
    latest_next as latest_reflection_next, next_key, next_open,
    normalise_key as normalise_next_key, reflection_id, undismiss as undismiss_next,
    upsert as upsert_reflection, with_handled as reflection_with_handled,
};
pub use reflections_backlog::{
    add as backlog_add, clear as backlog_clear, list as backlog_list, mark as backlog_mark,
    may_run as backlog_may_run, next_waiting as backlog_next, pause as backlog_pause,
    recover as backlog_recover, remove as backlog_remove, resume as backlog_resume,
    stop as backlog_stop,
};
pub use reflections_cascade::plan_for as cascade_plan;
pub use reflections_engine::{
    due_now as reflections_due, record_dates as reflection_dates, stale_among as stale_reflections,
};
pub use reflections_make::{
    Calendar, Failed, Made, make as make_reflection, make_so_far as make_reflection_so_far,
};
pub use reflections_period::{Period, WeekStart, last_finished_day, next_finish};
pub use reflections_prompt::RULES as REFLECTION_RULES;
pub use reflections_proposal::sound as proposal_is_sound;
pub use reflections_runtime::{
    BacklogStatus, Retry, Trouble, backlog_status, cut_over_wait, run_total, sleep_for, trouble,
    unreachable as provider_unreachable,
};
pub use reflections_store::Did as HandledDid;
pub use reflections_store::{any as any_reflections, last_made as reflections_last_made};
pub use reflections_tool::{NAME as REFLECTIONS_TOOL, ReflectionsTool};
pub use run::{Ask, Choice, Handles, Toolset, begin, execute, failure_message};
pub use saved::{
    create as create_saved, delete as delete_saved, list as list_saved, reorder as reorder_saved,
    restore as restore_saved, update as update_saved,
};
pub use service::{
    Prepared, clear_key, connection_test, create as create_provider, delete as delete_provider,
    list as list_providers, matching_models, prepare_run, reachable, set_key,
    update as update_provider, usage as model_usage,
};
pub use steering::{QueuedNote, Steering};
pub use title::{TITLE_CHARS, title_of, validate_local, validate_question};
pub use tools::{LIMIT_REACHED, UNSEEN_CITATION, WRITE_CAP, cited_ids};
pub use types::{
    Backlog, BacklogItem, BacklogState, CallRecord, ChangeMade, ConversationPage,
    ConversationSummary, ConversationView, EntryKind, EntryPayload, EntryView, Handled,
    HandledAction, HandledTarget, LocalContext, NewReflection, NextItem, NextKind, PeriodRef,
    Proposal, ProposedTask, Reflection, ReflectionDates, ReflectionKind, ReflectionNext, RunEvent,
    RunOutcome, SavedQuestion, Source, TargetKind, TaskChange,
};

/// Module id: the migration namespace.
pub const MODULE_ID: &str = "ai";

/// The key of the Preference "Let the AI change Journal and Tasks" (`ai.allow_changes`).
pub const ALLOW_CHANGES_KEY: &str = "allow_changes";

/// Whether the person lets the AI change Entries and Tasks: the Preference, on until turned off.
pub fn may_change(conn: &Connection) -> AppResult<bool> {
    Ok(
        mnemora_core::settings::stored(conn, MODULE_ID, ALLOW_CHANGES_KEY)?
            .and_then(|value| value.as_bool())
            .unwrap_or(true),
    )
}

/// The AI Module. Off until the person turns it on (`default_enabled`).
pub struct AiModule;

impl Module for AiModule {
    fn id(&self) -> &'static str {
        MODULE_ID
    }

    fn default_enabled(&self) -> bool {
        false
    }

    fn migrations(&self) -> Migrations<'static> {
        migrations::all()
    }

    fn register_settings(&self, reg: &mut SettingsRegistry) {
        // "Let the AI change Journal and Tasks": a synced Preference (ADR 0005), on by default. Off
        // means a Run is not offered the Tools that create, update or delete (ADR 0028).
        reg.register(
            MODULE_ID,
            ALLOW_CHANGES_KEY,
            json!(true),
            validate::boolean(),
        );
    }

    /// Conversations, their entries, Saved questions, Reflections and Next dismissals (ADR 0019). Providers, keys, usage and the
    /// visible Branch are never listed: they stay on the device.
    fn sync_entities(&self) -> &'static [SyncEntity] {
        &[
            sync::CONVERSATION_SCHEMA,
            sync::ENTRY_SCHEMA,
            sync::SAVED_SCHEMA,
            sync::REFLECTION_SCHEMA,
            sync::DISMISSAL_SCHEMA,
        ]
    }

    fn apply_remote(&self, conn: &Connection, change: &RemoteChange<'_>) -> AppResult<Applied> {
        sync_apply::apply(conn, change)
    }

    fn backfill_log(&self, conn: &Connection, _settings: &SettingsRegistry) -> AppResult<()> {
        sync::backfill(conn)
    }

    fn activity(&self) -> Option<Box<dyn Describer>> {
        Some(Box::new(activity::AiActivity))
    }
}

/// Fails with "not found" unless the Conversation exists and is not deleted.
pub fn ensure_conversation(conn: &Connection, id: &str) -> AppResult<()> {
    store::live_conversation(conn, id)?
        .map(|_| ())
        .ok_or_else(|| AiError::NotFound.into())
}

/// A Conversation with the entries of the Branch it shows on this device, oldest first, and each
/// question's place among its siblings. The other Branches are not loaded. `running` says whether
/// a Run is answering in it.
pub fn conversation(conn: &Connection, id: &str, running: bool) -> AppResult<ConversationView> {
    let header = store::live_conversation(conn, id)?.ok_or(AiError::NotFound)?;
    let mut entries = match store::visible(conn, id)? {
        Some(leaf) => store::branch_entries(conn, &leaf)?,
        None => Vec::new(),
    };
    let places = store::question_places(conn, id)?;
    for entry in &mut entries {
        if let Some((index, count)) = places.get(&entry.id) {
            entry.sibling_index = *index;
            entry.sibling_count = *count;
        }
    }
    Ok(ConversationView {
        id: id.to_owned(),
        title: header.title,
        created_at: header.created_at,
        updated_at: header.updated_at,
        provider_id: header.provider_id,
        provider_name: header.provider_name,
        model: header.model,
        running,
        queued: Vec::new(),
        entries,
    })
}
