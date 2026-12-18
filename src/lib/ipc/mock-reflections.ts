/**
 * The AI Module's Reflections in the browser mock: a week of Days, two Weeks and a Month already made
 * about the Tasks and Entries of the Activity sample (so a Next row opens a real item), Next with
 * dismissals, "make" with a short pause, and the settings and status the AI Settings card shows.
 * It mirrors the Rust rules loosely: one Reflection per (kind, first day), a period must be over to
 * be made, a Next item is keyed by its kind and source (or its line), and a dismissed one is hidden.
 * A Next item may carry a Proposal (new Tasks, a change to a Task, Done, a journal prompt);
 * `ai_next_act` checks it as Rust does, says what it did and marks the item handled (it writes
 * nothing itself: `written` lets the caller add the rows a write would make). `ai_next_undo` takes
 * the handling back; a handled item stays in the Next with `handled` on it and counts as
 * dismissed for the carry-over. The rules are shared with Rust through fixtures/next-rules.json.
 *
 * ## Dev console (`__reflectionsMock`)
 *
 * - `waiting(true)`: the Provider cannot be reached ("Waiting for Local AI Wrapper · Try now" on
 *   Home); Try now clears it. `waiting(false)` clears it by hand.
 * - `making(true)`: the loop is making yesterday's Day, the 2nd of 5 (Home's "Reflecting on yesterday…";
 *   the Reflections tab's "Making the Reflection for … · 2 of 5"). `making(true, 4)` makes the Day 4 days
 *   back instead (Home's "Making your Reflections · 2 of 5"). `making(false)` finishes it.
 * - `enabled(false)`: Reflections off (Home's Next card is hidden).
 * - A period with no record day in it (all of it more than 60 days back, say) is refused, as Rust refuses a quiet one: the same rule the picker marks by, so a Month that straddles the edge can be made.
 * - Record days: within the last 60 days a Day has records unless its date is a multiple of 4 (and
 *   every Day that is kept has). A Week or Month has records when any of its Days has. The earliest
 *   record day is the first such Day.
 * - The Week before last is stale ("Records changed since this was made"); `stale(kind, start, on)`
 *   flags or clears another. Making a period again clears it.
 * - Making a Week or Month makes its missing finished Days (and Weeks) first, one step each ("Day 3
 *   of 7"); `soFar` is never kept. The Backlog is made oldest first while it is not paused;
 *   `failBacklogAfter(n)` makes it stop with a Provider reason after `n` periods; `settle()` waits for
 *   it (tests).
 */
import { formatOrigin } from '../origin';
import type {
  Acted,
  AiReflectionsEvent,
  AppError,
  Backlog,
  BacklogItem,
  BacklogStatus,
  Handled,
  HandledAction,
  HandledTarget,
  NextAct,
  NextItem,
  NextRef,
  PeriodRef,
  Proposal,
  RecordRef,
  Reflection,
  ReflectionDates,
  ReflectionKind,
  ReflectionSettings,
  ReflectionStatus,
  Source,
  TaskChange,
} from './bindings';
import { pageDateOf } from './mock-activity-seed';

const aiError = (code: AppError['code'], message: string): AppError => ({
  code,
  message,
  details: null,
});

const DAY_MS = 86_400_000;
const PROVIDER = 'Local AI Wrapper';
const MODEL = 'claude-haiku';

export interface ReflectionsMockOptions {
  emit: (event: AiReflectionsEvent) => void;
  weekStart: () => 'mon' | 'sun';
  /** The Providers of the AI mock, so the settings can name the one that follows the last used. */
  providers: () => { id: string; name: string }[];
  now?: () => number;
  /** How long "make" pauses, so its progress can be seen. */
  pauseMs?: number;
  /**
   * Called for each Task an action made or changed (`row` is the Activity kind of the change):
   * returns the record it wrote, kept with the handling for Undo.
   */
  written?: (change: {
    task: string;
    row: 'created' | 'done' | 'wont' | 'due' | 'moved' | 'edited';
    summary: string;
    source: 'ai' | 'next';
    origin: string;
  }) => RecordRef | null;
}

const pad = (n: number) => String(n).padStart(2, '0');
const dayString = (d: Date) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
const parseDay = (s: string) => {
  const [y = 0, m = 1, d = 1] = s.split('-').map(Number);
  return new Date(y, m - 1, d);
};
const addDays = (s: string, n: number) => {
  const d = parseDay(s);
  d.setDate(d.getDate() + n);
  return dayString(d);
};

/** The last day of the period of `kind` that starts on `start`. */
function endOf(kind: ReflectionKind, start: string): string {
  if (kind === 'day') return start;
  if (kind === 'week') return addDays(start, 6);
  const d = parseDay(start);
  return dayString(new Date(d.getFullYear(), d.getMonth() + 1, 0));
}

