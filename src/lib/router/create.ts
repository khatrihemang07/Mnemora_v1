import { createRouter, type Routes } from 'sv-router';
import type { ModuleManifest, RoutePath } from './manifest';
import { isWithin, splitPath } from './path';
import { redirectedPath } from './redirects';
import { buildRoutes } from './routes';
import { withViewTransition } from './view-transition';

/**
 * Wraps sv-router (history mode). Routes come from Module manifests, so paths are plain
 * `RoutePath` strings validated at registration instead of a generated union.
 */
export function createAppRouter(manifests: ModuleManifest[]) {
  // sv-router's generated path types can't know our runtime table, so use its string form.
  const router = createRouter(buildRoutes(manifests) as Routes) as unknown as {
    navigate(path: string, options?: { search?: string; replace?: boolean }): Promise<unknown>;
    p(path: string): string;
    isActive(path: string): boolean;
    route: { pathname: string };
  };
  // An address typed, bookmarked or reloaded from before a move lands on its new one, replacing
  // the old entry so Back does not return to it. sv-router reads the address in a microtask, so
  // the address is taken from the window and the redirect runs after it has.
  const landed = redirectedPath(`${window.location.pathname}${window.location.search}`);
  if (landed) {
    const { pathname, search } = splitPath(landed);
    queueMicrotask(() => void router.navigate(pathname, { search, replace: true }));
  }
  return {
    // A path may carry a query (`/todo?task=‹id›`). Landing on the page already open with a query
    // swaps the history entry instead of adding one, so Back does not walk through a no-op.
    navigate: (path: RoutePath, options?: { replace?: boolean }) => {
      const { pathname, search } = splitPath(redirectedPath(path) ?? path);
      const here = router.route.pathname === pathname;
      if (here && !search) return Promise.resolve();
      const replace = here || options?.replace === true;
      return withViewTransition(() =>
        router.navigate(pathname, search || replace ? { search, replace } : undefined),
      );
    },
    href: (path: RoutePath) => router.p(path),
    isActive: (path: RoutePath) => router.isActive(path),
    // On the path or one of its sub-pages (`/sync` while `/sync/log` is open).
    isWithin: (path: RoutePath) => isWithin(router.route.pathname, path),
    get pathname() {
      return router.route.pathname;
    },
  };
}
