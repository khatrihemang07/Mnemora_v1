//! One question's Run in the harness: the steps `ai_run_start` takes, on the calling thread, with the
//! answer read back from the saved entries.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use mnemora_ai::{
    Ask, Choice, EntryPayload, Handles, LocalContext, RunEvent, RunOutcome, Steering, Toolset,
};
use mnemora_core::db::Connection;
use mnemora_core::util::new_id;
use mnemora_harness::{Control, Provider, Request};
use serde_json::Value;

use super::knobs::BEFORE_ONLY_TOOLS;
use super::suite::Planned;
use crate::state::lock;

/// One Tool call of a Run, as the report shows it: its arguments and the size of its result, with
/// the row count for the change Tools.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallLine {
    /// The Tool's name.
    pub name: String,
    /// The arguments the Model sent (JSON text).
    pub arguments: String,
    /// The result's size in bytes, observation label included.
    pub result_bytes: usize,
    /// Whether the Tool refused the call.
    pub is_error: bool,
    /// The rows a change Tool returned across its days; none for other Tools or a refusal.
    pub rows: Option<usize>,
}

/// One question's Run: its Steps, Tool calls, final answer, the app's note and how long it took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// The question as asked.
    pub question: String,
    /// Model requests (Steps) the Run made.
    pub steps: usize,
    /// The Tool calls in order.
    pub calls: Vec<CallLine>,
    /// The Tool calls the Run's first Step made (0 when its first reply was the answer).
    pub first_step_calls: usize,
    /// The final answer's Markdown; empty when the Run gave none.
    pub text: String,
    /// Whether the app retried the first Step once with the nudge (it made no Tool call and the
    /// retry rule matched).
    pub retried: bool,
    /// What the app would tell the person beside the answer, if anything.
    pub app_note: Option<String>,
    /// Wall-clock time of the Run.
    pub elapsed: Duration,
    /// The last request the Provider was sent in this Run, for the dump. None when it sent none.
    pub last_request: Option<Request>,
    /// The first request the Provider was sent in this Run, kept only for a Run that made no Tool
    /// call on its first Step, and only when `--dump-first-on-zero-calls` is set.
    pub first_request: Option<Request>,
    /// Which suite question this answers, with its rubric, when the suite has one.
    pub plan: Option<Planned>,
    /// What the Run changed and how the checks graded it, for a writes-suite ask.
    pub writes: Option<super::writes::WritesResult>,
}

impl Answer {
    /// A question that could not be run at all: no Steps, and the reason as the app note.
    pub fn failed(question: &str, note: &str) -> Self {
        Self {
            question: question.to_owned(),
            steps: 0,
            calls: Vec::new(),
            text: String::new(),
            app_note: Some(note.to_owned()),
            elapsed: Duration::ZERO,
            last_request: None,
            first_request: None,
            first_step_calls: 0,
            retried: false,
            plan: None,
            writes: None,
        }
    }
}

/// Separates the turns of a question that is a short Conversation (`first ||| follow-up`).
pub const TURN_SEPARATOR: &str = " ||| ";

