import type {
  BacklogStatus,
  NextItem,
  Reflection,
  ReflectionKind,
  ReflectionNext,
  ReflectionStatus,
  Source,
} from '../../lib/ipc/bindings';
import { absoluteDay } from '../../lib/time/relative';
import { formatHm } from '../../lib/ui/when-time';
import { groupNext } from './next-items';
import { KIND_LABEL, periodLabel, stepPeriod } from './reflection-period';

const WEEKDAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'] as const;
const weekday = (when: number) => WEEKDAYS[new Date(when).getDay()] ?? '';
const sameDay = (a: Date, b: Date) =>
  a.getFullYear() === b.getFullYear() &&
  a.getMonth() === b.getMonth() &&
  a.getDate() === b.getDate();

/** "Updated Wed" when a Reflection was made again on a later day than it was first made; else none. */
export function updatedLabel(firstMadeAt: number | null, madeAt: number | null): string | null {
  if (firstMadeAt === null || madeAt === null) return null;
  if (sameDay(new Date(firstMadeAt), new Date(madeAt))) return null;
  return `Updated ${weekday(madeAt)}`;
}

/** What the small print under Home's Next says: reflecting, or waiting for the Provider (with Try now). */
export interface HomeNote {
  kind: 'making' | 'waiting';
  text: string;
  /** The Provider waited for, for "Try now". */
  provider?: string;
}

/**
 * The quiet line on Home's Next card. While the Day is made and yesterday's Next is not there yet,
 * the card shows the previous Next with "Reflecting on yesterday…". Any other Day, a Week or a Month
 * being made says nothing. A Provider that cannot be reached is named.
 */
export function homeNote(
  status: ReflectionStatus | null,
  next: ReflectionNext | null,
  today: string,
): HomeNote | null {
  if (!status) return null;
  if (status.state === 'waiting') {
    return {
      kind: 'waiting',
      text: `Waiting for ${status.provider_name}`,
      provider: status.provider_name,
    };
  }
  if (status.state === 'making' && next?.current !== true) {
    if (status.kind === 'day' && status.start_date === stepPeriod('day', today, -1)) {
      return { kind: 'making', text: 'Reflecting on yesterday…' };
    }
    return { kind: 'making', text: `Making your Reflections · ${progress(status)}` };
  }
  return null;
}

/** "3 of 9": the one being made is the next after those done. */
const progress = (status: { done: number; total: number }): string =>
  `${Math.min(status.done + 1, status.total)} of ${status.total}`;

/** The line at the top of the Reflections page while something is happening or stuck. */
export interface ReflectionsBar {
  kind: 'making' | 'waiting' | 'problem';
  text: string;
  /** The Provider waited for, for "Try now". */
  provider?: string;
}

/** What the Reflections page says is going on: making, waiting for the Provider, or why it is stuck; none when idle or off. */
export function reflectionsBar(status: ReflectionStatus | null): ReflectionsBar | null {
  if (!status?.enabled) return null;
  if (status.state === 'making') {
    return {
      kind: 'making',
      text: `Making the Reflection for ${periodLabel(status.kind, status.start_date)} · ${progress(status)}`,
    };
  }
  if (status.state === 'waiting') {
    // The Backlog line already says it, with the same Provider.
    if (backlogLine(status.backlog, status.provider_name)?.waitsForProvider) return null;
    return {
      kind: 'waiting',
      text: `Waiting for ${status.provider_name}`,
      provider: status.provider_name,
    };
  }
  return status.problem ? { kind: 'problem', text: status.problem } : null;
}

/** When a Reflection was made as the status line says it: "today 22:55", "yesterday 01:04", "Mon 01:04", else the date. */
function madeWhen(when: number, now: Date, timeFormat: '24h' | '12h'): string {
  const made = new Date(when);
  const pad = (n: number) => String(n).padStart(2, '0');
  const time = formatHm(`${pad(made.getHours())}:${pad(made.getMinutes())}`, timeFormat);
  const daysAgo = Math.round(
    (Date.UTC(now.getFullYear(), now.getMonth(), now.getDate()) -
      Date.UTC(made.getFullYear(), made.getMonth(), made.getDate())) /
      86_400_000,
  );
  if (daysAgo <= 0) return `today ${time}`;
  if (daysAgo === 1) return `yesterday ${time}`;
  if (daysAgo < 7) return `${weekday(when)} ${time}`;
  return absoluteDay(made, now);
}

/** The status line in AI Settings: what is happening, why it failed, or what was made last. */
export function settingsStatus(
  status: ReflectionStatus,
  now: Date,
  timeFormat: '24h' | '12h',
): string {
  if (!status.enabled) return 'Off';
  if (status.state === 'making') {
    return `Reflecting on ${periodLabel(status.kind, status.start_date)}…`;
  }
  if (status.state === 'waiting') return `Waiting for ${status.provider_name}`;
  if (status.problem) return status.problem;
  const parts = [
    ['Yesterday', status.last_made.day],
    ['Last week', status.last_made.week],
    ['Last month', status.last_made.month],
  ].flatMap(([label, when]) =>
    typeof when === 'number' ? [`${label} made ${madeWhen(when, now, timeFormat)}`] : [],
  );
  return parts.length > 0 ? parts.join(' · ') : 'Nothing made yet';
}

/** The Page of the Entry a Next item is about, from the Sources the Reflection read; null when it is not among them. */
export function entryDateOf(item: NextItem, sources: readonly Source[]): string | null {
  return sources.find((source) => source.id === item.source_id)?.date ?? null;
}

/** The start of the question "Ask about this" puts in the box. */
export const askAboutText = (kind: ReflectionKind, start: string): string =>
  `About my Reflection for ${periodLabel(kind, start)}: `;

