import {
  beganDeep,
  fullPosition,
  type OpenHeight,
  openingHeight,
  scrimOpacity,
  settleDecision,
  shouldFollowMarker,
  shouldStopAtMarker,
} from './sheet-motion';

/**
 * The phone Sheet's movement, ported from the approved Task sheet prototype
 * (docs/design/task-sheet-prototype.html), which passed six rounds of real-phone QA. One overlay is
 * one native scroll container. Its content, with scrollTop on the left:
 *
 *   0 .. H      transparent spacer (100% of the viewport); position 0 is "closed"
 *   openH       1px marker, `scroll-snap-stop: always`: the opening height
 *   H - cap     the sheet's top at full (it scrolls on when taller than the screen)
 *   max         the end of the sheet, so it never rises past its content
 *
 * `v` below is the position in floorless units: 0 closed, `openH` at the opening height.
 */

export interface SheetParts {
  ov: HTMLElement;
  spacer: HTMLElement;
  marker: HTMLElement;
  sheet: HTMLElement;
  scrim: HTMLElement;
  cap: HTMLElement;
}

export interface SheetScrollerOptions {
  openHeight: () => OpenHeight;
  /** The on-screen keyboard's height in px: the sheet pads its bottom by it, so the opening height is above it. */
  kb: () => number;
  reduceMotion: () => boolean;
  /** A pull, a fling or a tap asks to close; the host gates it, then calls `animateOut`. */
  onrequestclose: () => void;
}

export interface SheetScroller {
  /** Measures again (content, fonts, keyboard); `move` follows the opening marker if the sheet rests on it. */
  remeasure: (move: boolean) => void;
  /** Pins the sheet at full (no spacer, no pull) or lets it go back to the opening height. */
  pin: (on: boolean) => void;
  /** Slides the sheet out: scrolls to 0 and resolves when it is gone. */
  animateOut: () => Promise<void>;
  /** A close was refused: back to the opening height if the sheet was pulled below it. */
  springBack: () => void;
  destroy: () => void;
}

/** Drags with a mouse (a narrow desktop window) scroll too; below this many px a press is a click. */
const MOUSE_DRAG_PX = 5;
/** What a mouse flick coasts for, in ms of its release speed. */
const MOUSE_COAST_MS = 220;
const MOUSE_FLICK_PX_PER_MS = 0.15;
/** Without `scrollend` a scroll is taken as finished after this long. */
/** The compact bar shows once the sheet's top is above this share of the cap's height. */
const CAP_SHOW_FRACTION = 0.5;
const SETTLE_FALLBACK_MS = 160;
/** How long the opening animation is given before the sheet counts as open. */
const OPENING_MS = 700;
const OPENING_REDUCED_MS = 30;
const SCROLLEND_WAIT_MS = 450;
/** A field or editor keeps its own mouse behaviour (selection) instead of dragging the sheet. */
const OWN_MOUSE =
  'input, textarea, select, [contenteditable="true"], .cm-editor, [data-no-sheet-swipe]';

