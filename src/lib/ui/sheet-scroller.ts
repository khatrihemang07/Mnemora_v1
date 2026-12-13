import {
  applyDrag,
  createVelocity,
  type DragGeometry,
  decay,
  releaseTarget,
  type Stop,
  settleMs,
  sheetOpacity,
  slideAt,
  stopHeight,
} from './sheet-drag';
import { type OpenHeight, openingHeight, scrimOpacity } from './sheet-motion';

/**
 * The phone Sheet's movement (rules in sheet-drag.ts and sheet-motion.ts; ADR 0024). The finger moves
 * the sheet itself: `v` is how much of the panel shows (0 closed, `openH` at the opening height, `full`
 * at full), and past full the same drag scrolls the content inside the panel. The panel is a fixed-height
 * box translated down by `full - v`; its content scrolls by `panel.scrollTop`. Touches that start
 * horizontal (a chip strip) are left to the browser.
 */

export interface SheetParts {
  ov: HTMLElement;
  /** The box that moves; it scrolls its content past full. */
  panel: HTMLElement;
  /** The content, at its natural height. */
  inner: HTMLElement;
  scrim: HTMLElement;
  cap: HTMLElement;
}

export interface SheetScrollerOptions {
  openHeight: () => OpenHeight;
  /** The on-screen keyboard's height in px: the sheet sits above it. */
  kb: () => number;
  reduceMotion: () => boolean;
  /** Full is the whole screen (under the status bar) even when the content is shorter. */
  stretch: () => boolean;
  /** A pull, a fling or a tap asks to close; the host gates it, then calls `animateOut`. */
  onrequestclose: () => void;
}

export interface SheetScroller {
  /** Measures again (content, fonts, keyboard); `move` follows the opening height if the sheet rests on it. */
  remeasure: (move: boolean) => void;
  /** Pins the sheet at full (no drag; the panel scrolls natively) or lets it go back to the opening height. */
  pin: (on: boolean) => void;
  /** Slides the sheet out and resolves when it is gone. */
  animateOut: () => Promise<void>;
  /** A close was refused: back to the opening height if the sheet was pulled below it. */
  springBack: () => void;
  destroy: () => void;
}

/** A vertical move beyond this many px decides the gesture. */
const SLOP_PX = 4;
/** A mouse press that moved less than this is a click. */
const MOUSE_DRAG_PX = 5;
/** How long a wheel pause is taken as the end of a wheel gesture. */
const WHEEL_END_MS = 140;
/** A field or editor keeps its own mouse behaviour (selection) instead of dragging the sheet. */
const OWN_POINTER =
  'input, textarea, select, [contenteditable="true"], .cm-editor, [data-no-sheet-swipe]';

