//! Makes Reflections for real on a copy of the Sandbox, to read them: the same loop the app runs
//! (what is due, one Step each, the checks, the carry-over), over the seeded life fixture, with a
//! real Provider. Writes `reflections-run.md` and the raw requests and replies in `raw/`. The
//! Sandbox itself is never written.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use mnemora_ai::{Calendar, Failed, KeyStore, Made, Period, WeekStart};
use mnemora_core::db;
use mnemora_core::local_time;
use mnemora_core::util::now_ms;
use mnemora_harness::{Provider, Request, StreamEvent, ToolProtocol};

use super::provider::{default_model, pick_provider};
use super::run::copy_database;
use crate::ai_seed::{self, DbState};
use crate::qa_cli::{exit_code, unknown, value};
use crate::state::lock;

const USAGE: &str =
    "usage: cargo run -p mnemora-app --features seed --example ai_reflect -- --out <folder> [options]
  --out <folder>      where the report and the raw requests are written (required)
  --provider <name>   the Provider to ask (default: the Sandbox's only one, or the one used last)
  --model <id>        the Model id (default: the Model last used with that Provider)
  --zone <zone>       the calendar's IANA zone (default: this Mac's)
  --base <folder>     the platform data folder the Sandbox lives in (default: this user's)
  --data-dir <folder> the Sandbox data folder (default: the one the Sandbox app would use)
  --max <n>           stop after n Reflections (default: all that are due)
  --keep              keep the copy (<out>/reflect-copy.db) with the Reflections in it, to ask questions over";

struct Args {
    help: bool,
    out: Option<PathBuf>,
    provider: Option<String>,
    model: Option<String>,
    zone: Option<String>,
    base: Option<PathBuf>,
    data_dir: Option<PathBuf>,
    max: usize,
    keep: bool,
}

fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Args, String> {
    let mut out = Args {
        help: false,
        out: None,
        provider: None,
        model: None,
        zone: None,
        base: None,
        data_dir: None,
        max: usize::MAX,
        keep: false,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => out.help = true,
            "--out" => out.out = Some(PathBuf::from(value(&mut args, &arg)?)),
            "--provider" => out.provider = Some(value(&mut args, &arg)?),
            "--model" => out.model = Some(value(&mut args, &arg)?),
            "--zone" => out.zone = Some(value(&mut args, &arg)?),
            "--base" => out.base = Some(PathBuf::from(value(&mut args, &arg)?)),
            "--data-dir" => out.data_dir = Some(PathBuf::from(value(&mut args, &arg)?)),
            "--keep" => out.keep = true,
            "--max" => {
                out.max = value(&mut args, &arg)?
                    .parse()
                    .map_err(|_| "--max takes a number".to_owned())?;
            }
            other => return Err(unknown(other)),
        }
    }
    Ok(out)
}

/// Runs from the command line: 0 when the report was written, 1 when refused or failed.
pub fn run_cli<I: IntoIterator<Item = String>>(args: I) -> i32 {
    exit_code("ai_reflect", USAGE, parse(args), |a| a.help, execute)
}

fn execute(options: &Args) -> Result<String, String> {
    let out = options.out.clone().ok_or("--out <folder> is needed")?;
    let real_base = ai_seed::platform_data_root()?;
    let (paths, production) = ai_seed::sandbox_paths(
        &real_base,
        options.base.as_deref(),
        options.data_dir.as_deref(),
    )?;
    std::fs::create_dir_all(out.join("raw")).map_err(|e| format!("{}: {e}", out.display()))?;
    ai_seed::refuse_production(&[out.as_path()], &production)?;
    if !matches!(ai_seed::inspect(&paths.db_file)?, DbState::Seeded) {
        return Err(
            "the Sandbox database is not the seeded fixture; seed a scratch base first".into(),
        );
    }
    let copy = out.join("reflect-copy.db");
    copy_database(&paths.db_file, &copy)?;
    let result = run_on_copy(options, &paths.config_dir, &copy, &out);
    let removed = if options.keep {
        Ok(())
    } else {
        ai_seed::remove_database(&copy)
    };
    let text = result?;
    removed?;
    Ok(text)
}

/// Passes every Step to the real Provider and keeps what was sent and what came back.
struct Tap {
    inner: Arc<dyn Provider>,
    log: Mutex<Vec<(Request, String)>>,
}

impl Provider for Tap {
    fn name(&self) -> &str {
        self.inner.name()
    }
    fn model(&self) -> &str {
        self.inner.model()
    }
    fn tool_protocol(&self) -> ToolProtocol {
        self.inner.tool_protocol()
    }
    fn stream(
        &self,
        request: &Request,
        halt: &dyn Fn() -> bool,
        emit: &mut dyn FnMut(StreamEvent),
    ) {
        let mut text = String::new();
        self.inner.stream(request, halt, &mut |event| {
            if let StreamEvent::TextDelta(delta) = &event {
                text.push_str(delta);
            }
            emit(event);
        });
        lock(&self.log).push((request.clone(), text));
    }
}

