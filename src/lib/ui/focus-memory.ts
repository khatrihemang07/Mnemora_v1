import { homeOf, shown } from '../row-home';

/**
 * Where a Dialog hands focus back to when it closes. Opened from a menu item, the Dialog finds
 * focus already gone (the menu is closing), so it asks here for the last element the keyboard was
 * on outside any menu or popup, plus that element's neighbours in case it was deleted meanwhile.
 */

/** The first of `candidates` that is still on screen, or null. Pure; order says who is preferred. */
export function firstLive<T>(
  candidates: readonly (T | null | undefined)[],
  isLive: (c: T) => boolean,
): T | null {
  for (const c of candidates) if (c !== null && c !== undefined && isLive(c)) return c;
  return null;
}

/** Popups whose focus is never where a Dialog should return to. */
const POPUP = '[role="menu"], [role="listbox"], [data-popover-content]';

let last: HTMLElement | null = null;
let tracking = false;

/** Starts remembering the focused element (once). */
export function trackFocusMemory(): void {
  if (tracking || typeof window === 'undefined') return;
  tracking = true;
  window.addEventListener(
    'focusin',
    (e) => {
      const el = e.target;
      if (el instanceof HTMLElement && el !== document.body && !el.closest(POPUP)) last = el;
    },
    { capture: true, passive: true },
  );
}

/** What a Dialog opening now would return to: the remembered element and, behind it, its row's neighbours. */
export function rememberOpener(): () => HTMLElement | null {
  const el = last;
  const row = el?.closest('[data-task-row], [data-entry-id], [data-row-group]') ?? el;
  const next = row?.nextElementSibling ?? null;
  const prev = row?.previousElementSibling ?? null;
  return () => firstLive([el, homeOf(next), homeOf(prev)], shown);
}
