/** Events after which no pointer is held, though the browser may not have said so with a pointerup. */
const RESET = ['blur', 'contextmenu'] as const;
/** The options form: it also removes cleanly in test runtimes that mishandle a bare `true`. */
const CAPTURE = { capture: true };
const ENDS = ['pointerup', 'pointercancel', ...RESET] as const;

/**
 * How many fingers or pens are down right now, from capture-phase listeners. A mouse is not counted:
 * it cannot rest on the screen the way a long-press finger does, and a right-click gives no pointerup
 * on a Mac, which would leave the count stuck. The count is also zeroed when the window loses focus
 * or a context menu opens, for the same reason.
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
  for (const type of RESET) add(type, () => (down = 0));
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
