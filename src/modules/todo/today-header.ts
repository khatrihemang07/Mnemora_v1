/** The numbers and words of Today's desktop header; pure, no DOM. */
import type { TaskGroup } from '../../lib/ipc/bindings';
import { dateParts, dayHeading } from '../../lib/time/day-heading';

/** The open Tasks of the page (every group, Overdue included): "◎ 11 tasks". */
export const openCount = (groups: readonly Pick<TaskGroup, 'tasks'>[]): number =>
  groups.reduce((n, g) => n + g.tasks.length, 0);

/** The share done, as a whole percent for the progress bar. */
export const progressPercent = (done: number, total: number): number =>
  total > 0 ? Math.round((done / total) * 100) : 0;

/**
 * A day's heading line on desktop: "21 Dec · Today · Monday", "22 Dec · Tomorrow · Tuesday" or
 * "25 Dec · Friday", with the year after the month when it is not this year ("5 Jan 2027 · Tuesday").
 */
export function dayLine(date: string, today: string): string {
  const { d, part } = dateParts(date);
  const { badge, year } = dayHeading(date, today);
  const when = `${d} ${part({ month: 'short' })}${year ? ` ${year}` : ''}`;
  return [when, badge, part({ weekday: 'long' })].filter(Boolean).join(' · ');
}

/** Today's day heading on desktop: "21 Dec · Today · Monday". */
export const todayHeading = (date: string): string => dayLine(date, date);
