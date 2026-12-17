//! Reads the one Proposal a Model may put on a Next item and checks it against the input. A
//! Proposal that cites a Task the input did not hold, or has a date that is not a day, is dropped;
//! it never fails the Reflection. Everything in it is untrusted text: it is applied only by the
//! person's tap, through the Modules' own services.

use std::collections::HashMap;

use mnemora_core::local_time::is_day;
use serde_json::Value;

use crate::types::{Proposal, ProposedTask, Source, TaskChange};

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
pub fn read(value: &Value, known: &HashMap<String, Source>) -> Option<Proposal> {
    // An item has at most one Proposal: a Model that sends a list gets its first.
    let value = value
        .as_array()
        .map_or(value, |list| list.first().unwrap_or(&Value::Null));
    match value.get("kind")?.as_str()?.trim().to_lowercase().as_str() {
        "new_tasks" | "new_task" => {
            let mut tasks = Vec::new();
            for task in value.get("tasks")?.as_array()? {
                tasks.push(ProposedTask {
                    title: text(task, "title")?,
                    due_date: date(task, &["due", "due_date", "date"]).ok()?,
                    list: text(task, "list"),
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
                    list: text(value, "list")?,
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
        let tasks = read(
            &json!({"kind":"new_tasks","tasks":[
                {"title":"Book dentist","due":"2026-12-19","list":"Health"},
                {"title":"Buy stamps","due":null}]}),
            &k,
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
                &k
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
                &k
            ),
            Some(Proposal::ChangeTask {
                change: TaskChange::WontDo,
                ..
            })
        ));
        assert!(matches!(
            read(
                &json!({"kind":"change_task","task_id":"t1","change":"move","list":"Home"}),
                &k
            ),
            Some(Proposal::ChangeTask {
                change: TaskChange::Move { .. },
                ..
            })
        ));
        assert!(matches!(
            read(
                &json!({"kind":"change_task","task_id":"t1","change":"add_step","text":"Call"}),
                &k
            ),
            Some(Proposal::ChangeTask {
                change: TaskChange::AddStep { .. },
                ..
            })
        ));
        assert_eq!(
            read(&json!({"kind":"done","task_id":"t1"}), &k),
            Some(Proposal::Done {
                task_id: "t1".into()
            })
        );
        assert_eq!(
            read(
                &json!({"kind":"journal_prompt","text":"What would make Friday lighter?"}),
                &k
            ),
            Some(Proposal::JournalPrompt {
                text: "What would make Friday lighter?".into()
            })
        );
    }

    #[test]
    fn an_id_the_input_did_not_hold_or_that_is_not_a_task_drops_the_proposal() {
        let k = known();
        assert_eq!(read(&json!({"kind":"done","task_id":"zzz"}), &k), None);
        assert_eq!(read(&json!({"kind":"done","task_id":"e1"}), &k), None);
        assert_eq!(
            read(
                &json!({"kind":"change_task","task_id":"zzz","change":"wont_do"}),
                &k
            ),
            None
        );
    }

    #[test]
    fn a_date_that_is_not_a_day_drops_the_proposal() {
        let k = known();
        assert_eq!(
            read(
                &json!({"kind":"change_task","task_id":"t1","change":"reschedule","date":"2026-02-30"}),
                &k
            ),
            None
        );
        assert_eq!(
            read(
                &json!({"kind":"change_task","task_id":"t1","change":"reschedule","date":"tomorrow"}),
                &k
            ),
            None
        );
        assert_eq!(
            read(
                &json!({"kind":"new_tasks","tasks":[{"title":"A","due":"next week"}]}),
                &k
            ),
            None
        );
    }

    #[test]
    fn at_most_three_new_tasks_and_a_title_is_needed() {
        let k = known();
        let many: Vec<Value> = (0..5)
            .map(|n| json!({"title": format!("Task {n}")}))
            .collect();
        let Some(Proposal::NewTasks { tasks }) =
            read(&json!({"kind":"new_tasks","tasks":many}), &k)
        else {
            panic!("new tasks");
        };
        assert_eq!(tasks.len(), NEW_TASKS_MAX);
        assert_eq!(
            read(&json!({"kind":"new_tasks","tasks":[{"title":" "}]}), &k),
            None
        );
        assert_eq!(read(&json!({"kind":"new_tasks","tasks":[]}), &k), None);
        assert_eq!(read(&json!({"kind":"surprise"}), &k), None);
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
