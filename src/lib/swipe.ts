/** How far a finger travels before we decide which way a gesture goes. */
export const AXIS_LOCK_PX = 8;
/** A sheet pulled down this far (or flicked) closes. */
export const SHEET_CLOSE_PX = 110;
const SHEET_FLICK_PX_PER_MS = 0.6;
const SHEET_FLICK_MIN_PX = 40;

/** A snapping sheet at its part height is this fraction of the screen tall (its top sits at 38%). */
export const SNAP_PART_FRACTION = 0.62;

export type SheetSnap = 'part' | 'full';

/**
 * Where a released sheet drag settles. `dy` is how far the finger moved (down is positive) and
 * `velocity` its speed in px per ms (down is positive). It goes to the nearest snap: past half the
 * way between part and full, or on a flick of at least 40px. From part, a pull down closes like
 * `sheetShouldClose`; from full, a pull down only goes back to part.
 */
export function snapTarget(a: {
  from: SheetSnap;
  dy: number;
  velocity: number;
  viewportH: number;
}): SheetSnap | 'close' {
  const half = (a.viewportH * (1 - SNAP_PART_FRACTION)) / 2;
  const flicked =
    Math.abs(a.dy) >= SHEET_FLICK_MIN_PX && Math.abs(a.velocity) >= SHEET_FLICK_PX_PER_MS;
  const down = a.dy > 0;
  if (a.from === 'full')
    return down && (a.dy >= half || (flicked && a.velocity > 0)) ? 'part' : 'full';
  if (down) return a.dy >= SHEET_CLOSE_PX || (flicked && a.velocity > 0) ? 'close' : 'part';
  return -a.dy >= half || (flicked && a.velocity < 0) ? 'full' : 'part';
}

/** A drag that starts this close to either screen edge is left to the system (Android's back gesture). */
export const PAGER_EDGE_PX = 24;
/** A Module drag commits once it has passed this fraction of the width... */
export const PAGER_COMMIT_FRACTION = 1 / 3;
/** ...or on a flick that travelled at least this far... */
export const PAGER_FLICK_MIN_PX = 30;
/** ...at at least this speed. */
export const PAGER_FLICK_PX_PER_MS = 0.35;
/** Release speed is measured over the last this-many milliseconds of the drag. */
export const PAGER_VELOCITY_WINDOW_MS = 80;
/** Past an end the page follows the finger at this fraction. */
export const PAGER_RUBBER = 0.55;

export type Axis = 'x' | 'y';

/**
 * Which way a gesture is going, once the finger has left the dead zone: `x` when it is clearly
 * sideways, otherwise `y` (the browser scrolls). Null while it is still too short to tell.
 */
export function lockAxis(dx: number, dy: number, deadZone = AXIS_LOCK_PX): Axis | null {
  if (Math.hypot(dx, dy) < deadZone) return null;
  return Math.abs(dx) > Math.abs(dy) ? 'x' : 'y';
}

/** Whether a sheet pulled down by `dy` in `ms` should close on release. */
export function sheetShouldClose(dy: number, ms: number): boolean {
  if (dy >= SHEET_CLOSE_PX) return true;
  return dy >= SHEET_FLICK_MIN_PX && ms > 0 && dy / ms >= SHEET_FLICK_PX_PER_MS;
}

/**
 * Where the current page sits while the finger is `dx` from where it began (negative is left,
 * towards the next Module). It follows 1:1 towards a neighbour, up to one page, and rubber-bands
 * past an end that has no neighbour.
 */
export function pagerOffset(dx: number, width: number, hasPrev: boolean, hasNext: boolean): number {
  const hasNeighbour = dx < 0 ? hasNext : hasPrev;
  const moved = hasNeighbour ? dx : dx * PAGER_RUBBER;
  return Math.max(-width, Math.min(width, moved));
}

export interface PagerSample {
  x: number;
  t: number;
}

function speedBetween(first: PagerSample | undefined, last: PagerSample | undefined): number {
  if (!first || !last || last.t === first.t) return 0;
  return (last.x - first.x) / (last.t - first.t);
}

