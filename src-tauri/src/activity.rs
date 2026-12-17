//! Activity commands. Thin: reading, netting, filtering and grouping the log is
//! `mnemora_core::activity`; this file hands it the app's state.

use mnemora_core::activity::options::{ActivityOptions, options};
use mnemora_core::activity::summary::today_sentence;
use mnemora_core::activity::view::{
    ActivityDayCount, ActivityQuery, ActivityTimeline, PageRequest, day_counts, timeline,
};
use mnemora_core::activity::{Activity, Devices, ItemRef, UndoResult, UndoneRecord};
use mnemora_core::changelog::RecordRef;
use mnemora_core::db::Connection;
use mnemora_core::error::AppResult;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

use crate::state::{AppState, lock};

/// Activity over every Module's describer, switched-off Modules included (ADR 0021).
pub(crate) fn engine(modules: &[Box<dyn mnemora_core::module::Module>]) -> Activity {
    Activity::of_modules(modules)
}

/// This device and the paired ones, as `(id, name)`.
fn peers(conn: &Connection) -> AppResult<Vec<(String, String)>> {
    Ok(mnemora_sync::list_peers(conn)?
        .into_iter()
        .map(|peer| (peer.id, peer.name))
        .collect())
}

/// Names for this device and the paired ones.
pub(crate) fn device_names(conn: &Connection, my_name: &str) -> AppResult<Devices> {
    Ok(Devices::of(
        &mnemora_core::hlc::device_id(conn)?,
        my_name,
        &peers(conn)?,
    ))
}

fn my_name(state: &AppState) -> String {
    state
        .device
        .get()
        .sync
        .name
        .unwrap_or_else(mnemora_sync::default_device_name)
}

/// One page of `query` after `cursor`, in days of `zone`.
fn read_page(
    state: &AppState,
    query: &ActivityQuery,
    cursor: Option<&str>,
    limit: u32,
    zone: &str,
) -> AppResult<ActivityTimeline> {
    let q = query.to_query(zone)?;
    let activity = engine(&state.modules);
    let conn = lock(&state.db);
    let devices = device_names(&conn, &my_name(state))?;
    timeline(
        &activity,
        &conn,
        &devices,
        &state.device.device_id(),
        PageRequest {
            query: &q,
            cursor,
            limit,
            zone,
        },
    )
}

/// A page of Activity, newest first, in days of the client's `zone`. `cursor` is the previous
/// page's `next`; `limit` is how many rows (at most 200).
#[tauri::command]
#[specta::specta]
pub fn activity_page(
    state: State<'_, AppState>,
    query: ActivityQuery,
    cursor: Option<String>,
    limit: u32,
    zone: String,
) -> AppResult<ActivityTimeline> {
    read_page(&state, &query, cursor.as_deref(), limit, &zone)
}

/// The days of `query`'s range (its `from` and `to`, in days of `zone`) that have Activity, oldest
/// first, with how many rows each: the calendar's dots. The page's own filters apply.
#[tauri::command]
#[specta::specta]
pub fn activity_days(
    state: State<'_, AppState>,
    query: ActivityQuery,
    zone: String,
) -> AppResult<Vec<ActivityDayCount>> {
    let q = query.to_query(&zone)?;
    let activity = engine(&state.modules);
    let conn = lock(&state.db);
    day_counts(&activity, &conn, &q, &zone)
}

/// One Task's or Entry's History: every row of the item, newest first, in days of the client's
/// `zone`. Hidden kinds (reorders) stay out, as they did from the Task sheet's History. An item
/// that does not exist has no rows. `cursor` is the previous page's `next`; `limit` is at most 200.
#[tauri::command]
#[specta::specta]
pub fn activity_item(
    state: State<'_, AppState>,
    item: ItemRef,
    cursor: Option<String>,
    limit: u32,
    zone: String,
) -> AppResult<ActivityTimeline> {
    let query = ActivityQuery {
        item: Some(item),
        ..ActivityQuery::default()
    };
    read_page(&state, &query, cursor.as_deref(), limit, &zone)
}

/// What the filters offer.
#[tauri::command]
#[specta::specta]
pub fn activity_options(state: State<'_, AppState>) -> AppResult<ActivityOptions> {
    let activity = engine(&state.modules);
    let conn = lock(&state.db);
    Ok(options(
        &activity,
        &state.device.device_id(),
        &my_name(&state),
        &peers(&conn)?,
    ))
}

/// The Home card's sentence.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivitySummary {
    /// "Today so far: 2 Entries written, 5 Tasks done."
    pub sentence: String,
}

/// One sentence of what was done on `today` (`YYYY-MM-DD`), in the client's `zone`.
#[tauri::command]
#[specta::specta]
pub fn activity_summary(
    state: State<'_, AppState>,
    zone: String,
    today: String,
) -> AppResult<ActivitySummary> {
    let activity = engine(&state.modules);
    let conn = lock(&state.db);
    Ok(ActivitySummary {
        sentence: today_sentence(&activity, &conn, &zone, &today)?,
    })
}

/// Undoes one change of a Task or Entry, whoever made it, on any device: a new change that puts
/// back what that change set. A field a later change had set is replaced too (newest wins) and
/// reported in `clashes`. Undoing a creation deletes the item; undoing a delete restores it.
/// The change is itself a row of Activity, which can be undone in turn.
#[tauri::command]
#[specta::specta]
pub fn activity_undo(state: State<'_, AppState>, record: RecordRef) -> AppResult<UndoResult> {
    let activity = engine(&state.modules);
    let mut db = lock(&state.db);
    let result = activity.undo(&mut db, &record);
    if result.is_ok() {
        // A handled Next item whose records are all undone shows as it was again.
        mnemora_next::release_undone(&mut db, &activity)?;
        state.widgets.todo_changed();
    }
    result
}

/// "Use mine instead": after the Undo `undo` replaced later changes' values of `fields`, sets them
/// to those values again, as one change. An ordinary change of the person's own.
#[tauri::command]
#[specta::specta]
pub fn activity_use_instead(
    state: State<'_, AppState>,
    undo: RecordRef,
    fields: Vec<String>,
) -> AppResult<UndoResult> {
    let activity = engine(&state.modules);
    let result = activity.use_instead(&mut lock(&state.db), &undo, &fields);
    if result.is_ok() {
        state.widgets.todo_changed();
    }
    result
}

/// Which of `records` have been undone, and by which Undo (so Redo can undo that in turn): the
/// Changes card's "Undone" state, true after a restart too because it is read from the change log.
#[tauri::command]
#[specta::specta]
pub fn activity_undone(
    state: State<'_, AppState>,
    records: Vec<RecordRef>,
) -> AppResult<Vec<UndoneRecord>> {
    let activity = engine(&state.modules);
    let conn = lock(&state.db);
    activity.undone(&conn, &records)
}
