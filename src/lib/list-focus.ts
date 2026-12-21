import { isPlainArrow, type RowKeyEvent } from './row-keys';

/**
 * Keyboard focus across a page's list, shared by every page: how ↑ and ↓ enter the list from a bare
 * page (after a ⌥ Module jump, say) and how they step between items. Each page still owns its own
 * list and says which item the key lands on; only the decisions live here, pure.
 */

/** Whether focus has nowhere in particular to be: no element, the page's body, or the main region itself. */
export const nothingFocused = (active: unknown, body: unknown, main?: unknown): boolean =>
  active === null || active === undefined || active === body || (main != null && active === main);

/** The bits of an element `strandedInChrome` asks about. */
interface Focusable {
  isConnected: boolean;
  /** Present on elements: whether one of its ancestors (or itself) matches the selector. */
  closest?: (selector: string) => unknown;
}

/**
 * Whether focus was left behind by a navigation: on an element that is gone, or in the shell's
 * chrome (the sidebar, the title bar) outside the `main` region. It should move to the page.
 * Focus inside an overlay (`overlay`, a selector: the floating Quick add a ⌥Q opened, a menu) was
 * put there on purpose and is not stranded, though overlays sit outside `main`.
 */
export function strandedInChrome(
  active: Focusable | null | undefined,
  body: unknown,
  main: { contains(node: never): boolean } | null | undefined,
  overlay?: string,
): boolean {
  if (active === null || active === undefined || active === body) return false;
  if (!active.isConnected) return true;
  if (overlay !== undefined && active.closest?.(overlay)) return false;
  return !!main && !main.contains(active as never);
}

/** What is on screen when a key goes down. */
export interface EnterScene {
  nothingFocused: boolean;
  /** A dialog, sheet, menu or picker is open. */
  overlayOpen: boolean;
  phone: boolean;
}

/**
 * Which way ↑ or ↓ enters the list, or null when the key is not for entering it: something has
 * focus (it has its own arrow keys), an overlay is open, another handler took the key, or this is
 * a phone (no keyboard to speak of).
 */
export function enterListKey(
  e: RowKeyEvent & { isComposing?: boolean; defaultPrevented?: boolean },
  scene: EnterScene,
): 'up' | 'down' | null {
  if (e.isComposing || e.defaultPrevented) return null;
  if (!scene.nothingFocused || scene.overlayOpen || scene.phone) return null;
  return isPlainArrow(e);
}

/** Where a walk through `count` items goes: to an item, or off the `start` or `end` of the list. */
export type Walk = { to: number } | { edge: 'start' | 'end' };

/** ↑ or ↓ from item `at` (-1: none yet) of `count` items. Null when there are no items. */
export function walkStep(count: number, at: number, dir: 'up' | 'down'): Walk | null {
  if (count <= 0) return null;
  if (at < 0) return { to: dir === 'down' ? 0 : count - 1 };
  const to = at + (dir === 'down' ? 1 : -1);
  if (to < 0) return { edge: 'start' };
  if (to >= count) return { edge: 'end' };
  return { to };
}
