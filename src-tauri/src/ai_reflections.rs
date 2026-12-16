//! Reflections made by themselves: the settings, the status the UI shows, the loop that makes
//! what is due one at a time, and the commands around it. Thin: what is due, what is asked of the
//! Model and what is kept are decided in `mnemora-ai`. The loop runs only while the app is open.

use std::collections::HashSet;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use mnemora_ai::{
    Calendar, Failed, LocalContext, Made, Period, Prepared, Reflection, ReflectionKind, WeekStart,
};
use mnemora_core::activity::Activity;
use mnemora_core::db::physical_now;
use mnemora_core::digest::Digester;
use mnemora_core::error::{AppError, ErrorCode};
use mnemora_core::module::Module;
use mnemora_core::tool::is_enabled;
use mnemora_harness::{Failure, Provider};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager, Runtime, State};
use tauri_specta::Event;

use crate::AiReflectionsEvent;
use crate::state::{AppState, lock};

/// How long the loop waits before trying again after a Provider or Model could not be used.
#[cfg(not(test))]
const RETRY: Duration = Duration::from_secs(15 * 60);
/// The longest the loop sleeps: it looks again at least this often, so a changed clock or zone
/// is noticed.
#[cfg(not(test))]
const LONGEST_SLEEP: Duration = Duration::from_secs(6 * 60 * 60);
/// A moment past the cut-over, so the clock has certainly passed it when the loop wakes.
#[cfg(not(test))]
const SLACK: Duration = Duration::from_secs(5);

/// What the loop is doing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum ReflectionState {
    /// Nothing is being made.
    Idle,
    /// A Reflection of this period is being made.
    Making {
        /// The span.
        kind: ReflectionKind,
        /// Its first day.
        start_date: String,
        /// Periods of this round made (or passed over) before this one.
        done: u32,
        /// Periods of this round: those done plus those still due, this one included.
        total: u32,
    },
    /// The Provider could not be reached; the loop tries again in a while.
    Waiting {
        /// The Provider's name.
        provider_name: String,
    },
}

/// When the newest Reflection of each kind was made (milliseconds).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct LastMade {
    /// The newest Day Reflection.
    #[specta(type = Option<f64>)]
    pub day: Option<i64>,
    /// The newest Week Reflection.
    #[specta(type = Option<f64>)]
    pub week: Option<i64>,
    /// The newest Month Reflection.
    #[specta(type = Option<f64>)]
    pub month: Option<i64>,
}

/// What the AI Settings card and Home show about Reflections.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ReflectionStatus {
    /// Reflections are made by themselves on this device.
    pub enabled: bool,
    /// What the loop is doing.
    #[serde(flatten)]
    pub state: ReflectionState,
    /// Why the last try quietly failed, in one sentence; none when it did not.
    pub problem: Option<String>,
    /// When each kind was last made.
    pub last_made: LastMade,
}

/// The Provider and Model that make Reflections, as they are now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ReflectionSettings {
    /// Reflections are made by themselves on this device.
    pub enabled: bool,
    /// The Provider's id: the one chosen, or the one used last. None when neither exists.
    pub provider_id: Option<String>,
    /// Its name.
    pub provider_name: Option<String>,
    /// The Model.
    pub model: Option<String>,
    /// The Provider and Model follow the ones used last, until one is chosen.
    pub follows_last_used: bool,
}

/// What the person sets: the switch, and the Provider and Model (both, or neither to follow the
/// ones used last).
#[derive(Debug, Clone, Deserialize, Type)]
pub struct ReflectionSettingsChange {
    /// Make Reflections by themselves.
    pub enabled: bool,
    /// The Provider that makes them.
    pub provider_id: Option<String>,
    /// The Model that makes them.
    pub model: Option<String>,
}

/// A Reflection that was just made or made again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ReflectionMade {
    /// The span.
    pub kind: ReflectionKind,
    /// Its first day.
    pub start_date: String,
    /// It replaced one that was kept.
    pub updated: bool,
}

