import type { RoutePath } from './manifest';
import { splitPath } from './path';

/**
 * Addresses that moved, old to new (ADR 0007). A link, a bookmark or a history entry made before
 * the move still lands: Sync's Activity became the Sync log (`/sync/log`) when Activity became the
 * app-wide page (issue 116).
 */
const MOVED: Record<string, RoutePath> = {
  '/sync/activity': '/sync/log',
};

/** A Reflection named as the old tab did (`day:2026-12-10`, or the id `reflection:day:2026-12-10`). */
const OLD_REFLECTION = /^(?:reflection:)?(day|week|month):(\d{4}-\d{2}-\d{2})$/;

/**
 * The AI page had a Reflections tab (`/ai?tab=reflections&reflection=day:2026-12-10`); the
 * Reflections page took it over (`/ai/reflections?kind=day&date=2026-12-10`).
 */
function movedTab(pathname: string, search: string): RoutePath | null {
  if (pathname !== '/ai') return null;
  const params = new URLSearchParams(search);
  if (params.get('tab') !== 'reflections') return null;
  const named = OLD_REFLECTION.exec(params.get('reflection') ?? '');
  return (
    named ? `/ai/reflections?kind=${named[1]}&date=${named[2]}` : '/ai/reflections'
  ) as RoutePath;
}

/** Where an address that moved now lives (its query kept), or `null` for one that did not move. */
export function redirectedPath(path: string): RoutePath | null {
  const { pathname, search } = splitPath(path);
  const tab = movedTab(pathname, search);
  if (tab) return tab;
  const moved = MOVED[pathname];
  if (!moved) return null;
  return search ? (`${moved}?${search}` as RoutePath) : moved;
}
