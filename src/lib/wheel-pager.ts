import type { Attachment } from 'svelte/attachments';
import { modalOpen, scrollsSideways, startsOnEditable } from './pager-guard';
import { createSlideTrack, nextFrame, SETTLE_DURS, slideMs, translate } from './slide-track';
import { createWheelPager, WHEEL_QUIET_MS, type WheelContext } from './trackpad-swipe';

/** A page that remounted for the step claims its entrance this soon after the commit, no later. */
const ENTRANCE_MS = 1500;
const NO_PAGER = '[data-no-pager]';

export interface WheelPagerOptions {
  /** `x`: a two-finger sideways swipe; `y`: Alt + vertical scroll. */
  axis: 'x' | 'y';
  /** The element that moves (the page's content). Its parent is clipped while it moves. */
  surface: () => HTMLElement | null | undefined;
  /** Which neighbours exist right now. */
  neighbours: () => { prev: boolean; next: boolean };
  /**
   * Takes the step (1 next, -1 previous) once the page has slid out; the new content is drawn by
   * the time it resolves, or soon after. Returning false says the step was refused (a leave guard):
   * the page slides back in from the side it left.
   */
  onstep: (step: -1 | 1) => unknown;
  /** Leave this event alone (true)? Asked once per gesture, at its first event. Defaults to `defaultWheelBlocked`. */
  blocked?: (e: WheelEvent, node: HTMLElement) => boolean;
  /** With the default `blocked`: a `data-no-pager` region inside the element is this pager's own. */
  ownNoPager?: boolean;
  /**
   * When a step remounts the page (a route change), the new instance has the same `id` here and
   * plays the slide-in instead of the one that left.
   */
  id?: string;
  /**
   * With `id`: where a step is heading (a tab's name, a path). Only the remount that shows that
   * destination (`here`) plays the slide-in; a step that was refused or went elsewhere owes none.
   */
  target?: (step: -1 | 1) => string | undefined;
  /** With `id` and `target`: what this instance shows, to match against the step's destination. */
  here?: () => string | undefined;
}

/**
 * Text fields, anything open, `data-no-pager` regions and content that scrolls sideways keep the
 * wheel. With `ownNoPager`, a `data-no-pager` region inside `node` is the pager's own bar, not a rival.
 */
export function defaultWheelBlocked(
  e: WheelEvent,
  node: HTMLElement,
  options: { ownNoPager?: boolean } = {},
): boolean {
  if (modalOpen()) return true;
  if (startsOnEditable(e.target) || startsOnEditable(document.activeElement)) return true;
  if (!(e.target instanceof Element)) return false;
  const optedOut = e.target.closest(NO_PAGER);
  if (optedOut && !(options.ownNoPager && node.contains(optedOut))) return true;
  return scrollsSideways(e.target, node);
}

/** An entrance a page that left is owed to the one that replaces it. */
export interface Entrance {
  /** The pager's `id`, and the destination of the step when it names one. */
  key: string;
  axis: 'x' | 'y';
  from: number;
  at: number;
}

const entranceKey = (id: string, destination: string | undefined) => `${id}:${destination ?? ''}`;

let entrance: Entrance | null = null;

/** The entrance `owed` holds for a page that mounts as `key` on `axis` at `now`, if it is still owed. */
export function claimEntrance(
  owed: Entrance | null,
  want: { key: string; axis: 'x' | 'y' },
  now: number,
): Entrance | null {
  if (!owed || owed.key !== want.key || owed.axis !== want.axis) return null;
  return now - owed.at < ENTRANCE_MS ? owed : null;
}

/**
 * A fluid trackpad pager as an attachment: the two-finger swipe (or Alt + scroll) drives the page's
 * content 1:1, rubber-bands where there is no neighbour, and when the wheel goes quiet (or its
 * momentum tail starts) either slides the content out, takes the step and slides the new content
 * in from the other side, or springs back. The maths is `createWheelPager`. The content has no
 * transform while idle. Under Reduce motion (`--dur` is 0) it still follows the fingers and the
 * settle is instant.
 */
