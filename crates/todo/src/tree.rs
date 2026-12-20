//! The Sub-task tree (ADR 0029): how a flat set of Tasks reads as parents above their children.
//! Pure functions; the views fetch and hand the Tasks in. Because `parent_id` syncs as a plain
//! value, two devices can leave a parent that is deleted, in another List, or part of a cycle:
//! readers never trust the links blindly, `nest` treats such a Task as top level.
//! Task text never reaches a log line.

use std::collections::{HashMap, HashSet};

use crate::task::Task;

/// Where each Task of `tasks` hangs: the index of its parent in `tasks`, or `None` for a Task
/// shown at top level. A link counts only when the parent is in the set (so a missing, deleted
/// or filtered-out parent is no parent) and in the same List, and when following parents never
/// leads back to the Task itself (a cycle: every member of it is top level).
fn parents(tasks: &[Task]) -> Vec<Option<usize>> {
    let at: HashMap<&str, usize> = tasks
        .iter()
        .enumerate()
        .map(|(i, t)| (t.id.as_str(), i))
        .collect();
    let link: Vec<Option<usize>> = tasks
        .iter()
        .map(|t| {
            let parent = *at.get(t.parent_id.as_deref()?)?;
            (tasks[parent].list_id == t.list_id).then_some(parent)
        })
        .collect();
    (0..tasks.len())
        .map(|start| {
            // Following parents back to `start` is a cycle: `start` is cut loose. A Task that
            // only hangs below a cycle keeps its parent, which is top level now.
            let mut seen = HashSet::new();
            let mut at = link[start];
            while let Some(i) = at {
                if i == start {
                    return None;
                }
                if !seen.insert(i) {
                    break;
                }
                at = link[i];
            }
            link[start]
        })
        .collect()
}

/// `tasks` in tree order: each top-level Task, then its Sub-tasks, depth first. Siblings keep
/// the order they came in (so the caller's sort still decides it). Each row gets its `depth`,
/// and its `parent_id` becomes the parent shown above it, `None` for a top-level row (also a
/// Task whose stored parent is not among `tasks`; its `parent_title` still names it).
pub(crate) fn nest(mut tasks: Vec<Task>) -> Vec<Task> {
    let parent = parents(&tasks);
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); tasks.len()];
    let mut roots = Vec::new();
    for (i, p) in parent.iter().enumerate() {
        match p {
            Some(p) => children[*p].push(i),
            None => roots.push(i),
        }
    }
    // A cycle with a tail: the tail hangs below a cycle member that was cut loose, so it is
    // reached from there. Every Task is on some path from a root.
    let mut order = Vec::with_capacity(tasks.len());
    let mut stack: Vec<(usize, u32)> = roots.into_iter().rev().map(|i| (i, 0)).collect();
    while let Some((i, depth)) = stack.pop() {
        order.push((i, depth));
        stack.extend(children[i].iter().rev().map(|c| (*c, depth + 1)));
    }
    let ids: Vec<String> = tasks.iter().map(|t| t.id.clone()).collect();
    let mut slots: Vec<Option<Task>> = tasks.drain(..).map(Some).collect();
    order
        .into_iter()
        .filter_map(|(i, depth)| {
            let mut task = slots[i].take()?;
            task.depth = depth;
            task.parent_id = parent[i].map(|p| ids[p].clone());
            Some(task)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::task::TaskState;

    fn task(id: &str, parent: Option<&str>, list: Option<&str>) -> Task {
        Task {
            id: id.to_owned(),
            list_id: list.map(str::to_owned),
            title: id.to_owned(),
            notes: String::new(),
            due_date: None,
            due_time: None,
            repeat_freq: None,
            repeat_every: None,
            repeat_days: None,
            repeat_mode: None,
            priority: 4,
            state: TaskState::Open,
            closed_at: None,
            repeat_of: None,
            understood: None,
            sort_key: id.to_owned(),
            created_at: 0,
            updated_at: 0,
            comment_count: 0,
            parent_id: parent.map(str::to_owned),
            collapsed: false,
            depth: 0,
            child_done: 0,
            child_total: 0,
            parent_title: None,
        }
    }

    fn shape(tasks: Vec<Task>) -> Vec<(String, u32, Option<String>)> {
        nest(tasks)
            .into_iter()
            .map(|t| (t.id, t.depth, t.parent_id))
            .collect()
    }

    fn row(id: &str, depth: u32, parent: Option<&str>) -> (String, u32, Option<String>) {
        (id.to_owned(), depth, parent.map(str::to_owned))
    }

    #[test]
    fn children_follow_their_parent_depth_first_in_the_order_given() {
        let got = shape(vec![
            task("a", None, None),
            task("c", Some("a"), None),
            task("b", None, None),
            task("d", Some("a"), None),
            task("e", Some("c"), None),
        ]);
        assert_eq!(
            got,
            vec![
                row("a", 0, None),
                row("c", 1, Some("a")),
                row("e", 2, Some("c")),
                row("d", 1, Some("a")),
                row("b", 0, None),
            ]
        );
    }

    #[test]
    fn a_missing_parent_makes_a_top_level_row() {
        // The parent is deleted, filtered out, or never arrived: it is not in the set.
        let got = shape(vec![
            task("a", Some("gone"), None),
            task("b", Some("a"), None),
        ]);
        assert_eq!(got, vec![row("a", 0, None), row("b", 1, Some("a"))]);
    }

    #[test]
    fn a_parent_in_another_list_is_no_parent() {
        let got = shape(vec![
            task("a", None, Some("l1")),
            task("b", Some("a"), Some("l2")),
        ]);
        assert_eq!(got, vec![row("a", 0, None), row("b", 0, None)]);
    }

    #[test]
    fn a_cycle_is_cut_loose_and_nothing_is_lost() {
        let got = shape(vec![
            task("a", Some("b"), None),
            task("b", Some("a"), None),
            task("c", Some("a"), None),
            task("s", Some("s"), None),
        ]);
        assert_eq!(got.len(), 4);
        let ids: Vec<&str> = got.iter().map(|r| r.0.as_str()).collect();
        assert_eq!(ids, ["a", "c", "b", "s"]);
        assert_eq!(got[0], row("a", 0, None));
        assert_eq!(got[1], row("c", 1, Some("a")));
        assert_eq!(got[2], row("b", 0, None));
        assert_eq!(got[3], row("s", 0, None));
    }
}
