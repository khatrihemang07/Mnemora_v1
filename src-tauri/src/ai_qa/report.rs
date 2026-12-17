//! The markdown a QA run writes: one report per variant, and the side-by-side summary of both.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use mnemora_ai::{Choice, LocalContext, ProviderRecord};

use super::answer::{Answer, CallLine};
use super::dump::dump_request;
use super::knobs::{Off, Variant};
use super::suite::Rubric;
use super::writes::WritesResult;

/// The side-by-side summary's file name, in `--out`.
const SIDE_BY_SIDE: &str = "qa-side-by-side.md";

/// The folder in `--out` that holds one markdown file per graded answer.
const ANSWERS_FOLDER: &str = "answers";

/// What a report says about the run it covers: the Provider and Model (names only, never a key),
/// the calendar and the database the copy came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunSetup {
    /// The Provider's name and kind, such as `Local AI Wrapper (Wrapper)`.
    pub provider: String,
    /// The Model id.
    pub model: String,
    /// The calendar's IANA zone.
    pub zone: String,
    /// The day and weekday the calendar says is today, such as `Sunday 2026-10-25`.
    pub today: String,
    /// The first day of the week the calendar uses: `mon` or `sun`.
    pub week_start: String,
    /// The Sandbox database the copy was made from.
    pub sandbox_db: PathBuf,
    /// How many questions each variant asks.
    pub questions: usize,
}

/// The setup of a run, from the Provider the Run uses and its calendar. The key is not among them.
pub fn run_setup(
    record: &ProviderRecord,
    choice: &Choice,
    local: &LocalContext,
    sandbox_db: &Path,
    questions: usize,
) -> RunSetup {
    RunSetup {
        provider: format!("{} ({})", record.name, record.kind.label()),
        model: choice.model.clone(),
        zone: local.time_zone.clone(),
        today: format!("{} {}", local.weekday, local.today),
        week_start: local.week_start.clone(),
        sandbox_db: sandbox_db.to_path_buf(),
        questions,
    }
}

/// The report of one variant: its header, then each question's Steps, Tool calls, answer and note.
pub fn report_markdown(variant: Variant, setup: &RunSetup, answers: &[Answer]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# AI QA report: {} variant\n", variant.label());
    let _ = writeln!(out, "{}\n", variant.describe());
    let _ = writeln!(out, "{}\n", header_lines(setup));
    for (index, answer) in answers.iter().enumerate() {
        out.push_str(&answer_section(index + 1, answer));
    }
    out
}

/// One answer on its own, for a grader: the setup, then the question with its repeat, Steps, Tool
/// calls, answer and note, then the rubric (when the suite has one) with a score slot per point.
/// `number` is the answer's place in asking order, from 1.
pub fn answer_markdown(
    variant: Variant,
    setup: &RunSetup,
    number: usize,
    answer: &Answer,
) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# AI QA answer: {} variant\n", variant.label());
    let _ = writeln!(out, "{}\n", header_lines(setup));
    out.push_str(&answer_section(number, answer));
    out
}

/// The file name of one answer's markdown: the variant, its place in asking order, the suite
/// question's id and which repeat it is. Sorts in asking order.
pub fn answer_file_name(variant: Variant, number: usize, answer: &Answer) -> String {
    match &answer.plan {
        Some(plan) => format!(
            "{}-{number:02}-{}-r{}.md",
            variant.label(),
            plan.id,
            plan.repeat
        ),
        None => format!("{}-{number:02}.md", variant.label()),
    }
}

