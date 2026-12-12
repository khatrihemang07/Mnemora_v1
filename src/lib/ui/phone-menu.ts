/** The pure rules of the phone menu (see PhoneMenu.svelte). */

/** The space between the menu and what it hangs from, in px. */
export const MENU_GAP_PX = 4;
/** The least distance kept from the screen's edges (and the status bar), in px. */
export const MENU_EDGE_PX = 8;
const MIN_HEIGHT_PX = 96;

/** The tallest a menu hung above `anchorTop` may be; past it the rows scroll. */
export function menuMaxHeight(anchorTop: number, safeTop: number): number {
  return Math.max(MIN_HEIGHT_PX, anchorTop - safeTop - MENU_EDGE_PX - MENU_GAP_PX);
}

/** Where the unroll grows from, in px from the menu's left edge: under the anchor's centre, inside the menu. */
export function menuOriginX(anchorCentre: number, menuLeft: number, menuWidth: number): number {
  return Math.min(menuWidth, Math.max(0, anchorCentre - menuLeft));
}
