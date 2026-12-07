import { lightTick } from '../../lib/haptic';
import { LongPress } from '../../lib/long-press';
import { lockAxis, viewSwipeStep } from '../../lib/swipe';

/** Controls inside a row that keep their own taps: a touch that starts on one is not a gesture. */
const OWN_TAPS = 'button:not([role="checkbox"]), a, input, textarea, [data-no-drag]';
/** The click a finished gesture would leave behind is swallowed for this long. */
const CLICK_GUARD_MS = 350;
/** Fired (bubbling) from a Task row when a hold lifts it: its release is not a view swipe. */
export const ROW_LIFTED = 'todorowlifted';

export interface RowTouchOptions {
  /** The finger has rested long enough: pick the row up. `ontap` runs if it is lifted unmoved. */
  onhold: (e: PointerEvent) => void;
}

/**
 * What a finger does on a Task row on a phone: hold it (the row lifts, then a menu on release or
 * a drag on move). Any move before the hold fires cancels it: a vertical one is the page scrolling,
 * a sideways one is a view swipe, which TodoPage reads as the pointer events bubble up (the row
 * neither consumes nor captures it). `lifted` is true from the moment the hold fires until the
 * finger leaves. Only touch and pen are handled.
 */
export class RowTouch {
  lifted = $state(false);
  /** A finger is down on the row (the platform's own context menu must not open then). */
  touching = false;

  #from: { x: number; y: number } | null = null;
  #axis: 'x' | 'y' | null = null;
  #pointer = -1;
  #quietUntil = 0;
  #last: PointerEvent | null = null;
  readonly #press: LongPress;

  constructor(private readonly opts: RowTouchOptions) {
    this.#press = new LongPress({
      onpress: () => {
        if (!this.#last || this.#axis !== null) return;
        this.lifted = true;
        lightTick();
        this.opts.onhold(this.#last);
      },
    });
  }

  /** Whether a click now is the tail of a gesture and should be ignored. */
  get swallowsClick(): boolean {
    return performance.now() < this.#quietUntil;
  }

  down(e: PointerEvent): void {
    if (e.pointerType === 'mouse') return;
    if ((e.target as Element).closest(OWN_TAPS)) return;
    this.touching = true;
    this.#from = { x: e.clientX, y: e.clientY };
    this.#axis = null;
    this.#pointer = e.pointerId;
    this.#last = e;
    this.#press.start(e.clientX, e.clientY);
  }

  move(e: PointerEvent): void {
    if (!this.#from || e.pointerId !== this.#pointer || this.lifted) return;
    this.#press.move(e.clientX, e.clientY);
    if (this.#axis !== null) return;
    this.#axis = lockAxis(e.clientX - this.#from.x, e.clientY - this.#from.y);
    // A scroll or a view swipe, not a hold: leave the move to the page.
    if (this.#axis !== null) this.#press.cancel();
  }

  up(e: PointerEvent): void {
    if (e.pointerId !== this.#pointer) return;
    // A lifted hold, or a sideways move far enough to be a view swipe, leaves a click behind:
    // swallow it. A tap that only drifts a little still opens the Task.
    const swiped =
      this.#from !== null &&
      this.#axis === 'x' &&
      viewSwipeStep(e.clientX - this.#from.x, e.clientY - this.#from.y) !== 0;
    if (this.lifted || swiped) this.#quietUntil = performance.now() + CLICK_GUARD_MS;
    this.#reset();
  }

  cancel(): void {
    this.#reset();
  }

  #reset(): void {
    this.#press.cancel();
    this.#from = null;
    this.#axis = null;
    this.#pointer = -1;
    this.touching = false;
    this.lifted = false;
  }
}
