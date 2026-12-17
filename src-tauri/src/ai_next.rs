//! What the person does with a Reflection's Next item: act on it (apply its Proposal or do a fixed
//! action, and mark it handled) and take that back. The rules and the transaction live in
//! `mnemora-next`; these commands open the database and tell the widgets.

use mnemora_core::activity::UndoResult;
use mnemora_core::error::AppError;
use mnemora_next::{Acted, NextAct, NextRef};
use mnemora_todo::LocalNow;
use tauri::State;

use crate::activity::engine;
use crate::state::{AppState, lock};

/// Acts on a Next item because the person chose to: applies its Proposal (the same change the app
/// makes, logged as made by the AI and naming the Reflection or So far that suggested it) or does
/// a fixed action (logged as from Next), and marks the item handled, all or nothing. A journal
/// prompt is not applied: the screen opens Reply with it.
#[tauri::command]
#[specta::specta]
pub fn ai_next_act(
    state: State<'_, AppState>,
    key: String,
    reflection: NextRef,
    act: NextAct,
    local: LocalNow,
) -> Result<Acted, AppError> {
    let acted = mnemora_next::act(&mut lock(&state.db), &key, &reflection, &act, &local)?;
    state.widgets.todo_changed();
    Ok(acted)
}

/// Takes a handling back (Undo): puts back exactly what the action made, through the Undo engine,
/// and shows the item as it was, all or nothing. What each Undo found is returned, with any later
/// value it replaced.
#[tauri::command]
#[specta::specta]
pub fn ai_next_undo(state: State<'_, AppState>, key: String) -> Result<Vec<UndoResult>, AppError> {
    let activity = engine(&state.modules);
    let results = mnemora_next::undo(&mut lock(&state.db), &activity, &key)?;
    state.widgets.todo_changed();
    Ok(results)
}
