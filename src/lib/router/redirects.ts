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

/** Where an address that moved now lives (its query kept), or `null` for one that did not move. */
export function redirectedPath(path: string): RoutePath | null {
  const { pathname, search } = splitPath(path);
  const moved = MOVED[pathname];
  if (!moved) return null;
  return search ? (`${moved}?${search}` as RoutePath) : moved;
}
