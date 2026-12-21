//! What the Todo widget's list shows of Sub-tasks (ADR 0029): parents only, with a `⤷ done/total`
//! count; a dated Sub-task in Today and Upcoming is a flat row that names its parent. Driven at
//! the bridge's JSON entry point against a temporary database (ADR 0009, ADR 0014).

use mnemora_core::db::Connection;
use serde_json::{Value, json};

use crate::widget_tests::{Phone, add, at, call};

const TODAY: &str = "2026-10-21";

fn sub(conn: &mut Connection, title: &str, parent: &str, date: Option<&str>) -> String {
    let when = date.map(|d| mnemora_todo::NewWhen {
        date: Some(d.into()),
        time: None,
        local: at(d),
    });
    let details = mnemora_todo::NewTaskDetails {
        parent_id: Some(parent.to_owned()),
        ..mnemora_todo::NewTaskDetails::default()
    };
    mnemora_todo::create_task(conn, title, None, when.as_ref(), Some(&details))
        .unwrap()
        .id
}

fn view(phone: &Phone, name: &str) -> Value {
    let reply = call(
        &phone.bridge(),
        &json!({ "method": "snapshot", "view": name,
                 "local": { "today": TODAY, "now": "14:05", "offset_min": 0 } }),
    );
    assert!(reply["ok"].is_object(), "{reply}");
    reply["ok"].clone()
}

/// Every row of the snapshot: `(title, child_done, child_total, parent_title)`.
fn rows(snap: &Value) -> Vec<(String, u64, u64, Option<String>)> {
    snap["groups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|g| g["rows"].as_array().unwrap().clone())
        .map(|r| {
            (
                r["title"].as_str().unwrap().to_owned(),
                r["child_done"].as_u64().unwrap(),
                r["child_total"].as_u64().unwrap(),
                r["parent_title"].as_str().map(str::to_owned),
            )
        })
        .collect()
}

fn row(
    title: &str,
    done: u64,
    total: u64,
    parent: Option<&str>,
) -> (String, u64, u64, Option<String>) {
    (title.to_owned(), done, total, parent.map(str::to_owned))
}

#[test]
fn inbox_and_all_show_parents_only_with_their_counts() {
    let (phone, mut conn) = Phone::migrated();
    let trip = add(&mut conn, "Trip", None, None, None, None).id;
    let book = sub(&mut conn, "Book flights", &trip, None);
    sub(&mut conn, "Pack", &trip, None);
    sub(&mut conn, "Passports", &book, None);
    mnemora_todo::complete_task(&mut conn, &book, &at(TODAY)).unwrap();
    for name in ["inbox", "all"] {
        assert_eq!(
            rows(&view(&phone, name)),
            vec![row("Trip", 1, 2, None)],
            "{name}"
        );
    }
}

#[test]
fn a_list_view_shows_parents_only() {
    let (phone, mut conn) = Phone::migrated();
    let home = mnemora_todo::create_list(&mut conn, "Home").unwrap().id;
    let paint = add(&mut conn, "Paint", None, None, None, Some(&home)).id;
    sub(&mut conn, "Buy brushes", &paint, None);
    add(&mut conn, "Mow", None, None, None, Some(&home));
    let snap = view(&phone, &format!("list:{home}"));
    assert_eq!(
        rows(&snap),
        vec![row("Paint", 0, 1, None), row("Mow", 0, 0, None)]
    );
}

#[test]
fn a_dated_sub_task_is_a_flat_row_in_today_and_upcoming_that_names_its_parent() {
    let (phone, mut conn) = Phone::migrated();
    let trip = add(&mut conn, "Trip", None, None, None, None).id;
    sub(&mut conn, "Book flights", &trip, Some(TODAY));
    sub(&mut conn, "Pack", &trip, Some("2026-10-23"));
    sub(&mut conn, "Undated", &trip, None);
    assert_eq!(
        rows(&view(&phone, "today")),
        vec![row("Book flights", 0, 0, Some("Trip"))]
    );
    let upcoming = rows(&view(&phone, "upcoming"));
    assert!(upcoming.contains(&row("Book flights", 0, 0, Some("Trip"))));
    assert!(upcoming.contains(&row("Pack", 0, 0, Some("Trip"))));
    assert_eq!(upcoming.len(), 2, "{upcoming:?}");
}

#[test]
fn a_dated_parent_in_today_keeps_its_count() {
    let (phone, mut conn) = Phone::migrated();
    let trip = add(&mut conn, "Trip", Some(TODAY), None, None, None).id;
    sub(&mut conn, "Pack", &trip, None);
    assert_eq!(rows(&view(&phone, "today")), vec![row("Trip", 0, 1, None)]);
}

#[test]
fn ticking_a_parent_on_the_widget_closes_its_sub_tasks_and_says_how_many() {
    let (phone, mut conn) = Phone::migrated();
    let trip = add(&mut conn, "Trip", None, None, None, None).id;
    let pack = sub(&mut conn, "Pack", &trip, None);
    sub(&mut conn, "Book", &trip, None);
    let reply = call(
        &phone.bridge(),
        &json!({ "method": "complete", "id": trip, "tick_steps": null,
                 "local": { "today": TODAY, "now": "14:05", "offset_min": 0 } }),
    );
    assert_eq!(
        reply["ok"],
        json!({ "kind": "completed", "cascaded": 2 }),
        "{reply}"
    );
    let pack = mnemora_todo::task(&conn, &pack).unwrap();
    assert_eq!(pack.state, mnemora_todo::TaskState::Done);
}

#[test]
fn adding_a_sub_task_says_it_landed_under_its_parent() {
    let (phone, mut conn) = Phone::migrated();
    let trip = add(&mut conn, "**Big** trip", None, None, None, None).id;
    let reply = call(
        &phone.bridge(),
        &json!({ "method": "add", "view": "inbox", "text": "Pack", "parent_id": trip,
                 "local": { "today": TODAY, "now": "14:05", "offset_min": 0 } }),
    );
    assert_eq!(reply["ok"]["place"], "Big trip", "{reply}");
    assert_eq!(reply["ok"]["task"]["parent_id"], trip);
}
