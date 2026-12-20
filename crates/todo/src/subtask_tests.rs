//! The Sub-task rules (ADR 0029), through the services, on a migrated database.

use mnemora_core::db::{self, migrate};
use mnemora_core::module::CoreModule;
use rusqlite::Connection;

use crate::DueChange;
use crate::recurrence::RepeatRule;
use crate::task::{NewTaskDetails, TaskState};
use crate::when::{LocalNow, NewWhen};
use crate::{
    TodoModule, complete_task, create_list, create_task, delete_task, inbox, list_view, move_task,
    reopen_task, restore_task, set_when, skip_task, wont_do,
};
use crate::{reorder_task, repo, subtask};

fn migrated() -> Connection {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = db::open_in_memory().unwrap();
    migrate::run(&mut conn, &[&CoreModule, &TodoModule], dir.path()).unwrap();
    conn
}

fn local() -> LocalNow {
    LocalNow {
        today: "2026-10-20".into(),
        now: "09:00".into(),
        offset_min: 0,
    }
}

fn top(conn: &mut Connection, title: &str, list: Option<&str>) -> String {
    create_task(conn, title, list, None, None).unwrap().id
}

fn sub(conn: &mut Connection, title: &str, parent: &str) -> String {
    sub_in(conn, title, parent, None)
}

fn sub_in(conn: &mut Connection, title: &str, parent: &str, list: Option<&str>) -> String {
    let details = NewTaskDetails {
        parent_id: Some(parent.to_owned()),
        ..NewTaskDetails::default()
    };
    create_task(conn, title, list, None, Some(&details))
        .unwrap()
        .id
}

fn state(conn: &Connection, id: &str) -> TaskState {
    repo::get_any(conn, id).unwrap().unwrap().state
}

fn live(conn: &Connection, id: &str) -> bool {
    repo::get(conn, id).unwrap().is_some()
}

fn titles(tasks: &[crate::Task]) -> Vec<(String, u32)> {
    tasks.iter().map(|t| (t.title.clone(), t.depth)).collect()
}

fn t(title: &str, depth: u32) -> (String, u32) {
    (title.to_owned(), depth)
}

#[test]
fn a_sub_task_takes_its_parents_list_whatever_list_is_named() {
    let mut conn = migrated();
    let home = create_list(&mut conn, "Home").unwrap().id;
    let work = create_list(&mut conn, "Work").unwrap().id;
    let parent = top(&mut conn, "Parent", Some(&home));
    let child = sub_in(&mut conn, "Child", &parent, Some(&work));
    let grandchild = sub(&mut conn, "Grandchild", &child);
    for id in [&child, &grandchild] {
        let task = repo::get(&conn, id).unwrap().unwrap();
        assert_eq!(task.list_id.as_deref(), Some(home.as_str()));
    }
    let child = repo::get(&conn, &child).unwrap().unwrap();
    assert_eq!(child.parent_id.as_deref(), Some(parent.as_str()));
}

#[test]
fn a_parent_that_is_missing_or_deleted_is_refused() {
    let mut conn = migrated();
    let details = |p: &str| NewTaskDetails {
        parent_id: Some(p.to_owned()),
        ..NewTaskDetails::default()
    };
    assert!(create_task(&mut conn, "x", None, None, Some(&details("nope"))).is_err());
    let parent = top(&mut conn, "P", None);
    delete_task(&mut conn, &parent).unwrap();
    assert!(create_task(&mut conn, "x", None, None, Some(&details(&parent))).is_err());
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM todo_tasks", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 1);
}

#[test]
fn completing_a_parent_completes_every_open_descendant_and_counts_them() {
    let mut conn = migrated();
    let p = top(&mut conn, "P", None);
    let a = sub(&mut conn, "A", &p);
    let b = sub(&mut conn, "B", &a);
    let c = sub(&mut conn, "C", &p);
    complete_task(&mut conn, &c, &local()).unwrap();
    let done = complete_task(&mut conn, &p, &local()).unwrap();
    assert_eq!(done.cascaded, 2, "A and B; C was done already");
    for id in [&p, &a, &b, &c] {
        assert_eq!(state(&conn, id), TaskState::Done);
    }
    let closed = |id: &str| repo::get(&conn, id).unwrap().unwrap().closed_at;
    assert_eq!(closed(&a), closed(&p), "one cascade, one time");
    assert_ne!(closed(&c), closed(&p), "C keeps its own time");
}

