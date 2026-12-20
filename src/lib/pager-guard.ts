import { keyboard } from './keyboard.svelte';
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

/** What the sideways check needs to know about one element (kept apart from the DOM so it can be tested). */
export interface ScrollBox {
  overflowX: string;
  overflowY: string;
  scrollWidth: number;
  clientWidth: number;
  scrollHeight: number;
  clientHeight: number;
  /** A page scroller (`data-page-scroller`): it scrolls up and down, whatever its overflow-x computes to. */
  pageScroller: boolean;
  /** The author asked for sideways scrolling (`overflow-x-auto`, `data-scroll-x`). */
  explicitX: boolean;
}

const scrollable = (overflow: string) => overflow === 'auto' || overflow === 'scroll';

/** Sideways overflow below this many px is incidental (a border, a rounding), not content to scroll. */
const INCIDENTAL_X_PX = 4;

/**
 * Whether this element scrolls sideways on its own. Setting `overflow-y: auto` makes the browser
 * compute `overflow-x: auto` too, so a vertical scroller alone does not count: it must meaningfully
 * overflow sideways (a code block or table that scrolls both ways does), and not be a page scroller.
 * An author-asked strip (`explicitX`) counts at any real overflow.
 */
export function isSidewaysScroller(b: ScrollBox): boolean {
  if (b.pageScroller || !scrollable(b.overflowX)) return false;
  return b.scrollWidth - b.clientWidth > (b.explicitX ? 1 : INCIDENTAL_X_PX);
}

const EXPLICIT_X = '[data-scroll-x], .overflow-x-auto, .overflow-x-scroll';

/** Whether `el`, or an ancestor up to `root`, really scrolls sideways (a wide table, a code block). */
export function scrollsSideways(el: Element, root: Element): boolean {
  for (let p: Element | null = el; p && p !== root; p = p.parentElement) {
    const style = getComputedStyle(p);
    if (
      isSidewaysScroller({
        overflowX: style.overflowX,
        overflowY: style.overflowY,
        scrollWidth: p.scrollWidth,
        clientWidth: p.clientWidth,
        scrollHeight: p.scrollHeight,
        clientHeight: p.clientHeight,
        pageScroller: p.hasAttribute('data-page-scroller'),
        explicitX: p.matches(EXPLICIT_X),
      })
    )
      return true;
  }
  return false;
}

/** Fired (bubbling) by a gesture that takes the touch over (a held Task row lifting): the pager lets go. */
export const GESTURE_CLAIMED = 'gestureclaimed';

/** A long-press fired on `from`: the touch is its now, so the Module pager lets go of it. */
export function claimGesture(from: Element | null | undefined): void {
  from?.dispatchEvent(new CustomEvent(GESTURE_CLAIMED, { bubbles: true }));
}

/** Fields where a sideways drag belongs to the text (selection handles, caret). */
const EDITABLE = 'input, textarea, select, [contenteditable]:not([contenteditable="false"])';
/** Whether a touch began on a text field (or inside one): a sideways drag there belongs to the text. */
export function startsOnEditable(target: EventTarget | null): boolean {
  const el = target as Partial<Element> | null;
  return typeof el?.closest === 'function' && el.closest(EDITABLE) !== null;
}

/** A region that opts out of the Module pager (a drag handle, a slider, a map). */
const NO_PAGER = '[data-no-pager]';

/** How an inner swipe surface differs from the Module pager when it asks `pagerBlocked`. */
export interface BlockOptions {
  /** The surface lives inside the open layer (a calendar in a sheet): that layer is not a reason to stay out. */
  inLayer?: boolean;
  /** A `data-no-pager` region inside the surface is the surface's own strip or bar, not a rival. */
  ownNoPager?: boolean;
}

/**
 * Whether a touch that began on `target` must not start a Module drag: a text field has the focus
 * or the keyboard is up, something modal is open, or the touch is on content that scrolls sideways
 * on its own or opts out with `data-no-pager`. `root` bounds the search for such a scroller. The
 * swipe surfaces inside a page (`lib/swipe-surface.ts`) ask the same question with `options`.
 */
export function pagerBlocked(
  target: EventTarget | null,
  root: Element,
  options: BlockOptions = {},
): boolean {
  if (keyboard.open || (!options.inLayer && modalOpen())) return true;
  const focus = document.activeElement;
  if (focus && focus !== document.body && focus.matches(EDITABLE)) return true;
  if (startsOnEditable(target)) return true;
  if (!(target instanceof Element)) return false;
  const optedOut = target.closest(NO_PAGER);
  if (optedOut && !(options.ownNoPager && root.contains(optedOut))) return true;
  return scrollsSideways(target, root);
}
