/**
 * Capture-phase listener options, so a handler that stops propagation cannot hide a press from us.
 * The object form, because Node's `EventTarget` (the test runtime) does not remove a listener that
 * was added with a bare `true`; browsers treat both alike.
 */
const CAPTURE = { capture: true };
/** The events that end a wait in `afterRelease`: the release, its cancel, or losing the window. */
const ENDS = ['pointerup', 'pointercancel', 'blur'] as const;

/**
 * How many fingers or pens are down right now, from capture-phase listeners. A mouse is not counted:
 * it cannot rest on the screen the way a long-press finger does, and a Mac right-click gives no
 * pointerup, which would leave the count stuck. A blur of the window itself (not of an element: capture
 * also sees those, and a menu taking focus is one) zeroes it, as a press can end while
 * the window is not looking. `contextmenu` is deliberately not a reset: a long-press on Android
 * fires it while the finger is still down.
 */
let down = 0;

if (typeof window !== 'undefined') {
  const add = (type: string, fn: (e: Event) => void) => window.addEventListener(type, fn, CAPTURE);
  const touchLike = (e: Event) => {
    const type = (e as PointerEvent).pointerType;
    return type === 'touch' || type === 'pen';
  };
  add('pointerdown', (e) => {
    if (touchLike(e)) down++;
  });
  const up = (e: Event) => {
    if (touchLike(e)) down = Math.max(0, down - 1);
  };
  add('pointerup', up);
  add('pointercancel', up);
  add('blur', (e) => {
    if (e.target === window) down = 0;
  });
}

/** Whether a pointer is held down at this moment. */
export const pointerHeld = (): boolean => down > 0;

/**
 * Runs `fn` once nothing is held down any more (plus a beat, so the release's own click has passed),
 * or at once when nothing is. A menu opened by a long-press uses it to ignore the finger that is
 * still resting on the screen. Returns a cancel function.
 */
export function afterRelease(fn: () => void, beatMs = 120): () => void {
  if (!pointerHeld()) {
    fn();
    return () => {};
  }
  let timer: ReturnType<typeof setTimeout> | undefined;
  const release = () => {
    if (pointerHeld()) return;
    for (const type of ENDS) window.removeEventListener(type, release, CAPTURE);
    timer = setTimeout(fn, beatMs);
  };
  // Our listeners are added after the tracker's own, so `down` is already updated when they run.
  for (const type of ENDS) window.addEventListener(type, release, CAPTURE);
  return () => {
    for (const type of ENDS) window.removeEventListener(type, release, CAPTURE);
    clearTimeout(timer);
  };
}
