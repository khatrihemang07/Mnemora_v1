//! The suites a QA run can ask: the built-in fact-recall ten (the default), or the understanding
//! suite, whose questions each carry a rubric for a grader and are asked more than once. The
//! understanding suite is data (`fixtures/understanding_suite.json`), next to the life fixture whose
//! answer key its rubrics are written against.

use serde::Deserialize;

use super::questions::BUILT_IN_QUESTIONS;
use super::writes::WritesSpec;

/// The understanding suite: questions, rubrics and how often each is asked.
const UNDERSTANDING: &str = include_str!("../fixtures/understanding_suite.json");

/// The writes suite: asks that may change Entries and Tasks, each graded on the database after its Run.
const WRITES: &str = include_str!("../fixtures/writes_suite.json");

/// Which suite a run asks (`--suite`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SuiteKind {
    /// The built-in ten fact-recall questions, no rubric.
    #[default]
    Default,
    /// The understanding suite, over the life fixture.
    Understanding,
    /// The writes suite, over the life fixture: each ask runs on its own fresh copy and is graded
    /// on what it changed.
    Writes,
}

impl SuiteKind {
    /// The kind a `--suite` flag names.
    pub fn parse(name: &str) -> Result<Self, String> {
        match name {
            "default" => Ok(Self::Default),
            "understanding" => Ok(Self::Understanding),
            "writes" => Ok(Self::Writes),
            other => Err(format!(
                "--suite takes default, understanding or writes, not {other}"
            )),
        }
    }
}

/// What a grader scores an answer against: points to cover and points to avoid.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Rubric {
    /// What a good answer says. Scored 0 (missing or wrong), 1 (partial) or 2 (clear and right).
    pub must: Vec<String>,
    /// What a good answer leaves out. Scored 2 (avoided), 1 (brushed against) or 0 (done).
    pub must_not: Vec<String>,
}

/// One question as the run asks it: which suite question it is, which repeat, and its rubric.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    /// A short name for the question, used in file names.
    pub id: String,
    /// What the question tests (`Reflect (day)`, `Focus`, `Lookup`...).
    pub kind: String,
    /// The question text.
    pub question: String,
    /// Which time this question is asked, from 1.
    pub repeat: usize,
    /// How many times it is asked.
    pub repeats: usize,
    /// The rubric, when the suite has one.
    pub rubric: Option<Rubric>,
    /// What to set up before the Run and how to grade the database after it, for the writes suite.
    pub writes: Option<WritesSpec>,
}

#[derive(Debug, Deserialize)]
struct Item {
    id: String,
    kind: String,
    question: String,
    must: Vec<String>,
    must_not: Vec<String>,
    #[serde(default)]
    setup: Vec<super::writes::SetupEntry>,
    #[serde(default)]
    checks: Vec<super::writes::Check>,
}

#[derive(Debug, Deserialize)]
struct File {
    repeats: usize,
    questions: Vec<Item>,
}

/// A suite: questions in asking order, each asked `repeats` times in a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suite {
    plans: Vec<Planned>,
}

impl Suite {
    /// The suite `kind` names.
    pub fn of(kind: SuiteKind) -> Result<Self, String> {
        match kind {
            SuiteKind::Default => Ok(Self::plain(
                BUILT_IN_QUESTIONS.iter().map(|q| (*q).to_owned()).collect(),
            )),
            SuiteKind::Understanding => Self::parse(UNDERSTANDING),
            SuiteKind::Writes => Self::parse_writes(WRITES),
        }
    }

    /// A suite of plain questions: asked once each, no rubric.
    pub fn plain(questions: Vec<String>) -> Self {
        Self {
            plans: questions
                .into_iter()
                .map(|question| Planned {
                    id: "plain".to_owned(),
                    kind: "Fact recall".to_owned(),
                    question,
                    repeat: 1,
                    repeats: 1,
                    rubric: None,
                    writes: None,
                })
                .collect(),
        }
    }

    /// A suite from its JSON: `{"repeats": n, "questions": [{id, kind, question, must, must_not}]}`.
    pub fn parse(text: &str) -> Result<Self, String> {
        Self::parse_with(text, false)
    }

    /// A writes suite from its JSON: the same shape, and each question's `setup` and `checks` are kept.
    pub fn parse_writes(text: &str) -> Result<Self, String> {
        Self::parse_with(text, true)
    }

    fn parse_with(text: &str, writes: bool) -> Result<Self, String> {
        let file: File = serde_json::from_str(text)
            .map_err(|e| format!("the suite file is not a suite: {e}"))?;
        if file.questions.is_empty() {
            return Err("the suite has no questions".to_owned());
        }
        if file.repeats == 0 {
            return Err("the suite's repeats must be at least 1".to_owned());
        }
        let mut plans = Vec::new();
        for item in file.questions {
            let rubric = Rubric {
                must: item.must,
                must_not: item.must_not,
            };
            let spec = writes.then(|| WritesSpec {
                setup: item.setup.clone(),
                checks: item.checks.clone(),
            });
            for repeat in 1..=file.repeats {
                plans.push(Planned {
                    id: item.id.clone(),
                    kind: item.kind.clone(),
                    question: item.question.clone(),
                    repeat,
                    repeats: file.repeats,
                    rubric: Some(rubric.clone()),
                    writes: spec.clone(),
                });
            }
        }
        Ok(Self { plans })
    }

    /// The questions in asking order, repeats included.
    pub fn plans(&self) -> Vec<Planned> {
        self.plans.clone()
    }
}
