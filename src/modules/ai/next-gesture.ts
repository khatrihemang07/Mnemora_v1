import { EDITABLE_SELECTOR } from '../../shell/context-menu';

/** A box the row hosts that owns its own touches and text (the Reply box). */
export const COMPOSE_SELECTOR = '[data-compose]';
/** The row's action line: its buttons keep their own tap. */
export const ACTIONS_SELECTOR = '[data-actions]';

type Closest = { closest?: (selector: string) => unknown } | null;

/**
 * Whether a touch that lands on `target` may begin a gesture of the row: a `swipe` (dismiss) or a
 * `press` (the long-press menu). Neither may start inside text a person types or selects (the
 * Reply box, a field, selected text), and a press leaves the action buttons to their own tap.
 */
export function startsGesture(
  target: EventTarget | null,
  kind: 'swipe' | 'press',
  selectedText = '',
): boolean {
  const el = target as Closest;
  if (!el || typeof el.closest !== 'function') return true;
  if (el.closest(`${EDITABLE_SELECTOR}, ${COMPOSE_SELECTOR}`)) return false;
  if (kind === 'press') {
    if (selectedText.trim() !== '') return false;
    if (el.closest(ACTIONS_SELECTOR)) return false;
  }
  return true;
}

/**
 * Whether a context menu event (a right-click, or the long-press Android turns into one) opens the
 * row's menu. A phone's long-press on an action button stays inert, as its own press does; a
 * right-click on a desktop opens it from anywhere on the row.
 */
export function contextOpensMenu(target: EventTarget | null, phone: boolean): boolean {
  const el = target as Closest;
  if (!phone || !el || typeof el.closest !== 'function') return true;
  return !el.closest(ACTIONS_SELECTOR);
}
