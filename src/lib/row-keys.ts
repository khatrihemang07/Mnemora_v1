/**
 * The keys of a list row that are the same on every page: the menu key, Tab through a row's
 * buttons, and which row of a list is the one Tab lands on. Pure, so each rule is a Vitest case.
 */

/** The parts of a key event these rules read. */
export interface RowKeyEvent {
  key: string;
  code: string;
  altKey: boolean;
  ctrlKey: boolean;
  metaKey: boolean;
  shiftKey: boolean;
}

/**
 * Whether `e` asks for the focused row's menu: ⌥↵ (matched by `code`, as ⌥ turns letters and some
 * keys into other characters on macOS), ⇧F10 or the ContextMenu key.
 */
export function isRowMenuKey(e: RowKeyEvent): boolean {
  if (e.key === 'ContextMenu') return true;
  if (e.key === 'F10') return e.shiftKey && !e.altKey && !e.ctrlKey && !e.metaKey;
  const enter = e.code === 'Enter' || e.code === 'NumpadEnter';
  return enter && e.altKey && !e.shiftKey && !e.ctrlKey && !e.metaKey;
}

/** ↑ or ↓ with no modifier: which one, or null. */
export function isPlainArrow(e: RowKeyEvent): 'up' | 'down' | null {
  if (e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return null;
  if (e.key === 'ArrowUp') return 'up';
  if (e.key === 'ArrowDown') return 'down';
  return null;
}

/** ⌥↑ (-1) or ⌥↓ (1) with nothing else held: the key that moves the focused row one place, or null. */
export function reorderKey(e: RowKeyEvent): -1 | 1 | null {
  if (!e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return null;
  if (e.key === 'ArrowUp') return -1;
  if (e.key === 'ArrowDown') return 1;
  return null;
}

/**
 * Where Tab (or ⇧Tab with `back`) goes among a row's `count` stops (the row itself and its visible
 * buttons, in reading order), `at` being the one that has focus. Null means the row is done and
 * the browser carries on to the next region, not to another row (their stops are out of the Tab
 * order).
 */
export function stepStop(count: number, at: number, back: boolean): number | null {
  if (at < 0 || at >= count) return null;
  const to = back ? at - 1 : at + 1;
  return to >= 0 && to < count ? to : null;
}

/**
 * Which row of a list takes the Tab stop: the one that last had focus while it is still there,
 * else the first. Null for an empty list.
 */
export function pickTabStop<T>(
  rows: readonly T[],
  last: T | null,
  isLive: (row: T) => boolean,
): T | null {
  if (last !== null && rows.includes(last) && isLive(last)) return last;
  return rows[0] ?? null;
}
