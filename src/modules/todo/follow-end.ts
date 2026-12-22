/** How long a new Comment's files have to arrive and grow it. */
const FOLLOW_MS = 1000;
/** The person's own way of moving the list: any of them ends the following. */
const OWN_SCROLL = ['wheel', 'touchstart', 'pointerdown', 'keydown'] as const;

/**
 * Keeps `scroller` at its end while `row`, the last thing in it, grows (also once now). It lets go
 * after `FOLLOW_MS`, or as soon as the person scrolls; the returned function lets go at once.
 */
export function followEnd(
  scroller: EventTarget & { scrollHeight: number; scrollTo: (to: ScrollToOptions) => void },
  row: Element,
  behavior: ScrollBehavior,
): () => void {
  const watch = new ResizeObserver(() =>
    scroller.scrollTo({ top: scroller.scrollHeight, behavior }),
  );
  const stop = () => {
    clearTimeout(timer);
    watch.disconnect();
    for (const name of OWN_SCROLL) scroller.removeEventListener(name, stop);
  };
  for (const name of OWN_SCROLL) scroller.addEventListener(name, stop, { passive: true });
  const timer = setTimeout(stop, FOLLOW_MS);
  watch.observe(row);
  return stop;
}
