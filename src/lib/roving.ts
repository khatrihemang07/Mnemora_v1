/**
 * Which row an arrow key moves focus to in a menu-like list of `count` rows, `at` being the
 * focused one (-1 when none is): Down and Up step and wrap, Home and End jump. Null for any other key.
 */
export function rovingIndex(count: number, at: number, key: string): number | null {
  if (count <= 0) return null;
  if (key === 'Home') return 0;
  if (key === 'End') return count - 1;
  if (key === 'ArrowDown') return at < 0 ? 0 : (at + 1) % count;
  if (key === 'ArrowUp') return at < 0 ? count - 1 : (at - 1 + count) % count;
  return null;
}
