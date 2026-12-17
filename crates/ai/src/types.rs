//! The shapes the AI Module sends across IPC. Field names are `snake_case`, as the Journal's are.

use mnemora_core::changelog::RecordRef;
use mnemora_harness::{Failure, StopReason};

use crate::steering::QueuedNote;
use serde::{Deserialize, Serialize};
use specta::Type;

/// The device's calendar, sent with every question so that "last week" means what the person means.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct LocalContext {
    /// Today on the device, `YYYY-MM-DD`.
    pub today: String,
    /// Today's weekday in English, such as "Sunday".
    pub weekday: String,
    /// The device's IANA time zone, such as "Europe/London".
    pub time_zone: String,
    /// The first day of the week: `mon` or `sun`.
    pub week_start: String,
}

/// Who wrote an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    /// The person's question.
    User,
    /// The Model's answer, or a Step that asked for Tools.
    Assistant,
    /// What a Tool returned for one call.
    ToolResult,
    /// A correction turn the Model was sent.
    Correction,
    /// The Provider and Model the following questions use.
    ModelChange,
}

/// A Tool call the Model made, as it was sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CallRecord {
    /// The call's id.
    pub id: String,
    /// The Tool's name.
    pub name: String,
    /// The arguments, as the Model sent them (JSON text).
    pub arguments: String,
    /// The Provider's reasoning token for the call (Gemini), sent back on later Steps. Absent for
    /// every other Provider (null), and in entries written before it was kept (absent, read as null).
    #[serde(default)]
    pub thought_signature: Option<String>,
}

/// An Entry or Task an answer cites, with what the person needs to find it again. Kept in the
/// answer so another device can show it without the Tool results.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct Source {
    /// The Entry's or Task's id.
    pub id: String,
    /// The Module it belongs to, `journal` or `todo`.
    pub module: String,
    /// A label the person recognises it by.
    pub title: String,
    /// Its date (a Page date or a due date), when it has one.
    pub date: Option<String>,
}

/// A change the AI made to an Entry or Task in a Run, kept with the Run so the answer can show a
/// Changes card with an Undo for each row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChangeMade {
    /// The Module that owns it, `journal` or `todo`.
    pub module: String,
    /// The change log's entity kind, `todo_task` or `journal_entry`.
    pub entity: String,
    /// The Entry's or Task's id.
    pub id: String,
    /// What was done: `created`, `changed`, `done`, `wont_do`, `reopened`, `rescheduled`,
    /// `moved`, `appended`, `rewrote` or `deleted`.
    pub verb: String,
    /// A label the person recognises it by, as it was after the change.
    pub title: String,
    /// What changed, in a few words; none when the verb says it.
    pub detail: Option<String>,
    /// The Page date of an Entry, so a link can open its Page; none for a Task, and for a change
    /// kept before it was recorded.
    #[serde(default)]
    pub date: Option<String>,
    /// The change-log record the change was written as: what Activity and Undo name it by.
    pub record: Option<RecordRef>,
}

/// What an entry holds. The tag is the entry's kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EntryPayload {
    /// The person's question.
    User {
        /// The question as typed.
        text: String,
    },
    /// The Model's reply in one Step: the answer when it asks for no Tools, or the Tools it asked
    /// for. The answer carries the Provider and Model as text, so another device can show them.
    Assistant {
        /// The reply's Markdown.
        text: String,
        /// How the reply ended.
        stop: StopReason,
        /// The name of the Provider that answered.
        provider: String,
        /// The Model id that answered.
        model: String,
        /// The Tool calls this Step made, in order.
        calls: Vec<CallRecord>,
        /// The Entries and Tasks the answer cites, which a Tool returned in this Run or earlier on its branch.
        sources: Vec<Source>,
        /// Why the answer may be incomplete, when the Run stopped early (steps or repeated lookups).
        budget_note: Option<String>,
        /// Every change the Run made, in order: what the Changes card lists. Only the Run's
        /// answer carries them; absent (empty) for a Run that changed nothing and for answers
        /// written before the AI could change things.
        #[serde(default)]
        changes: Vec<ChangeMade>,
    },
    /// What a Tool returned for one call.
    ToolResult {
        /// The call it answers.
        call_id: String,
        /// The Tool's name.
        name: String,
        /// The arguments the Model sent (JSON text).
        arguments: String,
        /// What the Model read back, labelled with its observation id.
        result: String,
        /// Whether the call was refused.
        is_error: bool,
        /// The observation id this result is known by in the Run ("e1").
        observation_id: String,
        /// The plain line the activity shows for it.
        summary: String,
        /// The Entries and Tasks it returned, so a later Run on this branch may cite them.
        #[serde(default)]
        items: Vec<Source>,
        /// What the call changed, when it was a write Tool.
        #[serde(default)]
        changes: Vec<ChangeMade>,
    },
    /// A correction the Model was sent, such as a citation no Tool returned.
    Correction {
        /// What the Model was told.
        text: String,
    },
    /// The Conversation switched to another Provider and Model. Carries no text for the Model.
    ModelChange {
        /// The name of the Provider chosen.
        provider_name: String,
        /// The Model id chosen.
        model: String,
    },
}

