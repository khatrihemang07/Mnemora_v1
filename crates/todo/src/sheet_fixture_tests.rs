//! The words and rules of the Todo widget's Task sheet, run against the same cases as the app's
//! (`src/modules/todo/task-sheet.fixture.test.ts`).

use std::collections::HashMap;

use serde_json::{Value, json};

use crate::markdown::parse_inline;
use crate::sheet_edit::{toggle_line, unchanged_ranges};
use crate::sheet_text::{self, Clock};
use crate::understood::{Held, mark_title, title_marks};
use crate::widget_text::TimeFormat;

const FIXTURE: &str = include_str!("../../../src/lib/ipc/fixtures/task-sheet.json");

fn cases(name: &str) -> Vec<Value> {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    fixture[name].as_array().unwrap().clone()
}

fn text<'a>(case: &'a Value, key: &str) -> &'a str {
    case[key].as_str().unwrap()
}

#[test]
fn times_of_day_are_stamped_as_the_app_stamps_them() {
    for c in cases("stamps") {
        let clock = Clock {
            today: text(&c, "today"),
            zone: "Asia/Kolkata",
            format: TimeFormat::from_setting(c["format"].as_str()),
        };
        let at = c["at"].as_i64().unwrap();
        assert_eq!(clock.stamp(at), text(&c, "stamp"), "{c}");
        assert_eq!(clock.day(at), text(&c, "day"), "{c}");
        assert_eq!(clock.comment(at), text(&c, "comment"), "{c}");
        assert_eq!(clock.created(at), text(&c, "created"), "{c}");
    }
}

#[test]
fn toasts_say_what_the_apps_say() {
    for c in cases("toasts") {
        let (title, next, today) = (text(&c, "title"), text(&c, "next"), text(&c, "today"));
        assert_eq!(
            sheet_text::completed(title, None, today),
            text(&c, "completed")
        );
        assert_eq!(
            sheet_text::completed(title, Some(next), today),
            text(&c, "completed_repeat")
        );
        assert_eq!(sheet_text::skipped(title, next, today), text(&c, "skipped"));
        assert_eq!(sheet_text::wont(title), text(&c, "wont"));
        assert_eq!(sheet_text::deleted(title), text(&c, "deleted"));
        assert_eq!(sheet_text::moved(c["list"].as_str()), text(&c, "moved"));
    }
}

#[test]
fn the_old_words_of_an_edited_title_are_found_as_the_app_finds_them() {
    for c in cases("unchanged_ranges") {
        let got: Vec<Value> = unchanged_ranges(text(&c, "old"), text(&c, "new"))
            .iter()
            .map(|r| json!([r.start, r.end]))
            .collect();
        assert_eq!(Value::from(got), c["ranges"], "{c}");
    }
}

#[test]
fn a_checklist_line_is_toggled_as_the_app_toggles_it() {
    for c in cases("toggle") {
        let line = usize::try_from(c["line"].as_u64().unwrap()).unwrap();
        assert_eq!(
            toggle_line(text(&c, "notes"), line).map(Value::from),
            c["out"].as_str().map(Value::from),
            "{c}"
        );
    }
}

#[test]
fn understood_words_are_underlined_as_the_app_underlines_them() {
    for c in cases("marks") {
        let f = &c["fields"];
        let held = Held {
            due_date: f["due_date"].as_str(),
            due_time: f["due_time"].as_str(),
            repeat: serde_json::from_value(if f["repeat_freq"].is_null() {
                Value::Null
            } else {
                json!({
                    "freq": f["repeat_freq"], "every": f["repeat_every"],
                    "days": f["repeat_days"], "mode": f["repeat_mode"],
                })
            })
            .unwrap(),
            priority: u32::try_from(f["priority"].as_u64().unwrap()).unwrap(),
            list_id: f["list_id"].as_str(),
        };
        let lists: HashMap<String, String> = serde_json::from_value(c["lists"].clone()).unwrap();
        let marks = title_marks(
            c["understood"].as_str(),
            &held,
            text(&c, "today"),
            TimeFormat::from_setting(c["format"].as_str()),
            |id| lists.get(id).cloned(),
        );
        let spans = mark_title(parse_inline(text(&c, "title")), &marks);
        assert_eq!(
            serde_json::to_value(spans).unwrap(),
            c["spans"],
            "{}",
            c["name"]
        );
    }
}
