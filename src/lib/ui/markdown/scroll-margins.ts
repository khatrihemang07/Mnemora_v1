/** Lines of room kept between the caret and the edge of the scroller, so the next line is never cut. */
export const CARET_ROOM_LINES = 3;

/** Pixels of chrome that cover the scroller's edges (a fade, a docked bar) which the caret must stay clear of. */
export interface EdgeCover {
  top?: number;
  bottom?: number;
}

/** The `EditorView.scrollMargins` for a line height: the cover plus `CARET_ROOM_LINES` lines. */
export function caretMargins(
  cover: EdgeCover,
  lineHeight: number,
): { top: number; bottom: number } {
  const room = CARET_ROOM_LINES * lineHeight;
  return { top: (cover.top ?? 0) + room, bottom: (cover.bottom ?? 0) + room };
}
