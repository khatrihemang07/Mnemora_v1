//! The Sub-task rules (ADR 0029), run through the real commands against a migrated database
//! (ADR 0009). The shared fixture in `fixtures/subtasks.json` covers the rules the browser mock
//! mirrors (`subtask_fixture_tests.rs`); these are the ones it cannot say: ordering, depth,
//! counts, the close stamps of a cascade, and a repeating parent's roll.

use serde_json::{Value, json};

use crate::test_support::TestApp;

fn local() -> Value {
    json!({ "today": "2026-10-20", "now": "09:00", "offset_min": 0 })
}

fn daily_rule() -> Value {
    json!({ "freq": "day", "every": 1, "days": null, "mode": "fixed" })
}

fn list(app: &TestApp, name: &str) -> String {
    let made: Value = app
        .invoke("todo_list_create", json!({ "name": name }))
        .unwrap();
    made["id"].as_str().unwrap().to_owned()
}

fn top(app: &TestApp, title: &str, list: Option<&str>) -> String {
    let made: Value = app
        .invoke(
            "todo_task_create",
            json!({ "title": title, "listId": list }),
        )
        .unwrap();
    made["id"].as_str().unwrap().to_owned()
}

fn sub(app: &TestApp, title: &str, parent: &str) -> String {
    sub_in(app, title, parent, None)
}

fn sub_in(app: &TestApp, title: &str, parent: &str, list: Option<&str>) -> String {
    let details =
        json!({ "priority": null, "repeat": null, "understood": null, "parent_id": parent });
    let made: Value = app
        .invoke(
            "todo_task_create",
            json!({ "title": title, "listId": list, "details": details }),
        )
        .unwrap();
    made["id"].as_str().unwrap().to_owned()
}

fn daily(app: &TestApp, title: &str) -> String {
    let id = top(app, title, None);
    app.invoke::<Value>(
        "todo_task_set_when",
        json!({ "id": id, "date": "2026-10-20", "time": null, "repeat": daily_rule(),
                "local": local() }),
    )
    .unwrap();
    id
}

/// A done copy: id, title, parent, `repeat_of` and state.
type Copy = (String, String, Option<String>, Option<String>, String);

fn get(app: &TestApp, id: &str) -> Value {
    app.invoke("todo_task", json!({ "id": id })).unwrap()
}

fn state(app: &TestApp, id: &str) -> String {
    get(app, id)["state"].as_str().unwrap().to_owned()
}

fn live(app: &TestApp, id: &str) -> bool {
    app.invoke::<Value>("todo_task", json!({ "id": id }))
        .is_ok()
}

fn list_of(app: &TestApp, id: &str) -> Option<String> {
    get(app, id)["list_id"].as_str().map(str::to_owned)
}

fn complete(app: &TestApp, id: &str) -> Value {
    app.invoke("todo_task_complete", json!({ "id": id, "local": local() }))
        .unwrap()
}

fn reopen(app: &TestApp, id: &str) {
    app.invoke::<Value>("todo_task_reopen", json!({ "id": id }))
        .unwrap();
}

fn reopen_cascade(app: &TestApp, id: &str) {
    app.invoke::<Value>("todo_task_reopen_cascade", json!({ "id": id }))
        .unwrap();
}

fn delete(app: &TestApp, id: &str) {
    app.invoke::<Value>("todo_task_delete", json!({ "id": id }))
        .unwrap();
}

fn reparent(
    app: &TestApp,
    id: &str,
    parent: Option<&str>,
    before: Option<&str>,
    after: Option<&str>,
) -> Result<Value, Value> {
    app.invoke(
        "todo_task_reparent",
        json!({ "id": id, "parentId": parent, "before": before, "after": after }),
    )
}

fn titles(tasks: &Value) -> Vec<(String, u64)> {
    tasks
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                t["title"].as_str().unwrap().to_owned(),
                t["depth"].as_u64().unwrap(),
            )
        })
        .collect()
}

fn t(title: &str, depth: u64) -> (String, u64) {
    (title.to_owned(), depth)
}

fn counts(task: &Value) -> (u64, u64) {
    (
        task["child_done"].as_u64().unwrap(),
        task["child_total"].as_u64().unwrap(),
    )
}

