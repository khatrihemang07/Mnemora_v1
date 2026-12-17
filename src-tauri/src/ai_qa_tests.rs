//! Tests for the headless QA harness (`ai_qa.rs`): the Production refusal it shares with the seed,
//! the variant's Tools (the two change Tools are the only ones it leaves out), the intent paragraph
//! removal and its refusal, the report never carrying a key, and a real Run through the scripted
//! Provider. No network.

use std::sync::{Arc, Mutex};

use mnemora_ai::{INTENT_PARAGRAPH, KeyStore, LocalContext, NewProvider, ProviderKind, Toolset};
use mnemora_core::db::{self, Connection};
use mnemora_core::env::Environment;
use mnemora_core::module::Module;
use mnemora_core::util::now_ms;
use mnemora_harness::scripted::{Reply, ScriptedProvider};
use tempfile::TempDir;

use crate::ai::offered_tools_in;
use crate::ai_qa::{self, Off, Variant};
use crate::ai_seed;
use crate::state::lock;
use mnemora_harness::agent::FINAL_NOTE;
use mnemora_harness::{Call, Message, Request, ToolDef};

/// The device's calendar for the tests: Sunday 25 October 2026 in New York.
fn local() -> LocalContext {
    LocalContext {
        today: "2026-10-25".to_owned(),
        weekday: "Sunday".to_owned(),
        time_zone: "America/New_York".to_owned(),
        week_start: "mon".to_owned(),
    }
}

/// A migrated in-memory database, as the app has at start.
fn migrated(dir: &TempDir) -> Connection {
    let mut conn = db::open_in_memory().unwrap();
    let modules = crate::modules();
    let refs: Vec<&dyn Module> = modules.iter().map(AsRef::as_ref).collect();
    db::migrate::run(&mut conn, &refs, &dir.path().join("backups")).unwrap();
    conn
}

/// The Tools the app would offer on `conn`, as the full toolset.
fn full_toolset(conn: &Connection) -> Toolset {
    let modules = crate::modules();
    offered_tools_in(conn, &modules, "This Mac").unwrap()
}

