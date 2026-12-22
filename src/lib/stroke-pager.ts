import type { Attachment } from 'svelte/attachments';
import { modalOpen, scrollsSideways, startsOnEditable } from './pager-guard';
import { onScrollPhase } from './scroll-phases';
import { createSlideTrack, nextFrame, SETTLE_DURS, slideMs, translate } from './slide-track';
import { createStrokeTracker, type StrokeTarget } from './stroke-tracker';
import { pagerOffset } from './swipe';

/** A page that remounted for the step claims its entrance this soon after the commit, no later. */
const ENTRANCE_MS = 1500;
const NO_PAGER = '[data-no-pager]';

export interface StrokePagerOptions {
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
  /** Leave this event alone (true)? Asked once per stroke, at its first event. Defaults to `defaultWheelBlocked`. */
  blocked?: (e: WheelEvent, node: HTMLElement) => boolean;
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

/** The window's one stroke tracker, and the listeners that feed it while any pager is mounted. */
const tracker = createStrokeTracker<WheelEvent>();
let mounted = 0;
let detach: (() => void) | null = null;

function onWindowWheel(e: WheelEvent) {
  const claimed = tracker.wheel({
    t: e.timeStamp,
    deltaX: e.deltaX,
    deltaY: e.deltaY,
    deltaMode: e.deltaMode,
    natural: (e as WheelEvent & { webkitDirectionInvertedFromDevice?: boolean })
      .webkitDirectionInvertedFromDevice,
    shiftKey: e.shiftKey,
    altKey: e.altKey,
    ctrlKey: e.ctrlKey,
    element: e.target,
    raw: e,
  });
  if (claimed && e.cancelable) e.preventDefault();
}

/** Registers `target` with the tracker; the first one starts listening, the last one stops. */
function registerTarget(target: StrokeTarget<WheelEvent>): () => void {
  if (mounted++ === 0) {
    window.addEventListener('wheel', onWindowWheel, { passive: false });
    const off = onScrollPhase((m) => tracker.phase(m));
    detach = () => {
      window.removeEventListener('wheel', onWindowWheel);
      off();
    };
  }
  const unregister = tracker.register(target);
  return () => {
    unregister();
    if (--mounted === 0) {
      detach?.();
      detach = null;
    }
  };
}

/** How deep `node` sits in the document: the more specific of two nested pagers owns an event. */
function depthOf(node: Element): number {
  let n = 0;
  for (let p = node.parentElement; p; p = p.parentElement) n++;
  return n;
}

/**
 * The tabs of a page on the Mac (and the web) as an attachment. The stroke itself (where it
 * begins and ends, the 14 px commit, the one step per stroke, a step queued while the page settles)
 * belongs to the window's tracker (`stroke-tracker.ts`); this registers the page as a target and
 * does the moving. While the fingers travel the page follows the first px; on the step it slides
 * out, takes the step and slides the new content in from the other side; a stroke that stays
 * short springs back, and past either end the page rubber-bands (no wrap). A page that remounts
 * for the step registers again under the same `id` and the tracker carries on. The content has no
 * transform while idle; under Reduce motion (`--dur` is 0) it still follows the fingers and the
 * settle is instant.
 */
export function strokePager(o: StrokePagerOptions): Attachment<HTMLElement> {
  return (node) => {
    let size = 1;
    /** The entrance a remounted page plays: a step waits for it. */
    let entering: Promise<void> = Promise.resolve();

    const el = () => o.surface() ?? null;
    const track = createSlideTrack('x', el);

    /** Measures the page; false when there is nothing to move. */
    function measure() {
      const s = el();
      if (!s) return false;
      size = s.clientWidth || 1;
      return true;
    }

    /** Slides `s` from where it is to `to` px, then leaves it there. */
    const slide = (s: HTMLElement, from: number, to: number, durs: number, fraction = 1) =>
      track.slide(s, from, to, slideMs(durs, fraction));

    /** The new page's entrance from `from`, on whichever instance now holds the content. */
    async function enter(s: HTMLElement, from: number) {
      track.activate();
      s.style.transform = translate('x', from);
      await slide(s, from, 0, SETTLE_DURS);
      s.style.transform = '';
      s.style.willChange = '';
    }

    async function settle(step: -1 | 0 | 1) {
      try {
        const s = el();
        if (!s) return;
        if (step === 0) {
          await slide(s, track.offset, 0, SETTLE_DURS);
          return;
        }
        measure();
        // Out: the page leaves the way it was dragged, in proportion to what is left of the way.
        const out = step === 1 ? -size : size;
        const left = Math.abs(out - track.offset) / size;
        await slide(s, track.offset, out, 1, left);
        if (track.gone) return;
        const owed: Entrance | null = o.id
          ? {
              key: entranceKey(o.id, o.target?.(step)),
              axis: 'x',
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
      }
    }

    const unregister = registerTarget({
      id: o.id,
      owns: (element) => element instanceof Node && node.contains(element) && depthOf(node),
      neighbours: o.neighbours,
      blocked: (e) => (o.blocked ? o.blocked(e, node) : defaultWheelBlocked(e, node)),
      follow(travel) {
        if (!measure()) return;
        const n = o.neighbours();
        track.activate();
        track.paint(pagerOffset(-travel, size, n.prev, n.next));
      },
      step: (dir) => settle(dir),
      spring() {
        if (track.active) void settle(0);
      },
      whenIdle: () => entering,
    });

    // A page that remounted for the last step plays the entrance its predecessor owed it.
    if (o.id) {
      const owed = claimEntrance(
        entrance,
        { key: entranceKey(o.id, o.here?.()), axis: 'x' },
        performance.now(),
      );
      if (owed) {
        entrance = null;
        entering = new Promise<void>((done) => {
          queueMicrotask(() => {
            const s = el();
            if (!s || track.gone) return done();
            void enter(s, owed.from).then(() => {
              track.clear();
              done();
            });
          });
        });
      }
    }

    return () => {
      unregister();
      track.clear();
      track.destroy();
    };
  };
}
