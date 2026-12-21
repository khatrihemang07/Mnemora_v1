//! The native Task sheet's requests (`method: "sheet"`): one Task and one thing done to it. The
//! rules and words are `mnemora-todo`'s; this file marks writes as the widget's, tells a running
//! app, keeps Sync's editing holds and names the devices History shows.

use mnemora_core::changelog::{self, Mark, Source as LogSource};
use mnemora_core::db::Connection;
use mnemora_core::editing;
use mnemora_core::error::{AppError, ErrorCode};
use mnemora_core::local_time;
use mnemora_core::util::now_ms;
use mnemora_todo::{Draft, HoldScope, LocalNow, SheetContext, SheetOutcome, SheetWrite};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Outcome, Source, Status, encode, reply};

/// The Sync entity a Task's holds are on.
const TASK_ENTITY: &str = "todo_task";

/// One request of the Task sheet.
#[derive(Deserialize)]
pub(super) struct SheetRequest {
    task_id: String,
    local: LocalNow,
    /// The device's IANA time zone, for the sheet's stamps.
    zone: String,
    action: Action,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Action {
    /// The sheet as it is now.
    Read,
    /// The Edit task view as typed so far. Writes nothing.
    ReadEdit {
        #[serde(flatten)]
        draft: Draft,
    },
    /// The List picker's rows.
    Lists,
    /// The Edit task view is open on this part: changes from other devices wait.
    Hold { scope: HoldScope },
    /// The view is done with it: what waited is merged.
    Release { scope: HoldScope },
    /// A control that changes something.
    #[serde(untagged)]
    Write(SheetWrite),
}

fn internal(what: &str) -> AppError {
    AppError::new(ErrorCode::Internal, what.to_owned())
}

pub(super) fn handle(source: &dyn Source, request: SheetRequest) -> String {
    let SheetRequest {
        task_id,
        local,
        zone,
        action,
    } = request;
    let id = task_id.as_str();
    if local_time::day(0, &zone).is_none() {
        return reply(Outcome::Err(AppError::new(
            ErrorCode::Validation,
            "That time zone is not known",
        )));
    }
    // A hold is released, and a toast undone, whether the Task is still there or not.
    let needs_task = !matches!(
        action,
        Action::Release { .. } | Action::Write(SheetWrite::Undo { .. })
    );
    if needs_task {
        match source.run(&mut |conn| Ok(json!(exists(conn, id)?))) {
            Outcome::Ok(Value::Bool(false)) => return reply(Outcome::Status(Status::NotFound)),
            Outcome::Ok(_) => {}
            other => return reply(other),
        }
    }
    match action {
        Action::Read => reply(
            source.run(&mut |conn| view(source, conn, id, &local, &zone, &SheetOutcome::default())),
        ),
        Action::ReadEdit { draft } => reply(source.run(&mut |conn| {
            let reading = mnemora_todo::read_edit(conn, id, &draft, &local)?;
            Ok(json!({ "reading": encode(&reading)? }))
        })),
        Action::Lists => reply(source.run(&mut |conn| lists(conn, id))),
        Action::Hold { scope } => reply(hold(source, id, scope)),
        Action::Release { scope } => reply(release(source, id, scope)),
        Action::Write(write) => reply(run_write(source, id, &write, &local, &zone)),
    }
}

fn exists(conn: &Connection, id: &str) -> Result<bool, AppError> {
    match mnemora_todo::task(conn, id) {
        Ok(_) => Ok(true),
        Err(e) if e.code == ErrorCode::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// The reply of a read or a write: the sheet as it now is (none once the Task is gone, so the
/// sheet closes), with the write's toast or question.
fn view(
    source: &dyn Source,
    conn: &Connection,
    id: &str,
    local: &LocalNow,
    zone: &str,
    outcome: &SheetOutcome,
) -> Result<Value, AppError> {
    let device = source.device().ok_or_else(|| internal("No device"))?;
    let name = device
        .get()
        .sync
        .name
        .unwrap_or_else(mnemora_sync::default_device_name);
    let devices = crate::activity::device_names(conn, &name)?;
    // The id the records are stamped with, as the database has it.
    let this_device = mnemora_core::hlc::device_id(conn)?;
    let context = SheetContext {
        local,
        zone,
        devices: &devices,
        this_device: &this_device,
    };
    let mut sheet = mnemora_todo::sheet(conn, id, &context)?;
    if let Some(sheet) = &mut sheet {
        sheet.app_theme = source.app_theme();
        super::files::fill(conn, sheet)?;
    }
    let mut value = encode(outcome)?;
    let fields = value
        .as_object_mut()
        .ok_or_else(|| internal("Could not encode the reply"))?;
    let gone = sheet.is_none();
    // Gone with no toast to say why: the app says this and closes.
    let message = (gone && outcome.toast.is_none()).then_some(super::GONE);
    fields.insert("close".into(), gone.into());
    fields.insert("message".into(), message.into());
    fields.insert("sheet".into(), encode(&sheet)?);
    Ok(value)
}

fn lists(conn: &Connection, id: &str) -> Result<Value, AppError> {
    let current = mnemora_todo::task(conn, id)?.list_id;
    let mut rows = vec![json!({
        "id": null, "name": "Inbox", "emoji": null, "current": current.is_none(),
    })];
    rows.extend(
        mnemora_todo::widget_lists(conn)?
            .lists
            .into_iter()
            .map(|l| {
                let here = current.as_deref() == Some(l.id.as_str());
                json!({ "id": l.id, "name": l.name, "emoji": l.emoji, "current": here })
            }),
    );
    Ok(json!({ "lists": rows }))
}

fn run_write(
    source: &dyn Source,
    id: &str,
    write: &SheetWrite,
    local: &LocalNow,
    zone: &str,
) -> Outcome {
    let mark = Mark {
        source: Some(LogSource::Widget),
        undo: matches!(write, SheetWrite::Undo { .. }),
    };
    let mut changed = false;
    let outcome = source.write(&mut |conn| {
        let done = changelog::marked(mark, || {
            mnemora_todo::sheet_write(conn, id, write.clone(), local)
        })?;
        changed = done.wrote();
        view(source, conn, id, local, zone, &done)
    });
    // As in the app, where editing a Comment's text does not redraw the widget.
    if changed && !matches!(write, SheetWrite::CommentEdit { .. }) {
        source.changed();
    }
    outcome
}

/// Takes or renews the hold, as the app's `editing_hold`: only while Sync is on.
fn hold(source: &dyn Source, id: &str, scope: HoldScope) -> Outcome {
    let on = source.device().is_some_and(|d| d.get().sync.enabled);
    source.run(&mut |conn| {
        if on {
            editing::hold(conn, TASK_ENTITY, id, scope.as_str(), now_ms())?;
        }
        Ok(json!({ "held": on }))
    })
}

/// Ends the hold and merges what waited, as the app's `editing_release`.
fn release(source: &dyn Source, id: &str, scope: HoldScope) -> Outcome {
    let Some(device) = source.device().filter(|d| d.get().sync.enabled) else {
        return Outcome::Ok(json!({ "held": false }));
    };
    let (me, modules) = (device.device_id(), source.modules());
    let mut changed = Vec::new();
    let outcome = source.run(&mut |conn| {
        let tx = conn.transaction()?;
        editing::release(&tx, TASK_ENTITY, id, scope.as_str())?;
        let released = crate::editing::settle(&tx, &modules, &me)?;
        tx.commit()?;
        changed = released;
        Ok(json!({ "held": false }))
    });
    // Outside the connection: the app's screens read it when told.
    source.announce(changed);
    outcome
}
