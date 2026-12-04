//! Activity commands. Thin: reading, netting and filtering the log is `mnemora_core::activity`;
//! this file names the devices, groups a page into days and hands it to the window.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use mnemora_core::activity::tool::weekday_of;
use mnemora_core::activity::{
    Activity, Cursor, Devices, ItemRef, Query, Row, Status, page, summary,
};
use mnemora_core::db::{Connection, physical_now};
use mnemora_core::error::{AppError, AppResult, ErrorCode};
use mnemora_core::local_time;
use mnemora_core::module::Module;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Runtime, State};
use tauri_specta::Event;

use crate::ActivityChangedEvent;
use crate::state::{AppState, lock};

/// The end of "no end": year 2100, in milliseconds.
const FAR_FUTURE_MS: i64 = 4_102_444_800_000;
/// Most rows a page may hold.
const MAX_PAGE: u32 = 200;
/// How long a burst of writes waits before the window is told: one event for the burst.
const DEBOUNCE: Duration = Duration::from_millis(150);

/// An item: what a row is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ActivityItem {
    /// The owning Module's id.
    pub module: String,
    /// The kind of item (`task`, `list`, `entry`).
    pub entity: String,
    /// The item's id.
    pub id: String,
}

/// What the Activity page asks for. Every field narrows; none means no narrowing.
#[derive(Debug, Clone, Default, Deserialize, Type)]
#[serde(default)]
pub struct ActivityQuery {
    /// Modules to read; empty is all.
    pub modules: Vec<String>,
    /// Kinds to keep, as `module:kind` (`todo:deleted`) or a bare kind for every Module; none keeps
    /// every kind that is not hidden by default.
    pub kinds: Option<Vec<String>>,
    /// Devices (by id) to keep; empty is all.
    pub devices: Vec<String>,
    /// Sources to keep: `widget`, `quick_add`, `automatic`, `sync`; empty is all.
    pub sources: Vec<String>,
    /// Only this item's rows: its History.
    pub item: Option<ActivityItem>,
    /// Words every row must hold in its line, excerpt or title.
    pub words: Option<String>,
    /// First day, `YYYY-MM-DD` in the client's zone.
    pub from: Option<String>,
    /// Last day, `YYYY-MM-DD` in the client's zone.
    pub to: Option<String>,
}

/// One row of the page, ready to draw.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivityRowView {
    /// A place in the newest-first order that no other row shares; what "N new" compares.
    pub key: String,
    /// What it is about.
    pub item: ActivityItem,
    /// The Module's kind, such as `done`.
    pub kind: String,
    /// When it was done, UTC milliseconds.
    #[specta(type = u32)]
    pub at: i64,
    /// What changed, as it was then.
    pub line: String,
    /// A passage of text: an Entry's start or edit, a Comment's snippet.
    pub excerpt: Option<String>,
    /// The item's current title.
    pub title: String,
    /// The Page date or Due date it touches, `YYYY-MM-DD`.
    pub date: Option<String>,
    /// Where the item stands now.
    pub status: Status,
    /// The device that made it.
    pub device_id: String,
    /// What that device is called.
    pub device: String,
    /// Made on the device showing this.
    pub this_device: bool,
    /// `widget`, `quick_add` or `automatic`, when it was not typed in the app.
    pub source: Option<String>,
    /// The item existed before the log did: an "Already existed" row.
    pub existed: bool,
    /// Where opening it goes, when it has a place.
    pub link: Option<String>,
    /// The Conflict still waiting for the person, by id: the row is tinted and Resolve opens it.
    pub conflict: Option<String>,
}

/// One local day of the page.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivityDay {
    /// `YYYY-MM-DD`.
    pub date: String,
    /// `Wed`.
    pub weekday: String,
    /// Its rows, newest first.
    pub rows: Vec<ActivityRowView>,
}

/// A page of Activity, newest first.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivityTimeline {
    /// Days, newest first. A day continues on the next page when it was cut.
    pub days: Vec<ActivityDay>,
    /// Pass this as the cursor for the next page; none at the end.
    pub next: Option<String>,
    /// The newest row of the log under the query (first page only): "N new" counts from it.
    pub top: Option<String>,
}

/// A Module the filters can name.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivityKind {
    /// The Module's id.
    pub module: String,
    /// The kind's name.
    pub kind: String,
    /// What the filter shows.
    pub label: String,
    /// Left out unless asked for.
    pub hidden: bool,
}

/// A device the filters can name.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivityDevice {
    /// Its id.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// The one showing this.
    pub this_device: bool,
}

/// A source the filters can name.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivitySource {
    /// The value a query names.
    pub id: String,
    /// What the filter shows.
    pub label: String,
}

