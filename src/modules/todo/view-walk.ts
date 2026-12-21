import {
  activeSegment,
  PHONE_SEGMENTS,
  SMART_VIEWS,
  type SmartViewId,
  smartView,
  type TodoView,
} from './views';

/** Where the phone's lit pill can rest: a pinned view, or ☰ (All, Done and the Lists). */
export type PhoneStop = SmartViewId | 'more';
/** What a phone View bar swipe lands on: a view, the Lists sheet, or nothing (stay). */
export type PhoneTarget = SmartViewId | 'lists' | null;

/** The stops left to right: Inbox, Today, Upcoming, ☰. */
export const PHONE_STOPS: readonly PhoneStop[] = [...PHONE_SEGMENTS, 'more'];

/**
 * The next stop of a phone View bar swipe: `1` goes right (towards Upcoming and ☰), `-1` left.
 * Past Upcoming is the Lists sheet; from ☰ left is Upcoming; before Inbox and right of ☰ is nothing.
 */
export function phoneNeighbour(active: PhoneStop, dir: -1 | 1): PhoneTarget {
  const i = PHONE_STOPS.indexOf(active) + dir;
  const next = PHONE_STOPS[i];
  if (next === undefined) return null;
  if (active === 'more') return next as SmartViewId;
  return next === 'more' ? 'lists' : next;
}

/** What a phone swipe on Todo's views goes to: a page that slides in, the Lists sheet, or nothing (the Module pager keeps the drag). */
export type PhoneSwipe = { kind: 'view'; view: TodoView } | { kind: 'lists' } | null;

/**
 * Where a sideways drag on a phone's Todo goes: `1` is a finger moving left (the next view, as the
 * Module pager's next Module), `-1` right. Inbox, Today, Upcoming, then the Lists sheet; from All,
 * Done or a List (☰) back to Upcoming. Before Inbox and after ☰ there is nothing: the drag carries on
 * as a Module swipe.
 */
export function phoneSwipe(view: TodoView, step: -1 | 1): PhoneSwipe {
  const to = phoneNeighbour(activeSegment(view), step);
  if (to === null) return null;
  return to === 'lists' ? { kind: 'lists' } : { kind: 'view', view: smartView(to) };
}

/**
 * The Mac's walk of Todo's views by trackpad: Inbox, Today, Upcoming, All, Done; `1` is to the
 * right. It stops at both ends. From an open List the right goes to Done and the left nowhere.
 */
export function macNeighbour(view: TodoView, dir: -1 | 1): TodoView | null {
  if (view.kind === 'list') return dir === 1 ? smartView('done') : null;
  const next = SMART_VIEWS[SMART_VIEWS.findIndex((v) => v.id === view.id) + dir];
  return next ? smartView(next.id) : null;
}