/// Asks one question as a new Conversation, through the same steps `ai_run_start` takes, and reads
/// the answer back from the saved entries. The Run is on this thread; `db` is locked only while a
/// row is read or written, as in the app.
pub fn answer(
    db: &Mutex<Connection>,
    provider: Arc<dyn Provider>,
    choice: &Choice,
    question: &str,
    local: &LocalContext,
    toolset: &dyn Fn() -> Result<Toolset, String>,
) -> Answer {
    let started = Instant::now();
    let (events, ask) = match run_turns(db, &provider, choice, question, local, toolset) {
        Ok(done) => done,
        Err(note) => return Answer::failed(question, &note),
    };
    let elapsed = started.elapsed();
    let first_step_calls = first_step_tool_calls(&events);
    let steps = events
        .iter()
        .filter(|event| matches!(event, RunEvent::StepStarted))
        .count();
    let outcome = events.iter().rev().find_map(|event| match event {
        RunEvent::RunEnded { outcome } => Some(outcome.clone()),
        _ => None,
    });
    let view = match mnemora_ai::conversation(&lock(db), &ask.conversation_id, false) {
        Ok(view) => view,
        Err(error) => return Answer::failed(question, &error.message),
    };
    let mut calls = Vec::new();
    let mut text = String::new();
    let mut budget = None;
    let mut retried = false;
    for entry in &view.entries {
        match &entry.payload {
            EntryPayload::ToolResult {
                name,
                arguments,
                result,
                is_error,
                ..
            } => calls.push(CallLine {
                name: name.clone(),
                arguments: arguments.clone(),
                result_bytes: result.len(),
                is_error: *is_error,
                rows: rows_of(name, result),
            }),
            EntryPayload::Assistant {
                text: reply,
                budget_note,
                ..
            } => {
                text.clone_from(reply);
                budget.clone_from(budget_note);
            }
            EntryPayload::Correction { text } => retried |= text == mnemora_ai::NUDGE,
            _ => {}
        }
    }
    let app_note = match outcome {
        Some(RunOutcome::Failed { message, .. }) => Some(message),
        Some(RunOutcome::Stopped) => Some("The Run was stopped.".to_owned()),
        _ => budget,
    };
    Answer {
        question: question.to_owned(),
        steps,
        calls,
        text,
        app_note,
        elapsed,
        last_request: None,
        first_request: None,
        first_step_calls,
        retried,
        plan: None,
        writes: None,
    }
}

/// Runs each turn of `question` in one Conversation. Returns the events of the last turn and its
/// Ask, or the reason a turn could not be run.
fn run_turns(
    db: &Mutex<Connection>,
    provider: &Arc<dyn Provider>,
    choice: &Choice,
    question: &str,
    local: &LocalContext,
    toolset: &dyn Fn() -> Result<Toolset, String>,
) -> Result<(Vec<RunEvent>, Ask), String> {
    let conversation_id = new_id();
    let mut events = Vec::new();
    let mut last_ask = None;
    for (turn, text) in question.split(TURN_SEPARATOR).enumerate() {
        // Each turn after the first continues the same Conversation.
        events.clear();
        let ask = Ask {
            conversation_id: conversation_id.clone(),
            continues: turn > 0,
            text: text.to_owned(),
            local: local.clone(),
            choice: choice.clone(),
            branch_of: None,
        };
        let question_id = mnemora_ai::begin(db, &ask).map_err(|e| e.message)?;
        let control = Control::new();
        let steering = Steering::new();
        mnemora_ai::execute(
            db,
            provider.clone(),
            &ask,
            &question_id,
            toolset()?,
            Handles {
                control: &control,
                steering: &steering,
            },
            &mut |event| events.push(event),
        );
        last_ask = Some(ask);
    }
    last_ask
        .map(|ask| (events, ask))
        .ok_or_else(|| "The question is empty.".to_owned())
}

/// The Tool calls that finished in the Run's first Step: the events after the first `StepStarted` and
/// before the second. A refused or cut-off call finishes too, so it counts.
fn first_step_tool_calls(events: &[RunEvent]) -> usize {
    let mut steps = 0;
    let mut calls = 0;
    for event in events {
        match event {
            RunEvent::StepStarted => steps += 1,
            RunEvent::ToolEnded { .. } if steps == 1 => calls += 1,
            _ => {}
        }
    }
    calls
}

/// The rows a change Tool returned across its days, from the JSON after the observation line.
fn rows_of(name: &str, result: &str) -> Option<usize> {
    if !BEFORE_ONLY_TOOLS.contains(&name) {
        return None;
    }
    let (_, body) = result.split_once('\n')?;
    let value: Value = serde_json::from_str(body).ok()?;
    let days = value.get("days")?.as_array()?;
    Some(
        days.iter()
            .filter_map(|day| day.get("rows")?.as_array().map(Vec::len))
            .sum(),
    )
}
