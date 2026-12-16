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
 */
import type {
  AiReflectionsEvent,
  AppError,
  NextItem,
  Reflection,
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
  let making: { kind: ReflectionKind; start_date: string; done: number; total: number } | null =
    null;
  const lastMade: ReflectionStatus['last_made'] = { day: null, week: null, month: null };

  const today = () => dayString(new Date(now()));

  function statusView(): ReflectionStatus {
    const base = { enabled, problem: null, last_made: { ...lastMade } };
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
    making = { kind, start_date: start, done: 0, total: 1 };
    announce();
    await new Promise((resolve) => setTimeout(resolve, pauseMs));
    const before = store.get(idOf(kind, start));
    const at = now();
    const made = make(kind, start, at, before?.first_made_at);
    store.set(made.id, made);
    lastMade[kind] = Math.max(lastMade[kind] ?? 0, at);
    making = null;
    announce({ kind, start_date: start, updated: before !== undefined });
    return made;
  }

  return {
    /** What the dev console's `__reflectionsMock` calls (mock.ts hangs it on the window). */
    controls: {
      waiting: (on: boolean) => {
        waiting = on;
        announce();
      },
      making: (on: boolean, daysAgo = 1) => {
        making = on
          ? { kind: 'day' as const, start_date: addDays(today(), -daysAgo), done: 1, total: 5 }
          : null;
        announce();
      },
      enabled: (on: boolean) => {
        enabled = on;
        announce();
      },
      /** For tests: replaces what is kept with Day Reflections that have these Next items. */
      keepOnly: (days: { start: string; next: Omit<NextItem, 'key'>[] }[]) => {
        store.clear();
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
