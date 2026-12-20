import {
  AXIS_LOCK_PX,
  lockAxis,
  type PagerSample,
  pagerOffset,
  pagerRelease,
  releaseVelocity,
} from './swipe';

/** A gesture is over after this long without a wheel event; what follows is a new one. */
export const WHEEL_QUIET_MS = 120;
/** A wheel in lines (a notched mouse) counts this many px per line. */
const LINE_PX = 16;
/** The tail of a swipe's momentum: this many events in a row, none bigger than the one before... */
const TAIL_RUN = 4;
/** ...the latest at most this fraction of the strongest event of the gesture. */
const TAIL_FRACTION = 0.6;

/** One wheel event, as much of it as the maths needs. */
export interface WheelSample {
  deltaX: number;
  deltaY: number;
  /** `event.deltaMode`: 0 pixels (a trackpad), 1 lines. */
  deltaMode?: number;
  shiftKey: boolean;
  altKey?: boolean;
  /** Ctrl+wheel is a pinch zoom, never a swipe. */
  ctrlKey?: boolean;
  /**
   * `webkitDirectionInvertedFromDevice`: whether scrolling is "natural". False flips `deltaX` for
   * the same finger movement; undefined means natural.
   */
  natural?: boolean;
  /** `event.timeStamp`, in ms. */
  t: number;
}

/** What the swipe is moving between: the extent of the page along its axis and which neighbours exist. */
export interface WheelContext {
  size: number;
  hasPrev: boolean;
  hasNext: boolean;
}

export interface WheelResult {
  /** The event belongs to a gesture of ours (the caller calls `preventDefault`); false means leave it alone. */
  claimed: boolean;
  /** Where the page sits, in px (negative is left or up, towards the next item); null when it is not ours to move. */
  offset: number | null;
  /** Set when the gesture just ended on its own (its momentum tail began): the step to take. */
  settle: -1 | 0 | 1 | null;
}

export interface WheelPager {
  feed: (e: WheelSample, ctx: WheelContext) => WheelResult;
  /** The wheel went quiet: ends a drag in progress and returns the step (1 next, -1 previous, 0 spring back), null if none was. */
  release: (ctx: WheelContext) => -1 | 0 | 1 | null;
  /** The page is busy settling: events up to `t` belong to the finished gesture and are ignored. */
  hold: (t: number) => void;
  readonly phase: 'idle' | 'pending' | 'dragging' | 'spent' | 'refused';
}

/**
 * A two-finger swipe (the wheel events of a trackpad) as a state machine with no DOM. `axis` x is a
 * sideways swipe (fingers moving left go to the next item, whatever the scroll-direction setting,
 * as the phone's drag); y is Alt + vertical scroll (scrolling down goes to the next item, as the
 * system's own setting says). The offset follows the fingers 1:1 with a rubber band where there is
 * no neighbour; on the quiet gap or as the momentum tail starts it settles by the Module pager's
 * rule: past a third of the size or on a flick. One step per gesture: the events after a settle,
 * momentum included, are claimed but do nothing until the wheel is quiet.
 */
export function createWheelPager(o: { axis: 'x' | 'y'; quietMs?: number }): WheelPager {
  const quietMs = o.quietMs ?? WHEEL_QUIET_MS;
  const sideways = o.axis === 'x';
  let phase: WheelPager['phase'] = 'idle';
  let last = Number.NEGATIVE_INFINITY;
  let raw = 0;
  let cross = 0;
  let samples: PagerSample[] = [];
  let peak = 0;
  let prevMag = 0;
  let run = 0;

  const reset = () => {
    phase = 'idle';
    raw = 0;
    cross = 0;
    samples = [];
    peak = 0;
    prevMag = 0;
    run = 0;
  };

  function finish(ctx: WheelContext): -1 | 0 | 1 {
    const step = pagerRelease({
      dx: raw,
      velocity: releaseVelocity(samples),
      width: ctx.size,
      hasPrev: ctx.hasPrev,
      hasNext: ctx.hasNext,
    });
    phase = 'spent';
    return step;
  }

  const shown = (ctx: WheelContext) => pagerOffset(raw, ctx.size, ctx.hasPrev, ctx.hasNext);

  return {
    get phase() {
      return phase;
    },
    hold(t) {
      reset();
      phase = 'spent';
      last = t;
    },
    release(ctx) {
      if (phase !== 'dragging') return null;
      return finish(ctx);
    },
    feed(e, ctx) {
      const none: WheelResult = { claimed: false, offset: null, settle: null };
      if (e.t - last > quietMs) reset();
      last = e.t;
      if (e.ctrlKey) return none;
      const live = phase === 'dragging' || phase === 'spent';
      // Alt belongs to the y swipe; a sideways swipe never starts with Alt or Shift held (Shift+scroll is sideways scrolling).
      const modifiersOk = sideways ? !e.shiftKey && !e.altKey : e.altKey === true && !e.shiftKey;
      if (!live && !modifiersOk) return none;
      if (phase === 'refused') return none;
      if (phase === 'spent') return { claimed: true, offset: null, settle: null };

      const unit = e.deltaMode === 1 ? LINE_PX : 1;
      const along = (sideways ? (e.natural === false ? -e.deltaX : e.deltaX) : e.deltaY) * unit;
      const across = (sideways ? e.deltaY : e.deltaX) * unit;

      if (phase === 'idle' || phase === 'pending') {
        phase = 'pending';
        raw -= along;
        cross += across;
        // lockAxis reads (dx, dy): x is the swipe's own axis here.
        const axis = lockAxis(raw, cross, AXIS_LOCK_PX);
        if (axis === null) return none;
        if (axis === 'y') {
          phase = 'refused';
          return none;
        }
        phase = 'dragging';
        samples = [{ x: raw, t: e.t }];
        peak = Math.abs(along);
        prevMag = peak;
        return { claimed: true, offset: shown(ctx), settle: null };
      }

      // dragging
      raw = Math.max(-ctx.size, Math.min(ctx.size, raw - along));
      samples.push({ x: raw, t: e.t });
      const mag = Math.abs(along);
      peak = Math.max(peak, mag);
      run = mag <= prevMag ? run + 1 : 0;
      prevMag = mag;
      if (run >= TAIL_RUN && mag <= peak * TAIL_FRACTION) {
        return { claimed: true, offset: shown(ctx), settle: finish(ctx) };
      }
      return { claimed: true, offset: shown(ctx), settle: null };
    },
  };
}
