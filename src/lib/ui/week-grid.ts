/**
 * The model of the scrolling week grid (`WeekGrid`): rows are weeks, one after another, with no
 * gap between months. Pure, so it is unit-tested. Dates are `YYYY-MM-DD`, months `YYYY-MM`.
 */

import { addDays, type WeekStart } from './calendar';
import { daysBetween, weekStartOf } from './when-grid';

/** The first day of every week from the week holding `from` to the week holding `to`. */
export function gridWeeks(from: string, to: string, weekStart: WeekStart): string[] {
  const first = weekStartOf(from, weekStart);
  const count = Math.max(0, Math.floor(daysBetween(first, to) / 7)) + 1;
  return Array.from({ length: count }, (_, i) => addDays(first, i * 7));
}

/** The index of the row holding `date`, clamped to the grid. */
export function rowOf(weeks: readonly string[], date: string): number {
  const first = weeks[0];
  if (first === undefined) return 0;
  const row = Math.floor(daysBetween(first, date) / 7);
  return Math.max(0, Math.min(weeks.length - 1, row));
}

/** The row at the top edge of a grid scrolled by `scrollTop`, with rows `rowHeight` tall. */
export function rowAtScroll(scrollTop: number, rowHeight: number, rows: number): number {
  if (rowHeight <= 0 || rows <= 0) return 0;
  return Math.max(0, Math.min(rows - 1, Math.floor(scrollTop / rowHeight)));
}

/** The month the label names for a row: the month of the row's first day. */
export function monthAtRow(weeks: readonly string[], row: number): string {
  return (weeks[row] ?? weeks[0] ?? '').slice(0, 7);
}

const LABEL = new Intl.DateTimeFormat('en-GB', { month: 'long', year: 'numeric', timeZone: 'UTC' });

/** "December 2026" for a month or a date. */
export function monthLabel(date: string): string {
  const [y = 1970, m = 1] = date.split('-').map(Number);
  return LABEL.format(new Date(Date.UTC(y, m - 1, 1)));
}

/**
 * The row the grid opens on for `date`: the row holding the first of its month, so the month
 * starts at the top. For the current month that is before the grid starts, so row 0 (this week,
 * with today in it).
 */
export function revealRow(weeks: readonly string[], date: string): number {
  return rowOf(weeks, `${date.slice(0, 7)}-01`);
}
