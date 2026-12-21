/** The numbers and words of Today's desktop header; pure, no DOM. */
import type { TaskGroup } from '../../lib/ipc/bindings';
import { dateParts } from '../../lib/time/day-heading';

/** The open Tasks of the page (every group, Overdue included): "◎ 11 tasks". */
export const openCount = (groups: readonly Pick<TaskGroup, 'tasks'>[]): number =>
  groups.reduce((n, g) => n + g.tasks.length, 0);

/** The share done, as a whole percent for the progress bar. */
export const progressPercent = (done: number, total: number): number =>
  total > 0 ? Math.round((done / total) * 100) : 0;

/** Today's day heading on desktop: "21 Dec · Today · Monday". */
export function todayHeading(date: string): string {
  const { d, part } = dateParts(date);
  return `${d} ${part({ month: 'short' })} · Today · ${part({ weekday: 'long' })}`;
}
