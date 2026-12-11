/** The pure rules of the phone Sheet's single-scroller engine (see Sheet.svelte, sheet-scroller.ts). */

/** What `fit` and a fraction cap at: the share of the viewport a sheet may open to. */
export const FIT_FRACTION = 0.62;
/** A sheet never opens lower than this (or its whole content, when that is shorter). */
export const MIN_OPEN_PX = 120;
/** Below this share of the opening height a released sheet closes. */
export const CLOSE_FRACTION = 0.45;
/** Slack, in px, when comparing scroll positions. */
const SLACK_PX = 3;
/** How far below the marker a touch must start to count as deep. */
const DEEP_PX = 4;

/** How tall a sheet opens: a fraction of the viewport, `'fit'` (content, capped), or a callback. */
export type OpenHeight = number | 'fit' | ((viewportH: number, contentH: number) => number);

/** The opening height in px, never more than the content and never less than the minimum. */
export function openingHeight(spec: OpenHeight, viewportH: number, contentH: number): number {
  const raw =
    spec === 'fit'
      ? Math.min(contentH, FIT_FRACTION * viewportH)
      : typeof spec === 'number'
        ? spec * viewportH
        : spec(viewportH, contentH);
  return Math.max(Math.min(MIN_OPEN_PX, contentH), Math.min(raw, contentH));
}

/** Where "full" sits: the sheet's top at the sticky cap, or the end of a shorter sheet's content. */
export function fullPosition(viewportH: number, sheetH: number, capH: number): number {
  return Math.min(viewportH - capH, sheetH);
}

/** Whether a touch that starts at position `v` is deeper than the opening marker (so the floor goes up). */
export function beganDeep(v: number, openH: number): boolean {
  return v > openH + DEEP_PX;
}

export type Settle = 'close' | 'open' | 'full' | 'stay';

/**
 * What a sheet does once its scroll comes to rest at `v` (0 = closed, `openH` = opening height).
 * Closing needs a gesture that began at or above the marker; a deeper one only returns to the
 * opening height, so momentum left over after the detent can never close the sheet.
 */
export function settleDecision(a: {
  v: number;
  openH: number;
  full: number;
  deep: boolean;
  touching: boolean;
}): Settle {
  if (a.touching) return 'stay';
  if (a.v <= a.openH * CLOSE_FRACTION) return a.deep ? 'open' : 'close';
  if (a.v < a.openH - SLACK_PX) return 'open';
  if (a.v > a.openH + SLACK_PX && a.v < a.full - SLACK_PX) {
    return a.v - a.openH < a.full - a.v ? 'open' : 'full';
  }
  return 'stay';
}

/** Fallback for a fling that coasts past the marker from below (the floor normally prevents it). */
export function shouldStopAtMarker(a: {
  deep: boolean;
  touching: boolean;
  opening: boolean;
  closing: boolean;
  v: number;
  openH: number;
}): boolean {
  return a.deep && !a.touching && !a.opening && !a.closing && a.v < a.openH - 1;
}

/** The scrim's opacity: 0 closed, 1 at the opening height and beyond. */
export function scrimOpacity(v: number, openH: number): number {
  return Math.min(1, Math.max(0, v / Math.max(1, openH)));
}

/**
 * Whether a re-measure moves the sheet to its new opening height: only a sheet resting on the old
 * marker, with nothing in motion (no finger, no scroll in flight, not opening, closing or pinned).
 * Content that grows below the viewport therefore never moves the scroll position.
 */
export function shouldFollowMarker(a: {
  move: boolean;
  opening: boolean;
  closing: boolean;
  pinned: boolean;
  touching: boolean;
  scrolling: boolean;
  v: number;
  oldOpenH: number;
}): boolean {
  if (!a.move || a.opening || a.closing || a.pinned || a.touching || a.scrolling) return false;
  return Math.abs(a.v - a.oldOpenH) < 6;
}
