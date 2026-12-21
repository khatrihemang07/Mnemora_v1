/** Lines of room kept between the caret and the edge of the scroller, so the next line is never cut. */
export const CARET_ROOM_LINES = 3;

/** Pixels of chrome that cover the scroller's edges (a fade, a docked bar) which the caret must stay clear of. */
export interface EdgeCover {
  top?: number;
  bottom?: number;
}

/**
 * The `EditorView.scrollMargins` for a line height: the cover plus `CARET_ROOM_LINES` lines. With
 * the scroller's visible height given, top plus bottom never exceed half of it (scaled down in
 * proportion), so a short box such as the composer keeps room for the caret itself. CodeMirror also
 * hands the margin-widened caret rect to every scrolling ancestor, so oversized margins would pan them.
 */
export function caretMargins(
  cover: EdgeCover,
  lineHeight: number,
  visibleHeight = Number.POSITIVE_INFINITY,
): { top: number; bottom: number } {
  const room = CARET_ROOM_LINES * lineHeight;
  const top = (cover.top ?? 0) + room;
  const bottom = (cover.bottom ?? 0) + room;
  const limit = Math.max(0, visibleHeight) / 2;
  if (top + bottom <= limit) return { top, bottom };
  const scale = limit / (top + bottom);
  return { top: Math.floor(top * scale), bottom: Math.floor(bottom * scale) };
}