#[test]
fn wont_do_cascades_the_same_way() {
    let mut conn = migrated();
    let p = top(&mut conn, "P", None);
    let a = sub(&mut conn, "A", &p);
    let b = sub(&mut conn, "B", &a);
    wont_do(&mut conn, &p, &local()).unwrap();
    for id in [&p, &a, &b] {
        assert_eq!(state(&conn, id), TaskState::Wont);
    }
}

#[test]
fn reopening_a_parent_leaves_its_descendants_closed() {
    let mut conn = migrated();
    let p = top(&mut conn, "P", None);
    let a = sub(&mut conn, "A", &p);
    complete_task(&mut conn, &p, &local()).unwrap();
    reopen_task(&mut conn, &p).unwrap();
    assert_eq!(state(&conn, &p), TaskState::Open);
    assert_eq!(state(&conn, &a), TaskState::Done);
}

#[test]
fn reopening_the_whole_cascade_is_the_toast_undo() {
    let mut conn = migrated();
    let p = top(&mut conn, "P", None);
    let a = sub(&mut conn, "A", &p);
    let b = sub(&mut conn, "B", &p);
    complete_task(&mut conn, &b, &local()).unwrap();
    complete_task(&mut conn, &p, &local()).unwrap();
    subtask::reopen_cascade(&mut conn, &p).unwrap();
    assert_eq!(state(&conn, &p), TaskState::Open);
    assert_eq!(state(&conn, &a), TaskState::Open);
    assert_eq!(
        state(&conn, &b),
        TaskState::Done,
        "B was done before the cascade"
    );
}

#[test]
fn reopening_a_sub_task_reopens_its_closed_ancestors() {
    let mut conn = migrated();
    let p = top(&mut conn, "P", None);
    let a = sub(&mut conn, "A", &p);
    let b = sub(&mut conn, "B", &a);
    complete_task(&mut conn, &p, &local()).unwrap();
    reopen_task(&mut conn, &b).unwrap();
    for id in [&p, &a, &b] {
        assert_eq!(state(&conn, id), TaskState::Open, "{id}");
    }
}

#[test]
fn ticking_the_last_open_child_leaves_the_parent_alone() {
    let mut conn = migrated();
    let p = top(&mut conn, "P", None);
    let a = sub(&mut conn, "A", &p);
    complete_task(&mut conn, &a, &local()).unwrap();
    assert_eq!(state(&conn, &p), TaskState::Open);
    let parent = repo::get(&conn, &p).unwrap().unwrap();
    assert_eq!((parent.child_done, parent.child_total), (1, 1));
}

#[test]
fn deleting_a_parent_deletes_the_tree_and_restore_brings_it_all_back() {
    let mut conn = migrated();
    let p = top(&mut conn, "P", None);
    let a = sub(&mut conn, "A", &p);
    let b = sub(&mut conn, "B", &a);
    let gone_before = sub(&mut conn, "Gone before", &p);
    delete_task(&mut conn, &gone_before).unwrap();
    delete_task(&mut conn, &p).unwrap();
    for id in [&p, &a, &b] {
        assert!(!live(&conn, id), "{id}");
    }
    restore_task(&mut conn, &p).unwrap();
    for id in [&p, &a, &b] {
        assert!(live(&conn, id), "{id}");
    }
    assert!(
        !live(&conn, &gone_before),
        "a Sub-task deleted earlier stays deleted"
    );
}

#[test]
fn a_restored_tree_returns_to_the_inbox_when_its_list_is_gone() {
    let mut conn = migrated();
    let home = create_list(&mut conn, "Home").unwrap().id;
    let p = top(&mut conn, "P", Some(&home));
    let a = sub(&mut conn, "A", &p);
    delete_task(&mut conn, &p).unwrap();
    crate::delete_list(&mut conn, &home, &crate::DeleteChoice::MoveToInbox).unwrap();
    restore_task(&mut conn, &p).unwrap();
    assert_eq!(repo::get(&conn, &p).unwrap().unwrap().list_id, None);
    assert_eq!(repo::get(&conn, &a).unwrap().unwrap().list_id, None);
}

