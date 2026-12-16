//! Device-only values stored in `device.toml` (never synced, never in the database).

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use specta::Type;

use crate::error::{AppError, AppResult, ErrorCode};
use crate::util::new_id;

/// Last known window geometry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default)]
pub struct WindowState {
    /// Inner width in logical pixels.
    pub w: u32,
    /// Inner height in logical pixels.
    pub h: u32,
    /// Left edge, if ever saved.
    pub x: Option<i32>,
    /// Top edge, if ever saved.
    pub y: Option<i32>,
    /// Whether the window was maximized.
    pub maximized: bool,
}

impl Default for WindowState {
    fn default() -> Self {
        Self {
            w: 1200,
            h: 780,
            x: None,
            y: None,
            maximized: false,
        }
    }
}

/// Sidebar layout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default)]
pub struct SidebarState {
    /// Expanded width in pixels (200 to 360).
    pub width: u32,
    /// Collapsed to the icon rail.
    pub rail: bool,
}

impl Default for SidebarState {
    fn default() -> Self {
        Self {
            width: 248,
            rail: false,
        }
    }
}

/// Look and feel (ADR 0005, amended): per device so a phone and a Mac can look different. Each
/// field is `None` until chosen on this device, and then the registered default of its Setting
/// applies; that is how an upgrade tells "never saved" from "saved the default". Values are
/// validated by the Setting's own validator on the way in, never here.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default)]
pub struct LookAndFeel {
    /// `system`, `light`, `dark` or `oled`.
    pub theme: Option<String>,
    /// `comfortable` or `compact`.
    pub density: Option<String>,
    /// `s`, `m` or `l`.
    pub text_size: Option<String>,
    /// `serif` or `sans`: the font of content text across the app.
    pub font: Option<String>,
    /// `narrow`, `default` or `wide`: how wide the centred column of every page is.
    pub page_width: Option<String>,
    /// Turn animations off.
    pub reduce_motion: Option<bool>,
    /// Ids of the phone tab bar's tabs, in order.
    pub phone_tabs: Option<Vec<String>>,
    /// The tabs were saved from Settings (an upgrade only pins them).
    pub phone_tabs_edited: Option<bool>,
    /// The Activity page's filters, as the JSON the page keeps them in.
    pub activity_filters: Option<String>,
    /// The Activity page's first-open explainer was dismissed on this device.
    pub activity_explainer_seen: Option<bool>,
}

/// The `core` keys that live in [`LookAndFeel`] instead of the `settings` table.
pub const LOOK_KEYS: [&str; 10] = [
    "theme",
    "density",
    "text_size",
    "font",
    "page_width",
    "reduce_motion",
    "phone_tabs",
    "phone_tabs_edited",
    "activity_filters",
    "activity_explainer_seen",
];

impl LookAndFeel {
    /// The saved value of `key` (a [`LOOK_KEYS`] name) as JSON, or `None` when never saved.
    pub fn get(&self, key: &str) -> Option<Value> {
        match key {
            "theme" => self.theme.as_ref().map(|v| json!(v)),
            "density" => self.density.as_ref().map(|v| json!(v)),
            "text_size" => self.text_size.as_ref().map(|v| json!(v)),
            "font" => self.font.as_ref().map(|v| json!(v)),
            "page_width" => self.page_width.as_ref().map(|v| json!(v)),
            "reduce_motion" => self.reduce_motion.map(|v| json!(v)),
            "phone_tabs" => self.phone_tabs.as_ref().map(|v| json!(v)),
            "phone_tabs_edited" => self.phone_tabs_edited.map(|v| json!(v)),
            "activity_filters" => self.activity_filters.as_ref().map(|v| json!(v)),
            "activity_explainer_seen" => self.activity_explainer_seen.map(|v| json!(v)),
            _ => None,
        }
    }

