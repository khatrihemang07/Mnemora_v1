//! Command-layer test harness: the app's real commands, driven through Tauri's mock runtime.
//!
//! ```ignore
//! let app = TestApp::new();
//! app.invoke::<()>("settings_save", json!({ "changes": [{ "key": "core.theme", "value": "dark" }] }))
//!     .unwrap();
//! let snapshot: Value = app.invoke("settings_get_all", json!({})).unwrap();
//! ```

use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

use mnemora_core::db::migrate::MigrationReport;
use mnemora_core::db::{self, Connection};
use mnemora_core::device::{DeviceSettings, DeviceStore};
use mnemora_core::env::Environment;
use mnemora_core::events::EventBus;
use mnemora_core::logging::LogHandle;
use mnemora_core::module::Module;
use mnemora_core::paths::AppPaths;
use mnemora_core::util::now_ms;
use mnemora_sync::transport::memory;
use mnemora_sync::{
    Endpoint, Modules, Registry, RuntimeProbe, SessionStats, SyncError, SyncRuntime, pump,
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use tauri::http::HeaderMap;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tempfile::TempDir;

use crate::state::{AppState, lock};
use crate::widget::signal::WidgetSignal;
use crate::{
    ActivityChangedEvent, AiChangedEvent, AiReflectionsEvent, AiRunEvent, JournalChangedEvent,
    JournalEntryDeletedEvent, LinkOpenedEvent, SettingsChangedEvent, SyncConflictsEvent,
    SyncLogEvent, SyncNewConflictsEvent, SyncPairingEvent, SyncPeersEvent, TodoChangedEvent,
    TodoListsMergedEvent, TodoTaskDeletedEvent, activity, ai, ai_next, ai_reflections,
    ai_reflections_manual, ai_reflections_page, attachments, commands, editing, journal, links,
    modules, settings_store, sync, sync_conflicts, todo,
};

/// The wall clock a [`TestApp`] stamps its change-log records with: the system clock plus a
/// skew, or frozen at a chosen instant. Lets a test (and later a cluster of `TestApp`s) make one
/// device's clock run ahead, stand still or lag behind another's.
#[derive(Default)]
pub struct TestClock {
    /// Milliseconds added to the system clock.
    skew_ms: AtomicI64,
    /// When non-zero, the clock stands still at this instant.
    frozen_at: AtomicI64,
}

impl TestClock {
    fn now(&self) -> i64 {
        match self.frozen_at.load(Ordering::SeqCst) {
            0 => now_ms() + self.skew_ms.load(Ordering::SeqCst),
            frozen => frozen,
        }
    }

    /// Stands still at `ms`.
    pub fn freeze(&self, ms: i64) {
        self.frozen_at.store(ms, Ordering::SeqCst);
    }

    /// Moves a frozen clock forward by `ms` (or a running one's skew).
    pub fn advance(&self, ms: i64) {
        if self.frozen_at.load(Ordering::SeqCst) == 0 {
            self.skew_ms.fetch_add(ms, Ordering::SeqCst);
        } else {
            self.frozen_at.fetch_add(ms, Ordering::SeqCst);
        }
    }

    /// Runs `ms` ahead of (or, negative, behind) the system clock, and keeps running.
    pub fn skew(&self, ms: i64) {
        self.frozen_at.store(0, Ordering::SeqCst);
        self.skew_ms.store(ms, Ordering::SeqCst);
    }
}

/// A mock Tauri app with every registered command, on an in-memory database migrated with every
/// Module. Device files and backups go to a temp folder that is removed on drop.
pub struct TestApp {
    // Field order matters: the app (and its database) drops before the folder.
    window: WebviewWindow<MockRuntime>,
    app: tauri::App<MockRuntime>,
    clock: Arc<TestClock>,
    _dir: TempDir,
}

impl TestApp {
    /// Builds the app. Panics on failure; this is test setup.
    pub fn new() -> Self {
        Self::upgrading(|_| {}, DeviceSettings::default())
    }

    /// An app with Sync switched on, as a device that has paired would be.
    pub fn syncing() -> Self {
        let mut device = DeviceSettings::default();
        device.sync.enabled = true;
        Self::upgrading(|_| {}, device)
    }

    /// Like [`new`](Self::new), for an install that already has data: `seed` writes to the
    /// freshly migrated database and `device` is what `device.toml` held, then the Modules'
    /// startup work runs as it does when the app starts.
    pub fn upgrading(seed: impl FnOnce(&db::Connection), device: DeviceSettings) -> Self {
        Self::boot(|_| {}, seed, device)
    }

    /// An install made by the previous release: `old` builds the database as that release left
    /// it (before any migration of this one runs), then the app starts on it.
    pub fn legacy(old: impl FnOnce(&mut db::Connection), device: DeviceSettings) -> Self {
        Self::boot(old, |_| {}, device)
    }

    #[allow(clippy::unwrap_used, clippy::expect_used)]
    fn boot(
        old: impl FnOnce(&mut db::Connection),
        seed: impl FnOnce(&db::Connection),
        device: DeviceSettings,
    ) -> Self {
        let dir = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::resolve(Environment::Production, dir.path(), None);

        let modules: Modules = Arc::new(modules());
        let module_refs: Vec<&dyn Module> = modules.iter().map(AsRef::as_ref).collect();
        let mut conn = db::open_in_memory().unwrap();
        // The files sit in the app's data folder, as they do beside the real database.
        db::set_attachments_dir(&conn, paths.attachments_dir.clone()).unwrap();
        let clock = Arc::new(TestClock::default());
        let source = Arc::clone(&clock);
        db::set_time_source(&conn, Arc::new(move || source.now())).unwrap();
        old(&mut conn);
        let report = db::migrate::run(&mut conn, &module_refs, &paths.backup_dir).unwrap();
        seed(&conn);
        let device = Arc::new(DeviceStore::new(paths.device_file(), device));
        for module in modules.iter() {
            module.on_startup(&mut conn, &device, &report).unwrap();
        }

        let bus = EventBus::new();
        let widgets = Arc::new(WidgetSignal::silent());
        crate::widget::signal::follow_settings(&bus, &widgets);
        let sync = SyncRuntime::new();
        let ai = crate::ai::AiRuntime::new(paths.config_dir.join(crate::AI_KEYS_DIR));
        let state = AppState {
            env: Environment::Production,
            db: Mutex::new(conn),
            settings: settings_store(&modules, &bus, &device),
            device,
            paths,
            log: LogHandle::detached(),
            widgets: Arc::clone(&widgets),
            sync,
            power: crate::sync_power::Power::with_grace(std::time::Duration::from_millis(600)),
            live_network: false,
            modules,
            bus: bus.clone(),
            ai,
        };
        // As at app start: services run only if the device file says Sync is on.
        state.sync.reconcile(state.device.get().sync.enabled);

        let app = mock_builder()
            .invoke_handler(invoke_handler_for!(MockRuntime))
            .manage(state)
            .manage(crate::links::PendingLinks::default())
            .build(mock_context(noop_assets()))
            .unwrap();
        // Typed events can only be emitted once mounted, as in the real app.
        specta_builder_for!(MockRuntime).mount_events(&app);
        {
            let state = app.state::<AppState>();
            crate::watch_change_log(&lock(&state.db), &state.sync, app.handle().clone()).unwrap();
        }
        crate::follow_remote(&bus, app.handle().clone(), &widgets);
        // As in `setup`: Settings changes reach the UI as a typed event.
        let handle = app.handle().clone();
        bus.subscribe(move |event: &mnemora_core::events::SettingsChanged| {
            let _ = tauri_specta::Event::emit(&SettingsChangedEvent(event.clone()), &handle);
        });
        let window = WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
            .build()
            .unwrap();
        Self {
            window,
            app,
            clock,
            _dir: dir,
        }
    }

    /// Invokes `command` (`snake_case` name) with JSON `args` keyed by parameter name, as the UI
    /// would. `Ok` is the response deserialised into `T`; `Err` is the serialised `AppError`
    /// (`{code, message, details}`).
    #[allow(clippy::unwrap_used)]
    pub fn invoke<T: DeserializeOwned>(&self, command: &str, args: Value) -> Result<T, Value> {
        let request = InvokeRequest {
            cmd: command.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: if cfg!(any(windows, target_os = "android")) {
                "http://tauri.localhost"
            } else {
                "tauri://localhost"
            }
            .parse()
            .unwrap(),
            body: InvokeBody::Json(args),
            headers: HeaderMap::default(),
            invoke_key: INVOKE_KEY.to_string(),
        };
        get_ipc_response(&self.window, request).map(|body| body.deserialize().unwrap())
    }

    /// Calls a raw-body command as the screen does: `bytes` is the body, `headers` are pairs.
    #[allow(clippy::unwrap_used)]
    pub fn invoke_raw<T: DeserializeOwned>(
        &self,
        command: &str,
        bytes: Vec<u8>,
        headers: &[(&str, &str)],
    ) -> Result<T, Value> {
        let mut map = HeaderMap::default();
        for (key, value) in headers {
            map.insert(
                tauri::http::header::HeaderName::from_bytes(key.as_bytes()).unwrap(),
                value.parse().unwrap(),
            );
        }
        let request = InvokeRequest {
            cmd: command.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: "tauri://localhost".parse().unwrap(),
            body: InvokeBody::Raw(bytes),
            headers: map,
            invoke_key: INVOKE_KEY.to_string(),
        };
        get_ipc_response(&self.window, request).map(|body| body.deserialize().unwrap())
    }

    /// Imports pasted bytes the way the screen does (`attachment_import_bytes`).
    pub fn import_bytes(
        &self,
        name: &str,
        mime: Option<&str>,
        bytes: Vec<u8>,
    ) -> Result<Value, Value> {
        self.invoke_raw(
            "attachment_import_bytes",
            bytes,
            &[("x-name", name), ("x-mime", mime.unwrap_or(""))],
        )
    }

    /// Saves one Setting, as the Settings screen would: `key` is the full `module.key`.
    #[allow(clippy::unwrap_used)]
    pub fn set_pref(&self, key: &str, value: Value) {
        self.invoke::<()>(
            "settings_save",
            serde_json::json!({ "changes": [{ "key": key, "value": value }] }),
        )
        .unwrap();
    }

    /// Installs the Provider the AI Module asks from now on (a scripted one in tests).
    pub fn set_ai_provider(&self, provider: Arc<dyn mnemora_harness::Provider>) {
        self.state().ai.set_provider(provider);
    }

    /// Every AI run event this app emits, from now on, in order.
    pub fn ai_events(&self) -> std::sync::mpsc::Receiver<crate::AiRunEvent> {
        let (sink, events) = std::sync::mpsc::channel();
        tauri_specta::Event::listen(
            &self.handle(),
            move |e: tauri_specta::TypedEvent<crate::AiRunEvent>| {
                let _ = sink.send(e.payload);
            },
        );
        events
    }

    /// The app's handle: what the Todo widget's bridge uses when the app is alive.
    pub fn handle(&self) -> tauri::AppHandle<MockRuntime> {
        self.app.handle().clone()
    }

    /// How many times the Todo widget has been told that Todo changed.
    pub fn widget_signals(&self) -> u32 {
        self.app.state::<AppState>().widgets.sent()
    }

    /// This app's wall clock: freeze, advance or skew it to simulate a device whose time differs.
    pub fn clock(&self) -> &TestClock {
        &self.clock
    }

    /// This install's device id, as `device.toml` holds it.
    pub fn device_id(&self) -> String {
        self.app.state::<AppState>().device.device_id()
    }

    /// The folder this app's database backups go to (it may not exist yet).
    pub fn backup_dir(&self) -> std::path::PathBuf {
        self.app.state::<AppState>().paths.backup_dir.clone()
    }

    /// What Sync has running: all zeros while Sync is off.
    pub fn sync_probe(&self) -> RuntimeProbe {
        self.app.state::<AppState>().sync.probe()
    }

    pub(crate) fn state(&self) -> tauri::State<'_, AppState> {
        self.app.state::<AppState>()
    }

    /// Runs `f` on the database, for assertions about state no command exposes (the change log).
    pub fn with_db<R>(&self, f: impl FnOnce(&Connection) -> R) -> R {
        f(&lock(&self.app.state::<AppState>().db))
    }

    /// Runs `f` with the database connection, for what needs `&mut` (a transaction).
    pub fn with_db_mut<R>(&self, f: impl FnOnce(&mut Connection) -> R) -> R {
        f(&mut lock(&self.app.state::<AppState>().db))
    }

    /// What the app does at every start, after the Modules' own startup work: no editor
    /// survives, and what was held back for one is merged. Call after dropping the Modules'
    /// holds with [`run_startup`](Self::run_startup) of the core Module, or as is.
    pub fn restart(&self) {
        let state = self.app.state::<AppState>();
        for module in state.modules.iter() {
            module
                .on_startup(
                    &mut lock(&state.db),
                    &state.device,
                    &MigrationReport::default(),
                )
                .unwrap();
        }
        crate::editing::release_at_start(
            &mut lock(&state.db),
            &state.modules,
            &state.device.device_id(),
        );
    }

    /// Runs a Module's startup work again, as an app restart would (nothing newly migrated).
    #[allow(clippy::unwrap_used)]
    pub fn run_startup(&self, module: &dyn Module) {
        let state = self.app.state::<AppState>();
        module
            .on_startup(
                &mut lock(&state.db),
                &state.device,
                &MigrationReport::default(),
            )
            .unwrap();
    }
}