#[test]
fn moving_a_parent_moves_the_tree_and_a_sub_task_cannot_be_moved_alone() {
    let mut conn = migrated();
    let home = create_list(&mut conn, "Home").unwrap().id;
    let p = top(&mut conn, "P", None);
    let a = sub(&mut conn, "A", &p);
    let b = sub(&mut conn, "B", &a);
    move_task(&mut conn, &p, Some(&home)).unwrap();
    for id in [&p, &a, &b] {
        let list = repo::get(&conn, id).unwrap().unwrap().list_id;
        assert_eq!(list.as_deref(), Some(home.as_str()), "{id}");
    }
    assert!(move_task(&mut conn, &a, None).is_err());
    assert_eq!(
        repo::get(&conn, &a).unwrap().unwrap().list_id.as_deref(),
        Some(home.as_str())
    );
    // Moving back is the Undo.
    move_task(&mut conn, &p, None).unwrap();
    assert_eq!(repo::get(&conn, &b).unwrap().unwrap().list_id, None);
}

#[test]
fn reparenting_changes_the_parent_and_takes_the_subtree_into_the_new_list() {
    let mut conn = migrated();
    let home = create_list(&mut conn, "Home").unwrap().id;
    let p = top(&mut conn, "P", Some(&home));
    let q = top(&mut conn, "Q", None);
    let a = sub(&mut conn, "A", &q);
    let b = sub(&mut conn, "B", &a);
    let moved = subtask::reparent_task(&mut conn, &a, Some(&p), None, None).unwrap();
    assert_eq!(moved.parent_id.as_deref(), Some(p.as_str()));
    for id in [&a, &b] {
        let list = repo::get(&conn, id).unwrap().unwrap().list_id;
        assert_eq!(list.as_deref(), Some(home.as_str()), "{id}");
    }
    assert_eq!(
        repo::get(&conn, &b).unwrap().unwrap().parent_id.as_deref(),
        Some(a.as_str()),
        "the subtree keeps its shape"
    );
    // Out to top level: the List stays.
    let out = subtask::reparent_task(&mut conn, &a, None, None, None).unwrap();
    assert_eq!(out.parent_id, None);
    assert_eq!(out.list_id.as_deref(), Some(home.as_str()));
}

#[test]
fn reparenting_places_the_task_between_neighbours() {
    let mut conn = migrated();
    let p = top(&mut conn, "P", None);
    let a = sub(&mut conn, "A", &p);
    let b = sub(&mut conn, "B", &p);
    let c = top(&mut conn, "C", None);
    subtask::reparent_task(&mut conn, &c, Some(&p), Some(&a), Some(&b)).unwrap();
    let kids: Vec<String> = repo::children(&conn, &p)
        .unwrap()
        .into_iter()
        .map(|t| t.title)
        .collect();
    assert_eq!(kids, ["A", "C", "B"]);
}

#[test]
fn reparenting_refuses_a_cycle_and_changes_nothing() {
    let mut conn = migrated();
    let p = top(&mut conn, "P", None);
    let a = sub(&mut conn, "A", &p);
    let b = sub(&mut conn, "B", &a);
    for (task, parent) in [(&p, &p), (&p, &b), (&a, &b)] {
        assert!(subtask::reparent_task(&mut conn, task, Some(parent), None, None).is_err());
    }
    assert_eq!(
        repo::get(&conn, &p).unwrap().unwrap().parent_id,
        None,
        "nothing changed"
    );
    assert!(subtask::reparent_task(&mut conn, &a, Some("missing"), None, None).is_err());
}

#[test]
fn collapsing_is_stored_and_reported() {
    let mut conn = migrated();
    let p = top(&mut conn, "P", None);
    assert!(!repo::get(&conn, &p).unwrap().unwrap().collapsed);
    let folded = subtask::set_collapsed(&mut conn, &p, true).unwrap();
    assert!(folded.collapsed);
    assert!(repo::get(&conn, &p).unwrap().unwrap().collapsed);
}

