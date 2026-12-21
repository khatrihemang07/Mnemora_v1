import { isTypingTarget } from './bare-key';
import { walkStep } from './list-focus';
import { ROW_HOME, shown } from './row-home';
import { isPlainArrow, isRowMenuKey, pickTabStop, stepStop } from './row-keys';
import { revealInScroller } from './ui/reveal';

/**
 * One Tab stop per list row, for a keyboard (desktop). `rowStops(options)` is an attachment for a
 * row's element:
 *
 * - The row's "home" (the element marked `data-row-home`, else the row itself) is the only thing
 *   in the row Tab reaches, and only for one row of the list (the row that last had focus, else the
 *   first). Every button and link inside the row is taken out of the Tab order.
 * - With focus on the row, Tab steps through that row's visible buttons, then leaves for the next
 *   region (not the next row). ⇧Tab mirrors it. ← and → are never used.
 * - ⌥↵, ⇧F10 and the ContextMenu key call `onmenu`.
 * - `walk` makes ↑ and ↓ on the home step between the rows of the group inside the nearest `scope`.
 *   With `tab: false` the row only takes part in that walk and the menu key: its buttons and Tab
 *   order stay as they are.
 *
 * Anything inside `[data-row-skip]` (an open editor) is left alone. The rules are in `row-keys.ts`.
 */
export interface RowStopsOptions {
  /** The list the row belongs to: one Tab stop per group. */
  group: string;
  tab?: boolean;
  onmenu?: () => void;
  walk?: {
    /** Selector of the ancestor holding the rows that ↑ and ↓ walk between. */
    scope: string;
    /** ↑ at the first row or ↓ at the last. */
    onedge?: (dir: 'up' | 'down') => void;
  };
}

const SKIP = '[data-row-skip]';
/** An open editor: its own typing and caret changes are no business of the row's Tab order. */
const EDITING = `${SKIP}, [contenteditable], .cm-editor`;
/** What Tab would stop at inside a row, and what the row's own keys step through. */
const STOP = 'button, a[href], [role="checkbox"], [role="button"], [data-row-stop]';

/** The row of each group that last had focus: where Tab lands when it comes back to the list. */
const lastFocused = new Map<string, HTMLElement>();
const waiting = new Set<string>();

const groupHomes = (group: string): HTMLElement[] => [
  ...document.querySelectorAll<HTMLElement>(`[data-row-group="${CSS.escape(group)}"]`),
];

/** Gives the Tab stop to one row of the group and takes it from the rest. */
function syncGroup(group: string): void {
  waiting.delete(group);
  const remembered = lastFocused.get(group);
  if (remembered && !remembered.isConnected) lastFocused.delete(group);
  const homes = groupHomes(group).filter((h) => h.dataset.rowTab !== 'off');
  const stop = pickTabStop(homes, lastFocused.get(group) ?? null, (h) => h.isConnected);
  for (const home of homes) home.tabIndex = home === stop ? 0 : -1;
}

/** Rows come and go in bulk (a page of Entries, a virtual list): one pass per frame. */
function scheduleSync(group: string): void {
  if (waiting.has(group)) return;
  waiting.add(group);
  requestAnimationFrame(() => syncGroup(group));
}

export const rowStops = (options: RowStopsOptions) => (row: HTMLElement) => {
  const tab = options.tab !== false;
  const home = (): HTMLElement => row.querySelector<HTMLElement>(ROW_HOME) ?? row;
  const first = home();
  first.dataset.rowGroup = options.group;
  if (!tab) {
    first.dataset.rowTab = 'off';
    first.tabIndex = -1;
  }

  /** Every button and link of the row that Tab would reach, out of the Tab order. */
  const demote = () => {
    if (!tab) return;
    const keep = home();
    for (const el of row.querySelectorAll<HTMLElement>(STOP)) {
      if (el !== keep && el.tabIndex !== -1 && !el.closest(SKIP)) el.tabIndex = -1;
    }
  };

  /** The row's stops in reading order: its home and the visible buttons and links. */
  const stops = (): HTMLElement[] => {
    const set = new Set<HTMLElement>([home()]);
    for (const el of row.querySelectorAll<HTMLElement>(STOP))
      if (!el.closest(SKIP) && shown(el)) set.add(el);
    return [...set].sort((a, b) =>
      a === b ? 0 : a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1,
    );
  };

  const walk = (current: HTMLElement, dir: 'up' | 'down'): boolean => {
    const rows = (row.closest(options.walk?.scope ?? '') ?? document).querySelectorAll<HTMLElement>(
      `[data-row-group="${CSS.escape(options.group)}"]`,
    );
    const homes = [...rows].filter(shown);
    const step = walkStep(homes.length, homes.indexOf(current), dir);
    if (!step) return false;
    if ('to' in step) {
      const next = homes[step.to];
      next?.focus({ preventScroll: true });
      if (next) revealInScroller(next);
    } else options.walk?.onedge?.(step.edge === 'end' ? 'down' : 'up');
    return true;
  };

  function onkeydown(e: KeyboardEvent) {
    if (e.defaultPrevented || e.isComposing) return;
    const target = e.target as HTMLElement;
    if (target.closest(SKIP)) return;
    const list = stops();
    const at = list.indexOf(target);
    if (at < 0) return;
    if (options.onmenu && isRowMenuKey(e)) {
      e.preventDefault();
      e.stopPropagation();
      options.onmenu();
      return;
    }
    if (e.key === 'Tab' && tab && !e.altKey && !e.ctrlKey && !e.metaKey) {
      const to = stepStop(list.length, at, e.shiftKey);
      if (to === null) return;
      e.preventDefault();
      list[to]?.focus();
      return;
    }
    const dir = isPlainArrow(e);
    // On this row's home, or on the home of a row nested in it (a Next row in a Home card), where the walk reaches the edge.
    if (dir && options.walk && target.hasAttribute('data-row-group') && !isTypingTarget(target)) {
      if (walk(home(), dir)) e.preventDefault();
    }
  }

  const onfocusin = () => {
    if (!tab) return;
    lastFocused.set(options.group, home());
    scheduleSync(options.group);
  };

  demote();
  const observer = new MutationObserver((records) => {
    // Typing in an editor inside the row changes its DOM all the time and adds no stops.
    const target = (r: MutationRecord) =>
      r.target instanceof Element ? r.target : r.target.parentElement;
    if (records.every((r) => target(r)?.closest(EDITING))) return;
    demote();
  });
  observer.observe(row, { childList: true, subtree: true });
  row.addEventListener('keydown', onkeydown);
  row.addEventListener('focusin', onfocusin);
  scheduleSync(options.group);

  return () => {
    observer.disconnect();
    row.removeEventListener('keydown', onkeydown);
    row.removeEventListener('focusin', onfocusin);
    delete first.dataset.rowGroup;
    if (lastFocused.get(options.group) === first) lastFocused.delete(options.group);
    scheduleSync(options.group);
  };
};
