/** Pure rules of the completed Tasks kept inline under the Inbox and a List; no DOM. */

import { countLabel } from '../../lib/count-label';
import type { DoneDay, DoneInLists, ListDone, Task } from '../../lib/ipc/bindings';

/** The Done page's count under its collapsed title; "+" while older days are still unloaded. */
export const doneSubline = (days: readonly DoneDay[], hasMore: boolean): string => {
  const n = days.reduce((sum, day) => sum + day.tasks.length, 0);
  return hasMore ? `${n}+ tasks` : countLabel(n, 'task');
};

/** Completed rows drawn at once: a long history must not build hundreds of rows. */
export const COMPLETED_PAGE = 50;

/** The first `limit` rows, and whether more wait. */
export const pageCompleted = (tasks: readonly Task[], limit: number) => ({
  rows: tasks.slice(0, limit),
  more: tasks.length > limit,
});

/**
 * The Inbox's completed Tasks out of the Done view's days (newest first), split the way a List's
 * are. `inTree` holds the ids the open tree already draws (done Sub-tasks under an open parent).
 */
export function inboxDone(
  days: readonly DoneDay[],
  today: string,
  inTree: ReadonlySet<string>,
  mode: DoneInLists,
): ListDone {
  if (mode === 'hidden') return { mode, shown: [], folded: [] };
  const shown: Task[] = [];
  const folded: Task[] = [];
  for (const day of days) {
    const into =
      mode === 'shown' || (mode === 'today_shown' && day.date === today) ? shown : folded;
    into.push(...day.tasks.filter((t) => t.list_id === null && !inTree.has(t.id)));
  }
  return { mode, shown, folded };
}