/// One entry of a Conversation's tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct EntryView {
    /// The entry's id.
    pub id: String,
    /// The entry this one followed, or none for the first question.
    pub parent_id: Option<String>,
    /// When it was written, in milliseconds. Typed as a number for TypeScript (ids and instants
    /// stay below 2^53); specta refuses `i64`.
    #[specta(type = f64)]
    pub created_at: i64,
    /// What it holds.
    pub payload: EntryPayload,
    /// How many questions share this one's place (Try again and Edit add more). Always 1 for an
    /// entry that is not a question, and for a question with no siblings.
    pub sibling_count: u32,
    /// This question's place among them, from 1, oldest first.
    pub sibling_index: u32,
}

/// A Conversation and its entries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ConversationView {
    /// The Conversation's id.
    pub id: String,
    /// Its title: the first question, trimmed.
    pub title: String,
    /// When it was started, in milliseconds (a number for TypeScript, as for entries).
    #[specta(type = f64)]
    pub created_at: i64,
    /// When it last changed, in milliseconds.
    #[specta(type = f64)]
    pub updated_at: i64,
    /// The Provider the Conversation last used, on this device.
    pub provider_id: Option<String>,
    /// The Provider the Conversation last used, by name, as text (other devices may not have it).
    pub provider_name: Option<String>,
    /// The Model the Conversation last used.
    pub model: Option<String>,
    /// Whether a Run is answering in it on this device right now.
    pub running: bool,
    /// The notes waiting for that Run, in the order they will be sent. Empty when none is answering.
    pub queued: Vec<QueuedNote>,
    /// Every entry, oldest first.
    pub entries: Vec<EntryView>,
}

/// How a Run ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum RunOutcome {
    /// The answer was saved.
    Answered,
    /// The person stopped the Run. What was written before is saved, marked as stopped.
    Stopped,
    /// No answer was saved. `message` is one plain sentence; the raw Provider error is never kept.
    Failed {
        /// Why.
        kind: Failure,
        /// What the person should read.
        message: String,
    },
}

/// One step of a Run, in the order it happens. The app wraps each with its Run and Conversation ids.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum RunEvent {
    /// The Run began.
    RunStarted,
    /// An entry was written.
    EntrySaved {
        /// The entry's id.
        entry_id: String,
        /// Who wrote it.
        kind: EntryKind,
    },
    /// The Model is asked.
    StepStarted,
    /// A piece of the answer.
    TextDelta {
        /// The text, as streamed.
        text: String,
    },
    /// A Tool call is running.
    ToolStarted {
        /// The call's id.
        call_id: String,
        /// The Tool's name.
        name: String,
    },
    /// A Tool call finished.
    ToolEnded {
        /// The call's id.
        call_id: String,
        /// The Tool's name.
        name: String,
        /// The plain line the activity shows.
        summary: String,
        /// Whether the call was refused.
        is_error: bool,
        /// What the call changed, when it was a write Tool.
        changes: Vec<ChangeMade>,
    },
    /// The notes waiting to be sent to the Model changed. The last one sent after a Run ends
    /// lists the notes that were never sent, so the person can still send them.
    QueueChanged {
        /// The notes waiting, in the order they will be sent.
        notes: Vec<QueuedNote>,
    },
    /// The Run is over.
    RunEnded {
        /// How it ended.
        outcome: RunOutcome,
    },
}

