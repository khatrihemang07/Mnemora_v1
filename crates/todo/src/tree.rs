//! The Sub-task tree (ADR 0029): how a flat set of Tasks reads as parents above their children.
//! Pure functions; the views fetch and hand the Tasks in. Because `parent_id` syncs as a plain
//! value, two devices can leave a parent that is deleted, in another List, or part of a cycle:
//! no reader or writer trusts the links blindly: `valid_parents` decides which links count, and
//! `nest` (reading) and `below` (cascades, deletes, Undo) both follow only those.
//! Task text never reaches a log line.

use std::collections::{HashMap, HashSet};

use crate::task::Task;

/// One Task's place in the tree: just what the rules look at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Link {
    /// The Task.
    pub id: String,
    /// The parent it names, valid or not.
    pub parent_id: Option<String>,
    /// Its List.
    pub list_id: Option<String>,
    /// Manual order among siblings.
    pub sort_key: String,
    /// Whether it is open (not done, not Won't do).
    pub open: bool,
}

/// Where a row stands in the cycle search: `Walking` marks the path being followed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    New,
    Walking,
    Settled,
}

/// Where each row hangs: the index of its parent in the set, or `None` for a row shown at top
/// level. A link counts only when the parent is in the set (so a missing, deleted or
/// filtered-out parent is no parent) and in the same List, and when following parents never
/// leads back to the row itself (a cycle: every member of it is top level). This one function
/// is the rule for readers and writers alike (the sync conflict rule of ADR 0029): a walk down
/// the tree for a cascade, a delete or an Undo follows only the links it keeps. Linear time.
/// Each row is `(id, parent_id, list_id)`.
pub(crate) fn valid_parents<'a>(
    rows: impl IntoIterator<Item = (&'a str, Option<&'a str>, Option<&'a str>)>,
) -> Vec<Option<usize>> {
    let rows: Vec<_> = rows.into_iter().collect();
    let at: HashMap<&str, usize> = rows.iter().enumerate().map(|(i, r)| (r.0, i)).collect();
    let link: Vec<Option<usize>> = rows
        .iter()
        .map(|(_, parent, list)| {
            let parent = *at.get((*parent)?)?;
            (rows[parent].2 == *list).then_some(parent)
        })
        .collect();
    // Each row is visited once: a walk stops at a row already settled, and meeting the path being
    // followed closes a cycle made of exactly the rows from there on.
    let mut mark = vec![Mark::New; rows.len()];
    let mut in_cycle = vec![false; rows.len()];
    for start in 0..rows.len() {
        let mut path = Vec::new();
        let mut at = Some(start);
        while let Some(i) = at {
            match mark[i] {
                Mark::Settled => break,
                Mark::Walking => {
                    if let Some(from) = path.iter().position(|p| *p == i) {
                        for member in &path[from..] {
                            in_cycle[*member] = true;
                        }
                    }
                    break;
                }
                Mark::New => {
                    mark[i] = Mark::Walking;
                    path.push(i);
                    at = link[i];
                }
            }
        }
        for i in path {
            mark[i] = Mark::Settled;
        }
    }
    // A Task that only hangs below a cycle keeps its parent, which is top level now.
    link.into_iter()
        .enumerate()
        .map(|(i, l)| if in_cycle[i] { None } else { l })
        .collect()
}

fn parents(tasks: &[Task]) -> Vec<Option<usize>> {
    valid_parents(
        tasks
            .iter()
            .map(|t| (t.id.as_str(), t.parent_id.as_deref(), t.list_id.as_deref())),
    )
}

/// The rows below `roots` through valid links only, level by level (parents before their
/// children), each level in manual order. A row is walked only when `keep` says so (a walk
/// through closed Tasks only keeps closed ones). `roots` that are not in `links` have nothing
/// below them.
pub(crate) fn below(
    links: &[Link],
    roots: &[&str],
    keep: impl Fn(&Link) -> bool,
) -> Vec<Vec<usize>> {
    let parent = valid_parents(
        links
            .iter()
            .map(|l| (l.id.as_str(), l.parent_id.as_deref(), l.list_id.as_deref())),
    );
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); links.len()];
    for (i, p) in parent.iter().enumerate() {
        if let Some(p) = p {
            children[*p].push(i);
        }
    }
    let by_id: HashMap<&str, usize> = links
        .iter()
        .enumerate()
        .map(|(i, l)| (l.id.as_str(), i))
        .collect();
    let mut seen: HashSet<usize> = roots.iter().filter_map(|r| by_id.get(r).copied()).collect();
    let mut level: Vec<usize> = seen.iter().copied().collect();
    let mut out = Vec::new();
    while !level.is_empty() {
        let mut next: Vec<usize> = level
            .iter()
            .flat_map(|i| children[*i].iter().copied())
            .filter(|c| keep(&links[*c]) && seen.insert(*c))
            .collect();
        next.sort_by(|a, b| {
            (&links[*a].sort_key, &links[*a].id).cmp(&(&links[*b].sort_key, &links[*b].id))
        });
        if !next.is_empty() {
            out.push(next.clone());
        }
        level = next;
    }
    out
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

    fn link(id: &str, parent: Option<&str>, list: Option<&str>, open: bool) -> Link {
        Link {
            id: id.to_owned(),
            parent_id: parent.map(str::to_owned),
            list_id: list.map(str::to_owned),
            sort_key: id.to_owned(),
            open,
        }
    }

    fn walk(links: &[Link], root: &str, keep: impl Fn(&Link) -> bool) -> Vec<Vec<String>> {
        below(links, &[root], keep)
            .into_iter()
            .map(|level| level.into_iter().map(|i| links[i].id.clone()).collect())
            .collect()
    }

    #[test]
    fn a_walk_down_follows_only_the_links_the_readers_keep() {
        let links = vec![
            link("a", None, None, true),
            link("b", Some("a"), None, true),
            link("c", Some("b"), None, false),
            link("elsewhere", Some("a"), Some("l2"), true),
            link("x", Some("y"), None, true),
            link("y", Some("x"), None, true),
            link("below_x", Some("x"), None, true),
            link("orphan", Some("deleted"), None, true),
        ];
        assert_eq!(
            walk(&links, "a", |_| true),
            [["b"].to_vec(), ["c"].to_vec()]
        );
        assert_eq!(walk(&links, "b", |l| !l.open), [["c"]]);
        // A cycle's members are not each other's Sub-tasks; what hangs below one is.
        assert_eq!(walk(&links, "x", |_| true), [["below_x"]]);
        assert_eq!(walk(&links, "y", |_| true), Vec::<Vec<String>>::new());
        assert!(walk(&links, "deleted", |_| true).is_empty());
    }

    #[test]
    fn a_long_chain_with_a_cycle_at_its_end_is_settled_in_linear_time() {
        let n = 20_000;
        let mut links: Vec<Link> = (0..n)
            .map(|i| link(&format!("t{i}"), Some(&format!("t{}", i + 1)), None, true))
            .collect();
        links[n - 1].parent_id = Some("t0".to_owned());
        let parents = valid_parents(
            links
                .iter()
                .map(|l| (l.id.as_str(), l.parent_id.as_deref(), l.list_id.as_deref())),
        );
        assert!(parents.iter().all(Option::is_none), "one big cycle");
    }
}