/// What the filters offer.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivityOptions {
    /// Modules that describe Activity, in order.
    pub modules: Vec<String>,
    /// Every kind, hidden ones too.
    pub kinds: Vec<ActivityKind>,
    /// This device and the paired ones.
    pub devices: Vec<ActivityDevice>,
    /// The sources.
    pub sources: Vec<ActivitySource>,
}

/// The Home card's sentence.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivitySummary {
    /// "Today: 2 Entries written, 5 Tasks done."
    pub sentence: String,
}

/// Activity over every Module's describer, switched-off Modules included (ADR 0021). Core's
/// (Preferences, the Settings rows) goes last, so Settings reads last among the Modules.
pub(crate) fn engine(modules: &[Box<dyn Module>]) -> Activity {
    let (core, others): (Vec<_>, Vec<_>) = modules.iter().partition(|m| m.id() == "core");
    Activity::new(
        others
            .into_iter()
            .chain(core)
            .filter_map(|m| m.activity())
            .collect(),
    )
}

/// Names for this device and the paired ones.
pub(crate) fn device_names(conn: &Connection, my_name: &str) -> AppResult<Devices> {
    let mut names: Vec<(String, String)> = mnemora_sync::list_peers(conn)?
        .into_iter()
        .map(|peer| (peer.id, peer.name))
        .collect();
    names.push((mnemora_core::hlc::device_id(conn)?, my_name.to_owned()));
    Ok(Devices::new(names))
}

fn my_name(state: &AppState) -> String {
    state
        .device
        .get()
        .sync
        .name
        .unwrap_or_else(mnemora_sync::default_device_name)
}

fn refused(message: &str) -> AppError {
    AppError::new(ErrorCode::Validation, message)
}

/// The query the engine reads, over the days the client named in its zone.
fn engine_query(q: &ActivityQuery, zone: &str) -> AppResult<Query> {
    let day_error = || refused("The days could not be read in this time zone.");
    let from = match &q.from {
        Some(day) => local_time::day_start(day, zone).ok_or_else(day_error)?,
        None => 0,
    };
    let to = match &q.to {
        Some(day) => local_time::day_end(day, zone).ok_or_else(day_error)?,
        None => FAR_FUTURE_MS,
    };
    Ok(Query {
        from,
        to,
        modules: q.modules.clone(),
        kinds: q.kinds.clone(),
        devices: q.devices.clone(),
        sources: q.sources.clone(),
        item: q.item.as_ref().map(|i| ItemRef {
            module: i.module.clone(),
            entity: i.entity.clone(),
            id: i.id.clone(),
        }),
        item_id: None,
        words: q.words.clone().filter(|w| !w.trim().is_empty()),
    })
}

fn view(row: &Row, devices: &Devices, this_device: &str) -> ActivityRowView {
    ActivityRowView {
        key: Cursor::of(row).encode(),
        item: ActivityItem {
            module: row.item.module.clone(),
            entity: row.item.entity.clone(),
            id: row.item.id.clone(),
        },
        kind: row.kind.to_owned(),
        at: row.at,
        line: devices.fill(&row.line),
        excerpt: row.excerpt.clone(),
        title: row.title.clone(),
        date: row.date.clone(),
        status: row.status,
        device_id: row.device.clone(),
        device: devices.name_of(&row.device),
        this_device: row.device == this_device,
        source: row.source.map(|s| s.as_str().to_owned()),
        existed: row.existed,
        link: row.link.clone(),
        conflict: row.conflict.clone(),
    }
}

/// Rows grouped by local day, in the order given.
fn days_of(rows: &[Row], devices: &Devices, this_device: &str, zone: &str) -> Vec<ActivityDay> {
    let mut days: Vec<ActivityDay> = Vec::new();
    for row in rows {
        let Some(date) = local_time::day(row.at, zone) else {
            continue;
        };
        let shown = view(row, devices, this_device);
        match days.last_mut() {
            Some(day) if day.date == date => day.rows.push(shown),
            _ => days.push(ActivityDay {
                weekday: weekday_of(&date),
                date,
                rows: vec![shown],
            }),
        }
    }
    days
}