export function wheelPager(o: WheelPagerOptions): Attachment<HTMLElement> {
  return (node) => {
    const pager = createWheelPager({ axis: o.axis });
    const sideways = o.axis === 'x';
    let ctx: WheelContext = { size: 1, hasPrev: false, hasNext: false };
    let lastT = Number.NEGATIVE_INFINITY;
    let ignored = false;
    let busy = false;
    let timer = 0;

    const el = () => o.surface() ?? null;
    const track = createSlideTrack(o.axis, el);

    /** Measures the page at the first event of a gesture; false when there is nothing to move. */
    function measure() {
      const s = el();
      if (!s) return false;
      const n = o.neighbours();
      ctx = {
        size: (sideways ? s.clientWidth : s.clientHeight) || 1,
        hasPrev: n.prev,
        hasNext: n.next,
      };
      return true;
    }

    /** Slides `s` from where it is to `to` px, then leaves it there. */
    const slide = (s: HTMLElement, from: number, to: number, durs: number, fraction = 1) =>
      track.slide(s, from, to, slideMs(durs, fraction));

    /** The new page's entrance from `from`, on whichever instance now holds the content. */
    async function enter(s: HTMLElement, from: number) {
      track.activate();
      s.style.transform = translate(o.axis, from);
      await slide(s, from, 0, SETTLE_DURS);
      s.style.transform = '';
      s.style.willChange = '';
    }

    async function settle(step: -1 | 0 | 1) {
      busy = true;
      try {
        const s = el();
        if (!s) return;
        if (step === 0) {
          await slide(s, track.offset, 0, SETTLE_DURS);
          return;
        }
        // Out: the page leaves the way it was dragged, in proportion to what is left of the way.
        const out = step === 1 ? -ctx.size : ctx.size;
        const left = Math.abs(out - track.offset) / ctx.size;
        await slide(s, track.offset, out, 1, left);
        if (track.gone) return;
        const owed: Entrance | null = o.id
          ? {
              key: entranceKey(o.id, o.target?.(step)),
              axis: o.axis,
              from: -out,
              at: performance.now(),
            }
          : null;
        entrance = owed;
        const taken = await o.onstep(step);
        if (taken === false && entrance === owed) entrance = null; // refused: nothing remounts
        await nextFrame();
        await nextFrame();
        const now = el();
        if (track.gone || !now?.isConnected) return; // a remounted page plays the entrance
        if (entrance === owed) entrance = null;
        await enter(now, taken === false ? out : -out);
      } finally {
        track.clear();
        busy = false;
      }
    }

    function quiet() {
      timer = 0;
      const step = pager.release(ctx);
      if (step !== null) void settle(step);
    }

    function onwheel(e: WheelEvent) {
      // Momentum of a step already taken, and whatever arrives while the page is moving.
      if (busy) {
        if (e.ctrlKey) return;
        pager.hold(e.timeStamp);
        lastT = e.timeStamp;
        const ours = sideways ? !e.shiftKey && Math.abs(e.deltaX) > Math.abs(e.deltaY) : e.altKey;
        if (ours && e.cancelable) e.preventDefault();
        return;
      }
      const fresh = e.timeStamp - lastT > WHEEL_QUIET_MS;
      lastT = e.timeStamp;
      if (fresh) {
        ignored = o.blocked
          ? o.blocked(e, node)
          : defaultWheelBlocked(e, node, { ownNoPager: o.ownNoPager });
        if (!ignored && !measure()) ignored = true;
      }
      if (ignored) return;
      const r = pager.feed(
        {
          deltaX: e.deltaX,
          deltaY: e.deltaY,
          deltaMode: e.deltaMode,
          shiftKey: e.shiftKey,
          altKey: e.altKey,
          ctrlKey: e.ctrlKey,
          natural: (e as WheelEvent & { webkitDirectionInvertedFromDevice?: boolean })
            .webkitDirectionInvertedFromDevice,
          t: e.timeStamp,
        },
        ctx,
      );
      if (!r.claimed) return;
      e.preventDefault();
      track.activate();
      if (r.offset !== null) track.paint(r.offset);
      clearTimeout(timer);
      if (r.settle !== null) void settle(r.settle);
      else if (pager.phase === 'dragging') timer = window.setTimeout(quiet, WHEEL_QUIET_MS);
    }

    node.addEventListener('wheel', onwheel, { passive: false });

    // A page that remounted for the last step plays the entrance its predecessor owed it.
    if (o.id) {
      const owed = claimEntrance(
        entrance,
        { key: entranceKey(o.id, o.here?.()), axis: o.axis },
        performance.now(),
      );
      if (owed) {
        entrance = null;
        queueMicrotask(() => {
          const s = el();
          if (!s || track.gone) return;
          void enter(s, owed.from).then(track.clear);
        });
      }
    }

    return () => {
      clearTimeout(timer);
      node.removeEventListener('wheel', onwheel);
      track.clear();
      track.destroy();
    };
  };
}