/// Several devices, each a [`TestApp`] with Sync on, a clock frozen at the same instant and its
/// own database, that can be synced pairwise through the sync crate's in-memory transport. Tests
/// make changes with the real commands on each device, sync, and read back through commands.
///
/// All clocks start frozen at [`Cluster::START`]: a test that needs one device's change to be
/// the newer one advances that device's clock (`cluster[i].clock().advance(..)`). Two changes on
/// the same millisecond are ordered by the clock's counter, then by device id.
pub struct Cluster {
    devices: Vec<TestApp>,
    /// Bytes of a file in one chunk, when a test wants them small.
    blob_chunk: std::cell::Cell<Option<usize>>,
}

impl Cluster {
    /// The instant every device's clock starts at.
    pub const START: i64 = 1_800_000_000_000;

    /// `n` devices.
    pub fn new(n: usize) -> Self {
        let devices: Vec<TestApp> = (0..n).map(|_| TestApp::syncing()).collect();
        for d in &devices {
            d.clock().freeze(Self::START);
        }
        Self {
            devices,
            blob_chunk: std::cell::Cell::default(),
        }
    }

    /// A cluster of devices built by the caller (some with Sync off, for instance). Their clocks
    /// are frozen at [`Cluster::START`] too.
    pub fn from_devices(devices: Vec<TestApp>) -> Self {
        for d in &devices {
            d.clock().freeze(Self::START);
        }
        Self {
            devices,
            blob_chunk: std::cell::Cell::default(),
        }
    }

