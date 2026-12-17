//! Reflections made by themselves: the settings, the status the UI shows, the loop that makes
//! what is due one at a time, and the commands around it. Thin: what is due, what is asked of the
//! Model and what is kept are decided in `mnemora-ai`. The loop runs only while the app is open.

use std::collections::HashSet;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use mnemora_ai::{
    BacklogStatus, Calendar, Failed, LocalContext, Made, Period, PeriodRef, ReflectionKind, Retry,
    WeekStart,
};
use mnemora_core::activity::Activity;
use mnemora_core::db::physical_now;
use mnemora_core::digest::Digester;
use mnemora_core::error::{AppError, ErrorCode};
use mnemora_core::module::Module;
use mnemora_core::tool::is_enabled;
use mnemora_harness::Provider;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager, Runtime, State};
use tauri_specta::Event;

use crate::AiReflectionsEvent;
use crate::state::{AppState, lock};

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
        /// Which of the periods being made for the target this is (a Week asked for makes its
        /// missing Days first: "Day 3 of 7"). 1 when the period stands alone.
        step: u32,
        /// How many periods are being made for the target, the target itself included.
        of: u32,
        /// The period that was asked for, which `kind` and `start_date` are a part of (or are).
        target: PeriodRef,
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
    /// The Backlog of older periods.
    pub backlog: BacklogStatus,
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
    pub(crate) making: Mutex<HashSet<Period>>,
    /// What a Reflection asked for by hand is doing, while the loop is idle.
    pub(crate) manual: Mutex<Option<ReflectionState>>,
}

