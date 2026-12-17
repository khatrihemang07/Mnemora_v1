//! What the Reflections page reads and the Backlog commands: record dates, staleness, and the
//! Backlog of older periods. The loop that makes the Backlog is in `ai_reflections`.

use mnemora_ai::{Backlog, LocalContext, PeriodRef, ReflectionDates, ReflectionKind};
use mnemora_core::db::physical_now;
use mnemora_core::error::AppError;
use tauri::{AppHandle, Runtime, State};

use crate::ai_reflections::{announce, calendar, digesters_of};
use crate::state::{AppState, lock};

/// The days, Weeks and Months from `from` to `to` (`YYYY-MM-DD`, inclusive) that have something to
/// read, the periods that have a kept Reflection, which of those have had records change since,
/// and the earliest day with anything. Draws the dots of the date picker.
#[tauri::command]
#[specta::specta]
pub fn ai_reflection_dates(
    state: State<'_, AppState>,
    from: String,
    to: String,
    local: LocalContext,
) -> Result<ReflectionDates, AppError> {
    mnemora_ai::validate_local(&local)?;
    let cal = calendar(physical_now(&lock(&state.db)), &local);
    let conn = lock(&state.db);
    let digesters = digesters_of(&conn, &state.modules)?;
    let activity = crate::activity::engine(&state.modules);
    mnemora_ai::reflection_dates(&conn, &digesters, &activity, &cal, &from, &to)
}

/// Whether the Reflection of a period, of any age, has had records change since it was made. False
/// when none is kept. Old ones are only flagged: nothing makes them again by itself.
#[tauri::command]
#[specta::specta]
pub fn ai_reflection_is_stale(
    state: State<'_, AppState>,
    kind: ReflectionKind,
    start_date: String,
    local: LocalContext,
) -> Result<bool, AppError> {
    mnemora_ai::validate_local(&local)?;
    let cal = calendar(physical_now(&lock(&state.db)), &local);
    let conn = lock(&state.db);
    let Some(kept) = mnemora_ai::get_reflection(&conn, kind, &start_date)? else {
        return Ok(false);
    };
    let digesters = digesters_of(&conn, &state.modules)?;
    let activity = crate::activity::engine(&state.modules);
    Ok(!mnemora_ai::stale_reflections(&conn, &digesters, &activity, &cal, vec![kept])?.is_empty())
}

/// The Backlog as this device holds it.
#[tauri::command]
#[specta::specta]
pub fn ai_reflection_backlog_list(state: State<'_, AppState>) -> Result<Backlog, AppError> {
    mnemora_ai::backlog_list(&lock(&state.db))
}

/// Adds periods to the Backlog (those already in it or kept are left out) and wakes the loop.
#[tauri::command]
#[specta::specta]
pub fn ai_reflection_backlog_add<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    periods: Vec<PeriodRef>,
    local: LocalContext,
) -> Result<Backlog, AppError> {
    mnemora_ai::validate_local(&local)?;
    let cal = calendar(physical_now(&lock(&state.db)), &local);
    {
        let conn = lock(&state.db);
        mnemora_ai::backlog_add(&conn, &periods, cal.week_start, cal.now)?;
    }
    state.ai.reflections.nudge();
    announce(&app, None);
    mnemora_ai::backlog_list(&lock(&state.db))
}

/// Takes one period out of the Backlog.
#[tauri::command]
#[specta::specta]
pub fn ai_reflection_backlog_remove<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    kind: ReflectionKind,
    start_date: String,
) -> Result<Backlog, AppError> {
    mnemora_ai::backlog_remove(&lock(&state.db), &PeriodRef { kind, start_date })?;
    announce(&app, None);
    mnemora_ai::backlog_list(&lock(&state.db))
}

/// Empties the Backlog.
#[tauri::command]
#[specta::specta]
pub fn ai_reflection_backlog_clear<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
) -> Result<Backlog, AppError> {
    mnemora_ai::backlog_clear(&lock(&state.db))?;
    state.ai.reflections.forget_backlog_run();
    announce(&app, None);
    mnemora_ai::backlog_list(&lock(&state.db))
}

/// Pauses the Backlog (the period being made finishes). Stays paused across a restart.
#[tauri::command]
#[specta::specta]
pub fn ai_reflection_backlog_pause<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
) -> Result<Backlog, AppError> {
    mnemora_ai::backlog_pause(&lock(&state.db))?;
    announce(&app, None);
    mnemora_ai::backlog_list(&lock(&state.db))
}

/// Goes on with the Backlog after a pause or a stop ("Try again"): what failed waits again.
#[tauri::command]
#[specta::specta]
pub fn ai_reflection_backlog_resume<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
) -> Result<Backlog, AppError> {
    mnemora_ai::backlog_resume(&lock(&state.db))?;
    state.ai.reflections.nudge();
    announce(&app, None);
    mnemora_ai::backlog_list(&lock(&state.db))
}