    /// Runs one exchange between devices `a` and `b`, each end over its own database. The line
    /// is cut after `cut_after` messages when given. Returns what each side moved.
    pub fn try_sync(
        &self,
        a: usize,
        b: usize,
        cut_after: Option<usize>,
    ) -> Result<(SessionStats, SessionStats), SyncError> {
        assert_ne!(a, b, "a device does not sync with itself");
        let (app_a, app_b) = (&self.devices[a], &self.devices[b]);
        let (state_a, state_b) = (app_a.state(), app_b.state());
        let (db_a, db_b) = (lock(&state_a.db), lock(&state_b.db));
        let session_a = state_a
            .sync
            .session(
                &db_a,
                Registry::new(Arc::clone(&state_a.modules)),
                state_a.bus.clone(),
            )?
            .named(&device_name(&state_a));
        let session_b = state_b
            .sync
            .session(
                &db_b,
                Registry::new(Arc::clone(&state_b.modules)),
                state_b.bus.clone(),
            )?
            .named(&device_name(&state_b));
        let (ta, tb, link) = memory::pair();
        if let Some(n) = cut_after {
            link.cut_after(n);
        }
        let (mut ea, mut eb) = (Endpoint::new(session_a, ta), Endpoint::new(session_b, tb));
        if let Some(bytes) = self.blob_chunk.get() {
            ea = ea.with_blob_chunk(bytes);
            eb = eb.with_blob_chunk(bytes);
        }
        let done = pump((&mut ea, &db_a), (&mut eb, &db_b));
        done.map(|()| (ea.session().stats().clone(), eb.session().stats().clone()))
    }

