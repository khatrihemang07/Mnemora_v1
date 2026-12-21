import type { Attachment } from 'svelte/attachments';
import { modalOpen, scrollsSideways, startsOnEditable } from './pager-guard';
import { onScrollPhase } from './scroll-phases';
import { createSlideTrack, nextFrame, SETTLE_DURS, slideMs, translate } from './slide-track';
import { COMMITTED_GAP_MS, initialStroke, type StrokeState, strokeReduce } from './stroke';
import { pagerOffset } from './swipe';

/** A page that remounted for the step claims its entrance this soon after the commit, no later. */
const ENTRANCE_MS = 1500;
const NO_PAGER = '[data-no-pager]';

/** The wheel going quiet for this long ends a stroke that has not travelled far enough: the page springs back. */
const QUIET_MS = 120;
/** A wheel in lines (a notched mouse) counts this many px per line. */
const LINE_PX = 16;
/** The stroke's first px decide its axis: below this much travel it is undecided. */
const AXIS_PX = 4;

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

/**
 * A stroke in flight when a step remounts the page: the new instance continues it instead of
 * starting from a blank state (which would take the rest of the same stroke, momentum included,
 * for a new one and step again). `queued` is a step a fresh stroke committed while the page was
 * still settling: it is taken once the page is free.
 */
export interface InFlight {
  stroke: StrokeState;
  queued: -1 | 0 | 1;
}

/** A remount continues a stroke whose latest wheel event is no older than this. */
const INHERIT_MS = COMMITTED_GAP_MS;

/** A queued step is carried over a remount for this long, whenever the stroke's last event was. */
const QUEUED_MS = 1500;

/** The stroke `kept` left for a page mounting at `now`: still in flight, or a step it queued that is yet to be taken. */
export function inherit(kept: InFlight | undefined, now: number): InFlight | null {
  if (!kept) return null;
  const age = now - kept.stroke.lastT;
  return age < INHERIT_MS || (kept.queued !== 0 && age < QUEUED_MS) ? kept : null;
}

const inFlight = new Map<string, InFlight>();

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
 * The tabs of a page on the Mac (and the web) as an attachment: a two-finger sideways stroke moves
 * ONE tab. The page follows the first px; the moment the stroke's travel reaches `STROKE_COMMIT_PX` (momentum
 * included, no waiting for the lift) it slides out, takes the step and slides the new content in
 * from the other side; the rest of that stroke does nothing. A stroke that stays under it
 * springs back, and past either end the page rubber-bands (no wrap). Where one stroke ends and
 * the next begins is `stroke.ts`'s. The content has no transform while idle; under Reduce motion
 * (`--dur` is 0) it still follows the fingers and the settle is instant.
 */
