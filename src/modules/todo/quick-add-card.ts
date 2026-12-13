/** The pure rules of the phone's docked Quick add card (see QuickAddCard.svelte). */

/** The whole card never grows past this share of the screen above the keyboard. */
const MAX_SHARE = 0.4;
/** What the card holds besides the title field (button row, paddings, a reading-chips line), in px. */
const CHROME_PX = 112;
const MIN_HEIGHT_PX = 72;
/** A pull down this far (px) closes the card. */
const CLOSE_PULL_PX = 64;
/** A shorter pull closes when it is a flick at least this fast (px per ms). */
const CLOSE_FLICK_PX = 24;
const CLOSE_FLICK_SPEED = 0.5;
/** The keyboard has to stay away this long (ms) before the card drops: a change of layout may blink it. */
const DROP_MS = 100;
/** How long the keyboard may take to come back after a menu or picker before the card drops (ms). */
const DROP_AFTER_PICKER_MS = 600;
/** The keyboard's height has to stay this long (ms) to be remembered: not a size passed on the way shut. */
export const SETTLE_MS = 150;
/** Where the card rests with no keyboard: above the navigation bar. */
export const CARD_REST = 'calc(env(safe-area-inset-bottom) + 0.5rem)';

/** The tallest the title field grows, in px, so the whole card stays within 40% of the screen above the keyboard. */
export function cardMaxHeight(viewportH: number, kbInset: number): number {
  return Math.max(MIN_HEIGHT_PX, Math.round((viewportH - kbInset) * MAX_SHARE) - CHROME_PX);
}

/** Whether a swipe down on the card closes it. */
export function swipeCloses(s: { dy: number; velocity: number }): boolean {
  return s.dy >= CLOSE_PULL_PX || (s.dy >= CLOSE_FLICK_PX && s.velocity >= CLOSE_FLICK_SPEED);
}

/**
 * How long until the card goes to the bottom of the screen, or null while it stays put: the keyboard
 * is up, or a menu, picker or question took it away. `pickerSinceKeyboard` says one has been up since
 * the keyboard last was, so it is still on its way back.
 */
export function cardDropDelayMs(s: {
  keyboardOpen: boolean;
  pickerUp: boolean;
  pickerSinceKeyboard: boolean;
}): number | null {
  if (s.keyboardOpen || s.pickerUp) return null;
  return s.pickerSinceKeyboard ? DROP_AFTER_PICKER_MS : DROP_MS;
}

/**
 * The card's CSS `bottom`, and whether a change to it may be animated. With the keyboard up it is
 * `inset` (the part of the layout the keyboard still covers), which the WebView moves at once when it
 * pans to show the caret: a transition would lag behind the pan and overshoot. With the keyboard taken
 * away the pan is gone too, so the same place on screen is the keyboard's full settled height
 * (`heldHeight`, not the panned inset). Only the drop to the bottom slides.
 */
export function cardPosition(s: { keyboardOpen: boolean; inset: number; heldHeight: number }): {
  bottom: string;
  slides: boolean;
} {
  if (s.keyboardOpen) return { bottom: `${s.inset}px`, slides: false };
  if (s.heldHeight > 0) return { bottom: `max(${s.heldHeight}px, ${CARD_REST})`, slides: false };
  return { bottom: CARD_REST, slides: true };
}
