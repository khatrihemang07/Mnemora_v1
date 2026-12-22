/**
 * Upcoming's day list, as pure maths: every day from today is listed (empty ones too) up to a
 * horizon that grows as you scroll, and the strip follows the topmost day on screen.
 */

import type { TaskGroup } from '../../lib/ipc/bindings';
import { addDays, type WeekStart } from '../../lib/ui/calendar';
import { monthLabel } from '../../lib/ui/week-grid';
import { daysBetween, weekStartOf } from '../../lib/ui/when-grid';

/** Days listed after today before any scrolling. */
export const INITIAL_DAYS = 60;
/** Days added each time the list is scrolled to its end. */
export const EXTEND_DAYS = 30;
/** The furthest day listed, strip or grid reach: two years on. */
export const MAX_DAYS = 730;

/** The last day Upcoming lists or lets you pick. */
export const lastPickable = (today: string): string => addDays(today, MAX_DAYS - 1);

/** The last day listed when `extra` days have been added to the first `INITIAL_DAYS`. */
export function horizonEnd(today: string, extra: number): string {
  return addDays(today, Math.min(INITIAL_DAYS + extra, MAX_DAYS - 1));
}

/**
 * The day groups with every day from `today` to `through` present, empty ones too, after Overdue.
 * A group beyond `through` is kept: a Task is never hidden by the horizon.
 */
export function withEmptyDays(
  groups: readonly TaskGroup[],
  today: string,
  through: string,
): TaskGroup[] {
  const head = groups.filter((g) => g.key.kind !== 'day');
  const busy = new Map<string, TaskGroup>();
  for (const g of groups) if (g.key.kind === 'day') busy.set(g.key.date, g);
  const out: TaskGroup[] = [...head];
  const span = Math.max(0, daysBetween(today, through));
  for (let i = 0; i <= span; i++) {
    const date = addDays(today, i);
    const key = { kind: 'day', date } as const;
    out.push(busy.get(date) ?? { key, adopt: [key], tasks: [] });
    busy.delete(date);
  }
  const later = [...busy.values()].sort((a, b) =>
    a.key.kind === 'day' && b.key.kind === 'day' ? a.key.date.localeCompare(b.key.date) : 0,
  );
  return [...out, ...later];
}

/**
 * The `extra` days to hold so that `date` is listed with at least `EXTEND_DAYS` of the list still
 * below it (the page can then scroll it to the top without the list's end pulling it back). Never
 * less than `extra` already is, in whole `EXTEND_DAYS` steps.
 */
export function extraToReach(today: string, date: string, extra: number): number {
  const need = daysBetween(today, date) + EXTEND_DAYS - INITIAL_DAYS;
  if (need <= extra) return extra;
  return Math.min(Math.ceil(need / EXTEND_DAYS) * EXTEND_DAYS, MAX_DAYS);
}

/** How many weeks after this week the week of `date` is (0 for this week or earlier). */
export function weekOffset(today: string, date: string, weekStart: WeekStart): number {
  const days = daysBetween(weekStartOf(today, weekStart), weekStartOf(date, weekStart));
  return Math.max(0, Math.round(days / 7));
}

/**
 * Whether a group shows its add row. Desktop: under every day, empty ones too. A phone: days with
 * Tasks and the day last picked in the strip (and every group that is not a day).
 */
export const upcomingAddShown = (
  group: TaskGroup,
  picked: string | null,
  phone: boolean,
): boolean =>
  !phone || group.key.kind !== 'day' || group.tasks.length > 0 || group.key.date === picked;

/** The words of a group's add row: a day says "Add task" on desktop, "Add to this day" on a phone. */
export const upcomingAddLabel = (group: TaskGroup, phone: boolean): string =>
  group.key.kind === 'day' ? (phone ? 'Add to this day' : 'Add task') : 'New task';

/** The month label's two halves: "December" (bold) and "2026". Takes a day or a `YYYY-MM`. */
export function monthParts(date: string): { month: string; year: string } {
  const [month = '', year = ''] = monthLabel(date).split(' ');
  return { month, year };
}

/**
 * The scroll-spy: of `count` day sections in list order, the index of the last one whose top has
 * reached `line` (just under the pinned strip), else the first; null with no section. `topOf` is
 * read for a few sections only, so two years of days stay cheap.
 */
export function dayAtTop(
  count: number,
  topOf: (index: number) => number,
  line: number,
): number | null {
  if (count === 0) return null;
  let low = 0;
  let high = count - 1;
  while (low < high) {
    const mid = Math.ceil((low + high) / 2);
    if (topOf(mid) <= line) low = mid;
    else high = mid - 1;
  }
  return low;
}

/**
 * Where ‹ (-1) or › (1) goes from the highlighted day: the first day of the neighbouring week, never
 * before today. Null when there is no such week, so the button is disabled (‹ on the current week).
 */
export function weekStep(
  today: string,
  selected: string | null,
  step: -1 | 1,
  weekStart: WeekStart,
  last: string,
): string | null {
  const offset = weekOffset(today, selected ?? today, weekStart) + step;
  if (offset < 0 || offset > weekOffset(today, last, weekStart)) return null;
  const first = addDays(weekStartOf(today, weekStart), offset * 7);
  return first < today ? today : first;
}