fn inbox_rows(app: &TestApp) -> Value {
    let view: Value = app
        .invoke("todo_inbox", json!({ "local": local() }))
        .unwrap();
    view["groups"][0]["tasks"].clone()
}

#[test]
fn a_sub_task_takes_its_parents_list_whatever_list_is_named() {
    let app = TestApp::new();
    let home = list(&app, "Home");
    let work = list(&app, "Work");
    let parent = top(&app, "Parent", Some(&home));
    let child = sub_in(&app, "Child", &parent, Some(&work));
    let grandchild = sub(&app, "Grandchild", &child);
    for id in [&child, &grandchild] {
        assert_eq!(list_of(&app, id).as_deref(), Some(home.as_str()));
    }
    assert_eq!(get(&app, &child)["parent_id"], json!(parent));
}

#[test]
fn a_parent_that_is_missing_or_deleted_is_refused() {
    let app = TestApp::new();
    let under = |p: &str| {
        app.invoke::<Value>(
            "todo_task_create",
            json!({ "title": "x", "listId": null,
                    "details": { "priority": null, "repeat": null, "understood": null,
                                 "parent_id": p } }),
        )
    };
    assert!(under("nope").is_err());
    let parent = top(&app, "P", None);
    delete(&app, &parent);
    assert!(under(&parent).is_err());
    let count: i64 = app.with_db(|c| {
        c.query_row("SELECT COUNT(*) FROM todo_tasks", [], |r| r.get(0))
            .unwrap()
    });
    assert_eq!(count, 1);
}

#[test]
fn completing_a_parent_completes_every_open_descendant_and_counts_them() {
    let app = TestApp::new();
    let p = top(&app, "P", None);
    let a = sub(&app, "A", &p);
    let b = sub(&app, "B", &a);
    let c = sub(&app, "C", &p);
    complete(&app, &c);
    let done = complete(&app, &p);
    assert_eq!(done["cascaded"], 2, "A and B; C was done already");
    for id in [&p, &a, &b, &c] {
        assert_eq!(state(&app, id), "done");
    }
    let closed = |id: &str| get(&app, id)["closed_at"].clone();
    assert_eq!(closed(&a), closed(&p), "one cascade, one time");
    assert_ne!(closed(&c), closed(&p), "C keeps its own time");
}

#[test]
fn wont_do_cascades_the_same_way() {
    let app = TestApp::new();
    let p = top(&app, "P", None);
    let a = sub(&app, "A", &p);
    let b = sub(&app, "B", &a);
    app.invoke::<Value>("todo_task_wont_do", json!({ "id": p, "local": local() }))
        .unwrap();
    for id in [&p, &a, &b] {
        assert_eq!(state(&app, id), "wont");
    }
}

#[test]
fn reopening_a_parent_leaves_its_descendants_closed() {
    let app = TestApp::new();
    let p = top(&app, "P", None);
    let a = sub(&app, "A", &p);
    complete(&app, &p);
    reopen(&app, &p);
    assert_eq!(state(&app, &p), "open");
    assert_eq!(state(&app, &a), "done");
}

#[test]
fn reopening_the_whole_cascade_is_the_toast_undo() {
    let app = TestApp::new();
    let p = top(&app, "P", None);
    let a = sub(&app, "A", &p);
    let b = sub(&app, "B", &p);
    complete(&app, &b);
    complete(&app, &p);
    reopen_cascade(&app, &p);
    assert_eq!(state(&app, &p), "open");
    assert_eq!(state(&app, &a), "open");
    assert_eq!(state(&app, &b), "done", "B was done before the cascade");
}

#[test]
fn reopening_a_sub_task_reopens_its_closed_ancestors() {
    let app = TestApp::new();
    let p = top(&app, "P", None);
    let a = sub(&app, "A", &p);
    let b = sub(&app, "B", &a);
    complete(&app, &p);
    reopen(&app, &b);
    for id in [&p, &a, &b] {
        assert_eq!(state(&app, id), "open", "{id}");
    }
}

#[test]
fn ticking_the_last_open_child_leaves_the_parent_alone() {
    let app = TestApp::new();
    let p = top(&app, "P", None);
    let a = sub(&app, "A", &p);
    complete(&app, &a);
    assert_eq!(state(&app, &p), "open");
    assert_eq!(counts(&get(&app, &p)), (1, 1));
}

