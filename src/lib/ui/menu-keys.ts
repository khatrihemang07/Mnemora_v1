/** Picking a Menu item by the key shown beside it. Pure, so it is unit-tested. */

interface KeyPress {
  key: string;
  metaKey?: boolean;
  ctrlKey?: boolean;
  altKey?: boolean;
  repeat?: boolean;
}

/** The item whose `shortcut` is the bare key pressed, or null. */
export function itemForKey<T extends { shortcut?: string; disabled?: boolean }>(
  items: readonly T[],
  e: KeyPress,
): T | null {
  if (e.metaKey || e.ctrlKey || e.altKey || e.repeat) return null;
  return items.find((item) => !item.disabled && item.shortcut === e.key) ?? null;
}
