//! Reflections asked for by hand: "Make" and "Make again", whether a period is over, and "So far".
//! The loop that makes what is due by itself is in `ai_reflections`.

use mnemora_ai::{
    Calendar, Failed, LocalContext, Period, PeriodRef, Prepared, Reflection, ReflectionKind,
};
use mnemora_core::db::physical_now;
use mnemora_core::error::{AppError, ErrorCode};
use tauri::{AppHandle, Manager, Runtime, State};

use crate::ai_reflections::{
    BAD_REPLY, Making, ReflectionState, Tools, ai_is_on, announce, calendar, digesters_of,
    effective, make_cascade, make_one,
};
use crate::state::{AppState, lock};

/// Makes the Reflection of one period now, or makes it again ("Make again"); also used when the
/// page opens a period that has none. The period must be over, and something must have been
/// written or done in it. Returns the Reflection that is kept.
#[tauri::command]
#[specta::specta]
pub async fn ai_reflection_make<R: Runtime>(
    app: AppHandle<R>,
    kind: ReflectionKind,
    start_date: String,
    local: LocalContext,
) -> Result<Reflection, AppError> {
    mnemora_ai::validate_local(&local)?;
    let worker = app.clone();
    tauri::async_runtime::spawn_blocking(move || make_by_hand(&worker, kind, &start_date, &local))
        .await
        .map_err(|e| {
            AppError::new(ErrorCode::Internal, "The Reflection stopped.").with_details(e)
        })?
}

/// Whether a period is over, by the one rule: a Day is over at 01:00 the next morning, a Week or
/// Month with its last Day. The page asks this instead of working it out from the date.
#[tauri::command]
#[specta::specta]
pub fn ai_reflection_finished(
    state: State<'_, AppState>,
    kind: ReflectionKind,
    start_date: String,
    local: LocalContext,
) -> Result<bool, AppError> {
    mnemora_ai::validate_local(&local)?;
    let cal = calendar(physical_now(&lock(&state.db)), &local);
    let period = Period::starting(kind, &start_date, cal.week_start)
        .ok_or_else(|| refuse("That is not where a Day, Week or Month starts."))?;
    Ok(period.is_finished(cal.now, &cal.zone))
}

fn refuse(message: &str) -> AppError {
    AppError::new(ErrorCode::Validation, message)
}

/// What a request made by hand needs: the Provider, the Modules that are on, and the clock.
fn hand_tools<R: Runtime>(
    app: &AppHandle<R>,
    local: &LocalContext,
) -> Result<(Tools, Calendar), AppError> {
    let state = app.state::<AppState>();
    if !ai_is_on(&state)? {
        return Err(refuse("Turn on the AI Module to make a Reflection."));
    }
    let cal = calendar(physical_now(&lock(&state.db)), local);
    let pair = effective(&state)?.pair;
    let (provider_id, model) =
        pair.ok_or_else(|| refuse("Pick a Provider and Model for Reflections first."))?;
    let prepared: Prepared =
        mnemora_ai::prepare_run(&lock(&state.db), state.ai.keys(), &provider_id, &model)?;
    let provider = state.ai.provider_for(&prepared);
    let digesters = digesters_of(&lock(&state.db), &state.modules)?;
    if digesters.is_empty() {
        return Err(refuse("Turn on the Journal or Todo to make a Reflection."));
    }
    let activity = crate::activity::engine(&state.modules);
    Ok((
        Tools {
            provider,
            provider_name: prepared.choice.provider_name.clone(),
            digesters,
            activity,
        },
        cal,
    ))
}

/// What a Reflection asked for by hand is doing, shown in the status until it ends.
struct Manual<'a, R: Runtime> {
    app: &'a AppHandle<R>,
    target: PeriodRef,
}

impl<R: Runtime> Manual<'_, R> {
    fn report(&self, kind: ReflectionKind, start_date: &str, step: u32, of: u32) {
        let state = self.app.state::<AppState>();
        *lock(&state.ai.reflections.manual) = Some(ReflectionState::Making {
            kind,
            start_date: start_date.to_owned(),
            done: 0,
            total: 1,
            step,
            of,
            target: self.target.clone(),
        });
        announce(self.app, None);
    }
}

impl<R: Runtime> Drop for Manual<'_, R> {
    fn drop(&mut self) {
        let state = self.app.state::<AppState>();
        *lock(&state.ai.reflections.manual) = None;
    }
}

fn failed_to_error(failed: Failed) -> AppError {
    match failed {
        Failed::Provider(failure) => {
            AppError::new(ErrorCode::Internal, mnemora_ai::failure_message(failure))
        }
        Failed::Invalid(_) => AppError::new(ErrorCode::Internal, BAD_REPLY),
        Failed::Internal(error) => error,
    }
}