#[test]
fn deleting_a_parent_deletes_the_tree_and_restore_brings_it_all_back() {
    let app = TestApp::new();
    let p = top(&app, "P", None);
    let a = sub(&app, "A", &p);
    let b = sub(&app, "B", &a);
    let gone_before = sub(&app, "Gone before", &p);
    delete(&app, &gone_before);
    delete(&app, &p);
    for id in [&p, &a, &b] {
        assert!(!live(&app, id), "{id}");
    }
    app.invoke::<Value>("todo_task_restore", json!({ "id": p }))
        .unwrap();
    for id in [&p, &a, &b] {
        assert!(live(&app, id), "{id}");
    }
    assert!(
        !live(&app, &gone_before),
        "a Sub-task deleted earlier stays deleted"
    );
}

#[test]
fn a_restored_tree_returns_to_the_inbox_when_its_list_is_gone() {
    let app = TestApp::new();
    let home = list(&app, "Home");
    let p = top(&app, "P", Some(&home));
    let a = sub(&app, "A", &p);
    delete(&app, &p);
    app.invoke::<Value>(
        "todo_list_delete",
        json!({ "id": home, "choice": { "kind": "move_to_inbox" } }),
    )
    .unwrap();
    app.invoke::<Value>("todo_task_restore", json!({ "id": p }))
        .unwrap();
    assert_eq!(list_of(&app, &p), None);
    assert_eq!(list_of(&app, &a), None);
}

#[test]
fn moving_a_parent_moves_the_tree_and_a_sub_task_cannot_be_moved_alone() {
    let app = TestApp::new();
    let home = list(&app, "Home");
    let p = top(&app, "P", None);
    let a = sub(&app, "A", &p);
    let b = sub(&app, "B", &a);
    let move_to = |id: &str, to: Option<&str>| {
        app.invoke::<Value>("todo_task_move", json!({ "id": id, "listId": to }))
    };
    move_to(&p, Some(&home)).unwrap();
    for id in [&p, &a, &b] {
        assert_eq!(list_of(&app, id).as_deref(), Some(home.as_str()), "{id}");
    }
    assert!(move_to(&a, None).is_err());
    assert_eq!(list_of(&app, &a).as_deref(), Some(home.as_str()));
    // Moving back is the Undo.
    move_to(&p, None).unwrap();
    assert_eq!(list_of(&app, &b), None);
}

#[test]
fn reparenting_changes_the_parent_and_takes_the_subtree_into_the_new_list() {
    let app = TestApp::new();
    let home = list(&app, "Home");
    let p = top(&app, "P", Some(&home));
    let q = top(&app, "Q", None);
    let a = sub(&app, "A", &q);
    let b = sub(&app, "B", &a);
    let moved = reparent(&app, &a, Some(&p), None, None).unwrap();
    assert_eq!(moved["parent_id"], json!(p));
    for id in [&a, &b] {
        assert_eq!(list_of(&app, id).as_deref(), Some(home.as_str()), "{id}");
    }
    assert_eq!(
        get(&app, &b)["parent_id"],
        json!(a),
        "the subtree keeps its shape"
    );
    // Out to top level: the List stays.
    let out = reparent(&app, &a, None, None, None).unwrap();
    assert_eq!(out["parent_id"], Value::Null);
    assert_eq!(out["list_id"], json!(home));
}

#[test]
fn reparenting_places_the_task_between_neighbours() {
    let app = TestApp::new();
    let p = top(&app, "P", None);
    let a = sub(&app, "A", &p);
    let b = sub(&app, "B", &p);
    let c = top(&app, "C", None);
    reparent(&app, &c, Some(&p), Some(&a), Some(&b)).unwrap();
    let kids: Vec<Value> = app
        .invoke("todo_task_children", json!({ "id": p }))
        .unwrap();
    let kids: Vec<&str> = kids.iter().map(|k| k["title"].as_str().unwrap()).collect();
    assert_eq!(kids, ["A", "C", "B"]);
}