#[derive(Default)]
struct Memo {
    state: Option<ReflectionState>,
    problem: Option<String>,
    retry: Retry,
    /// This round left the Backlog waiting for a Provider that could not be reached.
    backlog_waiting: bool,
    /// Backlog periods made in this run.
    backlog_made: u32,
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
            manual: Mutex::new(None),
        }
    }

    fn local(&self) -> Option<LocalContext> {
        lock(&self.local).clone()
    }

    fn set_state(&self, state: ReflectionState) {
        lock(&self.memo).state = Some(state);
    }

    /// When the loop would try again after the last round.
    #[cfg(test)]
    pub(crate) fn retry(&self) -> Retry {
        lock(&self.memo).retry
    }

    /// The Backlog was emptied by the person: the next run counts from nothing.
    pub(crate) fn forget_backlog_run(&self) {
        lock(&self.memo).backlog_made = 0;
    }

    fn set_problem(&self, problem: Option<String>) {
        lock(&self.memo).problem = problem;
    }

    /// Wakes the loop now.
    pub(crate) fn nudge(&self) {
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
pub(crate) struct Effective {
    pub(crate) enabled: bool,
    /// The Provider id and Model: the ones chosen, else the ones used last. None when neither.
    pub(crate) pair: Option<(String, String)>,
    /// No Provider and Model were chosen, so the ones used last are followed.
    pub(crate) follows_last_used: bool,
}

pub(crate) fn effective(state: &AppState) -> Result<Effective, AppError> {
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
pub(crate) fn ai_is_on(state: &AppState) -> Result<bool, AppError> {
    let conn = lock(&state.db);
    let disabled = crate::ai::preference_list(&conn, "disabled_modules")?;
    let opted_in = crate::ai::preference_list(&conn, "enabled_optional_modules")?;
    Ok(state
        .modules
        .iter()
        .any(|m| m.id() == mnemora_ai::MODULE_ID && is_enabled(m.as_ref(), &disabled, &opted_in)))
}

pub(crate) fn calendar(now: i64, local: &LocalContext) -> Calendar {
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
    let backlog = mnemora_ai::backlog_list(&lock(&state.db))?;
    let manual = lock(&state.ai.reflections.manual).clone();
    let memo = lock(&state.ai.reflections.memo);
    let doing = match memo.state.clone() {
        Some(ReflectionState::Idle) | None => manual.unwrap_or(ReflectionState::Idle),
        Some(busy) => busy,
    };
    Ok(ReflectionStatus {
        enabled,
        state: doing,
        problem: memo.problem.clone(),
        last_made: LastMade { day, week, month },
        backlog: mnemora_ai::backlog_status(&backlog, memo.backlog_made),
    })
}

pub(crate) fn announce<R: Runtime>(app: &AppHandle<R>, made: Option<ReflectionMade>) {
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

pub(crate) const BAD_REPLY: &str = "The Model's reply could not be used for a Reflection.";

/// Keeps a made Reflection and says whether it replaced one.
fn keep(state: &AppState, new: &mnemora_ai::NewReflection) -> Result<bool, AppError> {
    let conn = lock(&state.db);
    let existed = mnemora_ai::get_reflection(&conn, new.kind, &new.start_date)?.is_some();
    mnemora_ai::upsert_reflection(&conn, new, new.made_at)?;
    // Made by whatever way: it is no longer waiting in the Backlog.
    mnemora_ai::backlog_remove(
        &conn,
        &PeriodRef {
            kind: new.kind,
            start_date: new.start_date.clone(),
        },
    )?;
    Ok(existed)
}

/// Marks `period` as being made, or none when a Run is already making it.
pub(crate) struct Making<'a> {
    set: &'a Mutex<HashSet<Period>>,
    period: Period,
}

impl<'a> Making<'a> {
    pub(crate) fn claim(set: &'a Mutex<HashSet<Period>>, period: &Period) -> Option<Self> {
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
    lock(&runtime.memo).backlog_waiting = false;
    let round = round(app, &state, &local);
    // Waiting for the Provider with a Backlog behind it, whichever step met the missing Provider
    // first (due work goes first, so the Backlog step may never have run).
    let backlog_behind = matches!(round, Err(Some(ReflectionState::Waiting { .. })))
        && mnemora_ai::backlog_list(&lock(&state.db))
            .is_ok_and(|b| !b.paused && b.stopped.is_none() && b.waiting > 0);
    {
        let mut memo = lock(&runtime.memo);
        memo.backlog_waiting |= backlog_behind;
        memo.state = Some(match &round {
            Err(Some(waiting)) => waiting.clone(),
            _ => ReflectionState::Idle,
        });
        // A round that could not use the Provider or the Model is tried again in a while.
        memo.retry = if round.is_err() && memo.backlog_waiting {
            Retry::BacklogWaiting
        } else if round.is_err() || memo.problem.is_some() {
            Retry::Later
        } else {
            Retry::No
        };
    }
    announce(app, None);
}

/// What a round has to make with: the Provider, the Modules that are on, and the Activity.
pub(crate) struct Tools {
    pub(crate) provider: Arc<dyn Provider>,
    pub(crate) provider_name: String,
    pub(crate) digesters: Vec<Box<dyn Digester>>,
    pub(crate) activity: Activity,
}

/// What one step of a round did.
enum Step {
    /// Made, passed over or removed something: look again.
    Did,
    /// Nothing left to do of this kind.
    Nothing,
}

/// One round. `Err` carries the Waiting state when the Provider was out of reach, or none when
/// something else (already in the status as the problem) needs a later try. What is due comes
/// first, every time round; the Backlog is made while nothing is due.
fn round<R: Runtime>(
    app: &AppHandle<R>,
    state: &AppState,
    local: &LocalContext,
) -> Result<(), Option<ReflectionState>> {
    let runtime = &state.ai.reflections;
    let fail = |text: &str| {
        runtime.set_problem(Some(text.to_owned()));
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
    let tools = Tools {
        provider,
        provider_name: prepared.choice.provider_name.clone(),
        digesters,
        activity,
    };
    // A closed app may have left a period "being made".
    if let Err(error) = mnemora_ai::backlog_recover(&lock(&state.db)) {
        tracing::warn!(%error, "could not read the Backlog");
    }
    let mut skip: HashSet<Period> = HashSet::new();
    let mut tried: HashSet<Period> = HashSet::new();
    loop {
        match due_step(app, state, local, &tools, &mut skip)? {
            Step::Did => continue,
            Step::Nothing => {}
        }
        match backlog_step(app, state, local, &tools, &mut tried)? {
            Step::Did => {}
            Step::Nothing => return Ok(()),
        }
    }
}

/// Makes the oldest Reflection that is due.
fn due_step<R: Runtime>(
    app: &AppHandle<R>,
    state: &AppState,
    local: &LocalContext,
    tools: &Tools,
    skip: &mut HashSet<Period>,
) -> Result<Step, Option<ReflectionState>> {
    let runtime = &state.ai.reflections;
    let problem = |text: &str| runtime.set_problem(Some(text.to_owned()));
    let now = physical_now(&lock(&state.db));
    let cal = calendar(now, local);
    let due = mnemora_ai::reflections_due(
        &lock(&state.db),
        &tools.digesters,
        &tools.activity,
        &cal,
        skip,
    );
    let due = due.unwrap_or_default();
    let due_count = due.len();
    let Some(period) = due.into_iter().next() else {
        return Ok(Step::Nothing);
    };
    let Some(_claim) = Making::claim(&runtime.making, &period) else {
        skip.insert(period);
        return Ok(Step::Did);
    };
    let done = u32::try_from(skip.len()).unwrap_or(u32::MAX);
    runtime.set_state(ReflectionState::Making {
        kind: period.kind,
        start_date: period.start.clone(),
        done,
        total: done.saturating_add(u32::try_from(due_count).unwrap_or(u32::MAX)),
        step: 1,
        of: 1,
        target: PeriodRef::from(&period),
    });
    announce(app, None);
    match make_one(
        state,
        &tools.provider,
        &tools.digesters,
        &tools.activity,
        &period,
        &cal,
    ) {
        Ok(Some(made)) => {
            runtime.set_problem(None);
            // Never twice in a round, whatever the log says about it now.
            skip.insert(period);
            announce(app, Some(made));
        }
        Ok(None) => {
            skip.insert(period);
        }
        Err(Failed::Provider(failure)) => match mnemora_ai::trouble(failure) {
            mnemora_ai::Trouble::Waiting => {
                return Err(Some(ReflectionState::Waiting {
                    provider_name: tools.provider_name.clone(),
                }));
            }
            mnemora_ai::Trouble::Everything(text) => {
                problem(text);
                return Err(None);
            }
            mnemora_ai::Trouble::ThisPeriod(text) => {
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
    Ok(Step::Did)
}

/// Makes the oldest period waiting in the Backlog, with its missing parts. A Provider out of reach
/// leaves it waiting (the round ends Waiting and is tried again); a Provider or Model that is no
/// good stops the Backlog with the reason (what was made stays); a period that gave nothing to say
/// is removed quietly.
fn backlog_step<R: Runtime>(
    app: &AppHandle<R>,
    state: &AppState,
    local: &LocalContext,
    tools: &Tools,
    tried: &mut HashSet<Period>,
) -> Result<Step, Option<ReflectionState>> {
    let runtime = &state.ai.reflections;
    let item = {
        let conn = lock(&state.db);
        if !mnemora_ai::backlog_may_run(&conn).unwrap_or(false) {
            return Ok(Step::Nothing);
        }
        let next = mnemora_ai::backlog_next(&conn, &|p| tried.contains(p));
        if let Ok(Some(item)) = next {
            item
        } else {
            if mnemora_ai::backlog_list(&conn).is_ok_and(|b| b.items.is_empty()) {
                lock(&runtime.memo).backlog_made = 0;
            }
            return Ok(Step::Nothing);
        }
    };
    let finish = |item: &Period| {
        if let Err(error) = mnemora_ai::backlog_remove(&lock(&state.db), &PeriodRef::from(item)) {
            tracing::warn!(%error, "could not update the Backlog");
        }
        lock(&runtime.memo).backlog_made += 1;
    };
    let fail = |item: &Period, reason: &str| fail_backlog_period(state, item, reason);
    let now = physical_now(&lock(&state.db));
    let cal = calendar(now, local);
    // Made already, by a Week or Month that made its parts, or by hand.
    let kept = mnemora_ai::get_reflection(&lock(&state.db), item.kind, &item.start);
    if kept.is_ok_and(|k| k.is_some()) {
        finish(&item);
        return Ok(Step::Did);
    }
    let Some(_claim) = Making::claim(&runtime.making, &item) else {
        tried.insert(item);
        return Ok(Step::Did);
    };
    let _ = mnemora_ai::backlog_mark(
        &lock(&state.db),
        &PeriodRef::from(&item),
        mnemora_ai::BacklogState::Making,
        None,
    );
    let report = |part: &Period, step: u32, of: u32| {
        let (made, total) = {
            let conn = lock(&state.db);
            let left = mnemora_ai::backlog_list(&conn).map_or(0, |b| b.items.len());
            let made = lock(&runtime.memo).backlog_made;
            (made, mnemora_ai::run_total(made, left))
        };
        runtime.set_state(ReflectionState::Making {
            kind: part.kind,
            start_date: part.start.clone(),
            done: made,
            total,
            step,
            of,
            target: PeriodRef::from(&item),
        });
        announce(app, None);
    };
    let result = make_cascade(app, state, tools, &item, &cal, &report);
    runtime.set_state(ReflectionState::Idle);
    match result {
        Ok(_) => finish(&item),
        Err(Failed::Provider(failure)) if mnemora_ai::provider_unreachable(failure) => {
            lock(&runtime.memo).backlog_waiting = true;
            return Err(Some(wait_for_provider(app, state, tools, &item)));
        }
        Err(Failed::Provider(failure)) => {
            let text = mnemora_ai::failure_message(failure);
            fail(&item, text);
            if !matches!(
                mnemora_ai::trouble(failure),
                mnemora_ai::Trouble::ThisPeriod(_)
            ) {
                // The Provider or the Model is no good for any period: stop, keep the rest.
                if let Err(error) = mnemora_ai::backlog_stop(&lock(&state.db), text) {
                    tracing::warn!(%error, "could not update the Backlog");
                }
            }
            tried.insert(item);
        }
        Err(Failed::Invalid(_)) => {
            fail(&item, BAD_REPLY);
            tried.insert(item);
        }
        Err(Failed::Internal(error)) => {
            tracing::warn!(%error, "a Reflection could not be made");
            fail(&item, "Something went wrong making this Reflection.");
            tried.insert(item);
        }
    }
    announce(app, None);
    Ok(Step::Did)
}

/// Marks a Backlog period failed, with the reason the person will read.
fn fail_backlog_period(state: &AppState, item: &Period, reason: &str) {
    let marked = mnemora_ai::backlog_mark(
        &lock(&state.db),
        &PeriodRef::from(item),
        mnemora_ai::BacklogState::Failed,
        Some(reason),
    );
    if let Err(error) = marked {
        tracing::warn!(%error, "could not update the Backlog");
    }
}

/// The Provider could not be reached while making a Backlog period: not a failure. The period
/// waits as it was, and the round ends Waiting for the Provider.
fn wait_for_provider<R: Runtime>(
    app: &AppHandle<R>,
    state: &AppState,
    tools: &Tools,
    item: &Period,
) -> ReflectionState {
    let marked = mnemora_ai::backlog_mark(
        &lock(&state.db),
        &PeriodRef::from(item),
        mnemora_ai::BacklogState::Waiting,
        None,
    );
    if let Err(error) = marked {
        tracing::warn!(%error, "could not update the Backlog");
    }
    announce(app, None);
    ReflectionState::Waiting {
        provider_name: tools.provider_name.clone(),
    }
}

/// Makes `target` with the missing parts it is made from first (a Week's Days, a Month's Weeks and
/// their Days), oldest first, each kept as a Reflection of its own. `report` hears which period is
/// being made, and which step of how many. None when nothing happened in the target.
pub(crate) fn make_cascade<R: Runtime>(
    app: &AppHandle<R>,
    state: &AppState,
    tools: &Tools,
    target: &Period,
    cal: &Calendar,
    report: &dyn Fn(&Period, u32, u32),
) -> Result<Option<ReflectionMade>, Failed> {
    let steps = mnemora_ai::cascade_plan(
        &lock(&state.db),
        &tools.digesters,
        &tools.activity,
        target,
        cal,
    )?;
    let of = u32::try_from(steps.len()).unwrap_or(u32::MAX);
    let mut out = None;
    for (at, step) in steps.iter().enumerate() {
        let is_target = step == target;
        // A part the loop or another request is making now is left to them.
        let claim = (!is_target)
            .then(|| Making::claim(&state.ai.reflections.making, step))
            .flatten();
        if !is_target && claim.is_none() {
            continue;
        }
        report(step, u32::try_from(at + 1).unwrap_or(u32::MAX), of);
        let made = make_one(
            state,
            &tools.provider,
            &tools.digesters,
            &tools.activity,
            step,
            cal,
        )?;
        drop(claim);
        if let Some(made) = made {
            announce(app, Some(made.clone()));
            if is_target {
                out = Some(made);
            }
        }
    }
    Ok(out)
}

/// Makes and keeps one Reflection. None when nothing happened in the period.
pub(crate) fn make_one(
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
        mnemora_ai::cut_over_wait(now, next)
    });
    mnemora_ai::sleep_for(until_cut_over, retry)
}

pub(crate) fn remember_local(state: &AppState, local: &LocalContext) -> Result<(), AppError> {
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

pub(crate) fn settings_of(state: &AppState) -> Result<ReflectionSettings, AppError> {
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
