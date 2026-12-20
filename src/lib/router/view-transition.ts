import { tick } from 'svelte';

type VTDocument = Document & {
  startViewTransition?: (update: () => Promise<void>) => {
    finished: Promise<void>;
    ready?: Promise<void>;
    updateCallbackDone?: Promise<void>;
  };
};

const reducedMotion = () =>
  document.documentElement.dataset.reduceMotion === 'true' ||
  window.matchMedia('(prefers-reduced-motion: reduce)').matches;

/**
 * Runs a route change inside a View Transition (N14-B fade, styled in app.css) when the
 * browser supports it and motion is allowed; otherwise just runs it and the keyframe fade on
 * the route container plays. `data-view-transition` on <html> turns that keyframe fade off
 * for the duration, so the page never fades twice.
 */
export async function withViewTransition<T>(update: () => Promise<T>): Promise<T> {
  const doc = document as VTDocument;
  if (!doc.startViewTransition || reducedMotion()) return update();
  const root = document.documentElement;
  // The newest transition owns the marker: an older one ending must not clear it under the new one.
  const turn = ++latestTurn;
  root.dataset.viewTransition = '';
  let result!: T;
  let updated: Promise<void> = Promise.resolve();
  const transition = doc.startViewTransition(() => {
    updated = (async () => {
      result = await update();
      await tick(); // the new route must be in the DOM before the browser snapshots it
    })();
    return updated;
  });
  // The browser rejects these too when it drops a transition; `finished` below is the one we act on.
  transition.ready?.catch(() => {});
  transition.updateCallbackDone?.catch(() => {});
  try {
    await transition.finished;
  } catch (error) {
    // A newer navigation superseded this one, or the browser timed it out. The route change itself
    // still runs (or ran): wait for it, and let a real failure of it reach the caller.
    if (!isDropped(error)) throw error;
    await updated;
  } finally {
    if (turn === latestTurn) delete root.dataset.viewTransition;
  }
  return result;
}

let latestTurn = 0;

/** The browser dropped the transition: replaced by a newer one (AbortError) or too slow (TimeoutError). */
function isDropped(error: unknown): boolean {
  return (
    error instanceof DOMException && (error.name === 'AbortError' || error.name === 'TimeoutError')
  );
}