#[test]
fn reparenting_refuses_a_cycle_and_changes_nothing() {
    let app = TestApp::new();
    let p = top(&app, "P", None);
    let a = sub(&app, "A", &p);
    let b = sub(&app, "B", &a);
    for (task, parent) in [(&p, &p), (&p, &b), (&a, &b)] {
        assert!(reparent(&app, task, Some(parent), None, None).is_err());
    }
    assert_eq!(get(&app, &p)["parent_id"], Value::Null, "nothing changed");
    assert!(reparent(&app, &a, Some("missing"), None, None).is_err());
}

#[test]
fn collapsing_is_stored_and_reported() {
    let app = TestApp::new();
    let p = top(&app, "P", None);
    assert_eq!(get(&app, &p)["collapsed"], false);
    let folded: Value = app
        .invoke(
            "todo_task_set_collapsed",
            json!({ "id": p, "collapsed": true }),
        )
        .unwrap();
    assert_eq!(folded["collapsed"], true);
    assert_eq!(get(&app, &p)["collapsed"], true);
}

#[test]
fn the_inbox_lists_the_tree_in_order_with_depth_and_counts() {
    let app = TestApp::new();
    let p = top(&app, "P", None);
    let q = top(&app, "Q", None);
    let a = sub(&app, "A", &p);
    let _b = sub(&app, "B", &a);
    let c = sub(&app, "C", &p);
    complete(&app, &c);
    let rows = inbox_rows(&app);
    assert_eq!(
        titles(&rows),
        [t("P", 0), t("A", 1), t("B", 2), t("C", 1), t("Q", 0)],
        "the done child stays under its open parent"
    );
    assert_eq!(counts(&rows[0]), (1, 2));
    assert_eq!(rows[1]["parent_id"], json!(p));
    assert_eq!(rows[1]["parent_title"], "P");
    assert_eq!(rows[4]["id"], json!(q));
}

#[test]
fn a_lists_page_nests_and_keeps_done_children_out_of_its_done_section() {
    let app = TestApp::new();
    let home = list(&app, "Home");
    let p = top(&app, "P", Some(&home));
    let a = sub(&app, "A", &p);
    let _b = sub(&app, "B", &p);
    complete(&app, &a);
    let lone = top(&app, "Lone", Some(&home));
    complete(&app, &lone);
    let view: Value = app
        .invoke("todo_list", json!({ "id": home, "local": local() }))
        .unwrap();
    assert_eq!(
        titles(&view["groups"][0]["tasks"]),
        [t("P", 0), t("A", 1), t("B", 1)]
    );
    let names = |v: &Value| -> Vec<String> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|t| t["title"].as_str().unwrap().to_owned())
            .collect()
    };
    let (shown, folded) = (
        names(&view["done"]["shown"]),
        names(&view["done"]["folded"]),
    );
    assert!(
        !shown.contains(&"A".to_owned()) && !folded.contains(&"A".to_owned()),
        "{shown:?} {folded:?}"
    );
    assert!(shown.contains(&"Lone".to_owned()) || folded.contains(&"Lone".to_owned()));
}