/// One Conversation in the history: enough to list it and to open it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ConversationSummary {
    /// The Conversation's id.
    pub id: String,
    /// Its title.
    pub title: String,
    /// When it was started, in milliseconds (a number for TypeScript, as for entries).
    #[specta(type = f64)]
    pub created_at: i64,
    /// When it last changed, in milliseconds; the history is newest first by this.
    #[specta(type = f64)]
    pub updated_at: i64,
}

/// One page of the history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ConversationPage {
    /// The Conversations on this page, newest first.
    pub items: Vec<ConversationSummary>,
    /// Whether another page follows this one.
    pub more: bool,
}

/// A Saved question: a question the person runs with one tap.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SavedQuestion {
    /// The Saved question's id.
    pub id: String,
    /// The question as it is asked.
    pub text: String,
}

/// The span a Reflection covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ReflectionKind {
    /// One Day.
    Day,
    /// One Week, from the week-start setting.
    Week,
    /// One calendar Month.
    Month,
}

impl ReflectionKind {
    /// The word it is stored and sent as.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
        }
    }

    /// Reads a stored word.
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "day" => Some(Self::Day),
            "week" => Some(Self::Week),
            "month" => Some(Self::Month),
            _ => None,
        }
    }
}

/// A Day, Week or Month, by its kind and first day.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
pub struct PeriodRef {
    /// The span.
    pub kind: ReflectionKind,
    /// Its first day, `YYYY-MM-DD`.
    pub start_date: String,
}

/// Which periods in a range have records to read and which have a Reflection, for the date picker.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ReflectionDates {
    /// The earliest day any Entry or Task is dated; none when there is nothing at all.
    pub earliest: Option<String>,
    /// The days in the range with something to read (a Day whose Digest is not quiet).
    pub days: Vec<String>,
    /// The first days of the Weeks that touch the range and have a day with something to read.
    pub weeks: Vec<String>,
    /// The first days of the Months that touch the range and have a day with something to read.
    pub months: Vec<String>,
    /// The periods that touch the range and have a kept Reflection.
    pub kept: Vec<PeriodRef>,
    /// Kept ones, of any age, whose records changed after they were made.
    pub stale: Vec<PeriodRef>,
}

/// Where a Backlog period stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum BacklogState {
    /// Waiting its turn.
    Waiting,
    /// Being made now.
    Making,
    /// Could not be made; the reason is with it.
    Failed,
}

impl BacklogState {
    /// The word it is stored as.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Making => "making",
            Self::Failed => "failed",
        }
    }

    /// Reads a stored word.
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "waiting" => Some(Self::Waiting),
            "making" => Some(Self::Making),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }
}

/// A period in the Backlog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct BacklogItem {
    /// The span.
    pub kind: ReflectionKind,
    /// Its first day.
    pub start_date: String,
    /// Its last day.
    pub end_date: String,
    /// Where it stands. A period that is made is removed, not marked.
    pub state: BacklogState,
    /// Why it could not be made, when it failed.
    pub reason: Option<String>,
}

/// The Backlog as this device holds it: oldest first (Days, then Weeks, then Months by end date).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct Backlog {
    /// The periods in the Backlog.
    pub items: Vec<BacklogItem>,
    /// How many are waiting.
    pub waiting: u32,
    /// How many are being made (at most one).
    pub making: u32,
    /// How many failed.
    pub failed: u32,
    /// The person paused it.
    pub paused: bool,
    /// Why the Backlog stopped by itself (the Provider could not answer); none when it did not.
    pub stopped: Option<String>,
}

/// What a Next item asks of the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum NextKind {
    /// Something the person meant to do.
    Intention,
    /// Something slipping.
    Slipping,
    /// Something due.
    Due,
    /// A thread worth following up.
    Thread,
    /// Something about how the person is doing.
    Wellbeing,
    /// A question to think about.
    Question,
    /// A win to keep going.
    Win,
}

impl NextKind {
    /// The word it is stored and keyed as.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Intention => "intention",
            Self::Slipping => "slipping",
            Self::Due => "due",
            Self::Thread => "thread",
            Self::Wellbeing => "wellbeing",
            Self::Question => "question",
            Self::Win => "win",
        }
    }
}