#[test]
fn the_inbox_lists_the_tree_in_order_with_depth_and_counts() {
    let mut conn = migrated();
    let p = top(&mut conn, "P", None);
    let q = top(&mut conn, "Q", None);
    let a = sub(&mut conn, "A", &p);
    let _b = sub(&mut conn, "B", &a);
    let c = sub(&mut conn, "C", &p);
    complete_task(&mut conn, &c, &local()).unwrap();
    let view = inbox(&conn, &local()).unwrap();
    let rows = &view.groups[0].tasks;
    assert_eq!(
        titles(rows),
        [t("P", 0), t("A", 1), t("B", 2), t("C", 1), t("Q", 0)],
        "the done child stays under its open parent"
    );
    let p_row = &rows[0];
    assert_eq!((p_row.child_done, p_row.child_total), (1, 2));
    assert_eq!(rows[1].parent_id.as_deref(), Some(p.as_str()));
    assert_eq!(rows[1].parent_title.as_deref(), Some("P"));
    assert_eq!(rows[4].id, q);
}

#[test]
fn a_lists_page_nests_and_keeps_done_children_out_of_its_done_section() {
    let mut conn = migrated();
    let home = create_list(&mut conn, "Home").unwrap().id;
    let p = top(&mut conn, "P", Some(&home));
    let a = sub(&mut conn, "A", &p);
    let _b = sub(&mut conn, "B", &p);
    complete_task(&mut conn, &a, &local()).unwrap();
    let lone = top(&mut conn, "Lone", Some(&home));
    complete_task(&mut conn, &lone, &local()).unwrap();
    let view = list_view(&conn, &home, &local()).unwrap();
    assert_eq!(
        titles(&view.groups[0].tasks),
        [t("P", 0), t("A", 1), t("B", 1)]
    );
    let shown: Vec<&str> = view.done.shown.iter().map(|t| t.title.as_str()).collect();
    let folded: Vec<&str> = view.done.folded.iter().map(|t| t.title.as_str()).collect();
    assert!(
        !shown.contains(&"A") && !folded.contains(&"A"),
        "{shown:?} {folded:?}"
    );
    assert!(shown.contains(&"Lone") || folded.contains(&"Lone"));
}

#[test]
fn a_dated_sub_task_is_a_flat_row_in_today_that_names_its_parent() {
    let mut conn = migrated();
    let p = top(&mut conn, "Parent", None);
    let a = sub(&mut conn, "Child", &p);
    let when = NewWhen {
        date: Some("2026-10-20".into()),
        time: None,
        local: local(),
    };
    set_when(&mut conn, &a, when.date.as_deref(), None, None, &local()).unwrap();
    let view = crate::today(&conn, &local()).unwrap();
    let rows: Vec<&crate::Task> = view.groups.iter().flat_map(|g| g.tasks.iter()).collect();
    let row = rows.iter().find(|t| t.id == a).unwrap();
    assert_eq!(row.parent_title.as_deref(), Some("Parent"));
    assert_eq!(row.depth, 0);
}

#[test]
fn a_tree_whose_parent_was_deleted_by_a_peer_reads_as_top_level() {
    let mut conn = migrated();
    let p = top(&mut conn, "P", None);
    let a = sub(&mut conn, "A", &p);
    // Another device deleted the parent only.
    conn.execute("UPDATE todo_tasks SET deleted_at = 1 WHERE id = ?1", [&p])
        .unwrap();
    let view = inbox(&conn, &local()).unwrap();
    let rows = &view.groups[0].tasks;
    assert_eq!(titles(rows), [t("A", 0)]);
    assert_eq!(rows[0].parent_id, None);
    assert_eq!(rows[0].id, a);
}

fn daily(conn: &mut Connection, title: &str) -> String {
    let id = top(conn, title, None);
    let rule = RepeatRule {
        freq: "day".into(),
        every: 1,
        days: None,
        mode: "fixed".into(),
    };
    set_when(conn, &id, Some("2026-10-20"), None, Some(&rule), &local()).unwrap();
    id
}

