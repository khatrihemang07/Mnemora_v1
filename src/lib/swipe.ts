/** How far a finger travels before we decide which way a gesture goes. */
export const AXIS_LOCK_PX = 8;
/** A sideways swipe on the title, segment bar or a row must travel this far to change view... */
export const VIEW_SWIPE_PX = 60;
/** ...and stay this close to horizontal. */
export const VIEW_SWIPE_MAX_DY_PX = 45;
/** A sheet pulled down this far (or flicked) closes. */
export const SHEET_CLOSE_PX = 110;
const SHEET_FLICK_PX_PER_MS = 0.6;
const SHEET_FLICK_MIN_PX = 40;

export type Axis = 'x' | 'y';

/**
 * Which way a gesture is going, once the finger has left the dead zone: `x` when it is clearly
 * sideways, otherwise `y` (the browser scrolls). Null while it is still too short to tell.
 */
export function lockAxis(dx: number, dy: number, deadZone = AXIS_LOCK_PX): Axis | null {
  if (Math.hypot(dx, dy) < deadZone) return null;
  return Math.abs(dx) > Math.abs(dy) * 1.2 ? 'x' : 'y';
}

/**
 * Whether a finished sideways gesture on the title, segment bar or a row changes view: -1 for the
 * previous one (swiped right), 1 for the next (swiped left), 0 for neither.
 */
export function viewSwipeStep(dx: number, dy: number): -1 | 0 | 1 {
  if (Math.abs(dx) < VIEW_SWIPE_PX || Math.abs(dy) > VIEW_SWIPE_MAX_DY_PX) return 0;
  return dx < 0 ? 1 : -1;
}

/** Whether a sheet pulled down by `dy` in `ms` should close on release. */
export function sheetShouldClose(dy: number, ms: number): boolean {
  if (dy >= SHEET_CLOSE_PX) return true;
  return dy >= SHEET_FLICK_MIN_PX && ms > 0 && dy / ms >= SHEET_FLICK_PX_PER_MS;
}