fn run_on_copy(
    options: &Args,
    config_dir: &Path,
    copy: &Path,
    out: &Path,
) -> Result<String, String> {
    let conn = db::open(copy).map_err(|e| e.to_string())?;
    let keys = KeyStore::new(config_dir.join(crate::AI_KEYS_DIR));
    let providers = mnemora_ai::list_providers(&conn, &keys).map_err(|e| e.message)?;
    let usage = mnemora_ai::model_usage(&conn).map_err(|e| e.message)?;
    let chosen = pick_provider(&providers, options.provider.as_deref(), &usage)?;
    let model = options
        .model
        .clone()
        .or_else(|| default_model(&usage, &chosen.id))
        .ok_or("pass --model")?;
    let prepared =
        mnemora_ai::prepare_run(&conn, &keys, &chosen.id, &model).map_err(|e| e.message)?;
    let zone = options
        .zone
        .clone()
        .or_else(ai_seed::system_zone)
        .ok_or("pass --zone")?;
    let week_start = mnemora_core::settings::stored(&conn, "core", "week_start")
        .map_err(|e| e.message)?
        .and_then(|v| v.as_str().and_then(WeekStart::parse))
        .unwrap_or(WeekStart::Monday);
    let modules = crate::modules();
    let digesters = crate::ai_reflections::digesters_of(&conn, &modules).map_err(|e| e.message)?;
    let activity = crate::activity::engine(&modules);
    let real = mnemora_ai::build(
        &prepared.record,
        &prepared.choice.model,
        prepared.key.clone(),
    );
    let tap = Arc::new(Tap {
        inner: real,
        log: Mutex::new(Vec::new()),
    });
    let provider: Arc<dyn Provider> = tap.clone();
    let db = Mutex::new(conn);
    let mut report = format!(
        "# Reflections made for real\n\nProvider {} ({}), Model {}, zone {zone}, weeks start {week_start:?}.\n\n",
        prepared.record.name,
        prepared.record.kind.label(),
        model
    );
    let made = make_due(
        &db,
        &provider,
        &digesters,
        &activity,
        (zone.as_str(), week_start),
        options.max,
        &mut report,
    )?;
    write_raw(out, &tap)?;
    let path = out.join("reflections-run.md");
    std::fs::write(&path, &report).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(format!("Made {made} Reflections. Wrote {}", path.display()))
}

/// Makes what is due, one Reflection at a time, up to `max`, and adds each to the report.
fn make_due(
    db: &Mutex<db::Connection>,
    provider: &Arc<dyn Provider>,
    digesters: &[Box<dyn mnemora_core::digest::Digester>],
    activity: &mnemora_core::activity::Activity,
    (zone, week_start): (&str, WeekStart),
    max: usize,
    report: &mut String,
) -> Result<usize, String> {
    let mut skip = std::collections::HashSet::<Period>::new();
    let mut made = 0usize;
    while made < max {
        let cal = Calendar {
            now: now_ms(),
            zone: zone.to_owned(),
            week_start,
        };
        let due = mnemora_ai::reflections_due(&lock(db), digesters, activity, &cal, &skip)
            .map_err(|e| e.message)?;
        let Some(period) = due.into_iter().next() else {
            break;
        };
        let started = Instant::now();
        let clock = || now_ms();
        let result =
            mnemora_ai::make_reflection(db, provider, digesters, activity, &period, &cal, &clock);
        let seconds = started.elapsed().as_secs();
        let title = format!(
            "{} {} ({})",
            period.kind.as_str(),
            period.start,
            local_time::short_day(&period.start).unwrap_or_default()
        );
        match result {
            Ok(Made::Reflection(new)) => {
                made += 1;
                report.push_str(&reflection_md(&title, &new, seconds));
                mnemora_ai::upsert_reflection(&lock(db), &new, new.made_at)
                    .map_err(|e| e.message)?;
            }
            Ok(Made::Nothing) => {
                skip.insert(period);
            }
            Err(Failed::Provider(f)) => {
                let _ = write!(
                    report,
                    "## {title}\n\nProvider failed: {f:?} after {seconds}s. Stopping.\n\n"
                );
                break;
            }
            Err(Failed::Invalid(why)) => {
                let _ = write!(
                    report,
                    "## {title}\n\nGave up after two tries: {why} ({seconds}s).\n\n"
                );
                skip.insert(period);
            }
            Err(Failed::Internal(e)) => return Err(e.message),
        }
    }
    Ok(made)
}

/// Writes every Step the real Provider was sent, and what it answered, to `raw/`.
fn write_raw(out: &Path, tap: &Tap) -> Result<(), String> {
    for (at, (request, reply)) in lock(&tap.log).iter().enumerate() {
        let text = format!(
            "## System\n\n{}\n\n## Messages\n\n{:#?}\n\n## Reply\n\n{reply}\n",
            request.system, request.messages
        );
        std::fs::write(out.join("raw").join(format!("step-{at:02}.md")), text)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn reflection_md(title: &str, new: &mnemora_ai::NewReflection, seconds: u64) -> String {
    let mut text = format!(
        "## {title}\n\n{seconds}s. **{}**\n\n{}\n\n",
        new.verdict, new.body
    );
    if new.next.is_empty() {
        text.push_str("Next: none.\n\n");
    } else {
        text.push_str("Next:\n");
        for item in &new.next {
            let _ = writeln!(
                text,
                "- {} {} (since {}, source {})",
                item.kind.as_str(),
                item.line,
                item.since.as_deref().unwrap_or("-"),
                item.source_id.as_deref().unwrap_or("-")
            );
            if let Some(proposal) = &item.proposal {
                let _ = writeln!(
                    text,
                    "  - proposal: {}",
                    serde_json::to_string(proposal).unwrap_or_default()
                );
            }
        }
        text.push('\n');
    }
    text
}
