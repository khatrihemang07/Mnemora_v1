/**
 * The maths of dragging a Task sideways to indent it (ADR 0029): which level and parent a drop
 * lands on, from where it falls among the rows and how far the pointer travelled to the side.
 * Pure, no DOM; `drag.svelte.ts` feeds it the rows and the pointer.
 *
 * `rows` are the visible rows of one group in tree order, the dragged Task and its subtree left
 * out. `index` is the place among them (0 is above the first, `rows.length` below the last).
 */
import type { Neighbours } from './drag-math';

/** A row of a view: its id and how deep it sits (0 is top level). */
export interface TreeRow {
  id: string;
  depth: number;
}

/** Where a drop lands: its level, its parent (none at top level) and its siblings either side. */
export interface IndentPlace extends Neighbours {
  depth: number;
  parent: string | null;
}

/**
 * The levels a drop at `index` may take: no shallower than the row below it (that row would
 * otherwise turn into one of its Sub-tasks) and no deeper than one under the row above it.
 */
export function depthRange(rows: readonly TreeRow[], index: number): { min: number; max: number } {
  const above = rows[index - 1];
  const below = rows[index];
  const max = above ? above.depth + 1 : 0;
  const min = Math.min(below ? below.depth : 0, max);
  return { min, max };
}

/**
 * The level a drop takes: the dragged Task's own level moved by whole steps of sideways travel
 * (right is deeper, left is shallower), kept within what the place allows.
 */
export function targetDepth(
  rows: readonly TreeRow[],
  index: number,
  ownDepth: number,
  dx: number,
  step: number,
): number {
  const { min, max } = depthRange(rows, index);
  const shift = step > 0 ? Math.round(dx / step) : 0;
  return Math.min(max, Math.max(min, ownDepth + shift));
}

/**
 * The parent and siblings of a drop at `index` on level `depth`: the parent is the nearest row
 * above on the level above; `before` and `after` are the sibling directly above and below it on
 * its own level, the neighbours `todo_task_reparent` takes.
 */
export function placeAt(rows: readonly TreeRow[], index: number, depth: number): IndentPlace {
  let parent: string | null = null;
  let before: string | null = null;
  if (depth > 0) {
    for (let k = index - 1; k >= 0; k--) {
      const row = rows[k];
      if (row && row.depth < depth) {
        parent = row.depth === depth - 1 ? row.id : null;
        break;
      }
    }
  }
  for (let k = index - 1; k >= 0; k--) {
    const row = rows[k];
    if (!row || row.depth < depth) break;
    if (row.depth === depth) {
      before = row.id;
      break;
    }
  }
  const next = rows[index];
  const after = next && next.depth === depth ? next.id : null;
  return { depth, parent, before, after };
}

/** Whether two drops are the same place under the same parent. */
export const samePlace = (a: IndentPlace, b: IndentPlace): boolean =>
  a.parent === b.parent && a.before === b.before && a.after === b.after;

/**
 * The siblings around a Task moved one place up (-1) or down (1) among its siblings (the rows
 * with its parent), for ⌥↑ / ⌥↓. `rows` are all the visible rows of the group, the Task included.
 * None when it is first or last among its siblings.
 */
export function stepAmongSiblings(
  rows: readonly TreeRow[],
  id: string,
  dir: -1 | 1,
): Neighbours | null {
  const at = rows.findIndex((r) => r.id === id);
  const me = rows[at];
  if (!me) return null;
  const siblings: string[] = [];
  const parentAt = (i: number): number => {
    const depth = rows[i]?.depth ?? 0;
    for (let k = i - 1; k >= 0; k--) if ((rows[k]?.depth ?? 0) < depth) return k;
    return -1;
  };
  const mine = parentAt(at);
  rows.forEach((r, i) => {
    if (r.depth === me.depth && parentAt(i) === mine) siblings.push(r.id);
  });
  const from = siblings.indexOf(id);
  const to = from + dir;
  if (to < 0 || to >= siblings.length) return null;
  const others = siblings.filter((s) => s !== id);
  return { before: others[to - 1] ?? null, after: others[to] ?? null };
}

/**
 * ⌘]: where a Task goes to become the last Sub-task of the Task above it on its own level (its
 * previous sibling). `rows` are all the visible rows of the group in tree order. None when it has
 * no previous sibling to go under.
 */
export function indentPlace(rows: readonly TreeRow[], id: string): IndentPlace | null {
  const at = rows.findIndex((r) => r.id === id);
  const me = rows[at];
  if (!me) return null;
  let sibling = -1;
  for (let k = at - 1; k >= 0; k--) {
    const depth = rows[k]?.depth ?? 0;
    if (depth < me.depth) return null;
    if (depth === me.depth) {
      sibling = k;
      break;
    }
  }
  const parent = rows[sibling];
  if (!parent) return null;
  let before: string | null = null;
  for (let k = at - 1; k > sibling; k--) {
    if (rows[k]?.depth === me.depth + 1) {
      before = rows[k]?.id ?? null;
      break;
    }
  }
  return { depth: me.depth + 1, parent: parent.id, before, after: null };
}

/**
 * ⌘[: where a Sub-task goes to move up one level, right after its old parent (among its new
 * siblings). None at top level.
 */
export function outdentPlace(rows: readonly TreeRow[], id: string): IndentPlace | null {
  const at = rows.findIndex((r) => r.id === id);
  const me = rows[at];
  if (!me || me.depth === 0) return null;
  let parentAt = -1;
  for (let k = at - 1; k >= 0; k--) {
    if ((rows[k]?.depth ?? 0) < me.depth) {
      parentAt = k;
      break;
    }
  }
  const parent = rows[parentAt];
  if (!parent) return null;
  // Without the Task's own subtree, find where the old parent's subtree ends.
  let end = at + 1;
  while (end < rows.length && (rows[end]?.depth ?? 0) > me.depth) end++;
  const rest = [...rows.slice(0, at), ...rows.slice(end)];
  const restParent = rest.findIndex((r) => r.id === parent.id);
  let index = restParent + 1;
  while (index < rest.length && (rest[index]?.depth ?? 0) > parent.depth) index++;
  return placeAt(rest, index, parent.depth);
}
