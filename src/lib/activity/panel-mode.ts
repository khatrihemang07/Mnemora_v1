/** The narrowest a list may get beside a History panel before the panel becomes a Sheet instead. */
export const MIN_LIST_PX = 420;
/** Width of the desktop History panel (`w-80`). */
export const PANEL_PX = 320;

/**
 * Whether History opens as a bottom Sheet: on a phone, or when the page it sits beside is too
 * narrow to leave the list its minimum width. `hostWidth` is the page's width (0 before measured).
 */
export function panelAsSheet(hostWidth: number, isPhone: boolean): boolean {
  if (isPhone) return true;
  return hostWidth > 0 && hostWidth < MIN_LIST_PX + PANEL_PX;
}