#[test]
fn a_repeating_parents_sub_tasks_come_back_open_and_the_done_copy_keeps_who_was_ticked() {
    let mut conn = migrated();
    let p = daily(&mut conn, "Daily");
    let a = sub(&mut conn, "A", &p);
    let b = sub(&mut conn, "B", &a);
    let c = sub(&mut conn, "C", &p);
    complete_task(&mut conn, &c, &local()).unwrap();
    let done = complete_task(&mut conn, &p, &local()).unwrap();
    let copy = done.occurrence.unwrap();
    assert_eq!(done.task.due_date.as_deref(), Some("2026-10-21"));
    for id in [&a, &b, &c] {
        assert_eq!(state(&conn, id), TaskState::Open, "reset for the next day");
    }
    let parent = repo::get(&conn, &p).unwrap().unwrap();
    assert_eq!((parent.child_done, parent.child_total), (0, 2), "A and C");
    // The record: done copies of the three, parented under the done copy.
    let kept = repo::descendants(&conn, &copy.id).unwrap();
    let mut got: Vec<(String, TaskState)> =
        kept.iter().map(|t| (t.title.clone(), t.state)).collect();
    got.sort_by(|x, y| x.0.cmp(&y.0));
    assert_eq!(
        got,
        [
            ("A".to_owned(), TaskState::Done),
            ("B".to_owned(), TaskState::Done),
            ("C".to_owned(), TaskState::Done)
        ]
    );
    let b_copy = kept.iter().find(|t| t.title == "B").unwrap();
    let a_copy = kept.iter().find(|t| t.title == "A").unwrap();
    assert_eq!(b_copy.parent_id.as_deref(), Some(a_copy.id.as_str()));
    assert_eq!(a_copy.parent_id.as_deref(), Some(copy.id.as_str()));
    assert_eq!(a_copy.repeat_of.as_deref(), Some(a.as_str()));
}

#[test]
fn reopening_a_repeating_parents_occurrence_puts_its_sub_tasks_back() {
    let mut conn = migrated();
    let p = daily(&mut conn, "Daily");
    let a = sub(&mut conn, "A", &p);
    let b = sub(&mut conn, "B", &p);
    complete_task(&mut conn, &a, &local()).unwrap();
    let done = complete_task(&mut conn, &p, &local()).unwrap();
    let copy = done.occurrence.unwrap().id;
    reopen_task(&mut conn, &copy).unwrap();
    assert_eq!(state(&conn, &a), TaskState::Done, "ticked then");
    assert_eq!(
        state(&conn, &b),
        TaskState::Open,
        "not ticked: closed by the roll, not before"
    );
    assert!(repo::descendants(&conn, &copy).unwrap().is_empty());
    // Completing again finds the same copies.
    complete_task(&mut conn, &p, &local()).unwrap();
    assert_eq!(repo::descendants(&conn, &copy).unwrap().len(), 2);
}

#[test]
fn wont_do_on_a_repeating_parent_skips_and_resets_its_sub_tasks() {
    let mut conn = migrated();
    let p = daily(&mut conn, "Daily");
    let a = sub(&mut conn, "A", &p);
    complete_task(&mut conn, &a, &local()).unwrap();
    let skipped = wont_do(&mut conn, &p, &local()).unwrap();
    assert_eq!(skipped.state, TaskState::Open);
    assert_eq!(skipped.due_date.as_deref(), Some("2026-10-21"));
    assert_eq!(state(&conn, &a), TaskState::Open);
}

#[test]
fn a_sub_tasks_own_list_cannot_change_through_a_drag_into_another_list_group() {
    let mut conn = migrated();
    let home = create_list(&mut conn, "Home").unwrap().id;
    let p = top(&mut conn, "P", None);
    let a = sub(&mut conn, "A", &p);
    let target = [crate::GroupKey::List {
        list_id: Some(home.clone()),
    }];
    assert!(reorder_task(&mut conn, &a, None, None, &target, &local()).is_err());
    // A parent dragged there takes its tree.
    reorder_task(&mut conn, &p, None, None, &target, &local()).unwrap();
    assert_eq!(
        repo::get(&conn, &a).unwrap().unwrap().list_id.as_deref(),
        Some(home.as_str())
    );
}

