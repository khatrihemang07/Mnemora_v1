//! The Todo widget's bridge (ADR 0014): one JSON-in, JSON-out function over the same Todo rules
//! as the commands. Kotlin calls it through JNI (`android.rs`); tests call [`handle`] directly.
//!
//! Replies are one of `{"ok": ...}`, `{"status": "not_set_up" | "needs_update" | "not_found"}` or
//! `{"err": {"code", "message"}}`. Nothing here may panic: release builds abort on panic, and the
//! caller is a broadcast receiver.

// Off Android only the tests drive the bridge.
#![cfg_attr(not(any(target_os = "android", test)), allow(dead_code))]

#[cfg(target_os = "android")]
mod android;
mod files;
mod sheet;
pub mod signal;
pub mod source;
mod tick;

use mnemora_core::changelog::{self, Mark, Source as LogSource};
use mnemora_core::error::{AppError, ErrorCode};
use mnemora_todo::{LocalNow, QuickRequest, RepeatRule, Reschedule, SheetRequest, WidgetView};
use serde::Deserialize;
use serde_json::{Value, json};

#[cfg(target_os = "android")]
pub use android::register_app;
pub use source::Source;

/// What the widget can ask.
#[derive(Deserialize)]
#[serde(tag = "method", rename_all = "snake_case")]
enum Request {
    /// A view as the widget draws it, as of the device's clock.
    Snapshot { view: String, local: LocalNow },
    /// The Lists the setup screen offers, with the app's theme.
    Lists,
    /// A tick. A Task with open steps is answered with `open_steps` and left alone unless
    /// `tick_steps` says what to do: `true` ticks every step first, `false` completes as it is.
    Complete {
        id: String,
        tick_steps: Option<bool>,
        local: LocalNow,
    },
    /// What the Quick add sheet needs on opening: placeholder, inherited place, Lists, Settings.
    CaptureContext { view: String, local: LocalNow },
    /// Typed text as the Capture box reads it: highlighted words, chips and the fields the Task
    /// would get. Writes nothing.
    Parse(QuickRequest),
    /// Adds the Task the sheet describes (the app's Capture box rules, ported).
    Add(QuickRequest),
    /// The Quick add's Date sheet: the pick after `action`, and everything it draws. Writes nothing.
    WhenSheet(SheetRequest),
    /// Reschedule: every Overdue Task to the date sheet's pick (no date clears them), as the app
    /// does. Replies with how many changed and the toast's words.
    Reschedule {
        date: Option<String>,
        time: Option<String>,
        repeat: Option<RepeatRule>,
        local: LocalNow,
    },
    /// The native Task sheet: one Task, read or changed.
    Sheet(sheet::SheetRequest),
    /// A file the person picked for a Comment (Kotlin copied it to `path`): brought into the
    /// store and answered as a staged file. Nothing is attached yet.
    ImportFile { path: String },
    /// The Date sheet's "Add time" sheet, for the text typed in it.
    WhenTimes {
        #[serde(default)]
        text: String,
    },
}

/// What a request came to.
pub enum Outcome {
    /// The reply's payload.
    Ok(Value),
    /// The database is not ready; only the app can fix that.
    Status(Status),
    /// It failed.
    Err(AppError),
}

/// Why the widget cannot show Tasks yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// The app has never run here: there is no database.
    NotSetUp,
    /// The app was updated and its migrations have not run yet.
    NeedsUpdate,
    /// The Task asked for does not exist, or is deleted.
    NotFound,
}

/// What the app says of a Task that is gone.
const GONE: &str = "That Task no longer exists";

fn reply(outcome: Outcome) -> String {
    let value = match outcome {
        Outcome::Ok(payload) => json!({ "ok": payload }),
        Outcome::Status(Status::NotSetUp) => json!({ "status": "not_set_up" }),
        Outcome::Status(Status::NeedsUpdate) => json!({ "status": "needs_update" }),
        Outcome::Status(Status::NotFound) => json!({ "status": "not_found", "message": GONE }),
        Outcome::Err(e) => {
            // The code only: the message and details may carry the user's own text.
            tracing::warn!(code = ?e.code, "todo widget request failed");
            json!({ "err": { "code": e.code, "message": e.message } })
        }
    };
    value.to_string()
}

fn encode<T: serde::Serialize>(value: &T) -> Result<Value, AppError> {
    serde_json::to_value(value).map_err(|e| {
        AppError::new(ErrorCode::Internal, "Could not encode the reply").with_details(e)
    })
}

/// Answers one request. Never panics; a malformed request is an `err` reply.
pub fn handle(source: &dyn Source, request: &str) -> String {
    let request: Request = match serde_json::from_str(request) {
        Ok(request) => request,
        Err(e) => {
            // The message is the parser's, never the request text: titles must not reach logs.
            return reply(Outcome::Err(
                AppError::new(ErrorCode::Validation, "That request was not understood")
                    .with_details(e),
            ));
        }
    };
    match request {
        Request::Snapshot { view, local } => reply(source.run(&mut |conn| {
            let view = WidgetView::parse(&view)?;
            let mut snapshot = mnemora_todo::snapshot(conn, &view, &local)?;
            snapshot.app_theme = source.app_theme();
            encode(&snapshot)
        })),
        Request::Lists => reply(source.run(&mut |conn| {
            let mut lists = mnemora_todo::widget_lists(conn)?;
            lists.app_theme = source.app_theme();
            encode(&lists)
        })),
        Request::Complete {
            id,
            tick_steps,
            local,
        } => tick::complete(source, &id, tick_steps, &local),
        Request::Sheet(request) => sheet::handle(source, request),
        Request::ImportFile { path } => reply(files::import(source, &path)),
        Request::CaptureContext { view, local } => reply(source.run(&mut |conn| {
            let view = WidgetView::parse(&view)?;
            encode(&mnemora_todo::capture_context(conn, &view, &local)?)
        })),
        Request::Parse(request) => {
            reply(source.run(&mut |conn| encode(&mnemora_todo::read_quick(conn, &request)?)))
        }
        Request::WhenSheet(request) => {
            reply(source.run(&mut |conn| encode(&mnemora_todo::when_sheet(conn, &request)?)))
        }
        Request::WhenTimes { text } => {
            reply(source.run(&mut |conn| encode(&mnemora_todo::when_times(conn, &text)?)))
        }
        Request::Reschedule {
            date,
            time,
            repeat,
            local,
        } => reply(source.write(&mut |conn| {
            changelog::marked(widget_mark(), || {
                let to = Reschedule {
                    date: date.as_deref(),
                    time: time.as_deref(),
                    repeat: repeat.as_ref(),
                };
                let done = mnemora_todo::move_overdue(conn, to, &local)?;
                Ok(json!({
                    "moved": done.moved,
                    "message": mnemora_todo::rescheduled_message(done.date.as_deref()),
                }))
            })
        })),
        Request::Add(request) => reply(source.write(&mut |conn| {
            changelog::marked(widget_mark(), || {
                let added = mnemora_todo::add_quick(conn, &request)?;
                Ok(json!({
                    "message": added.message,
                    "place": added.place,
                    "task": encode(&added.task)?,
                }))
            })
        })),
    }
}

/// What every change the widget makes is marked with in the change log.
const fn widget_mark() -> Mark {
    Mark {
        source: Some(LogSource::Widget),
        undo: false,
    }
}
