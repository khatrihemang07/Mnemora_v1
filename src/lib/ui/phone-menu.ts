/** The pure rules of the phone menu (see PhoneMenu.svelte). */

/** The space between the menu and what it hangs from, in px. */
export const MENU_GAP_PX = 4;
/** The least distance kept from the screen's edges (and the status bar), in px. */
export const MENU_EDGE_PX = 8;
const MIN_HEIGHT_PX = 96;

/** Room above that is enough to open upwards (four rows), however much more there is below. */
const ROOMY_PX = 208;

export interface MenuRoom {
  /** The top edge the menu would sit above. */
  top: number;
  /** The bottom edge it would hang below. */
  bottom: number;
  /** The status bar's height. */
  safeTop: number;
  /** Where the screen ends for the menu: the keyboard's top, or above the navigation bar. */
  viewBottom: number;
}

/**
 * Where a menu opens and how tall it may be (past that its rows scroll): above its anchor, or below
 * when above is cramped and there is more room there. It always fits its side, so it never flips.
 */
export function menuPlacement(r: MenuRoom): { side: 'top' | 'bottom'; maxHeight: number } {
  const above = r.top - r.safeTop - MENU_EDGE_PX - MENU_GAP_PX;
  const below = r.viewBottom - r.bottom - MENU_EDGE_PX - MENU_GAP_PX;
  const side = above >= ROOMY_PX || above >= below ? 'top' : 'bottom';
  return { side, maxHeight: Math.max(MIN_HEIGHT_PX, side === 'top' ? above : below) };
}

/** Where the unroll grows from, in px from the menu's left edge: under the anchor's centre, inside the menu. */
export function menuOriginX(anchorCentre: number, menuLeft: number, menuWidth: number): number {
  return Math.min(menuWidth, Math.max(0, anchorCentre - menuLeft));
}
