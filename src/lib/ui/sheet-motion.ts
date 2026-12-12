/** The pure rules of the phone Sheet's opening height and scrim (see Sheet.svelte; finger rules are in sheet-drag.ts). */

/** What `fit` and a fraction cap at: the share of the viewport a sheet may open to. */
export const FIT_FRACTION = 0.62;
/** A sheet never opens lower than this (or its whole content, when that is shorter). */
export const MIN_OPEN_PX = 120;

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

/** The scrim's opacity: 0 closed, 1 at the opening height and beyond. */
export function scrimOpacity(v: number, openH: number): number {
  return Math.min(1, Math.max(0, v / Math.max(1, openH)));
}