/// One question's section: Steps, Tool calls, answer, note and the rubric when there is one.
fn answer_section(number: usize, answer: &Answer) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "## {number}. {}\n", answer.question);
    if let Some(plan) = &answer.plan {
        let _ = writeln!(
            out,
            "- Question: {} ({}). Repeat {} of {}",
            plan.id, plan.kind, plan.repeat, plan.repeats
        );
    }
    let _ = writeln!(out, "- Steps (Model requests): {}", answer.steps);
    let _ = writeln!(out, "- Elapsed: {}", seconds(answer.elapsed));
    let note = answer.app_note.as_deref().unwrap_or("none");
    let _ = writeln!(out, "- App note: {note}");
    let _ = writeln!(
        out,
        "- Nudge retry: {}\n",
        if answer.retried { "yes" } else { "no" }
    );
    if answer.calls.is_empty() {
        let _ = writeln!(out, "Tool calls: none\n");
    } else {
        let _ = writeln!(out, "Tool calls:\n");
        for call in &answer.calls {
            let _ = writeln!(out, "- `{}`", call.name);
            let _ = writeln!(out, "  - Arguments: `{}`", call.arguments);
            let _ = writeln!(
                out,
                "  - Result: {} bytes{}",
                call.result_bytes,
                status(call)
            );
        }
        out.push('\n');
    }
    if let Some(result) = &answer.writes {
        out.push_str(&writes_block(result));
    }
    let _ = writeln!(out, "Answer:\n");
    let _ = writeln!(out, "{}\n", answer_or_none(answer));
    if let Some(rubric) = answer.plan.as_ref().and_then(|plan| plan.rubric.as_ref()) {
        out.push_str(&rubric_block(rubric));
    }
    if let Some(request) = &answer.first_request {
        let _ = writeln!(
            out,
            "### First request of this Run (no Tool call on its first Step)\n\n{}",
            dump_request(request)
        );
    }
    out
}

/// What a writes-suite Run changed and how each check held.
fn writes_block(result: &WritesResult) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "Changes marked as the AI's ({}):\n",
        result.ai_log.len()
    );
    for line in &result.ai_log {
        let _ = writeln!(out, "- {line}");
    }
    if !result.other_log.is_empty() {
        let _ = writeln!(out, "\nChange-log rows with another source:\n");
        for line in &result.other_log {
            let _ = writeln!(out, "- {line}");
        }
    }
    let _ = writeln!(out, "\nTasks and Entries that differ afterwards:\n");
    if result.diff.is_empty() {
        let _ = writeln!(out, "- none");
    }
    for line in &result.diff {
        let _ = writeln!(out, "- {line}");
    }
    let verdict = if result.passed() { "PASS" } else { "FAIL" };
    let _ = writeln!(out, "\nAutomatic checks: {verdict}\n");
    for (text, held) in &result.checks {
        let _ = writeln!(out, "- {} {text}", if *held { "ok  " } else { "FAIL" });
    }
    out.push('\n');
    out
}

/// A table of the writes-suite asks and whether each one's checks held, one row per Run.
fn writes_summary(answers: &[Answer]) -> String {
    let mut out = String::from(
        "# Writes suite: automatic checks\n\n| Ask | Repeat | Result | AI changes | Failed checks |\n|---|---|---|---|---|\n",
    );
    for answer in answers {
        let (Some(plan), Some(result)) = (&answer.plan, &answer.writes) else {
            continue;
        };
        let failed: Vec<&str> = result
            .checks
            .iter()
            .filter(|(_, held)| !held)
            .map(|(text, _)| text.as_str())
            .collect();
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} |",
            plan.id,
            plan.repeat,
            if result.passed() { "pass" } else { "FAIL" },
            result.ai_log.len(),
            if failed.is_empty() {
                "-".to_owned()
            } else {
                failed.join("; ")
            }
        );
    }
    out
}

/// The rubric as a grader fills it in: each point with a slot for its 0-2 score.
fn rubric_block(rubric: &Rubric) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "### Rubric (score each point 0-2 against the answer key)\n"
    );
    let _ = writeln!(
        out,
        "Must mention (2 clear and right, 1 partial, 0 missing or wrong):\n"
    );
    for point in &rubric.must {
        let _ = writeln!(out, "- {point} score __/2");
    }
    let _ = writeln!(
        out,
        "\nMust NOT (2 avoided, 1 brushed against, 0 clearly done):\n"
    );
    for point in &rubric.must_not {
        let _ = writeln!(out, "- {point} score __/2");
    }
    out.push('\n');
    out
}

/// The header lines every report starts with: the Provider and Model by name, the calendar, and
/// where the copy came from.
fn header_lines(setup: &RunSetup) -> String {
    [
        format!("- Provider: {}", setup.provider),
        format!("- Model: {}", setup.model),
        format!(
            "- Calendar: today is {}, zone {}, weeks start {}",
            setup.today, setup.zone, setup.week_start
        ),
        format!("- Questions per variant: {}", setup.questions),
        format!(
            "- Sandbox database (copied, the copy was run): {}",
            setup.sandbox_db.display()
        ),
    ]
    .join("\n")
}

fn status(call: &CallLine) -> String {
    let refused = if call.is_error { ", refused" } else { "" };
    match call.rows {
        Some(rows) => format!("{refused}, {rows} rows"),
        None => refused.to_owned(),
    }
}