/// A Task a Proposal would create.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProposedTask {
    /// The title, as it would be typed.
    pub title: String,
    /// Its Due date, `YYYY-MM-DD`, when it has one.
    #[serde(default)]
    pub due_date: Option<String>,
    /// The name of the List it goes in; an unknown name means the Inbox.
    #[serde(default)]
    pub list: Option<String>,
}

/// What a Proposal does to one existing Task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TaskChange {
    /// Gives it another Due date.
    Reschedule {
        /// The new date, `YYYY-MM-DD`.
        date: String,
    },
    /// Marks it Won't do.
    WontDo,
    /// Moves it to a List (by name; an unknown name means the Inbox).
    Move {
        /// The List's name.
        list: String,
    },
    /// Adds a step to its Checklist.
    AddStep {
        /// The step's text.
        text: String,
    },
}

/// A concrete change a Reflection suggests on a Next item. It is applied only when the person
/// taps it (`ai_next_apply`), never by the Reflection itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Proposal {
    /// One to three new Tasks.
    NewTasks {
        /// The Tasks.
        tasks: Vec<ProposedTask>,
    },
    /// One change to a Task of the input.
    ChangeTask {
        /// The Task.
        task_id: String,
        /// What to do to it.
        change: TaskChange,
    },
    /// Marks a Task of the input done.
    Done {
        /// The Task.
        task_id: String,
    },
    /// A question to write about; the screen opens a Reply with it. Applying writes nothing.
    JournalPrompt {
        /// The question.
        text: String,
    },
}

/// What was done with a Next item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum HandledAction {
    /// The Reflection's Proposal was applied.
    Proposal,
    /// The Task was marked done.
    Done,
    /// The Task was given another Due date.
    Reschedule,
    /// The Task was marked Won't do.
    WontDo,
    /// A Task was made from it with Quick add.
    MakeTask,
    /// The person said it was already done.
    AlreadyDone,
    /// An Entry answers it.
    Reply,
    /// A Conversation was started from it.
    Ask,
}

impl HandledAction {
    /// The word it is stored as.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Proposal => "proposal",
            Self::Done => "done",
            Self::Reschedule => "reschedule",
            Self::WontDo => "wont_do",
            Self::MakeTask => "make_task",
            Self::AlreadyDone => "already_done",
            Self::Reply => "reply",
            Self::Ask => "ask",
        }
    }

    /// Reads a stored word.
    pub fn parse(word: &str) -> Option<Self> {
        Some(match word {
            "proposal" => Self::Proposal,
            "done" => Self::Done,
            "reschedule" => Self::Reschedule,
            "wont_do" => Self::WontDo,
            "make_task" => Self::MakeTask,
            "already_done" => Self::AlreadyDone,
            "reply" => Self::Reply,
            "ask" => Self::Ask,
            _ => return None,
        })
    }
}

/// What a handling points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum TargetKind {
    /// A Task that was made or changed.
    Task,
    /// The Journal Entry that replies.
    Entry,
    /// The Conversation that was started.
    Conversation,
}

impl TargetKind {
    /// The word it is stored as.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Task => "task",
            Self::Entry => "entry",
            Self::Conversation => "conversation",
        }
    }

    /// Reads a stored word.
    pub fn parse(word: &str) -> Option<Self> {
        Some(match word {
            "task" => Self::Task,
            "entry" => Self::Entry,
            "conversation" => Self::Conversation,
            _ => return None,
        })
    }
}

/// What a handling points at: the Task that was made, the Entry that replies, the Conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct HandledTarget {
    /// What it is.
    pub kind: TargetKind,
    /// Its id.
    pub id: String,
    /// The change-log records the action made to it, oldest first: exactly what Undo reverses.
    /// Empty when the action wrote nothing there (a Conversation) or on a handling kept before
    /// records were noted.
    #[serde(default)]
    pub records: Vec<RecordRef>,
}

impl HandledTarget {
    /// A target with no records.
    pub fn new(kind: TargetKind, id: &str) -> Self {
        Self {
            kind,
            id: id.to_owned(),
            records: Vec::new(),
        }
    }
}