#[test]
fn a_dated_sub_task_is_a_flat_row_in_today_that_names_its_parent() {
    let app = TestApp::new();
    let p = top(&app, "Parent", None);
    let a = sub(&app, "Child", &p);
    app.invoke::<Value>(
        "todo_task_set_when",
        json!({ "id": a, "date": "2026-10-20", "time": null, "repeat": null, "local": local() }),
    )
    .unwrap();
    let view: Value = app
        .invoke("todo_today", json!({ "local": local() }))
        .unwrap();
    let rows = view["groups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|g| g["tasks"].as_array().unwrap().clone())
        .collect::<Vec<_>>();
    let row = rows.iter().find(|t| t["id"] == json!(a)).unwrap();
    assert_eq!(row["parent_title"], "Parent");
    assert_eq!(row["depth"], 0);
}

#[test]
fn a_tree_whose_parent_was_deleted_by_a_peer_reads_as_top_level() {
    let app = TestApp::new();
    let p = top(&app, "P", None);
    let a = sub(&app, "A", &p);
    // Another device deleted the parent only.
    app.with_db(|c| {
        c.execute("UPDATE todo_tasks SET deleted_at = 1 WHERE id = ?1", [&p])
            .unwrap();
    });
    let rows = inbox_rows(&app);
    assert_eq!(titles(&rows), [t("A", 0)]);
    assert_eq!(rows[0]["parent_id"], Value::Null);
    assert_eq!(rows[0]["id"], json!(a));
}

#[test]
fn a_repeating_parents_sub_tasks_come_back_open_and_the_done_copy_keeps_who_was_ticked() {
    let app = TestApp::new();
    let p = daily(&app, "Daily");
    let a = sub(&app, "A", &p);
    let b = sub(&app, "B", &a);
    let c = sub(&app, "C", &p);
    complete(&app, &c);
    let done = complete(&app, &p);
    let copy = done["occurrence"]["id"].as_str().unwrap().to_owned();
    assert_eq!(done["task"]["due_date"], "2026-10-21");
    for id in [&a, &b, &c] {
        assert_eq!(state(&app, id), "open", "reset for the next day");
    }
    assert_eq!(counts(&get(&app, &p)), (0, 2), "A and C");
    // The record: done copies of the three, parented under the done copy. Their ids are derived
    // from the date, so the copies are read from the database, not through a command.
    let kept: Vec<Copy> = app.with_db(|conn| {
        let mut stmt = conn
            .prepare(
                "WITH RECURSIVE d(id) AS (
                     SELECT id FROM todo_tasks WHERE parent_id = ?1
                     UNION SELECT t.id FROM todo_tasks t JOIN d ON t.parent_id = d.id)
                 SELECT id, title, parent_id, repeat_of, state FROM todo_tasks
                 WHERE id IN (SELECT id FROM d) ORDER BY title",
            )
            .unwrap();
        stmt.query_map([&copy], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
    });
    let got: Vec<(&str, &str)> = kept.iter().map(|k| (k.1.as_str(), k.4.as_str())).collect();
    assert_eq!(got, [("A", "done"), ("B", "done"), ("C", "done")]);
    let (a_copy, b_copy) = (&kept[0], &kept[1]);
    assert_eq!(b_copy.2.as_deref(), Some(a_copy.0.as_str()));
    assert_eq!(a_copy.2.as_deref(), Some(copy.as_str()));
    assert_eq!(a_copy.3.as_deref(), Some(a.as_str()));
}

#[test]
fn reopening_a_repeating_parents_occurrence_puts_its_sub_tasks_back() {
    let app = TestApp::new();
    let p = daily(&app, "Daily");
    let a = sub(&app, "A", &p);
    let b = sub(&app, "B", &p);
    complete(&app, &a);
    let done = complete(&app, &p);
    let copy = done["occurrence"]["id"].as_str().unwrap().to_owned();
    let copies = || -> i64 {
        app.with_db(|c| {
            c.query_row(
                "WITH RECURSIVE d(id) AS (
                     SELECT id FROM todo_tasks WHERE parent_id = ?1 AND deleted_at IS NULL
                     UNION SELECT t.id FROM todo_tasks t JOIN d ON t.parent_id = d.id
                     WHERE t.deleted_at IS NULL)
                 SELECT COUNT(*) FROM d",
                [&copy],
                |r| r.get(0),
            )
            .unwrap()
        })
    };
    assert_eq!(copies(), 2);
    reopen(&app, &copy);
    assert_eq!(state(&app, &a), "done", "ticked then");
    assert_eq!(
        state(&app, &b),
        "open",
        "not ticked: closed by the roll, not before"
    );
    assert_eq!(copies(), 0);
    // Completing again finds the same copies.
    complete(&app, &p);
    assert_eq!(copies(), 2);
}

#[test]
fn wont_do_on_a_repeating_parent_skips_and_resets_its_sub_tasks() {
    let app = TestApp::new();
    let p = daily(&app, "Daily");
    let a = sub(&app, "A", &p);
    complete(&app, &a);
    let skipped: Value = app
        .invoke("todo_task_wont_do", json!({ "id": p, "local": local() }))
        .unwrap();
    assert_eq!(skipped["state"], "open");
    assert_eq!(skipped["due_date"], "2026-10-21");
    assert_eq!(state(&app, &a), "open");
}

