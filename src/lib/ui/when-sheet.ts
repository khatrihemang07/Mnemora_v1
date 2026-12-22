/**
 * The phone Date sheet's model: the quick rows, the endless month list, the info and field texts and
 * the opening height. Pure, so it is unit-tested; the sheet itself is WhenSheet.svelte. Dates are
 * `YYYY-MM-DD`, times `HH:MM`.
 */

import type { TimeFormat } from '../time/format';
import { addDays, parseYmd, type WeekStart } from './calendar';
import type { WhenValue } from './WhenPicker.svelte';
import { dayText, monthShort, type QuickDay, quickDays, weekStartOf } from './when-grid';
import { shortRepeatLabel } from './when-repeat';
import { formatHm } from './when-time';

const MONTHS_LONG = [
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
];

/** How far past the opening week's bottom the sheet reaches, so the row is not touching the footer. */
const OPEN_AIR_PX = 6;
/** The tallest the Date sheet opens, as a share of the screen. */
export const DATE_OPEN_MAX = 0.9;
/** Months drawn at first, and added each time the end comes near. */
export const FIRST_MONTHS = 3;

export interface PhoneQuickRow {
  key: QuickDay['key'] | 'none';
  label: string;
  /** The day it picks, or null for No date. */
  date: string | null;
  /** The weekday on the right; empty for No date. */
  hint: string;
}

/**
 * The quick rows: Today, Tomorrow, Weekend and Next week, each without the one that is the current
 * pick, Weekend also without when it is the same day as Today or Tomorrow, then "No date" when the
 * Task had a date (and clearing is allowed).
 */
export function phoneQuickRows(a: {
  today: string;
  weekStart: WeekStart;
  picked: string | null;
  hadDate: boolean;
  allowClear: boolean;
  /** Offer No date even when nothing had a date (Reschedule: it clears many Tasks). */
  alwaysClear?: boolean;
}): PhoneQuickRow[] {
  const tomorrow = addDays(a.today, 1);
  const rows: PhoneQuickRow[] = quickDays(a.today, a.weekStart)
    .filter(
      (q) =>
        q.date !== a.picked &&
        !(q.key === 'weekend' && (q.date === a.today || q.date === tomorrow)),
    )
    .map((q) => ({ key: q.key, label: q.label, date: q.date, hint: q.hint }));
  if (a.allowClear && (a.alwaysClear || (a.hadDate && a.picked !== null))) {
    rows.push({ key: 'none', label: 'No date', date: null, hint: '' });
  }
  return rows;
}

/**
 * Whether tapping a quick row applies it at once (and closes the sheet) rather than waiting for Save.
 * Only where the caller opted in (`quickApplies`); the calendar grid always waits for Save.
 */
export const appliesAtOnce = (quickApplies: boolean, row: Pick<PhoneQuickRow, 'date'>): boolean =>
  quickApplies && row.date !== null;

/** The field's text: the pick, or "No date" once that was chosen on purpose; empty shows the hint. */
export function fieldText(
  v: WhenValue,
  today: string,
  format: TimeFormat,
  cleared: boolean,
): string {
  return v.date === null && cleared ? 'No date' : pickText(v, today, format);
}

/**
 * What the sheet opens on: the value, or Today when nothing is set. Reschedule (`alwaysClear`) opens
 * with nothing picked.
 */
export function openingDraft(value: WhenValue, today: string, alwaysClear: boolean): WhenValue {
  if (alwaysClear) return { date: value.date, time: value.time, repeat: value.repeat ?? null };
  return { date: value.date ?? today, time: value.time, repeat: value.repeat ?? null };
}

/**
 * Whether Save applies the draft. Reschedule opens with nothing picked: Save then only closes,
 * unless No date was chosen on purpose (`cleared`).
 */
export function savesPick(draft: WhenValue, alwaysClear: boolean, cleared: boolean): boolean {
  return !alwaysClear || draft.date !== null || cleared;
}

/** "January 2027" for `2027-01`. */
export const monthTitle = (month: string): string => {
  const [y, m] = parseYmd(`${month}-01`);
  return `${MONTHS_LONG[m - 1] ?? ''} ${y}`;
};

export interface MonthBlock {
  /** `YYYY-MM`. */
  key: string;
  /** "December 2026". */
  title: string;
  /** Weeks of seven cells in week order: a date, or null for a day outside the month or in the past. */
  weeks: (string | null)[][];
}

/**
 * `count` months from the one holding `today`. The first month's first week is the current week;
 * days before today and days of the neighbouring months are blank, so each day is drawn once.
 */
export function endlessMonths(today: string, weekStart: WeekStart, count: number): MonthBlock[] {
  const [y0, m0] = parseYmd(today);
  const blocks: MonthBlock[] = [];
  for (let i = 0; i < count; i++) {
    const index = y0 * 12 + (m0 - 1) + i;
    const y = Math.floor(index / 12);
    const m = (index % 12) + 1;
    const key = `${String(y).padStart(4, '0')}-${String(m).padStart(2, '0')}`;
    const first = `${key}-01`;
    const next = `${y + Math.floor(m / 12)}-${String((m % 12) + 1).padStart(2, '0')}-01`;
    const last = addDays(next, -1);
    const weeks: (string | null)[][] = [];
    for (
      let from = weekStartOf(i === 0 ? today : first, weekStart);
      from <= last;
      from = addDays(from, 7)
    ) {
      weeks.push(
        Array.from({ length: 7 }, (_, d) => {
          const date = addDays(from, d);
          return date.startsWith(key) && date >= today ? date : null;
        }),
      );
    }
    blocks.push({ key, title: monthTitle(key), weeks });
  }
  return blocks;
}

