//! A tick from a widget row: ask about open steps first, as the app does.

use mnemora_core::changelog;
use mnemora_todo::LocalNow;
use serde_json::json;

use super::{Outcome, Source, reply, widget_mark};

/// Ticks a Task through the app's own rules (`complete_task`: History, change log, Repeats). One
/// with open steps is asked about first, as in the app, unless `tick_steps` already answers.
pub(super) fn complete(
    source: &dyn Source,
    id: &str,
    tick_steps: Option<bool>,
    local: &LocalNow,
) -> String {
    if tick_steps.is_none() {
        let asked = source.run(&mut |conn| {
            let task = mnemora_todo::task(conn, id)?;
            let count = mnemora_todo::open_steps(&task.notes);
            let open = task.state == mnemora_todo::TaskState::Open && count > 0;
            Ok(json!({ "open": open, "count": count, "title": mnemora_todo::plain_title(&task.title) }))
        });
        match asked {
            Outcome::Ok(v) if v["open"] == true => {
                return reply(Outcome::Ok(json!({
                    "kind": "open_steps", "task_id": id, "title": v["title"], "count": v["count"],
                })));
            }
            Outcome::Ok(_) => {}
            other => return reply(other),
        }
    }
    reply(source.write(&mut |conn| {
        changelog::marked(widget_mark(), || {
            let done = mnemora_todo::complete_steps(conn, id, tick_steps == Some(true), local)?;
            // A parent takes its open Sub-tasks with it (ADR 0029): how many, for whoever says so.
            Ok(json!({ "kind": "completed", "cascaded": done.cascaded }))
        })
    }))
}
