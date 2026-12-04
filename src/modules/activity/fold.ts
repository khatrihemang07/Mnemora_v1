import type { ActivityRowView } from '../../lib/ipc/bindings';

/** Rows of the same item this close together read as one burst. */
export const BURST_MS = 10 * 60_000;

/** What the list draws: a row on its own, or a burst of rows of one item. */
export type Folded<T extends FoldRow = ActivityRowView> =
  | { kind: 'row'; key: string; row: T }
  | { kind: 'burst'; key: string; rows: T[] };

/** The parts of a row folding reads. */
export interface FoldRow {
  key: string;
  at: number;
  item: { module: string; entity: string; id: string };
}

const sameItem = (a: FoldRow, b: FoldRow) =>
  a.item.id === b.item.id && a.item.module === b.item.module && a.item.entity === b.item.entity;

/**
 * Folds the bursts of one day's rows, newest first: neighbouring rows of the same item, each no more
 * than ten minutes after the one before it, become one expandable burst. A burst never reaches across
 * other items' rows, and a pair exactly ten minutes apart still folds.
 */
export function foldBursts<T extends FoldRow>(rows: T[]): Folded<T>[] {
  const groups: T[][] = [];
  for (const row of rows) {
    const group = groups[groups.length - 1];
    const last = group?.[group.length - 1];
    if (group && last && sameItem(last, row) && last.at - row.at <= BURST_MS) group.push(row);
    else groups.push([row]);
  }
  return groups.map((g) => {
    const [first] = g;
    if (g.length === 1 && first) return { kind: 'row', key: first.key, row: first };
    return { kind: 'burst', key: `burst:${first?.key}`, rows: g };
  });
}
