import { EDITABLE_SELECTOR } from '../../shell/context-menu';

/** A box the row hosts that owns its own touches and text (the Reply box). */
export const COMPOSE_SELECTOR = '[data-compose]';
/** The row's action line: its buttons keep their own tap. */
export const ACTIONS_SELECTOR = '[data-actions]';

type Closest = { closest?: (selector: string) => unknown } | null;

/**
 * Whether a touch that lands on `target` may begin the row's long-press menu. It may not start
 * inside text a person types or selects (the Reply box, a field, selected text) or on an action
 * button, which keeps its own tap.
 */
export function startsPress(target: EventTarget | null, selectedText = ''): boolean {
  const el = target as Closest;
  if (!el || typeof el.closest !== 'function') return true;
  if (el.closest(`${EDITABLE_SELECTOR}, ${COMPOSE_SELECTOR}`)) return false;
  if (selectedText.trim() !== '') return false;
  return !el.closest(ACTIONS_SELECTOR);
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
