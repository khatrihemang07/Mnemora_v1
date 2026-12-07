import { openSheets } from './ui/sheet-open.svelte';

/**
 * Open modal layers: Bits' popover, menu and dialog content (a Sheet is a dialog) while open. Inline
 * lists that merely carry a `listbox` or `menu` role are not layers and do not count.
 */
const MODAL_LAYERS =
  '[data-state="open"][data-popover-content], [data-state="open"][data-menu-content], [data-state="open"][data-dialog-content]';

/** Whether something modal is open: a popover, menu, dialog or sheet. */
export const modalOpen = (): boolean =>
  openSheets.count > 0 || document.querySelector(MODAL_LAYERS) !== null;

/** Whether `el`, or an ancestor up to `root`, really scrolls sideways (a wide table, a code block). */
export function scrollsSideways(el: Element, root: Element): boolean {
  for (let p: Element | null = el; p && p !== root; p = p.parentElement) {
    const overflow = getComputedStyle(p).overflowX;
    if ((overflow === 'auto' || overflow === 'scroll') && p.scrollWidth - p.clientWidth > 1)
      return true;
  }
  return false;
}

/** Fired (bubbling) by a gesture that takes the touch over (a held Task row lifting): the pager lets go. */
export const GESTURE_CLAIMED = 'gestureclaimed';