export function createSheetScroller(p: SheetParts, o: SheetScrollerOptions): SheetScroller {
  const { ov, panel, inner, scrim, cap } = p;
  let alive = true;
  let pinned = false;
  let closing = false;
  let v = 0;
  let scroll = 0;
  let g: DragGeometry = { openH: 0, full: 0, maxScroll: 0 };
  let avail = 0;
  let anim = 0;
  /** Where the sheet rests, so a change of content or keyboard carries it along (null: between stops). */
  let restAt: 'open' | 'full' | null = null;
  let animDone: (() => void) | null = null;

  // Exact, not the rounded offsetHeight / clientHeight: at full the panel's top must land on the same
  // device pixel as its pinned bars, or what scrolls under them shows in the join.
  const capHeight = () => cap.getBoundingClientRect().height;

  /** Draws the sheet at `v` / `scroll`: the panel's translate and opacity, the scrim, the footer drop, the compact bar. */
  function draw() {
    const solid = pinned || v >= g.openH;
    panel.style.transform = pinned ? '' : `translate3d(0, ${g.full - v}px, 0)`;
    panel.style.opacity = solid ? '' : String(sheetOpacity(v, g.openH));
    ov.style.setProperty('--sheet-fade', panel.style.opacity || '1');
    ov.style.setProperty('--sheet-drop', `${pinned ? 0 : Math.max(0, g.openH - v)}px`);
    scrim.style.opacity = String(pinned ? 1 : scrimOpacity(v, g.openH));
    // Written only when it differs: a write, even of the same offset, cuts a smooth `scrollTo` short.
    if (!pinned && panel.scrollTop !== scroll) panel.scrollTop = scroll;
    const top = avail - (pinned ? g.full : v);
    const shown = !pinned && top <= capHeight() + 0.5;
    cap.style.opacity = shown ? '1' : '0';
    cap.style.pointerEvents = shown ? 'auto' : 'none';
    cap.toggleAttribute('inert', !shown);
  }

  function markRest() {
    restAt = Math.abs(v - g.openH) < 2 ? 'open' : Math.abs(v - g.full) < 2 ? 'full' : null;
  }

  function stopAnim() {
    restAt = null;
    cancelAnimationFrame(anim);
    anim = 0;
    const done = animDone;
    animDone = null;
    done?.();
  }

  /** Eases `v` to `stop`; resolves when it arrives (or is cut short by a touch). */
  function animateTo(stop: Stop): Promise<void> {
    stopAnim();
    const from = v;
    const target = stopHeight(stop, g);
    const ms = o.reduceMotion() ? 0 : settleMs(target - from);
    if (ms === 0 || from === target) {
      v = target;
      draw();
      markRest();
      return Promise.resolve();
    }
    return new Promise<void>((resolve) => {
      animDone = resolve;
      const t0 = performance.now();
      const step = (now: number) => {
        const t = Math.min(1, (now - t0) / ms);
        v = slideAt(from, stop, t, g);
        draw();
        if (t < 1) anim = requestAnimationFrame(step);
        else {
          anim = 0;
          animDone = null;
          markRest();
          resolve();
        }
      };
      anim = requestAnimationFrame(step);
    });
  }

  function measure() {
    // `kb` is the on-screen keyboard: the sheet's bottom padding covers it (the panel stays flush with the
    // screen's bottom), so what shows at the opening height is the opening height above the keyboard plus `kb`.
    const H = ov.getBoundingClientRect().height;
    const kb = o.kb();
    avail = H;
    const capH = capHeight();
    cap.style.marginBottom = `${-capH}px`;
    panel.style.setProperty('--cap-h', `${capH}px`);
    const natural = Math.max(1, inner.offsetHeight);
    const full = o.stretch() ? H - capH : Math.min(H - capH, natural);
    const openH = Math.min(
      full,
      openingHeight(o.openHeight(), H - kb, Math.max(1, natural - kb)) + kb,
    );
    g = { openH, full, maxScroll: Math.max(0, natural - full) };
    panel.style.height = `${pinned ? H - capH : full}px`;
  }

  /** At rest on the opening height (or full) the sheet stays there when the content or keyboard changes. */
  function remeasure(move: boolean) {
    if (!alive) return;
    const oldOpen = g.openH;
    const oldFull = g.full;
    measure();
    if (pinned) {
      v = g.full;
      return draw();
    }
    const moving = !!anim || touching || closing;
    if (move && !moving) {
      if (restAt === 'open' || (restAt === null && Math.abs(v - oldOpen) < 6)) v = g.openH;
      else if (restAt === 'full' || (restAt === null && Math.abs(v - oldFull) < 6)) v = g.full;
    }
    v = Math.min(v, g.full);
    scroll = Math.min(scroll, g.maxScroll);
    draw();
  }

  // --- Touch: the finger moves the sheet --------------------------------------------------------
  let touching = false;
  let lastY = 0;
  let startY = 0;
  let startX = 0;
  let startV = 0;
  let decided: 'v' | 'h' | 'own' | null = null;
  let startTarget: EventTarget | null = null;
  const vel = createVelocity();
  let momentum = 0;

  function begin(y: number, x: number, target: EventTarget | null, touch: boolean) {
    stopAnim();
    cancelAnimationFrame(momentum);
    touching = true;
    startY = lastY = y;
    startX = x;
    startV = v;
    startTarget = target;
    decided =
      touch && target instanceof Element && target.closest('[data-no-sheet-swipe]') ? 'own' : null;
    vel.reset();
    vel.push(y, performance.now());
  }
  function move(y: number, x: number): boolean {
    if (!touching || decided === 'own' || decided === 'h') return false;
    if (!decided) {
      const dy = y - startY;
      const dx = x - startX;
      if (Math.abs(dy) < SLOP_PX && Math.abs(dx) < SLOP_PX) return false;
      if (Math.abs(dx) > Math.abs(dy)) {
        decided = 'h';
        return false;
      }
      // A list inside the sheet that can still scroll that way keeps the gesture (native scroll).
      if (nestedCanScroll(startTarget, dy)) {
        decided = 'own';
        return false;
      }
      decided = 'v';
    }
    ({ v, scroll } = applyDrag({ v, scroll }, y - lastY, g));
    lastY = y;
    vel.push(y, performance.now());
    draw();
    return true;
  }
  function finish() {
    if (!touching) return;
    touching = false;
    if (decided !== 'v') return settleAfterTap();
    const r = releaseTarget({ v, scroll, velocity: vel.speed(), startV }, g);
    if (r.kind === 'momentum') return coast(vel.speed());
    if (r.to === 'closed') {
      // The host gates a close (unsaved text); until it answers the sheet stays where the finger left it.
      o.onrequestclose();
      return;
    }
    void animateTo(r.to);
  }

  /** Whether a scrollable box under the finger can still scroll in the drag's direction (`dy` < 0: finger up). */
  function nestedCanScroll(target: EventTarget | null, dy: number): boolean {
    let el = target instanceof Element ? target : null;
    for (; el && el !== ov; el = el.parentElement) {
      if (!/(auto|scroll)/.test(getComputedStyle(el).overflowY)) continue;
      const room = el.scrollHeight - el.clientHeight;
      if (room <= 1) continue;
      if (dy < 0 ? el.scrollTop < room - 1 : el.scrollTop > 0) return true;
    }
    return false;
  }

  /** A tap or a sideways touch cut a move short (the opening slide): carry on to a resting height, never to closed. */
  function settleAfterTap() {
    const stops = [g.openH, g.full];
    if (anim || stops.some((s) => Math.abs(v - s) < 1) || v >= g.full) return;
    void animateTo(v < g.openH || v - g.openH < g.full - v ? 'open' : 'full');
  }

  /** Content momentum after a flick of a scrolled sheet: it stops at either end of the content. */
  function coast(speed: number) {
    let s = speed;
    let last = performance.now();
    const step = (now: number) => {
      const dt = Math.min(32, now - last);
      last = now;
      s = decay(s, dt);
      const before = scroll;
      scroll = applyDrag({ v: g.full, scroll }, s * dt, g).scroll;
      draw();
      if (Math.abs(s) > 0.02 && scroll !== before) momentum = requestAnimationFrame(step);
    };
    momentum = requestAnimationFrame(step);
  }

  const ontouchstart = (e: TouchEvent) => {
    if (e.touches.length !== 1 || pinned || closing) return;
    const t = e.touches[0];
    if (t) begin(t.clientY, t.clientX, e.target, true);
  };
  const ontouchmove = (e: TouchEvent) => {
    const t = e.touches[0];
    if (!t || e.touches.length !== 1) return;
    if (move(t.clientY, t.clientX) && e.cancelable) e.preventDefault();
  };
  const ontouchend = () => finish();

  // A mouse drag (a narrow desktop window) moves the sheet too; a press that moved is not a click.
  let mouse: { moved: boolean } | null = null;
  let noClick = false;
  function onpointerdown(e: PointerEvent) {
    if (e.pointerType !== 'mouse' || e.button || pinned || closing) return;
    if (e.target instanceof Element && e.target.closest(OWN_POINTER)) return;
    mouse = { moved: false };
    begin(e.clientY, e.clientX, e.target, false);
  }
  function onpointermove(e: PointerEvent) {
    if (!mouse) return;
    if (!mouse.moved && Math.abs(e.clientY - startY) > MOUSE_DRAG_PX) {
      mouse.moved = true;
      document.body.style.userSelect = 'none';
    }
    if (mouse.moved) move(e.clientY, e.clientX);
  }
  function onpointerup() {
    if (!mouse) return;
    const moved = mouse.moved;
    mouse = null;
    document.body.style.userSelect = '';
    if (!moved) return finish();
    noClick = true;
    setTimeout(() => {
      noClick = false;
    }, 60);
    finish();
  }
  const onclickcapture = (e: MouseEvent) => {
    if (!noClick) return;
    e.stopPropagation();
    e.preventDefault();
  };

  // The wheel (a desktop window) scrolls the content, or moves the sheet like a drag; a pause ends it.
  let wheelTimer = 0;
  function onwheel(e: WheelEvent) {
    if (pinned || closing || e.ctrlKey) return;
    e.preventDefault();
    if (!touching) begin(0, 0, null, false);
    decided = 'v';
    ({ v, scroll } = applyDrag({ v, scroll }, -e.deltaY, g));
    draw();
    clearTimeout(wheelTimer);
    wheelTimer = window.setTimeout(() => {
      vel.reset();
      finish();
    }, WHEEL_END_MS);
  }

  // The browser scrolls ancestors to reveal a focused field (the caret of a long title, a notes box under the
  // keyboard). The overlay never scrolls (the panel is moved by transform); the panel's own scroll is ours.
  function onovscroll() {
    if (ov.scrollTop || ov.scrollLeft) {
      ov.scrollTop = 0;
      ov.scrollLeft = 0;
    }
  }
  function onpanelscroll() {
    if (pinned || panel.scrollTop === scroll) return;
    scroll = Math.min(g.maxScroll, panel.scrollTop);
    draw();
  }
  // A field that takes focus under the fold (or the keyboard) lifts the sheet to full so it can be seen.
  function onfocusin(e: FocusEvent) {
    if (pinned || closing || touching || v >= g.full - 1) return;
    const t = e.target;
    if (!(t instanceof HTMLElement)) return;
    requestAnimationFrame(() => {
      if (!alive || closing || touching) return;
      const r = t.getBoundingClientRect();
      const visibleTop = ov.clientHeight - v;
      const visibleBottom = ov.clientHeight - o.kb();
      if (r.top < visibleTop || r.bottom > visibleBottom) void animateTo('full');
    });
  }

  // Measuring resizes the panel, which resizes the content: measure on the next frame, not inside the observer.
  let roFrame = 0;
  const ro = new ResizeObserver(() => {
    cancelAnimationFrame(roFrame);
    roFrame = requestAnimationFrame(() => remeasure(true));
  });
  ro.observe(ov);
  // Border box: the footer growing (its safe-area padding returns as the keyboard goes) changes only
  // `inner`'s padding, which the default content box does not report.
  ro.observe(inner, { box: 'border-box' });

  ov.addEventListener('touchstart', ontouchstart, { passive: true });
  ov.addEventListener('touchmove', ontouchmove, { passive: false });
  ov.addEventListener('touchend', ontouchend, { passive: true });
  ov.addEventListener('touchcancel', ontouchend, { passive: true });
  ov.addEventListener('pointerdown', onpointerdown);
  ov.addEventListener('click', onclickcapture, true);
  ov.addEventListener('wheel', onwheel, { passive: false });
  ov.addEventListener('scroll', onovscroll, { passive: true });
  panel.addEventListener('scroll', onpanelscroll, { passive: true });
  panel.addEventListener('focusin', onfocusin);
  window.addEventListener('pointermove', onpointermove);
  window.addEventListener('pointerup', onpointerup);

  // Open: measure, start closed, slide up.
  measure();
  v = 0;
  scroll = 0;
  draw();
  const openingFrame = requestAnimationFrame(() => {
    if (!alive || pinned || closing || touching) return;
    measure();
    void animateTo('open');
  });

  function pin(on: boolean) {
    // A close in flight is never overridden (Save in the Edit view un-pins while the sheet slides out).
    if (!alive || closing || on === pinned) return;
    stopAnim();
    cancelAnimationFrame(momentum);
    pinned = on;
    panel.style.overflowY = on ? 'auto' : '';
    ov.toggleAttribute('data-pinned', on);
    if (on) {
      panel.style.transform = '';
      scroll = 0;
      panel.scrollTop = 0;
      remeasure(false);
      return;
    }
    // Back from pinned: start at full and glide down to the opening height.
    scroll = 0;
    measure();
    v = g.full;
    draw();
    void animateTo('open');
  }

  async function animateOut() {
    closing = true;
    stopAnim();
    cancelAnimationFrame(momentum);
    if (pinned) return;
    await animateTo('closed');
  }

  function springBack() {
    if (alive && !closing && !pinned && v < g.openH - 1) void animateTo('open');
  }

  function destroy() {
    if (!alive) return;
    alive = false;
    ro.disconnect();
    ov.removeEventListener('scroll', onovscroll);
    panel.removeEventListener('scroll', onpanelscroll);
    panel.removeEventListener('focusin', onfocusin);
    cancelAnimationFrame(roFrame);
    stopAnim();
    cancelAnimationFrame(openingFrame);
    cancelAnimationFrame(momentum);
    clearTimeout(wheelTimer);
    window.removeEventListener('pointermove', onpointermove);
    window.removeEventListener('pointerup', onpointerup);
    document.body.style.userSelect = '';
  }

  return { remeasure, pin, animateOut, springBack, destroy };
}
