//! How Preference records read as Activity (ADR 0008, 0021): kind `settings`, hidden unless
//! named. The item is the Preference (`module.key`); a row is a record that changed its value,
//! worded like "Week starts on Monday". Device settings are never logged, so never appear.

use rusqlite::Connection;
use serde_json::Value;

use super::ENTITY;
use crate::activity::text::excerpt;
use crate::activity::{Describer, ItemRef, KindSpec, Row, advance};
use crate::changelog::{self, EntityRecord};
use crate::error::AppResult;

/// The Module id Settings rows sit under.
pub const MODULE: &str = "settings";
/// What a Preference is called in an [`ItemRef`].
const ITEM: &str = "setting";
/// Longest text value a line quotes.
const QUOTE_CHARS: usize = 30;

const KINDS: &[KindSpec] = &[KindSpec {
    name: "settings",
    label: "Setting changed",
    hidden: true,
}];

/// Core's describer of Preferences.
pub(crate) struct SettingsActivity;

impl Describer for SettingsActivity {
    fn module(&self) -> &'static str {
        MODULE
    }

    fn kinds(&self) -> &'static [KindSpec] {
        KINDS
    }

    fn logs_under_own_id(&self) -> bool {
        false
    }

    fn item_of(&self, rec: &EntityRecord) -> Option<ItemRef> {
        (rec.entity == ENTITY).then(|| ItemRef {
            module: MODULE.to_owned(),
            entity: ITEM.to_owned(),
            id: rec.entity_id.clone(),
        })
    }

    fn describe(&self, conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>> {
        let key = item.id.split_once('.').map_or(item.id.as_str(), |(_, k)| k);
        let title = label_of(key);
        let mut rows = Vec::new();
        let mut before = Value::Null;
        let mut state = Value::Null;
        for record in changelog::read(conn, ENTITY, &item.id)? {
            // The author's value, not the snapshot: a record that lost to a newer write on this
            // device holds the winner's value in its snapshot, and every device must read the
            // same rows.
            state = advance(&state, &record);
            let value = state.get("value").cloned().unwrap_or(Value::Null);
            if value == before {
                continue;
            }
            rows.push(Row {
                title: title.clone(),
                ..Row::of_record(item, &record, "settings", line_of(key, &value))
            });
            before = value;
        }
        Ok(rows)
    }
}

/// `week_start` as a person names it: "Week starts on", or the key spaced out.
fn label_of(key: &str) -> String {
    match key {
        "week_start" => "Week starts on".to_owned(),
        "time_format" => "Time format".to_owned(),
        "date_format" => "Date format".to_owned(),
        "display_name" => "Display name".to_owned(),
        "disabled_modules" | "enabled_optional_modules" => "Modules".to_owned(),
        other => spaced(other),
    }
}