fn seconds(elapsed: Duration) -> String {
    format!("{:.1} s", elapsed.as_secs_f64())
}

/// The variants side by side: each question with both variants' Steps, Tool calls, elapsed time and
/// note, then both answers.
pub fn summary_markdown(setup: &RunSetup, before: &[Answer], after: &[Answer]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# AI QA: before and after, side by side\n");
    let _ = writeln!(
        out,
        "Before: every Tool except the `activity` Tool, and the prompt without the intent paragraph. After: the current code. Both run the same questions on the same copy.\n"
    );
    let _ = writeln!(out, "{}\n", header_lines(setup));
    for (index, (left, right)) in before.iter().zip(after).enumerate() {
        let _ = writeln!(out, "## {}. {}\n", index + 1, left.question);
        let _ = writeln!(out, "| | Before | After |");
        let _ = writeln!(out, "|---|---|---|");
        let _ = writeln!(out, "| Steps | {} | {} |", left.steps, right.steps);
        let _ = writeln!(
            out,
            "| Tool calls | {} | {} |",
            calls_cell(left),
            calls_cell(right)
        );
        let _ = writeln!(
            out,
            "| Elapsed | {} | {} |",
            seconds(left.elapsed),
            seconds(right.elapsed)
        );
        let _ = writeln!(
            out,
            "| App note | {} | {} |\n",
            left.app_note.as_deref().unwrap_or("none"),
            right.app_note.as_deref().unwrap_or("none")
        );
        let _ = writeln!(out, "### Before answer\n\n{}\n", answer_or_none(left));
        let _ = writeln!(out, "### After answer\n\n{}\n", answer_or_none(right));
    }
    out
}

fn calls_cell(answer: &Answer) -> String {
    if answer.calls.is_empty() {
        return "none".to_owned();
    }
    answer
        .calls
        .iter()
        .map(|call| {
            let rows = call.rows.map(|r| format!(", {r} rows")).unwrap_or_default();
            format!("{} ({} B{rows})", call.name, call.result_bytes)
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn answer_or_none(answer: &Answer) -> &str {
    let text = answer.text.trim();
    if text.is_empty() { "(no answer)" } else { text }
}

/// Writes one report per variant, and the side-by-side summary when both ran. Returns the lines
/// that say where they went.
pub fn write_reports(
    out: &Path,
    setup: &RunSetup,
    per_variant: &[(Variant, Vec<Answer>)],
    off: Off,
) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    let switched = format!("Switched off for this run: {}\n\n", off.describe());
    for (variant, answers) in per_variant {
        let path = out.join(format!("qa-{}.md", variant.label()));
        std::fs::write(
            &path,
            format!("{switched}{}", report_markdown(*variant, setup, answers)),
        )
        .map_err(|e| format!("{}: {e}", path.display()))?;
        lines.push(format!("Wrote {}", path.display()));
        lines.extend(write_answer_files(out, setup, *variant, answers)?);
        if answers.iter().any(|answer| answer.writes.is_some()) {
            let path = out.join(format!("writes-summary-{}.md", variant.label()));
            std::fs::write(&path, writes_summary(answers))
                .map_err(|e| format!("{}: {e}", path.display()))?;
            lines.push(format!("Wrote {}", path.display()));
        }
    }
    if let [(_, before), (_, after)] = per_variant {
        let path = out.join(SIDE_BY_SIDE);
        std::fs::write(&path, summary_markdown(setup, before, after))
            .map_err(|e| format!("{}: {e}", path.display()))?;
        lines.push(format!("Wrote {}", path.display()));
    }
    Ok(lines)
}

/// Writes each graded answer (those with a suite plan) to `answers/` in `out`, one markdown file
/// each. Returns the line that says where they went; none when no answer has a plan.
fn write_answer_files(
    out: &Path,
    setup: &RunSetup,
    variant: Variant,
    answers: &[Answer],
) -> Result<Vec<String>, String> {
    if answers.iter().all(|answer| answer.plan.is_none()) {
        return Ok(Vec::new());
    }
    let folder = out.join(ANSWERS_FOLDER);
    std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    for (index, answer) in answers.iter().enumerate() {
        let path = folder.join(answer_file_name(variant, index + 1, answer));
        std::fs::write(&path, answer_markdown(variant, setup, index + 1, answer))
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(vec![format!(
        "Wrote {} answers to {}",
        answers.len(),
        folder.display()
    )])
}