#[test]
fn tree_counts_say_how_many_a_delete_or_close_takes_along() {
    let mut conn = migrated();
    let p = top(&mut conn, "P", None);
    let a = sub(&mut conn, "A", &p);
    let _b = sub(&mut conn, "B", &a);
    let c = sub(&mut conn, "C", &p);
    complete_task(&mut conn, &c, &local()).unwrap();
    let counts = subtask::tree_counts(&conn, &p).unwrap();
    assert_eq!((counts.descendants, counts.open), (3, 2));
    let _ = a;
}

#[test]
fn undoing_a_skip_puts_the_sub_tasks_back_as_they_were() {
    let mut conn = migrated();
    let p = daily(&mut conn, "Daily");
    let a = sub(&mut conn, "A", &p);
    let b = sub(&mut conn, "B", &p);
    let before = repo::get(&conn, &p).unwrap().unwrap();
    complete_task(&mut conn, &a, &local()).unwrap();
    let closed_at = repo::get(&conn, &a).unwrap().unwrap().closed_at;
    skip_task(&mut conn, &p, &local()).unwrap();
    assert_eq!(state(&conn, &a), TaskState::Open, "reset by the skip");
    let undo = DueChange {
        id: p.clone(),
        due_date: before.due_date.clone(),
        due_time: None,
        repeat: Some(RepeatRule {
            freq: "day".into(),
            every: 1,
            days: None,
            mode: "fixed".into(),
        }),
    };
    crate::restore_when(&mut conn, &[undo]).unwrap();
    let a_now = repo::get(&conn, &a).unwrap().unwrap();
    assert_eq!(a_now.state, TaskState::Done, "ticked before the skip");
    assert_eq!(a_now.closed_at, closed_at);
    assert_eq!(state(&conn, &b), TaskState::Open, "never ticked");
}

#[test]
fn a_tasks_children_are_its_direct_sub_tasks_in_order_done_ones_too() {
    let mut conn = migrated();
    let p = top(&mut conn, "P", None);
    let a = sub(&mut conn, "A", &p);
    let _b = sub(&mut conn, "B", &p);
    let _deep = sub(&mut conn, "Deep", &a);
    complete_task(&mut conn, &a, &local()).unwrap();
    let kids = subtask::children(&conn, &p).unwrap();
    assert_eq!(
        kids.iter().map(|k| k.title.as_str()).collect::<Vec<_>>(),
        ["A", "B"]
    );
    assert_eq!((kids[0].child_total, kids[0].state), (1, TaskState::Done));
    assert!(subtask::children(&conn, "nope").is_err());
}

#[test]
fn a_cascade_never_shares_its_close_time_with_a_sub_task_ticked_before_it() {
    // Undo of a cascade reopens what closed "with" the parent; a Sub-task the person ticked
    // themselves must never look like part of it, even in the same millisecond.
    let mut conn = migrated();
    let p = top(&mut conn, "P", None);
    let mine = sub(&mut conn, "Mine", &p);
    let _open = sub(&mut conn, "Open", &p);
    complete_task(&mut conn, &mine, &local()).unwrap();
    let ticked = repo::get(&conn, &mine).unwrap().unwrap().closed_at.unwrap();
    assert_eq!(
        subtask::cascade_stamp(&conn, &p, ticked).unwrap(),
        ticked + 1
    );
    assert_eq!(
        subtask::cascade_stamp(&conn, &p, ticked + 5).unwrap(),
        ticked + 5
    );
    let gone = sub(&mut conn, "Gone", &p);
    delete_task(&mut conn, &gone).unwrap();
    let deleted_at: i64 = conn
        .query_row(
            "SELECT deleted_at FROM todo_tasks WHERE id = ?1",
            [&gone],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        subtask::delete_stamp(&conn, &p, deleted_at).unwrap(),
        deleted_at + 1
    );
    // And through the commands, with no pause between the two ticks.
    complete_task(&mut conn, &p, &local()).unwrap();
    crate::reopen_cascade(&mut conn, &p).unwrap();
    assert_eq!(state(&conn, &mine), TaskState::Done);
}
