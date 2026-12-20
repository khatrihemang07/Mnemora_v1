import type { Attachment } from 'svelte/attachments';
import { cssTimeMs } from './css-time';
import { modalOpen, scrollsSideways, startsOnEditable } from './pager-guard';
import { createWheelPager, WHEEL_QUIET_MS, type WheelContext } from './trackpad-swipe';

/** The settle takes this many `--dur` (zero under Reduce motion); the page leaving takes one. */
const SETTLE_DURS = 2;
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

const root = () => document.documentElement;
const token = (name: string) => getComputedStyle(root()).getPropertyValue(name).trim();
const durMs = () => cssTimeMs(token('--dur'));
const easing = () => token('--ease') || 'ease-out';

/** An entrance a page that left is owed to the one that replaces it. */
let entrance: { id: string; axis: 'x' | 'y'; from: number; at: number } | null = null;

const move = (axis: 'x' | 'y', px: number) =>
  axis === 'x' ? `translate3d(${px}px,0,0)` : `translate3d(0,${px}px,0)`;
const nextFrame = () => new Promise<void>((done) => requestAnimationFrame(() => done()));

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
    let offset = 0;
    let raf = 0;
    let timer = 0;
    let anim: Animation | null = null;
    let gone = false;
    let active = false;
    let clipped: { el: HTMLElement; prop: 'overflowX' | 'overflowY'; value: string } | null = null;

    const el = () => o.surface() ?? null;

    function paint(px: number) {
      offset = px;
      if (raf) return;
      raf = requestAnimationFrame(() => {
        raf = 0;
        const s = el();
        if (s) s.style.transform = move(o.axis, offset);
      });
    }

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

    /** The gesture is ours (its axis is known): the page may now move, clipped inside its parent. */
    function activate() {
      const s = el();
      if (!s || active) return;
      active = true;
      const parent = s.parentElement;
      if (parent && !clipped) {
        const prop = sideways ? 'overflowX' : 'overflowY';
        clipped = { el: parent, prop, value: parent.style[prop] };
        parent.style[prop] = 'clip';
      }
      s.style.willChange = 'transform';
    }

    function clear() {
      cancelAnimationFrame(raf);
      raf = 0;
      const s = el();
      if (s) {
        s.style.transform = '';
        s.style.willChange = '';
      }
      if (clipped) {
        clipped.el.style[clipped.prop] = clipped.value;
        clipped = null;
      }
      offset = 0;
      active = false;
    }

    /** Slides `s` from where it is to `to` px, then leaves it there. */
    async function slide(s: HTMLElement, from: number, to: number, durs: number, fraction = 1) {
      cancelAnimationFrame(raf);
      raf = 0;
      const ms = durMs() * durs * fraction;
      if (ms > 0 && from !== to) {
        const a = s.animate([{ transform: move(o.axis, from) }, { transform: move(o.axis, to) }], {
          duration: ms,
          easing: easing(),
          fill: 'forwards',
        });
        anim = a;
        try {
          await a.finished;
        } catch {
          // cancelled: fall through to the end state
        }
        s.style.transform = move(o.axis, to);
        a.cancel();
        if (anim === a) anim = null;
      } else {
        s.style.transform = move(o.axis, to);
      }
      offset = to;
    }

    /** The new page's entrance from `from`, on whichever instance now holds the content. */
    async function enter(s: HTMLElement, from: number) {
      activate();
      s.style.transform = move(o.axis, from);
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
          await slide(s, offset, 0, SETTLE_DURS);
          return;
        }
        // Out: the page leaves the way it was dragged, in proportion to what is left of the way.
        const out = step === 1 ? -ctx.size : ctx.size;
        const left = Math.abs(out - offset) / ctx.size;
        await slide(s, offset, out, 1, left);
        if (gone) return;
        const owed = o.id ? { id: o.id, axis: o.axis, from: -out, at: performance.now() } : null;
        entrance = owed;
        const taken = await o.onstep(step);
        await nextFrame();
        await nextFrame();
        const now = el();
        if (gone || !now?.isConnected) return; // a remounted page plays the entrance
        entrance = null;
        await enter(now, taken === false ? out : -out);
      } finally {
        clear();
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
      activate();
      if (r.offset !== null) paint(r.offset);
      clearTimeout(timer);
      if (r.settle !== null) void settle(r.settle);
      else if (pager.phase === 'dragging') timer = window.setTimeout(quiet, WHEEL_QUIET_MS);
    }

    node.addEventListener('wheel', onwheel, { passive: false });

    // A page that remounted for the last step plays the entrance its predecessor owed it.
    if (o.id && entrance && entrance.id === o.id && entrance.axis === o.axis) {
      const owed = entrance;
      entrance = null;
      if (performance.now() - owed.at < ENTRANCE_MS) {
        queueMicrotask(() => {
          const s = el();
          if (!s || gone) return;
          void enter(s, owed.from).then(clear);
        });
      }
    }

    return () => {
      gone = true;
      clearTimeout(timer);
      cancelAnimationFrame(raf);
      anim?.cancel();
      node.removeEventListener('wheel', onwheel);
      clear();
    };
  };
}