export function strokePager(o: StrokePagerOptions): Attachment<HTMLElement> {
  return (node) => {
    let stroke: StrokeState = initialStroke();
    let size = 1;
    let ignored = true;
    /** The stroke's axis once its first px have decided it. */
    let axis: 'x' | 'y' | null = null;
    let ax = 0;
    let ay = 0;
    let busy = false;
    /** A step a stroke that began while the page settled has committed: taken when it is free. */
    let queued: -1 | 0 | 1 = 0;
    let timer = 0;

    const save = () => {
      // A page that has gone leaves the record to the one that replaced it.
      if (o.id && !track.gone) inFlight.set(o.id, { stroke, queued });
    };

    const el = () => o.surface() ?? null;
    const track = createSlideTrack('x', el);

    /** Measures the page at the first event of a stroke; false when there is nothing to move. */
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
      busy = true;
      try {
        const s = el();
        if (!s) return;
        if (step === 0) {
          await slide(s, track.offset, 0, SETTLE_DURS);
          return;
        }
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
        busy = false;
        measure();
        takeQueued();
      }
    }

    /** The step a fresh stroke committed during the settle, if this page is still here to take it. */
    function takeQueued() {
      if (track.gone) return;
      const q = queued;
      queued = 0;
      save();
      if (q === 0 || busy) return;
      const n = o.neighbours();
      if (q === 1 ? n.next : n.prev) void settle(q);
    }

    /** The wheel went quiet before the stroke travelled far enough: back to where it was. */
    function quiet() {
      timer = 0;
      if (!busy && track.active) void settle(0);
    }

    const blockedNow = (e: WheelEvent) =>
      o.blocked ? o.blocked(e, node) : defaultWheelBlocked(e, node);

    const sideways = (e: WheelEvent) =>
      !e.shiftKey && !e.altKey && Math.abs(e.deltaX) > Math.abs(e.deltaY);

    function onwheel(e: WheelEvent) {
      if (e.ctrlKey || e.altKey) return; // a pinch zoom; ⌥ is the Module switcher's
      const unit = e.deltaMode === 1 ? LINE_PX : 1;
      // Fingers moving left go to the next tab, whatever the scroll-direction setting.
      const natural = (e as WheelEvent & { webkitDirectionInvertedFromDevice?: boolean })
        .webkitDirectionInvertedFromDevice;
      const along = (natural === false ? -e.deltaX : e.deltaX) * unit;
      const n = o.neighbours();
      const r = strokeReduce(stroke, {
        kind: 'wheel',
        t: e.timeStamp,
        delta: along,
        allow: { neg: n.prev, pos: n.next },
      });
      stroke = r.state;
      save();

      if (r.fresh) {
        axis = null;
        ax = 0;
        ay = 0;
        // A stroke that begins while the page settles is judged when it commits (below).
        ignored = busy ? false : blockedNow(e) || !measure();
        // A new stroke while the last one still drags: it springs back first.
        if (!busy && track.active) void settle(0);
      }
      // What arrives while the page is moving, and the tail of a stroke that already stepped.
      if (busy) {
        if (!sideways(e)) return;
        if (e.cancelable) e.preventDefault();
        if (r.commit !== 0 && queued === 0 && !blockedNow(e)) {
          queued = r.commit;
          save();
        }
        return;
      }
      if (ignored || e.shiftKey) return;

      if (axis === null) {
        ax += Math.abs(e.deltaX);
        ay += Math.abs(e.deltaY);
        if (ax + ay < AXIS_PX) {
          if (ax >= ay && e.cancelable) e.preventDefault();
          return;
        }
        axis = ax >= ay ? 'x' : 'y';
      }
      if (axis !== 'x') return;
      if (e.cancelable) e.preventDefault();
      if (r.commit !== 0) {
        clearTimeout(timer);
        timer = 0;
        track.activate();
        track.paint(pagerOffset(-stroke.travel, size, n.prev, n.next));
        void settle(r.commit);
        return;
      }
      if (stroke.committed) return; // the rest of this stroke, momentum included
      track.activate();
      track.paint(pagerOffset(-stroke.travel, size, n.prev, n.next));
      clearTimeout(timer);
      timer = window.setTimeout(quiet, QUIET_MS);
    }

    // A step remounted this page in the middle of a stroke: carry on with it.
    const kept = o.id ? inherit(inFlight.get(o.id), performance.now()) : null;
    if (kept) {
      stroke = kept.stroke;
      queued = kept.queued;
      axis = 'x';
      ignored = !measure();
    }

    node.addEventListener('wheel', onwheel, { passive: false });
    const offPhases = onScrollPhase((m) => {
      stroke = strokeReduce(stroke, { kind: 'phase', ...m }).state;
      // A `began` between two wheel events must reach the page a step is about to mount.
      save();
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
        queueMicrotask(() => {
          const s = el();
          if (!s || track.gone) return;
          void enter(s, owed.from).then(() => {
            track.clear();
            takeQueued();
          });
        });
      } else if (queued !== 0) {
        queueMicrotask(takeQueued);
      }
    }

    return () => {
      clearTimeout(timer);
      offPhases();
      node.removeEventListener('wheel', onwheel);
      track.clear();
      track.destroy();
    };
  };
}
