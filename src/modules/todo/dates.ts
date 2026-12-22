import type { Task } from '../../lib/ipc/bindings';
import type { TimeFormat } from '../../lib/time/format';
import { localDate, localNow, localTime } from '../../lib/time/local';
import type { ToastMessage } from '../../lib/ui/toast';
import { daysBetween, dayText, monthShort, weekdayOf, weekdayShort } from '../../lib/ui/when-grid';
import { type RepeatRule, repeatLabel } from '../../lib/ui/when-repeat';
import { formatHm } from '../../lib/ui/when-time';
import { quotedTitle } from './tasks';

export { localDate, localNow, localTime };

/**
 * A row's date: Today, Tomorrow, Yesterday, a weekday within the week ahead, then "28 Oct" with the
 * year when it is not this year.
 */
export function rowDateLabel(date: string, today: string): string {
  const n = daysBetween(today, date);
  if (n === 0) return 'Today';
  if (n === 1) return 'Tomorrow';
  if (n === -1) return 'Yesterday';
  if (n > 1 && n < 7) return weekdayShort(date);
  const [y = 0, , d = 1] = date.split('-').map(Number);
  const year = y === Number(today.slice(0, 4)) ? '' : ` ${y}`;
  return `${d} ${monthShort(date)}${year}`;
}

const WEEKDAY_NAMES = [
  'Sunday',
  'Monday',
  'Tuesday',
  'Wednesday',
  'Thursday',
  'Friday',
  'Saturday',
];

/** How a date looks in a row and in the sheet's When row (`tone` picks the colour). */
export type WhenTone = 'none' | 'today' | 'tomorrow' | 'week' | 'far' | 'overdue';

/** The icon (or text) colour class of each tone: Today green, Tomorrow amber, the week ahead violet. */
export const WHEN_TONE_TEXT: Record<WhenTone, string> = {
  none: 'text-faint',
  today: 'text-success',
  tomorrow: 'text-warning-ink',
  week: 'text-hue-ai',
  far: 'text-faint',
  overdue: 'text-danger',
};

/**
 * A due date as rows and the sheet's When row show it: Today (green), Tomorrow (amber), the full
 * weekday for the next days up to six ahead (violet), then "18 Dec" (plain, with the year when it is
 * not this year); before today, "Yesterday" or "9 Dec" in red. No date is "Date", muted.
 */
export function whenLook(due: string | null, today: string): { label: string; tone: WhenTone } {
  if (due === null) return { label: 'Date', tone: 'none' };
  const n = daysBetween(today, due);
  if (n === 0) return { label: 'Today', tone: 'today' };
  if (n === 1) return { label: 'Tomorrow', tone: 'tomorrow' };
  if (n === -1) return { label: 'Yesterday', tone: 'overdue' };
  if (n > 1 && n < 7) return { label: WEEKDAY_NAMES[weekdayOf(due)] ?? '', tone: 'week' };
  return { label: rowDateLabel(due, today), tone: n < 0 ? 'overdue' : 'far' };
}

/** An open Task whose date is before today. A Task due today is never Overdue, whatever its time. */
export const isOverdue = (task: Pick<Task, 'state' | 'due_date'>, today: string): boolean =>
  task.state === 'open' && task.due_date !== null && task.due_date < today;

/** A Task due today whose time is behind us: it stays in Today with its time in red. */
export const timePassed = (
  task: Pick<Task, 'state' | 'due_date' | 'due_time'>,
  today: string,
  now: string,
): boolean =>
  task.state === 'open' && task.due_date === today && task.due_time !== null && task.due_time < now;

/** The wall-clock time a Task was closed, in the device's zone, as the Setting wants it. */
export function closedTime(closedAt: number, format: TimeFormat): string {
  return formatHm(localTime(new Date(closedAt)), format);
}

/** A Task's Repeat, or none. */
export function taskRepeat(task: Task): RepeatRule | null {
  if (task.repeat_freq === null || task.repeat_every === null || task.repeat_mode === null) {
    return null;
  }
  return {
    freq: task.repeat_freq,
    every: task.repeat_every,
    days: task.repeat_days,
    mode: task.repeat_mode,
  };
}

/**
 * The Undo toast after a date change, e.g. `“Pay rent” → Tomorrow · 09:00 · Every month` or
 * `→ No date`. A Repeat that was there and is gone says `No repeat`.
 */
export function whenMessage(
  title: string,
  date: string | null,
  time: string | null,
  today: string,
  format: TimeFormat,
  repeat: RepeatRule | null = null,
  hadRepeat = false,
): string {
  const day = date === null ? null : rowDateLabel(date, today);
  const at = time === null ? null : formatHm(time, format);
  const rule = repeat ? repeatLabel(repeat) : date !== null && hadRepeat ? 'No repeat' : null;
  const when = [day, at, rule].filter((p) => p !== null).join(' · ');
  return `${quotedTitle(title)} → ${when || 'No date'}`;
}