    /// Saves `value` for `key`. False (and nothing changed) for an unknown key or a value of
    /// the wrong JSON type; the caller has already validated the value's content.
    pub fn set(&mut self, key: &str, value: &Value) -> bool {
        let text = || value.as_str().map(str::to_owned);
        match key {
            "theme" => text().map(|v| self.theme = Some(v)).is_some(),
            "density" => text().map(|v| self.density = Some(v)).is_some(),
            "text_size" => text().map(|v| self.text_size = Some(v)).is_some(),
            "font" => text().map(|v| self.font = Some(v)).is_some(),
            "page_width" => text().map(|v| self.page_width = Some(v)).is_some(),
            "reduce_motion" => value
                .as_bool()
                .map(|v| self.reduce_motion = Some(v))
                .is_some(),
            "phone_tabs_edited" => value
                .as_bool()
                .map(|v| self.phone_tabs_edited = Some(v))
                .is_some(),
            "activity_filters" => text().map(|v| self.activity_filters = Some(v)).is_some(),
            "activity_explainer_seen" => value
                .as_bool()
                .map(|v| self.activity_explainer_seen = Some(v))
                .is_some(),
            "phone_tabs" => value
                .as_array()
                .and_then(|a| {
                    a.iter()
                        .map(|t| t.as_str().map(str::to_owned))
                        .collect::<Option<Vec<_>>>()
                })
                .map(|v| self.phone_tabs = Some(v))
                .is_some(),
            _ => false,
        }
    }
}

/// The Sync Module's choices for this device (ADR 0017). Never synced: each device decides for
/// itself whether it talks to the network, so the on/off switch is a Device setting, not a
/// Preference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default)]
// Five independent switches in a settings file; an enum per switch would only add noise.
#[allow(clippy::struct_excessive_bools)]
pub struct SyncDevice {
    /// Sync is on. Off (the default) means nothing runs: no listener, no discovery, no tasks.
    pub enabled: bool,
    /// What the other devices call this one; `None` until Sync is first turned on.
    pub name: Option<String>,
    /// Sync when devices are around and after changes. Off: only "Sync now".
    pub automatic: bool,
    /// Phone only: reach devices over Tailscale away from Wi-Fi.
    pub mobile_data: bool,
    /// Advertise on the local network so paired devices find this one.
    pub visible: bool,
    /// "New conflicts: Show a toast" instead of Quietly (the default): per device, so the Mac can
    /// say so at once while the phone stays calm.
    pub toast_conflicts: bool,
}

impl Default for SyncDevice {
    fn default() -> Self {
        Self {
            enabled: false,
            name: None,
            automatic: true,
            mobile_data: false,
            visible: true,
            toast_conflicts: false,
        }
    }
}

/// The AI Module's Reflections on this device (ADR 0005). A Provider belongs to one device, so the
/// switch and the Provider and Model that make Reflections are Device settings, never synced.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default)]
pub struct ReflectionsDevice {
    /// Make Reflections by themselves on this device. Off by default.
    pub enabled: bool,
    /// The Provider that makes them; `None` follows the Provider used last.
    pub provider_id: Option<String>,
    /// The Model that makes them; `None` follows the Model used last.
    pub model: Option<String>,
}

/// Everything stored per device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default)]
pub struct DeviceSettings {
    /// Random id of this install in this Environment (a `UUIDv7`), made on first run and then
    /// stable. `None` until [`DeviceStore::device_id`] first needs it.
    pub device_id: Option<String>,
    /// Custom data folder; `None` means the platform default.
    pub data_dir: Option<String>,
    /// Window geometry.
    pub window: WindowState,
    /// Sidebar layout.
    pub sidebar: SidebarState,
    /// `tracing` level: error, warn, info, debug or trace.
    pub log_level: String,
    /// Spellcheck in every text field. Per device: input methods and dictionaries differ.
    pub spellcheck: bool,
    /// Theme, density, text size, reduce motion and phone tabs.
    pub look: LookAndFeel,
    /// The Sync Module's choices for this device.
    pub sync: SyncDevice,
    /// The AI Module's Reflections on this device.
    pub reflections: ReflectionsDevice,
}

impl Default for DeviceSettings {
    fn default() -> Self {
        Self {
            device_id: None,
            data_dir: None,
            window: WindowState::default(),
            sidebar: SidebarState::default(),
            log_level: "info".to_owned(),
            spellcheck: true,
            look: LookAndFeel::default(),
            sync: SyncDevice::default(),
            reflections: ReflectionsDevice::default(),
        }
    }
}