/** A Reflection as Markdown for the clipboard: the period, the verdict, the body and Next by group. */
export function reflectionMarkdown(
  reflection: Pick<Reflection, 'kind' | 'start_date' | 'verdict' | 'body' | 'next'>,
): string {
  const lines = [
    `# Reflection: ${periodLabel(reflection.kind, reflection.start_date)}`,
    '',
    `**${reflection.verdict}**`,
    '',
    reflection.body,
    '',
  ];
  const groups = groupNext(reflection.next);
  if (groups.length > 0) {
    lines.push('## Next', '');
    for (const group of groups) {
      lines.push(`### ${group.label}`, '', ...group.items.map((item) => `- ${item.line}`), '');
    }
  }
  return lines.join('\n');
}

const WEEKDAY_NAMES = [
  'Sunday',
  'Monday',
  'Tuesday',
  'Wednesday',
  'Thursday',
  'Friday',
  'Saturday',
] as const;

/**
 * How Home names a Day's Reflection that is not yesterday's: "Monday’s Reflection" within the last
 * week, else "the Reflection for Wed 9 Dec". Read after "From" or "Read".
 */
export function olderDayName(date: string, today: string): string {
  const [y = 1970, m = 1, d = 1] = date.split('-').map(Number);
  const [ty = 1970, tm = 1, td = 1] = today.split('-').map(Number);
  const daysAgo = Math.round((Date.UTC(ty, tm - 1, td) - Date.UTC(y, m - 1, d)) / 86_400_000);
  if (daysAgo > 0 && daysAgo < 7) {
    return `${WEEKDAY_NAMES[new Date(Date.UTC(y, m - 1, d)).getUTCDay()]}’s Reflection`;
  }
  return `the Reflection for ${periodLabel('day', date)}`;
}

/** A line of the page and what it offers to do. */
export interface BacklogLine {
  text: string;
  /** The same in few words, for a phone: it must fit on one line beside its buttons. */
  short: string;
  /** The button beside the text: pause the loop, resume it, or try again after a stop. */
  action: 'pause' | 'resume' | 'retry';
  /** Something is being made right now (the line shows a spinner). */
  busy: boolean;
  /** The line says the Backlog waits for a Provider out of reach, so the page need not say it too. */
  waitsForProvider?: boolean;
}

/**
 * The Backlog's status line: "Making 4 of 36 · Nov 2026", "Backlog paused · 32 waiting",
 * "Backlog waiting for <Provider> · 32 waiting" (the Provider is out of reach; it goes on by
 * itself) or "Made 9 of 36 · stopped: <reason>"; none when the Backlog is empty. `waitingFor` is the
 * Provider the loop is waiting for, if it is.
 */
export function backlogLine(backlog: BacklogStatus, waitingFor: string | null): BacklogLine | null {
  const { waiting, making, failed, paused, stopped, made, total, current } = backlog;
  if (stopped !== null) {
    return {
      text: `Made ${made} of ${total} · stopped: ${stopped}`,
      short: `Stopped after ${made} of ${total}`,
      action: 'retry',
      busy: false,
    };
  }
  if (failed > 0 && making === 0 && !paused) {
    const text = `Made ${made} of ${total} · ${failed} failed`;
    return { text, short: text, action: 'retry', busy: false };
  }
  const open = waiting + making;
  if (open === 0) return null;
  if (paused) {
    const text = `Backlog paused · ${open} waiting`;
    return { text, short: text, action: 'resume', busy: false };
  }
  if (waitingFor !== null) {
    return {
      text: `Backlog waiting for ${waitingFor} · ${open} waiting`,
      short: `Waiting for ${waitingFor} · ${open}`,
      action: 'pause',
      busy: false,
      waitsForProvider: true,
    };
  }
  const where = current ? ` · ${periodLabel(current.kind, current.start_date)}` : '';
  const text = `Making ${Math.min(made + 1, total)} of ${total}${where}`;
  return { text, short: text, action: 'pause', busy: true };
}

/**
 * "Making Day 3 of 7…" while the loop makes the parts of the period asked for (`kind`, `start`);
 * none for another period, a period that stands alone, or when nothing is being made.
 */
export function cascadeProgress(
  status: ReflectionStatus | null,
  kind: ReflectionKind,
  start: string,
): string | null {
  if (status?.state !== 'making' || status.of <= 1) return null;
  if (status.target.kind !== kind || status.target.start_date !== start) return null;
  return `Making ${KIND_LABEL[status.kind]} ${status.step} of ${status.of}…`;
}

/** "So far · as of 14:20": when a So far Reflection was read. */
export function soFarLabel(when: number, timeFormat: '24h' | '12h'): string {
  const read = new Date(when);
  const pad = (n: number) => String(n).padStart(2, '0');
  return `So far · as of ${formatHm(`${pad(read.getHours())}:${pad(read.getMinutes())}`, timeFormat)}`;
}

/** What a finished period with nothing in it says. */
export const quietLine = (kind: ReflectionKind): string =>
  `Nothing was written or done in this ${KIND_LABEL[kind]}.`;

/** The flag on an old Reflection whose records changed. */
export const STALE_LINE = 'Records changed since this was made';

/** The small print under a Reflection: what is happening, when it was made, Model and Provider, joined by " · ". */
export function smallPrint(parts: {
  /** What is being made right now ("Making Day 2 of 6…"); none when nothing is. */
  working: string | null;
  when: string | null;
  model: string;
  provider: string;
}): string {
  return [parts.working, parts.when, parts.model, parts.provider]
    .filter((part): part is string => part !== null && part !== '')
    .join(' · ');
}