/// The loop's memory: what it is doing, why it last failed, and how it is woken.
pub struct ReflectionRuntime {
    /// One automatic Run at a time.
    ticking: Mutex<()>,
    memo: Mutex<Memo>,
    local: Mutex<Option<LocalContext>>,
    #[cfg_attr(test, allow(dead_code))]
    started: AtomicBool,
    woken: Mutex<bool>,
    wake: Condvar,
    /// Periods a Run is making now, by hand or by the loop.
    making: Mutex<HashSet<Period>>,
}

#[derive(Default)]
struct Memo {
    state: Option<ReflectionState>,
    problem: Option<String>,
    retry: bool,
}

impl ReflectionRuntime {
    pub(crate) fn new() -> Self {
        Self {
            ticking: Mutex::new(()),
            memo: Mutex::new(Memo::default()),
            local: Mutex::new(None),
            started: AtomicBool::new(false),
            woken: Mutex::new(false),
            wake: Condvar::new(),
            making: Mutex::new(HashSet::new()),
        }
    }

    fn local(&self) -> Option<LocalContext> {
        lock(&self.local).clone()
    }

    fn set_state(&self, state: ReflectionState) {
        lock(&self.memo).state = Some(state);
    }

    fn set_problem(&self, problem: Option<String>) {
        lock(&self.memo).problem = problem;
    }

    /// Wakes the loop now.
    fn nudge(&self) {
        *lock(&self.woken) = true;
        self.wake.notify_all();
    }

    /// Sleeps up to `limit`, or until nudged.
    #[cfg_attr(test, allow(dead_code))]
    fn sleep(&self, limit: Duration) {
        let mut woken = lock(&self.woken);
        if !*woken {
            woken = self
                .wake
                .wait_timeout(woken, limit)
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .0;
        }
        *woken = false;
    }
}

/// Reflections on this device as they stand: the switch, and the Provider and Model that make them.
struct Effective {
    enabled: bool,
    /// The Provider id and Model: the ones chosen, else the ones used last. None when neither.
    pair: Option<(String, String)>,
    /// No Provider and Model were chosen, so the ones used last are followed.
    follows_last_used: bool,
}

fn effective(state: &AppState) -> Result<Effective, AppError> {
    let chosen = state.device.get().reflections;
    let pair = match (chosen.provider_id.clone(), chosen.model.clone()) {
        (Some(provider), Some(model)) => Some((provider, model)),
        _ => mnemora_ai::model_usage(&lock(&state.db))?
            .recent
            .into_iter()
            .next()
            .map(|used| (used.provider_id, used.model)),
    };
    Ok(Effective {
        enabled: chosen.enabled,
        pair,
        follows_last_used: chosen.provider_id.is_none() || chosen.model.is_none(),
    })
}

/// The Modules that are on and can describe a period (the Journal and Todo), as Digesters.
pub(crate) fn digesters_of(
    conn: &mnemora_core::db::Connection,
    modules: &[Box<dyn Module>],
) -> Result<Vec<Box<dyn Digester>>, AppError> {
    let disabled = crate::ai::preference_list(conn, "disabled_modules")?;
    let opted_in = crate::ai::preference_list(conn, "enabled_optional_modules")?;
    Ok(modules
        .iter()
        .filter(|m| is_enabled(m.as_ref(), &disabled, &opted_in))
        .filter_map(|m| m.digest())
        .collect())
}

/// Whether the AI Module is on for this device: nothing is made while it is off.
fn ai_is_on(state: &AppState) -> Result<bool, AppError> {
    let conn = lock(&state.db);
    let disabled = crate::ai::preference_list(&conn, "disabled_modules")?;
    let opted_in = crate::ai::preference_list(&conn, "enabled_optional_modules")?;
    Ok(state
        .modules
        .iter()
        .any(|m| m.id() == mnemora_ai::MODULE_ID && is_enabled(m.as_ref(), &disabled, &opted_in)))
}

