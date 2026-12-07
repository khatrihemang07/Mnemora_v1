/** Where a Module's scroll position is kept (the shell supplies it). */
export interface PageScrollStore {
  get: (moduleId: string, key: string) => number | null;
  set: (moduleId: string, key: string, top: number) => void;
}

const SCROLLER = '[data-page-scroller]';
/** A restore is retried each frame this many times while the content is still arriving. */
const RESTORE_FRAMES = 30;

/** One scroller being put back: `step` runs each frame until it says `done` or `abandoned`. */
export type RestoreStep = () => 'again' | 'done' | 'abandoned';

/**
 * Puts `el` back at `want`, retrying while its content is still arriving. It steps aside the moment
 * the scroll position is not the one it left: the page landing itself (Journal on Today, a reveal)
 * always wins over a restore.
 */
export function createRestore(
  el: { scrollTop: number; isConnected: boolean },
  want: number,
  frames: number,
): RestoreStep {
  let tries = 0;
  /** Where the last write left the scroller (the browser clamps it to the content). */
  let left: number | null = null;
  return () => {
    if (!el.isConnected) return 'abandoned';
    if (left !== null && Math.abs(el.scrollTop - left) >= 1) return 'abandoned';
    el.scrollTop = want;
    left = el.scrollTop;
    tries++;
    return Math.abs(left - want) < 2 || tries >= frames ? 'done' : 'again';
  };
}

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
    const attempt = createRestore(el, want, RESTORE_FRAMES);
    restoring++;
    const step = () => {
      const result = touched !== mine ? 'abandoned' : attempt();
      if (result === 'again') {
        frame = requestAnimationFrame(step);
        return;
      }
      // The scroll event the last write causes arrives after the frame.
      frame = requestAnimationFrame(() => restoring--);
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
