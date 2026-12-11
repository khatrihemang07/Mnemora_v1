import {
  AXIS_LOCK_PX,
  type SheetSnap,
  SNAP_PART_FRACTION,
  sheetShouldClose,
  snapTarget,
} from '../swipe';
import { cssPx } from './css-px';

/** What a pull on a sheet must leave alone: fields and editors keep their own touch behaviour. */
const OWN_TOUCH =
  'input, textarea, select, [contenteditable="true"], .cm-editor, [data-no-sheet-swipe]';
/** A tap on a button must stay a tap: a pull that starts on one (even in the top strip) swallows the click once the finger drifts a few pixels. */
const TAPPABLE = 'button, a[href], [role="button"]';
/** The strip at the top of a sheet that always pulls it down, whatever is scrolled. */
const GRIP_PX = 32;
/** How long the sheet takes to leave or come back after a release. */
const SETTLE_MS = 160;

export interface SheetSwipeOptions {
  /** Asked before the sheet closes (a pull, a flick); false keeps it open and it settles back. */
  mayClose?: () => boolean | Promise<boolean>;
  onclose: () => void;
  reduceMotion: () => boolean;
  /**
   * Two heights (part, full) instead of one: a pull up from part opens it fully, a pull down from
   * full goes back to part, and only a pull down from part closes. `lift` is the space the
   * on-screen keyboard takes at the bottom.
   */
  snap?: {
    state: () => SheetSnap;
    set: (to: SheetSnap) => void;
    lift: () => number;
    /** True while the host keeps the sheet full: it cannot be pulled at all. */
    locked?: () => boolean;
  };
}

/**
 * Lets a bottom sheet be pulled with a finger. A pull starts on the top strip, or anywhere on the
 * sheet (not on a field, not on a button) while it is scrolled to its top. The sheet follows the
 * finger (transform to close, height to resize); letting go closes it, snaps or settles back.
 * Touch events, not pointer events, because the move must be cancellable to stop the page behind
 * from scrolling. Returns the cleanup.
 */
export function sheetSwipe(panel: HTMLElement, o: SheetSwipeOptions): () => void {
  let startY = 0;
  let startAt = 0;
  let pulling = false;
  let decided = false;
  /** The height the panel had when the pull began, and the two snap heights, in px. */
  let startH = 0;
  let partH = 0;
  let fullH = 0;

  const offset = (px: number) => {
    panel.style.transform = px > 0 ? `translateY(${px}px)` : '';
  };
  const ms = () => (o.reduceMotion() ? 0 : SETTLE_MS);
  const settle = (to: string, then?: () => void) => {
    const t = ms();
    panel.style.transition = `transform ${t}ms ease-out`;
    panel.style.transform = to;
    const done = () => {
      panel.style.transition = '';
      then?.();
    };
    if (t === 0) done();
    else setTimeout(done, t);
  };
  // The heights the sheet's own style gave it; put back after a pull, since the framework only
  // writes them again when the snap changes.
  let savedHeight = '';
  let savedMax = '';
  const clearHeight = () => {
    panel.style.transition = '';
    panel.style.height = savedHeight;
    panel.style.maxHeight = savedMax;
  };
  /** Animates the height to `px`, then hands over to the CSS height of `to` (same size, no jump). */
  const settleHeight = (px: number, to: SheetSnap) => {
    const t = ms();
    panel.style.transition = `height ${t}ms ease-out`;
    panel.style.height = `${px}px`;
    const done = () => {
      clearHeight();
      o.snap?.set(to);
    };
    if (t === 0) done();
    else setTimeout(done, t);
  };

  function onstart(e: TouchEvent) {
    const t = e.touches[0];
    if (!t || e.touches.length !== 1) return;
    const target = e.target as Element;
    const rect = panel.getBoundingClientRect();
    const inGrip = t.clientY - rect.top <= GRIP_PX;
    startY = t.clientY;
    startAt = performance.now();
    decided = false;
    startH = rect.height;
    savedHeight = panel.style.height;
    savedMax = panel.style.maxHeight;
    if (o.snap) {
      fullH = cssPx(`calc(100dvh - env(safe-area-inset-top) - ${o.snap.lift()}px)`, panel);
      partH = Math.min(fullH, window.innerHeight * SNAP_PART_FRACTION);
    }
    // At part height a snapping sheet is pulled from anywhere that is not a field (up expands it).
    const atPart = o.snap?.state() === 'part';
    pulling =
      !o.snap?.locked?.() &&
      !target.closest(TAPPABLE) &&
      (inGrip || ((atPart || panel.scrollTop <= 0) && !target.closest(OWN_TOUCH)));
  }

  function onmove(e: TouchEvent) {
    const t = e.touches[0];
    if (!t || !pulling) return;
    const dy = t.clientY - startY;
    const from = o.snap?.state();
    if (!decided) {
      if (Math.abs(dy) < AXIS_LOCK_PX) return;
      decided = true;
      // Down needs the content at its top; up scrolls the content unless the sheet can still grow.
      const growable = from === 'part';
      if (
        o.snap
          ? (dy < 0 && !growable) || (dy > 0 && panel.scrollTop > 0)
          : dy < 0 || panel.scrollTop > 0
      ) {
        pulling = false;
        return;
      }
      if (o.snap) {
        panel.style.transition = 'none';
        panel.style.maxHeight = 'none';
      }
    }
    if (e.cancelable) e.preventDefault();
    if (!o.snap) return offset(Math.max(0, dy));
    if (from === 'part' && dy > 0) {
      panel.style.height = `${startH}px`;
      offset(dy);
    } else {
      // Up from part grows the sheet, down from full shrinks it, both between the two heights.
      offset(0);
      panel.style.height = `${Math.min(fullH, Math.max(partH, startH - dy))}px`;
    }
  }

  async function close() {
    const may = await (o.mayClose?.() ?? true);
    if (!may) {
      clearHeight();
      return settle('');
    }
    settle('translateY(100%)', o.onclose);
  }

  function onend(e: TouchEvent) {
    if (!pulling || !decided) {
      pulling = false;
      return;
    }
    pulling = false;
    const dy = (e.changedTouches[0]?.clientY ?? startY) - startY;
    const elapsed = Math.max(1, performance.now() - startAt);
    if (!o.snap) {
      if (sheetShouldClose(dy, elapsed)) void close();
      else settle('');
      return;
    }
    const to = snapTarget({
      from: o.snap.state(),
      dy,
      velocity: dy / elapsed,
      viewportH: window.innerHeight,
    });
    if (to === 'close') return void close();
    offset(0);
    settleHeight(to === 'full' ? fullH : partH, to);
  }

  panel.addEventListener('touchstart', onstart, { passive: true });
  panel.addEventListener('touchmove', onmove, { passive: false });
  panel.addEventListener('touchend', onend, { passive: true });
  panel.addEventListener('touchcancel', onend, { passive: true });
  return () => {
    panel.removeEventListener('touchstart', onstart);
    panel.removeEventListener('touchmove', onmove);
    panel.removeEventListener('touchend', onend);
    panel.removeEventListener('touchcancel', onend);
  };
}
