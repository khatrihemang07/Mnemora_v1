/**
 * The AI Module's Reflections in the browser mock: a week of Days, two Weeks and a Month already made
 * about the Tasks and Entries of the Activity sample (so a Next row opens a real item), Next with
 * dismissals, "make" with a short pause, and the settings and status the AI Settings card shows.
 * It mirrors the Rust rules loosely: one Reflection per (kind, first day), a period must be over to
 * be made, a Next item is keyed by its kind and source (or its line), and a dismissed one is hidden.
 *
 * ## Dev console (`__reflectionsMock`)
 *
 * - `waiting(true)`: the Provider cannot be reached ("Waiting for Local AI Wrapper · Try now" on
 *   Home); Try now clears it. `waiting(false)` clears it by hand.
 * - `making(true)`: the loop is making yesterday's Day, the 2nd of 5 (Home's "Reflecting on yesterday…";
 *   the Reflections tab's "Making the Reflection for … · 2 of 5"). `making(true, 4)` makes the Day 4 days
 *   back instead (Home's "Making your Reflections · 2 of 5"). `making(false)` finishes it.
 * - `enabled(false)`: Reflections off (Home's Next card is hidden).
 * - A period more than 60 days back has nothing in it: making it is refused, as Rust refuses a quiet one.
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
import type {
  AiReflectionsEvent,
  AppError,
  Backlog,
  BacklogItem,
  BacklogStatus,
  NextItem,
  PeriodRef,
  Reflection,
  ReflectionDates,
  ReflectionKind,
  ReflectionSettings,
  ReflectionStatus,
  Source,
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
  return `${item.kind}:~${Array.from(words.join(' ')).slice(0, KEY_LINE_CHARS).join('')}`;
};

/**
 * Whether a dismissal made on `dismissedOn` hides an item in a Reflection that ends on `end`
 * (Rust's `hides`): a Slipping or Due item is only put aside for the Next it was dismissed from.
 */
const hides = (item: NextItem, dismissedOn: string, end: string) =>
  item.kind === 'slipping' || item.kind === 'due' ? dismissedOn > end : true;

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
}: ReflectionsMockOptions) {
  const store = new Map<string, Reflection>();
  /** Dismissed keys, with the day each was dismissed on. */
  const dismissed = new Map<string, string>();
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
      { kind: 'due', line: 'Pay rent is due Friday.', source_id: 'i-rent', source_module: 'todo' },
      {
        kind: 'intention',
        line: 'You said you would call Anika about the weekend.',
        source_id: 'e-wed1',
        source_module: 'journal',
      },
      {
        kind: 'slipping',
        line: 'Call HDFC about the card has moved three times.',
        source_id: 'i-hdfc',
        source_module: 'todo',
      },
      { kind: 'question', line: 'What would make the mornings easier?' },
      {
        kind: 'thread',
        line: 'The cold mornings keep coming up. Is the radiator fixed?',
        source_id: 'e-mon2',
        source_module: 'journal',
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
      items: newest.next.filter((item) => {
        const on = dismissed.get(item.key ?? keyOf(item));
        return on === undefined || !hides(item, on, newest.end_date);
      }),
    };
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

  async function makeNow(
    kind: ReflectionKind,
    start: string,
    todayDate: string,
  ): Promise<Reflection> {
    if (finishedAt(kind, start) > now()) {
      throw aiError('validation', 'That period is not over yet.');
    }
    if (parseDay(todayDate).getTime() - parseDay(start).getTime() > 60 * DAY_MS) {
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
      next: [],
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
            item.reason = 'The Provider could not be reached.';
            backlogStopped = 'The Provider could not be reached.';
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
      // Something was queued while it was finishing.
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
        for (const [n, day] of days.entries()) {
          store.set(idOf('day', day.start), {
            ...make('day', day.start, n + 1),
            next: withKey(day.next as NextItem[]),
          });
        }
      },
    },
    handles: (cmd: string) =>
      cmd.startsWith('ai_reflection') || cmd === 'ai_next_dismiss' || cmd === 'ai_next_undismiss',
    handle(cmd: string, args: Record<string, unknown>): unknown {
      switch (cmd) {
        case 'ai_reflection_list': {
          const kind = args.kind as ReflectionKind;
          const all = [...store.values()]
            .filter((r) => r.kind === kind)
            .sort((a, b) => (a.start_date < b.start_date ? 1 : -1));
          const offset = Number(args.offset ?? 0);
          const limit = Number(args.limit ?? 20);
          return { items: all.slice(offset, offset + limit), more: all.length > offset + limit };
        }
        case 'ai_reflection_get':
          return store.get(idOf(args.kind as ReflectionKind, String(args.startDate))) ?? null;
        case 'ai_reflection_next':
          return nextView(String(args.today));
        case 'ai_reflection_finished':
          return finishedAt(args.kind as ReflectionKind, String(args.startDate)) <= now();
        case 'ai_next_dismiss':
          dismissed.set(String(args.key), String(args.today));
          return null;
        case 'ai_next_undismiss':
          dismissed.delete(String(args.key));
          return null;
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
            const queued = backlog.some((i) => i.kind === p.kind && i.start_date === p.start_date);
            if (queued || store.has(idOf(p.kind, p.start_date))) continue;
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
        case 'ai_reflection_make': {
          const local = args.local as { today: string };
          return makeNow(args.kind as ReflectionKind, String(args.startDate), local.today);
        }
        default:
          return undefined;
      }
    },
  };
}
