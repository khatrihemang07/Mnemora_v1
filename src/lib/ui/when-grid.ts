/**
 * The When picker's days: the quick days and the labels the picker shows. Pure, so it is
 * unit-tested. A date is `YYYY-MM-DD` and has no zone.
 */

import { addDays, parseYmd, type WeekStart } from './calendar';

const DAY_MS = 86_400_000;
const WEEKDAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

/** Whole days from `a` to `b` (negative when `b` is earlier). */
export function daysBetween(a: string, b: string): number {
  const [ya = 1970, ma = 1, da = 1] = parseYmd(a);
  const [yb = 1970, mb = 1, db = 1] = parseYmd(b);
  return Math.round((Date.UTC(yb, mb - 1, db) - Date.UTC(ya, ma - 1, da)) / DAY_MS);
}

/** 0 (Sunday) to 6 (Saturday). */
export function weekdayOf(date: string): number {
  const [y = 1970, m = 1, d = 1] = parseYmd(date);
  return new Date(Date.UTC(y, m - 1, d)).getUTCDay();
}

/** "Mon", "Tue", … */
export const weekdayShort = (date: string): string => WEEKDAYS[weekdayOf(date)] ?? '';

/** "Oct", "Nov", … for a `YYYY-MM-DD` date. */
export const monthShort = (date: string): string => MONTHS[parseYmd(date)[1] - 1] ?? '';

/** The first day of the week that holds `date`. */
export function weekStartOf(date: string, weekStart: WeekStart): string {
  const offset = (weekdayOf(date) - (weekStart === 'sun' ? 0 : 1) + 7) % 7;
  return addDays(date, -offset);
}

export interface QuickDay {
  key: 'today' | 'tomorrow' | 'weekend' | 'next_week';
  label: string;
  date: string;
  /** The weekday shown on the right: "Wed". */
  hint: string;
}

/**
 * The quick choices. Weekend is the current week's closest weekend day: today on a Saturday or
 * Sunday, otherwise the coming Saturday. Next week is the first day of next week, which depends on
 * the Week start Preference.
 */
export function quickDays(today: string, weekStart: WeekStart): QuickDay[] {
  const wd = weekdayOf(today);
  const weekend = wd === 0 || wd === 6 ? today : addDays(today, 6 - wd);
  const nextWeek = addDays(weekStartOf(today, weekStart), 7);
  const day = (key: QuickDay['key'], label: string, date: string): QuickDay => ({
    key,
    label,
    date,
    hint: weekdayShort(date),
  });
  return [
    day('today', 'Today', today),
    day('tomorrow', 'Tomorrow', addDays(today, 1)),
    day('weekend', 'Weekend', weekend),
    day('next_week', 'Next week', nextWeek),
  ];
}

export interface PopoverQuickDay extends Omit<QuickDay, 'key'> {
  key: QuickDay['key'] | 'later';
}

/** "Later this week" is this many days on, while that is still a working day of this week. */
const LATER_DAYS = 2;

function laterThisWeek(today: string, weekStart: WeekStart): PopoverQuickDay | null {
  const date = addDays(today, LATER_DAYS);
  const wd = weekdayOf(date);
  if (wd === 0 || wd === 6 || weekStartOf(date, weekStart) !== weekStartOf(today, weekStart)) {
    return null;
  }
  return { key: 'later', label: 'Later this week', date, hint: weekdayShort(date) };
}

/**
 * The desktop popover's quick rows: "This weekend", Next week with its date, and, once Tomorrow is
 * already the date, "Later this week" in its place. The day already picked is left out.
 */
export function popoverQuickDays(
  today: string,
  weekStart: WeekStart,
  picked: string | null,
): PopoverQuickDay[] {
  const tomorrow = addDays(today, 1);
  const rows = quickDays(today, weekStart).flatMap((q): PopoverQuickDay[] => {
    if (q.key === 'tomorrow' && picked === tomorrow) {
      const later = laterThisWeek(today, weekStart);
      return later ? [later] : [];
    }
    if (q.key === 'weekend') return [{ ...q, label: 'This weekend' }];
    if (q.key === 'next_week') return [{ ...q, hint: dayText(q.date, today) }];
    return [q];
  });
  return rows.filter((q) => q.date !== picked);
}

/** "Fri 23 Oct", with the year when it is not `today`'s year: a date named in a sentence or chip. */
export function dayText(date: string, today: string): string {
  const [y, m, d] = parseYmd(date);
  const year = y === parseYmd(today)[0] ? '' : ` ${y}`;
  return `${weekdayShort(date)} ${d} ${MONTHS[m - 1]}${year}`;
}
