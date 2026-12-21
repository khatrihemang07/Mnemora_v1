import { tick } from 'svelte';
import type { Attachment } from 'svelte/attachments';
import { CLICK_GUARD_MS } from './click-guard';
import { lightTick } from './haptic';
import { type BlockOptions, claimGesture, GESTURE_CLAIMED, pagerBlocked } from './pager-guard';
import { createSlideTrack, SETTLE_DURS, slideMs } from './slide-track';
import { createPagerGesture, type PagerGesture } from './swipe';
import { viewport } from './viewport.svelte';

/** Where the page stands while a drag or its settle runs, for a bar whose lit pill moves with it. */
export interface SwipeProgress {
  /** The track's offset in px: negative is left (towards the next page). */
  offset: number;
  /** One page's width. */
  size: number;
  /** The release has started: the offset is where the settle is heading, not where the finger is. */
  settling: boolean;
}

export interface SwipeSurfaceOptions {
  /** The element that moves: the current page and, while a drag runs, its neighbours beside it. */
  track: () => HTMLElement | null | undefined;
  /** The pages that exist beside the current one, to follow with the finger (the page rubber-bands where none). */
  neighbours: () => { prev: boolean; next: boolean };
  /** Where a release may step when that differs from `neighbours` (a step that opens a sheet has no page to follow). */
  reach?: () => { prev: boolean; next: boolean };
  /** A page is needed beside the current one on this side (`1` right, `-1` left): mount it. Called again when the drag reverses. */
  show?: (step: -1 | 1) => void;
  /**
   * Takes the step (`1` is a finger going left: the next page). Called once the page has slid out; the
   * new page must be drawn when it returns or resolves (flush it), and any neighbour dropped. Returning
   * `false` says the step was refused: the page slides back.
   */
  onstep: (step: -1 | 1) => unknown;
  /** Back at rest: drop the neighbours (a drag that sprang back, or the step's end). */
  onrest?: () => void;
  /** The page moved (or is settling): for a bar whose pill follows. `null` when at rest. */
  onprogress?: (p: SwipeProgress | null) => void;
  /** Whether touches count at all; a phone by default. */
  enabled?: () => boolean;
  /** How this surface differs from the Module pager in what it leaves alone (see `pagerBlocked`). */
  block?: BlockOptions;
  /** A drag that starts at the screen's edge belongs to the system (Android's Back); false inside a sheet or strip. Default true. */
  edge?: boolean;
  /**
   * Take a drag only towards a side that can step (`reach`); the other side is left to the Module
   * pager from the start. Without it the surface keeps every sideways drag and rubber-bands at an end.
   */
  handOver?: boolean;
}

/**
 * A fluid touch pager inside a page as an attachment: a sideways drag moves `track` with the finger
 * (1:1 towards a neighbour, rubber-banded where there is none), and on release either slides the
 * page out, takes the step and ends with the neighbour as the current page, or springs back. The same
 * rule as the Module pager (`createPagerGesture`: a fifth of the width or a flick; the settle takes
 * two `--dur` on the compositor; a light tick on a commit; Reduce motion: it still follows the finger
 * and the settle is instant). A vertical start stays a native scroll, a touch during a settle catches
 * it, and a drag lifted by a held row (`GESTURE_CLAIMED`) is dropped. The surface takes the drag from
 * the Module pager (by `claimGesture`) the moment its axis locks; the track has no transform at rest.
 * Its mouse twin is `strokePager`.
 */
