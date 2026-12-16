/** How far a Next row is dragged sideways, in pixels, before letting go dismisses it. */
export const DISMISS_PX = 80;

/** Where the row sits while the finger is `dx` from where it began: 1:1, never past the row's width. */
export const swipeOffset = (dx: number, width: number): number =>
  Math.max(-width, Math.min(width, dx));

/** Whether letting go after dragging `dx` dismisses the row. */
export const dismissOnRelease = (dx: number): boolean => Math.abs(dx) >= DISMISS_PX;
