/** A rendered row's place in a virtual list. */
export interface RowSpan {
  index: number;
  start: number;
  size: number;
}

/**
 * The row at `offset` px: the one holding it, else the nearest end (the room after the last row is
 * the last row's, the room above the first is the first's). 0 when nothing is rendered.
 */
export function rowIndexAt(rows: RowSpan[], offset: number): number {
  const first = rows[0];
  const last = rows.at(-1);
  if (!first || !last) return 0;
  if (offset < first.start) return first.index;
  if (offset >= last.start + last.size) return last.index;
  return (rows.find((r) => r.start <= offset && offset < r.start + r.size) ?? first).index;
}