fn make_by_hand<R: Runtime>(
    app: &AppHandle<R>,
    kind: ReflectionKind,
    start_date: &str,
    local: &LocalContext,
) -> Result<Reflection, AppError> {
    let state = app.state::<AppState>();
    let (tools, cal) = hand_tools(app, local)?;
    let period = Period::starting(kind, start_date, cal.week_start)
        .ok_or_else(|| refuse("That is not where a Day, Week or Month starts."))?;
    if !period.is_finished(cal.now, &cal.zone) {
        return Err(refuse("That period is not over yet."));
    }
    let claim = Making::claim(&state.ai.reflections.making, &period)
        .ok_or_else(|| refuse("This Reflection is being made already."))?;
    let manual = Manual {
        app,
        target: PeriodRef::from(&period),
    };
    manual.report(kind, start_date, 1, 1);
    let report =
        |part: &Period, step: u32, of: u32| manual.report(part.kind, &part.start, step, of);
    let made = make_cascade(app, &state, &tools, &period, &cal, &report);
    drop(manual);
    drop(claim);
    match made {
        Ok(Some(_)) => {
            announce(app, None);
            mnemora_ai::get_reflection(&lock(&state.db), kind, start_date)?
                .ok_or_else(|| AppError::new(ErrorCode::Internal, "The Reflection was not kept."))
        }
        Ok(None) => {
            announce(app, None);
            Err(refuse("Nothing was written or done in this period."))
        }
        Err(failed) => {
            announce(app, None);
            Err(failed_to_error(failed))
        }
    }
}

/// Reflects on a period that is not over, as of now (a "So far"): its finished parts are made and
/// kept first, then one ask reads them and the Digest so far. The answer is returned and never
/// kept or synced. Its Next (and the Proposals on it) is as a finished one's. None when nothing has happened in the period yet.
#[tauri::command]
#[specta::specta]
pub async fn ai_reflection_so_far<R: Runtime>(
    app: AppHandle<R>,
    kind: ReflectionKind,
    start_date: String,
    local: LocalContext,
) -> Result<Reflection, AppError> {
    mnemora_ai::validate_local(&local)?;
    let worker = app.clone();
    tauri::async_runtime::spawn_blocking(move || so_far_by_hand(&worker, kind, &start_date, &local))
        .await
        .map_err(|e| {
            AppError::new(ErrorCode::Internal, "The Reflection stopped.").with_details(e)
        })?
}

fn so_far_by_hand<R: Runtime>(
    app: &AppHandle<R>,
    kind: ReflectionKind,
    start_date: &str,
    local: &LocalContext,
) -> Result<Reflection, AppError> {
    let state = app.state::<AppState>();
    let (tools, cal) = hand_tools(app, local)?;
    let period = Period::starting(kind, start_date, cal.week_start)
        .ok_or_else(|| refuse("That is not where a Day, Week or Month starts."))?;
    if period.is_finished(cal.now, &cal.zone) {
        return Err(refuse("That period is over; make its Reflection instead."));
    }
    let started = mnemora_core::local_time::day(cal.now, &cal.zone)
        .is_some_and(|today| period.start <= today);
    if !started {
        return Err(refuse("That period has not started yet."));
    }
    let manual = Manual {
        app,
        target: PeriodRef::from(&period),
    };
    // The finished parts are real, kept Reflections: made as for a finished period, without the
    // target, which is asked for once below.
    let parts: Vec<Period> = {
        let mut steps = mnemora_ai::cascade_plan(
            &lock(&state.db),
            &tools.digesters,
            &tools.activity,
            &period,
            &cal,
        )?;
        steps.pop();
        steps
    };
    let of = u32::try_from(parts.len() + 1).unwrap_or(u32::MAX);
    manual.report(kind, start_date, 1, of);
    for (at, part) in parts.iter().enumerate() {
        let Some(claim) = Making::claim(&state.ai.reflections.making, part) else {
            continue;
        };
        manual.report(
            part.kind,
            &part.start,
            u32::try_from(at + 1).unwrap_or(u32::MAX),
            of,
        );
        let made = make_one(
            &state,
            &tools.provider,
            &tools.digesters,
            &tools.activity,
            part,
            &cal,
        );
        drop(claim);
        match made {
            Ok(Some(made)) => announce(app, Some(made)),
            Ok(None) => {}
            Err(failed) => {
                drop(manual);
                announce(app, None);
                return Err(failed_to_error(failed));
            }
        }
    }
    manual.report(kind, start_date, of, of);
    let answer = mnemora_ai::make_reflection_so_far(
        &state.db,
        &tools.provider,
        &tools.digesters,
        &tools.activity,
        &period,
        &cal,
    );
    drop(manual);
    announce(app, None);
    match answer {
        // What the person did with an item of an earlier So far shows again: handled is by key.
        Ok(Some(reflection)) => Ok(mnemora_ai::reflection_with_handled(
            &lock(&state.db),
            reflection,
        )?),
        Ok(None) => Err(refuse(
            "Nothing has been written or done in this period yet.",
        )),
        Err(failed) => Err(failed_to_error(failed)),
    }
}
