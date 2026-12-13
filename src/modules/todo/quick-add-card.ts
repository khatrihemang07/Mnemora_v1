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