impl DeviceSettings {
    /// Loads from `path`. A missing file yields defaults silently; a corrupt one is
    /// logged and also yields defaults, so a bad edit can never block startup.
    pub fn load(path: &Path) -> Self {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Self::default(),
            Err(e) => {
                tracing::warn!(path = %path.display(), error = %e, "device settings unreadable, using defaults");
                return Self::default();
            }
        };
        toml::from_str(&text).unwrap_or_else(|e| {
            tracing::warn!(path = %path.display(), error = %e, "device settings corrupt, using defaults");
            Self::default()
        })
    }

    /// Saves atomically (temp file in the same directory, then rename).
    pub fn save(&self, path: &Path) -> AppResult<()> {
        let text = toml::to_string_pretty(self).map_err(|e| {
            AppError::new(ErrorCode::Internal, "Could not encode device settings").with_details(e)
        })?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        // Same directory as the target so the rename never crosses filesystems.
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    /// The data-dir override as a path.
    pub fn data_dir_override(&self) -> Option<PathBuf> {
        self.data_dir
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
    }
}

/// `device.toml` held in memory, written through on every change.
pub struct DeviceStore {
    path: PathBuf,
    inner: Mutex<DeviceSettings>,
}

impl DeviceStore {
    /// Wraps already-loaded settings that live at `path`.
    pub fn new(path: PathBuf, settings: DeviceSettings) -> Self {
        Self {
            path,
            inner: Mutex::new(settings),
        }
    }

    /// A copy of the current settings.
    pub fn get(&self) -> DeviceSettings {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// This install's id. The first call makes and saves it (an unsaved id would change on the
    /// next start, so a failed write is logged and the session still uses the new one).
    pub fn device_id(&self) -> String {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(id) = &guard.device_id {
            return id.clone();
        }
        let id = new_id();
        guard.device_id = Some(id.clone());
        if let Err(e) = guard.save(&self.path) {
            tracing::warn!(error = %e, "could not save the new device id");
        }
        id
    }

    /// Applies `change` and saves atomically. The in-memory copy is updated even if the
    /// write fails, so the session stays consistent; the error is still reported.
    pub fn update(&self, change: impl FnOnce(&mut DeviceSettings)) -> AppResult<()> {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        change(&mut guard);
        guard.save(&self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_gives_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let s = DeviceSettings::load(&dir.path().join("device.toml"));
        assert_eq!(s, DeviceSettings::default());
        assert_eq!(s.log_level, "info");
        assert!(s.spellcheck, "spellcheck is on by default");
        assert_eq!((s.window.w, s.window.h), (1200, 780));
    }

    #[test]
    fn save_then_load_round_trips_and_creates_parents() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested/config/device.toml");
        let mut s = DeviceSettings::default();
        s.sidebar.width = 300;
        s.sidebar.rail = true;
        s.window = WindowState {
            w: 900,
            h: 700,
            x: Some(-20),
            y: Some(40),
            maximized: true,
        };
        s.data_dir = Some("/somewhere".into());
        s.save(&path).unwrap();
        assert_eq!(DeviceSettings::load(&path), s);
        assert_eq!(s.data_dir_override(), Some(PathBuf::from("/somewhere")));
    }

    #[test]
    fn partial_file_fills_missing_fields_with_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("device.toml");
        std::fs::write(&path, "log_level = \"debug\"\n[sidebar]\nrail = true\n").unwrap();
        let s = DeviceSettings::load(&path);
        assert_eq!(s.log_level, "debug");
        assert!(s.sidebar.rail);
        assert_eq!(s.sidebar.width, SidebarState::default().width);
        assert_eq!(s.window, WindowState::default());
        assert!(s.spellcheck, "a file from before the flag keeps it on");
    }