/// A Next item the person acted on. Not part of the Reflection: it is read from the synced
/// handling row and put on the item when the Reflection is read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct Handled {
    /// What was done.
    pub action: HandledAction,
    /// Everything it made or changed (a split makes up to three Tasks), the first being what
    /// Open follows.
    #[serde(default)]
    pub targets: Vec<HandledTarget>,
    /// A few words about what was done, such as the new Due date of a Reschedule.
    #[serde(default)]
    pub detail: Option<String>,
    /// The day it was handled, `YYYY-MM-DD`.
    pub on: String,
}

/// One thing in a Reflection's Next. Its `key` is stable across Reflections, so a dismissal
/// outlives the Reflection being made again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct NextItem {
    /// What a dismissal is keyed by: the kind and the source id, or the kind and the line
    /// normalised when there is no source. The store sets it; whatever a caller sends is replaced.
    #[serde(default)]
    pub key: String,
    /// What it asks.
    pub kind: NextKind,
    /// The one line the person reads.
    pub line: String,
    /// The Entry or Task it is about, when it is about one.
    #[serde(default)]
    pub source_id: Option<String>,
    /// The Module of that Entry or Task.
    #[serde(default)]
    pub source_module: Option<String>,
    /// The Day this item was first in a Next, `YYYY-MM-DD`: what an Intention's three days count
    /// from. Absent on Reflections made before it existed, and on what is not carried over.
    #[serde(default)]
    pub since: Option<String>,
    /// A change the Reflection suggests for this item, applied only by the person's tap. Kept in
    /// the Reflection, so it syncs with it.
    #[serde(default)]
    pub proposal: Option<Proposal>,
    /// What the person did with this item, when they did something. Never stored in the
    /// Reflection: filled in when it is read.
    #[serde(default)]
    pub handled: Option<Handled>,
}

/// A kept account of one finished Day, Week or Month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct Reflection {
    /// Derived from the kind and start date, so two devices that make a period meet in one row.
    pub id: String,
    /// The span.
    pub kind: ReflectionKind,
    /// Its first day, `YYYY-MM-DD`.
    pub start_date: String,
    /// Its last day, `YYYY-MM-DD`.
    pub end_date: String,
    /// One sentence.
    pub verdict: String,
    /// Markdown, two to four short paragraphs.
    pub body: String,
    /// What comes next, as the Reflection made it (dismissals are not applied).
    pub next: Vec<NextItem>,
    /// The Entries and Tasks it read.
    pub sources: Vec<Source>,
    /// When it was made, in milliseconds (a number for TypeScript).
    #[specta(type = f64)]
    pub made_at: i64,
    /// The Provider that made it, by name.
    pub provider_name: String,
    /// The Model that made it.
    pub model: String,
    /// The newest Activity time it was made from, in milliseconds: a later change in the period
    /// makes it stale. None when the engine did not say.
    #[specta(type = Option<f64>)]
    pub made_from: Option<i64>,
    /// When this period was first reflected on, in milliseconds. Earlier than `made_at` once it
    /// was made again ("Updated Wed").
    #[specta(type = f64)]
    pub first_made_at: i64,
}

/// A Reflection about to be kept: everything but the id, which the store derives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewReflection {
    /// The span.
    pub kind: ReflectionKind,
    /// Its first day.
    pub start_date: String,
    /// Its last day.
    pub end_date: String,
    /// One sentence.
    pub verdict: String,
    /// Markdown.
    pub body: String,
    /// What comes next.
    pub next: Vec<NextItem>,
    /// What it read.
    pub sources: Vec<Source>,
    /// When it was made.
    pub made_at: i64,
    /// The Provider that made it.
    pub provider_name: String,
    /// The Model that made it.
    pub model: String,
    /// The newest Activity time it was made from.
    pub made_from: Option<i64>,
}

/// The Next of the latest finished Day, minus what the person dismissed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ReflectionNext {
    /// The Day Reflection it comes from.
    pub reflection_id: String,
    /// Its day, `YYYY-MM-DD`.
    pub date: String,
    /// Whether it is yesterday's. When it is not, yesterday's is not made yet and this is the
    /// previous one.
    pub current: bool,
    /// The items still open, in the order the Reflection gave them.
    pub items: Vec<NextItem>,
}
