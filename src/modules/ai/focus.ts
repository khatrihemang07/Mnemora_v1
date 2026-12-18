/** The part of an element that focus logic needs, so it can be tested without a DOM. */
export interface Focusable {
  readonly isConnected: boolean;
  focus(): void;
}

/**
 * Puts focus back where an overlay was opened from: the opener when it is still on screen, else
 * the fallback (the question box). A closed Sheet, Popover or Dialog must never leave focus on the
 * body, so a keyboard or screen-reader user keeps their place.
 */
export function returnFocus(
  opener: Focusable | null | undefined,
  fallback?: Focusable | null,
): void {
  if (opener?.isConnected) opener.focus();
  else fallback?.focus();
}

/** Whether focus has nowhere useful to be: the page itself, or a toast that is about to go. */
export const focusIsAdrift = (active: Pick<Element, 'closest'> | null, body: unknown): boolean =>
  !active || active === body || active.closest('.mnemora-toast') !== null;

/**
 * Focuses the first action of the Next row with this key, once it is on screen again (after an
 * Undo of its Dismiss): only when focus is adrift, and never scrolling.
 */
export function focusNextRow(key: string): void {
  if (!focusIsAdrift(document.activeElement, document.body)) return;
  const row = document.querySelector(`[data-next-key="${CSS.escape(key)}"]`);
  row?.querySelector<HTMLElement>('[data-action], [data-line]')?.focus({ preventScroll: true });
}