fn calendar(now: i64, local: &LocalContext) -> Calendar {
    Calendar {
        now,
        zone: local.time_zone.clone(),
        week_start: WeekStart::parse(&local.week_start).unwrap_or(WeekStart::Monday),
    }
}

/// The status as the UI reads it.
fn status_of(state: &AppState) -> Result<ReflectionStatus, AppError> {
    let enabled = effective(state)?.enabled;
    let [day, week, month] = mnemora_ai::reflections_last_made(&lock(&state.db))?;
    let memo = lock(&state.ai.reflections.memo);
    Ok(ReflectionStatus {
        enabled,
        state: memo.state.clone().unwrap_or(ReflectionState::Idle),
        problem: memo.problem.clone(),
        last_made: LastMade { day, week, month },
    })
}

fn announce<R: Runtime>(app: &AppHandle<R>, made: Option<ReflectionMade>) {
    let state = app.state::<AppState>();
    match status_of(&state) {
        Ok(status) => {
            let event = AiReflectionsEvent { status, made };
            if let Err(error) = event.emit(app) {
                tracing::warn!(%error, "could not announce Reflections");
            }
        }
        Err(error) => tracing::warn!(%error, "could not read the Reflections status"),
    }
}

/// How a failed Step reads to the person, and whether the Provider was out of reach.
fn unreachable(failure: Failure) -> bool {
    matches!(
        failure,
        Failure::Unreachable | Failure::Offline | Failure::Timeout | Failure::NoProvider
    )
}

/// What a failed Step means for the rest of the round: the Provider is out of reach, the Model or
/// key is no good for any period, or only this period failed.
enum Trouble {
    Waiting,
    Everything(&'static str),
    ThisPeriod(&'static str),
}

fn trouble(failure: Failure) -> Trouble {
    if unreachable(failure) {
        Trouble::Waiting
    } else if matches!(
        failure,
        Failure::KeyRejected
            | Failure::ModelUnavailable
            | Failure::ModelCannotUseTools
            | Failure::RateLimited
            | Failure::Interrupted
    ) {
        Trouble::Everything(mnemora_ai::failure_message(failure))
    } else {
        Trouble::ThisPeriod(mnemora_ai::failure_message(failure))
    }
}

const BAD_REPLY: &str = "The Model's reply could not be used for a Reflection.";

/// Keeps a made Reflection and says whether it replaced one.
fn keep(state: &AppState, new: &mnemora_ai::NewReflection) -> Result<bool, AppError> {
    let conn = lock(&state.db);
    let existed = mnemora_ai::get_reflection(&conn, new.kind, &new.start_date)?.is_some();
    mnemora_ai::upsert_reflection(&conn, new, new.made_at)?;
    Ok(existed)
}

/// Marks `period` as being made, or none when a Run is already making it.
struct Making<'a> {
    set: &'a Mutex<HashSet<Period>>,
    period: Period,
}

impl<'a> Making<'a> {
    fn claim(set: &'a Mutex<HashSet<Period>>, period: &Period) -> Option<Self> {
        lock(set).insert(period.clone()).then(|| Self {
            set,
            period: period.clone(),
        })
    }
}

impl Drop for Making<'_> {
    fn drop(&mut self) {
        lock(self.set).remove(&self.period);
    }
}

/// Makes what is due, one Reflection at a time, oldest first, until nothing is. A Provider that
/// cannot be reached, or a Model that fails, is quiet: the reason goes to the status, and the loop
/// tries again later.
pub(crate) fn tick<R: Runtime>(app: &AppHandle<R>) {
    let state = app.state::<AppState>();
    let runtime = &state.ai.reflections;
    let Ok(_one_at_a_time) = runtime.ticking.try_lock() else {
        return;
    };
    let Some(local) = runtime.local() else {
        return;
    };
    runtime.set_problem(None);
    let round = round(app, &state, &local);
    {
        let mut memo = lock(&runtime.memo);
        memo.state = Some(match &round {
            Err(Some(waiting)) => waiting.clone(),
            _ => ReflectionState::Idle,
        });
        // A round that could not use the Provider or the Model is tried again in a while.
        memo.retry = round.is_err() || memo.problem.is_some();
    }
    announce(app, None);
}

