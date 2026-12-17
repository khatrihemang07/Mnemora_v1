/**
 * How far a scroller must move to bring a box fully into view with the least movement (what
 * `scrollIntoView({ block: 'nearest' })` does), or 0 when it is in view already. A box taller than
 * the view lines up its top.
 */
export function nearestDelta(
  box: { top: number; bottom: number },
  view: { top: number; bottom: number },
): number {
  if (box.top < view.top) return box.top - view.top;
  if (box.bottom > view.bottom) return Math.min(box.bottom - view.bottom, box.top - view.top);
  return 0;
}

/**
 * Scrolls the nearest scrolling ancestor of `el` so `el` is in view. Unlike `scrollIntoView` it
 * leaves the shell's `overflow: hidden` wrappers alone (they shift the whole window).
 */
export function revealInScroller(el: HTMLElement): void {
  for (let node = el.parentElement; node; node = node.parentElement) {
    const overflow = getComputedStyle(node).overflowY;
    if ((overflow === 'auto' || overflow === 'scroll') && node.scrollHeight > node.clientHeight) {
      node.scrollTop += nearestDelta(el.getBoundingClientRect(), node.getBoundingClientRect());
      return;
    }
  }
}
