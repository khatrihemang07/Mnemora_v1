/** Sideways travel (summed `deltaX`) that makes one step. */
export const TRACKPAD_THRESHOLD = 60;
/** A gesture is over after this long without a wheel event: what follows is a new one, and momentum before it is dropped. */
export const TRACKPAD_QUIET_MS = 150;

export interface WheelSample {
  deltaX: number;
  deltaY: number;
  shiftKey: boolean;
  /**
   * The event's `webkitDirectionInvertedFromDevice`: whether scrolling is "natural". False (it is
   * off) flips `deltaX` for the same finger movement; undefined means natural.
   */
  natural?: boolean;
  /** `event.timeStamp`, in ms. */
  t: number;
}

export interface TrackpadSwipe {
  /**
   * One wheel event: 1 when the swipe has just committed to the next item (fingers moved left on
   * macOS's natural scrolling, `deltaX` positive; with it off the sign is flipped back, so the swipe
   * always follows the fingers), -1 for the previous one, otherwise 0. A swipe commits once; the
   * events that follow it, momentum included, do nothing until a quiet gap.
   */
  feed: (e: WheelSample) => -1 | 0 | 1;
}

/**
 * Turns the stream of wheel events into "one step per two-finger swipe", with no DOM. Only events
 * that are mostly sideways and without Shift add up (a mouse wheel and Shift+scroll send vertical
 * deltas); every event keeps the gesture alive, so a long momentum tail never counts as a new swipe.
 * Generic: the same accumulator as Todo's `trackpad-swipe.ts`, kept in `lib/` for the Reflections page.
 */
export function createTrackpadSwipe(
  o: { threshold?: number; quietMs?: number } = {},
): TrackpadSwipe {
  const threshold = o.threshold ?? TRACKPAD_THRESHOLD;
  const quietMs = o.quietMs ?? TRACKPAD_QUIET_MS;
  let travel = 0;
  let spent = false;
  let last = Number.NEGATIVE_INFINITY;
  return {
    feed(e) {
      if (e.t - last > quietMs) {
        travel = 0;
        spent = false;
      }
      last = e.t;
      if (spent || e.shiftKey || Math.abs(e.deltaX) <= Math.abs(e.deltaY)) return 0;
      const dx = e.natural === false ? -e.deltaX : e.deltaX;
      // A reversal starts the travel over.
      travel = Math.sign(travel) === Math.sign(dx) ? travel + dx : dx;
      if (Math.abs(travel) < threshold) return 0;
      spent = true;
      return travel > 0 ? 1 : -1;
    },
  };
}
