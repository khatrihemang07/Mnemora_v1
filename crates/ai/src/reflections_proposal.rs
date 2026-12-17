//! Reads the one Proposal a Model may put on a Next item and checks it against the input. A
//! Proposal that cites a Task the input did not hold, or has a date that is not a day, is dropped;
//! it never fails the Reflection. Everything in it is untrusted text: it is applied only by the
//! person's tap, through the Modules' own services.

use std::collections::{HashMap, HashSet};

use mnemora_core::local_time::is_day;
use serde_json::Value;

use crate::types::{Proposal, ProposedTask, Source, TaskChange};

/// What a Proposal is checked against besides the Entries and Tasks of the input.
#[derive(Debug, Clone, Default)]
pub struct Grounds {
    /// The names of the Lists the input mentions, lower case. The Inbox is always there.
    pub lists: HashSet<String>,
    /// Today, `YYYY-MM-DD`: a new Task is never given a Due date before it.
    pub today: String,
}

impl Grounds {
    /// Whether a List of this name was in the input (the Inbox always is).
    fn has_list(&self, name: &str) -> bool {
        let name = name.trim().to_lowercase();
        name == "inbox" || self.lists.contains(&name)
    }
}

/// The most new Tasks one Proposal carries.
pub const NEW_TASKS_MAX: usize = 3;
/// The longest Task title, step or prompt kept, in characters.
const TEXT_CHARS: usize = 300;

fn text(value: &Value, key: &str) -> Option<String> {
    let text = value
        .get(key)?
        .as_str()?
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    (!text.is_empty() && text.chars().count() <= TEXT_CHARS && text.to_lowercase() != "null")
        .then_some(text)
}

/// A date the Model gave: a day, or nothing. `Err` when it is there and is not a day.
fn date(value: &Value, keys: &[&str]) -> Result<Option<String>, ()> {
    for key in keys {
        match value.get(key) {
            None | Some(Value::Null) => {}
            Some(Value::String(s)) if s.trim().is_empty() || s.trim() == "null" => {}
            Some(Value::String(s)) if is_day(s.trim()) => return Ok(Some(s.trim().to_owned())),
            Some(_) => return Err(()),
        }
    }
    Ok(None)
}

/// A Task of the input, by id.
fn task_id(value: &Value, known: &HashMap<String, Source>) -> Option<String> {
    let id = value.get("task_id").or_else(|| value.get("id"))?.as_str()?;
    let id = id.trim();
    known
        .get(id)
        .filter(|s| s.module == "todo")
        .map(|_| id.to_owned())
}

/// The Proposal in `value`, or none when it is not a good one.
pub fn read(value: &Value, known: &HashMap<String, Source>, grounds: &Grounds) -> Option<Proposal> {
    // An item has at most one Proposal: a Model that sends a list gets its first.
    let value = value
        .as_array()
        .map_or(value, |list| list.first().unwrap_or(&Value::Null));
    match value.get("kind")?.as_str()?.trim().to_lowercase().as_str() {
        "new_tasks" | "new_task" => {
            let mut tasks = Vec::new();
            for task in value.get("tasks")?.as_array()? {
                let list = text(task, "list");
                // A List the input never named is not guessed at: the Proposal is dropped.
                if list.as_deref().is_some_and(|l| !grounds.has_list(l)) {
                    return None;
                }
                tasks.push(ProposedTask {
                    title: text(task, "title")?,
                    // A Due date already past is left off, so the button never promises it.
                    due_date: date(task, &["due", "due_date", "date"])
                        .ok()?
                        .filter(|d| d.as_str() >= grounds.today.as_str()),
                    list,
                });
            }
            tasks.truncate(NEW_TASKS_MAX);
            (!tasks.is_empty()).then_some(Proposal::NewTasks { tasks })
        }
        "change_task" => {
            let task_id = task_id(value, known)?;
            let change = match value
                .get("change")?
                .as_str()?
                .trim()
                .to_lowercase()
                .as_str()
            {
                "reschedule" => TaskChange::Reschedule {
                    date: date(value, &["date", "due"]).ok()??,
                },
                "wont_do" => TaskChange::WontDo,
                "move" => TaskChange::Move {
                    list: text(value, "list").filter(|l| grounds.has_list(l))?,
                },
                "add_step" => TaskChange::AddStep {
                    text: text(value, "text")?,
                },
                _ => return None,
            };
            Some(Proposal::ChangeTask { task_id, change })
        }
        "done" => Some(Proposal::Done {
            task_id: task_id(value, known)?,
        }),
        "journal_prompt" => Some(Proposal::JournalPrompt {
            text: text(value, "text").or_else(|| text(value, "prompt"))?,
        }),
        _ => None,
    }
}