#[test]
fn a_sub_tasks_own_list_cannot_change_through_a_drag_into_another_list_group() {
    let app = TestApp::new();
    let home = list(&app, "Home");
    let p = top(&app, "P", None);
    let a = sub(&app, "A", &p);
    let drag = |id: &str| {
        app.invoke::<Value>(
            "todo_task_reorder",
            json!({ "id": id, "before": null, "after": null,
                    "target": [{ "kind": "list", "list_id": home }], "local": local() }),
        )
    };
    assert!(drag(&a).is_err());
    // A parent dragged there takes its tree.
    drag(&p).unwrap();
    assert_eq!(list_of(&app, &a).as_deref(), Some(home.as_str()));
}

#[test]
fn tree_counts_say_how_many_a_delete_or_close_takes_along() {
    let app = TestApp::new();
    let p = top(&app, "P", None);
    let a = sub(&app, "A", &p);
    let _b = sub(&app, "B", &a);
    let c = sub(&app, "C", &p);
    complete(&app, &c);
    let counts: Value = app
        .invoke("todo_task_tree_counts", json!({ "id": p }))
        .unwrap();
    assert_eq!(
        (counts["descendants"].as_u64(), counts["open"].as_u64()),
        (Some(3), Some(2))
    );
}

#[test]
fn undoing_a_skip_puts_the_sub_tasks_back_as_they_were() {
    let app = TestApp::new();
    let p = daily(&app, "Daily");
    let a = sub(&app, "A", &p);
    let b = sub(&app, "B", &p);
    let before = get(&app, &p);
    complete(&app, &a);
    let closed_at = get(&app, &a)["closed_at"].clone();
    app.invoke::<Value>("todo_task_skip", json!({ "id": p, "local": local() }))
        .unwrap();
    assert_eq!(state(&app, &a), "open", "reset by the skip");
    let undo = json!({ "id": p, "due_date": before["due_date"], "due_time": null,
                       "repeat": daily_rule() });
    app.invoke::<Value>("todo_tasks_restore_when", json!({ "changes": [undo] }))
        .unwrap();
    let a_now = get(&app, &a);
    assert_eq!(a_now["state"], "done", "ticked before the skip");
    assert_eq!(a_now["closed_at"], closed_at);
    assert_eq!(state(&app, &b), "open", "never ticked");
}

#[test]
fn a_tasks_children_are_its_direct_sub_tasks_in_order_done_ones_too() {
    let app = TestApp::new();
    let p = top(&app, "P", None);
    let a = sub(&app, "A", &p);
    let _b = sub(&app, "B", &p);
    let _deep = sub(&app, "Deep", &a);
    complete(&app, &a);
    let kids: Vec<Value> = app
        .invoke("todo_task_children", json!({ "id": p }))
        .unwrap();
    let names: Vec<&str> = kids.iter().map(|k| k["title"].as_str().unwrap()).collect();
    assert_eq!(names, ["A", "B"]);
    assert_eq!(
        (kids[0]["child_total"].as_u64(), kids[0]["state"].as_str()),
        (Some(1), Some("done"))
    );
    assert!(
        app.invoke::<Vec<Value>>("todo_task_children", json!({ "id": "nope" }))
            .is_err()
    );
}

#[test]
fn undoing_a_cascade_leaves_a_sub_task_ticked_before_it_done() {
    // A Sub-task the person ticked themselves must never look like part of the parent's cascade,
    // even when the two ticks come with no pause between. The stamp arithmetic that guarantees
    // it is tested in the crate (`subtask::tests`): the command layer cannot make two ticks land
    // on one millisecond.
    let app = TestApp::new();
    let p = top(&app, "P", None);
    let mine = sub(&app, "Mine", &p);
    let open = sub(&app, "Open", &p);
    complete(&app, &mine);
    complete(&app, &p);
    reopen_cascade(&app, &p);
    assert_eq!(state(&app, &mine), "done");
    assert_eq!(state(&app, &open), "open");
    // And a delete's Undo: a Sub-task deleted earlier on its own stays deleted.
    let gone = sub(&app, "Gone", &p);
    delete(&app, &gone);
    delete(&app, &p);
    app.invoke::<Value>("todo_task_restore", json!({ "id": p }))
        .unwrap();
    assert!(live(&app, &open));
    assert!(!live(&app, &gone), "Gone stays deleted");
}
