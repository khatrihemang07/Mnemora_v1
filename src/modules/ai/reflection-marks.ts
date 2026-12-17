import type { ReflectionDates, ReflectionKind } from '../../lib/ipc/bindings';
import {
  addDays,
  daysOfWeek,
  isFinished,
  periodEnd,
  periodStartOf,
  stepPeriod,
  type ViewNow,
  weeksOfMonth,
} from './reflection-period';

/**
 * What a period has: a kept Reflection, records and none yet (`can`), records in a period that is
 * not over (`open`: it gets its Reflection when it ends, so it is not marked), or nothing to read.
 */
export type Mark = 'kept' | 'can' | 'open' | 'quiet';

/** More requests than this are confirmed before the Backlog takes them. */
export const CONFIRM_ABOVE = 40;

const isKept = (kind: ReflectionKind, start: string, dates: ReflectionDates): boolean =>
  dates.kept.some((p) => p.kind === kind && p.start_date === start);

const withRecords = (kind: ReflectionKind, dates: ReflectionDates): readonly string[] =>
  kind === 'day' ? dates.days : kind === 'week' ? dates.weeks : dates.months;

/**
 * The mark of one period. Given `now`, a period that is not over and has no Reflection is `open`,
 * not `can`: it is not counted in Make missing and cannot be made yet.
 */
export function periodMark(
  kind: ReflectionKind,
  start: string,
  dates: ReflectionDates,
  now?: ViewNow,
): Mark {
  if (isKept(kind, start, dates)) return 'kept';
  if (!withRecords(kind, dates).includes(start)) return 'quiet';
  return now && !isFinished(kind, start, now.today, now.hour) ? 'open' : 'can';
}

/**
 * The first days of the periods of `kind` that are kept and those that can be made, for the picker's
 * dots. Given `now`, a period that is not over is in neither.
 */
export function markDates(
  kind: ReflectionKind,
  dates: ReflectionDates,
  now?: ViewNow,
): { kept: Set<string>; can: Set<string> } {
  const kept = new Set(dates.kept.filter((p) => p.kind === kind).map((p) => p.start_date));
  const can = new Set(
    withRecords(kind, dates).filter(
      (start) => !kept.has(start) && (!now || isFinished(kind, start, now.today, now.hour)),
    ),
  );
  return { kept, can };
}

/** Every day of the Weeks that start on `starts`: a Week picker marks its whole row, not one cell. */
export function weekRowDays(starts: ReadonlySet<string>): Set<string> {
  return new Set([...starts].flatMap((start) => daysOfWeek(start)));
}

/**
 * The first days of the periods a picker shows for `anchor` (`YYYY-MM`): the Days of the month, the
 * Weeks it owns, or the twelve Months of its year.
 */
export function spanStarts(
  kind: ReflectionKind,
  anchor: string,
  weekStart: 'mon' | 'sun',
): string[] {
  const first = `${anchor}-01`;
  if (kind === 'week') return weeksOfMonth(first, weekStart);
  if (kind === 'month') {
    return Array.from(
      { length: 12 },
      (_, i) => `${anchor.slice(0, 4)}-${String(i + 1).padStart(2, '0')}-01`,
    );
  }
  const days: string[] = [];
  for (let day = first; day <= periodEnd('month', first); day = stepPeriod('day', day, 1)) {
    days.push(day);
  }
  return days;
}

/** Of `starts`, those that are over, have records and have no Reflection. */
export function missingPeriods(
  kind: ReflectionKind,
  starts: readonly string[],
  dates: ReflectionDates,
  now: ViewNow,
): string[] {
  return starts.filter(
    (start) =>
      periodMark(kind, start, dates) === 'can' && isFinished(kind, start, now.today, now.hour),
  );
}

/** Days of a Week that would have to be made too: over, with records, not kept. */
const daysNeeded = (week: string, dates: ReflectionDates, now: ViewNow): number =>
  daysOfWeek(week).filter(
    (day) => periodMark('day', day, dates) === 'can' && isFinished('day', day, now.today, now.hour),
  ).length;

/**
 * How many requests making `periods` takes: each one, and the missing parts a Week or Month makes
 * first (a Week's Days; a Month's Weeks and their Days).
 */
export function requestEstimate(
  kind: ReflectionKind,
  periods: readonly string[],
  dates: ReflectionDates,
  now: ViewNow,
): number {
  let total = periods.length;
  for (const start of periods) {
    if (kind === 'week') total += daysNeeded(start, dates, now);
    if (kind === 'month') {
      for (const week of weeksOfMonth(start, now.weekStart)) {
        if (
          periodMark('week', week, dates) !== 'can' ||
          !isFinished('week', week, now.today, now.hour)
        )
          continue;
        total += 1 + daysNeeded(week, dates, now);
      }
    }
  }
  return total;
}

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

/** The picker's footer: "Make 3 missing in December 2026" (Months: "in 2026"). */
export function footerLabel(kind: ReflectionKind, count: number, anchor: string): string {
  const year = anchor.slice(0, 4);
  const where = kind === 'month' ? year : `${MONTHS[Number(anchor.slice(5, 7)) - 1]} ${year}`;
  return `Make ${count} missing in ${where}`;
}

/** Whether `requests` asks for a confirmation first. */
export const needsConfirm = (requests: number): boolean => requests > CONFIRM_ABOVE;

/** The days to ask `aiReflectionDates` about for a view: its own, and for a Month the Weeks that reach over its ends. */
export function viewSpan(kind: ReflectionKind, start: string): [string, string] {
  const end = periodEnd(kind, start);
  return kind === 'month' ? [addDays(start, -6), addDays(end, 6)] : [start, end];
}

/**
 * Whether the picker greys a period out: it ends before the month of the earliest record (with no
 * records at all, before this month) or starts after the current period.
 */
export function periodDisabled(
  kind: ReflectionKind,
  start: string,
  earliest: string | null,
  now: ViewNow,
): boolean {
  const floor = `${(earliest ?? now.today).slice(0, 7)}-01`;
  return periodEnd(kind, start) < floor || start > periodStartOf(kind, now.today, now.weekStart);
}

/** The first and last month (`YYYY-MM`) a picker's arrows reach: the earliest record's (this month with none) to this month. */
export function pickerMonths(earliest: string | null, now: ViewNow): { min: string; max: string } {
  const max = now.today.slice(0, 7);
  return { min: (earliest ?? now.today).slice(0, 7), max };
}