/// One page of `q` after `cursor`, in days of `zone`.
fn read_page(
    state: &AppState,
    q: &Query,
    cursor: Option<&str>,
    limit: u32,
    zone: &str,
) -> Result<ActivityTimeline, AppError> {
    let after = match cursor {
        Some(text) => Some(Cursor::decode(text).ok_or_else(|| refused("That page is not known."))?),
        None => None,
    };
    let activity = engine(&state.modules);
    let conn = lock(&state.db);
    let this_device = state.device.device_id();
    let devices = device_names(&conn, &my_name(state))?;
    let size = usize::try_from(limit.clamp(1, MAX_PAGE)).unwrap_or(1);
    let found = page(&activity, &conn, &this_device, q, after.as_ref(), size)?;
    Ok(ActivityTimeline {
        days: days_of(&found.rows, &devices, &this_device, zone),
        next: found.next,
        top: found.top,
    })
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
) -> Result<ActivityTimeline, AppError> {
    let q = engine_query(&query, &zone)?;
    read_page(&state, &q, cursor.as_deref(), limit, &zone)
}

/// One Task's or Entry's History: every row of the item, newest first, in days of the client's
/// `zone`. Hidden kinds (reorders) stay out, as they did from the Task sheet's History. An item
/// that does not exist has no rows. `cursor` is the previous page's `next`; `limit` is at most 200.
#[tauri::command]
#[specta::specta]
pub fn activity_item(
    state: State<'_, AppState>,
    item: ActivityItem,
    cursor: Option<String>,
    limit: u32,
    zone: String,
) -> Result<ActivityTimeline, AppError> {
    let query = ActivityQuery {
        item: Some(item),
        ..ActivityQuery::default()
    };
    let q = engine_query(&query, &zone)?;
    read_page(&state, &q, cursor.as_deref(), limit, &zone)
}

/// What the filters offer.
#[tauri::command]
#[specta::specta]
pub fn activity_options(state: State<'_, AppState>) -> Result<ActivityOptions, AppError> {
    let activity = engine(&state.modules);
    let conn = lock(&state.db);
    let this_id = state.device.device_id();
    let mut devices = vec![ActivityDevice {
        id: this_id.clone(),
        name: my_name(&state),
        this_device: true,
    }];
    devices.extend(
        mnemora_sync::list_peers(&conn)?
            .into_iter()
            .filter(|p| p.id != this_id)
            .map(|p| ActivityDevice {
                id: p.id,
                name: p.name,
                this_device: false,
            }),
    );
    let source = |id: &str, label: &str| ActivitySource {
        id: id.to_owned(),
        label: label.to_owned(),
    };
    Ok(ActivityOptions {
        modules: activity.modules().into_iter().map(str::to_owned).collect(),
        kinds: activity
            .kinds_by_module()
            .into_iter()
            .map(|(module, k)| ActivityKind {
                module: module.to_owned(),
                kind: k.name.to_owned(),
                label: k.label.to_owned(),
                hidden: k.hidden,
            })
            .collect(),
        devices,
        sources: vec![
            source("widget", "Widget"),
            source("quick_add", "Quick add"),
            source("sync", "Via Sync"),
            source("automatic", "Automatic"),
        ],
    })
}

/// One sentence of what was done today, in the client's `zone`.
#[tauri::command]
#[specta::specta]
pub fn activity_summary(
    state: State<'_, AppState>,
    zone: String,
) -> Result<ActivitySummary, AppError> {
    let activity = engine(&state.modules);
    let conn = lock(&state.db);
    let day = local_time::day(physical_now(&conn), &zone)
        .ok_or_else(|| refused("The time zone is not known."))?;
    let q = engine_query(
        &ActivityQuery {
            from: Some(day.clone()),
            to: Some(day),
            ..ActivityQuery::default()
        },
        &zone,
    )?;
    let rows = activity.rows(&conn, &state.device.device_id(), &q)?;
    Ok(ActivitySummary {
        sentence: summary::sentence(&Activity::counts(&rows)),
    })
}

/// Tells the window, once per burst, that Activity has new rows.
#[derive(Clone)]
pub struct Notifier {
    pending: Arc<AtomicBool>,
    emit: Arc<dyn Fn() + Send + Sync>,
}

impl Notifier {
    /// A notifier that emits [`ActivityChangedEvent`] on `handle`.
    pub fn new<R: Runtime>(handle: AppHandle<R>) -> Self {
        Self {
            pending: Arc::new(AtomicBool::new(false)),
            emit: Arc::new(move || {
                if let Err(e) = ActivityChangedEvent.emit(&handle) {
                    tracing::warn!(error = %e, "could not emit the Activity event");
                }
            }),
        }
    }

    /// A write happened. The change log's hook fires before the write commits, so the event
    /// waits a moment: a window that reads at once would not see the row.
    pub fn notify(&self) {
        if self.pending.swap(true, Ordering::SeqCst) {
            return;
        }
        let (pending, emit) = (Arc::clone(&self.pending), Arc::clone(&self.emit));
        std::thread::spawn(move || {
            std::thread::sleep(DEBOUNCE);
            pending.store(false, Ordering::SeqCst);
            emit();
        });
    }
}