/// One round. `Err` carries the Waiting state when the Provider was out of reach, or none when
/// something else (already in the status as the problem) needs a later try.
fn round<R: Runtime>(
    app: &AppHandle<R>,
    state: &AppState,
    local: &LocalContext,
) -> Result<(), Option<ReflectionState>> {
    let runtime = &state.ai.reflections;
    let problem = |text: &str| runtime.set_problem(Some(text.to_owned()));
    let fail = |text: &str| {
        problem(text);
        Err(None)
    };
    let Ok(Effective { enabled, pair, .. }) = effective(state) else {
        return Ok(());
    };
    if !enabled || !ai_is_on(state).unwrap_or(false) {
        return Ok(());
    }
    let Some((provider_id, model)) = pair else {
        return fail("Pick a Provider and Model for Reflections.");
    };
    let prepared =
        match mnemora_ai::prepare_run(&lock(&state.db), state.ai.keys(), &provider_id, &model) {
            Ok(prepared) => prepared,
            Err(error) => return fail(&error.message),
        };
    let provider = state.ai.provider_for(&prepared);
    let (digesters, activity) = {
        let conn = lock(&state.db);
        match digesters_of(&conn, &state.modules) {
            Ok(digesters) => (digesters, crate::activity::engine(&state.modules)),
            Err(_) => return Ok(()),
        }
    };
    let mut skip: HashSet<Period> = HashSet::new();
    loop {
        let now = physical_now(&lock(&state.db));
        let cal = calendar(now, local);
        let due = mnemora_ai::reflections_due(&lock(&state.db), &digesters, &activity, &cal, &skip);
        let due = due.unwrap_or_default();
        let due_count = due.len();
        let Some(period) = due.into_iter().next() else {
            return Ok(());
        };
        let Some(_claim) = Making::claim(&runtime.making, &period) else {
            skip.insert(period);
            continue;
        };
        let done = u32::try_from(skip.len()).unwrap_or(u32::MAX);
        runtime.set_state(ReflectionState::Making {
            kind: period.kind,
            start_date: period.start.clone(),
            done,
            total: done.saturating_add(u32::try_from(due_count).unwrap_or(u32::MAX)),
        });
        announce(app, None);
        match make_one(state, &provider, &digesters, &activity, &period, &cal) {
            Ok(Some(made)) => {
                runtime.set_problem(None);
                // Never twice in a round, whatever the log says about it now.
                skip.insert(period);
                announce(app, Some(made));
            }
            Ok(None) => {
                skip.insert(period);
            }
            Err(Failed::Provider(failure)) => match trouble(failure) {
                Trouble::Waiting => {
                    return Err(Some(ReflectionState::Waiting {
                        provider_name: prepared.choice.provider_name.clone(),
                    }));
                }
                Trouble::Everything(text) => return fail(text),
                Trouble::ThisPeriod(text) => {
                    problem(text);
                    skip.insert(period);
                }
            },
            Err(Failed::Invalid(_)) => {
                problem(BAD_REPLY);
                skip.insert(period);
            }
            Err(Failed::Internal(error)) => {
                tracing::warn!(%error, "a Reflection could not be made");
                skip.insert(period);
            }
        }
    }
}