    #[test]
    fn device_id_is_made_once_saved_and_stable_across_restarts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("device.toml");
        let first = DeviceStore::new(path.clone(), DeviceSettings::load(&path));
        let id = first.device_id();
        assert_eq!(id.len(), 36);
        assert_eq!(first.device_id(), id, "same on every call");
        let restarted = DeviceStore::new(path.clone(), DeviceSettings::load(&path));
        assert_eq!(restarted.device_id(), id, "same after a restart");
        let other = tempfile::tempdir().unwrap();
        let other_path = other.path().join("device.toml");
        let other_env = DeviceStore::new(other_path.clone(), DeviceSettings::load(&other_path));
        assert_ne!(
            other_env.device_id(),
            id,
            "another Environment is another device"
        );
    }

    #[test]
    fn corrupt_file_falls_back_to_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("device.toml");
        std::fs::write(&path, "this is = = not toml [[[").unwrap();
        assert_eq!(DeviceSettings::load(&path), DeviceSettings::default());
    }

    #[test]
    fn save_leaves_no_temp_file_behind() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("device.toml");
        DeviceSettings::default().save(&path).unwrap();
        let names: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["device.toml"]);
    }

    #[test]
    fn empty_data_dir_string_means_no_override() {
        let s = DeviceSettings {
            data_dir: Some(String::new()),
            ..DeviceSettings::default()
        };
        assert_eq!(s.data_dir_override(), None);
    }

    #[test]
    fn look_and_feel_is_unset_until_chosen_and_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("device.toml");
        assert_eq!(DeviceSettings::default().look.get("theme"), None);
        let mut s = DeviceSettings::default();
        assert!(s.look.set("theme", &json!("oled")));
        assert!(s.look.set("reduce_motion", &json!(true)));
        assert!(s.look.set("phone_tabs", &json!(["home", "todo"])));
        assert!(!s.look.set("theme", &json!(3)), "wrong type is refused");
        assert!(!s.look.set("bogus", &json!("x")));
        s.save(&path).unwrap();
        let back = DeviceSettings::load(&path);
        assert_eq!(back.look.get("theme"), Some(json!("oled")));
        assert_eq!(back.look.get("reduce_motion"), Some(json!(true)));
        assert_eq!(back.look.get("phone_tabs"), Some(json!(["home", "todo"])));
        assert_eq!(back.look.get("density"), None, "unchosen stays unset");
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains("density"), "{text}");
    }

    #[test]
    fn sync_is_off_and_nameless_until_chosen_and_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("device.toml");
        let fresh = DeviceSettings::default().sync;
        assert!(!fresh.enabled, "Sync is off by default");
        assert_eq!(fresh.name, None);
        assert!(fresh.automatic && fresh.visible && !fresh.mobile_data);
        assert!(!fresh.toast_conflicts, "new conflicts arrive quietly");
        // A file from before Sync has no [sync] table at all.
        std::fs::write(&path, "log_level = \"debug\"\n").unwrap();
        assert_eq!(DeviceSettings::load(&path).sync, fresh);
        let mut s = DeviceSettings::default();
        s.sync.enabled = true;
        s.sync.name = Some("Studio Mac".into());
        s.sync.mobile_data = true;
        s.save(&path).unwrap();
        assert_eq!(DeviceSettings::load(&path).sync, s.sync);
    }

    #[test]
    fn reflections_are_off_and_follow_the_last_used_model_until_chosen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("device.toml");
        std::fs::write(&path, "log_level = \"debug\"\n").unwrap();
        let fresh = DeviceSettings::load(&path).reflections;
        assert!(!fresh.enabled, "Reflections are off by default");
        assert_eq!((fresh.provider_id, fresh.model), (None, None));
        let mut s = DeviceSettings::default();
        s.reflections.enabled = true;
        s.reflections.provider_id = Some("p1".into());
        s.reflections.model = Some("claude-haiku".into());
        s.save(&path).unwrap();
        assert_eq!(DeviceSettings::load(&path).reflections, s.reflections);
    }

    #[test]
    fn a_file_from_before_look_and_feel_has_none_set() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("device.toml");
        std::fs::write(&path, "log_level = \"debug\"\n").unwrap();
        let s = DeviceSettings::load(&path);
        assert_eq!(s.look, LookAndFeel::default());
        for key in LOOK_KEYS {
            assert_eq!(s.look.get(key), None, "{key}");
        }
    }
}