/**
 * The line under the weekday letters: "Fri 11 Dec · 2 tasks", "Fri 11 Dec · No tasks", or "No date".
 * A past day is named alone, as Task counts are only loaded from `today` on.
 */
export function infoLine(date: string | null, today: string, count: number): string {
  if (date === null) return 'No date';
  if (date < today) return dayText(date, today);
  const tasks = count > 0 ? `${count} ${count === 1 ? 'task' : 'tasks'}` : 'No tasks';
  return `${dayText(date, today)} · ${tasks}`;
}

/** The most months the desktop popover's scroll grows to by itself: a typed date reaches further. */
const MOST_MONTHS = 24;

/** The popover's month count once its scroll nears the end. */
export const moreMonths = (count: number): number =>
  Math.max(count, Math.min(count + FIRST_MONTHS, MOST_MONTHS));

/**
 * The month at the top of the popover's scroll, walking from the last answer `from`: a scroll moves a
 * little, so only the months passed are measured. `offsetOf` is a month's top inside the scroller.
 */
export function monthAt(
  scrollTop: number,
  count: number,
  from: number,
  offsetOf: (index: number) => number,
): number {
  const y = scrollTop + 8;
  let at = Math.min(from, count - 1);
  while (at + 1 < count && offsetOf(at + 1) <= y) at++;
  while (at > 0 && offsetOf(at) > y) at--;
  return at;
}

/** How many months the desktop popover draws to begin with: enough to reach `date` and one past it. */
export function monthsToShow(today: string, date: string | null): number {
  if (date === null) return FIRST_MONTHS;
  const [y0, m0] = parseYmd(today);
  const [y, m] = parseYmd(date);
  return Math.max(FIRST_MONTHS, (y - y0) * 12 + (m - m0) + 2);
}

/** "12 Dec", with the year when it is not `today`'s year. */
export function dayMonth(date: string, today: string): string {
  const [y, , d] = parseYmd(date);
  const year = y === parseYmd(today)[0] ? '' : ` ${y}`;
  return `${d} ${monthShort(date)}${year}`;
}

/** What the field shows for the pick: "12 Dec, every Fri at 9:30 PM". Empty with no date. */
export function pickText(v: WhenValue, today: string, format: TimeFormat): string {
  if (!v.date) return '';
  const rule = v.repeat ? `, ${shortRepeatLabel(v.repeat, v.date).replace(/^Every/, 'every')}` : '';
  const time = v.time ? ` at ${formatHm(v.time, format)}` : '';
  return `${dayMonth(v.date, today)}${rule}${time}`;
}

/**
 * Which row of the calendar the sheet opens through: the second one, or the one holding the second
 * upcoming Repeat ring (the first when there is only one) when that is later. `weeks` are the rows
 * as drawn, real dates only; `rings` are ascending. Never past the last row.
 */
export function openWeekIndex(weeks: string[][], rings: string[]): number {
  const last = Math.max(0, weeks.length - 1);
  let index = Math.min(1, last);
  const ring = rings[1] ?? rings[0];
  if (ring) {
    const at = weeks.findIndex((w) => w.includes(ring));
    if (at > index) index = at;
  }
  return Math.min(index, last);
}

/**
 * The opening height in px: from the sheet's top through the bottom of the chosen week, plus the footer,
 * at most 90%. `rowBottom` and `panelTop` are where the week row and the sheet are on the screen now.
 * The sheet may be measuring again while its content is scrolled (months just loaded), so the scroll is
 * added back: without it the height shrinks by as much, down to the footer alone.
 */
export function dateOpenHeight(a: {
  viewportH: number;
  rowBottom: number;
  panelTop: number;
  scrollTop: number;
  footerH: number;
}): number {
  const weekBottom = a.rowBottom - a.panelTop + a.scrollTop;
  return Math.min(weekBottom + a.footerH + OPEN_AIR_PX, DATE_OPEN_MAX * a.viewportH);
}

/** Months of Task counts asked for at a time, so adding a month rarely changes the range. */
const COUNT_STEP_MONTHS = 6;

/** The range of days to load Task counts for while `monthCount` months are drawn: today to a round month end. */
export function countsRange(today: string, monthCount: number): { from: string; to: string } {
  const months = Math.ceil(monthCount / COUNT_STEP_MONTHS) * COUNT_STEP_MONTHS;
  const [y, m] = parseYmd(today);
  const index = y * 12 + (m - 1) + months;
  const first = `${String(Math.floor(index / 12)).padStart(4, '0')}-${String((index % 12) + 1).padStart(2, '0')}-01`;
  return { from: today, to: addDays(first, -1) };
}