const idOf = (kind: ReflectionKind, start: string) => `reflection:${kind}:${start}`;

/** Characters of a line that a key keeps (Rust's `KEY_LINE_CHARS`). */
const KEY_LINE_CHARS = 120;

/**
 * The key a dismissal is stored by, as Rust's `next_key` makes it: the kind and the source, or the
 * kind and the line in lower case with only letters and digits, words one space apart.
 */
const keyOf = (item: NextItem) => {
  if (item.source_id) return `${item.kind}:${item.source_id}`;
  const words = item.line
    .toLowerCase()
    .split(/[^\p{L}\p{N}]+/u)
    .filter((word) => word !== '');
  // The cut can end on a space; Rust trims it, as `act` and `undo` trim the key they get.
  return `${item.kind}:~${Array.from(words.join(' ')).slice(0, KEY_LINE_CHARS).join('').trimEnd()}`;
};

/**
 * Whether a dismissal made on `dismissedOn` hides an item in a Reflection that ends on `end`
 * (Rust's `hides`): a Slipping or Due item is only put aside for the Next it was dismissed from.
 */
const hides = (item: NextItem, dismissedOn: string, end: string) =>
  item.kind === 'slipping' || item.kind === 'due' ? dismissedOn > end : true;

const isDay = (s: string) => /^\d{4}-\d{2}-\d{2}$/.test(s) && dayString(parseDay(s)) === s;

/**
 * Whether a Proposal is one Rust would keep and apply (`proposal_is_sound`): texts present and
 * short, real dates, one to three new Tasks.
 */
export function proposalIsSound(p: Proposal | null | undefined): p is Proposal {
  if (!p) return false;
  const fine = (t: string | null | undefined) =>
    typeof t === 'string' && t.trim() !== '' && t.length <= 300 && !t.includes('\n');
  switch (p.kind) {
    case 'new_tasks':
      return (
        p.tasks.length >= 1 &&
        p.tasks.length <= 3 &&
        p.tasks.every(
          (t) =>
            fine(t.title) &&
            (t.due_date == null || isDay(t.due_date)) &&
            (t.list == null || fine(t.list)),
        )
      );
    case 'change_task':
      return (
        fine(p.task_id) &&
        (p.change.kind === 'reschedule'
          ? isDay(p.change.date)
          : p.change.kind === 'wont_do'
            ? true
            : p.change.kind === 'move'
              ? fine(p.change.list)
              : fine(p.change.text))
      );
    case 'done':
      return fine(p.task_id);
    case 'journal_prompt':
      return fine(p.text);
  }
}

/** The instant a period is finished: 01:00 local on the day after its last day (Rust's rule). */
const finishedAt = (kind: ReflectionKind, start: string) => {
  const after = parseDay(addDays(endOf(kind, start), 1));
  after.setHours(1, 0, 0, 0);
  return after.getTime();
};

const withKey = (items: NextItem[]): NextItem[] =>
  items.map((item) => ({ ...item, key: keyOf(item) }));