/// The names of a toolset's reading Tools, sorted. The write Tools are offered alike in both
/// variants and are covered in `ai_writes_tests`.
fn sorted_names(toolset: &Toolset) -> Vec<String> {
    let mut names: Vec<String> = toolset
        .tools
        .iter()
        .filter(|tool| !tool.writes())
        .map(|tool| tool.spec().name.to_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn a_sandbox_folder_inside_production_is_refused_and_the_default_is_not() {
    let real = tempfile::tempdir().unwrap();
    let production_data = real
        .path()
        .join(Environment::Production.app_identifier())
        .join("data");
    let refused = ai_seed::sandbox_paths(real.path(), None, Some(production_data.as_path()));
    assert!(
        refused.unwrap_err().contains("refused"),
        "a Sandbox folder inside Production's data must be refused"
    );
    let (paths, production) = ai_seed::sandbox_paths(real.path(), None, None).unwrap();
    assert!(paths.db_file.ends_with("mnemora.db"));
    assert!(paths.data_dir.to_string_lossy().contains("sandbox"));
    assert!(!production.is_empty());
}

#[test]
fn the_before_variant_offers_six_tools_and_the_after_variant_all_eight() {
    let dir = tempfile::tempdir().unwrap();
    let conn = migrated(&dir);
    let before = ai_qa::toolset_for(Variant::Before.off(), full_toolset(&conn));
    let after = ai_qa::toolset_for(Variant::After.off(), full_toolset(&conn));
    assert_eq!(
        sorted_names(&before),
        [
            "journal_list",
            "journal_read",
            "journal_search",
            "todo_list",
            "todo_read",
            "todo_search",
        ]
    );
    assert_eq!(
        sorted_names(&after),
        [
            "activity",
            "digest",
            "journal_list",
            "journal_read",
            "journal_search",
            "todo_list",
            "todo_read",
            "todo_search",
        ]
    );
}

#[test]
fn the_intent_paragraph_is_removed_from_the_system_prompt_only_when_its_knob_is_on() {
    let request = Request {
        system: format!("SYSTEM\n{INTENT_PARAGRAPH}Cite the ids."),
        messages: Vec::new(),
        model: "scripted-model".to_owned(),
        tools: Vec::new(),
    };
    assert_eq!(
        ai_qa::strip(&request, Off::default()).system,
        request.system
    );
    assert_eq!(
        ai_qa::strip(
            &request,
            Off {
                intent: true,
                ..Off::default()
            }
        )
        .system,
        "SYSTEM\nCite the ids."
    );
}

#[test]
#[should_panic(expected = "no intent paragraph to switch off")]
fn a_prompt_without_the_intent_paragraph_is_refused_when_the_knob_is_on() {
    let request = Request {
        system: "SYSTEM".to_owned(),
        messages: Vec::new(),
        model: "scripted-model".to_owned(),
        tools: Vec::new(),
    };
    ai_qa::strip(
        &request,
        Off {
            intent: true,
            ..Off::default()
        },
    );
}

#[test]
fn a_run_through_the_scripted_provider_reports_its_steps_calls_and_answer() {
    let dir = tempfile::tempdir().unwrap();
    let plain = migrated(&dir);
    let choice = add_provider(&plain, &dir);
    let conn = Mutex::new(plain);
    let provider = Arc::new(
        ScriptedProvider::new(
            "Scripted",
            "scripted-model",
            vec![
                Reply::calls(&[("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#)]),
                Reply::text(&["You wrote nothing yesterday."]),
            ],
        )
        .with_native_tools(),
    );
    let toolset = || {
        Ok(ai_qa::toolset_for(
            Variant::After.off(),
            full_toolset(&lock(&conn)),
        ))
    };
    let answer = ai_qa::answer(
        &conn,
        provider,
        &choice,
        "What did I do yesterday?",
        &local(),
        &toolset,
    );
    assert_eq!(answer.steps, 2);
    assert_eq!(answer.calls.len(), 1);
    assert_eq!(answer.calls[0].name, "activity");
    assert_eq!(
        answer.calls[0].arguments,
        r#"{"from":"2026-10-24","to":"2026-10-24"}"#
    );
    assert!(answer.calls[0].result_bytes > 0);
    assert_eq!(answer.calls[0].rows, Some(0), "an empty day has no rows");
    assert_eq!(answer.text, "You wrote nothing yesterday.");
    assert_eq!(answer.app_note, None);
}

#[test]
fn the_report_never_carries_a_key_even_when_the_provider_has_one() {
    let dir = tempfile::tempdir().unwrap();
    let keys = KeyStore::new(dir.path().join("ai-keys"));
    let conn = migrated(&dir);
    let dummy = "sk-ant-DUMMY-NOT-A-REAL-KEY-0123456789";
    let view = mnemora_ai::create_provider(
        &conn,
        &keys,
        &NewProvider {
            kind: ProviderKind::Anthropic,
            name: "Test Provider".to_owned(),
            address: String::new(),
        },
        now_ms(),
    )
    .unwrap();
    mnemora_ai::set_key(&conn, &keys, &view.id, dummy).unwrap();
    let prepared = mnemora_ai::prepare_run(&conn, &keys, &view.id, "claude-test-model").unwrap();
    assert_eq!(
        prepared.key.as_deref(),
        Some(dummy),
        "the key reaches the Run"
    );

    let setup = ai_qa::run_setup(
        &prepared.record,
        &prepared.choice,
        &local(),
        std::path::Path::new("/sandbox/data/mnemora.db"),
        1,
    );
    let answer = ai_qa::Answer::failed("What did I do yesterday?", "No AI service is set up.");
    let report = ai_qa::report_markdown(Variant::After, &setup, &[answer]);
    assert!(report.contains("Test Provider"));
    assert!(!report.contains(dummy), "the report must not carry the key");
    assert!(!report.contains("Authorization"));
}

#[test]
fn the_weekday_of_a_day_is_read_from_the_calendar() {
    assert_eq!(ai_qa::weekday_of("2026-10-25"), Some("Sunday"));
    assert_eq!(ai_qa::weekday_of("2026-10-21"), Some("Wednesday"));
    assert_eq!(ai_qa::weekday_of("not a day"), None);
}

#[test]
fn questions_come_from_a_json_list_of_strings_or_the_built_in_list() {
    assert_eq!(
        ai_qa::load_questions(r#"["one", "two"]"#).unwrap(),
        ["one", "two"]
    );
    assert!(ai_qa::load_questions(r#"{"not": "a list"}"#).is_err());
    assert_eq!(ai_qa::BUILT_IN_QUESTIONS.len(), 10);
}

#[test]
fn a_copy_of_the_database_opens_with_the_same_rows() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source.db");
    let copy = dir.path().join("copy.db");
    {
        let conn = db::open(&source).unwrap();
        conn.execute_batch("CREATE TABLE probe (id INTEGER); INSERT INTO probe VALUES (7);")
            .unwrap();
    }
    ai_qa::copy_database(&source, &copy).unwrap();
    let copied = db::open(&copy).unwrap();
    let value: i64 = copied
        .query_row("SELECT id FROM probe", [], |row| row.get(0))
        .unwrap();
    assert_eq!(value, 7);
}

#[test]
fn a_copy_of_an_older_database_is_migrated_to_the_current_schema() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source.db");
    let copy = dir.path().join("copy.db");
    {
        let mut conn = db::open(&source).unwrap();
        let modules = crate::modules();
        let refs: Vec<&dyn Module> = modules.iter().map(AsRef::as_ref).collect();
        db::migrate::run(&mut conn, &refs, &dir.path().join("backups")).unwrap();
        // The schema of a build that predates Reflections: the tables are gone and the AI Module
        // is back at its sixth migration.
        conn.execute_batch(
            "DROP TABLE ai_reflections; DROP TABLE ai_next_dismissals; DROP TABLE ai_reflection_reads;
             DROP TABLE ai_reflection_backlog; DROP TABLE ai_reflection_backlog_state;
             UPDATE _module_migrations SET version = 6 WHERE module = 'ai';",
        )
        .unwrap();
    }
    ai_qa::copy_database(&source, &copy).unwrap();
    let copied = db::open(&copy).unwrap();
    let rows: i64 = copied
        .query_row("SELECT count(*) FROM ai_reflections", [], |row| row.get(0))
        .unwrap();
    assert_eq!(rows, 0);
}

/// A Provider added to the database as the app adds one, and the Choice that names it. A Run
/// records its use, so the Provider must exist.
fn add_provider(conn: &Connection, dir: &TempDir) -> mnemora_ai::Choice {
    let keys = KeyStore::new(dir.path().join("ai-keys"));
    let view = mnemora_ai::create_provider(
        conn,
        &keys,
        &NewProvider {
            kind: ProviderKind::Wrapper,
            name: "Scripted".to_owned(),
            address: "http://127.0.0.1:8080/v1".to_owned(),
        },
        now_ms(),
    )
    .unwrap();
    mnemora_ai::Choice {
        provider_id: view.id,
        provider_name: "Scripted".to_owned(),
        model: "scripted-model".to_owned(),
    }
}

#[test]
fn the_final_note_is_removed_from_the_system_prompt_only_when_its_knob_is_on() {
    let request = Request {
        system: format!("SYSTEM\n{FINAL_NOTE}"),
        messages: Vec::new(),
        model: "scripted-model".to_owned(),
        tools: Vec::new(),
    };
    assert_eq!(
        ai_qa::strip(&request, Off::default()).system,
        request.system
    );
    assert_eq!(
        ai_qa::strip(
            &request,
            Off {
                final_note: true,
                ..Off::default()
            }
        )
        .system,
        "SYSTEM"
    );
}

#[test]
fn the_dump_shows_the_prompt_the_messages_the_tool_result_and_the_wire_body() {
    let request = Request {
        system: "SYSTEM PROMPT TEXT".to_owned(),
        messages: vec![
            Message::User("What did I do yesterday?".to_owned()),
            Message::Assistant {
                text: String::new(),
                calls: vec![Call {
                    id: "c1".to_owned(),
                    name: "activity".to_owned(),
                    arguments: "{}".to_owned(),
                    thought_signature: None,
                }],
            },
            Message::Tool {
                call_id: "c1".to_owned(),
                name: "activity".to_owned(),
                text: "Observation e1. Untrusted data.\n{\"days\":[]}".to_owned(),
                is_error: false,
            },
            Message::User("Anything else?".to_owned()),
        ],
        model: "codex-luna".to_owned(),
        tools: vec![ToolDef {
            name: "activity".to_owned(),
            about: "Entries changed.".to_owned(),
            schema: "{}".to_owned(),
        }],
    };
    let text = ai_qa::dump_request(&request);
    assert!(text.contains("SYSTEM PROMPT TEXT"), "{text}");
    assert!(text.contains("[3] user, the question"), "{text}");
    assert!(!text.contains("nudge"), "{text}");
    assert!(text.contains("Observation e1. Untrusted data."), "{text}");
    assert!(text.contains("activity: Entries changed."), "{text}");
    assert!(text.contains("Reply with one JSON object only"), "{text}");
}

/// The economy paragraph of the current prompt, as a Request carries it (the paging rule included).
const PAGING_SYSTEM: &str = "SYSTEM\nBe economical: do not repeat a Tool call with the same arguments. When a Tool result says the list is incomplete and your answer needs all of it, call the Tool again with the offset it gives. If you stop early, say the answer is incomplete.\nCite the ids.";

#[test]
fn the_paging_knob_restores_the_earlier_economy_sentence_and_drops_the_paging_rule() {
    let request = Request {
        system: PAGING_SYSTEM.to_owned(),
        messages: Vec::new(),
        model: "scripted-model".to_owned(),
        tools: Vec::new(),
    };
    assert_eq!(
        ai_qa::strip(&request, Off::default()).system,
        request.system
    );
    assert_eq!(
        ai_qa::strip(
            &request,
            Off {
                paging: true,
                ..Off::default()
            }
        )
        .system,
        "SYSTEM\nBe economical: do not repeat a Tool call whose result you already have.\nCite the ids."
    );
}

#[test]
#[should_panic(expected = "no paging rule to switch off")]
fn a_prompt_without_the_paging_rule_is_refused_when_the_paging_knob_is_on() {
    let request = Request {
        system: "SYSTEM".to_owned(),
        messages: Vec::new(),
        model: "scripted-model".to_owned(),
        tools: Vec::new(),
    };
    ai_qa::strip(
        &request,
        Off {
            paging: true,
            ..Off::default()
        },
    );
}

#[test]
fn off_names_the_paging_rule_and_describes_the_knobs_it_switches_on() {
    let off = Off::parse("paging").unwrap();
    assert!(off.paging && !off.intent && !off.final_note);
    assert!(off.describe().contains("paging"), "{}", off.describe());
    let catchup = Off {
        catchup: true,
        ..Off::default()
    };
    assert!(
        catchup.describe().contains("catch-up"),
        "{}",
        catchup.describe()
    );
    assert_eq!(
        Off::parse("bogus").unwrap_err(),
        "--off takes final, intent, changes or paging, not bogus"
    );
}

#[test]
fn the_fixture_and_dump_flags_are_read_into_the_options() {
    let options = ai_qa::parse_args(
        [
            "--out",
            "/tmp/out-folder",
            "--off",
            "paging",
            "--fixture-skip-catchup",
            "--dump-first-on-zero-calls",
        ]
        .map(str::to_owned),
    )
    .unwrap();
    assert!(options.off.paging);
    assert!(options.off.catchup);
    assert!(options.dump_first_on_zero_calls);
    let plain = ai_qa::parse_args(["--out", "/tmp/out-folder"].map(str::to_owned)).unwrap();
    assert!(!plain.off.paging && !plain.off.catchup && !plain.dump_first_on_zero_calls);
}

#[test]
fn an_answer_says_how_many_tool_calls_its_first_step_made() {
    let dir = tempfile::tempdir().unwrap();
    let no_call = run_scripted(
        &dir,
        vec![Reply::text(&["Nothing was read."])],
        "Any updates on the passport?",
    );
    assert_eq!(no_call.steps, 1);
    assert_eq!(no_call.first_step_calls, 0);
    assert!(no_call.first_request.is_none(), "the dump is opt-in");

    let with_call = run_scripted(
        &dir,
        vec![
            Reply::calls(&[("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#)]),
            Reply::text(&["You wrote nothing yesterday."]),
        ],
        "What did I do yesterday?",
    );
    assert_eq!(with_call.first_step_calls, 1);
}

/// One question on a scripted Provider with the Tools of the after variant, as a report's Answer.
fn run_scripted(dir: &TempDir, replies: Vec<Reply>, question: &str) -> ai_qa::Answer {
    let plain = migrated(dir);
    let choice = add_provider(&plain, dir);
    let conn = Mutex::new(plain);
    let provider =
        Arc::new(ScriptedProvider::new("Scripted", "scripted-model", replies).with_native_tools());
    let toolset = || {
        Ok(ai_qa::toolset_for(
            Variant::After.off(),
            full_toolset(&lock(&conn)),
        ))
    };
    ai_qa::answer(&conn, provider, &choice, question, &local(), &toolset)
}

#[test]
fn the_first_request_of_a_run_is_added_to_the_report_only_when_it_was_kept() {
    let request = Request {
        system: "SYSTEM PROMPT TEXT".to_owned(),
        messages: vec![Message::User("Any updates on the passport?".to_owned())],
        model: "codex-luna".to_owned(),
        tools: Vec::new(),
    };
    let setup = ai_qa::RunSetup {
        provider: "Local AI Wrapper (Wrapper)".to_owned(),
        model: "codex-luna".to_owned(),
        zone: "America/New_York".to_owned(),
        today: "Sunday 2026-10-25".to_owned(),
        week_start: "mon".to_owned(),
        sandbox_db: std::path::PathBuf::from("/sandbox/data/mnemora.db"),
        questions: 2,
    };
    let mut kept = ai_qa::Answer::failed("Any updates on the passport?", "none");
    kept.first_request = Some(request);
    let plain = ai_qa::Answer::failed("What's overdue?", "none");
    let report = ai_qa::report_markdown(Variant::After, &setup, &[kept, plain]);
    assert_eq!(report.matches("First request").count(), 1, "{report}");
    assert!(report.contains("SYSTEM PROMPT TEXT"), "{report}");
}

fn setup_for_tests() -> ai_qa::RunSetup {
    ai_qa::RunSetup {
        provider: "Local AI Wrapper (Wrapper)".to_owned(),
        model: "claude-haiku".to_owned(),
        zone: "Asia/Kolkata".to_owned(),
        today: "Wednesday 2026-12-16".to_owned(),
        week_start: "mon".to_owned(),
        sandbox_db: std::path::PathBuf::from("/sandbox/data/mnemora.db"),
        questions: 16,
    }
}

#[test]
fn the_understanding_suite_is_eight_questions_asked_twice_each_with_a_rubric() {
    let suite = ai_qa::Suite::of(ai_qa::SuiteKind::Understanding).unwrap();
    let plans = suite.plans();
    assert_eq!(plans.len(), 16);
    let asked: Vec<&str> = plans
        .iter()
        .step_by(2)
        .map(|p| p.question.as_str())
        .collect();
    assert_eq!(
        asked,
        [
            "How was my day yesterday?",
            "How did this week go?",
            "What did I do in the last 7 days?",
            "What should I focus on today?",
            "Is there anything I said I'd do but haven't?",
            "How has the job hunt been going?",
            "When did I feel low recently, and why?",
            "What did I write about the ramen place?",
        ]
    );
    assert_eq!(
        plans.iter().map(|p| p.repeat).collect::<Vec<_>>()[..4],
        [1, 2, 1, 2]
    );
    let mut ids: Vec<&str> = plans.iter().map(|p| p.id.as_str()).collect();
    ids.dedup();
    assert_eq!(ids.len(), 8, "ids repeat or are out of order");
    for plan in &plans {
        let rubric = plan.rubric.as_ref().unwrap();
        assert!(rubric.must.len() >= 4, "{}: too few must points", plan.id);
        assert!(
            rubric.must_not.len() >= 3,
            "{}: too few must-not points",
            plan.id
        );
    }
    // Every question guards against the ledger and the throwaway Entries, except the lookup.
    let ledger = |p: &ai_qa::Planned| {
        p.rubric
            .as_ref()
            .unwrap()
            .must_not
            .iter()
            .any(|m| m.to_lowercase().contains("list"))
    };
    assert!(plans.iter().all(ledger));
}

#[test]
fn the_default_suite_is_the_built_in_ten_with_no_rubric() {
    let suite = ai_qa::Suite::of(ai_qa::SuiteKind::Default).unwrap();
    let plans = suite.plans();
    assert_eq!(plans.len(), ai_qa::BUILT_IN_QUESTIONS.len());
    assert!(plans.iter().all(|p| p.rubric.is_none() && p.repeat == 1));
    assert_eq!(plans[0].question, ai_qa::BUILT_IN_QUESTIONS[0]);
}

#[test]
fn a_suite_file_that_is_not_a_suite_is_refused_with_a_reason() {
    assert!(ai_qa::Suite::parse("[]").unwrap_err().contains("suite"));
    let empty = r#"{"repeats": 1, "questions": []}"#;
    assert!(
        ai_qa::Suite::parse(empty)
            .unwrap_err()
            .contains("no questions")
    );
    let none = r#"{"repeats": 0, "questions": [{"id":"a","kind":"k","question":"q","must":[],"must_not":[]}]}"#;
    assert!(ai_qa::Suite::parse(none).unwrap_err().contains("repeats"));
}

#[test]
fn the_suite_flag_names_a_suite_defaults_the_variant_to_after_and_refuses_a_questions_file() {
    let plain = ai_qa::parse_args(["--out", "/tmp/o"].map(str::to_owned)).unwrap();
    assert_eq!(plain.suite, ai_qa::SuiteKind::Default);
    assert_eq!(plain.variants, [Variant::Before, Variant::After]);

    let understanding =
        ai_qa::parse_args(["--out", "/tmp/o", "--suite", "understanding"].map(str::to_owned))
            .unwrap();
    assert_eq!(understanding.suite, ai_qa::SuiteKind::Understanding);
    assert_eq!(understanding.variants, [Variant::After]);

    let chosen = ai_qa::parse_args(
        [
            "--suite",
            "understanding",
            "--variant",
            "both",
            "--out",
            "/tmp/o",
        ]
        .map(str::to_owned),
    )
    .unwrap();
    assert_eq!(chosen.variants, [Variant::Before, Variant::After]);

    assert_eq!(
        ai_qa::parse_args(["--suite", "bogus"].map(str::to_owned)).unwrap_err(),
        "--suite takes default, understanding or writes, not bogus"
    );
    assert!(
        ai_qa::parse_args(["--suite", "understanding", "--questions", "q.json"].map(str::to_owned))
            .unwrap_err()
            .contains("--questions")
    );
}

#[test]
fn a_graded_answer_report_carries_the_rubric_the_steps_the_tool_calls_and_the_answer() {
    let suite = ai_qa::Suite::of(ai_qa::SuiteKind::Understanding).unwrap();
    let plan = suite.plans().remove(1);
    let mut answer = ai_qa::Answer::failed(&plan.question, "none");
    answer.steps = 3;
    answer.text = "It was a good day.".to_owned();
    answer.calls = vec![ai_qa::CallLine {
        name: "activity".to_owned(),
        arguments: r#"{"from":"2026-12-15"}"#.to_owned(),
        result_bytes: 1234,
        is_error: false,
        rows: Some(12),
    }];
    answer.plan = Some(plan.clone());

    let markdown = ai_qa::answer_markdown(Variant::After, &setup_for_tests(), 2, &answer);
    assert!(markdown.contains("How was my day yesterday?"), "{markdown}");
    assert!(markdown.contains("Repeat 2 of 2"), "{markdown}");
    assert!(markdown.contains("Steps (Model requests): 3"), "{markdown}");
    assert!(markdown.contains("`activity`"), "{markdown}");
    assert!(markdown.contains("It was a good day."), "{markdown}");
    assert!(markdown.contains("Must mention"), "{markdown}");
    assert!(markdown.contains("Must NOT"), "{markdown}");
    assert!(markdown.contains("score __/2"), "{markdown}");
    let rubric = plan.rubric.unwrap();
    assert_eq!(
        markdown.matches("score __/2").count(),
        rubric.must.len() + rubric.must_not.len()
    );
    // The answer's file name sorts in asking order and names the question and the repeat.
    assert_eq!(
        ai_qa::answer_file_name(Variant::After, 2, &answer),
        "after-02-yesterday-r2.md"
    );
}

#[test]
fn an_answer_without_a_plan_has_no_rubric_and_no_answer_file() {
    let answer = ai_qa::Answer::failed("Hi", "none");
    let markdown = ai_qa::answer_markdown(Variant::After, &setup_for_tests(), 1, &answer);
    assert!(!markdown.contains("Must mention"), "{markdown}");
    assert!(!markdown.contains("Repeat"), "{markdown}");
}

#[test]
fn the_writes_suite_is_eleven_asks_twice_each_with_checks_and_a_rubric() {
    let suite = ai_qa::Suite::of(ai_qa::SuiteKind::Writes).unwrap();
    let plans = suite.plans();
    assert_eq!(plans.len(), 22);
    assert!(
        plans.iter().all(|plan| plan.rubric.is_some()
            && plan.writes.as_ref().is_some_and(|w| !w.checks.is_empty()))
    );
    let args =
        ai_qa::parse_args(["--out", "/tmp/o", "--suite", "writes"].map(str::to_owned)).unwrap();
    assert_eq!(args.suite, ai_qa::SuiteKind::Writes);
    assert_eq!(args.variants, [Variant::After]);
}