/// Checks a Proposal again as the app holds it (one that came from a screen, for a So far, not
/// from the Model): dates are days, texts are present and short, at most [`NEW_TASKS_MAX`] Tasks.
pub fn sound(proposal: &Proposal) -> bool {
    let fine = |t: &str| {
        let t = t.trim();
        !t.is_empty() && t.chars().count() <= TEXT_CHARS && !t.contains('\n')
    };
    match proposal {
        Proposal::NewTasks { tasks } => {
            (1..=NEW_TASKS_MAX).contains(&tasks.len())
                && tasks.iter().all(|t| {
                    fine(&t.title)
                        && t.due_date.as_deref().is_none_or(is_day)
                        && t.list.as_deref().is_none_or(fine)
                })
        }
        Proposal::ChangeTask { task_id, change } => {
            fine(task_id)
                && match change {
                    TaskChange::Reschedule { date } => is_day(date),
                    TaskChange::WontDo => true,
                    TaskChange::Move { list } => fine(list),
                    TaskChange::AddStep { text } => fine(text),
                }
        }
        Proposal::Done { task_id } => fine(task_id),
        Proposal::JournalPrompt { text } => fine(text),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn grounds() -> Grounds {
        Grounds {
            lists: ["health", "home"].map(str::to_owned).into(),
            today: "2026-12-16".to_owned(),
        }
    }

    fn known() -> HashMap<String, Source> {
        [("t1", "todo"), ("e1", "journal")]
            .iter()
            .map(|(id, module)| {
                (
                    (*id).to_owned(),
                    Source {
                        id: (*id).to_owned(),
                        module: (*module).to_owned(),
                        title: String::new(),
                        date: None,
                    },
                )
            })
            .collect()
    }

    #[test]
    fn each_kind_is_read() {
        let k = known();
        let g = grounds();
        let tasks = read(
            &json!({"kind":"new_tasks","tasks":[
                {"title":"Book dentist","due":"2026-12-19","list":"Health"},
                {"title":"Buy stamps","due":null}]}),
            &k,
            &g,
        );
        let Some(Proposal::NewTasks { tasks }) = tasks else {
            panic!("new tasks");
        };
        assert_eq!(tasks.len(), 2);
        assert_eq!(tasks[0].due_date.as_deref(), Some("2026-12-19"));
        assert_eq!(tasks[0].list.as_deref(), Some("Health"));
        assert_eq!(tasks[1].due_date, None);
        assert_eq!(
            read(
                &json!({"kind":"change_task","task_id":"t1","change":"reschedule","date":"2026-12-21"}),
                &k,
                &g
            ),
            Some(Proposal::ChangeTask {
                task_id: "t1".into(),
                change: TaskChange::Reschedule {
                    date: "2026-12-21".into()
                }
            })
        );
        assert!(matches!(
            read(
                &json!({"kind":"change_task","task_id":"t1","change":"wont_do"}),
                &k,
                &g
            ),
            Some(Proposal::ChangeTask {
                change: TaskChange::WontDo,
                ..
            })
        ));
        assert!(matches!(
            read(
                &json!({"kind":"change_task","task_id":"t1","change":"move","list":"Home"}),
                &k,
                &g
            ),
            Some(Proposal::ChangeTask {
                change: TaskChange::Move { .. },
                ..
            })
        ));
        assert!(matches!(
            read(
                &json!({"kind":"change_task","task_id":"t1","change":"add_step","text":"Call"}),
                &k,
                &g
            ),
            Some(Proposal::ChangeTask {
                change: TaskChange::AddStep { .. },
                ..
            })
        ));
        assert_eq!(
            read(&json!({"kind":"done","task_id":"t1"}), &k, &g),
            Some(Proposal::Done {
                task_id: "t1".into()
            })
        );
        assert_eq!(
            read(
                &json!({"kind":"journal_prompt","text":"What would make Friday lighter?"}),
                &k,
                &g
            ),
            Some(Proposal::JournalPrompt {
                text: "What would make Friday lighter?".into()
            })
        );
    }

    #[test]
    fn an_id_the_input_did_not_hold_or_that_is_not_a_task_drops_the_proposal() {
        let k = known();
        let g = grounds();
        assert_eq!(read(&json!({"kind":"done","task_id":"zzz"}), &k, &g), None);
        assert_eq!(read(&json!({"kind":"done","task_id":"e1"}), &k, &g), None);
        assert_eq!(
            read(
                &json!({"kind":"change_task","task_id":"zzz","change":"wont_do"}),
                &k,
                &g
            ),
            None
        );
    }

    #[test]
    fn a_date_that_is_not_a_day_drops_the_proposal() {
        let k = known();
        let g = grounds();
        assert_eq!(
            read(
                &json!({"kind":"change_task","task_id":"t1","change":"reschedule","date":"2026-02-30"}),
                &k,
                &g
            ),
            None
        );
        assert_eq!(
            read(
                &json!({"kind":"change_task","task_id":"t1","change":"reschedule","date":"tomorrow"}),
                &k,
                &g
            ),
            None
        );
        assert_eq!(
            read(
                &json!({"kind":"new_tasks","tasks":[{"title":"A","due":"next week"}]}),
                &k,
                &g
            ),
            None
        );
    }

    #[test]
    fn at_most_three_new_tasks_and_a_title_is_needed() {
        let k = known();
        let g = grounds();
        let many: Vec<Value> = (0..5)
            .map(|n| json!({"title": format!("Task {n}")}))
            .collect();
        let Some(Proposal::NewTasks { tasks }) =
            read(&json!({"kind":"new_tasks","tasks":many}), &k, &g)
        else {
            panic!("new tasks");
        };
        assert_eq!(tasks.len(), NEW_TASKS_MAX);
        assert_eq!(
            read(&json!({"kind":"new_tasks","tasks":[{"title":" "}]}), &k, &g),
            None
        );
        assert_eq!(read(&json!({"kind":"new_tasks","tasks":[]}), &k, &g), None);
        assert_eq!(read(&json!({"kind":"surprise"}), &k, &g), None);
    }

    #[test]
    fn a_list_the_input_never_named_drops_the_proposal() {
        let k = known();
        let g = grounds();
        assert_eq!(
            read(
                &json!({"kind":"new_tasks","tasks":[{"title":"A","list":"Garden"}]}),
                &k,
                &g
            ),
            None
        );
        assert_eq!(
            read(
                &json!({"kind":"change_task","task_id":"t1","change":"move","list":"Garden"}),
                &k,
                &g
            ),
            None
        );
        // A List of the input, in any case, and the Inbox are fine.
        assert!(
            read(
                &json!({"kind":"new_tasks","tasks":[{"title":"A","list":"HEALTH"},{"title":"B","list":"Inbox"}]}),
                &k,
                &g
            )
            .is_some()
        );
    }

    #[test]
    fn a_new_task_with_a_past_due_date_is_kept_without_the_date() {
        let k = known();
        let g = grounds();
        let Some(Proposal::NewTasks { tasks }) = read(
            &json!({"kind":"new_tasks","tasks":[
                {"title":"Past","due":"2026-12-15"},
                {"title":"Today","due":"2026-12-16"}]}),
            &k,
            &g,
        ) else {
            panic!("new tasks");
        };
        assert_eq!(tasks[0].due_date, None);
        assert_eq!(tasks[1].due_date.as_deref(), Some("2026-12-16"));
    }

    #[test]
    fn a_stored_proposal_is_checked_again_before_it_is_applied() {
        assert!(sound(&Proposal::Done {
            task_id: "t1".into()
        }));
        assert!(!sound(&Proposal::Done {
            task_id: " ".into()
        }));
        assert!(!sound(&Proposal::ChangeTask {
            task_id: "t1".into(),
            change: TaskChange::Reschedule {
                date: "soon".into()
            }
        }));
        assert!(!sound(&Proposal::NewTasks { tasks: Vec::new() }));
    }
}
