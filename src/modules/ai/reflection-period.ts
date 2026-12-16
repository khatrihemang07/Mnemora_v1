import type { ReflectionKind } from '../../lib/ipc/bindings';

/** The kinds in the order the Reflections list shows them. */
export const KIND_ORDER: readonly ReflectionKind[] = ['day', 'week', 'month'];

/** What a kind's group in the list is called. */
export const KIND_GROUP_LABEL: Record<ReflectionKind, string> = {
  day: 'Days',
  week: 'Weeks',
  month: 'Months',
};

const WEEKDAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'] as const;
const MONTHS = [
  'January',
  'February',
  'March',
  'April',
  'May',
  'June',
  'July',
  'August',
  'September',
  'October',
  'November',
  'December',
] as const;
const DATE = /^(\d{4})-(\d{2})-(\d{2})$/;

/** A `YYYY-MM-DD` day as a UTC date, so a clock change never moves it; null when it is not a real day. */
function parse(date: string): Date | null {
  const match = DATE.exec(date);
  if (!match) return null;
  const [, y, m, d] = match.map(Number) as [number, number, number, number];
  const value = new Date(Date.UTC(y, m - 1, d));
  return value.getUTCFullYear() === y && value.getUTCMonth() === m - 1 && value.getUTCDate() === d
    ? value
    : null;
}

function format(value: Date): string {
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${value.getUTCFullYear()}-${pad(value.getUTCMonth() + 1)}-${pad(value.getUTCDate())}`;
}

/** A day that is known to be well formed (it came from the backend or from this file). */
function must(date: string): Date {
  return parse(date) ?? new Date(Number.NaN);
}

function addDays(date: string, days: number): string {
  const value = must(date);
  value.setUTCDate(value.getUTCDate() + days);
  return format(value);
}

/** The id of a Reflection: the backend derives it the same way, so a link can name one. */
export const reflectionId = (kind: ReflectionKind, start: string): string =>
  `reflection:${kind}:${start}`;

/** Reads an id back into its kind and first day; null when it is not a Reflection's id. */
export function parseReflectionId(id: string): { kind: ReflectionKind; start: string } | null {
  const [prefix, kind, start, ...rest] = id.split(':');
  if (prefix !== 'reflection' || rest.length > 0 || !start) return null;
  if (kind !== 'day' && kind !== 'week' && kind !== 'month') return null;
  return parse(start) ? { kind, start } : null;
}

/** The first day of the period of `kind` that holds `date`. */
export function periodStartOf(
  kind: ReflectionKind,
  date: string,
  weekStart: 'mon' | 'sun',
): string {
  if (kind === 'day') return date;
  if (kind === 'month') return `${date.slice(0, 7)}-01`;
  const weekday = must(date).getUTCDay();
  const back = weekStart === 'mon' ? (weekday + 6) % 7 : weekday;
  return addDays(date, -back);
}

/** The last day of the period of `kind` that starts on `start`. */
export function periodEnd(kind: ReflectionKind, start: string): string {
  if (kind === 'day') return start;
  if (kind === 'week') return addDays(start, 6);
  const value = must(start);
  return format(new Date(Date.UTC(value.getUTCFullYear(), value.getUTCMonth() + 1, 0)));
}

/** The first day of the period before (`-1`) or after (`1`) the one starting on `start`. */
export function stepPeriod(kind: ReflectionKind, start: string, direction: -1 | 1): string {
  if (kind === 'day') return addDays(start, direction);
  if (kind === 'week') return addDays(start, 7 * direction);
  const value = must(start);
  return format(new Date(Date.UTC(value.getUTCFullYear(), value.getUTCMonth() + direction, 1)));
}

/** Whether the pager may go forward: the period after this one must not start after today's. */
export function canStepForward(
  kind: ReflectionKind,
  start: string,
  today: string,
  weekStart: 'mon' | 'sun',
): boolean {
  return stepPeriod(kind, start, 1) <= periodStartOf(kind, today, weekStart);
}

/** Whether a period is over (it ended before today). Whether it has anything to reflect on is the backend's call. */
export const isFinished = (kind: ReflectionKind, start: string, today: string): boolean =>
  periodEnd(kind, start) < today;

const short = (value: Date) => `${value.getUTCDate()} ${MONTHS[value.getUTCMonth()]?.slice(0, 3)}`;

/** A period as the pager and the list say it: "Tue 15 Dec", "7–13 Dec", "November 2026". */
export function periodLabel(kind: ReflectionKind, start: string): string {
  const first = must(start);
  if (kind === 'day') return `${WEEKDAYS[first.getUTCDay()]} ${short(first)}`;
  if (kind === 'month') return `${MONTHS[first.getUTCMonth()]} ${first.getUTCFullYear()}`;
  const last = must(periodEnd('week', start));
  return first.getUTCMonth() === last.getUTCMonth()
    ? `${first.getUTCDate()}–${short(last)}`
    : `${short(first)} – ${short(last)}`;
}

/** The short weekday of a `YYYY-MM-DD` day ("Mon"). */
export const weekdayOf = (date: string): string => WEEKDAYS[must(date).getUTCDay()] ?? '';
