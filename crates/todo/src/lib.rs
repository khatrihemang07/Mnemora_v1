//! The Todo Module: Tasks in Lists, with Comments. Rules and storage live here; the app crate
//! only exposes them as commands.

#![forbid(unsafe_code)]

mod activity;
mod arrange;
mod attachments;
mod backfill;
mod capture;
mod comment;
mod comment_repo;
mod comment_service;
mod comment_sync;
mod digest;
mod error;
mod history;
mod list;
mod list_repo;
mod list_service;
mod list_sync;
mod markdown;
mod migrations;
mod parse;
mod quick_add;
mod recurrence;
mod reorder;
mod repeat;
mod repo;
mod schedule;
mod search;
mod search_repo;
mod service;
mod sheet;
mod sheet_actions;
mod sheet_edit;
#[cfg(test)]
mod sheet_fixture_tests;
mod sheet_text;
mod steps;
mod subtask;
mod sync;
mod task;
mod task_service;
mod tools;
mod tree;
mod undo;
mod upgrade;
mod when;
mod when_sheet;
mod when_sheet_rules;
mod widget;
mod widget_text;
mod write_tools;

use mnemora_core::activity::{Describer, Reverter};
use mnemora_core::db::migrate::MigrationReport;
use mnemora_core::device::DeviceStore;
use mnemora_core::digest::Digester;
use mnemora_core::error::AppResult;
use mnemora_core::module::Module;
use mnemora_core::settings::{SettingsRegistry, validate};
use mnemora_core::syncable::{Applied, Holdings, RemoteChange, Settled, SyncEntity};
use mnemora_core::tool::Tool;
use rusqlite::Connection;
use rusqlite_migration::Migrations;
use serde_json::json;

pub use arrange::{
    DoneInLists, DueBucket, GroupBy, GroupKey, ListSort, TaskGroup, TaskSort, ViewPrefs,
};
pub use attachments::change_notes_files;
pub use capture::{QuickEdit, parse_text, quick_edit};
pub use comment::{Comment, CommentOnDay, MAX_COMMENT_CHARS};
pub use comment_service::{
    add_comment, add_comment_with, comment_is_blank, comments, comments_written_between,
    delete_comment, edit_comment, edit_comment_with, restore_comment,
};
pub use error::TodoError;
pub use list::{
    AllView, DeleteChoice, ListDeletion, ListDone, ListEntry, ListView, MAX_LIST_NAME_CHARS,
    SidebarView, TodoList,
};
pub use list_service::{
    all, create_list, delete_list, inbox_done, list_view, rename_list, restore_list,
    set_list_emoji, set_list_group, set_list_sort, sidebar,
};
pub use markdown::{Block, Inline, ListItem, TaskMark, parse_blocks, parse_inline};
pub use parse::{ParseAlternative, ParseRequest, ParseSpan, Parsed, TextRange};
pub use quick_add::{
    Added, Base, CaptureContext, Chip, Fields, Hand, Marked, Place, QuickRequest, Reading,
    add_quick, capture_context, read_quick, resolve_fields,
};
pub use recurrence::{MAX_EVERY, RepeatRule};
pub use reorder::{reorder_list, reorder_task};
pub use repeat::{Completion, DoneDay, DoneView, done, skip_task};
pub use schedule::{
    DayCount, DueChange, Reschedule, Rescheduled, TodayView, TodoCounts, UpcomingView, counts,
    day_counts, move_overdue, rescheduled_message, restore_when, set_when, today, upcoming,
};
pub use search::{SnippetSource, TaskHit, TaskSearchResults, search};
pub use service::{complete_task, create_task, inbox, move_task, reopen_task};
pub use sheet::{Sheet, SheetContext, SheetFile, arrives_text, file_size_text, sheet};
pub use sheet_actions::{
    HoldScope, Outcome as SheetOutcome, SheetWrite, complete_steps, sheet_write,
};
pub use sheet_edit::{Draft, EditReading, read_edit};
pub use steps::{open_steps, tick_all_steps};
pub use subtask::{
    TreeCounts, children, reopen_cascade, reparent_task, set_collapsed, tree_counts,
};
pub use task::{InboxDone, InboxView, MAX_TITLE_CHARS, NewTaskDetails, Task, TaskState};
pub use task_service::{
    add_checklist_step, delete_task, list_named, reschedule_to, restore_task, set_priority,
    set_task_state, task, update_task, wont_do,
};
pub use when::{LocalNow, NewWhen};
pub use when_sheet::{Pick, SheetModel, SheetRequest, TimeSheet, when_sheet, when_times};
pub use widget::{
    EmptyState, Tone, WidgetDate, WidgetGroup, WidgetList, WidgetLists, WidgetRow, WidgetRowList,
    WidgetSnapshot, WidgetView, lists as widget_lists, settings_affect_widget, snapshot,
};
pub use widget_text::plain_title;