    /// Makes files travel in chunks of `bytes` (so a small test file takes several).
    pub fn blob_chunk(&self, bytes: usize) {
        self.blob_chunk.set(Some(bytes));
    }

    /// Runs one exchange between `a` and `b`; panics if it fails.
    #[allow(clippy::unwrap_used)]
    pub fn sync(&self, a: usize, b: usize) -> (SessionStats, SessionStats) {
        self.try_sync(a, b, None).unwrap()
    }

    /// Syncs every pair twice over, so that changes have travelled through any path.
    pub fn sync_all(&self) {
        for _ in 0..2 {
            for a in 0..self.devices.len() {
                for b in (a + 1)..self.devices.len() {
                    self.sync(a, b);
                }
            }
        }
    }
}

/// The name a device signs its Activity with.
fn device_name(state: &AppState) -> String {
    state
        .device
        .get()
        .sync
        .name
        .unwrap_or_else(mnemora_sync::default_device_name)
}

impl std::ops::Index<usize> for Cluster {
    type Output = TestApp;

    fn index(&self, device: usize) -> &TestApp {
        &self.devices[device]
    }
}

/// A Task's or Entry's History through `activity_item`: every row of it, newest first, as
/// `(kind, line)`. An item that does not exist has none; any other error is the error's `code`.
pub fn history_rows(
    app: &TestApp,
    module: &str,
    entity: &str,
    id: &Value,
) -> Result<Vec<(String, String)>, Value> {
    let page: Value = app
        .invoke(
            "activity_item",
            serde_json::json!({
                "item": { "module": module, "entity": entity, "id": id },
                "cursor": null, "limit": 200, "zone": "UTC",
            }),
        )
        .map_err(|e: Value| e["code"].clone())?;
    Ok(page["days"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|d| d["rows"].as_array().cloned().unwrap_or_default())
        .map(|r| {
            (
                r["kind"].as_str().unwrap_or_default().to_owned(),
                r["line"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect())
}

/// A Task's History lines, newest first (see [`history_rows`]).
pub fn task_history(app: &TestApp, id: &Value) -> Vec<(String, String)> {
    history_rows(app, "todo", "task", id).unwrap()
}

/// The Tasks of a grouped view's `groups`, flattened in order. Overdue is left out (see
/// `overdue_of`), so for Today this is what is due today.
pub fn tasks_of(view: &Value) -> Value {
    flatten(view, false)
}

/// The Tasks in a grouped view's Overdue group.
pub fn overdue_of(view: &Value) -> Value {
    flatten(view, true)
}

/// The Tasks of an Inbox view that count toward the Inbox: groups that are not "No date, in a
/// List".
pub fn inbox_tasks_of(view: &Value) -> Value {
    let tasks = view["groups"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|g| g["key"]["kind"] != "no_date_in_list")
        .flat_map(|g| g["tasks"].as_array().cloned().unwrap_or_default());
    Value::Array(tasks.collect())
}

fn flatten(view: &Value, overdue: bool) -> Value {
    let tasks = view["groups"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|g| (g["key"]["kind"] == "overdue") == overdue)
        .flat_map(|g| g["tasks"].as_array().cloned().unwrap_or_default());
    Value::Array(tasks.collect())
}

/// Stamps every closed Task as closed at noon UTC on `date`. Completing stamps the real clock,
/// which is never inside a pinned test day, so tests that read the Done window pin it here.
pub fn close_all_on(app: &TestApp, date: &str) {
    app.with_db(|c| {
        c.execute(
            "UPDATE todo_tasks SET closed_at = CAST(strftime('%s', ?1 || ' 12:00:00') AS INTEGER) * 1000
             WHERE state <> 'open'",
            [date],
        )
        .unwrap();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_app_is_its_own_device_and_keeps_its_id_across_restarts() {
        let a = TestApp::new();
        let b = TestApp::new();
        assert_ne!(a.device_id(), b.device_id());
        let saved = DeviceSettings {
            device_id: Some(a.device_id()),
            ..DeviceSettings::default()
        };
        let restarted = TestApp::upgrading(|_| {}, saved);
        assert_eq!(restarted.device_id(), a.device_id());
    }

    #[test]
    fn records_are_stamped_with_the_apps_device_and_its_controllable_clock() {
        let app = TestApp::new();
        app.clock().freeze(1_800_000_000_000);
        app.invoke::<Value>("todo_list_create", serde_json::json!({ "name": "Work" }))
            .unwrap();
        app.clock().advance(5_000);
        app.invoke::<Value>("todo_list_create", serde_json::json!({ "name": "Home" }))
            .unwrap();
        let rows: Vec<(String, i64)> = app.with_db(|c| {
            c.prepare("SELECT origin_device, hlc_ms FROM change_log ORDER BY seq")
                .unwrap()
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .unwrap()
                .map(Result::unwrap)
                .collect()
        });
        assert_eq!(
            rows,
            vec![
                (app.device_id(), 1_800_000_000_000),
                (app.device_id(), 1_800_000_005_000)
            ]
        );
    }

    #[test]
    fn a_skewed_clock_runs_ahead_of_the_system_clock() {
        let app = TestApp::new();
        app.clock().skew(3_600_000);
        app.invoke::<Value>("todo_list_create", serde_json::json!({ "name": "Work" }))
            .unwrap();
        let ms: i64 = app.with_db(|c| {
            c.query_row("SELECT hlc_ms FROM change_log", [], |r| r.get(0))
                .unwrap()
        });
        assert!(ms >= now_ms() + 3_500_000, "an hour ahead: {ms}");
    }
}