/// `parse_dates` as "Parse dates".
fn spaced(key: &str) -> String {
    let words = key.replace('_', " ");
    let mut chars = words.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// What the change reads as: "Week starts on Monday". A name or other free text is not quoted.
fn line_of(key: &str, value: &Value) -> String {
    let label = label_of(key);
    match (key, value.as_str()) {
        ("week_start", Some("mon")) => "Week starts on Monday".to_owned(),
        ("week_start", Some("sun")) => "Week starts on Sunday".to_owned(),
        ("time_format", Some("24h")) => "Time format 24-hour".to_owned(),
        ("time_format", Some("12h")) => "Time format 12-hour".to_owned(),
        ("date_format", Some("long")) => "Date format long".to_owned(),
        ("date_format", Some("short")) => "Date format short".to_owned(),
        ("date_format", Some("iso")) => "Date format ISO".to_owned(),
        ("display_name", _) => "Display name changed".to_owned(),
        ("disabled_modules" | "enabled_optional_modules", _) => {
            "Modules switched on or off".to_owned()
        }
        (_, Some(text)) if !text.is_empty() => {
            format!("{label}: {}", excerpt(text, QUOTE_CHARS))
        }
        _ => match value {
            Value::Bool(true) => format!("{label} on"),
            Value::Bool(false) => format!("{label} off"),
            _ => format!("{label} changed"),
        },
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::changelog::{Mark, Source, marked};
    use crate::db::{self, migrate};
    use crate::module::CoreModule;
    use crate::settings;

    fn migrated() -> Connection {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = db::open_in_memory().unwrap();
        migrate::run(&mut conn, &[&CoreModule], dir.path()).unwrap();
        conn
    }

    fn item(key: &str) -> ItemRef {
        ItemRef {
            module: MODULE.into(),
            entity: ITEM.into(),
            id: key.into(),
        }
    }

    fn save(conn: &Connection, module: &str, key: &str, value: &Value) {
        settings::record(conn, module, key, value, 1).unwrap();
    }

    #[test]
    fn a_changed_preference_reads_like_the_choice_made() {
        let conn = migrated();
        save(&conn, "core", "week_start", &json!("sun"));
        save(&conn, "core", "week_start", &json!("mon"));
        let rows = SettingsActivity
            .describe(&conn, &item("core.week_start"))
            .unwrap();
        let lines: Vec<&str> = rows.iter().map(|r| r.line.as_str()).collect();
        assert_eq!(lines, ["Week starts on Sunday", "Week starts on Monday"]);
        assert!(rows.iter().all(|r| r.kind == "settings"));
        assert_eq!(rows[0].title, "Week starts on");
        assert_eq!(rows[0].item, item("core.week_start"));
    }

    #[test]
    fn saving_the_same_value_again_is_not_a_change() {
        let conn = migrated();
        save(&conn, "core", "time_format", &json!("12h"));
        save(&conn, "core", "time_format", &json!("12h"));
        let rows = SettingsActivity
            .describe(&conn, &item("core.time_format"))
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].line, "Time format 12-hour");
    }

    #[test]
    fn a_name_is_never_quoted_and_other_keys_are_spaced_out() {
        let conn = migrated();
        save(&conn, "core", "display_name", &json!("Alex"));
        save(&conn, "todo", "parse_dates", &json!(false));
        let name = SettingsActivity
            .describe(&conn, &item("core.display_name"))
            .unwrap();
        assert_eq!(name[0].line, "Display name changed");
        let parse = SettingsActivity
            .describe(&conn, &item("todo.parse_dates"))
            .unwrap();
        assert_eq!(parse[0].line, "Parse dates off");
        assert_eq!(parse[0].title, "Parse dates");
    }

    #[test]
    fn a_change_the_app_made_is_automatic() {
        let conn = migrated();
        marked(Mark::AUTOMATIC, || {
            save(&conn, "core", "week_start", &json!("sun"));
        });
        let rows = SettingsActivity
            .describe(&conn, &item("core.week_start"))
            .unwrap();
        assert_eq!(rows[0].source, Some(Source::Automatic));
    }

    #[test]
    fn only_preference_records_are_settings_rows() {
        let conn = migrated();
        save(&conn, "core", "week_start", &json!("sun"));
        let found = changelog::read_when(&conn, None, 0, i64::MAX).unwrap();
        let item = SettingsActivity.item_of(&found[0]).unwrap();
        assert_eq!(item.id, "core.week_start");
        let mut other = found[0].clone();
        other.entity = "journal_entry".into();
        assert!(SettingsActivity.item_of(&other).is_none());
    }

    #[test]
    fn a_row_reads_the_value_its_author_set_not_the_one_a_newer_write_left_in_the_snapshot() {
        let conn = migrated();
        save(&conn, "core", "time_format", &json!("12h"));
        save(&conn, "core", "time_format", &json!("24h"));
        // What a device holds of a record that lost to a newer write: the winner's value.
        conn.execute(
            "UPDATE change_log SET snapshot = json_set(snapshot, '$.value', '24h')
             WHERE seq = (SELECT MIN(seq) FROM change_log WHERE entity = ?1)",
            [ENTITY],
        )
        .unwrap();
        let rows = SettingsActivity
            .describe(&conn, &item("core.time_format"))
            .unwrap();
        let lines: Vec<_> = rows.iter().map(|r| r.line.as_str()).collect();
        assert_eq!(lines, ["Time format 12-hour", "Time format 24-hour"]);
    }
}