/** "Sat 24 Oct": a date named in a toast or menu, with the year when it is not this year's. */
export const nextText = (date: string, today: string): string => dayText(date, today);

/** The toast after ticking a repeating Task: `Completed “Water the plants” · next Sat 24 Oct`. */
export const completedRepeatMessage = (title: string, next: string, today: string): string =>
  `Completed ${quotedTitle(title)} · next ${nextText(next, today)}`;

/** The toast after skipping: `Skipped “Water the plants” · next Sat 24 Oct`. */
export const skippedMessage = (title: string, next: string, today: string): string =>
  `Skipped ${quotedTitle(title)} · next ${nextText(next, today)}`;

/** The toast after Reschedule: `Scheduled for Tue 15 Dec.`, or `Date removed.` for No date. */
export const rescheduledMessage = (date: string | null): string =>
  date === null
    ? 'Date removed.'
    : `Scheduled for ${weekdayShort(date)} ${Number(date.slice(8, 10))} ${monthShort(date)}.`;

/** The desktop toast after a When change: the day as the row words it, or `Date removed`. */
export const dateUpdatedMessage = (date: string | null, today: string): ToastMessage =>
  date === null ? 'Date removed' : ['Date updated to ', { link: whenLook(date, today).label }];

/** The desktop toast after Reschedule: `3 tasks rescheduled to Today`, or `Date removed from 2 tasks`. */
export function rescheduledToMessage(n: number, date: string | null, today: string): string {
  const tasks = `${n} task${n === 1 ? '' : 's'}`;
  return date === null
    ? `Date removed from ${tasks}`
    : `${tasks} rescheduled to ${whenLook(date, today).label}`;
}

/**
 * When something happened, for the sheet's footer and History: `Today 09:12`, `Yesterday 18:40`,
 * a weekday inside the last week (`Mon 08:00`), then `14 Oct 08:00`, with the year when it is not
 * this year. `time` leaves the time out.
 */
export function stampLabel(at: number, today: string, format: TimeFormat, time = true): string {
  const when = new Date(at);
  const date = localDate(when);
  const n = daysBetween(date, today);
  const [y = 0, , d = 1] = date.split('-').map(Number);
  const year = y === Number(today.slice(0, 4)) ? '' : ` ${y}`;
  const day =
    n === 0
      ? 'Today'
      : n === 1
        ? 'Yesterday'
        : n > 1 && n < 7
          ? weekdayShort(date)
          : `${d} ${monthShort(date)}${year}`;
  return time ? `${day} ${formatHm(localTime(when), format)}` : day;
}

/** A Comment's time on its card: `Today, 5:26 PM`, `14 Oct, 08:00`. */
export const commentStamp = (at: number, today: string, format: TimeFormat): string =>
  `${stampLabel(at, today, format, false)}, ${closedTime(at, format)}`;

/**
 * When a Task was made, for the ⋯ menu: `11 Dec, 12:31` (with the year when it is not this year's).
 * The desktop menu's heading passes ` · ` as `sep` (`addedHeading`).
 */
export function createdStamp(at: number, today: string, format: TimeFormat, sep = ', '): string {
  const date = localDate(new Date(at));
  const [y = 0, , d = 1] = date.split('-').map(Number);
  const year = y === Number(today.slice(0, 4)) ? '' : ` ${y}`;
  return `${d} ${monthShort(date)}${year}${sep}${closedTime(at, format)}`;
}

/** The desktop Task menu's heading: `Added on 21 Dec · 11:01 PM`, as the Time format says. */
export const addedHeading = (at: number, today: string, format: TimeFormat): string =>
  `Added on ${createdStamp(at, today, format, ' · ')}`;

/** The When chip in the sheet: `Tomorrow · 09:00 · Every month`, or `When` while the Task has none. */
export function whenChipLabel(
  task: Pick<
    Task,
    'due_date' | 'due_time' | 'repeat_freq' | 'repeat_every' | 'repeat_days' | 'repeat_mode'
  >,
  today: string,
  format: TimeFormat,
): string {
  const rule = taskRepeat(task as Task);
  const parts = [
    task.due_date === null ? null : rowDateLabel(task.due_date, today),
    task.due_time === null ? null : formatHm(task.due_time, format),
    rule ? repeatLabel(rule) : null,
  ].filter((p) => p !== null);
  return parts.join(' · ') || 'When';
}

/**
 * Where a just-added Task landed, for the toast when the page it was typed into does not show it:
 * "Today", "Upcoming · Thu 22 Oct", or its List (or the Inbox) when it has no date.
 */
export function landedIn(
  task: Pick<Task, 'due_date'>,
  listName: string | null,
  today: string,
): string {
  if (task.due_date === null) return listName ?? 'Inbox';
  return task.due_date <= today ? 'Today' : `Upcoming · ${dayText(task.due_date, today)}`;
}
