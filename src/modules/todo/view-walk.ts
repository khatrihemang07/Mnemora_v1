import { settleIndex } from '../../lib/segment-bar';
import { PHONE_SEGMENTS, SMART_VIEWS, type SmartViewId, smartView, type TodoView } from './views';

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

/**
 * What a released swipe on the phone View bar does. The pill sat at `from` and was dragged `dx`
 * (right is positive); `centers` are the stops' centre x (Inbox, Today, Upcoming, ☰) and `stepPx`
 * one segment's width. It lands on the stop nearest to the pill; a drag that stays nearest to where
 * it began still moves one on a flick or a third of a segment (the Module pager's rule).
 */
export function phoneSettle(a: {
  from: PhoneStop;
  dx: number;
  velocity: number;
  centers: readonly number[];
  stepPx: number;
}): PhoneTarget {
  const start = PHONE_STOPS.indexOf(a.from);
  const landed = settleIndex({ ...a, from: start });
  if (landed === start) return null;
  const stop = PHONE_STOPS[landed] as PhoneStop;
  return stop === 'more' ? 'lists' : stop;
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
