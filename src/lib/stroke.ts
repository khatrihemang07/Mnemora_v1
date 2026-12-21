/**
 * Where one two-finger stroke ends and the next begins, and when a stroke has travelled far enough
 * to count. A pure reducer with no DOM: the Todo/Reflections/Sync/Settings/Calendar tab pager
 * (`stroke-pager.ts`) and the ⌥ Module switcher both feed it wheel events.
 *
 * The Mac app gets the real boundaries from the trackpad's scroll phases (`scroll-phases.ts`): a
 * `began` starts a stroke. Without them (the browser, a mouse wheel) it reads the boundaries from
 * the deltas: a gap, or a renewed push during momentum. A stroke commits once, at `STROKE_COMMIT_PX` of travel
 * (momentum included); the rest of the stroke does nothing.
 */

/** A stroke commits one step once its travel reaches this many px. */
export const STROKE_COMMIT_PX = 14;

/** An `NSEventPhase` by name, as `src-tauri/src/scroll_phases.rs` sends it (`none` when the event is not in that phase). */
export type NativePhase =
  | 'none'
  | 'began'
  | 'stationary'
  | 'changed'
  | 'ended'
  | 'cancelled'
  | 'mayBegin'
  | 'other';

/** The payload of the Mac app's `scroll-phase` event: the fingers' phase and the momentum tail's. */
export interface PhaseMessage {
  phase: NativePhase;
  momentum: NativePhase;
}
/** Heuristic: this long without a wheel event ends the stroke. */
export const STROKE_GAP_MS = 60;
/** Heuristic: once a stroke has stepped, only this long without a wheel event ends it (a page busy with the step can stall wheel delivery for 60 ms or more). */
export const COMMITTED_GAP_MS = 200;
/** A native `began` this soon after the stroke's first wheel event is that same stroke (the event raced it). */
export const NATIVE_RACE_MS = 50;
/** Phases are authoritative while the latest one is no older than this. */
const NATIVE_LIVE_MS = 250;
/** Heuristic: a push this much stronger than the one before, after the deltas had been falling, is a new stroke. */
const RENEWED_PUSH = 1.3;
const RENEWED_MIN_PX = 4;
/** Heuristic: momentum is a run of this many falling deltas at under this fraction of the stroke's peak. */
const MOMENTUM_RUN = 5;
const MOMENTUM_FRACTION = 0.45;

export interface StrokeState {
  /** When the current stroke's first wheel event came (`-Infinity` before any). */
  startT: number;
  lastT: number;
  /** The previous event's magnitude and how many deltas in a row have been falling. */
  prev: number;
  falling: number;
  peak: number;
  /** The signed sum of the stroke's deltas so far (up to the commit). */
  travel: number;
  /** The stroke has taken its step: the rest of it is ignored. */
  committed: boolean;
  /** The native phases say the stroke is over (it ended, or its momentum began): the next `began` is always a new stroke. */
  ended: boolean;
  /** A native `began` is waiting for the next wheel event to start a stroke. */
  began: boolean;
  /** When the latest native phase message arrived. */
  nativeAt: number;
  /** The native momentum phase is running. */
  nativeMomentum: boolean;
}

export type StrokeInput =
  | {
      kind: 'wheel';
      t: number;
      /** Along the stroke's axis; positive is towards the next item. */
      delta: number;
      /** Which directions have somewhere to go (default both): a stroke never commits towards a missing one. */
      allow?: { neg: boolean; pos: boolean };
      /** Only the fingers' own travel counts: the momentum tail adds nothing and never commits (the Module switcher; tabs count it). */
      skipMomentum?: boolean;
    }
  | ({
      /** A native scroll phase message, stamped with when it arrived. */
      kind: 'phase';
      t: number;
    } & PhaseMessage);

export interface StrokeResult {
  state: StrokeState;
  /** This wheel event begins a new stroke. */
  fresh: boolean;
  /** This event is the stroke's momentum tail. */
  momentum: boolean;
  /** The step the stroke just committed to: 1 towards positive, -1 negative, 0 none (not yet, or already taken). */
  commit: -1 | 0 | 1;
}

export const initialStroke = (): StrokeState => ({
  startT: Number.NEGATIVE_INFINITY,
  lastT: Number.NEGATIVE_INFINITY,
  prev: 0,
  falling: 0,
  peak: 0,
  travel: 0,
  committed: false,
  ended: false,
  began: false,
  nativeAt: Number.NEGATIVE_INFINITY,
  nativeMomentum: false,
});

export function strokeReduce(s: StrokeState, input: StrokeInput): StrokeResult {
  if (input.kind === 'phase') {
    // A `began` that races the stroke's own first wheel event is that stroke, unless the phases
    // have said the stroke is over: then it is a new one, whatever the gap.
    const racing = input.phase === 'began' && !s.ended && input.t - s.startT <= NATIVE_RACE_MS;
    const over =
      input.phase === 'ended' ||
      input.phase === 'cancelled' ||
      input.momentum === 'began' ||
      input.momentum === 'changed';
    return {
      state: {
        ...s,
        nativeAt: input.t,
        began: input.phase === 'began' ? !racing : s.began,
        ended: input.phase === 'began' ? false : s.ended || over,
        nativeMomentum: input.momentum === 'began' || input.momentum === 'changed',
      },
      fresh: false,
      momentum: false,
      commit: 0,
    };
  }

  const mag = Math.abs(input.delta);
  const native = input.t - s.nativeAt <= NATIVE_LIVE_MS;
  let fresh = s.began;
  if (!native) {
    fresh ||= input.t - s.lastT > (s.committed ? COMMITTED_GAP_MS : STROKE_GAP_MS);
    fresh ||= s.falling >= 2 && mag > s.prev * RENEWED_PUSH && mag > RENEWED_MIN_PX;
  }

  let next: StrokeState = { ...s, began: false, lastT: input.t };
  if (fresh) {
    next = {
      ...next,
      startT: input.t,
      travel: 0,
      committed: false,
      ended: false,
      falling: 0,
      peak: mag,
    };
  }
  const falling = mag < s.prev ? next.falling + 1 : mag > s.prev ? 0 : next.falling;
  const peak = Math.max(next.peak, mag);
  const momentum = native
    ? s.nativeMomentum
    : !fresh && falling >= MOMENTUM_RUN && mag < peak * MOMENTUM_FRACTION;
  next = { ...next, falling, peak, prev: mag };

  let commit: -1 | 0 | 1 = 0;
  if (!next.committed && !(input.skipMomentum && momentum)) {
    const travel = next.travel + input.delta;
    next = { ...next, travel };
    const dir = travel > 0 ? 1 : -1;
    const allowed = dir === 1 ? (input.allow?.pos ?? true) : (input.allow?.neg ?? true);
    if (Math.abs(travel) >= STROKE_COMMIT_PX && allowed) {
      next = { ...next, committed: true };
      commit = dir;
    }
  }
  return { state: next, fresh, momentum, commit };
}