export function createSheetScroller(p: SheetParts, o: SheetScrollerOptions): SheetScroller {
  const { ov, spacer, marker, sheet, scrim, cap } = p;
  const hasScrollEnd = 'onscrollend' in window;
  let alive = true;
  let floor = 0;
  let openH = 0;
  let opening = true;
  let closing = false;
  let pinned = false;
  let touching = false;
  /** A scroll is in flight: set by a scroll event, cleared by `scrollend` or the fallback timer. */
  let scrolling = false;
  let deep = false;
  let settleTimer = 0;
  let raf = 0;

  const smooth = (): ScrollBehavior => (o.reduceMotion() ? 'auto' : 'smooth');
  const v = () => ov.scrollTop + floor;
  const to = (pos: number, behavior: ScrollBehavior = smooth()) =>
    ov.scrollTo({ top: pos - floor, behavior });

  // The floor: while a gesture starts deeper than the opening height, the spacer shrinks by the
  // opening height (and scrollTop with it, in the same frame), so scrollTop 0 IS the opening
  // height. A fling from the content then stops there natively, on the compositor, with no
  // overshoot. A new touch at the opening height lifts the floor, so a fresh pull can close.
  function setFloor(on: boolean) {
    const f = on ? openH : 0;
    if (f === floor) return;
    const pos = v();
    floor = f;
    spacer.style.height = f ? `calc(100% - ${f}px)` : '';
    marker.style.top = `${openH - f}px`;
    ov.scrollTop = pos - f;
  }

  const capHeight = () => cap.offsetHeight;
  const fullAt = () => fullPosition(ov.clientHeight, sheet.offsetHeight, capHeight());

  // Measuring never writes scrollTop (a write would kill a fling's momentum): the floor, if up, keeps
  // its value (v stays right) and only the marker moves. The sheet follows its marker only at rest.
  function remeasure(move: boolean) {
    if (!alive) return;
    const capH = capHeight();
    cap.style.marginBottom = `${-capH}px`;
    sheet.style.scrollMarginTop = `${capH}px`;
    sheet.style.setProperty('--cap-h', `${capH}px`);
    const kb = o.kb();
    const old = openH;
    openH =
      openingHeight(o.openHeight(), ov.clientHeight - kb, Math.max(1, sheet.offsetHeight - kb)) +
      kb;
    marker.style.top = `${openH - floor}px`;
    if (
      shouldFollowMarker({
        move,
        opening,
        closing,
        pinned,
        touching,
        scrolling,
        v: v(),
        oldOpenH: old,
      })
    )
      to(openH);
  }

  function frame() {
    scrim.style.opacity = String(pinned ? 1 : scrimOpacity(v(), openH));
    // The compact bar shows once the sheet's top has scrolled under the top edge.
    // It fades in once the sheet has risen past its resting top at full (`capH`), before the header can reach the status bar.
    const shown =
      !pinned && sheet.getBoundingClientRect().top <= capHeight() * CAP_SHOW_FRACTION + 0.5;
    cap.style.opacity = shown ? '1' : '0';
    cap.style.pointerEvents = shown ? 'auto' : 'none';
    cap.toggleAttribute('inert', !shown);
  }

  function settle() {
    if (!alive || closing || pinned) return;
    const pos = v();
    if (opening) {
      if (Math.abs(pos - openH) < 3) opening = false;
      return;
    }
    const what = settleDecision({ v: pos, openH, full: fullAt(), deep, touching });
    if (what === 'close') o.onrequestclose();
    else if (what === 'open') to(openH);
    else if (what === 'full') to(fullAt());
  }

  // `deep`: this gesture began below the opening marker (in the content or at full). It lasts until
  // the next touch, so leftover momentum after the detent can never turn into a close.
  function begin() {
    touching = true;
    deep = beganDeep(v(), openH);
    setFloor(deep);
  }
  const end = () => {
    touching = false;
    // A finger held still and then lifted ends no scroll: settle here (or when the timer says so).
    if (!hasScrollEnd) restartSettleTimer();
    else if (!scrolling) settle();
  };
  function restartSettleTimer() {
    clearTimeout(settleTimer);
    settleTimer = window.setTimeout(() => {
      scrolling = false;
      settle();
    }, SETTLE_FALLBACK_MS);
  }
  function onscrollend() {
    scrolling = false;
    settle();
  }
  function ontouchstart(e: TouchEvent) {
    if (e.touches.length !== 1 || opening || closing || pinned) return;
    begin();
  }

  // Fallback only (the floor normally makes this impossible): end the fling and pin to the marker.
  function stopAtMarker() {
    ov.style.overflowY = 'hidden';
    to(openH, 'instant');
    requestAnimationFrame(() => {
      ov.style.overflowY = '';
      to(openH, 'instant');
    });
  }
  function onscroll() {
    if (shouldStopAtMarker({ deep, touching, opening, closing, v: v(), openH })) stopAtMarker();
    if (!raf)
      raf = requestAnimationFrame(() => {
        raf = 0;
        frame();
      });
    scrolling = true;
    if (!hasScrollEnd) restartSettleTimer();
  }

  // A mouse drag scrolls the sheet too (touch and wheel are native).
  let drag: { y: number; top: number; moved: boolean; v: number; ly: number; lt: number } | null =
    null;
  let noClick = false;
  function onpointerdown(e: PointerEvent) {
    if (e.pointerType !== 'mouse' || e.button || pinned || closing) return;
    if (e.target instanceof Element && e.target.closest(OWN_MOUSE)) return;
    setFloor(false);
    touching = true;
    deep = beganDeep(ov.scrollTop, openH);
    drag = {
      y: e.clientY,
      top: ov.scrollTop,
      moved: false,
      v: 0,
      ly: e.clientY,
      lt: performance.now(),
    };
  }
  function onpointermove(e: PointerEvent) {
    if (!drag) return;
    const dy = e.clientY - drag.y;
    if (!drag.moved && Math.abs(dy) > MOUSE_DRAG_PX) {
      drag.moved = true;
      ov.style.scrollSnapType = 'none';
      document.body.style.userSelect = 'none';
    }
    if (!drag.moved) return;
    ov.scrollTop = drag.top - dy;
    const now = performance.now();
    const dt = now - drag.lt;
    if (dt > 0) {
      drag.v = (e.clientY - drag.ly) / dt;
      drag.ly = e.clientY;
      drag.lt = now;
    }
  }
  function onpointerup() {
    if (!drag) return;
    const d = drag;
    drag = null;
    touching = false;
    if (!d.moved || closing) return;
    noClick = true;
    setTimeout(() => {
      noClick = false;
    }, 60);
    ov.style.scrollSnapType = '';
    document.body.style.userSelect = '';
    const t = ov.scrollTop;
    let target = t;
    if (Math.abs(d.v) > MOUSE_FLICK_PX_PER_MS) {
      target = t - d.v * MOUSE_COAST_MS;
      // A flick stops at the opening height, from either side.
      if (d.v > 0 && t > openH + 2) target = Math.max(target, openH);
      if (d.v < 0 && t < openH - 2) target = Math.min(target, openH);
    }
    ov.scrollTo({ top: Math.max(0, Math.min(target, ov.scrollHeight)), behavior: smooth() });
  }
  const onclickcapture = (e: MouseEvent) => {
    if (!noClick) return;
    e.stopPropagation();
    e.preventDefault();
  };

  const ro = new ResizeObserver(() => remeasure(true));
  ro.observe(ov);
  ro.observe(sheet);

  ov.addEventListener('touchstart', ontouchstart, { passive: true });
  ov.addEventListener('touchend', end, { passive: true });
  ov.addEventListener('touchcancel', end, { passive: true });
  ov.addEventListener('scroll', onscroll, { passive: true });
  if (hasScrollEnd) ov.addEventListener('scrollend', onscrollend);
  ov.addEventListener('pointerdown', onpointerdown);
  ov.addEventListener('click', onclickcapture, true);
  window.addEventListener('pointermove', onpointermove);
  window.addEventListener('pointerup', onpointerup);

  remeasure(false);
  ov.scrollTop = 0;
  const openingTimers: number[] = [];
  const openingFrame = requestAnimationFrame(() => {
    if (!alive || pinned || closing) return;
    to(openH);
    openingTimers.push(
      window.setTimeout(
        () => {
          opening = false;
          // The height may have been re-measured while opening: land exactly on the marker.
          if (!pinned && !closing && Math.abs(v() - openH) > 3) to(openH);
          frame();
        },
        o.reduceMotion() ? OPENING_REDUCED_MS : OPENING_MS,
      ),
    );
  });

  function pin(on: boolean) {
    // A close in flight is never overridden (Save in the Edit view un-pins while the sheet slides out).
    if (!alive || closing || on === pinned) return;
    pinned = on;
    setFloor(false);
    spacer.hidden = on;
    marker.hidden = on;
    // The overlay's `data-pinned:` class turns scroll snapping off.
    ov.toggleAttribute('data-pinned', on);
    if (on) {
      ov.scrollTop = 0;
      return frame();
    }
    // The spacer is back: start at full and glide down to the opening height.
    remeasure(false);
    ov.scrollTop = ov.clientHeight - capHeight();
    to(openH);
    frame();
  }

  async function animateOut() {
    closing = true;
    setFloor(false);
    if (pinned || ov.scrollTop <= 1) return;
    ov.scrollTo({ top: 0, behavior: smooth() });
    if (o.reduceMotion()) return;
    await new Promise<void>((resolve) => {
      let done = false;
      const finish = () => {
        if (done) return;
        done = true;
        resolve();
      };
      ov.addEventListener('scrollend', finish, { once: true });
      setTimeout(finish, SCROLLEND_WAIT_MS);
    });
  }

  function springBack() {
    if (alive && !closing && !pinned && v() < openH - 1) to(openH);
  }

  function destroy() {
    if (!alive) return;
    alive = false;
    ro.disconnect();
    cancelAnimationFrame(openingFrame);
    cancelAnimationFrame(raf);
    clearTimeout(settleTimer);
    for (const t of openingTimers) clearTimeout(t);
    window.removeEventListener('pointermove', onpointermove);
    window.removeEventListener('pointerup', onpointerup);
    document.body.style.userSelect = '';
  }

  return { remeasure, pin, animateOut, springBack, destroy };
}
