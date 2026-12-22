/** The pure rules of the floating Quick add card on Mac and web (see QuickAddFloat.svelte). */

/** The card's width where the window has room for it. */
const WIDTH = 578;
/** Least space kept from the sides of the page area. */
const EDGE = 16;
/** The card starts this far left of the column, so its + lines up with the rows' ticks. */
const OUTDENT = 20;
const BELOW_TITLE = 16;
/** Least space under the top of the page's scroller. */
const BELOW_TOP = 8;
/** Where the card sits on a page with no big title, under the top of the page area. */
const UNTITLED_TOP = 72;

/** Empty, the card is one row; chips come with the first character or anything set from the + menu. */
export const floatingExpanded = (box: {
  text: string;
  notesOpen: boolean;
  handTouched: boolean;
}): boolean => box.text !== '' || box.notesOpen || box.handTouched;

/** Where the page's big title is: its left and bottom edges, and the top of the page's scroller. */
export interface TitleAnchor {
  left: number;
  bottom: number;
  floor: number;
}

/** The card's fixed position, from the page area's box and the big title if the page has one. */
export function floatingPlacement(
  main: { left: number; top: number; width: number },
  title: TitleAnchor | null,
): { left: number; top: number; width: number } {
  const width = Math.min(WIDTH, main.width - 2 * EDGE);
  if (!title) {
    return { left: main.left + (main.width - width) / 2, top: main.top + UNTITLED_TOP, width };
  }
  const rightmost = main.left + main.width - EDGE - width;
  return {
    left: Math.max(main.left + EDGE, Math.min(title.left - OUTDENT, rightmost)),
    top: Math.max(title.bottom + BELOW_TITLE, title.floor + BELOW_TOP),
    width,
  };
}
