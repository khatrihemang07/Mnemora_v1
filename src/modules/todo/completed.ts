/** Pure rules of the completed Tasks kept inline under the Inbox and a List; no DOM. */

import { countLabel } from '../../lib/count-label';
import type { DoneDay, ListDone, Task } from '../../lib/ipc/bindings';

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
 * What the completed section draws: the rows on show, the fold under them, and which of the two has
 * a "Show more" (rows loaded but not drawn, or still unloaded). A part's "Show more" is there
 * whenever that part is on screen, and the fold only where it holds something. `count` is null
 * while some of the fold is unloaded.
 */
export function doneSection(at: {
  done: ListDone;
  moreShown: boolean;
  moreFolded: boolean;
  shownLimit: number;
  foldedLimit: number;
  open: boolean;
}) {
  const shown = pageCompleted(at.done.shown, at.shownLimit);
  const folded = pageCompleted(at.done.folded, at.foldedLimit);
  const fold =
    at.done.folded.length > 0 || at.moreFolded
      ? {
          label: at.done.mode === 'folded' ? 'Done' : 'Done earlier',
          count: at.moreFolded ? null : at.done.folded.length,
        }
      : null;
  return {
    shown: shown.rows,
    moreShownRows: shown.more || at.moreShown,
    fold,
    folded: fold && at.open ? folded.rows : [],
    moreFoldedRows: fold !== null && at.open && (folded.more || at.moreFolded),
  };
}
