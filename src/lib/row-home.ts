/**
 * A list row's "home": the one element in it that takes focus (marked `data-row-home`, else the row
 * itself). Shared by the one-Tab-stop rows (`row-stops`) and the Dialog's return of focus
 * (`ui/focus-memory`).
 */

/** Selector of a row's home marker. */
export const ROW_HOME = '[data-row-home]';

/** A row's focus target: the element when it is a home, else the home inside it, else itself. */
export const homeOf = (el: Element | null): HTMLElement | null =>
  el instanceof HTMLElement
    ? el.matches(ROW_HOME)
      ? el
      : (el.querySelector<HTMLElement>(ROW_HOME) ?? el)
    : null;

/** Whether `el` is on screen and could take focus: laid out, enabled, not inside an inert region. */
export const shown = (el: HTMLElement): boolean =>
  el.getClientRects().length > 0 && !(el as HTMLButtonElement).disabled && !el.closest('[inert]');
