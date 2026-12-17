import { pagerRelease } from '../../lib/swipe';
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
  const at = (a.centers[start] ?? 0) + a.dx;
  let nearest = 0;
  for (let i = 1; i < PHONE_STOPS.length; i++) {
    if (Math.abs((a.centers[i] ?? 0) - at) < Math.abs((a.centers[nearest] ?? 0) - at)) nearest = i;
  }
  if (nearest === start) {
    // The pager's step is -1 for a drag to the right.
    const step = pagerRelease({
      dx: a.dx,
      velocity: a.velocity,
      width: a.stepPx,
      hasPrev: true,
      hasNext: true,
    });
    return step === 0 ? null : phoneNeighbour(a.from, step === -1 ? 1 : -1);
  }
  const stop = PHONE_STOPS[nearest] as PhoneStop;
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

/** Where arrow keys, Home and End move focus among `count` tabs (it never wraps); null for any other key. */
export function tabKeyTarget(index: number, key: string, count: number): number | null {
  if (key === 'ArrowRight') return Math.min(count - 1, index + 1);
  if (key === 'ArrowLeft') return Math.max(0, index - 1);
  if (key === 'Home') return 0;
  if (key === 'End') return count - 1;
  return null;
}
