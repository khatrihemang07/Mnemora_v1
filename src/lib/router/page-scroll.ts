/** Where a Module's scroll position is kept (the shell supplies it). */
export interface PageScrollStore {
  get: (moduleId: string, key: string) => number | null;
  set: (moduleId: string, key: string, top: number) => void;
}

const SCROLLER = '[data-page-scroller]';
/** A restore is retried each frame this many times while the content is still arriving. */
const RESTORE_FRAMES = 30;

/**
 * Records the scroll position of every `[data-page-scroller="<key>"]` inside `host`, and puts a
 * scroller back to its saved position when it appears or when its key changes (Todo's view). A
 * key with nothing saved starts at the top once it has changed. Returns the cleanup.
 */
export function watchScrollers(
  host: HTMLElement,
  moduleId: string,
  store: PageScrollStore,
): () => void {
  const seen = new WeakMap<Element, string>();
  let restoring = 0;
  /** Bumped when the person touches the page: a restore still waiting for content gives up. */
  let touched = 0;
  let frame = 0;

  function restore(el: Element, want: number) {
    const mine = touched;
    let tries = 0;
    restoring++;
    const step = () => {
      if (touched !== mine || !el.isConnected) {
        restoring--;
        return;
      }
      el.scrollTop = want;
      tries++;
      if (Math.abs(el.scrollTop - want) < 2 || tries >= RESTORE_FRAMES) {
        // The scroll event this causes arrives after the frame.
        frame = requestAnimationFrame(() => restoring--);
        return;
      }
      frame = requestAnimationFrame(step);
    };
    step();
  }

  function sync() {
    for (const el of host.querySelectorAll(SCROLLER)) {
      const key = el.getAttribute('data-page-scroller');
      if (!key || seen.get(el) === key) continue;
      const first = !seen.has(el);
      seen.set(el, key);
      const want = store.get(moduleId, key);
      if (want !== null) restore(el, want);
      else if (!first) el.scrollTop = 0;
    }
  }

  function onscroll(e: Event) {
    const el = e.target;
    if (restoring > 0 || !(el instanceof Element) || !el.matches(SCROLLER)) return;
    const key = el.getAttribute('data-page-scroller');
    if (key) store.set(moduleId, key, el.scrollTop);
  }
  const ontouch = () => touched++;

  const observer = new MutationObserver(sync);
  observer.observe(host, {
    subtree: true,
    childList: true,
    attributes: true,
    attributeFilter: ['data-page-scroller'],
  });
  host.addEventListener('scroll', onscroll, { capture: true, passive: true });
  host.addEventListener('pointerdown', ontouch, { capture: true, passive: true });
  host.addEventListener('wheel', ontouch, { capture: true, passive: true });
  sync();

  return () => {
    observer.disconnect();
    cancelAnimationFrame(frame);
    host.removeEventListener('scroll', onscroll, { capture: true });
    host.removeEventListener('pointerdown', ontouch, { capture: true });
    host.removeEventListener('wheel', ontouch, { capture: true });
  };
}
