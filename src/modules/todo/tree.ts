/**
 * Sub-task trees in a view's rows (ADR 0029). Rust hands each group's Tasks in tree order with a
 * `depth`; folding is the app's: a collapsed row hides everything below it. Pure, no DOM.
 */
import type { Task } from '../../lib/ipc/bindings';

/** The rows to draw: those of a collapsed Task's subtree (every following row deeper than it) are left out. */
export function visibleRows<T extends Pick<Task, 'depth' | 'collapsed'>>(rows: readonly T[]): T[] {
  const out: T[] = [];
  let hideBelow: number | null = null;
  for (const row of rows) {
    if (hideBelow !== null) {
      if (row.depth > hideBelow) continue;
      hideBelow = null;
    }
    out.push(row);
    if (row.collapsed) hideBelow = row.depth;
  }
  return out;
}

/** Whether a row has Sub-tasks to fold (the chevron shows). */
export const hasChildren = (task: Pick<Task, 'child_total'>): boolean => task.child_total > 0;

/**
 * The "↳ Parent" line: a row that shows without its parent above it (Today, Upcoming, another
 * group). Desktop leaves it out: a Sub-task there is a plain row.
 */
export const showsParentLine = (
  task: Pick<Task, 'parent_title' | 'depth'>,
  phone: boolean,
): boolean => phone && task.parent_title !== null && task.depth === 0;

/** The Task's whole subtree from rows in tree order: its id and every row below it, deeper than it. */
export function subtreeIds(rows: readonly Pick<Task, 'id' | 'depth'>[], id: string): string[] {
  const at = rows.findIndex((r) => r.id === id);
  const root = rows[at];
  if (!root) return [];
  const out = [id];
  for (const row of rows.slice(at + 1)) {
    if (row.depth <= root.depth) break;
    out.push(row.id);
  }
  return out;
}