/// The Todo Module.
pub struct TodoModule;

/// Module id: also the migration namespace and the change-log module name.
pub const MODULE_ID: &str = "todo";

impl Module for TodoModule {
    fn id(&self) -> &'static str {
        MODULE_ID
    }

    fn migrations(&self) -> Migrations<'static> {
        migrations::all()
    }

    fn register_settings(&self, reg: &mut SettingsRegistry) {
        // "Recognise dates in titles": turns the capture box's reading of typed text off.
        reg.register(MODULE_ID, "parse_dates", json!(true), validate::boolean());
        // How each view groups and sorts, and what Done Tasks do in a List. The first value of
        // each is the default.
        for (key, allowed) in [
            arrange::GROUP_TODAY,
            arrange::GROUP_UPCOMING,
            arrange::GROUP_INBOX,
            arrange::GROUP_ALL,
            arrange::INBOX_SORT,
            arrange::LISTS_SORT,
            arrange::DONE_IN_LISTS,
        ] {
            reg.register(MODULE_ID, key, json!(allowed[0]), validate::one_of(allowed));
        }
    }

    fn sync_entities(&self) -> &'static [SyncEntity] {
        sync::ENTITIES
    }

    fn tools(&self) -> Vec<Box<dyn Tool>> {
        tools::all()
    }

    fn activity(&self) -> Option<Box<dyn Describer>> {
        Some(Box::new(activity::TodoActivity))
    }

    fn reverter(&self) -> Option<Box<dyn Reverter>> {
        Some(Box::new(undo::TodoReverter))
    }

    fn digest(&self) -> Option<Box<dyn Digester>> {
        Some(Box::new(digest::TodoDigest))
    }

    fn holdings(&self, conn: &Connection) -> AppResult<Holdings> {
        let tasks: u32 = conn.query_row(
            "SELECT COUNT(*) FROM todo_tasks WHERE deleted_at IS NULL",
            [],
            |r| r.get(0),
        )?;
        let mut names = conn.prepare("SELECT name FROM todo_lists WHERE deleted_at IS NULL")?;
        let lists = names
            .query_map([], |r| r.get(0))?
            .collect::<Result<Vec<String>, _>>()?;
        Ok(Holdings {
            entries: 0,
            tasks,
            lists,
        })
    }

    fn backfill_log(&self, conn: &Connection, _settings: &SettingsRegistry) -> AppResult<()> {
        backfill::run(conn)
    }

    fn apply_remote(&self, conn: &Connection, change: &RemoteChange<'_>) -> AppResult<Applied> {
        match change.entity {
            service::ENTITY => sync::apply(conn, change),
            list_service::ENTITY => list_sync::apply(conn, change),
            comment_service::ENTITY => comment_sync::apply(conn, change),
            _ => Err(TodoError::Validation("Todo does not sync that kind of record").into()),
        }
    }

    fn settle_remote(&self, conn: &Connection, change: &RemoteChange<'_>) -> AppResult<Settled> {
        match change.entity {
            service::ENTITY => sync::settle(conn, change),
            list_service::ENTITY => list_sync::settle(conn, change),
            _ => Ok(Settled::default()),
        }
    }

    fn on_startup(
        &self,
        conn: &mut Connection,
        device: &DeviceStore,
        report: &MigrationReport,
    ) -> AppResult<()> {
        upgrade::append_todo_tab(conn, device, report)?;
        Ok(())
    }
}