export function createReflectionsMock({
  emit,
  weekStart,
  providers,
  now = () => Date.now(),
  pauseMs = 900,
  written,
}: ReflectionsMockOptions) {
  const store = new Map<string, Reflection>();
  /** Dismissed keys, with the day each was dismissed on. */
  const dismissed = new Map<string, string>();
  /** Handled keys: what was done and the day. Like Rust, one standing row per key with `dismissed`. */
  const handled = new Map<string, Handled>();
  let enabled = true;
  let chosen: { provider_id: string; model: string } | null = null;
  let waiting = false;
  let making: {
    kind: ReflectionKind;
    start_date: string;
    done: number;
    total: number;
    step: number;
    of: number;
    target: PeriodRef;
  } | null = null;
  /** Kept Reflections whose records changed after they were made. */
  const staleIds = new Set<string>();
  let backlog: BacklogItem[] = [];
  let backlogPaused = false;
  let backlogStopped: string | null = null;
  let backlogMade = 0;
  let failBacklogAfter: number | null = null;
  let pumping: Promise<void> | null = null;
  const lastMade: ReflectionStatus['last_made'] = { day: null, week: null, month: null };

  const today = () => dayString(new Date(now()));

  const rank = (kind: ReflectionKind) => (kind === 'day' ? 0 : kind === 'week' ? 1 : 2);
  const sortBacklog = () =>
    backlog.sort(
      (a, b) =>
        a.end_date.localeCompare(b.end_date) ||
        rank(a.kind) - rank(b.kind) ||
        a.start_date.localeCompare(b.start_date),
    );

  function backlogView(): Backlog {
    const count = (state: BacklogItem['state']) => backlog.filter((i) => i.state === state).length;
    return {
      items: backlog.map((i) => ({ ...i })),
      waiting: count('waiting'),
      making: count('making'),
      failed: count('failed'),
      paused: backlogPaused,
      stopped: backlogStopped,
    };
  }

  function backlogStatus(): BacklogStatus {
    const view = backlogView();
    const current = backlog.find((i) => i.state === 'making');
    return {
      waiting: view.waiting,
      making: view.making,
      failed: view.failed,
      paused: view.paused,
      stopped: view.stopped,
      made: backlogMade,
      total: backlogMade + backlog.length,
      current: current ? { kind: current.kind, start_date: current.start_date } : null,
    };
  }

  function statusView(): ReflectionStatus {
    const base = {
      enabled,
      problem: null,
      last_made: { ...lastMade },
      backlog: backlogStatus(),
    };
    if (making) return { ...base, state: 'making', ...making };
    if (waiting) return { ...base, state: 'waiting', provider_name: PROVIDER };
    return { ...base, state: 'idle' };
  }

  const announce = (made: AiReflectionsEvent['made'] = null) =>
    emit({ status: statusView(), made });

  const sourceTasks: Source[] = [
    { id: 'i-pass2', module: 'todo', title: 'Renew passport', date: null },
    { id: 'i-hdfc', module: 'todo', title: 'Call HDFC about card', date: null },
    { id: 'i-rent', module: 'todo', title: 'Pay rent', date: null },
  ];

  /** The Entries of the sample, as Sources on the Page they were written on. */
  const sourceEntries = (): Source[] => [
    {
      id: 'e-wed1',
      module: 'journal',
      title: 'Slept badly, lunch with Anika…',
      date: pageDateOf(now(), 1),
    },
    { id: 'e-mon2', module: 'journal', title: 'First cold morning…', date: pageDateOf(now(), 3) },
  ];

  const nextItems = (): NextItem[] =>
    withKey([
      { kind: 'win', line: 'Two good walks this week. Keep the evening one.' },
      {
        kind: 'due',
        line: 'Pay rent is due Friday.',
        source_id: 'i-rent',
        source_module: 'todo',
        proposal: { kind: 'done', task_id: 'i-rent' },
      },
      {
        kind: 'intention',
        line: 'You said you would call Anika about the weekend.',
        source_id: 'e-wed1',
        source_module: 'journal',
        proposal: {
          kind: 'new_tasks',
          tasks: [
            { title: 'Call Anika about the weekend', due_date: addDays(today(), 1), list: null },
          ],
        },
      },
      {
        kind: 'slipping',
        line: 'Call HDFC about the card has moved three times.',
        source_id: 'i-hdfc',
        source_module: 'todo',
        proposal: {
          kind: 'change_task',
          task_id: 'i-hdfc',
          change: { kind: 'reschedule', date: addDays(today(), 2) },
        },
      },
      {
        kind: 'question',
        line: 'What would make the mornings easier?',
        proposal: { kind: 'journal_prompt', text: 'What would make the mornings easier?' },
      },
      {
        kind: 'thread',
        line: 'The cold mornings keep coming up. Is the radiator fixed?',
        source_id: 'e-mon2',
        source_module: 'journal',
        proposal: {
          kind: 'change_task',
          task_id: 'i-pass2',
          change: { kind: 'add_step', text: 'Ask about the radiator' },
        },
      },
      { kind: 'wellbeing', line: 'You wrote that you slept badly. Go gently today.' },
    ]);

  function make(
    kind: ReflectionKind,
    start: string,
    at: number,
    firstAt?: number | null,
  ): Reflection {
    const label = kind === 'day' ? 'day' : kind === 'week' ? 'week' : 'month';
    return {
      id: idOf(kind, start),
      kind,
      start_date: start,
      end_date: endOf(kind, start),
      verdict:
        kind === 'day'
          ? 'A slow start that turned into a steady afternoon.'
          : kind === 'week'
            ? 'A week of small, steady things, with one worry that kept returning.'
            : 'A month that settled into a rhythm.',
      body:
        `You wrote twice this ${label} and finished the passport renewal you had been putting off.\n\n` +
        `One Task kept slipping: **Call HDFC about the card** moved three times. Nothing else was pushed.\n\n` +
        `The cold mornings came up again. You also said you would call Anika.`,
      next: nextItems(),
      sources: [...sourceEntries(), ...sourceTasks],
      made_at: at,
      provider_name: PROVIDER,
      model: MODEL,
      made_from: at,
      first_made_at: firstAt ?? at,
    };
  }

  // A week of Days, the last two finished Weeks and last Month, each made at 01:0x the day after.
  const t0 = now();
  for (let n = 1; n <= 5; n++) {
    const start = pageDateOf(t0, n);
    const at = new Date(`${addDays(start, 1)}T01:0${n}:00`).getTime();
    store.set(idOf('day', start), make('day', start, at));
    if (n === 1) lastMade.day = at;
  }
  const weekStartOf = (date: string) => {
    const back = (parseDay(date).getDay() + (weekStart() === 'mon' ? 6 : 0)) % 7;
    return addDays(date, -back);
  };
  const thisWeek = weekStartOf(today());
  for (const back of [7, 14]) {
    const start = addDays(thisWeek, -back);
    const at = new Date(`${addDays(start, 7)}T01:10:00`).getTime();
    store.set(idOf('week', start), make('week', start, at));
    if (back === 7) lastMade.week = at;
  }
  {
    const d = parseDay(today());
    const start = dayString(new Date(d.getFullYear(), d.getMonth() - 1, 1));
    const at = new Date(d.getFullYear(), d.getMonth(), 1, 1, 20).getTime();
    store.set(idOf('month', start), make('month', start, at));
    lastMade.month = at;
  }
  // One Day Reflection was made again later, for "Updated <day>".
  const again = store.get(idOf('day', pageDateOf(t0, 2)));
  if (again && again.made_at !== null) {
    again.made_at = Math.min(t0, again.made_at + 2 * DAY_MS - 3_600_000);
    again.first_made_at = again.first_made_at ?? again.made_at;
  }

  // The Week before last has had records change since it was made.
  staleIds.add(idOf('week', addDays(thisWeek, -14)));

  const monthStartOf = (date: string) => `${date.slice(0, 7)}-01`;
  const daysBack = (day: string) =>
    Math.round((parseDay(today()).getTime() - parseDay(day).getTime()) / DAY_MS);
  /** Whether a Day has something to read (a Day whose digest is not quiet). */
  const hasRecords = (day: string) => {
    const back = daysBack(day);
    if (back < 0 || back > 60) return false;
    return store.has(idOf('day', day)) || parseDay(day).getDate() % 4 !== 0;
  };
  const periodHasRecords = (kind: ReflectionKind, start: string) => {
    for (let day = start; day <= endOf(kind, start); day = addDays(day, 1)) {
      if (hasRecords(day)) return true;
    }
    return false;
  };
  const earliestDay = (): string | null => {
    for (let back = 60; back >= 0; back--) {
      const day = addDays(today(), -back);
      if (hasRecords(day)) return day;
    }
    return null;
  };

  /** The periods making `kind` `start` makes, in order: missing finished parts, then itself. */
  function plan(kind: ReflectionKind, start: string): { kind: ReflectionKind; start: string }[] {
    const finished = (k: ReflectionKind, s: string) => finishedAt(k, s) <= now();
    const missing = (k: ReflectionKind, s: string) => !store.has(idOf(k, s));
    const daysOf = (weekFirst: string) => {
      const out: { kind: ReflectionKind; start: string }[] = [];
      for (let n = 0; n < 7; n++) {
        const day = addDays(weekFirst, n);
        if (hasRecords(day) && finished('day', day) && missing('day', day)) {
          out.push({ kind: 'day', start: day });
        }
      }
      return out;
    };
    const out: { kind: ReflectionKind; start: string }[] = [];
    if (kind === 'week') out.push(...daysOf(start));
    if (kind === 'month') {
      const last = endOf('month', start);
      for (let week = weekStartOf(addDays(start, -6)); week <= last; week = addDays(week, 7)) {
        const owner = monthStartOf(addDays(week, 3));
        if (owner !== start || !periodHasRecords('week', week) || !finished('week', week)) continue;
        out.push(...daysOf(week));
        if (missing('week', week)) out.push({ kind: 'week', start: week });
      }
    }
    out.push({ kind, start });
    return out;
  }

  function settingsView(): ReflectionSettings {
    const list = providers();
    const found = chosen ? list.find((p) => p.id === chosen?.provider_id) : list[0];
    return {
      enabled,
      provider_id: found?.id ?? null,
      provider_name: found?.name ?? null,
      model: chosen?.model ?? (found ? MODEL : null),
      follows_last_used: chosen === null,
    };
  }

  /** `items` with what was done with each put on it (Rust's `with_handled`). */
  function decorate(items: NextItem[], end: string): NextItem[] {
    return items.map((item) => {
      const key = item.key ?? keyOf(item);
      const done = handled.get(key);
      return done && hides(item, done.on, end)
        ? { ...item, handled: done }
        : { ...item, handled: null };
    });
  }

  function nextView(todayDate: string) {
    const days = [...store.values()]
      .filter((r) => r.kind === 'day' && r.start_date < todayDate)
      .sort((a, b) => (a.start_date < b.start_date ? 1 : -1));
    const newest = days[0];
    if (!newest) return null;
    return {
      reflection_id: newest.id,
      date: newest.start_date,
      current: newest.start_date === addDays(todayDate, -1),
      // Dismissed items go; handled ones stay, with what was done (Rust's `next_shown`).
      items: decorate(
        newest.next.filter((item) => {
          const key = item.key ?? keyOf(item);
          const on = dismissed.get(key);
          return on === undefined || !hides(item, on, newest.end_date);
        }),
        newest.end_date,
      ),
    };
  }

  /** The Reflection of a period with what was done with its Next items on them. */
  function getReflection(kind: ReflectionKind, start: string): Reflection | null {
    const kept = store.get(idOf(kind, start));
    if (!kept) return null;
    // Dismissed items go, handled ones stay with what was done (Rust's `with_handled`).
    const open = kept.next.filter((item) => {
      const key = item.key ?? keyOf(item);
      const on = dismissed.get(key);
      return on === undefined || !hides(item, on, kept.end_date);
    });
    return { ...kept, next: decorate(open, kept.end_date) };
  }

  const time = /^([01]\d|2[0-3]):[0-5]\d$/;
  /** The Activity kind of a write, and what to say about it. */
  interface Words {
    summary: string;
    phrase: string;
    row: 'created' | 'done' | 'wont' | 'due' | 'moved' | 'edited';
  }
  const WEEKDAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
  const MONTHS = [
    'Jan',
    'Feb',
    'Mar',
    'Apr',
    'May',
    'Jun',
    'Jul',
    'Aug',
    'Sep',
    'Oct',
    'Nov',
    'Dec',
  ];

  /** A day as the handled line keeps it: the weekday within the coming week, else `Fri 18 Dec` (Rust's `day_phrase`). */
  function dayPhrase(date: string, todayDate: string): string {
    const d = parseDay(date);
    const weekday = WEEKDAYS[d.getDay()] as string;
    for (let n = 0; n < 7; n++) if (date === addDays(todayDate, n)) return weekday;
    return `${weekday} ${d.getDate()} ${MONTHS[d.getMonth()]}`;
  }

  /** A day in full for a toast, `Fri 18 Dec` (Rust's `short_day`). */
  function fullDay(date: string): string {
    const d = parseDay(date);
    return `${WEEKDAYS[d.getDay()]} ${d.getDate()} ${MONTHS[d.getMonth()]}`;
  }

  /** The Reflection (or So far) an item is in, checked as Rust does. */
  function checkOrigin(from: NextRef): { kind: ReflectionKind; start: string; soFar: boolean } {
    const o = from.origin;
    if (o.type === 'run') throw aiError('validation', 'A Next item is in a Reflection.');
    const real = isDay(o.start) && (o.type === 'reflection' || (o.at !== null && time.test(o.at)));
    if (!real) throw aiError('validation', 'That is not a real period.');
    return { kind: o.period, start: o.start, soFar: o.type === 'so_far' };
  }

  /** The words and Activity kind of a change to a Task. */
  function changeWords(change: TaskChange, todayDate: string): Words {
    switch (change.kind) {
      case 'reschedule':
        return {
          summary: `Rescheduled to ${fullDay(change.date)}`,
          phrase: `Rescheduled to ${dayPhrase(change.date, todayDate)}`,
          row: 'due',
        };
      case 'wont_do':
        return { summary: 'Marked Won’t do', phrase: 'Marked Won’t do', row: 'wont' };
      case 'move':
        return { summary: 'Moved', phrase: `Moved to ${change.list}`, row: 'moved' };
      case 'add_step':
        return { summary: 'Added a step', phrase: 'Added a step', row: 'edited' };
    }
  }

  /** What applying a Proposal made or changed, and the words for the handled line. */
  function applyProposal(proposal: Proposal, todayDate: string): Words & { tasks: string[] } {
    switch (proposal.kind) {
      case 'new_tasks': {
        const tasks = proposal.tasks.map((_, n) => `mock-task-${Date.now()}-${n}`);
        const summary = tasks.length === 1 ? 'Made a Task' : `Made ${tasks.length} Tasks`;
        return { summary, phrase: summary, tasks, row: 'created' };
      }
      case 'done':
        return {
          summary: 'Marked done',
          phrase: 'Marked done',
          tasks: [proposal.task_id],
          row: 'done',
        };
      case 'change_task':
        return {
          ...changeWords(proposal.change, todayDate),
          tasks: [proposal.task_id],
        };
      case 'journal_prompt':
        throw aiError('validation', 'A journal prompt is answered with a Reply.');
    }
  }

  /** `ai_next_act`: what Rust's `mnemora_next::act` does, with the writes left to `written`. */
  function act(key: string, from: NextRef, what: NextAct, local: { today: string }): Acted {
    const { kind, start, soFar } = checkOrigin(from);
    const trimmed = key.trim();
    if (trimmed === '') throw aiError('validation', 'There is nothing to mark as handled.');
    const origin = formatOrigin(from.origin);
    let summary: string;
    let phrase: string | null = null;
    let action: HandledAction;
    let targets: HandledTarget[] = [];
    const write = (
      tasks: string[],
      row: Parameters<NonNullable<ReflectionsMockOptions['written']>>[0]['row'],
      source: 'ai' | 'next',
      said: string,
    ): HandledTarget[] =>
      tasks.map((id) => {
        const record = written?.({ task: id, row, summary: said, source, origin }) ?? null;
        return { kind: 'task', id, records: record ? [record] : [] };
      });
    switch (what.kind) {
      case 'proposal': {
        const proposal = soFar
          ? from.proposal
          : store.get(idOf(kind, start))?.next.find((item) => (item.key ?? keyOf(item)) === trimmed)
              ?.proposal;
        if (!proposalIsSound(proposal)) throw aiError('validation', 'That item has no Proposal.');
        const done = applyProposal(proposal, local.today);
        ({ summary } = done);
        phrase = done.phrase;
        action = 'proposal';
        targets = write(done.tasks, done.row, 'ai', done.summary);
        break;
      }
      case 'done':
        summary = 'Done';
        action = 'done';
        targets = write([what.task_id], 'done', 'next', summary);
        break;
      case 'wont_do':
        summary = 'Marked Won’t do';
        action = 'wont_do';
        targets = write([what.task_id], 'wont', 'next', summary);
        break;
      case 'reschedule':
        if (!isDay(what.date)) throw aiError('validation', 'Not a valid date');
        summary = `Rescheduled to ${fullDay(what.date)}`;
        phrase = `Rescheduled to ${dayPhrase(what.date, local.today)}`;
        action = 'reschedule';
        targets = write([what.task_id], 'due', 'next', summary);
        break;
      case 'already_done':
        summary = 'Marked as already done';
        action = 'already_done';
        break;
      case 'make_task':
        summary = 'Made a Task';
        action = 'make_task';
        targets = [{ kind: 'task', id: what.task_id, records: [] }];
        break;
      case 'reply':
        summary = 'Saved to today';
        action = 'reply';
        targets = [{ kind: 'entry', id: what.entry_id, records: [] }];
        break;
      case 'ask':
        if (what.conversation_id.trim() === '')
          throw aiError('validation', 'There is no Conversation.');
        summary = 'Asked';
        action = 'ask';
        targets = [{ kind: 'conversation', id: what.conversation_id, records: [] }];
        break;
    }
    const done: Handled = { action, targets, detail: phrase, on: local.today };
    dismissed.delete(trimmed);
    handled.set(trimmed, done);
    return { summary, handled: done };
  }

  const pause = () => new Promise((resolve) => setTimeout(resolve, pauseMs));

  /** Makes each period of `steps` in turn, showing "step of n" for `target`. */
  async function makeSteps(
    steps: { kind: ReflectionKind; start: string }[],
    target: PeriodRef,
    keepTarget: boolean,
  ): Promise<Reflection | null> {
    let last: Reflection | null = null;
    for (const [n, step] of steps.entries()) {
      making = {
        kind: step.kind,
        start_date: step.start,
        done: 0,
        total: 1,
        step: n + 1,
        of: steps.length,
        target,
      };
      announce();
      await pause();
      const isTarget = n === steps.length - 1;
      if (isTarget && !keepTarget) {
        // Nothing is kept for the target: the status goes back to idle, as Rust's final announce does.
        making = null;
        announce();
        break;
      }
      const before = store.get(idOf(step.kind, step.start));
      const at = now();
      last = make(step.kind, step.start, at, before?.first_made_at);
      store.set(last.id, last);
      staleIds.delete(last.id);
      backlog = backlog.filter((i) => !(i.kind === step.kind && i.start_date === step.start));
      lastMade[step.kind] = Math.max(lastMade[step.kind] ?? 0, at);
      making = null;
      announce({ kind: step.kind, start_date: step.start, updated: before !== undefined });
    }
    making = null;
    return last;
  }

  async function makeNow(kind: ReflectionKind, start: string): Promise<Reflection> {
    if (finishedAt(kind, start) > now()) {
      throw aiError('validation', 'That period is not over yet.');
    }
    if (!periodHasRecords(kind, start)) {
      throw aiError(
        'validation',
        'Nothing was written or done in that period, so there is nothing to reflect on.',
      );
    }
    const made = await makeSteps(plan(kind, start), { kind, start_date: start }, true);
    if (!made) throw aiError('validation', 'Nothing was written or done in this period.');
    return made;
  }

  /** A period that is not over, as of now: the finished parts are made and kept, the answer is not. */
  async function soFar(
    kind: ReflectionKind,
    start: string,
    todayDate: string,
  ): Promise<Reflection> {
    if (finishedAt(kind, start) <= now()) {
      throw aiError('validation', 'That period is over; make its Reflection instead.');
    }
    if (start > todayDate) throw aiError('validation', 'That period has not started yet.');
    const steps = plan(kind, start);
    await makeSteps(steps, { kind, start_date: start }, false);
    const at = now();
    return {
      ...make(kind, start, at),
      verdict: 'So far, a steady period with one thing still open.',
      // A Next like a finished one's, with the Proposals on it; what was handled shows again.
      next: decorate(nextItems().slice(0, 4), endOf(kind, start)),
    };
  }

  /** Makes the Backlog oldest first until it is empty, paused or stopped. */
  function pump() {
    if (pumping || !enabled) return;
    const run = (async () => {
      try {
        while (!backlogPaused && backlogStopped === null) {
          sortBacklog();
          const item = backlog.find((i) => i.state === 'waiting');
          if (!item) {
            if (backlog.length === 0) backlogMade = 0;
            break;
          }
          item.state = 'making';
          announce();
          if (failBacklogAfter !== null && backlogMade >= failBacklogAfter) {
            failBacklogAfter = null;
            item.state = 'failed';
            item.reason = 'The AI service rejected the key.';
            backlogStopped = 'The AI service rejected the key.';
            announce();
            break;
          }
          const target = { kind: item.kind, start_date: item.start_date };
          if (
            !periodHasRecords(item.kind, item.start_date) ||
            store.has(idOf(item.kind, item.start_date))
          ) {
            // Quiet or made already: removed silently.
            await pause();
            backlog = backlog.filter((i) => i !== item);
          } else {
            await makeSteps(plan(item.kind, item.start_date), target, true);
            backlog = backlog.filter((i) => i !== item);
          }
          backlogMade += 1;
          announce();
        }
      } finally {
        making = null;
      }
    })();
    pumping = run;
    void run.then(() => {
      if (pumping === run) pumping = null;
      announce();
      // Something was added to the Backlog while it was finishing.
      if (!backlogPaused && backlogStopped === null && backlog.some((i) => i.state === 'waiting')) {
        pump();
      }
    });
  }

  return {
    /** What the dev console's `__reflectionsMock` calls (mock.ts hangs it on the window). */
    controls: {
      waiting: (on: boolean) => {
        waiting = on;
        announce();
      },
      making: (on: boolean, daysAgo = 1) => {
        const start = addDays(today(), -daysAgo);
        making = on
          ? {
              kind: 'day' as const,
              start_date: start,
              done: 1,
              total: 5,
              step: 1,
              of: 1,
              target: { kind: 'day' as const, start_date: start },
            }
          : null;
        announce();
      },
      /** Flags (or clears) a kept Reflection as stale. */
      stale: (kind: ReflectionKind, start: string, on = true) => {
        if (on) staleIds.add(idOf(kind, start));
        else staleIds.delete(idOf(kind, start));
      },
      /** The Backlog stops with a Provider reason once this many periods were made. */
      failBacklogAfter: (n: number | null) => {
        failBacklogAfter = n;
      },
      /** Waits until the Backlog has stopped making (for tests). */
      settle: async () => {
        while (pumping) await pumping;
      },
      enabled: (on: boolean) => {
        enabled = on;
        announce();
      },
      /** For tests: replaces what is kept with Day Reflections that have these Next items. */
      keepOnly: (days: { start: string; next: Omit<NextItem, 'key'>[] }[]) => {
        store.clear();
        staleIds.clear();
        dismissed.clear();
        handled.clear();
        for (const [n, day] of days.entries()) {
          store.set(idOf('day', day.start), {
            ...make('day', day.start, n + 1),
            next: withKey(day.next as NextItem[]),
          });
        }
      },
    },
    /** What was done with the item `key`, when something was (for the mock that takes it back). */
    handledOf: (key: string): Handled | null => handled.get(key.trim()) ?? null,
    handles: (cmd: string) => cmd.startsWith('ai_reflection') || cmd.startsWith('ai_next_'),
    handle(cmd: string, args: Record<string, unknown>): unknown {
      switch (cmd) {
        case 'ai_reflection_get':
          return getReflection(args.kind as ReflectionKind, String(args.startDate));
        case 'ai_reflection_next':
          return nextView(String(args.today));
        case 'ai_reflection_finished':
          return finishedAt(args.kind as ReflectionKind, String(args.startDate)) <= now();
        case 'ai_next_dismiss':
          handled.delete(String(args.key));
          dismissed.set(String(args.key), String(args.today));
          return null;
        case 'ai_next_undismiss':
          dismissed.delete(String(args.key));
          return null;
        case 'ai_next_act':
          return act(
            String(args.key),
            args.reflection as NextRef,
            args.act as NextAct,
            args.local as { today: string },
          );
        case 'ai_next_undo': {
          const key = String(args.key).trim();
          if (!handled.has(key)) throw aiError('not_found', 'That item was not handled.');
          handled.delete(key);
          dismissed.delete(key);
          return [];
        }
        case 'ai_reflections_start':
          return null;
        case 'ai_reflections_try_now':
          waiting = false;
          announce();
          return statusView();
        case 'ai_reflections_status':
          return statusView();
        case 'ai_reflections_settings_get':
          return settingsView();
        case 'ai_reflections_settings_set': {
          const change = args.change as {
            enabled: boolean;
            provider_id: string | null;
            model: string | null;
          };
          enabled = change.enabled;
          chosen =
            change.provider_id && change.model
              ? { provider_id: change.provider_id, model: change.model }
              : null;
          announce();
          return settingsView();
        }
        case 'ai_reflection_dates': {
          const from = String(args.from);
          const to = String(args.to);
          const reachFrom = [weekStartOf(from), monthStartOf(from)].sort()[0] ?? from;
          const reachTo = [endOf('week', weekStartOf(to)), endOf('month', monthStartOf(to))]
            .sort()
            .at(-1) as string;
          const days: string[] = [];
          const weeks = new Set<string>();
          const months = new Set<string>();
          for (let day = reachFrom; day <= reachTo; day = addDays(day, 1)) {
            if (!hasRecords(day)) continue;
            if (day >= from && day <= to) days.push(day);
            const week = weekStartOf(day);
            if (week <= to && endOf('week', week) >= from) weeks.add(week);
            const month = monthStartOf(day);
            if (month <= to && endOf('month', month) >= from) months.add(month);
          }
          const kept = [...store.values()]
            .filter((r) => r.start_date <= to && r.end_date >= from)
            .sort((a, b) => a.start_date.localeCompare(b.start_date));
          const refs = (list: Reflection[]) =>
            list.map((r) => ({ kind: r.kind, start_date: r.start_date }));
          const dates: ReflectionDates = {
            earliest: earliestDay(),
            days,
            weeks: [...weeks].sort(),
            months: [...months].sort(),
            kept: refs(kept),
            stale: refs(kept.filter((r) => staleIds.has(r.id))),
          };
          return dates;
        }
        case 'ai_reflection_is_stale': {
          const id = idOf(args.kind as ReflectionKind, String(args.startDate));
          return store.has(id) && staleIds.has(id);
        }
        case 'ai_reflection_so_far': {
          const local = args.local as { today: string };
          return soFar(args.kind as ReflectionKind, String(args.startDate), local.today);
        }
        case 'ai_reflection_backlog_list':
          return backlogView();
        case 'ai_reflection_backlog_add': {
          for (const p of args.periods as PeriodRef[]) {
            const listed = backlog.some((i) => i.kind === p.kind && i.start_date === p.start_date);
            if (listed || store.has(idOf(p.kind, p.start_date))) continue;
            backlog.push({
              kind: p.kind,
              start_date: p.start_date,
              end_date: endOf(p.kind, p.start_date),
              state: 'waiting',
              reason: null,
            });
          }
          sortBacklog();
          announce();
          pump();
          return backlogView();
        }
        case 'ai_reflection_backlog_remove':
          backlog = backlog.filter(
            (i) => !(i.kind === args.kind && i.start_date === String(args.startDate)),
          );
          announce();
          return backlogView();
        case 'ai_reflection_backlog_clear':
          backlog = [];
          backlogMade = 0;
          backlogStopped = null;
          announce();
          return backlogView();
        case 'ai_reflection_backlog_pause':
          backlogPaused = true;
          announce();
          return backlogView();
        case 'ai_reflection_backlog_resume':
          backlogPaused = false;
          backlogStopped = null;
          for (const item of backlog) {
            if (item.state !== 'waiting') Object.assign(item, { state: 'waiting', reason: null });
          }
          announce();
          pump();
          return backlogView();
        case 'ai_reflection_make':
          return makeNow(args.kind as ReflectionKind, String(args.startDate));
        default:
          return undefined;
      }
    },
  };
}