export function swipeSurface(o: SwipeSurfaceOptions): Attachment<HTMLElement> {
  return (node) => {
    const down = new Set<number>();
    let gesture: PagerGesture | null = null;
    let pointer = -1;
    let locked = false;
    let busy = false;
    let clickGuardUntil = 0;
    let claiming = false;
    /** A finger that went down during a settle: its gesture starts when the settle has ended. */
    let pending: { id: number; points: { x: number; y: number; t: number }[] } | null = null;

    const track = () => o.track() ?? null;
    const slider = createSlideTrack('x', track);
    const isEnabled = () => (o.enabled ? o.enabled() : viewport.isPhone);
    const sideOf = (x: number): -1 | 0 | 1 => (x < 0 ? 1 : x > 0 ? -1 : 0);

    function report(x: number, size: number, settling: boolean) {
      o.onprogress?.({ offset: x, size, settling });
    }

    function paint(x: number, size: number) {
      slider.paint(x, () => report(slider.offset, size, false));
    }

    /** The drag is ours: the page may now move, clipped inside its parent. */
    function activate() {
      if (!slider.activate()) return;
      // The Module pager started on the same touch: it lets go of it.
      claiming = true;
      claimGesture(node);
      claiming = false;
    }

    /** Back to idle: the page alone, no transform, no neighbours. */
    function rest() {
      slider.clear();
      o.onrest?.();
      o.onprogress?.(null);
    }

    /** Slides the track to `x` (the settle), then leaves it there. */
    function slideTo(t: HTMLElement, x: number) {
      return slider.slide(t, slider.offset, x, slideMs(SETTLE_DURS));
    }

    async function settle(step: -1 | 0 | 1) {
      busy = true;
      try {
        const t = track();
        if (!t) return;
        const size = t.clientWidth || 1;
        const n = o.neighbours();
        const follows = step === 1 ? n.next : step === -1 ? n.prev : false;
        if (slider.gone) return;
        if (step !== 0) lightTick();
        if (!follows) {
          // Back to rest; a step with no page to slide in (a sheet) is taken at once.
          if (step !== 0) void o.onstep(step);
          report(0, size, true);
          await slideTo(t, 0);
          return;
        }
        if (step === 0) return;
        report(-step * size, size, true);
        await slideTo(t, -step * size);
        if (slider.gone) return;
        const taken = await o.onstep(step);
        await tick();
        if (slider.gone) return;
        if (taken === false) {
          report(0, size, true);
          await slideTo(t, 0);
        }
      } finally {
        // Unmounted meanwhile: the teardown has already put everything back.
        if (!slider.gone) {
          rest();
          busy = false;
          resume();
        }
      }
    }

    function resume() {
      const p = pending;
      pending = null;
      if (!p || !down.has(p.id) || !isEnabled()) return;
      const [first, ...others] = p.points;
      if (!first) return;
      begin(p.id, first.x, first.y, first.t);
      follow(others);
    }

    function reset() {
      gesture = null;
      pointer = -1;
      locked = false;
      pending = null;
    }

    /** Stops following the finger; a drag already sideways springs back. */
    function abort() {
      const wasLocked = locked;
      reset();
      if (wasLocked) void settle(0);
    }

    function begin(id: number, x: number, y: number, t: number) {
      const el = track();
      if (!el) return;
      const n = o.neighbours();
      const r = o.reach?.() ?? n;
      gesture = createPagerGesture({
        width: el.clientWidth || 1,
        hasPrev: n.prev,
        hasNext: n.next,
        reachPrev: r.prev,
        reachNext: r.next,
        edge: o.edge ?? true,
        claim: o.handOver ? (step) => (step === 1 ? r.next : r.prev) : undefined,
      });
      pointer = id;
      gesture.down(x, y, t);
    }

    /** Feeds finger positions to the gesture; the last one moves the page. */
    function follow(points: { x: number; y: number; t: number }[]) {
      const g = gesture;
      const t = track();
      if (!g || !t) return;
      let r: ReturnType<PagerGesture['move']> | undefined;
      for (const p of points) {
        r = g.move(p.x, p.y, p.t);
        // Vertical: the browser scrolls. Declined: the Module pager keeps the drag.
        if (r.phase === 'vertical' || r.phase === 'declined') return reset();
      }
      if (r?.phase !== 'locked') return;
      if (!locked) {
        locked = true;
        activate();
      }
      const side = sideOf(r.offset);
      const n = o.neighbours();
      if (side !== 0 && (side === 1 ? n.next : n.prev)) o.show?.(side);
      paint(r.offset, t.clientWidth || 1);
    }

    function onpointerdown(e: PointerEvent) {
      // A first finger starts afresh: an id whose release was never seen must not outlive it.
      if (e.isPrimary) down.clear();
      down.add(e.pointerId);
      if (down.size > 1) return abort();
      if (e.pointerType !== 'touch' || !isEnabled()) return;
      if (pagerBlocked(e.target, node, o.block)) return;
      if (busy) {
        // A touch catches the page mid-settle: it jumps to where it was going (no blink), and the
        // gesture starts from there as soon as the move is complete.
        clickGuardUntil = performance.now() + CLICK_GUARD_MS;
        pending = { id: e.pointerId, points: [{ x: e.clientX, y: e.clientY, t: e.timeStamp }] };
        slider.finish();
        return;
      }
      begin(e.pointerId, e.clientX, e.clientY, e.timeStamp);
    }

    function onpointermove(e: PointerEvent) {
      const waiting = pending?.id === e.pointerId;
      if (!waiting && (!gesture || e.pointerId !== pointer)) return;
      // A slow frame merges several moves into one event: feed them all, so the release speed sees
      // the real trail rather than two samples.
      const trail = e.getCoalescedEvents?.() ?? [];
      const points = [...trail.slice(0, -1), e].map((c) => ({
        x: c.clientX,
        y: c.clientY,
        t: c.timeStamp,
      }));
      if (pending && waiting) pending.points.push(...points);
      else follow(points);
    }

    function onpointerup(e: PointerEvent) {
      down.delete(e.pointerId);
      if (pending?.id === e.pointerId) {
        pending = null;
        clickGuardUntil = performance.now() + CLICK_GUARD_MS;
      }
      if (!gesture || e.pointerId !== pointer) return;
      const step = gesture.up(e.clientX, e.clientY, e.timeStamp);
      const wasLocked = locked;
      reset();
      if (!wasLocked) return;
      clickGuardUntil = performance.now() + CLICK_GUARD_MS;
      void settle(step);
    }

    function onpointercancel(e: PointerEvent) {
      down.delete(e.pointerId);
      if (pending?.id === e.pointerId) pending = null;
      if (e.pointerId !== pointer) return;
      if (locked) clickGuardUntil = performance.now() + CLICK_GUARD_MS;
      abort();
    }

    function onclick(e: MouseEvent) {
      if (performance.now() >= clickGuardUntil) return;
      e.preventDefault();
      e.stopPropagation();
    }

    // Something took the touch over (a held Task row lifting): it is not ours any more.
    function onclaimed() {
      if (!claiming) abort();
    }

    node.addEventListener('pointerdown', onpointerdown);
    node.addEventListener('pointermove', onpointermove);
    node.addEventListener('pointerup', onpointerup);
    node.addEventListener('pointercancel', onpointercancel);
    node.addEventListener('click', onclick, true);
    node.addEventListener(GESTURE_CLAIMED, onclaimed);
    return () => {
      node.removeEventListener('pointerdown', onpointerdown);
      node.removeEventListener('pointermove', onpointermove);
      node.removeEventListener('pointerup', onpointerup);
      node.removeEventListener('pointercancel', onpointercancel);
      node.removeEventListener('click', onclick, true);
      node.removeEventListener(GESTURE_CLAIMED, onclaimed);
      if (slider.active || slider.offset !== 0) rest();
      slider.destroy();
    };
  };
}
