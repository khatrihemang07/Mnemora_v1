import type { ReflectionKind } from '../../lib/ipc/bindings';

/** The kinds in the order the page shows them. */
export const KIND_ORDER: readonly ReflectionKind[] = ['day', 'week', 'month'];

/** What a kind is called, capitalised ("Day"). */
export const KIND_LABEL: Record<ReflectionKind, string> = {
  day: 'Day',
  week: 'Week',
  month: 'Month',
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

export function addDays(date: string, days: number): string {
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

/** The Month that owns the Week starting on `weekStart`: the one holding its fourth day (most of its days). */
export const ownerMonth = (weekStart: string): string => `${addDays(weekStart, 3).slice(0, 7)}-01`;

/**
 * The first day of the period of kind `to` a switch from the period of kind `from` starting on
 * `start` lands on. A Week counts as in its owner Month (as the Month's parts strip lists it), so
 * Month, Week and back is the same Month, and a Day reached from a Week is inside that Month.
 */
export function carryPeriod(
  from: ReflectionKind,
  start: string,
  to: ReflectionKind,
  weekStart: 'mon' | 'sun',
): string {
  if (from === 'week' && to === 'month') return ownerMonth(start);
  if (from === 'week' && to === 'day') {
    const month = ownerMonth(start);
    return start < month ? month : start;
  }
  if (from === 'month' && to === 'week') {
    return weeksOfMonth(start, weekStart)[0] ?? periodStartOf('week', start, weekStart);
  }
  return periodStartOf(to, start, weekStart);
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

/** Whether the period of `kind` starting on `start` is over at `today`, `hour` (0-23): it ends at 01:00 after its last day. */
export function isFinished(
  kind: ReflectionKind,
  start: string,
  today: string,
  hour: number,
): boolean {
  const after = stepPeriod(kind, start, 1);
  return after < today || (after === today && hour >= 1);
}

/** The newest Day that is over: yesterday, or the day before it until 01:00. */
export function lastFinishedDay(today: string, hour: number): string {
  return addDays(today, hour >= 1 ? -1 : -2);
}

/** Whether `value` is a real `YYYY-MM-DD` day. */
export const isDay = (value: string | null): value is string =>
  value !== null && parse(value) !== null;

/** Where the calendar stands, for reading a view from the URL. */
export interface ViewNow {
  today: string;
  hour: number;
  weekStart: 'mon' | 'sun';
}

/**
 * The view an address asks for. A kind that is not one is a Day, a date that is not one is the last
 * finished Day, a date is snapped to the first day of its period and nothing goes past the current
 * period.
 */
export function resolveView(
  kindParam: string | null,
  dateParam: string | null,
  now: ViewNow,
): { kind: ReflectionKind; start: string } {
  const kind = KIND_ORDER.find((k) => k === kindParam) ?? 'day';
  const date = isDay(dateParam) ? dateParam : lastFinishedDay(now.today, now.hour);
  const start = periodStartOf(kind, date, now.weekStart);
  const current = periodStartOf(kind, now.today, now.weekStart);
  return { kind, start: start > current ? current : start };
}

/** Whether the address already says exactly the view it resolves to (kind and first day both there and right). */
export function spellsView(
  kindParam: string | null,
  dateParam: string | null,
  view: { kind: ReflectionKind; start: string },
): boolean {
  return kindParam === view.kind && dateParam === view.start;
}

/**
 * Whether the pager may go back: the period before must reach into the month of the earliest
 * record. Nothing to read at all (`earliest` null) leaves nowhere to go.
 */
export function canStepBack(kind: ReflectionKind, start: string, earliest: string | null): boolean {
  if (earliest === null) return false;
  return periodEnd(kind, stepPeriod(kind, start, -1)) >= `${earliest.slice(0, 7)}-01`;
}

/** The seven days of the Week starting on `start`. */
export function daysOfWeek(start: string): string[] {
  return Array.from({ length: 7 }, (_, i) => addDays(start, i));
}

/** The first days of the Weeks a Month owns: those whose fourth day is in it (as the cascade counts). */
export function weeksOfMonth(monthStart: string, weekStart: 'mon' | 'sun'): string[] {
  const month = monthStart.slice(0, 7);
  const weeks: string[] = [];
  for (
    let week = periodStartOf('week', addDays(monthStart, -6), weekStart);
    week <= periodEnd('month', monthStart);
    week = addDays(week, 7)
  ) {
    if (addDays(week, 3).startsWith(month)) weeks.push(week);
  }
  return weeks;
}

/** The small link on a Day: "Week of 14 Dec". */
export const weekOfLabel = (weekStart: string): string => `Week of ${short(must(weekStart))}`;