/**
 * Release speed in px per ms (signed): the faster of the last `PAGER_VELOCITY_WINDOW_MS` and the
 * whole drag's average when it points the same way, 0 when unknown. A quick stroke that eases off before the lift (or that a
 * slow frame left with few samples at the end) still reads as the flick it was; a slow drag stays
 * slow on both counts.
 */
export function releaseVelocity(samples: readonly PagerSample[]): number {
  const last = samples[samples.length - 1];
  if (!last) return 0;
  const windowed = speedBetween(
    samples.find((s) => s.t >= last.t - PAGER_VELOCITY_WINDOW_MS),
    last,
  );
  const average = speedBetween(samples[0], last);
  // A reversal (the average points the old way, the finger now the other) follows the finger.
  if (windowed !== 0 && Math.sign(average) !== Math.sign(windowed)) return windowed;
  return Math.abs(average) > Math.abs(windowed) ? average : windowed;
}

/**
 * What a released Module drag does: 1 goes to the next Module (dragged left), -1 to the previous
 * (dragged right), 0 springs back. It commits past a third of the width, or on a flick of at least
 * 30px in the drag's own direction. Never towards a missing neighbour.
 */
export function pagerRelease(a: {
  dx: number;
  velocity: number;
  width: number;
  hasPrev: boolean;
  hasNext: boolean;
}): -1 | 0 | 1 {
  const step = a.dx < 0 ? 1 : -1;
  if (a.dx === 0 || !(step === 1 ? a.hasNext : a.hasPrev)) return 0;
  const far = Math.abs(a.dx) >= a.width * PAGER_COMMIT_FRACTION;
  const flick =
    Math.abs(a.dx) >= PAGER_FLICK_MIN_PX &&
    Math.abs(a.velocity) >= PAGER_FLICK_PX_PER_MS &&
    Math.sign(a.velocity) === Math.sign(a.dx);
  return far || flick ? step : 0;
}

export interface PagerGesture {
  /** A finger went down at (x, y) at time t. Within the edge band the gesture never starts. */
  down: (x: number, y: number, t: number) => void;
  /** The finger moved: whether the drag is still `pending`, `locked` sideways (with the page's offset), `vertical` (the browser's) or `idle`. */
  move: (
    x: number,
    y: number,
    t: number,
  ) => { phase: 'idle' | 'pending' | 'locked' | 'vertical'; offset: number };
  /** The finger lifted: the step to take (see `pagerRelease`). */
  up: (x: number, y: number, t: number) => -1 | 0 | 1;
  cancel: () => void;
}

/** One Module drag as a state machine with no DOM; `hasPrev`/`hasNext` say which neighbours exist. */
export function createPagerGesture(o: {
  width: number;
  hasPrev: boolean;
  hasNext: boolean;
}): PagerGesture {
  let from: { x: number; y: number } | null = null;
  let axis: Axis | null = null;
  let samples: PagerSample[] = [];
  const reset = () => {
    from = null;
    axis = null;
    samples = [];
  };
  return {
    down(x, y, t) {
      reset();
      if (x < PAGER_EDGE_PX || x > o.width - PAGER_EDGE_PX) return;
      from = { x, y };
      samples = [{ x, t }];
    },
    move(x, y, t) {
      if (!from) return { phase: 'idle', offset: 0 };
      const dx = x - from.x;
      axis ??= lockAxis(dx, y - from.y);
      if (axis === 'y') return { phase: 'vertical', offset: 0 };
      samples.push({ x, t });
      if (axis === null) return { phase: 'pending', offset: 0 };
      return { phase: 'locked', offset: pagerOffset(dx, o.width, o.hasPrev, o.hasNext) };
    },
    up(x, _y, t) {
      const start = from;
      const locked = axis === 'x';
      if (locked) samples.push({ x, t });
      const velocity = releaseVelocity(samples);
      reset();
      if (!start || !locked) return 0;
      return pagerRelease({
        dx: x - start.x,
        velocity,
        width: o.width,
        hasPrev: o.hasPrev,
        hasNext: o.hasNext,
      });
    },
    cancel: reset,
  };
}