/// Makes and keeps one Reflection. None when nothing happened in the period.
fn make_one(
    state: &AppState,
    provider: &Arc<dyn Provider>,
    digesters: &[Box<dyn Digester>],
    activity: &Activity,
    period: &Period,
    cal: &Calendar,
) -> Result<Option<ReflectionMade>, Failed> {
    let clock = || physical_now(&lock(&state.db));
    match mnemora_ai::make_reflection(
        &state.db, provider, digesters, activity, period, cal, &clock,
    )? {
        Made::Nothing => Ok(None),
        Made::Reflection(new) => {
            let updated = keep(state, &new)?;
            Ok(Some(ReflectionMade {
                kind: period.kind,
                start_date: period.start.clone(),
                updated,
            }))
        }
    }
}

/// The loop: a tick, then sleep until the next cut-over (or a retry), or until nudged. Started
/// once, by the window's first report of its calendar.
#[cfg(not(test))]
fn spawn_loop<R: Runtime>(app: AppHandle<R>) {
    std::thread::spawn(move || {
        loop {
            tick(&app);
            let state = app.state::<AppState>();
            let sleep = next_sleep(&state);
            state.ai.reflections.sleep(sleep);
        }
    });
}

/// How long until the loop has something to do again.
#[cfg(not(test))]
fn next_sleep(state: &AppState) -> Duration {
    let runtime = &state.ai.reflections;
    let retry = lock(&runtime.memo).retry;
    let until_cut_over = runtime.local().and_then(|local| {
        let now = physical_now(&lock(&state.db));
        let next = mnemora_ai::next_finish(now, &local.time_zone)?;
        u64::try_from(next - now)
            .ok()
            .map(|ms| Duration::from_millis(ms) + SLACK)
    });
    let mut wait = until_cut_over.unwrap_or(LONGEST_SLEEP).min(LONGEST_SLEEP);
    if retry {
        wait = wait.min(RETRY);
    }
    wait
}

fn remember_local(state: &AppState, local: &LocalContext) -> Result<(), AppError> {
    mnemora_ai::validate_local(local)?;
    *lock(&state.ai.reflections.local) = Some(local.clone());
    Ok(())
}

/// The window reports the device's calendar. Starts the loop the first time (it makes what is due
/// at once) and wakes it after that; nothing is made while Reflections are off.
#[tauri::command]
#[specta::specta]
pub fn ai_reflections_start<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    local: LocalContext,
) -> Result<(), AppError> {
    remember_local(&state, &local)?;
    let runtime = &state.ai.reflections;
    // The loop is started all the same, so turning the Module on is noticed; its rounds do nothing
    // while it is off, and there is nothing to wake.
    let on = ai_is_on(&state)?;
    // Tests drive rounds through `ai_reflections_try_now`; no thread is left behind.
    #[cfg(not(test))]
    if !runtime
        .started
        .swap(true, std::sync::atomic::Ordering::SeqCst)
    {
        spawn_loop(app);
        return Ok(());
    }
    #[cfg(test)]
    let _ = &app;
    if on {
        runtime.nudge();
    }
    Ok(())
}

/// Tries now, whatever the loop is waiting for ("Try now" while the Provider is down): makes what
/// is due and returns the status. Returns at once with the status when a round is already running.
#[tauri::command]
#[specta::specta]
pub async fn ai_reflections_try_now<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    local: LocalContext,
) -> Result<ReflectionStatus, AppError> {
    remember_local(&state, &local)?;
    let worker = app.clone();
    tauri::async_runtime::spawn_blocking(move || tick(&worker))
        .await
        .map_err(|e| AppError::new(ErrorCode::Internal, "Reflections stopped.").with_details(e))?;
    status_of(&state)
}

/// What the loop is doing, why it last failed, and when each kind was last made.
#[tauri::command]
#[specta::specta]
pub fn ai_reflections_status(state: State<'_, AppState>) -> Result<ReflectionStatus, AppError> {
    status_of(&state)
}

/// The Reflections switch and the Provider and Model that make them, as they are now.
#[tauri::command]
#[specta::specta]
pub fn ai_reflections_settings_get(
    state: State<'_, AppState>,
) -> Result<ReflectionSettings, AppError> {
    settings_of(&state)
}

