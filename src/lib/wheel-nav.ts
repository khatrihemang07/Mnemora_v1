import {
  createWheelStepper,
  WHEEL_QUIET_MS,
  WHEEL_STEP_PX,
  type WheelArea,
  wheelAxis,
  wheelDeltas,
  wheelTarget,
} from './swipe';
import { openSheets } from './ui/sheet-open.svelte';

/** Fields where the wheel belongs to the text. */
const EDITABLE = 'input, textarea, select, [contenteditable]:not([contenteditable="false"])';

/**
 * Open modal layers: Bits' popover, menu and dialog content (a Sheet is a dialog) while open. Inline
 * lists that merely carry a `listbox` or `menu` role are not layers and do not count.
 */
const MODAL_LAYERS =
  '[data-state="open"][data-popover-content], [data-state="open"][data-menu-content], [data-state="open"][data-dialog-content]';

/**
 * A scroller that marks itself `data-wheel-pass`: its own sideways overflow (a few px, or a slide
 * animation's translate) never blocks the gesture; the area is meant to be swiped over it.
 */
const PASS = '[data-wheel-pass]';

/** Whether `el`, or an ancestor up to `root`, really scrolls sideways (a wide table, a code block). */
function scrollsSideways(el: Element, root: Element): boolean {
  for (let p: Element | null = el; p && p !== root; p = p.parentElement) {
    if (p.matches(PASS)) return false;
    const overflow = getComputedStyle(p).overflowX;
    if ((overflow === 'auto' || overflow === 'scroll') && p.scrollWidth - p.clientWidth > 1)
      return true;
  }
  return false;
}

/** Whether something modal is open: a popover, menu, dialog or sheet. */
export const modalOpen = (): boolean =>
  openSheets.count > 0 || document.querySelector(MODAL_LAYERS) !== null;

/** Wheel input that must be left alone: something modal is open, or the pointer is on a field or a sideways scroller. */
export function wheelBlocked(target: EventTarget | null, root: Element): boolean {
  if (modalOpen()) return true;
  if (!(target instanceof Element)) return false;
  return target.closest(EDITABLE) !== null || scrollsSideways(target, root);
}

export interface WheelNavOptions {
  /** The area this element is: what a wheel gesture over it changes (see `wheelTarget`). */
  area: WheelArea;
  /** One step per gesture: 1 is next (content moved left, or scrolled down), -1 previous. */
  onstep: (step: -1 | 1) => void;
  /** Off while false (the phone has no wheel). */
  enabled?: () => boolean;
}

/** Whether the area's own column (`[data-wheel-column]`) has something to scroll vertically. */
function columnScrolls(node: HTMLElement): boolean {
  const column = node.querySelector('[data-wheel-column]');
  return column !== null && column.scrollHeight > column.clientHeight;
}

/**
 * A Svelte action turning the wheel (trackpad two-finger swipe, Magic Mouse, Shift+scroll) over an
 * element into steps. A gesture, momentum included, gives one step. Ignored while a Sheet, Dialog,
 * Popover or Menu is open and over editable fields or elements that scroll sideways on their own.
 */
export function wheelNav(node: HTMLElement, options: WheelNavOptions) {
  let opts = options;
  const stepper = createWheelStepper({
    threshold: WHEEL_STEP_PX,
    quietMs: WHEEL_QUIET_MS,
    now: () => performance.now(),
  });

  function onwheel(e: WheelEvent) {
    if (e.ctrlKey || e.metaKey || e.altKey || opts.enabled?.() === false) return;
    const d = wheelDeltas(e);
    const axis = wheelAxis(d);
    if (wheelTarget(opts.area, axis, axis === 'y' && columnScrolls(node)) === null) return;
    if (wheelBlocked(e.target, node)) return;
    e.preventDefault();
    const step = stepper.push(axis === 'x' ? d.x : d.y);
    if (step !== 0) opts.onstep(step);
  }

  node.addEventListener('wheel', onwheel, { passive: false });
  return {
    update(next: WheelNavOptions) {
      opts = next;
    },
    destroy() {
      node.removeEventListener('wheel', onwheel);
    },
  };
}