fn settings_of(state: &AppState) -> Result<ReflectionSettings, AppError> {
    let Effective {
        enabled,
        pair,
        follows_last_used,
    } = effective(state)?;
    let provider_name = pair.as_ref().and_then(|(id, _)| {
        mnemora_ai::list_providers(&lock(&state.db), state.ai.keys())
            .ok()?
            .into_iter()
            .find(|p| &p.id == id)
            .map(|p| p.name)
    });
    Ok(ReflectionSettings {
        enabled,
        provider_id: pair.as_ref().map(|(id, _)| id.clone()),
        provider_name,
        model: pair.map(|(_, model)| model),
        follows_last_used,
    })
}

/// Turns Reflections on or off and chooses what makes them. Turning them on makes what is due at
/// once (the last 7 finished Days and the Weeks of this Month that have finished); older periods
/// are made when opened.
#[tauri::command]
#[specta::specta]
pub fn ai_reflections_settings_set<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    change: ReflectionSettingsChange,
) -> Result<ReflectionSettings, AppError> {
    // Switching off must work whatever the stored Provider is now; only a pair that is to be used is checked.
    let chosen = match (&change.provider_id, &change.model) {
        (Some(provider), Some(model)) => {
            if change.enabled {
                mnemora_ai::prepare_run(&lock(&state.db), state.ai.keys(), provider, model)?;
            }
            true
        }
        (None, None) => false,
        _ => {
            return Err(AppError::new(
                ErrorCode::Validation,
                "Choose both a Provider and a Model, or neither.",
            ));
        }
    };
    if change.enabled && !chosen && effective(&state)?.pair.is_none() {
        return Err(AppError::new(
            ErrorCode::Validation,
            "Pick a Provider and Model for Reflections first.",
        ));
    }
    state.device.update(|d| {
        d.reflections.enabled = change.enabled;
        d.reflections.provider_id.clone_from(&change.provider_id);
        d.reflections.model.clone_from(&change.model);
    })?;
    if change.enabled {
        state.ai.reflections.nudge();
    }
    announce(&app, None);
    settings_of(&state)
}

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

fn make_by_hand<R: Runtime>(
    app: &AppHandle<R>,
    kind: ReflectionKind,
    start_date: &str,
    local: &LocalContext,
) -> Result<Reflection, AppError> {
    let state = app.state::<AppState>();
    if !ai_is_on(&state)? {
        return Err(refuse("Turn on the AI Module to make a Reflection."));
    }
    let cal = calendar(physical_now(&lock(&state.db)), local);
    let period = Period::starting(kind, start_date, cal.week_start)
        .ok_or_else(|| refuse("That is not where a Day, Week or Month starts."))?;
    if !period.is_finished(cal.now, &cal.zone) {
        return Err(refuse("That period is not over yet."));
    }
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
    let claim = Making::claim(&state.ai.reflections.making, &period)
        .ok_or_else(|| refuse("This Reflection is being made already."))?;
    announce(app, None);
    let made = make_one(&state, &provider, &digesters, &activity, &period, &cal);
    drop(claim);
    match made {
        Ok(Some(made)) => {
            announce(app, Some(made));
            mnemora_ai::get_reflection(&lock(&state.db), kind, start_date)?
                .ok_or_else(|| AppError::new(ErrorCode::Internal, "The Reflection was not kept."))
        }
        Ok(None) => Err(refuse("Nothing was written or done in this period.")),
        Err(Failed::Provider(failure)) => Err(AppError::new(
            ErrorCode::Internal,
            mnemora_ai::failure_message(failure),
        )),
        Err(Failed::Invalid(_)) => Err(AppError::new(ErrorCode::Internal, BAD_REPLY)),
        Err(Failed::Internal(error)) => Err(error),
    }
}
